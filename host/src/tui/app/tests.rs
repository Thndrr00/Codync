use super::*;

#[test]
fn fuzzy_is_a_subsequence_match() {
    assert!(fuzzy("rx", &["Rex"]));
    assert!(fuzzy("", &["anything"]));
    assert!(!fuzzy("xr", &["Rex"]));
    assert!(fuzzy("web", &["Rex", "~/mycode/web"]));
}

#[tokio::test]
async fn the_chat_on_screen_is_marked_read() {
    let mut app = test_app();
    let bot = Bot::parse(&json!({"id": "b", "name": "Bot", "unread": 2})).expect("a bot with an id parses");
    app.bots.insert("b".into(), bot);
    app.selected = Some("b".into());
    (app.width, app.term_focused) = (Width::Wide, true);
    app.tick();
    assert!(app.reading.contains("b"));
}

#[tokio::test]
async fn r_on_a_picked_message_replies_to_it() {
    let mut app = test_app();
    app.bots.insert("b".into(), Bot::parse(&json!({"id": "b", "name": "Bot"})).expect("a bot with an id parses"));
    app.selected = Some("b".into());
    for (seq, kind) in [(1, "user"), (2, "agent")] {
        let v = json!({"botId": "b", "id": format!("e{seq}"), "seq": seq, "turn": 1, "kind": kind,
            "data": {"text": "hi", "final": true}});
        let (bot, e) = Entry::parse(&v).expect("a full entry parses");
        app.entries.entry(bot).or_default().insert(e.seq, e);
    }
    app.step_pick(0);
    assert_eq!(app.pick.as_deref(), Some("e2"), "a fresh pick is the newest message");
    app.step_pick(-1);
    let r = crossterm::event::KeyEvent::from(crossterm::event::KeyCode::Char('r'));
    assert!(app.pick_key(r));
    assert_eq!(app.reply.as_deref(), Some("e1"));
    assert_eq!(app.replying_to().map(Entry::quoted).as_deref(), Some("hi"));
    assert!(app.typing && app.pick.is_none());
}

#[tokio::test]
async fn a_calls_messages_hide_behind_its_line() {
    let mut app = test_app();
    let messages = [
        (1, "user", json!({"text": "spoken", "call": "c"})),
        (2, "agent", json!({"text": "reply", "final": true, "call": "c"})),
        (3, "user", json!({"text": "on a live call", "call": "live"})),
        (4, "agent", json!({"text": "log.txt (3 bytes)", "final": true, "files": [{"name": "log.txt"}], "call": "c"})),
        (5, "notice", json!({"text": "Release plan", "callSeconds": 26, "call": "c"})),
    ];
    for (seq, kind, data) in messages {
        let v = json!({"botId": "b", "id": format!("e{seq}"), "seq": seq, "turn": 1, "kind": kind, "data": data});
        let (bot, e) = Entry::parse(&v).expect("a full entry parses");
        app.entries.entry(bot).or_default().insert(e.seq, e);
    }
    let shown: Vec<&str> = app.lane("b").iter().map(|e| e.id.as_str()).collect();
    assert_eq!(shown, ["e4", "e5"], "a call's messages hide, also while it lasts (on another device); a file stays");
    assert!(app.lane("b").last().is_some_and(|e| e.unfolds()), "the call's line opens its conversation");
}

#[tokio::test]
async fn lead_role_opens_from_the_keyboard_and_badge_without_changing_selection() {
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
    use ratatui::{Terminal, backend::TestBackend};
    let mut app = test_app();
    for (id, lead) in [("lead", true), ("other", false)] {
        app.bots.insert(id.into(), Bot::parse(&json!({"id": id, "name": id, "lead": lead})).expect("valid bot"));
    }
    app.selected = Some("other".into());
    app.on_key(KeyEvent::from(KeyCode::Char('I')));
    assert!(app.overlays.is_empty(), "ordinary bots have no lead explanation");
    app.selected = Some("lead".into());
    app.on_key(KeyEvent::from(KeyCode::Char('I')));
    assert!(matches!(app.overlays.last(), Some(Overlay::LeadAgent(0))));
    app.on_key(KeyEvent::from(KeyCode::Esc));
    assert!(app.overlays.is_empty());
    app.selected = Some("other".into());
    let mut terminal = Terminal::new(TestBackend::new(100, 30)).expect("terminal");
    terminal.draw(|frame| crate::tui::view::draw(frame, &mut app)).expect("draw roster");
    let badge = app.hits.clicks.iter().find(|(_, hit)| matches!(hit, Click::LeadAgent)).expect("lead badge").0;
    app.on_mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: badge.x,
        row: badge.y,
        modifiers: KeyModifiers::NONE,
    });
    assert!(matches!(app.overlays.last(), Some(Overlay::LeadAgent(0))));
    assert_eq!(app.selected.as_deref(), Some("other"));
    app.on_key(KeyEvent::from(KeyCode::Enter));
    assert!(app.overlays.is_empty());
}

