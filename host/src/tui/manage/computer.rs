//! Computer panel intents; data and capability enforcement remain in the host.
use super::super::app::{App, Editor, Overlay};
use super::{Reply, ctrl};
use base64::Engine as _;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use serde_json::{Value, json};
use std::collections::BTreeSet;

#[derive(Clone, Copy)]
pub enum ComputerResult {
    State,
    Files,
    Preview,
    Image,
    Changed,
    History,
    Snapshots,
    Diff,
    Git,
    GitDiff,
    GitLog,
    Tabs,
    Opened,
    Terminal,
    TerminalSearch,
    Health,
    Approval,
    Resolved,
    Upload,
    UploadResume,
    DownloadInfo,
    Download,
}
#[derive(Clone)]
pub struct ComputerReply(pub String, pub u64, pub ComputerResult);
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ComputerMode {
    Browse,
    Path,
    Site,
    SnapshotLabel,
    SnapshotRetention,
    Commit,
    Branch,
    Switch,
    PullRequest,
    PullRequestBody,
    UploadPath,
    Search,
    Rename,
}

struct Upload {
    path: String,
    id: String,
    data: Vec<u8>,
    offset: usize,
}
struct Download {
    path: String,
    name: String,
    size: u64,
    sha256: String,
    data: Vec<u8>,
}
pub struct ComputerSheet {
    pub bot: String,
    pub scope: String,
    pub state: Value,
    pub tab: usize,
    pub rows: Vec<Value>,
    pub cursor: usize,
    pub path: Editor,
    pub folder: String,
    requested_folder: String,
    pub site: Editor,
    pub preview: Option<String>,
    pub preview_image: Option<Value>,
    pub preview_path: String,
    pub history: Option<Value>,
    pub history_path: String,
    pub history_before: usize,
    pub scroll: u16,
    pub mode: ComputerMode,
    pub busy: bool,
    pub error: Option<String>,
    pub notice: Option<String>,
    pub snapshots: Vec<Value>,
    pub snapshot_retention: Value,
    pub selected_snapshot: Option<String>,
    pub diff: Option<Value>,
    pub chosen: BTreeSet<String>,
    pub git: Option<Value>,
    pub git_log: Vec<Value>,
    pub git_diff: Option<Value>,
    pub tabs: Vec<Value>,
    pub terminal_tab: Option<String>,
    pub terminal_output: String,
    terminal_since: u64,
    pub terminal_alive: bool,
    pub terminal_input: bool,
    pub terminal_matches: Vec<Value>,
    pub health: Option<Value>,
    pub approval: Option<Value>,
    pub label: Editor,
    pub retention: Editor,
    pub message: Editor,
    pub branch: Editor,
    pub pr_title: Editor,
    pub pr_body: Editor,
    pub upload_path: Editor,
    pub search: Editor,
    pub rename: Editor,
    upload: Option<Upload>,
    download: Option<Download>,
    download_path: String,
    download_name: String,
    /// The sheet's request counter, so a reply that lost a race is dropped instead of overwriting a newer one.
    pub request: u64,
}
fn s<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or_default()
}
impl ComputerSheet {
    /// The name and percent of an upload in flight, for the Files tab's header.
    pub fn upload_progress(&self) -> Option<(String, u8)> {
        let upload = self.upload.as_ref()?;
        let total = upload.data.len();
        let percent = if total == 0 { 100 } else { (upload.offset * 100 / total).min(100) };
        Some((upload.path.clone(), u8::try_from(percent).unwrap_or(100)))
    }
}
impl App {
    pub fn open_computer_panel(&mut self) {
        let Some(bot) = self.bot().filter(|bot| !bot.group).map(|bot| bot.id.clone()) else {
            self.flash("Select an individual bot to open its computer");
            return;
        };
        let mut sheet = Box::new(ComputerSheet {
            bot,
            scope: uuid::Uuid::new_v4().to_string(),
            state: Value::Null,
            tab: 0,
            rows: vec![],
            cursor: 0,
            path: Editor::default(),
            folder: String::new(),
            requested_folder: String::new(),
            site: Editor::default(),
            preview: None,
            preview_image: None,
            preview_path: String::new(),
            history: None,
            history_path: String::new(),
            history_before: 0,
            scroll: 0,
            mode: ComputerMode::Browse,
            busy: false,
            error: None,
            notice: None,
            snapshots: vec![],
            snapshot_retention: Value::Null,
            selected_snapshot: None,
            diff: None,
            chosen: BTreeSet::new(),
            git: None,
            git_log: vec![],
            git_diff: None,
            tabs: vec![],
            terminal_tab: None,
            terminal_output: String::new(),
            terminal_since: 0,
            terminal_alive: false,
            terminal_input: false,
            terminal_matches: vec![],
            health: None,
            approval: None,
            label: Editor::with("Manual snapshot"),
            retention: Editor::default(),
            message: Editor::default(),
            branch: Editor::default(),
            pr_title: Editor::default(),
            pr_body: Editor::default(),
            upload_path: Editor::default(),
            search: Editor::default(),
            rename: Editor::default(),
            upload: None,
            download: None,
            download_path: String::new(),
            download_name: String::new(),
            request: 0,
        });
        self.computer_request(&mut sheet, "computerPanel", json!({}), ComputerResult::State);
        self.overlays.push(Overlay::Computer(sheet));
    }
    fn computer_request(
        &mut self,
        sheet: &mut ComputerSheet,
        method: &'static str,
        mut body: Value,
        kind: ComputerResult,
    ) {
        if matches!(kind, ComputerResult::Files) {
            sheet.requested_folder = s(&body, "path").into();
        }
        if !matches!(method, "updateBot" | "finishProtectedEntry" | "openProtectedBrowser") {
            body["botId"] = sheet.bot.clone().into();
        }
        sheet.request += 1;
        sheet.busy = true;
        let request = sheet.request;
        sheet.error = None;
        self.sheet(method, body, Reply::Computer(ComputerReply(sheet.scope.clone(), request, kind)));
    }
    fn load_current(&mut self, sheet: &mut ComputerSheet) {
        match sheet.tab {
            0 => self.computer_request(sheet, "computerPanel", json!({}), ComputerResult::State),
            1 => self.computer_request(sheet, "listComputerFiles", json!({"path":sheet.folder}), ComputerResult::Files),
            2 => self.computer_request(sheet, "workspaceSnapshots", json!({}), ComputerResult::Snapshots),
            3 => self.computer_request(sheet, "gitPanel", json!({}), ComputerResult::Git),
            4 => self.computer_request(sheet, "terminalTabs", json!({}), ComputerResult::Tabs),
            5 => self.computer_request(sheet, "computerHealthPanel", json!({}), ComputerResult::Health),
            _ => self.computer_request(sheet, "computerPanel", json!({}), ComputerResult::State),
        }
    }
    pub fn computer_reply(&mut self, reply: &ComputerReply, result: Result<Value, String>) {
        let Some(index) = self.overlays.iter().position(|overlay| {
            matches!(overlay, Overlay::Computer(sheet)
            if sheet.scope == reply.0 && sheet.request == reply.1)
        }) else {
            return;
        };
        let Overlay::Computer(mut sheet) = self.overlays.remove(index) else { return };
        sheet.busy = false;
        match result {
            Err(error) => {
                if matches!(reply.2, ComputerResult::Upload) {
                    // Keep the bytes in memory so `U` can resume from the byte the host holds.
                    sheet.error = Some(format!("{error} · U retries the upload"));
                } else {
                    sheet.error = Some(error);
                }
            }
            Ok(value) => match reply.2 {
                ComputerResult::State => {
                    if value["enabled"] != true || value["permissions"]["files"] != true {
                        sheet.rows.clear();
                        sheet.preview = None;
                    }
                    sheet.state = value;
                }
                ComputerResult::Files => {
                    sheet.folder.clone_from(&sheet.requested_folder);
                    sheet.path = Editor::with(&sheet.folder);
                    sheet.rows = value["items"].as_array().cloned().unwrap_or_default();
                    sheet.cursor = 0;
                    sheet.preview = None;
                    sheet.preview_image = None;
                    sheet.preview_path.clear();
                    sheet.history = None;
                    sheet.history_path.clear();
                    sheet.history_before = 0;
                }
                ComputerResult::Preview => {
                    if value["image"].as_bool() == Some(true) && !sheet.preview_path.is_empty() {
                        let path = sheet.preview_path.clone();
                        self.computer_request(
                            &mut sheet,
                            "workspaceImagePreview",
                            json!({"path":path}),
                            ComputerResult::Image,
                        );
                    } else {
                        sheet.preview = Some(s(&value, "text").into());
                        sheet.notice =
                            value["truncated"].as_bool().filter(|cut| *cut).map(|_| "Preview cut at 128 KiB".into());
                        sheet.scroll = 0;
                    }
                }
                ComputerResult::Image => {
                    sheet.preview_image = Some(value);
                    sheet.scroll = 0;
                }
                ComputerResult::History => {
                    let mut events = value["events"].as_array().cloned().unwrap_or_default();
                    if sheet.history_before > 0 {
                        // A later page appends to the list already on screen.
                        if let Some(existing) = sheet.history.as_ref().and_then(|history| history["events"].as_array())
                        {
                            events = existing.iter().chain(events.iter()).cloned().collect();
                        }
                    }
                    let mut merged = value.clone();
                    merged["events"] = events.into();
                    sheet.history_before =
                        merged["next"].as_u64().and_then(|next| usize::try_from(next).ok()).unwrap_or(0);
                    sheet.history = Some(merged);
                }
                ComputerResult::Changed | ComputerResult::Resolved => {
                    sheet.approval = None;
                    self.load_current(&mut sheet);
                }
                ComputerResult::Snapshots => {
                    sheet.snapshots = value["snapshots"].as_array().cloned().unwrap_or_default();
                    sheet.rows = sheet.snapshots.clone();
                    sheet.cursor = 0;
                    sheet.diff = None;
                    sheet.chosen.clear();
                    if let Some(retention) = value.get("retention").filter(|value| value.is_object()) {
                        sheet.snapshot_retention = retention.clone();
                    }
                }
                ComputerResult::Diff => {
                    let mut rows = Vec::new();
                    for key in ["added", "modified", "deleted"] {
                        for row in value[key].as_array().into_iter().flatten() {
                            let mut row = row.clone();
                            row["kind"] = json!(key);
                            rows.push(row);
                        }
                    }
                    sheet.diff = Some(value);
                    sheet.rows = rows;
                    sheet.cursor = 0;
                    sheet.chosen.clear();
                }
                ComputerResult::Git => {
                    sheet.git = Some(value);
                    sheet.rows =
                        sheet.git.as_ref().and_then(|git| git["status"].as_array()).cloned().unwrap_or_default();
                    sheet.cursor = 0;
                    sheet.git_diff = None;
                    self.computer_request(&mut sheet, "gitLog", json!({"limit":30}), ComputerResult::GitLog);
                }
                ComputerResult::GitDiff => sheet.git_diff = Some(value),
                ComputerResult::GitLog => sheet.git_log = value["commits"].as_array().cloned().unwrap_or_default(),
                ComputerResult::Tabs => {
                    sheet.tabs = value["tabs"].as_array().cloned().unwrap_or_default();
                    if sheet.terminal_tab.is_none() {
                        sheet.terminal_tab = sheet.tabs.first().map(|tab| s(tab, "id").to_owned());
                    }
                    sheet.rows = sheet.tabs.clone();
                    if let Some(id) = sheet.terminal_tab.clone().filter(|_| sheet.terminal_output.is_empty()) {
                        self.computer_request(
                            &mut sheet,
                            "reconnectTerminalTab",
                            json!({"tabId":id}),
                            ComputerResult::Terminal,
                        );
                    }
                }
                ComputerResult::Opened => {
                    let id = s(&value, "id").to_owned();
                    sheet.terminal_tab = Some(id.clone());
                    sheet.terminal_output.clear();
                    sheet.terminal_since = 0;
                    self.computer_request(
                        &mut sheet,
                        "reconnectTerminalTab",
                        json!({"tabId":id}),
                        ComputerResult::Terminal,
                    );
                }
                ComputerResult::Terminal => {
                    let data = s(&value, "data");
                    if value["reset"].as_bool() == Some(true) {
                        sheet.terminal_output.clear();
                    }
                    if let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(data) {
                        sheet.terminal_output.push_str(&strip_terminal(&String::from_utf8_lossy(&bytes)));
                    }
                    while sheet.terminal_output.len() > 512 * 1024 {
                        let cut = sheet.terminal_output.len() - 512 * 1024;
                        sheet.terminal_output.drain(..cut);
                    }
                    sheet.terminal_since = value["offset"].as_u64().unwrap_or(0);
                    sheet.terminal_alive = value["alive"].as_bool().unwrap_or(false);
                }
                ComputerResult::TerminalSearch => {
                    sheet.terminal_matches = value["matches"].as_array().cloned().unwrap_or_default();
                    sheet.notice = Some(format!("{} match(es)", sheet.terminal_matches.len()));
                }
                ComputerResult::Health => {
                    sheet.health = Some(value);
                    sheet.rows = sheet
                        .health
                        .as_ref()
                        .and_then(|health| health["cleanup"]["candidates"].as_array())
                        .cloned()
                        .unwrap_or_default();
                    sheet.cursor = 0;
                    sheet.chosen.clear();
                }
                ComputerResult::Approval => {
                    sheet.approval = Some(value.clone());
                    sheet.notice = value["summary"].as_str().map(str::to_owned);
                }
                ComputerResult::Upload => {
                    let finished = sheet.upload.as_ref().is_some_and(|upload| upload.offset >= upload.data.len());
                    if value["done"].as_bool() == Some(true) && finished {
                        let path = sheet.upload.take().map(|upload| upload.path).unwrap_or_default();
                        sheet.notice = Some(format!("Uploaded {path}"));
                        self.load_current(&mut sheet);
                    } else {
                        self.send_upload(&mut sheet);
                    }
                }
                ComputerResult::UploadResume => {
                    Self::resume_upload_reply(&mut sheet, &value);
                    self.send_upload(&mut sheet);
                }
                ComputerResult::DownloadInfo => {
                    let path = sheet.download_path.clone();
                    let name = sheet.download_name.clone();
                    let download = Download {
                        path,
                        name,
                        size: value["size"].as_u64().unwrap_or(0),
                        sha256: s(&value, "sha256").to_owned(),
                        data: Vec::new(),
                    };
                    sheet.download = Some(download);
                    self.next_download(&mut sheet);
                }
                ComputerResult::Download => {
                    if let Some(download) = &mut sheet.download
                        && let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(s(&value, "data"))
                    {
                        download.data.extend_from_slice(&bytes);
                    }
                    let finished =
                        sheet.download.as_ref().is_some_and(|download| download.data.len() as u64 >= download.size);
                    if finished {
                        if let Some(download) = sheet.download.take() {
                            if verified_download(&download.data, &download.sha256) {
                                let folder = dirs::download_dir().unwrap_or_else(|| std::path::PathBuf::from("."));
                                let path = folder.join(&download.name);
                                match std::fs::write(&path, &download.data) {
                                    Ok(()) => sheet.notice = Some(format!("Saved {}", path.display())),
                                    Err(error) => {
                                        sheet.error = Some(format!("Could not save {}: {error}", path.display()));
                                    }
                                }
                            } else {
                                sheet.error = Some("The download failed its integrity check; try again".into());
                            }
                        }
                    } else {
                        self.next_download(&mut sheet);
                    }
                }
            },
        }
        self.overlays.insert(index, Overlay::Computer(sheet));
    }
    pub fn computer_key(&mut self, mut sheet: Box<ComputerSheet>, key: KeyEvent) -> Option<Overlay> {
        let enter = key.code == KeyCode::Enter;
        if sheet.approval.is_some() {
            if enter {
                let Some(approval) = sheet.approval.take() else { return Some(Overlay::Computer(sheet)) };
                self.computer_request(
                    &mut sheet,
                    "resolveComputerAction",
                    json!({"approvalId":s(&approval, "approvalId"),"approve":true}),
                    ComputerResult::Resolved,
                );
            } else if key.code == KeyCode::Esc {
                if let Some(approval) = sheet.approval.take() {
                    self.computer_request(
                        &mut sheet,
                        "resolveComputerAction",
                        json!({"approvalId":s(&approval, "approvalId"),"approve":false}),
                        ComputerResult::Resolved,
                    );
                }
            }
            return Some(Overlay::Computer(sheet));
        }
        if sheet.terminal_input {
            if key.code == KeyCode::Esc {
                sheet.terminal_input = false;
            } else if let Some(id) = sheet.terminal_tab.clone() {
                let bytes = match key.code {
                    KeyCode::Enter => b"\r".to_vec(),
                    KeyCode::Backspace => vec![8],
                    KeyCode::Tab => b"\t".to_vec(),
                    KeyCode::Char(c) if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        vec![u8::try_from(c).unwrap_or(b'c') & 0x1f]
                    }
                    KeyCode::Char(c) => c.to_string().into_bytes(),
                    _ => vec![],
                };
                if !bytes.is_empty() {
                    let data = base64::engine::general_purpose::STANDARD.encode(bytes);
                    self.computer_request(
                        &mut sheet,
                        "writeTerminalTab",
                        json!({"tabId":id,"data":data}),
                        ComputerResult::Changed,
                    );
                }
            }
            return Some(Overlay::Computer(sheet));
        }
        if key.code == KeyCode::Esc {
            if sheet.mode != ComputerMode::Browse {
                sheet.mode = ComputerMode::Browse;
            } else if sheet.terminal_tab.is_some() && sheet.tab == 4 {
                sheet.terminal_tab = None;
                sheet.terminal_output.clear();
            } else if sheet.preview.take().is_none()
                && sheet.preview_image.take().is_none()
                && sheet.history.take().is_none()
            {
                return None;
            }
        } else if key.code == KeyCode::Tab {
            sheet.preview = None;
            sheet.preview_image = None;
            sheet.history = None;
            sheet.git_diff = None;
            sheet.tab = (sheet.tab + 1) % 7;
            sheet.mode = ComputerMode::Browse;
            sheet.scroll = 0;
            sheet.rows.clear();
            sheet.cursor = 0;
            self.load_current(&mut sheet);
        } else if sheet.busy {
            return Some(Overlay::Computer(sheet));
        } else if sheet.mode != ComputerMode::Browse {
            if enter {
                let before = sheet.mode;
                self.computer_submit(&mut sheet);
                if sheet.mode == before {
                    sheet.mode = ComputerMode::Browse;
                }
            } else {
                match sheet.mode {
                    ComputerMode::Path => sheet.path.key(key),
                    ComputerMode::Site => sheet.site.key(key),
                    ComputerMode::SnapshotLabel => sheet.label.key(key),
                    ComputerMode::SnapshotRetention => sheet.retention.key(key),
                    ComputerMode::Commit => sheet.message.key(key),
                    ComputerMode::Branch | ComputerMode::Switch => sheet.branch.key(key),
                    ComputerMode::PullRequest => sheet.pr_title.key(key),
                    ComputerMode::PullRequestBody => sheet.pr_body.key(key),
                    ComputerMode::UploadPath => sheet.upload_path.key(key),
                    ComputerMode::Search => sheet.search.key(key),
                    ComputerMode::Rename => sheet.rename.key(key),
                    _ => {}
                }
            }
        } else if key.code == KeyCode::Char('r') && ctrl(key) {
            self.load_current(&mut sheet);
        } else if sheet.tab == 0
            && sheet.mode == ComputerMode::Browse
            && matches!(key.code, KeyCode::Char('l' | 'c'))
            && sheet.state["protectedBrowserAvailable"] == true
            && sheet.state["screen"]["protectedEntry"].is_object()
        {
            let code = key.code == KeyCode::Char('c');
            let id = s(&sheet.state["screen"]["protectedEntry"], "id").to_owned();
            self.overlays.push(Overlay::Computer(sheet));
            return Some(Overlay::Fields(Box::new(super::protected_fill_fields(&id, code))));
        } else {
            match sheet.tab {
                0 => self.computer_status_key(&mut sheet, key),
                1 => self.computer_files_key(&mut sheet, key),
                2 => self.computer_snapshots_key(&mut sheet, key),
                3 => self.computer_git_key(&mut sheet, key),
                4 => self.computer_terminal_key(&mut sheet, key),
                5 => self.computer_health_key(&mut sheet, key),
                _ => self.computer_scroll_key(&mut sheet, key),
            }
        }
        Some(Overlay::Computer(sheet))
    }
    fn computer_submit(&mut self, sheet: &mut ComputerSheet) {
        match sheet.mode {
            ComputerMode::Path => {
                let path = sheet.path.text.clone();
                self.computer_request(sheet, "listComputerFiles", json!({"path":path}), ComputerResult::Files);
            }
            ComputerMode::Site => {
                let site = sheet.site.text.clone();
                self.computer_request(sheet, "beginProtectedEntry", json!({"site":site}), ComputerResult::Changed);
            }
            ComputerMode::SnapshotLabel => {
                let label = sheet.label.text.clone();
                self.computer_request(
                    sheet,
                    "createWorkspaceSnapshot",
                    json!({"label":label}),
                    ComputerResult::Changed,
                );
            }
            ComputerMode::SnapshotRetention => {
                let text = sheet.retention.text.trim().to_owned();
                let mut parts = text.split_whitespace();
                let Some(keep) = parts.next().and_then(|keep| keep.parse::<u64>().ok()) else {
                    sheet.error = Some("Type the number of snapshots to keep, then an optional age in days".into());
                    return;
                };
                let days = match parts.next() {
                    None => Value::Null,
                    Some(days) => match days.parse::<u64>() {
                        Ok(days) => json!(days),
                        Err(_) => {
                            sheet.error = Some("The age limit is a whole number of days".into());
                            return;
                        }
                    },
                };
                self.computer_request(
                    sheet,
                    "setSnapshotRetention",
                    json!({"keep":keep,"days":days}),
                    ComputerResult::Snapshots,
                );
            }
            ComputerMode::Commit => {
                let message = sheet.message.text.clone();
                self.computer_request(
                    sheet,
                    "prepareComputerAction",
                    json!({"action":"git.commit","message":message,"all":true}),
                    ComputerResult::Approval,
                );
            }
            ComputerMode::Branch => {
                let name = sheet.branch.text.clone();
                self.computer_request(
                    sheet,
                    "prepareComputerAction",
                    json!({"action":"git.branch","name":name}),
                    ComputerResult::Approval,
                );
            }
            ComputerMode::Switch => {
                let name = sheet.branch.text.clone();
                self.computer_request(
                    sheet,
                    "prepareComputerAction",
                    json!({"action":"git.checkout","name":name}),
                    ComputerResult::Approval,
                );
            }
            ComputerMode::PullRequest => {
                sheet.notice = Some("Title saved; type the description, then Enter".into());
                sheet.mode = ComputerMode::PullRequestBody;
            }
            ComputerMode::PullRequestBody => {
                let title = sheet.pr_title.text.clone();
                let body = sheet.pr_body.text.clone();
                let base = if sheet.branch.text.trim().is_empty() {
                    sheet.git.as_ref().and_then(|git| git["defaultBranch"].as_str()).unwrap_or("main").to_owned()
                } else {
                    sheet.branch.text.trim().to_owned()
                };
                self.computer_request(
                    sheet,
                    "prepareComputerAction",
                    json!({"action":"git.pullRequest","title":title,"body":body,"base":base}),
                    ComputerResult::Approval,
                );
            }
            ComputerMode::Rename => {
                let Some(row) = sheet.rows.get(sheet.cursor) else { return };
                let path = if sheet.folder.is_empty() {
                    s(row, "name").to_owned()
                } else {
                    format!("{}/{}", sheet.folder, s(row, "name"))
                };
                let name = sheet.rename.text.clone();
                self.computer_request(
                    sheet,
                    "prepareComputerAction",
                    json!({"action":"file.rename","path":path,"name":name}),
                    ComputerResult::Approval,
                );
            }
            ComputerMode::Search => {
                let query = sheet.search.text.clone();
                if let Some(id) = sheet.terminal_tab.clone() {
                    self.computer_request(
                        sheet,
                        "searchTerminalTab",
                        json!({"tabId":id,"query":query}),
                        ComputerResult::TerminalSearch,
                    );
                }
            }
            ComputerMode::UploadPath => {
                let source = sheet.upload_path.text.trim().to_owned();
                let name = std::path::Path::new(&source)
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "upload".into());
                match std::fs::read(&source) {
                    Ok(data) if data.len() <= 100 * 1024 * 1024 => {
                        let path = if sheet.folder.is_empty() { name } else { format!("{}/{}", sheet.folder, name) };
                        let upload = Upload {
                            path: path.clone(),
                            id: uuid::Uuid::new_v4().to_string().replace('-', ""),
                            data,
                            offset: 0,
                        };
                        sheet.upload = Some(upload);
                        self.send_upload(sheet);
                    }
                    Ok(_) => sheet.error = Some("A workspace file is at most 100 MiB".into()),
                    Err(error) => sheet.error = Some(format!("Could not read {source}: {error}")),
                }
            }
            _ => {}
        }
    }
    fn send_upload(&mut self, sheet: &mut ComputerSheet) {
        let Some(upload) = &mut sheet.upload else { return };
        let end = (upload.offset + 384 * 1024).min(upload.data.len());
        let part = &upload.data[upload.offset..end];
        let body = json!({"path":upload.path,"uploadId":upload.id,"offset":upload.offset,
            "data":base64::engine::general_purpose::STANDARD.encode(part),"done":end >= upload.data.len()});
        upload.offset = end;
        self.computer_request(sheet, "uploadWorkspaceFile", body, ComputerResult::Upload);
    }

    /// Asks the host where an interrupted upload stands, then continues from that byte.
    fn resume_upload(&mut self, sheet: &mut ComputerSheet) {
        let Some(upload) = &sheet.upload else { return };
        let body = json!({"path":upload.path,"uploadId":upload.id,"offset":0,"data":"","done":false});
        sheet.error = None;
        sheet.notice = Some("Asking the host where to resume…".into());
        self.computer_request(sheet, "uploadWorkspaceFile", body, ComputerResult::UploadResume);
    }

    /// Applies the host's `resume` answer: the bytes it already holds become the new offset.
    fn resume_upload_reply(sheet: &mut ComputerSheet, value: &Value) {
        let Some(upload) = &mut sheet.upload else { return };
        match value["resume"].as_u64() {
            Some(size) => upload.offset = usize::try_from(size).unwrap_or(upload.offset),
            None => upload.offset = 0,
        }
        sheet.notice = Some(format!("Resuming {} at {} bytes", upload.path, upload.offset));
    }
    fn computer_status_key(&mut self, sheet: &mut ComputerSheet, key: KeyEvent) {
        match key.code {
            KeyCode::Char('0'..='3') => {
                let mut permissions = sheet.state["permissions"].clone();
                if !permissions.is_object() {
                    return;
                }
                let mut enabled = sheet.state["enabled"] == true;
                let name = match key.code {
                    KeyCode::Char('1') => Some("browser"),
                    KeyCode::Char('2') => Some("files"),
                    KeyCode::Char('3') => Some("shell"),
                    _ => None,
                };
                if let Some(name) = name {
                    permissions[name] = (permissions[name] != true).into();
                } else {
                    enabled = !enabled;
                }
                self.computer_request(
                    sheet,
                    "updateBot",
                    json!({"id":sheet.bot,"computer":enabled,"computerPermissions":permissions}),
                    ComputerResult::Changed,
                );
            }
            KeyCode::Char('p') => sheet.mode = ComputerMode::Site,
            KeyCode::Char('b')
                if sheet.state["protectedBrowserAvailable"] == true
                    && sheet.state["screen"]["protectedEntry"].is_object() =>
            {
                self.computer_request(
                    sheet,
                    "openProtectedBrowser",
                    json!({"id":sheet.state["screen"]["protectedEntry"]["id"]}),
                    ComputerResult::Changed,
                );
            }
            KeyCode::Char('f') if sheet.state["screen"]["protectedEntry"].is_object() => {
                self.computer_request(
                    sheet,
                    "finishProtectedEntry",
                    json!({"id":sheet.state["screen"]["protectedEntry"]["id"]}),
                    ComputerResult::Changed,
                );
            }
            KeyCode::Char('h')
                if sheet.state["protectedBrowserAvailable"] == true
                    && sheet.state["screen"]["protectedEntry"].is_object() =>
            {
                self.computer_request(
                    sheet,
                    "finishProtectedEntry",
                    json!({"id":sheet.state["screen"]["protectedEntry"]["id"],"keepSession":true}),
                    ComputerResult::Changed,
                );
            }
            _ => {}
        }
    }
    fn computer_files_key(&mut self, sheet: &mut ComputerSheet, key: KeyEvent) {
        if let Some(history) = &sheet.history {
            if key.code == KeyCode::Char('m') {
                // The next page of older changes; the list already on screen stays.
                if let Some(next) = history["next"].as_u64().and_then(|next| usize::try_from(next).ok()) {
                    let path = if sheet.history_path.is_empty() {
                        s(history, "path").to_owned()
                    } else {
                        sheet.history_path.clone()
                    };
                    sheet.history_before = next;
                    self.computer_request(
                        sheet,
                        "workspaceFileHistory",
                        json!({"path":path,"before":next}),
                        ComputerResult::History,
                    );
                } else {
                    sheet.notice = Some("That is the oldest change recorded".into());
                }
            } else {
                self.computer_scroll_key(sheet, key);
            }
            return;
        }
        if sheet.preview.is_some() || sheet.preview_image.is_some() {
            self.computer_scroll_key(sheet, key);
            return;
        }
        match key.code {
            KeyCode::Char('/') => sheet.mode = ComputerMode::Path,
            KeyCode::Char('u') => sheet.mode = ComputerMode::UploadPath,
            KeyCode::Char('U') if sheet.upload.is_some() => self.resume_upload(sheet),
            KeyCode::Up => sheet.cursor = sheet.cursor.saturating_sub(1),
            KeyCode::Down => sheet.cursor = (sheet.cursor + 1).min(sheet.rows.len().saturating_sub(1)),
            KeyCode::Char('n') => {
                if let Some(row) = sheet.rows.get(sheet.cursor) {
                    sheet.rename = Editor::with(s(row, "name"));
                    sheet.mode = ComputerMode::Rename;
                }
            }
            KeyCode::Char('d') => {
                if let Some(row) =
                    sheet.rows.get(sheet.cursor).filter(|row| row["directory"] != true && row["link"] != true)
                {
                    let path = if sheet.folder.is_empty() {
                        s(row, "name").to_owned()
                    } else {
                        format!("{}/{}", sheet.folder, s(row, "name"))
                    };
                    self.computer_request(
                        sheet,
                        "prepareComputerAction",
                        json!({"action":"file.delete","path":path}),
                        ComputerResult::Approval,
                    );
                }
            }
            KeyCode::Char('h') => {
                if let Some(row) =
                    sheet.rows.get(sheet.cursor).filter(|row| row["directory"] != true && row["link"] != true)
                {
                    let path = if sheet.folder.is_empty() {
                        s(row, "name").to_owned()
                    } else {
                        format!("{}/{}", sheet.folder, s(row, "name"))
                    };
                    sheet.history_path = path.clone();
                    sheet.history_before = 0;
                    self.computer_request(sheet, "workspaceFileHistory", json!({"path":path}), ComputerResult::History);
                }
            }
            KeyCode::Char('s') => {
                if let Some(row) =
                    sheet.rows.get(sheet.cursor).filter(|row| row["directory"] != true && row["link"] != true)
                {
                    sheet.download_name = s(row, "name").to_owned();
                    sheet.download_path = if sheet.folder.is_empty() {
                        sheet.download_name.clone()
                    } else {
                        format!("{}/{}", sheet.folder, sheet.download_name)
                    };
                    self.computer_request(
                        sheet,
                        "workspaceFileInfo",
                        json!({"path":sheet.download_path}),
                        ComputerResult::DownloadInfo,
                    );
                }
            }
            KeyCode::Enter => {
                if let Some(row) = sheet.rows.get(sheet.cursor).filter(|row| row["link"] != true) {
                    let path = if sheet.folder.is_empty() {
                        s(row, "name").to_owned()
                    } else {
                        format!("{}/{}", sheet.folder, s(row, "name"))
                    };
                    let directory = row["directory"] == true;
                    sheet.preview_path = if directory { String::new() } else { path.clone() };
                    self.computer_request(
                        sheet,
                        if directory { "listComputerFiles" } else { "readComputerFile" },
                        json!({"path":path}),
                        if directory { ComputerResult::Files } else { ComputerResult::Preview },
                    );
                }
            }
            _ => {}
        }
    }
    fn next_download(&mut self, sheet: &mut ComputerSheet) {
        let Some(download) = &sheet.download else { return };
        let body = json!({"path":download.path,"offset":download.data.len()});
        self.computer_request(sheet, "downloadWorkspaceFile", body, ComputerResult::Download);
    }
    fn computer_snapshots_key(&mut self, sheet: &mut ComputerSheet, key: KeyEvent) {
        if sheet.diff.is_some() {
            match key.code {
                KeyCode::Up => sheet.cursor = sheet.cursor.saturating_sub(1),
                KeyCode::Down => sheet.cursor = (sheet.cursor + 1).min(sheet.rows.len().saturating_sub(1)),
                KeyCode::Char(' ') => {
                    if let Some(row) = sheet.rows.get(sheet.cursor).filter(|row| s(row, "kind") != "added") {
                        let path = s(row, "path").to_owned();
                        if !sheet.chosen.remove(&path) {
                            sheet.chosen.insert(path);
                        }
                    }
                }
                KeyCode::Char('r') => {
                    let Some(id) = sheet.selected_snapshot.clone() else { return };
                    let paths: Vec<String> = if sheet.chosen.is_empty() {
                        sheet
                            .rows
                            .iter()
                            .filter(|row| s(row, "kind") != "added")
                            .map(|row| s(row, "path").to_owned())
                            .collect()
                    } else {
                        sheet.chosen.iter().cloned().collect()
                    };
                    self.computer_request(
                        sheet,
                        "prepareComputerAction",
                        json!({"action":"snapshot.restore","snapshotId":id,"paths":paths}),
                        ComputerResult::Approval,
                    );
                }
                KeyCode::Esc => {
                    sheet.diff = None;
                    sheet.rows = sheet.snapshots.clone();
                    sheet.chosen.clear();
                }
                _ => self.computer_scroll_key(sheet, key),
            }
            return;
        }
        match key.code {
            KeyCode::Char('c') => sheet.mode = ComputerMode::SnapshotLabel,
            KeyCode::Char('k') => {
                let keep = sheet.snapshot_retention["keep"].as_u64().unwrap_or(60);
                let days = sheet.snapshot_retention["days"].as_u64();
                sheet.retention = Editor::with(&match days {
                    Some(days) => format!("{keep} {days}"),
                    None => keep.to_string(),
                });
                sheet.mode = ComputerMode::SnapshotRetention;
            }
            KeyCode::Char('C') => self.computer_request(
                sheet,
                "prepareComputerAction",
                json!({"action":"snapshot.cleanup"}),
                ComputerResult::Approval,
            ),
            KeyCode::Up => sheet.cursor = sheet.cursor.saturating_sub(1),
            KeyCode::Down => sheet.cursor = (sheet.cursor + 1).min(sheet.snapshots.len().saturating_sub(1)),
            KeyCode::Enter => {
                if let Some(row) = sheet.snapshots.get(sheet.cursor) {
                    let id = s(row, "id").to_owned();
                    sheet.selected_snapshot = Some(id.clone());
                    self.computer_request(
                        sheet,
                        "workspaceSnapshotDiff",
                        json!({"snapshotId":id}),
                        ComputerResult::Diff,
                    );
                }
            }
            KeyCode::Char('d') => {
                if let Some(row) = sheet.snapshots.get(sheet.cursor) {
                    let id = s(row, "id").to_owned();
                    self.computer_request(
                        sheet,
                        "prepareComputerAction",
                        json!({"action":"snapshot.delete","snapshotId":id}),
                        ComputerResult::Approval,
                    );
                }
            }
            _ => {}
        }
    }
    fn computer_git_key(&mut self, sheet: &mut ComputerSheet, key: KeyEvent) {
        match key.code {
            KeyCode::Char('c') => sheet.mode = ComputerMode::Commit,
            KeyCode::Char('b') => sheet.mode = ComputerMode::Branch,
            KeyCode::Char('s') => sheet.mode = ComputerMode::Switch,
            KeyCode::Char('B') => sheet.mode = ComputerMode::PullRequestBody,
            KeyCode::Char('p') => self.computer_request(
                sheet,
                "prepareComputerAction",
                json!({"action":"git.push"}),
                ComputerResult::Approval,
            ),
            KeyCode::Char('P') => sheet.mode = ComputerMode::PullRequest,
            KeyCode::Char('d') => self.computer_request(sheet, "gitDiff", json!({}), ComputerResult::GitDiff),
            KeyCode::Up => sheet.cursor = sheet.cursor.saturating_sub(1),
            KeyCode::Down => sheet.cursor = (sheet.cursor + 1).min(sheet.rows.len().saturating_sub(1)),
            KeyCode::Enter => {
                if let Some(row) = sheet.rows.get(sheet.cursor) {
                    if row["status"].is_string() {
                        self.computer_request(
                            sheet,
                            "gitDiff",
                            json!({"path":s(row, "path")}),
                            ComputerResult::GitDiff,
                        );
                    }
                }
            }
            _ => self.computer_scroll_key(sheet, key),
        }
    }
    fn computer_terminal_key(&mut self, sheet: &mut ComputerSheet, key: KeyEvent) {
        match key.code {
            KeyCode::Char('n' | 'N') => {
                let cols = 100;
                let rows = 30;
                let snapshot_before = key.code == KeyCode::Char('N');
                self.computer_request(
                    sheet,
                    "openTerminalTab",
                    json!({"cols":cols,"rows":rows,"snapshotBefore":snapshot_before}),
                    ComputerResult::Opened,
                );
            }
            KeyCode::Char('c') => {
                crate::tui::app::copy(&sheet.terminal_output);
                sheet.notice = Some("Copied the terminal output".into());
            }
            KeyCode::Char('R') => {
                // Reconnect the whole tab: the host replays its scrollback, so a dropped stream or a
                // restarted host leaves nothing missing.
                if let Some(id) = sheet.terminal_tab.clone() {
                    sheet.terminal_output.clear();
                    sheet.terminal_since = 0;
                    sheet.terminal_matches.clear();
                    self.computer_request(sheet, "reconnectTerminalTab", json!({"tabId":id}), ComputerResult::Terminal);
                } else {
                    sheet.notice = Some("Choose a terminal first".into());
                }
            }
            KeyCode::Char('x') => {
                if let Some(id) = sheet.terminal_tab.clone() {
                    self.computer_request(
                        sheet,
                        "prepareComputerAction",
                        json!({"action":"terminal.close","tabId":id}),
                        ComputerResult::Approval,
                    );
                }
            }
            KeyCode::Char('/') => sheet.mode = ComputerMode::Search,
            KeyCode::Char('i') => sheet.terminal_input = true,
            KeyCode::Char('r') => {
                if let Some(id) = sheet.terminal_tab.clone() {
                    self.computer_request(
                        sheet,
                        "readTerminalTab",
                        json!({"tabId":id,"since":sheet.terminal_since}),
                        ComputerResult::Terminal,
                    );
                }
            }
            KeyCode::Up => sheet.cursor = sheet.cursor.saturating_sub(1),
            KeyCode::Down => sheet.cursor = (sheet.cursor + 1).min(sheet.tabs.len().saturating_sub(1)),
            KeyCode::Enter => {
                if let Some(row) = sheet.tabs.get(sheet.cursor) {
                    sheet.terminal_tab = Some(s(row, "id").to_owned());
                    sheet.terminal_output.clear();
                    sheet.terminal_since = 0;
                    self.computer_request(
                        sheet,
                        "reconnectTerminalTab",
                        json!({"tabId":s(row, "id")}),
                        ComputerResult::Terminal,
                    );
                }
            }
            _ => self.computer_scroll_key(sheet, key),
        }
    }
    fn computer_health_key(&mut self, sheet: &mut ComputerSheet, key: KeyEvent) {
        match key.code {
            KeyCode::Up => sheet.cursor = sheet.cursor.saturating_sub(1),
            KeyCode::Down => sheet.cursor = (sheet.cursor + 1).min(sheet.rows.len().saturating_sub(1)),
            KeyCode::Char(' ') => {
                if let Some(row) = sheet.rows.get(sheet.cursor) {
                    let id = s(row, "id").to_owned();
                    if !sheet.chosen.remove(&id) {
                        sheet.chosen.insert(id);
                    }
                }
            }
            KeyCode::Char('c') => {
                if !sheet.chosen.is_empty() {
                    let ids: Vec<String> = sheet.chosen.iter().cloned().collect();
                    self.computer_request(
                        sheet,
                        "prepareComputerAction",
                        json!({"action":"cleanup","candidateIds":ids}),
                        ComputerResult::Approval,
                    );
                }
            }
            _ => self.computer_scroll_key(sheet, key),
        }
    }
    fn computer_scroll_key(&mut self, sheet: &mut ComputerSheet, key: KeyEvent) {
        match key.code {
            KeyCode::Down | KeyCode::PageDown => sheet.scroll = sheet.scroll.saturating_add(1),
            KeyCode::Up | KeyCode::PageUp => sheet.scroll = sheet.scroll.saturating_sub(1),
            _ => {}
        }
    }
}

fn strip_terminal(text: &str) -> String {
    text.chars().filter(|c| !c.is_control() || *c == '\n' || *c == '\t').collect()
}

fn sha256(bytes: &[u8]) -> String {
    use sha2::{Digest as _, Sha256};
    format!("{:x}", Sha256::digest(bytes))
}

/// A terminal download is saved only when its bytes match the SHA-256 the host reported.
fn verified_download(data: &[u8], expected: &str) -> bool {
    expected.len() == 64 && sha256(data) == expected
}

#[cfg(test)]
mod tests {
    use super::verified_download;

    #[test]
    fn a_terminal_download_must_match_its_sha256() {
        let data = b"a workspace file";
        let digest = super::sha256(data);
        assert!(verified_download(data, &digest));
        assert!(!verified_download(data, &"0".repeat(64)));
        assert!(!verified_download(data, "not-a-digest"));
    }
}
