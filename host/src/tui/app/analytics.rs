//! Usage analytics: the ^k toggle, `app_opened` and `screen_viewed`. Sharing is on unless turned off.
//! The TUI only talks to the host over its loopback API, so it can always decide for this computer.

use serde_json::{Value, json};

use super::{After, App, Overlay, TraceMode};
use crate::analytics::reported::{App as Reporter, Reported, Screen, Track};

/// What this run has reported: the launch, the screen on top, the conversation in view.
#[derive(Default)]
pub(super) struct Seen {
    opened: bool,
    screen: Option<Screen>,
    chat: Option<String>,
}

impl App {
    /// Every `hello`: keep the setting; the first one of this run also reports the launch.
    pub(super) fn analytics_hello(&mut self, v: &Value) {
        self.analytics = v["analytics"].as_bool();
        if self.seen.opened {
            return;
        }
        self.seen.opened = true;
        self.track(Reported::AppOpened { at_login: None });
    }

    /// Before each draw: `screen_viewed` for a screen just opened, and for each conversation
    /// opened (hiding one lets its next opening count).
    pub(in crate::tui) fn report_screen(&mut self) {
        if !self.seen.opened {
            return;
        }
        let screen = self.screen_on_top();
        if screen != self.seen.screen {
            self.seen.screen = screen;
            if let Some(screen) = screen {
                self.track(Reported::ScreenViewed { screen });
            }
        }
        // The full trace covers the conversation like a pushed screen: coming back isn't an opening.
        if self.trace == TraceMode::Full {
            return;
        }
        let chat = self.selected.clone().filter(|_| self.chat_visible());
        if chat.is_some() && chat != self.seen.chat {
            self.track(Reported::ScreenViewed { screen: Screen::Chat });
        }
        self.seen.chat = chat;
    }

    /// The screen the user is on, other than the conversation: the topmost overlay that is
    /// one, else the full trace. Every overlay says where it belongs; nothing falls through.
    fn screen_on_top(&self) -> Option<Screen> {
        let overlay = self.overlays.iter().rev().find_map(|o| match o {
            Overlay::Usage(_) => Some(Screen::Usage),
            Overlay::Pair(_) => Some(Screen::Pairing),
            Overlay::Network(_) => Some(Screen::Network),
            Overlay::Memory(_) | Overlay::MemoryWorkbench(_) | Overlay::Beliefs(_) => Some(Screen::Memory),
            Overlay::Library(_)
            | Overlay::Deck(_)
            | Overlay::Versions(_)
            | Overlay::PublicLinks(_)
            | Overlay::Collections(_)
            | Overlay::Comments(_)
            | Overlay::Review(_) => Some(Screen::Library),
            Overlay::Routines(_)
            | Overlay::RoutineTools(_)
            | Overlay::Flow(_)
            | Overlay::RoutineCalendar(_)
            | Overlay::Routine(_)
            | Overlay::Proposals(_) => Some(Screen::Routines),
            Overlay::Market(_) => Some(Screen::Marketplace),
            Overlay::Help(_) => Some(Screen::Help),
            Overlay::Form(_)
            | Overlay::Group(_)
            | Overlay::Rules(_)
            | Overlay::Always(_)
            | Overlay::LeadAgent(_)
            | Overlay::Channels(_)
            | Overlay::NewBot(_)
            | Overlay::Folder(_)
            | Overlay::Fields(_)
            | Overlay::Agent(_)
            | Overlay::Skill(_)
            | Overlay::Plugin(_)
            | Overlay::RosterTools => Some(Screen::BotDetails),
            Overlay::BotChat(_)
            | Overlay::Outline(_)
            | Overlay::Branches(_)
            | Overlay::BranchChat(_)
            | Overlay::DraftConflict(_) => Some(Screen::Chat),
            Overlay::Computer(_) | Overlay::Services(_) => Some(Screen::Computers),
            Overlay::Backup(_) | Overlay::AccountArchive(_) => Some(Screen::Account),
            Overlay::Privacy(_) | Overlay::SecurityCenter(_) | Overlay::Health(_) | Overlay::McpTools(_) => {
                Some(Screen::Settings)
            }
            // Each of the newer surfaces is reported as itself, so its use can be told apart.
            Overlay::Attention(_) => Some(Screen::Attention),
            Overlay::Replies(_) => Some(Screen::Replies),
            Overlay::Team(_) => Some(Screen::Team),
            Overlay::Studio(_) => Some(Screen::Studio),
            Overlay::DesignProjects(_) => Some(Screen::DesignProjects),
            Overlay::BrandKits(_) => Some(Screen::BrandKits),
            Overlay::Prompts(_) => Some(Screen::Prompts),
            Overlay::Documents(_) => Some(Screen::Documents),
            Overlay::Subscription(_) => Some(Screen::Account),
            Overlay::Notifications(_) | Overlay::Report(_) => Some(Screen::Settings),
            // Transient pickers, dialogs and sheets: the screen under them stays the one in view.
            Overlay::Palette(_) | Overlay::Goto(_) | Overlay::Confirm(_) | Overlay::Analytics(_) => None,
        });
        overlay.or_else(|| (self.trace == TraceMode::Full).then_some(Screen::Trace))
    }

