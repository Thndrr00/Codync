//! Keys in the pickers: go-to, actions and folders.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use serde_json::json;

use super::super::manage::{AnalyticsSheet, Reply};
use super::{
    ACTIONS, Action, After, App, Bot, ConfirmAct, Dir, DraftConflict, Editor, FILTERS, FolderPicker, Goto, GotoItem,
    Overlay, PairCode, Palette, contains, fuzzy,
};

impl App {
    pub fn goto_items(&self, g: &Goto) -> Vec<GotoItem> {
        let q = g.query.text.trim();
        let want = FILTERS[g.filter].1;
        let mut bots: Vec<&Bot> = self
            .bots
            .values()
            .filter(|b| want.is_none_or(|m| b.mark() == m))
            .filter(|b| fuzzy(q, &[&b.name, &b.backend]) || contains(q, &[&b.cwd, &b.last_message]))
            .collect();
        bots.sort_by(|a, b| {
            b.mark().priority().cmp(&a.mark().priority()).then(b.last_at.cmp(&a.last_at)).then(a.name.cmp(&b.name))
        });
        let mut items: Vec<GotoItem> = bots.into_iter().map(|b| GotoItem::Bot(b.id.clone())).collect();
        if want.is_none() {
            // First among the actions, so they show without scrolling past the long list.
            let unhide = super::super::l10n::tr("Unhide");
            let mut hidden: Vec<&Bot> =
                self.bots.values().filter(|b| b.hidden && fuzzy(q, &[&b.name, "Unhide", unhide.as_ref()])).collect();
            hidden.sort_by(|a, b| a.name.cmp(&b.name));
            items.extend(hidden.into_iter().map(|b| GotoItem::Unhide(b.id.clone())));
            items.extend(
                ACTIONS
                    .iter()
                    .filter(|(label, _, _)| {
                        let translated = super::super::l10n::tr(label);
                        fuzzy(q, &[label, translated.as_ref()])
                    })
                    .map(|(_, _, a)| GotoItem::Action(*a)),
            );
        }
        items
    }

    pub(in crate::tui) fn run_action(&mut self, a: Action) {
        match a {
            Action::NewBot => self.new_bot(),
            Action::NewGroup => self.new_group(),
            Action::Market => self.open_market(),
            Action::Memory => self.open_memory(),
            Action::Details => self.open_routines(),
            Action::Documents => self.open_documents(),
            Action::Computer => self.open_computer_panel(),
            Action::Library => self.open_library(),
            Action::Studio => self.open_studio(),
            Action::DesignProjects => self.open_design_projects(),
            Action::BrandKits => self.open_brand_kits(),
            Action::Services => self.open_services(),
            Action::Privacy => self.open_privacy(),
            Action::SecurityCenter => self.open_security_center(),
            Action::Subscription => self.open_subscription(),
            Action::Health => self.open_health(),
            Action::AccountArchive => self.open_account_archive(),
            Action::Backup => self.open_backup(),
            Action::Team => self.open_team(),
            Action::RefreshAgents => self.call("refreshBackends", json!({}), After::Backends),
            Action::Pair => self.open_pair(),
            Action::Network => self.open_network(),
            Action::Rules => self.open_rules(),
            Action::Notifications => self.open_notifications(),
            Action::Webhooks => self.open_webhooks(),
            Action::Offline => self.open_offline(),
            Action::Channels => self.open_channels(),
            Action::Beliefs => self.open_beliefs(),
            Action::Proposals => self.open_proposals(),
            Action::Demo => {
                if self.demo {
                    self.quit = true;
                } else {
                    self.demo_toggle = true;
                }
            }
            Action::Usage => {
                self.overlays.push(Overlay::Usage(0));
                self.call("weekSummary", json!({"days": 7}), After::Week);
            }
            Action::CheckUpdate => self.call("checkHostUpdate", json!({}), After::Update),
            Action::Analytics => self.toggle_analytics(),
            Action::AboutAnalytics => self.overlays.push(Overlay::Analytics(AnalyticsSheet::default())),
            Action::Report => self.open_report(),
            Action::Appearance(mode) => match super::super::appearance::select(mode) {
                Ok(()) => self.flash(&format!("Appearance: {}", mode.name())),
                Err(error) => self.flash(&format!("Couldn't save appearance: {error}")),
            },
            Action::Language => {
                let title = super::super::l10n::cycle_language();
                self.flash(title.as_ref());
            }
            Action::ImageProvider => self.call("imageProvider", json!({}), After::ImageProvider),
            Action::ImagePrompts => self.open_prompts(),
            Action::ThinkingDetails => self.flash(if super::super::details::toggle() {
                "Thinking details on: > unfolds a working bot's steps"
            } else {
                "Thinking details off"
            }),
            Action::Keys => self.overlays.push(Overlay::Help(Editor::default())),
        }
    }