#[tokio::test]
async fn the_notification_sheet_edits_the_computers_document() {
    use crate::store::sync::NotificationRule;
    use crate::tui::manage::{NotifyField, NotifyRow, NotifySheet};
    use crossterm::event::{KeyCode, KeyEvent};
    use ratatui::{Terminal, backend::TestBackend};
    let mut app = test_app();
    for (id, name) in [("b", "Builder"), ("a", "Docs")] {
        app.bots.insert(id.into(), Bot::parse(&json!({"id": id, "name": name})).expect("valid bot"));
    }
    let mut sheet = NotifySheet::new();
    sheet.loading = false;
    sheet.settings.rules.push(NotificationRule {
        id: "r1".into(),
        bot_id: None,
        event: "all".into(),
        channel: "push".into(),
        quiet_start: None,
        quiet_end: None,
        enabled: true,
    });
    // The global rows come first, then the rule's fields.
    sheet.add_rule(&app);
    assert_eq!(sheet.settings.rules.len(), 2);
    sheet.cursor = 4;
    sheet.cycle(&app, 1);
    assert_eq!(sheet.settings.rules[0].bot_id.as_deref(), Some("b"), "the first bot in name order");
    sheet.cursor = 5;
    sheet.cycle(&app, 1);
    assert_eq!(sheet.settings.rules[0].event, "needsInput");
    // A daily summary adds its hour row and holds alerts instead of pushing each one.
    sheet.cursor = 3;
    sheet.cycle(&app, 1);
    assert_eq!(sheet.settings.digest, "daily");
    assert!(sheet.rows().contains(&NotifyRow::DigestHour));
    // The last field of the first rule removes that whole rule.
    sheet.cursor = sheet.rows().iter().position(|row| *row == NotifyRow::Rule(0, NotifyField::Enabled)).unwrap();
    assert_eq!(sheet.selected_rule(), Some(0));
    sheet.delete_rule();
    assert_eq!(sheet.settings.rules.len(), 1);

    app.overlays.push(Overlay::Notifications(Box::new(sheet)));
    let mut terminal = Terminal::new(TestBackend::new(110, 36)).expect("terminal");
    terminal.draw(|frame| crate::tui::view::draw(frame, &mut app)).expect("the notification sheet draws");
    let text: String = terminal.backend().buffer().content().iter().map(ratatui::buffer::Cell::symbol).collect();
    assert!(text.contains("Notification rules") && text.contains("Summary at") && text.contains("Rule 1"), "{text}");
    app.on_key(KeyEvent::from(KeyCode::Esc));
    assert!(app.overlays.is_empty());
}

#[tokio::test]
async fn offline_routines_and_drafts_open_the_conflict_sheet_and_write_a_choice() {
    use crossterm::event::{KeyCode, KeyEvent};
    use ratatui::{Terminal, backend::TestBackend};
    let mut app = test_app();
    // What the terminal wrote while the computer was away: a routine and a draft.
    app.queue_routine_offline("b", "n1", "Nightly", json!({"botId": "b", "name": "Nightly", "instruction": "Ship it"}));
    app.queue_draft_offline("b", 4, "typed offline");
    assert_eq!(app.offline.queue().len(), 2);
    // The host says the routine's name already exists and the draft was edited elsewhere.
    app.offline_reconciled(&json!({"results": [
        {"id": "routine:n1", "kind": "routine", "status": "conflict",
            "result": {"reason": "A routine with this name already exists.", "routine": {"name": "Nightly", "instruction": "Old"}}},
        {"id": "draft:b", "kind": "draft", "status": "conflict",
            "result": {"reason": "Another device edited this draft.", "draft": "theirs"}}
    ]}));
    let Some(Overlay::OfflineConflicts(sheet)) = app.overlays.last() else { panic!("the conflict sheet opens") };
    assert_eq!(sheet.conflicts.len(), 2);
    assert_eq!(sheet.current().expect("the first conflict").kind, "routine");
    // Keep the computer's routine; the sheet then shows the draft.
    app.on_key(KeyEvent::from(KeyCode::Right));
    app.on_key(KeyEvent::from(KeyCode::Enter));
    let Some(Overlay::OfflineConflicts(sheet)) = app.overlays.last() else { panic!("still open on the draft") };
    assert_eq!(sheet.conflicts.len(), 1);
    assert_eq!(sheet.current().expect("the draft").kind, "draft");
    // The sheet draws without panicking.
    let mut terminal = Terminal::new(TestBackend::new(100, 30)).expect("terminal");
    terminal.draw(|frame| crate::tui::view::draw(frame, &mut app)).expect("draw the conflict sheet");
    app.on_key(KeyEvent::from(KeyCode::Esc));
    assert!(app.offline.queue().is_empty(), "an answered conflict leaves the queue");
}

