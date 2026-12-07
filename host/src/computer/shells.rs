//! Several interactive terminals per bot, each a real PTY in its workspace. The host keeps a bounded
//! scrollback so a client can reconnect, search and copy without the terminal having to still be
//! attached. Desktop and TUI type into a tab; phones only read and approve closing one.

use crate::LockExt;
use anyhow::{Result, anyhow, bail, ensure};
use base64::Engine as _;
use portable_pty::{Child, CommandBuilder, MasterPty, PtySize, native_pty_system};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::{Read as _, Write as _};
use std::path::Path;
use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

const SCROLLBACK: usize = 512 * 1024;
const MAX_TABS: usize = 8;
const MAX_INPUT: usize = 64 * 1024;
const LINGER: Duration = Duration::from_mins(30);

enum Input {
    Data(Vec<u8>),
    Kill,
}

struct Output {
    scrollback: Vec<u8>,
    /// Bytes scrolled out of the buffer; a client that asks from before this gets a reset.
    dropped: u64,
    exit: Option<i32>,
}

pub struct Tab {
    bot: String,
    title: String,
    cwd: String,
    created_at: i64,
    last_at: AtomicI64,
    input: mpsc::UnboundedSender<Input>,
    output: Mutex<Output>,
    started: Instant,
}

impl Tab {
    fn push(&self, bytes: &[u8]) {
        let mut out = self.output.locked();
        out.scrollback.extend_from_slice(bytes);
        if out.scrollback.len() > SCROLLBACK {
            let cut = out.scrollback.len() - SCROLLBACK;
            out.scrollback.drain(..cut);
            out.dropped += cut as u64;
        }
        self.last_at.store(crate::store::now_ms(), Ordering::Relaxed);
    }

    fn finish(&self, code: i32) {
        self.output.locked().exit = Some(code);
        self.last_at.store(crate::store::now_ms(), Ordering::Relaxed);
    }

    fn alive(&self) -> bool {
        self.output.locked().exit.is_none()
    }

    fn meta(&self, id: &str) -> Value {
        let out = self.output.locked();
        json!({
            "id": id,
            "title": self.title,
            "cwd": self.cwd,
            "createdAt": self.created_at,
            "lastActivity": self.last_at.load(Ordering::Relaxed),
            "alive": out.exit.is_none(),
            "exit": out.exit,
            "size": out.scrollback.len(),
        })
    }
}

#[derive(Default)]
pub struct Shells {
    tabs: Mutex<HashMap<String, Arc<Tab>>>,
    next_title: AtomicU64,
}

impl Shells {
    /// `openTerminalTab {botId, cols?, rows?}`: a new shell in the bot's folder.
    pub fn open(self: &Arc<Self>, bot: &str, cwd: &Path, cols: u16, rows: u16) -> Result<Value> {
        ensure!(cwd.is_dir(), "This bot's folder is missing");
        let mut tabs = self.tabs.locked();
        let alive = tabs.values().filter(|tab| tab.bot == bot && tab.alive()).count();
        ensure!(alive < MAX_TABS, "This bot already has {MAX_TABS} open terminals; close one first");
        let number = self.next_title.fetch_add(1, Ordering::Relaxed) + 1;
        let (program, args) = shell();
        let portable_pty::PtyPair { master, slave } = native_pty_system().openpty(size(cols, rows))?;
        let mut builder = CommandBuilder::new(program);
        builder.args(&args);
        builder.cwd(cwd.as_os_str());
        builder.env("TERM", "xterm-256color");
        builder.env("COLORTERM", "truecolor");
        let child = slave.spawn_command(builder)?;
        drop(slave);
        let (tx, rx) = mpsc::unbounded_channel();
        let id = uuid::Uuid::new_v4().to_string();
        let title = format!("Terminal {number}");
        let tab = Arc::new(Tab {
            bot: bot.to_owned(),
            title: title.clone(),
            cwd: cwd.to_string_lossy().into_owned(),
            created_at: crate::store::now_ms(),
            last_at: AtomicI64::new(crate::store::now_ms()),
            input: tx,
            output: Mutex::new(Output { scrollback: Vec::new(), dropped: 0, exit: None }),
            started: Instant::now(),
        });
        tabs.insert(id.clone(), tab.clone());
        tokio::spawn(run(self.clone(), id.clone(), tab, master, child, rx));
        Ok(json!({"id": id, "title": title, "cwd": cwd.to_string_lossy(), "createdAt": crate::store::now_ms()}))
    }