    pub(super) fn overlay_key(&mut self, k: KeyEvent) {
        let Some(top) = self.overlays.pop() else { return };
        let depth = self.overlays.len();
        let keep = match top {
            Overlay::Computer(sheet) => self.computer_key(sheet, k),
            Overlay::McpTools(sheet) => self.mcp_tools_key(sheet, k),
            Overlay::RosterTools => self.roster_tools_key(k),
            Overlay::Palette(p) => self.palette_key(*p, k),
            Overlay::DraftConflict(c) => self.draft_conflict_key(c, k),
            Overlay::Goto(g) => self.goto_key(g, k),
            Overlay::Help(mut e) => {
                if k.code == KeyCode::Esc || k.code == KeyCode::Char('?') && e.text.is_empty() {
                    None
                } else {
                    if k.code != KeyCode::Char('/') || !e.text.is_empty() {
                        e.key(k);
                    }
                    Some(Overlay::Help(e))
                }
            }
            Overlay::Confirm(c) => match k.code {
                KeyCode::Enter => {
                    let changed = After::Sheet(Reply::Changed);
                    match &c.act {
                        ConfirmAct::Delete(id) => self.call("deleteBot", json!({"botId": id}), After::Nothing),
                        ConfirmAct::NewSession(id) => self.call("newSession", json!({"botId": id}), After::Nothing),
                        ConfirmAct::KeepHarnessMemory(id) => {
                            self.call("updateBot", json!({"id": id, "harnessMemory": true}), changed);
                        }
                        ConfirmAct::DeleteRoutine(bot, id) => {
                            self.call("deleteRoutine", json!({"botId": bot, "id": id}), changed);
                        }
                        ConfirmAct::RotateRoutineKey(bot, id) => self.call(
                            "routineWebhook",
                            json!({"botId": bot, "id": id, "rotate": true}),
                            After::Sheet(Reply::Webhook),
                        ),
                        ConfirmAct::RemoveConnector(id) => self.call("removeConnector", json!({"id": id}), changed),
                        ConfirmAct::RemoveSkill(id) => self.call("removeSkill", json!({"id": id}), changed),
                        ConfirmAct::DeleteArtifact(bot, id) => {
                            self.call("deleteArtifact", json!({"botId": bot, "artifactId": id}), changed);
                        }
                        ConfirmAct::RestoreArtifact(bot, id, at) => {
                            self.call("restoreArtifact", json!({"botId": bot, "artifactId": id, "at": at}), changed);
                        }
                        ConfirmAct::RevokeArtifactLink(bot, id, link) => {
                            let reply = Reply::ArtifactLinkRevoked { bot: bot.clone(), artifact: id.clone() };
                            self.call(
                                "revokeArtifactLink",
                                json!({"botId": bot, "artifactId": id, "linkId": link}),
                                After::Sheet(reply),
                            );
                        }
                    }
                    None
                }
                KeyCode::Esc | KeyCode::Char('q') => None,
                _ => Some(Overlay::Confirm(c)),
            },
            Overlay::NewBot(n) => self.new_bot_key(n, k),
            Overlay::Folder(p) => self.folder_key(p, k),
            Overlay::Form(f) => self.form_key(f, k),
            Overlay::Group(g) => self.group_key(g, k),
            Overlay::Memory(m) => self.memory_key(m, k),
            Overlay::MemoryWorkbench(sheet) => self.memory_workbench_key(sheet, k),
            Overlay::Documents(sheet) => self.documents_key(sheet, k),
            Overlay::BotChat(c) => Self::bot_chat_key(c, k),
            Overlay::Routines(l) => self.routines_key(l, k),
            Overlay::RoutineTools(t) => self.routine_tools_key(t, k),
            Overlay::RoutineCalendar(c) => self.routine_calendar_key(c, k),
            Overlay::Routine(f) => self.routine_key(f, k),
            Overlay::Flow(f) => self.flow_key(f, k),
            Overlay::Library(l) => self.library_key(l, k),
            Overlay::Collections(c) => self.collections_key(c, k),
            Overlay::Review(r) => self.review_key(r, k),
            Overlay::Deck(d) => self.deck_key(d, k),
            Overlay::Versions(v) => self.versions_key(v, k),
            Overlay::PublicLinks(l) => self.links_key(l, k),
            Overlay::Comments(c) => self.comments_key(c, k),
            Overlay::Market(m) => self.market_key(m, k),
            Overlay::Agent(a) => self.agent_key(a, k),
            Overlay::Fields(f) => self.fields_key(f, k),
            Overlay::Skill(s) => self.skill_key(s, k),
            Overlay::Plugin(p) => self.plugin_key(p, k),
            Overlay::Prompts(p) => self.prompts_key(p, k),
            Overlay::Replies(s) => self.replies_key(s, k),
            Overlay::Attention(s) => self.attention_key(s, k),
            Overlay::Outline(s) => self.outline_key(s, k),
            Overlay::Branches(s) => self.branches_key(s, k),
            Overlay::BranchChat(s) => self.branch_chat_key(s, k),
            Overlay::Templates(s) => self.templates_key(s, k),
            Overlay::MessageEdit(s) => self.message_edit_key(s, k),
            Overlay::ThreadReply(s) => self.thread_reply_key(s, k),
            Overlay::Studio(s) => self.studio_key(s, k),
            Overlay::DesignProjects(p) => self.design_projects_key(p, k),
            Overlay::BrandKits(b) => self.brand_kits_key(b, k),
            Overlay::Services(s) => self.services_key(s, k),
            Overlay::Privacy(s) => self.privacy_key(s, k),
            Overlay::SecurityCenter(s) => self.security_center_key(s, k),
            Overlay::Subscription(s) => self.subscription_key(s, k),
            Overlay::Health(h) => self.health_key(h, k),
            Overlay::AccountArchive(s) => self.account_archive_key(s, k),
            Overlay::Backup(s) => self.backup_key(s, k),
            Overlay::Team(t) => self.team_key(t, k),
            Overlay::Analytics(s) => s.key(k),
            Overlay::Report(sheet) => self.report_key(sheet, k),
            Overlay::Network(n) => self.network_key(n, k),
            Overlay::Rules(s) => self.approval_rules_key(s, k),
            Overlay::Notifications(s) => self.notifications_key(s, k),
            Overlay::Webhooks(s) => self.webhooks_key(s, k),
            Overlay::DigestPreview(p) => self.digest_preview_key(p, k),
            Overlay::DeviceRules(s) => self.device_rules_key(s, k),
            Overlay::OfflineConflicts(s) => self.offline_conflicts_key(s, k),
            Overlay::Channels(s) => self.channels_key(s, k),
            Overlay::Beliefs(s) => self.beliefs_key(s, k),
            Overlay::Proposals(s) => self.proposals_key(s, k),
            Overlay::Always(s) => self.always_key(s, k),
            // A new code: after a failure, or in place of the one shown.
            Overlay::Pair(_) if k.code == KeyCode::Char('r') => {
                self.call("pairing", json!({}), After::Pairing);
                Some(Overlay::Pair(PairCode::Loading))
            }
            Overlay::LeadAgent(scroll) => {
                let (width, height) = crossterm::terminal::size().unwrap_or((80, 24));
                let max = super::super::view::lead_agent_scroll_max(width, height);
                match k.code {
                    KeyCode::Esc | KeyCode::Enter | KeyCode::Char('q' | 'I') => None,
                    KeyCode::Down | KeyCode::Char('j') => Some(Overlay::LeadAgent((scroll + 1).min(max))),
                    KeyCode::Up | KeyCode::Char('k') => Some(Overlay::LeadAgent(scroll.saturating_sub(1))),
                    _ => Some(Overlay::LeadAgent(scroll.min(max))),
                }
            }
            Overlay::Usage(scroll) => {
                let (_, height) = crossterm::terminal::size().unwrap_or((80, 24));
                let max = super::super::view::usage_scroll_max(self, height);
                match k.code {
                    KeyCode::Esc | KeyCode::Enter | KeyCode::Char('q' | 'U' | 'P') => None,
                    KeyCode::Down | KeyCode::Char('j') => Some(Overlay::Usage((scroll + 1).min(max))),
                    KeyCode::Up | KeyCode::Char('k') => Some(Overlay::Usage(scroll.saturating_sub(1))),
                    KeyCode::PageDown | KeyCode::Char(' ') => Some(Overlay::Usage((scroll + 10).min(max))),
                    KeyCode::PageUp => Some(Overlay::Usage(scroll.saturating_sub(10))),
                    _ => Some(Overlay::Usage(scroll)),
                }
            }
            o @ Overlay::Pair(_) => {
                if matches!(k.code, KeyCode::Esc | KeyCode::Enter | KeyCode::Char('q' | 'U' | 'P')) {
                    None
                } else {
                    Some(o)
                }
            }
        };
        if let Some(o) = keep {
            // Anything the handler opened stays on top of the overlay it came from.
            self.overlays.insert(depth.min(self.overlays.len()), o);
        }
    }