    fn track(&self, event: Reported) {
        self.call("track", Track::body(Reporter::Tui, event), After::Tracked);
    }

    /// ^k → Share usage analytics: flips it.
    pub(super) fn toggle_analytics(&mut self) {
        if let Some(on) = self.analytics {
            self.call("setAnalytics", json!({"enabled": !on}), After::Analytics);
        }
    }

    pub(super) fn analytics_set(&mut self, v: &Value) {
        self.analytics = v["enabled"].as_bool();
        self.flash(if self.analytics == Some(true) {
            "Sharing usage analytics"
        } else {
            "Not sharing usage analytics"
        });
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Width, test_app};
    use super::*;

    #[tokio::test]
    async fn the_new_surfaces_report_a_screen_instead_of_nothing() {
        let mut app = test_app();
        app.seen.opened = true;
        let surfaces = [
            (Overlay::Privacy(crate::tui::manage::Privacy { data: None, error: None, scroll: 0 }), Screen::Settings),
            (
                Overlay::Team(crate::tui::manage::Team {
                    data: None,
                    error: None,
                    scroll: 0,
                    pick: 0,
                    draft: None,
                    page: crate::tui::manage::TeamPage::Room,
                    audit_kind: "",
                    board_sort: "updated",
                }),
                Screen::Team,
            ),
            (
                Overlay::Attention(Box::new(super::super::attention::Inbox {
                    items: None,
                    snoozed_count: 0,
                    error: None,
                    busy: false,
                    cursor: 0,
                    picked: Default::default(),
                    kind: 0,
                    bot: 0,
                    age: 0,
                    snoozed: false,
                    failures: Vec::new(),
                })),
                Screen::Attention,
            ),
            (
                Overlay::Replies(super::super::replies::Replies {
                    bot: "b1".into(),
                    items: None,
                    error: None,
                    busy: false,
                    cursor: 0,
                    editing: false,
                    id: None,
                    name: Default::default(),
                    text: Default::default(),
                    global: false,
                    field: 0,
                }),
                Screen::Replies,
            ),
            (Overlay::Prompts(crate::tui::manage::Prompts { items: None, cursor: 0, error: None }), Screen::Prompts),
            (
                Overlay::BrandKits(crate::tui::manage::BrandKits { kits: None, error: None, scroll: 0 }),
                Screen::BrandKits,
            ),
            (
                Overlay::DesignProjects(crate::tui::manage::DesignProjects { projects: None, error: None, scroll: 0 }),
                Screen::DesignProjects,
            ),
            (
                Overlay::Studio(crate::tui::manage::Studio {
                    overview: None,
                    error: None,
                    scroll: 0,
                    request: None,
                    history: Vec::new(),
                }),
                Screen::Studio,
            ),
            (Overlay::RosterTools, Screen::BotDetails),
            (
                Overlay::AccountArchive(crate::tui::manage::AccountArchive {
                    path: Default::default(),
                    preview: None,
                    report: None,
                    error: None,
                    scroll: 0,
                    keep_both: false,
                    confirm: false,
                    busy: false,
                }),
                Screen::Account,
            ),
        ];
        for (overlay, screen) in surfaces {
            app.overlays.clear();
            app.overlays.push(overlay);
            app.report_screen();
            assert_eq!(app.seen.screen, Some(screen), "a surface is reported, never left out");
        }
    }

    #[tokio::test]
    async fn screens_count_as_they_open_and_chats_as_the_bot_changes() {
        let mut app = test_app();
        app.overlays.push(Overlay::Usage(0));
        app.report_screen();
        assert_eq!(app.seen.screen, None, "nothing before the first hello");
        app.seen.opened = true;
        app.report_screen();
        assert_eq!(app.seen.screen, Some(Screen::Usage));
        app.overlays.push(Overlay::Analytics(crate::tui::manage::AnalyticsSheet::default()));
        app.report_screen();
        assert_eq!(app.seen.screen, Some(Screen::Usage), "a sheet over it isn't a screen");

        app.overlays.clear();
        app.trace = TraceMode::Full;
        app.report_screen();
        assert_eq!(app.seen.screen, Some(Screen::Trace));

        app.trace = TraceMode::Off;
        (app.width, app.selected) = (Width::Wide, Some("a".into()));
        app.report_screen();
        assert_eq!((app.seen.screen, app.seen.chat.as_deref()), (None, Some("a")));
        app.selected = Some("b".into());
        app.report_screen();
        assert_eq!(app.seen.chat.as_deref(), Some("b"));

        app.trace = TraceMode::Full;
        app.report_screen();
        assert_eq!(app.seen.chat.as_deref(), Some("b"), "the full trace only covers the conversation");
        app.trace = TraceMode::Off;
        (app.width, app.chat_page) = (Width::Narrow, false);
        app.report_screen();
        assert_eq!(app.seen.chat, None, "back to the list lets reopening the same bot count");
        app.chat_page = true;
        app.report_screen();
        assert_eq!(app.seen.chat.as_deref(), Some("b"));
    }
}