#[tokio::test]
async fn the_notification_sheet_reads_the_saved_document_and_pending_summary() {
    use crate::tui::manage::NotifySheet;
    let mut app = test_app();
    app.overlays.push(Overlay::Notifications(Box::new(NotifySheet::new())));
    app.notifications_loaded(&json!({
        "settings": {"timezone": "Europe/Madrid", "quietStart": 1320, "quietEnd": 480,
            "digest": "daily", "digestHour": 8,
            "rules": [{"id": "r1", "botId": "b", "event": "failed", "channel": "off", "enabled": true}]},
        "pending": [{"botId": "b", "botName": "Builder", "kind": "done", "title": "Tests", "body": "", "at": 1}]
    }));
    let Some(Overlay::Notifications(sheet)) = app.overlays.last() else { panic!("the sheet stays open") };
    assert_eq!((sheet.settings.timezone.as_str(), sheet.settings.digest_hour), ("Europe/Madrid", 8));
    assert_eq!(sheet.pending, 1);
    assert!(sheet.rows().contains(&crate::tui::manage::NotifyRow::DigestHour));
    assert!(sheet.rows().contains(&crate::tui::manage::NotifyRow::PreviewSummary), "a held alert offers its preview");
    assert_eq!(sheet.settings.rules.first().expect("one rule").channel, "off");
}

#[tokio::test]
async fn the_webhook_sheet_lists_edits_and_removes_one_subscription_at_a_time() {
    use crate::tui::manage::{KINDS, Reply, WebhookMode};
    use crossterm::event::{KeyCode, KeyEvent};
    use ratatui::{Terminal, backend::TestBackend};
    let mut app = test_app();
    app.open_webhooks();
    assert!(matches!(app.overlays.last(), Some(Overlay::Webhooks(_))), "the sheet opens");
    // The host answers with two subscriptions: the list opens, the first selected.
    let answer = json!({
        "subscriptions": [
            {"id": "one", "url": "https://example.com/one", "events": ["entry"], "secret": true, "lastDelivery": null},
            {"id": "two", "url": "https://example.com/two", "events": ["approval", "report"], "secret": true,
             "lastDelivery": {"state": "failed", "at": 1, "httpStatus": 500}}
        ],
        "kinds": KINDS,
        "url": "https://example.com/one", "events": ["entry"], "secret": true, "lastDelivery": null
    });
    app.on_sheet_reply(Reply::Webhooks, Ok(answer));
    let Some(Overlay::Webhooks(sheet)) = app.overlays.last() else { panic!("the sheet stays open") };
    assert_eq!(sheet.mode, WebhookMode::List);
    // Down selects the second; `e` opens its form, and its saved secret need not be retyped.
    app.on_key(KeyEvent::from(KeyCode::Down));
    app.on_key(KeyEvent::from(KeyCode::Char('e')));
    let Some(Overlay::Webhooks(sheet)) = app.overlays.last() else { panic!("the sheet stays open") };
    assert_eq!(sheet.mode, WebhookMode::Form);
    assert_eq!(sheet.editing.as_deref(), Some("two"));
    assert_eq!(sheet.url.text, "https://example.com/two");
    assert!(sheet.can_save());
    let mut terminal = Terminal::new(TestBackend::new(120, 34)).expect("terminal");
    terminal.draw(|frame| crate::tui::view::draw(frame, &mut app)).expect("the webhook sheet draws");
    let text: String = terminal.backend().buffer().content().iter().map(ratatui::buffer::Cell::symbol).collect();
    assert!(text.contains("Event webhooks") && text.contains("Problem reports"), "{text}");
    // Esc leaves the form for the list, and the next Esc closes the sheet.
    app.on_key(KeyEvent::from(KeyCode::Esc));
    assert!(matches!(app.overlays.last(), Some(Overlay::Webhooks(_))), "the list stays open");
    app.on_key(KeyEvent::from(KeyCode::Esc));
    assert!(app.overlays.is_empty());
}

