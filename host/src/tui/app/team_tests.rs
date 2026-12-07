//! The new terminal screens' keys, empty and error states, and refresh: the team's role picker,
//! card editing and handoff close, the subscription's confirmations, and the palette and help
//! entries that reach every one of them.

use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{Terminal, backend::TestBackend};
use serde_json::{Value, json};

use crate::tui::app::{Action, App, Goto, GotoItem, Overlay, test_app};
use crate::tui::manage::{Focus as TeamFocus, ROLES, Subscription, Team};
use crate::tui::view::help_entries;

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::from(code)
}

fn typed(app: &mut App, text: &str) {
    for c in text.chars() {
        app.on_key(key(KeyCode::Char(c)));
    }
}

fn team_data() -> Value {
    json!({
        "summary": {"working": 1, "needsInput": 0, "blocked": 0, "tasksOpen": 1, "handoffsActive": 1},
        "nodes": [{"botId": "lead", "name": "Lead", "lead": true, "status": "working",
                   "tasks": 1, "budget": {"used": 10, "limit": 100}},
                  {"botId": "docs", "name": "Docs", "lead": false, "status": "idle",
                   "tasks": 0, "budget": {"used": 0, "limit": null}}],
        "blockers": [],
        "tasks": [{"id": "t1", "title": "Ship the release", "state": "doing", "botId": "docs", "evidence": []}],
        "handoffs": [{"id": "h1", "title": "Write the notes", "fromBotId": "lead", "toBotId": "docs",
                      "status": "queued"}],
        "roleMatrix": [{"role": "reader", "chat": false, "approve": false, "changeRules": false,
                        "installExtensions": false, "viewArtifacts": true}],
        "roles": [
            {"botId": "lead", "name": "Lead", "roles": [
                {"actor": "local", "name": "This computer", "role": "owner", "you": true, "assigned": true},
                {"actor": "phone", "name": "Phone", "role": "owner", "you": false, "assigned": false}
            ]},
            {"botId": "docs", "name": "Docs", "roles": [
                {"actor": "local", "name": "This computer", "role": "owner", "you": true, "assigned": true},
                {"actor": "tablet", "name": "Tablet", "role": "reader", "you": true, "assigned": true}
            ]}
        ],
        "audit": [],
    })
}

fn open_team(app: &mut App, data: Value) {
    let mut team = Team::idle();
    team.data = Some(data);
    app.overlays.push(Overlay::Team(team));
}

fn team(app: &App) -> &Team {
    match app.overlays.last() {
        Some(Overlay::Team(team)) => team,
        _ => panic!("the team screen stays open"),
    }
}

fn team_mut(app: &mut App) -> &mut Team {
    match app.overlays.last_mut() {
        Some(Overlay::Team(team)) => team,
        _ => panic!("the team screen stays open"),
    }
}

#[tokio::test]
async fn a_card_opens_for_editing_with_its_owner_and_is_sent_back_as_an_update() {
    let mut app = test_app();
    open_team(&mut app, team_data());
    // Walk the cursor onto the one card (two bots, then the card), then open it.
    for _ in 0..3 {
        app.on_key(key(KeyCode::Down));
    }
    assert_eq!(team(&app).focus, Some(TeamFocus::Task(0)), "the cursor reaches the card");
    app.on_key(key(KeyCode::Char('e')));
    let draft = team(&app).draft.as_ref().expect("the card opens as a draft");
    assert_eq!(draft.task.as_deref(), Some("t1"), "an edit keeps the card's id");
    assert_eq!(draft.title, "Ship the release");
    assert_eq!(draft.target, 2, "the card's owner is preselected");
    // Clear the title and write a new one, then send: it becomes an update, not a create.
    for _ in 0.."Ship the release".len() {
        app.on_key(key(KeyCode::Backspace));
    }
    typed(&mut app, "Ship it today");
    app.on_key(key(KeyCode::Enter));
    assert!(team(&app).data.is_none(), "sending reloads the room");
}

#[tokio::test]
async fn escape_leaves_a_draft_and_escape_again_closes_the_team() {
    let mut app = test_app();
    open_team(&mut app, team_data());
    app.on_key(key(KeyCode::Char('t')));
    assert!(team(&app).draft.is_some());
    app.on_key(key(KeyCode::Esc));
    assert!(team(&app).draft.is_none(), "escape cancels the draft, not the screen");
    app.on_key(key(KeyCode::Esc));
    assert!(app.overlays.is_empty(), "a second escape closes the team");
}