    /// One search across the host; Enter opens the row's chat, message, artifact or routine.
    fn palette_key(&mut self, mut p: Palette, k: KeyEvent) -> Option<Overlay> {
        match k.code {
            KeyCode::Esc => return None,
            KeyCode::Down => p.cursor = (p.cursor + 1).min(p.results.len().saturating_sub(1)),
            KeyCode::Up => p.cursor = p.cursor.saturating_sub(1),
            KeyCode::Enter => {
                if let Some(action) = p.results.get(p.cursor).map(|row| row["action"].clone()) {
                    self.run_palette_action(&action);
                }
                return None;
            }
            _ => {
                let before = p.query.text.clone();
                p.query.key(k);
                if p.query.text != before {
                    p.loading = true;
                    self.search_palette(&p.query.text);
                }
            }
        }
        Some(Overlay::Palette(Box::new(p)))
    }

    /// Keeps this terminal's draft or takes the computer's copy.
    fn draft_conflict_key(&mut self, mut c: DraftConflict, k: KeyEvent) -> Option<Overlay> {
        match k.code {
            KeyCode::Esc => None,
            KeyCode::Left | KeyCode::Right | KeyCode::Up | KeyCode::Down | KeyCode::Tab => {
                c.choice = usize::from(c.choice == 0);
                Some(Overlay::DraftConflict(c))
            }
            KeyCode::Enter => {
                if c.choice == 0 {
                    self.synced_drafts.insert(c.bot.clone(), c.local.clone());
                    // An explicit `null` base is the conflict resolver's forced write.
                    self.call(
                        "saveSyncedDraft",
                        json!({"botId": c.bot.clone(), "draft": c.local.clone(), "baseRev": null}),
                        After::DraftSaved(c.bot.clone()),
                    );
                    Some(Overlay::DraftConflict(c))
                } else {
                    self.drafts.insert(c.bot.clone(), Editor::with(&c.remote));
                    self.synced_drafts.insert(c.bot.clone(), c.remote);
                    self.synced_revisions.insert(c.bot.clone(), c.remote_rev);
                    self.draft_conflicts.remove(&c.bot);
                    None
                }
            }
            _ => Some(Overlay::DraftConflict(c)),
        }
    }