#[tokio::test]
async fn removing_a_webhook_asks_for_confirmation_first() {
    use crate::tui::manage::{KINDS, Reply};
    use crossterm::event::{KeyCode, KeyEvent};
    let mut app = test_app();
    app.open_webhooks();
    app.on_sheet_reply(
        Reply::Webhooks,
        Ok(json!({
            "subscriptions": [{"id": "one", "url": "https://example.com/one", "events": ["entry"], "secret": true}],
            "kinds": KINDS
        })),
    );
    app.on_key(KeyEvent::from(KeyCode::Char('x')));
    let Some(Overlay::Webhooks(sheet)) = app.overlays.last() else { panic!("the sheet stays open") };
    assert_eq!(sheet.confirm.as_deref(), Some("one"), "x asks before removing");
    // Any key that is not `y` cancels the removal and leaves the webhook in place.
    app.on_key(KeyEvent::from(KeyCode::Char('n')));
    let Some(Overlay::Webhooks(sheet)) = app.overlays.last() else { panic!("the sheet stays open") };
    assert!(sheet.confirm.is_none());
}

#[tokio::test]
async fn the_notification_sheet_shows_a_device_override_and_previews_the_summary() {
    use crate::tui::manage::{DeviceField, NotifyRow, NotifySheet};
    use crossterm::event::{KeyCode, KeyEvent};
    let mut app = test_app();
    app.bots.insert("b".into(), Bot::parse(&json!({"id": "b", "name": "Builder"})).expect("valid bot"));
    app.overlays.push(Overlay::Notifications(Box::new(NotifySheet::new())));
    app.notifications_loaded(&json!({
        "settings": {"timezone": "Asia/Taipei", "digest": "daily", "digestHour": 8,
            "rules": [], "deviceRules": [{"device": "phone", "name": "iPhone", "channel": "off"}]},
        "pending": [
            {"botId": "b", "botName": "Builder", "kind": "done", "title": "Tests", "body": "All green", "at": 1},
            {"botId": "b", "botName": "Builder", "kind": "failed", "title": "Build", "body": "One failed", "at": 2}
        ],
        "devices": [{"key": "phone", "name": "iPhone"}, {"key": "tablet", "name": "iPad"}]
    }));
    let Some(Overlay::Notifications(sheet)) = app.overlays.last() else { panic!("the sheet stays open") };
    assert!(sheet.rows().contains(&NotifyRow::Device(0)));
    // Open the device sheet on its override and cycle its channel Off → Shared.
    sheet.cursor = sheet.rows().iter().position(|row| *row == NotifyRow::Device(0)).unwrap();
    app.on_key(KeyEvent::from(KeyCode::Enter));
    assert!(matches!(app.overlays.last(), Some(Overlay::DeviceRules(_))), "the device sheet opens");
    app.on_key(KeyEvent::from(KeyCode::Right));
    // Back to the rules sheet; the override's channel moved off Off.
    app.on_key(KeyEvent::from(KeyCode::Esc));
    let Some(Overlay::Notifications(sheet)) = app.overlays.last() else { panic!("back on the rules sheet") };
    assert_ne!(sheet.settings.device_rules[0].channel, "off");
    let _ = DeviceField::Channel;
    // The preview opens from its own row and names the bots.
    sheet.cursor = sheet.rows().iter().position(|row| *row == NotifyRow::PreviewSummary).unwrap();
    app.on_key(KeyEvent::from(KeyCode::Enter));
    let Some(Overlay::DigestPreview(preview)) = app.overlays.last() else { panic!("the preview opens") };
    assert_eq!(preview.lines, ["One failed", "All green"]);
    app.on_key(KeyEvent::from(KeyCode::Esc));
    assert!(matches!(app.overlays.last(), Some(Overlay::Notifications(_))));
}