    /// `terminalTabs {botId}`: every tab of the bot, including finished ones kept for their history.
    pub fn list(&self, bot: &str) -> Value {
        let tabs = self.tabs.locked();
        let mut rows: Vec<Value> =
            tabs.iter().filter(|(_, tab)| tab.bot == bot).map(|(id, tab)| tab.meta(id)).collect();
        rows.sort_by(|a, b| a["createdAt"].as_i64().cmp(&b["createdAt"].as_i64()));
        json!({"tabs": rows})
    }

    /// `readTerminalTab {botId, tabId, since?}`: new output from `since`, or a reset when the oldest
    /// bytes have already scrolled out. `offset` is the byte position to pass next.
    pub fn read(&self, bot: &str, id: &str, since: u64) -> Result<Value> {
        let tab = self.tab(bot, id)?;
        let out = tab.output.locked();
        let start = out.dropped;
        let end = start + out.scrollback.len() as u64;
        let from = since.max(start);
        let reset = since < start;
        let begin = usize::try_from(from - start).unwrap_or(0).min(out.scrollback.len());
        Ok(json!({
            "id": id,
            "data": base64::engine::general_purpose::STANDARD.encode(&out.scrollback[begin..]),
            "offset": end,
            "start": start,
            "reset": reset,
            "alive": out.exit.is_none(),
            "exit": out.exit,
            "size": out.scrollback.len(),
        }))
    }

    /// The full scrollback, for a client that just (re)connected.
    pub fn reconnect(&self, bot: &str, id: &str) -> Result<Value> {
        let mut value = self.read(bot, id, 0)?;
        let tab = self.tab(bot, id)?;
        value["title"] = json!(tab.title);
        value["cwd"] = json!(tab.cwd);
        Ok(value)
    }

    pub fn write(&self, bot: &str, id: &str, data: &str) -> Result<()> {
        let tab = self.tab(bot, id)?;
        ensure!(tab.alive(), "That terminal has exited; open a new one");
        let bytes = base64::engine::general_purpose::STANDARD.decode(data)?;
        ensure!(!bytes.is_empty() && bytes.len() <= MAX_INPUT, "A keystroke batch is at most 64 KiB");
        let _ = tab.input.send(Input::Data(bytes));
        Ok(())
    }

    /// Case-insensitive search over the tab's text, one result per matching line.
    pub fn search(&self, bot: &str, id: &str, query: &str) -> Result<Value> {
        ensure!(!query.trim().is_empty() && query.len() <= 200, "Search for 1 to 200 characters");
        let tab = self.tab(bot, id)?;
        let out = tab.output.locked();
        let text = visible_text(&String::from_utf8_lossy(&out.scrollback));
        let needle = query.to_lowercase();
        let mut matches = Vec::new();
        for (index, line) in text.lines().enumerate() {
            if line.to_lowercase().contains(&needle) {
                matches.push(json!({"line": index + 1, "text": line.chars().take(500).collect::<String>()}));
                if matches.len() == 50 {
                    break;
                }
            }
        }
        Ok(json!({"query": query, "matches": matches, "truncated": matches.len() == 50}))
    }

    /// Close one tab and stop everything it started. The scrollback goes with it.
    pub fn close(&self, bot: &str, id: &str) -> Result<Value> {
        let mut tabs = self.tabs.locked();
        let Some(tab) = tabs.get(id) else { bail!("That terminal is gone") };
        ensure!(tab.bot == bot, "That terminal belongs to another bot");
        let tab = tabs.remove(id).ok_or_else(|| anyhow!("That terminal is gone"))?;
        let _ = tab.input.send(Input::Kill);
        Ok(json!({"closed": id, "title": tab.title}))
    }

    /// Remove finished tabs older than the linger window, called when a new one opens.
    pub fn sweep(&self) {
        let now = Instant::now();
        self.tabs.locked().retain(|_, tab| tab.alive() || now.duration_since(tab.started) < LINGER);
    }

    fn tab(&self, bot: &str, id: &str) -> Result<Arc<Tab>> {
        let tab = self.tabs.locked().get(id).cloned().ok_or_else(|| anyhow!("That terminal is gone"))?;
        ensure!(tab.bot == bot, "That terminal belongs to another bot");
        Ok(tab)
    }
}

fn shell() -> (String, Vec<String>) {
    #[cfg(windows)]
    {
        let program = crate::shell::program("powershell").to_string_lossy().into_owned();
        (program, vec!["-NoLogo".to_owned()])
    }
    #[cfg(not(windows))]
    {
        let program = std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".to_owned());
        (program, vec!["-l".to_owned()])
    }
}

fn size(cols: u16, rows: u16) -> PtySize {
    PtySize { rows: rows.max(4), cols: cols.max(20), pixel_width: 0, pixel_height: 0 }
}