    fn run_palette_action(&mut self, action: &serde_json::Value) {
        let kind = action["kind"].as_str().unwrap_or_default();
        if let Some(bot) = action["botId"].as_str() {
            self.select(bot);
        }
        match kind {
            "openBot" => self.focus = super::Focus::Chat,
            "openMessage" => {
                if let Some(id) = action["entryId"].as_str() {
                    self.reveal_message(id);
                }
            }
            "openArtifact" => {
                let Some(artifact) = action["artifactId"].as_str() else { return };
                let selected = self.selected.clone().unwrap_or_default();
                self.open_library();
                if let Some(Overlay::Library(library)) = self.overlays.last_mut()
                    && library.bot == selected
                {
                    library.focus = Some(artifact.to_owned());
                }
            }
            "openRoutine" => {
                let Some(routine) = action["routineId"].as_str() else { return };
                let selected = self.selected.clone().unwrap_or_default();
                self.open_routines();
                if let Some(Overlay::Routines(list)) = self.overlays.last_mut()
                    && list.bot == selected
                {
                    list.focus = Some(routine.to_owned());
                }
            }
            "openFile" => {
                if let Some(path) = action["path"].as_str() {
                    self.flash(&format!("File: {path}"));
                }
            }
            "openSettings" => self.open_palette_setting(action["settingsId"].as_str().unwrap_or_default()),
            _ => {}
        }
    }