#[tokio::test]
async fn the_rules_sheet_opens_edits_reorders_and_draws() {
    use crossterm::event::{KeyCode, KeyEvent};
    use ratatui::{Terminal, backend::TestBackend};
    let mut app = test_app();
    let bot = json!({"id": "b", "name": "Bot", "approvalRules": [{"pattern": "git *", "decision": "allow"}]});
    app.bots.insert("b".into(), Bot::parse(&bot).expect("valid bot"));
    app.selected = Some("b".into());
    app.open_rules();
    let Some(Overlay::Rules(sheet)) = app.overlays.last() else { panic!("the rules sheet opens") };
    assert_eq!((sheet.rules.len(), sheet.bot_name.as_str()), (1, "Bot"));
    // Add a rule, type its pattern, keep it; then move it first.
    app.on_key(KeyEvent::from(KeyCode::Char('a')));
    for c in "rm *".chars() {
        app.on_key(KeyEvent::from(KeyCode::Char(c)));
    }
    app.on_key(KeyEvent::from(KeyCode::Enter));
    app.on_key(KeyEvent::from(KeyCode::Char('K')));
    let Some(Overlay::Rules(sheet)) = app.overlays.last() else { panic!("still open") };
    assert_eq!(sheet.rules.iter().map(|r| r.pattern.as_str()).collect::<Vec<_>>(), ["rm *", "git *"]);
    assert_eq!(sheet.body().as_array().map(Vec::len), Some(2));
    let mut terminal = Terminal::new(TestBackend::new(100, 30)).expect("terminal");
    terminal.draw(|frame| crate::tui::view::draw(frame, &mut app)).expect("the sheet draws");
    let text: String = terminal.backend().buffer().content().iter().map(ratatui::buffer::Cell::symbol).collect();
    assert!(text.contains("Approval rules") && text.contains("rm *"), "{text}");
    app.on_key(KeyEvent::from(KeyCode::Esc));
    assert!(app.overlays.is_empty());
}

#[tokio::test]
async fn m_in_a_files_history_asks_for_the_next_page_from_the_host() {
    use crossterm::event::{KeyCode, KeyEvent};
    let mut app = test_app();
    app.bots.insert("b".into(), Bot::parse(&json!({"id": "b", "name": "Bot"})).expect("a bot"));
    app.selected = Some("b".into());
    app.open_computer_panel();
    let Some(Overlay::Computer(mut sheet)) = app.overlays.pop() else { panic!("the sheet opens") };
    sheet.tab = 1;
    sheet.busy = false;
    sheet.history_path = "notes.md".into();
    sheet.history =
        Some(json!({"path": "notes.md", "events": [{"action": "uploaded", "size": 1}], "total": 3, "next": 1}));
    // `m` schedules a request; the page already on screen stays until the host answers.
    if let Some(Overlay::Computer(back)) = app.computer_key(sheet, KeyEvent::from(KeyCode::Char('m'))) {
        assert!(back.history.is_some(), "the page already on screen stays while the next one loads");
        assert_eq!(back.history_before, 1, "the next page starts where the host said");
        assert!(back.busy, "the sheet waits for the host's page");
    }
}

#[tokio::test]
async fn a_history_page_appends_older_events_and_stops_at_the_end() {
    use crate::tui::manage::{ComputerReply, ComputerResult};
    use crossterm::event::{KeyCode, KeyEvent};
    let mut app = test_app();
    app.bots.insert("b".into(), Bot::parse(&json!({"id": "b", "name": "Bot"})).expect("a bot"));
    app.selected = Some("b".into());
    app.open_computer_panel();
    let Some(Overlay::Computer(mut sheet)) = app.overlays.pop() else { panic!("the sheet opens") };
    sheet.tab = 1;
    sheet.busy = false;
    sheet.history_before = 1;
    sheet.history_path = "notes.md".into();
    sheet.history =
        Some(json!({"path": "notes.md", "events": [{"action": "uploaded", "size": 6}], "total": 2, "next": 1}));
    let scope = sheet.scope.clone();
    // The client asked for the page after the one it already had (a second request on the sheet).
    sheet.request = 2;
    app.overlays.push(Overlay::Computer(sheet));
    let reply = ComputerReply(scope, 2, ComputerResult::History);
    app.computer_reply(
        &reply,
        Ok(json!({"path": "notes.md", "events": [{"action": "renamed", "size": 2}], "total": 2,
        "next": Value::Null})),
    );
    let Some(Overlay::Computer(sheet)) = app.overlays.pop() else { panic!("the sheet stays open") };
    let events = sheet.history.as_ref().and_then(|history| history["events"].as_array()).expect("the merged page");
    assert_eq!(events.len(), 2, "the older page appends to the one on screen");
    assert!(sheet.history.as_ref().and_then(|history| history["next"].as_u64()).is_none());
    if let Some(Overlay::Computer(back)) = app.computer_key(sheet, KeyEvent::from(KeyCode::Char('m'))) {
        assert_eq!(back.notice.as_deref(), Some("That is the oldest change recorded"));
    }
}