#[tokio::test]
async fn the_role_picker_steps_the_four_roles_and_saves_the_one_shown() {
    let mut app = test_app();
    open_team(&mut app, team_data());
    // Find the row for the tablet by name, since the device order follows the bots.
    let tablet = team(&app)
        .rows()
        .into_iter()
        .position(|((label, _), target)| label.contains("Tablet") && matches!(target, Some(TeamFocus::Role(_))))
        .expect("the tablet's row is listed");
    let focus = team(&app).rows()[tablet].1;
    team_mut(&mut app).focus = focus;
    app.on_key(key(KeyCode::Char('e')));
    let (_, _, name, at) = team(&app).role.clone().expect("the picker opens on a device row");
    assert_eq!(name, "Tablet");
    assert_eq!(ROLES[at], "reader");
    app.on_key(key(KeyCode::Right));
    assert_eq!(ROLES[team(&app).role.as_ref().unwrap().3], "owner", "left/right wraps the four roles");
    app.on_key(key(KeyCode::Enter));
    assert!(team(&app).role.is_none(), "enter saves and closes the picker");
    assert!(team(&app).data.is_none(), "saving a role reloads the room");
}

#[tokio::test]
async fn this_computers_row_never_offers_a_role_picker() {
    let mut app = test_app();
    open_team(&mut app, team_data());
    let local = team(&app)
        .rows()
        .into_iter()
        .position(|((label, detail), target)| {
            label.contains("This computer") && detail.contains("owner") && matches!(target, Some(TeamFocus::Role(_)))
        })
        .expect("this computer's row is listed");
    let focus = team(&app).rows()[local].1;
    team_mut(&mut app).focus = focus;
    app.on_key(key(KeyCode::Char('e')));
    assert!(team(&app).role.is_none(), "this computer stays the owner and takes no picker");
}

#[tokio::test]
async fn closing_a_handoff_waits_for_a_confirmation_then_reloads() {
    let mut app = test_app();
    open_team(&mut app, team_data());
    // The cursor sits on the card, two pickable rows above the handoff, so step down to it.
    team_mut(&mut app).focus = Some(TeamFocus::Task(0));
    app.on_key(key(KeyCode::Down));
    assert_eq!(team(&app).focus, Some(TeamFocus::Handoff(0)), "the cursor reaches the handoff");
    app.on_key(key(KeyCode::Char('x')));
    assert_eq!(team(&app).confirm_close.as_ref().map(|(id, _)| id.as_str()), Some("h1"));
    app.on_key(key(KeyCode::Char('n')));
    assert!(team(&app).confirm_close.is_some(), "only y closes: any other key keeps the question");
    app.on_key(key(KeyCode::Char('y')));
    assert!(team(&app).confirm_close.is_none());
    assert!(team(&app).data.is_none(), "closing reloads the room");
}

#[tokio::test]
async fn a_team_that_could_not_load_keeps_its_error_and_closes_with_escape() {
    let mut app = test_app();
    let mut team = Team::idle();
    team.error = Some("This computer doesn't answer teamOverview.".into());
    app.overlays.push(Overlay::Team(team));
    let mut terminal = Terminal::new(TestBackend::new(100, 30)).expect("terminal");
    terminal.draw(|frame| crate::tui::view::draw(frame, &mut app)).expect("the error draws");
    let text: String = terminal.backend().buffer().content().iter().map(ratatui::buffer::Cell::symbol).collect();
    assert!(text.contains("doesn't answer"), "{text}");
    app.on_key(key(KeyCode::Esc));
    assert!(app.overlays.is_empty());
}

#[tokio::test]
async fn an_empty_team_says_how_to_start_instead_of_showing_nothing() {
    let mut app = test_app();
    open_team(
        &mut app,
        json!({"summary": {}, "nodes": [], "blockers": [], "tasks": [], "handoffs": [],
               "roleMatrix": [], "roles": []}),
    );
    let mut terminal = Terminal::new(TestBackend::new(100, 30)).expect("terminal");
    terminal.draw(|frame| crate::tui::view::draw(frame, &mut app)).expect("the empty team draws");
    let text: String = terminal.backend().buffer().content().iter().map(ratatui::buffer::Cell::symbol).collect();
    assert!(text.contains("No tasks yet") && text.contains("No handoffs yet"), "{text}");
    app.on_key(key(KeyCode::Char('t')));
    assert!(team(&app).draft.is_some(), "t starts the first card from the empty board");
}

#[tokio::test]
async fn a_refreshed_team_drops_a_focus_that_outlived_its_row() {
    let mut app = test_app();
    let mut team = Team::idle();
    team.data = Some(team_data());
    team.focus = Some(TeamFocus::Handoff(0));
    app.overlays.push(Overlay::Team(team));
    app.on_sheet_reply(
        crate::tui::manage::Reply::Team,
        Ok(json!({"summary": {}, "nodes": [], "blockers": [], "tasks": [], "handoffs": [],
                  "roleMatrix": [], "roles": []})),
    );
    assert!(team(&app).focus.is_none(), "a focus past the end is cleared, not left pointing");
}

