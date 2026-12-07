//! Replies to the sheets' commands.

use serde_json::{Value, json};

use super::super::app::{After, AgentModel, App, Entry, Overlay, Toggle};
use super::{Market, MemoryMode, Reply, Shell, Submit, open_browser, s};
use crate::chat::artifacts::Artifact;
use crate::tui::l10n::tr;

impl App {
    pub(in crate::tui) fn on_sheet_reply(&mut self, r: Reply, res: Result<Value, String>) {
        let v = match res {
            Ok(v) => v,
            Err(e) => {
                self.sheet_error(&r, e);
                return;
            }
        };
        let backup_ran = matches!(&r, Reply::BackupRan);
        let prepared = matches!(&r, Reply::SubscriptionPrepared);
        match r {
            Reply::MemoryWorkbench(bot, changed) => self.memory_workbench_reply(&bot, changed, Ok(v)),
            Reply::Computer(reply) => self.computer_reply(&reply, Ok(v)),
            Reply::McpTools(reply) => self.mcp_tools_reply(&reply, Ok(v)),
            Reply::Documents(reply) => self.on_document_reply(&reply, &v),
            Reply::Memory(bot) => {
                for o in &mut self.overlays {
                    if let Overlay::Memory(m) = o
                        && m.bot == bot
                    {
                        m.show(v.clone());
                        m.busy = false;
                        m.error = None;
                    }
                }
            }
            Reply::MemorySaved(bot) => {
                for o in &mut self.overlays {
                    if let Overlay::Memory(m) = o
                        && m.bot == bot
                    {
                        m.busy = false;
                    }
                }
                self.refresh_sheets();
            }
            Reply::MemoryFile(bot) => {
                for o in &mut self.overlays {
                    if let Overlay::Memory(m) = o
                        && m.bot == bot
                        && let MemoryMode::File { detail, .. } = &mut m.mode
                    {
                        *detail = Some(v.clone());
                        m.busy = false;
                    }
                }
            }
            Reply::SkillDetails(id) => {
                for o in &mut self.overlays {
                    if let Overlay::Skill(s) = o
                        && s.id == id
                    {
                        s.markdown = Some(v["markdown"].as_str().unwrap_or_default().to_owned());
                    }
                }
            }
            Reply::CallEntries(call) => {
                self.call_entries.insert(call, entries_of(&v));
            }
            Reply::BotChat { bot, peer } => {
                let entries = entries_of(&v);
                for o in &mut self.overlays {
                    if let Overlay::BotChat(c) = o
                        && c.bot == bot
                        && c.peer == peer
                    {
                        c.fetched = Some(entries.clone());
                    }
                }
            }
            Reply::Routines(bot) => {
                if v["routines"].is_array() {
                    for o in &mut self.overlays {
                        if let Overlay::Routines(l) = o
                            && l.bot == bot
                        {
                            let items = v["routines"].as_array().cloned().unwrap_or_default();
                            if let Some(focus) = l.focus.take() {
                                l.cursor = items
                                    .iter()
                                    .position(|routine| routine["id"].as_str() == Some(focus.as_str()))
                                    .unwrap_or(l.cursor);
                            }
                            l.cursor = l.cursor.min(items.len().saturating_sub(1));
                            l.items = Some(items);
                            l.runs = v["runs"].as_array().cloned().unwrap_or_default();
                        }
                    }
                } else {
                    // A change: the list comes again.
                    self.sheet("routines", json!({"botId": bot}), Reply::Routines(bot.clone()));
                }
            }
            Reply::Flow(bot) => self.flow_loaded(&bot, &v),
            Reply::Library(bot) => self.library_loaded(&bot, v["items"].as_array().map_or(&[], Vec::as_slice)),
            Reply::LibrarySearch { bot, query } => {
                self.library_searched(&bot, &query, v["items"].as_array().map_or(&[], Vec::as_slice));
            }
            Reply::Collections(bot) => self.collections_changed(&bot, super::parse_collections(&v), false),
            Reply::CollectionSaved { bot } => self.collections_changed(&bot, super::parse_collections(&v), true),
            Reply::Review => self.review_loaded(v["items"].as_array().map_or(&[], Vec::as_slice)),
            Reply::ReviewRoom => self.review_room_loaded(&v),
            Reply::ReviewRoomAction => self.refresh_sheets(),
            Reply::Notifications => self.notifications_loaded(&v),
            Reply::DesignReferences(bot) => {
                let ids: std::collections::HashSet<String> = v["references"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|reference| reference["id"].as_str().map(str::to_owned))
                    .collect();
                for o in &mut self.overlays {
                    if let Overlay::Library(l) = o
                        && l.bot == bot
                    {
                        l.references = ids.clone();
                    }
                }
            }
            Reply::SharedProjects(bot) => {
                // The shared projects this bot reads, by name: a read-only line beside its OpenDesign project.
                let names: Vec<String> = v["projects"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|project| {
                        project["members"]
                            .as_array()
                            .is_some_and(|members| members.iter().any(|m| m["id"] == bot.as_str()))
                    })
                    .filter_map(|project| project["name"].as_str().map(str::to_owned))
                    .collect();
                for o in &mut self.overlays {
                    if let Overlay::Form(f) = o
                        && f.bot_id == bot
                    {
                        f.shared = names.clone();
                    }
                }
            }
            Reply::ArtifactVersions { bot, artifact } => {
                self.versions_loaded(&bot, &artifact, v["versions"].as_array().map_or(&[], Vec::as_slice));
            }
            Reply::VersionHtml { bot, artifact, at, other, second } => {
                self.version_html(&bot, &artifact, at, other, second, &v);
            }
            Reply::ArtifactComments { bot, artifact } => {
                self.comments_loaded(&bot, &artifact, v["comments"].as_array().map_or(&[], Vec::as_slice));
            }
            Reply::ArtifactLinks { bot, artifact } => {
                self.links_loaded(&bot, &artifact, v["links"].as_array().map_or(&[], Vec::as_slice));
            }
            Reply::ArtifactLinkCreated { bot, artifact } => self.link_created(&bot, &artifact, &v),
            Reply::ArtifactLinkRevoked { bot, artifact } => self.link_revoked(&bot, &artifact),
            Reply::CommentAdded { bot, artifact } => self.comment_added(&bot, &artifact),
            Reply::DeckApproval { bot, artifact } => {
                // The host's artifact carries every slide's verdict and the approval they add up to.
                let updated: Option<Artifact> = serde_json::from_value(v["artifact"].clone()).ok();
                for o in &mut self.overlays {
                    if let Overlay::Deck(d) = o
                        && d.bot == bot
                        && d.artifact.id == artifact
                        && let Some(updated) = updated.clone()
                    {
                        d.artifact = updated;
                    }
                }
                if let Some(updated) = updated {
                    self.artifact_titles.titles.insert(updated.id.clone(), updated.title.clone());
                    self.flash(&format!("Deck: {}", updated.approval.label()));
                }
            }
            Reply::RoutineSaved => {
                if let Some(i) = self.overlays.iter().rposition(|o| matches!(o, Overlay::Routine(_))) {
                    self.overlays.truncate(i);
                }
                self.refresh_sheets();
            }
            Reply::Webhook => {
                let url = v["url"].as_str().or_else(|| v["localUrl"].as_str()).unwrap_or_default();
                let text = format!(
                    "curl -X POST '{url}' -H 'Authorization: Bearer {}' -H 'Content-Type: application/json' -d '{{}}'",
                    s(&v, "key")
                );
                super::super::app::copy(&text);
                self.flash(if v["url"].is_string() {
                    "Copied a curl command for the public URL (with its key)"
                } else {
                    "Copied a curl command (the cloud is off: this computer only)"
                });
            }
            Reply::Registry { search, cursor } => self.with_market(|app, m| {
                if !m.awaits(&search, cursor.as_deref()) {
                    return;
                }
                let items = v["items"].as_array().cloned().unwrap_or_default();
                if cursor.is_some() {
                    m.registry.extend(items);
                } else {
                    m.registry = items;
                }
                m.next = v["nextCursor"].as_str().filter(|c| !c.is_empty()).map(str::to_owned);
                m.searched.get_or_insert_with(String::new);
                m.loading = false;
                m.error = None;
                app.load_near_end(m);
            }),
            Reply::Plugins => {
                self.plugins_loaded(v["items"].as_array().map_or(&[], Vec::as_slice));
                if let Some(Overlay::Fields(f)) = self.overlays.last()
                    && matches!(&f.submit, Submit::InstallPlugin)
                {
                    self.overlays.pop();
                    self.flash("Plugin installed: review it, then approve its files");
                }
            }
            Reply::Prompts => {
                let items = v["prompts"].as_array().cloned().unwrap_or_default();
                for o in &mut self.overlays {
                    if let Overlay::Prompts(p) = o {
                        p.cursor = p.cursor.min(items.len().saturating_sub(1));
                        p.items = Some(items.clone());
                        p.error = None;
                    }
                }
            }
            Reply::Studio => {
                for o in &mut self.overlays {
                    if let Overlay::Studio(s) = o {
                        s.error = None;
                        s.scroll = 0;
                        s.overview = Some(v.clone());
                    }
                }
            }
            Reply::DesignProjects => {
                let projects = v["projects"].as_array().cloned().unwrap_or_default();
                for o in &mut self.overlays {
                    if let Overlay::DesignProjects(p) = o {
                        p.error = None;
                        p.scroll = 0;
                        p.projects = Some(projects.clone());
                    }
                }
            }
            Reply::RoutineTools => {
                for o in &mut self.overlays {
                    if let Overlay::RoutineTools(t) = o {
                        t.data = Some(v.clone());
                        t.error = None;
                        t.busy = false;
                        t.values.clear();
                        t.draft = Default::default();
                        t.cursor = 0;
                        t.field = 0;
                        t.scroll = 0;
                    }
                }
            }
            Reply::BrandKits => {
                let kits = v["kits"].as_array().cloned().unwrap_or_default();
                for o in &mut self.overlays {
                    if let Overlay::BrandKits(b) = o {
                        b.error = None;
                        b.scroll = 0;
                        b.kits = Some(kits.clone());
                    }
                }
            }
            Reply::RoutineCalendar => {
                for o in &mut self.overlays {
                    if let Overlay::RoutineCalendar(c) = o {
                        c.error = None;
                        c.scroll = 0;
                        c.data = Some(v.clone());
                    }
                }
            }
            Reply::Services => {
                for o in &mut self.overlays {
                    if let Overlay::Services(s) = o {
                        s.error = None;
                        s.scroll = 0;
                        s.data = Some(v.clone());
                    }
                }
            }
            Reply::Privacy => {
                for o in &mut self.overlays {
                    if let Overlay::Privacy(s) = o {
                        s.error = None;
                        s.scroll = 0;
                        s.data = Some(v.clone());
                    }
                }
            }
            Reply::SecurityCenter => {
                for o in &mut self.overlays {
                    if let Overlay::SecurityCenter(s) = o {
                        s.error = None;
                        s.scroll = 0;
                        s.data = Some(v.clone());
                    }
                }
            }
            Reply::Subscription => {
                for o in &mut self.overlays {
                    if let Overlay::Subscription(s) = o {
                        s.error = None;
                        s.scroll = 0;
                        s.busy = false;
                        s.confirm = None;
                        s.data = Some(v.clone());
                    }
                }
            }
            Reply::SubscriptionRetried | Reply::SubscriptionPrepared => {
                for o in &mut self.overlays {
                    if let Overlay::Subscription(s) = o {
                        s.error = None;
                        s.busy = false;
                        s.confirm = None;
                        s.scroll = 0;
                        s.data = Some(v.clone());
                    }
                }
                self.flash(if prepared {
                    "Setup bundle prepared: the desktop saves the file"
                } else {
                    "Provisioning tried again"
                });
            }
            Reply::Webhooks => {
                for o in &mut self.overlays {
                    if let Overlay::Webhooks(s) = o {
                        let added = s.expect_new;
                        s.expect_new = false;
                        s.data = Some(v.clone());
                        s.settle(added);
                        s.confirm = None;
                    }
                }
            }
            Reply::SecurityRevoked => {
                self.sheet("securityCenter", json!({}), Reply::SecurityCenter);
            }
            Reply::Health => {
                for o in &mut self.overlays {
                    if let Overlay::Health(h) = o {
                        h.error = None;
                        h.busy = false;
                        h.data = Some(v.clone());
                        let last = h.lines().len().saturating_sub(1);
                        h.cursor = h.cursor.min(last);
                        h.scroll = h.scroll.min(last);
                    }
                }
            }
            Reply::HealthAction => {
                for o in &mut self.overlays {
                    if let Overlay::Health(h) = o {
                        h.error = None;
                    }
                }
                self.sheet("extensionsHealth", json!({}), Reply::Health);
            }
            Reply::AccountArchive => {
                for o in &mut self.overlays {
                    if let Overlay::AccountArchive(s) = o {
                        s.error = None;
                        s.scroll = 0;
                        s.confirm = false;
                        s.busy = false;
                        s.preview = Some(v.clone());
                    }
                }
            }
            Reply::AccountExported(path) => {
                let written = serde_json::to_string_pretty(&v)
                    .map_err(anyhow::Error::from)
                    .and_then(|text| std::fs::write(&path, text).map_err(anyhow::Error::from));
                for o in &mut self.overlays {
                    if let Overlay::AccountArchive(s) = o {
                        s.busy = false;
                        s.error = written.as_ref().err().map(|error| format!("{error}"));
                        s.report = None;
                    }
                }
                match written {
                    Ok(()) => self.flash(&format!("Exported to {path}")),
                    Err(error) => self.flash(&format!("Couldn't write {path}: {error}")),
                }
            }
            Reply::AccountImported => {
                for o in &mut self.overlays {
                    if let Overlay::AccountArchive(s) = o {
                        s.busy = false;
                        s.error = None;
                        s.confirm = false;
                        s.preview = None;
                        s.report = Some(v.clone());
                    }
                }
            }
            Reply::Backup | Reply::BackupRan | Reply::BackupDeleted => {
                let status = if v.get("status").is_some() { v["status"].clone() } else { v.clone() };
                for o in &mut self.overlays {
                    if let Overlay::Backup(s) = o {
                        s.status = Some(status.clone());
                        s.busy = false;
                        s.error = None;
                        s.delete_confirm = false;
                        if backup_ran {
                            s.preview = None;
                            s.report = None;
                        }
                        s.selected = s.selected.min(status["backups"].as_array().map_or(0, Vec::len).saturating_sub(1));
                    }
                }
            }
            Reply::BackupKeyUsed => {
                self.flash("Recovery code saved");
                self.call("backupStatus", json!({}), After::Sheet(Reply::Backup));
            }
            Reply::BackupPreview => {
                for o in &mut self.overlays {
                    if let Overlay::Backup(s) = o {
                        s.busy = false;
                        s.error = None;
                        s.confirm = false;
                        s.preview = Some(v.clone());
                    }
                }
            }
            Reply::BackupRestored => {
                for o in &mut self.overlays {
                    if let Overlay::Backup(s) = o {
                        s.busy = false;
                        s.error = None;
                        s.confirm = false;
                        s.preview = None;
                        s.report = Some(v.clone());
                    }
                }
            }
            Reply::BackupKeyRevealed => {
                for o in &mut self.overlays {
                    if let Overlay::Backup(s) = o {
                        s.busy = false;
                        s.error = None;
                        s.revealed = Some(v.clone());
                    }
                }
            }
            Reply::Team => {
                for o in &mut self.overlays {
                    if let Overlay::Team(t) = o {
                        t.error = None;
                        t.data = Some(v.clone());
                        let bots = t.nodes().len();
                        t.pick = t.pick.min(bots.saturating_sub(1));
                        // A row can't outlive the list it was on: drop a focus past the end.
                        if t.focus.is_some_and(|focus| t.row_index(focus).is_none()) {
                            t.focus = None;
                        }
                    }
                }
            }
            Reply::TeamChanged => {
                // The card was written; the answer is not the overview.
                self.sheet("teamOverview", json!({}), Reply::Team);
            }
            Reply::ReportList => {
                for o in &mut self.overlays {
                    if let Overlay::Report(s) = o {
                        s.reports = Some(v["reports"].as_array().cloned().unwrap_or_default());
                    }
                }
            }
            Reply::ReportPreview => {
                for o in &mut self.overlays {
                    if let Overlay::Report(s) = o {
                        s.preview = Some(v.clone());
                        s.busy = None;
                        s.error = None;
                        s.status = None;
                    }
                }
            }
            Reply::ReportSubmitted => {
                let sent = v["report"]["state"].as_str() == Some("sent");
                for o in &mut self.overlays {
                    if let Overlay::Report(s) = o {
                        s.busy = None;
                        s.error = None;
                        s.status = Some(if sent {
                            tr("Report sent. Thank you.").into_owned()
                        } else {
                            tr("The report was saved. Codync will retry it.").into_owned()
                        });
                        if sent || v["report"]["state"] == "failed" {
                            s.description = super::super::app::Editor::default();
                            s.screenshot = super::super::app::Editor::default();
                            s.preview = None;
                        }
                    }
                }
                self.call("problemReports", json!({}), After::Sheet(Reply::ReportList));
            }
            Reply::ReportRetried => {
                let sent = v["report"]["state"].as_str() == Some("sent");
                for o in &mut self.overlays {
                    if let Overlay::Report(s) = o {
                        s.busy = None;
                        s.error = None;
                        s.status = Some(if sent {
                            tr("Report sent. Thank you.").into_owned()
                        } else {
                            tr("Still not sent. Codync will try again.").into_owned()
                        });
                    }
                }
                self.call("problemReports", json!({}), After::Sheet(Reply::ReportList));
            }
            Reply::PluginScaffolded => {
                if let Some(i) = self.overlays.iter().rposition(|o| matches!(o, Overlay::Fields(_))) {
                    self.overlays.truncate(i);
                }
                let path = v["path"].as_str().unwrap_or_default().to_owned();
                self.flash(&format!("Plugin written to {path}"));
                self.call("plugins", json!({}), After::Sheet(Reply::Plugins));
            }
            Reply::Skills => {
                if let Some(Overlay::Market(m)) =
                    self.overlays.iter_mut().rev().find(|o| matches!(o, Overlay::Market(_)))
                {
                    m.skills = Some(v["items"].as_array().cloned().unwrap_or_default());
                }
            }
            Reply::Templates => {
                if let Some(Overlay::Market(m)) =
                    self.overlays.iter_mut().rev().find(|o| matches!(o, Overlay::Market(_)))
                {
                    m.templates = Some(v["templates"].as_array().cloned().unwrap_or_default());
                }
            }
            Reply::Catalog => {
                if let Some(Overlay::Market(m)) =
                    self.overlays.iter_mut().rev().find(|o| matches!(o, Overlay::Market(_)))
                {
                    m.catalog = v;
                }
            }
            Reply::CatalogAdded(id) => {
                if let Some(Overlay::Market(m)) =
                    self.overlays.iter_mut().rev().find(|o| matches!(o, Overlay::Market(_)))
                {
                    m.added.push(id);
                }
                self.flash(&super::super::l10n::tr("Added"));
            }
            Reply::Auth(backend) => {
                for o in &mut self.overlays {
                    if let Overlay::Agent(a) = o
                        && a.backend == backend
                    {
                        a.auth = Some(v.clone());
                        a.busy = false;
                        a.error = None;
                        a.cursor = 0;
                    }
                }
                self.call("refreshBackends", json!({}), After::Nothing);
            }
            Reply::Setup => {
                let Some(id) = v["term"].as_str() else { return };
                let backend = match self.overlays.last() {
                    Some(Overlay::Agent(a)) => a.backend.clone(),
                    _ => String::new(),
                };
                let input = self.client.spawn_term(id.to_owned(), self.tx.clone());
                self.shell = Some(Shell { id: id.to_owned(), input, backend, exited: None, out: vec![] });
            }
            Reply::FieldsSaved => {
                if let Some(i) = self.overlays.iter().rposition(|o| matches!(o, Overlay::Fields(_))) {
                    self.overlays.truncate(i);
                }
                if let Some(Overlay::Agent(a)) = self.overlays.last_mut()
                    && v.get("signedIn").is_some()
                {
                    a.auth = Some(v);
                    a.busy = false;
                }
                self.flash("Saved");
                self.refresh_sheets();
            }
            Reply::SignIn => {
                let url = s(&v, "url");
                super::super::app::copy(&url);
                if open_browser(&url, &self.url) {
                    self.flash("Finish in the browser, then ^r refreshes");
                } else {
                    self.flash("Sign-in link copied: open it on this computer, then ^r refreshes");
                }
            }
            Reply::Accounts { scope, authenticate } => self.accounts_reply(&scope, authenticate, &v),
            Reply::Models(backend) => {
                let mut list: Vec<_> =
                    v["models"].as_array().into_iter().flatten().filter_map(AgentModel::parse).collect();
                if v["defaultModelOptions"] == true
                    && let Some(default) = v["models"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .find(|m| m["id"] == v["currentModelId"])
                        .and_then(AgentModel::parse)
                {
                    list.insert(
                        0,
                        AgentModel {
                            id: String::new(),
                            name: "Default".into(),
                            options: default.options,
                            options_error: default.options_error,
                        },
                    );
                }
                if v["fastMode"] == true {
                    self.fast_mode.insert(backend.clone());
                }
                self.models.insert(backend, Some(list));
            }
            Reply::Downloaded => {
                let paths: Vec<String> =
                    v["paths"].as_array().into_iter().flatten().filter_map(|p| p.as_str().map(str::to_owned)).collect();
                let names: Vec<&str> =
                    paths.iter().filter_map(|p| std::path::Path::new(p).file_name()?.to_str()).collect();
                let dir = paths.first().and_then(|p| std::path::Path::new(p).parent()).map(|d| d.to_string_lossy());
                let home = dirs::home_dir().map(|h| h.to_string_lossy().into_owned()).unwrap_or_default();
                let dir = dir.map(|d| super::super::app::tilde(&d, &home)).unwrap_or_default();
                self.flash(&format!("Saved {} to {dir}", names.join(", ")));
            }
            Reply::Changed => self.refresh_sheets(),
        }
    }

    /// Whether `e` is a connection failure (the text `net::Client::call` carries when the host
    /// can't be reached), not a refusal the person must fix.
    fn offline_failure(&self, e: &str) -> bool {
        e.contains("Can't reach codync-host")
    }

    /// Saves the routine in the open form to this terminal's offline queue, so the next
    /// reconnect reconciles it (and its nonce maps to one routine on the computer).
    fn queue_routine_form_offline(&mut self) {
        let saved = self.overlays.iter().rev().find_map(|o| match o {
            Overlay::Routine(f) => Some((
                f.bot.clone(),
                f.name.text.trim().to_owned(),
                f.instruction.text.trim().to_owned(),
                f.original.clone(),
                f.id.clone(),
            )),
            _ => None,
        });
        let Some((bot, name, instruction, original, id)) = saved else { return };
        if name.is_empty() {
            return;
        }
        let mut body = json!({"botId": bot, "name": name, "instruction": instruction});
        if original.is_array() {
            body["triggers"] = original;
        }
        if let Some(id) = id {
            body["id"] = id.into();
        }
        let nonce = uuid::Uuid::new_v4().to_string();
        body["clientNonce"] = nonce.clone().into();
        self.queue_routine_offline(&bot, &nonce, &name, body);
    }

    fn sheet_error(&mut self, r: &Reply, e: String) {
        if let Reply::MemoryWorkbench(bot, changed) = r {
            self.memory_workbench_reply(bot, *changed, Err(e));
            return;
        }
        if let Reply::Computer(reply) = r {
            self.computer_reply(reply, Err(e));
            return;
        }
        if let Reply::McpTools(reply) = r {
            self.mcp_tools_reply(reply, Err(e));
            return;
        }
        if let Reply::Documents(reply) = r {
            self.document_error(reply, &e);
            return;
        }
        match r {
            // An older host has no catalog: the Bots and Teams tabs stay empty.
            Reply::Catalog => {}
            // An older host has no templates: the Templates tab stays out.
            Reply::Templates => {}
            // An older host has no plugins: the Plugins tab stays out.
            Reply::Plugins => match self.overlays.last_mut() {
                Some(Overlay::Fields(f)) => {
                    f.saving = false;
                    f.error = Some(e);
                }
                _ => self.flash(&e),
            },
            // An older host has no prompt catalog: the page says so.
            Reply::Prompts => {
                for o in &mut self.overlays {
                    if let Overlay::Prompts(p) = o {
                        p.error = Some(e.clone());
                    }
                }
            }
            // An older host has no studio overview: the page says so.
            Reply::Studio => {
                for o in &mut self.overlays {
                    if let Overlay::Studio(s) = o {
                        s.error = Some(e.clone());
                    }
                }
            }
            // An older host has no shared design projects: the page says so.
            Reply::DesignProjects => {
                for o in &mut self.overlays {
                    if let Overlay::DesignProjects(p) = o {
                        p.error = Some(e.clone());
                    }
                }
            }
            // An older host has no routine tools: the page says so.
            Reply::RoutineTools => {
                for o in &mut self.overlays {
                    if let Overlay::RoutineTools(t) = o {
                        t.error = Some(e.clone());
                        t.busy = false;
                    }
                }
            }
            // An older host has no brand kits: the page says so.
            Reply::BrandKits => {
                for o in &mut self.overlays {
                    if let Overlay::BrandKits(b) = o {
                        b.error = Some(e.clone());
                    }
                }
            }
            // An older host has no routine calendar: the page says so.
            Reply::RoutineCalendar => {
                for o in &mut self.overlays {
                    if let Overlay::RoutineCalendar(c) = o {
                        c.error = Some(e.clone());
                    }
                }
            }
            // An older host has no notification rules document: the sheet says so.
            Reply::Notifications => {
                for o in &mut self.overlays {
                    if let Overlay::Notifications(s) = o {
                        s.loading = false;
                        s.saving = false;
                        s.error = Some(e.clone());
                    }
                }
            }
            // An older host has no services overview: the page says so.
            Reply::Services => {
                for o in &mut self.overlays {
                    if let Overlay::Services(s) = o {
                        s.error = Some(e.clone());
                    }
                }
            }
            Reply::Privacy => {
                for o in &mut self.overlays {
                    if let Overlay::Privacy(s) = o {
                        s.error = Some(e.clone());
                    }
                }
            }
            Reply::ReportList | Reply::ReportPreview | Reply::ReportSubmitted | Reply::ReportRetried => {
                for o in &mut self.overlays {
                    if let Overlay::Report(s) = o {
                        s.busy = None;
                        s.error = Some(e.clone());
                    }
                }
            }
            Reply::SecurityCenter | Reply::SecurityRevoked => {
                for o in &mut self.overlays {
                    if let Overlay::SecurityCenter(s) = o {
                        s.error = Some(e.clone());
                    }
                }
            }
            Reply::Subscription | Reply::SubscriptionRetried | Reply::SubscriptionPrepared => {
                for o in &mut self.overlays {
                    if let Overlay::Subscription(s) = o {
                        s.busy = false;
                        s.confirm = None;
                        s.error = Some(e.clone());
                    }
                }
            }
            Reply::Webhooks => {
                for o in &mut self.overlays {
                    if let Overlay::Webhooks(s) = o {
                        s.busy = false;
                        s.error = Some(e.clone());
                    }
                }
            }
            Reply::Health | Reply::HealthAction => {
                for o in &mut self.overlays {
                    if let Overlay::Health(h) = o {
                        h.error = Some(e.clone());
                        h.busy = false;
                    }
                }
            }
            Reply::AccountArchive | Reply::AccountExported(_) | Reply::AccountImported => {
                for o in &mut self.overlays {
                    if let Overlay::AccountArchive(s) = o {
                        s.busy = false;
                        s.confirm = false;
                        s.error = Some(e.clone());
                    }
                }
            }
            Reply::Backup
            | Reply::BackupRan
            | Reply::BackupDeleted
            | Reply::BackupPreview
            | Reply::BackupRestored
            | Reply::BackupKeyRevealed
            | Reply::BackupKeyUsed => {
                for o in &mut self.overlays {
                    if let Overlay::Backup(s) = o {
                        s.busy = false;
                        s.confirm = false;
                        s.delete_confirm = false;
                        s.typing = false;
                        s.error = Some(e.clone());
                    }
                }
            }
            // An older host has no team screen: the page says so.
            Reply::Team => {
                for o in &mut self.overlays {
                    if let Overlay::Team(t) = o {
                        t.error = Some(e.clone());
                    }
                }
            }
            Reply::TeamChanged => {
                for o in &mut self.overlays {
                    if let Overlay::Team(t) = o {
                        t.error = Some(e.clone());
                    }
                }
            }
            Reply::PluginScaffolded => match self.overlays.last_mut() {
                Some(Overlay::Fields(f)) => {
                    f.saving = false;
                    f.error = Some(e);
                }
                _ => self.flash(&e),
            },
            Reply::Accounts { scope, .. } => {
                if let Some(Overlay::Form(f)) = self.overlays.last_mut()
                    && f.account_scope == *scope
                {
                    f.account_busy = false;
                    f.error = Some(e);
                }
            }
            Reply::Models(backend) => {
                self.models.insert(backend.clone(), Some(vec![]));
            }
            Reply::RoutineSaved => {
                if let Some(Overlay::Routine(f)) = self.overlays.last_mut() {
                    f.saving = false;
                    f.error = Some(e.clone());
                }
                // Only a connection failure is queued: a host that refused the save would
                // refuse the replay too, and the form keeps its error for the person to fix.
                if self.offline_failure(&e) {
                    self.queue_routine_form_offline();
                }
            }
            Reply::FieldsSaved => match self.overlays.last_mut() {
                Some(Overlay::Fields(f)) => {
                    f.saving = false;
                    f.error = Some(e);
                }
                _ => self.flash(&e),
            },
            Reply::Auth(backend) => {
                for o in &mut self.overlays {
                    if let Overlay::Agent(a) = o
                        && a.backend == *backend
                    {
                        a.busy = false;
                        a.error = Some(e.clone());
                    }
                }
            }
            Reply::Registry { search, cursor } => self.with_market(|_, m| {
                if m.awaits(search, cursor.as_deref()) {
                    m.loading = false;
                    m.error = Some(e);
                }
            }),
            Reply::Skills => self.with_market(|_, m| {
                m.skills.get_or_insert_with(Vec::new);
                m.error = Some(e);
            }),
            Reply::CallEntries(call) => {
                // The call's line folds again with nothing kept, so the next `o` asks again.
                let lines: Vec<String> = self
                    .entries
                    .values()
                    .flat_map(|m| m.values())
                    .filter(|l| l.unfolds() && l.call() == Some(call.as_str()))
                    .map(|l| l.id.clone())
                    .collect();
                self.unfolded.retain(|id| !lines.contains(id));
                self.flash(&e);
            }
            Reply::BotChat { bot, peer } => {
                for o in &mut self.overlays {
                    if let Overlay::BotChat(c) = o
                        && c.bot == *bot
                        && c.peer == *peer
                    {
                        c.fetched.get_or_insert_with(Vec::new);
                    }
                }
                self.flash(&e);
            }
            Reply::SkillDetails(id) => {
                for o in &mut self.overlays {
                    if let Overlay::Skill(s) = o
                        && s.id == *id
                    {
                        s.error = Some(e.clone());
                    }
                }
            }
            Reply::Library(bot) => {
                for o in &mut self.overlays {
                    if let Overlay::Library(l) = o
                        && l.bot == *bot
                    {
                        l.items.get_or_insert_with(Vec::new);
                    }
                }
                self.flash(&e);
            }
            Reply::LibrarySearch { bot, query } => {
                self.library_searched(bot, query, &[]);
                self.flash(&e);
            }
            // An older host has no collections: the section and the picker stay empty.
            Reply::Collections(bot) => self.collections_unavailable(bot),
            Reply::CollectionSaved { bot } => {
                self.collection_failed(bot, &e);
                self.flash(&e);
            }
            Reply::VersionHtml { bot, artifact, .. } => {
                self.versions_failed(bot, artifact);
                self.flash(&e);
            }
            // An older host has no design references: the Library works without the marker.
            Reply::DesignReferences(_) => {}
            Reply::Review => self.review_failed(&e),
            Reply::ReviewRoom | Reply::ReviewRoomAction => self.review_room_failed(&e),
            Reply::ArtifactVersions { bot, artifact } => {
                for o in &mut self.overlays {
                    if let Overlay::Versions(v) = o
                        && v.bot == *bot
                        && v.artifact == *artifact
                    {
                        v.items.get_or_insert_with(Vec::new);
                    }
                }
                self.flash(&e);
            }
            Reply::ArtifactComments { bot, artifact } => {
                for o in &mut self.overlays {
                    if let Overlay::Comments(c) = o
                        && c.bot == *bot
                        && c.artifact == *artifact
                    {
                        c.items.get_or_insert_with(Vec::new);
                        c.saving = false;
                    }
                }
                self.flash(&e);
            }
            Reply::CommentAdded { bot, artifact } => {
                self.comment_failed(bot, artifact, &e);
                self.flash(&e);
            }
            Reply::ArtifactLinks { bot, artifact } => {
                for o in &mut self.overlays {
                    if let Overlay::PublicLinks(l) = o
                        && l.bot == *bot
                        && l.artifact == *artifact
                    {
                        l.items.get_or_insert_with(Vec::new);
                    }
                }
                self.flash(&e);
            }
            Reply::ArtifactLinkCreated { bot, artifact } => {
                self.link_create_failed(bot, artifact);
                self.flash(&e);
            }
            Reply::ArtifactLinkRevoked { .. } => self.flash(&e),
            // An older host has no per-slide approval: the deck's own approval stays as it is.
            Reply::DeckApproval { .. } => self.flash(&e),
            // An older host has no shared design projects: the row stays empty.
            Reply::SharedProjects(_) => {}
            Reply::Memory(_) | Reply::MemorySaved(_) | Reply::MemoryFile(_) | Reply::Routines(_) => {
                for o in &mut self.overlays {
                    match o {
                        Overlay::Memory(m) => {
                            m.busy = false;
                            m.error = Some(e.clone());
                        }
                        Overlay::Routines(l) => {
                            l.items.get_or_insert_with(Vec::new);
                        }
                        _ => {}
                    }
                }
                self.flash(&e);
            }
            _ => self.flash(&e),
        }
    }

    /// Runs `f` on the open marketplace, with the rest of the app readable beside it.
    fn with_market(&mut self, f: impl FnOnce(&Self, &mut Market)) {
        let Some(i) = self.overlays.iter().rposition(|o| matches!(o, Overlay::Market(_))) else { return };
        let overlay = match self.overlays.remove(i) {
            Overlay::Market(mut m) => {
                f(self, &mut m);
                Overlay::Market(m)
            }
            other => other,
        };
        self.overlays.insert(i, overlay);
    }

    /// Loads what every open sheet shows again, after a change.
    pub(in crate::tui) fn refresh_sheets(&mut self) {
        let mut calls: Vec<(&'static str, Value, After)> = vec![];
        for o in &self.overlays {
            match o {
                Overlay::Memory(m) => {
                    calls.push(("memory", m.body(), After::Sheet(Reply::Memory(m.bot.clone()))));
                    if let Some(body) = m.file_body() {
                        calls.push(("memoryFile", body, After::Sheet(Reply::MemoryFile(m.bot.clone()))));
                    }
                }
                Overlay::Routines(l) => {
                    calls.push(("routines", json!({"botId": l.bot}), After::Sheet(Reply::Routines(l.bot.clone()))));
                }
                Overlay::RoutineTools(t) => {
                    let section = t.data.as_ref().and_then(|d| d["section"].as_str()).unwrap_or("planner");
                    calls.push((
                        "routineWorkbench",
                        json!({"botId": t.bot, "values": {"section": section}}),
                        After::Sheet(Reply::RoutineTools),
                    ));
                }
                Overlay::Flow(f) => {
                    calls.push((
                        "routineFlowCanvas",
                        json!({"botId": f.bot}),
                        After::Sheet(Reply::Flow(f.bot.clone())),
                    ));
                }
                Overlay::Library(l) => {
                    calls.push(("library", json!({"botId": l.bot}), After::Sheet(Reply::Library(l.bot.clone()))));
                    calls.push((
                        "collections",
                        json!({"botId": l.bot}),
                        After::Sheet(Reply::Collections(l.bot.clone())),
                    ));
                }
                Overlay::Review(r) => {
                    calls.push(("reviewItems", json!({}), After::Sheet(Reply::Review)));
                    if let Some(room) = &r.room {
                        calls.push(("artifactReviewRoom", room.request(), After::Sheet(Reply::ReviewRoom)));
                    }
                }
                Overlay::Versions(v) => {
                    calls.push((
                        "artifactVersions",
                        json!({"botId": v.bot, "artifactId": v.artifact}),
                        After::Sheet(Reply::ArtifactVersions { bot: v.bot.clone(), artifact: v.artifact.clone() }),
                    ));
                }
                Overlay::Comments(c) => {
                    calls.push((
                        "artifactComments",
                        json!({"botId": c.bot, "artifactId": c.artifact}),
                        After::Sheet(Reply::ArtifactComments { bot: c.bot.clone(), artifact: c.artifact.clone() }),
                    ));
                }
                Overlay::PublicLinks(l) => {
                    calls.push((
                        "artifactLinks",
                        json!({"botId": l.bot, "artifactId": l.artifact}),
                        After::Sheet(Reply::ArtifactLinks { bot: l.bot.clone(), artifact: l.artifact.clone() }),
                    ));
                }
                Overlay::Market(_) | Overlay::Form(_) => {
                    calls.push(("connectors", json!({}), After::Connectors));
                    calls.push(("skills", json!({}), After::Skills));
                }
                _ => {}
            }
        }
        calls.dedup_by(|a, b| a.0 == b.0 && a.1 == b.1);
        for (m, body, after) in calls {
            self.call(m, body, after);
        }
    }

    /// Keeps the installed lists the marketplace and the bot form show.
    pub(in crate::tui) fn set_plugins(&mut self, connectors: bool, items: Vec<Value>) -> Vec<Toggle> {
        let list = items
            .iter()
            .filter_map(|c| {
                let id = c["id"].as_str()?.to_owned();
                let name = c["name"].as_str().unwrap_or(&id).to_owned();
                Some(Toggle { id, name, on: false })
            })
            .collect();
        if connectors {
            self.plugins.0 = items;
        } else {
            self.plugins.1 = items;
        }
        list
    }
}

/// The entries in a host reply (`callEntries`, `botConversation`).
fn entries_of(v: &Value) -> Vec<Entry> {
    v["entries"].as_array().into_iter().flatten().filter_map(Entry::parse).map(|(_, e)| e).collect()
}