#[tokio::test]
async fn c_on_a_terminal_copies_the_output_and_says_so() {
    use crossterm::event::{KeyCode, KeyEvent};
    let mut app = test_app();
    app.bots.insert("b".into(), Bot::parse(&json!({"id": "b", "name": "Bot"})).expect("a bot"));
    app.selected = Some("b".into());
    app.open_computer_panel();
    let Some(Overlay::Computer(mut sheet)) = app.overlays.pop() else { panic!("the sheet opens") };
    sheet.tab = 4;
    sheet.busy = false;
    sheet.terminal_tab = Some("t1".into());
    sheet.terminal_output = "hello".into();
    if let Some(Overlay::Computer(back)) = app.computer_key(sheet, KeyEvent::from(KeyCode::Char('c'))) {
        assert_eq!(back.notice.as_deref(), Some("Copied the terminal output"));
    }
}

#[tokio::test]
async fn shift_r_reconnects_the_terminal_from_the_hosts_scrollback() {
    use crossterm::event::{KeyCode, KeyEvent};
    let mut app = test_app();
    app.bots.insert("b".into(), Bot::parse(&json!({"id": "b", "name": "Bot"})).expect("a bot"));
    app.selected = Some("b".into());
    app.open_computer_panel();
    let Some(Overlay::Computer(mut sheet)) = app.overlays.pop() else { panic!("the sheet opens") };
    sheet.tab = 4;
    sheet.busy = false;
    sheet.terminal_tab = Some("t1".into());
    sheet.terminal_output = "stale".into();
    if let Some(Overlay::Computer(back)) = app.computer_key(sheet, KeyEvent::from(KeyCode::Char('R'))) {
        assert!(back.terminal_output.is_empty(), "reconnect asks for the whole buffer again");
        assert_eq!(back.terminal_tab.as_deref(), Some("t1"));
    }
}

#[tokio::test]
async fn k_opens_the_retention_field_prefilled_with_the_saved_policy() {
    use crossterm::event::{KeyCode, KeyEvent};
    let mut app = test_app();
    app.bots.insert("b".into(), Bot::parse(&json!({"id": "b", "name": "Bot"})).expect("a bot"));
    app.selected = Some("b".into());
    app.open_computer_panel();
    let Some(Overlay::Computer(mut sheet)) = app.overlays.pop() else { panic!("the sheet opens") };
    sheet.tab = 2;
    sheet.busy = false;
    sheet.snapshot_retention = json!({"keep": 12, "days": 30, "archiveBytes": 40});
    if let Some(Overlay::Computer(back)) = app.computer_key(sheet, KeyEvent::from(KeyCode::Char('k'))) {
        assert_eq!(back.mode, crate::tui::manage::ComputerMode::SnapshotRetention);
        assert_eq!(back.retention.text, "12 30");
    } else {
        panic!("the sheet stays open");
    }
}

#[test]
fn tui_copy_and_host_search_read_the_same_terminal_text() {
    // The TUI's copy and the host's terminal search must agree on what one terminal says, or a
    // person copies a line search cannot find (or the reverse).
    let raw = "\u{1b}[32mhello\u{1b}[0m\r\nworld\r\n";
    let copied: String = raw.chars().filter(|c| !c.is_control() || *c == '\n' || *c == '\t').collect();
    let searched = crate::computer::shells::visible_text(raw);
    assert_eq!(copied.lines().collect::<Vec<_>>(), searched.lines().collect::<Vec<_>>());
    assert_eq!(copied, "hello\nworld\n");
}