const CURSOR_QUERY: &[u8] = b"\x1b[6n";
const CURSOR_REPLY: &[u8] = b"\x1b[2;1R";

fn without_cursor_query(chunk: &[u8]) -> Option<Vec<u8>> {
    let at = chunk.windows(CURSOR_QUERY.len()).position(|w| w == CURSOR_QUERY)?;
    Some([&chunk[..at], &chunk[at + CURSOR_QUERY.len()..]].concat())
}

async fn run(
    shells: Arc<Shells>,
    id: String,
    tab: Arc<Tab>,
    master: Box<dyn MasterPty + Send>,
    mut child: Box<dyn Child + Send + Sync>,
    mut rx: mpsc::UnboundedReceiver<Input>,
) {
    let mut killer = child.clone_killer();
    let streams = master.try_clone_reader().and_then(|reader| Ok((reader, master.take_writer()?)));
    let (mut reader, mut writer) = match streams {
        Ok(streams) => streams,
        Err(error) => {
            tracing::warn!(error = format!("{error:#}"), "workspace terminal has no streams");
            let _ = killer.kill();
            tab.finish(-1);
            return;
        }
    };
    let mut pump = {
        let tab = tab.clone();
        tokio::task::spawn_blocking(move || {
            let mut buf = vec![0u8; 16 * 1024];
            let mut answered = !cfg!(windows);
            while let Ok(n @ 1..) = reader.read(&mut buf) {
                match without_cursor_query(&buf[..n]).filter(|_| !answered) {
                    Some(rest) => {
                        answered = true;
                        let _ = tab.input.send(Input::Data(CURSOR_REPLY.to_vec()));
                        tab.push(&rest);
                    }
                    None => tab.push(&buf[..n]),
                }
            }
        })
    };
    let mut wait = tokio::task::spawn_blocking(move || child.wait());
    let status = loop {
        tokio::select! {
            status = &mut wait => break status,
            input = rx.recv() => match input {
                Some(Input::Data(bytes)) => {
                    if let Err(error) = writer.write_all(&bytes) {
                        tracing::info!(%error, "workspace terminal write failed");
                    }
                }
                Some(Input::Kill) | None => {
                    let _ = killer.kill();
                }
            },
        }
    };
    let _ = tokio::time::timeout(Duration::from_secs(1), &mut pump).await;
    drop((writer, master));
    let code = match status {
        Ok(Ok(status)) => i32::try_from(status.exit_code()).unwrap_or(-1),
        _ => -1,
    };
    tab.finish(code);
    shells.sweep();
    tracing::info!(term = %id, code, "workspace terminal finished");
}

/// Removes the color and cursor control an interactive shell emits, so search reads as the person does.
pub(crate) fn visible_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\u{1b}' {
            if c != '\r' {
                out.push(c);
            }
            continue;
        }
        match chars.next() {
            Some('[') => {
                for next in chars.by_ref() {
                    if ('@'..='~').contains(&next) {
                        break;
                    }
                }
            }
            Some(']') => {
                for next in chars.by_ref() {
                    if next == '\u{7}' {
                        break;
                    }
                }
            }
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::Engine as _;

    #[test]
    fn search_strips_color_and_carriage_returns() {
        assert_eq!(visible_text("\u{1b}[32mhello\u{1b}[0m\r\nworld"), "hello\nworld");
    }

    fn sheet() -> (Shells, String) {
        let shells = Shells::default();
        let (input, _rx) = mpsc::unbounded_channel();
        let id = "tab-1".to_owned();
        let tab = Arc::new(Tab {
            bot: "bot".into(),
            title: "Terminal 1".into(),
            cwd: "/tmp".into(),
            created_at: 1,
            last_at: AtomicI64::new(1),
            input,
            output: Mutex::new(Output { scrollback: b"hello".to_vec(), dropped: 0, exit: None }),
            started: Instant::now(),
        });
        shells.tabs.locked().insert(id.clone(), tab);
        (shells, id)
    }

    #[test]
    fn reads_from_an_offset_and_returns_the_whole_buffer_on_reconnect() {
        let (shells, id) = sheet();
        let chunk = shells.read("bot", &id, 2).unwrap();
        let bytes = base64::engine::general_purpose::STANDARD.decode(chunk["data"].as_str().unwrap()).unwrap();
        assert_eq!(bytes, b"llo");
        assert_eq!(chunk["offset"], 5);
        let full = shells.reconnect("bot", &id).unwrap();
        assert_eq!(full["title"], "Terminal 1");
        assert_eq!(shells.list("bot")["tabs"].as_array().unwrap().len(), 1);
        shells.close("bot", &id).unwrap();
        assert!(shells.read("bot", &id, 0).is_err());
    }
}