#[tokio::test]
async fn the_subscription_actions_ask_before_they_call_the_host() {
    let mut app = test_app();
    let mut sheet = Subscription::idle();
    sheet.data = Some(json!({
        "plan": "managed", "status": "failed", "notice": "It failed", "nextStep": "Try again",
        "provider": {"available": true, "notice": ""},
        "actions": {"canRetry": true, "canPrepareMigration": false},
        "migration": {"state": "none"}, "activity": [], "limits": {}, "usage": {},
    }));
    app.overlays.push(Overlay::Subscription(sheet));
    app.on_key(key(KeyCode::Char('p')));
    let Some(Overlay::Subscription(sheet)) = app.overlays.last() else { panic!("the sheet stays") };
    assert_eq!(sheet.confirm, Some(crate::tui::manage::Confirm::Retry));
    app.on_key(key(KeyCode::Esc));
    let Some(Overlay::Subscription(sheet)) = app.overlays.last() else { panic!("the sheet stays") };
    assert!(sheet.confirm.is_none(), "escape cancels the confirmation without a call");
    assert!(!sheet.busy);
}

#[tokio::test]
async fn preparing_a_bundle_is_offered_only_when_the_host_allows_it() {
    let mut app = test_app();
    let mut sheet = Subscription::idle();
    sheet.data = Some(json!({
        "plan": "local", "actions": {"canRetry": false, "canPrepareMigration": true},
        "migration": {"state": "none"}, "provider": {}, "limits": {}, "usage": {}, "activity": [],
    }));
    app.overlays.push(Overlay::Subscription(sheet));
    app.on_key(key(KeyCode::Char('m')));
    let Some(Overlay::Subscription(sheet)) = app.overlays.last() else { panic!("the sheet stays") };
    assert_eq!(sheet.confirm, Some(crate::tui::manage::Confirm::Prepare));
    app.on_key(key(KeyCode::Esc));
    if let Some(Overlay::Subscription(sheet)) = app.overlays.last_mut() {
        sheet.data.as_mut().unwrap()["migration"]["state"] = json!("ready");
    }
    app.on_key(key(KeyCode::Char('m')));
    let Some(Overlay::Subscription(sheet)) = app.overlays.last() else { panic!("the sheet stays") };
    assert!(sheet.confirm.is_none(), "the bundle is already ready");
}

#[tokio::test]
async fn the_palette_offers_the_new_settings_and_go_to_opens_each_surface() {
    let mut app = test_app();
    let ids: Vec<String> = crate::store::Store::searchable_settings()
        .into_iter()
        .filter_map(|row| row["id"].as_str().map(str::to_owned))
        .collect();
    for id in [
        "notifications",
        "approval",
        "access",
        "appearance",
        "voice",
        "usage",
        "updates",
        "analytics",
        "privacy",
        "report",
        "subscription",
        "brand",
        "team",
    ] {
        assert!(ids.iter().any(|name| name == id), "the palette lists {id}");
    }
    let g = Goto { query: Default::default(), filter: 0, cursor: 0 };
    let actions: Vec<Action> = app
        .goto_items(&g)
        .into_iter()
        .filter_map(|item| match item {
            GotoItem::Action(action) => Some(action),
            _ => None,
        })
        .collect();
    for wanted in [Action::Report, Action::Subscription, Action::BrandKits, Action::Team, Action::Notifications] {
        assert!(actions.iter().any(|action| *action == wanted), "go-to offers {wanted:?}");
    }
    for (action, name) in [
        (Action::Report, "report"),
        (Action::Subscription, "Codync Cloud"),
        (Action::BrandKits, "brand kits"),
        (Action::Team, "team"),
        (Action::Notifications, "notifications"),
    ] {
        app.overlays.clear();
        app.run_action(action);
        assert!(!app.overlays.is_empty(), "{name} opens a screen");
    }
}

#[tokio::test]
async fn help_names_the_team_and_the_new_settings_so_a_person_can_find_them() {
    let text = help_entries()
        .iter()
        .map(|(_, keys, detail)| format!("{keys} {detail}"))
        .collect::<Vec<_>>()
        .join("\n")
        .to_lowercase();
    for wanted in ["team", "report", "codync cloud", "brand kits", "notification"] {
        assert!(text.contains(wanted), "help mentions {wanted}");
    }
}