    /// The settings the terminal can show open their sheet; the rest say where they live.
    fn open_palette_setting(&mut self, id: &str) {
        match id {
            "approval" => self.run_action(Action::Rules),
            "access" | "privacy" => self.run_action(Action::Computer),
            "usage" => self.run_action(Action::Usage),
            "updates" => self.run_action(Action::CheckUpdate),
            "analytics" => self.run_action(Action::AboutAnalytics),
            "notifications" => self.open_notifications(),
            "report" => self.open_report(),
            "subscription" => self.open_subscription(),
            "brand" => self.open_brand_kits(),
            "team" => self.open_team(),
            "webhooks" => self.open_webhooks(),
            "voice" => self.flash("Voice runs in the Codync apps; this terminal uses text."),
            "appearance" => self.flash("The terminal follows its own light or dark theme."),
            _ => {}
        }
    }

    /// Puts a message under the reader's eye, or says it is outside the loaded window.
    fn reveal_message(&mut self, id: &str) {
        let Some(bot) = self.selected.clone() else { return };
        let Some(list) = self.entries.get(&bot) else { return };
        let messages: Vec<&super::Entry> = list.values().filter(|entry| entry.kind != super::Kind::Notice).collect();
        if let Some(index) = messages.iter().position(|entry| entry.id == id) {
            self.chat_scroll = messages.len().saturating_sub(index + 1);
            self.focus = super::Focus::Chat;
            self.typing = false;
        } else {
            self.flash("That message is outside the loaded history. Open its chat and scroll up.");
        }
    }

    fn goto_key(&mut self, mut g: Goto, k: KeyEvent) -> Option<Overlay> {
        let items_len = self.goto_items(&g).len();
        match k.code {
            KeyCode::Esc => return None,
            KeyCode::Tab => {
                g.filter = (g.filter + 1) % FILTERS.len();
                g.cursor = 0;
            }
            KeyCode::BackTab => {
                g.filter = (g.filter + FILTERS.len() - 1) % FILTERS.len();
                g.cursor = 0;
            }
            KeyCode::Down => g.cursor = (g.cursor + 1).min(items_len.saturating_sub(1)),
            KeyCode::Up => g.cursor = g.cursor.saturating_sub(1),
            KeyCode::Char('n' | 'j') if k.modifiers.contains(KeyModifiers::CONTROL) => {
                g.cursor = (g.cursor + 1).min(items_len.saturating_sub(1));
            }
            KeyCode::Char('p') if k.modifiers.contains(KeyModifiers::CONTROL) => g.cursor = g.cursor.saturating_sub(1),
            KeyCode::Enter => {
                let items = self.goto_items(&g);
                match items.get(g.cursor) {
                    Some(GotoItem::Bot(id)) => {
                        let id = id.clone();
                        self.select(&id);
                        self.start_typing();
                    }
                    Some(GotoItem::Action(a)) => self.run_action(*a),
                    Some(GotoItem::Unhide(id)) => {
                        self.call("updateBot", json!({"id": id, "hidden": false}), After::Nothing);
                    }
                    None => {}
                }
                return None;
            }
            _ => {
                if g.query.key(k) {
                    g.cursor = 0;
                }
            }
        }
        Some(Overlay::Goto(g))
    }

    pub(super) fn open_folder(&mut self, start: &str) {
        self.overlays.push(Overlay::Folder(FolderPicker {
            path: start.to_owned(),
            parent: None,
            dirs: vec![],
            query: Editor::default(),
            cursor: 0,
            error: None,
        }));
        let body = if start.is_empty() { json!({}) } else { json!({"path": start}) };
        self.call("listDirs", body, After::Dirs);
    }

    pub fn folder_matches(p: &FolderPicker) -> Vec<&Dir> {
        p.dirs.iter().filter(|d| fuzzy(&p.query.text, &[&d.name])).collect()
    }

    fn folder_key(&mut self, mut p: FolderPicker, k: KeyEvent) -> Option<Overlay> {
        let matches: Vec<Dir> = Self::folder_matches(&p).into_iter().cloned().collect();
        match k.code {
            KeyCode::Esc => return None,
            KeyCode::Down => p.cursor = (p.cursor + 1).min(matches.len().saturating_sub(1)),
            KeyCode::Up => p.cursor = p.cursor.saturating_sub(1),
            KeyCode::Right | KeyCode::Tab => {
                if let Some(d) = matches.get(p.cursor) {
                    let path = d.path.clone();
                    self.call("listDirs", json!({"path": path}), After::Dirs);
                }
            }
            KeyCode::Left | KeyCode::Backspace if p.query.text.is_empty() => {
                if let Some(parent) = p.parent.clone() {
                    self.call("listDirs", json!({"path": parent}), After::Dirs);
                }
            }
            KeyCode::Enter => {
                // Enter on a highlighted child uses it; with nothing typed and no match, the current folder.
                let chosen = if p.query.text.is_empty() && k.modifiers.contains(KeyModifiers::ALT) {
                    p.path.clone()
                } else {
                    matches.get(p.cursor).map_or_else(|| p.path.clone(), |d| d.path.clone())
                };
                self.folder_chosen(chosen);
                return None;
            }
            KeyCode::Char('.') if p.query.text.is_empty() => {
                let chosen = p.path.clone();
                self.folder_chosen(chosen);
                return None;
            }
            _ => {
                if p.query.key(k) {
                    p.cursor = 0;
                }
            }
        }
        Some(Overlay::Folder(p))
    }

    fn folder_chosen(&mut self, path: String) {
        if let Some(Overlay::Form(f)) = self.overlays.last_mut() {
            f.cwd = path;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Bot, Editor, Goto, GotoItem, test_app};
    use serde_json::json;

    #[tokio::test]
    async fn the_palette_offers_to_unhide_hidden_bots() {
        let mut app = test_app();
        for (id, hidden) in [("shown", false), ("hidden", true)] {
            let bot = Bot::parse(&json!({"id": id, "name": id, "hidden": hidden})).expect("a bot with an id parses");
            app.bots.insert(id.into(), bot);
        }
        let g = Goto { query: Editor::default(), filter: 0, cursor: 0 };
        let unhide: Vec<String> = app
            .goto_items(&g)
            .into_iter()
            .filter_map(|i| match i {
                GotoItem::Unhide(id) => Some(id),
                _ => None,
            })
            .collect();
        assert_eq!(unhide, ["hidden"]);
    }
}
