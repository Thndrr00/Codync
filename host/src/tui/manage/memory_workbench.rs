//! The same host-owned memory tools as the graphical clients, with keyboard forms.
use super::super::app::{App, Editor, Overlay};
use super::{Reply, ctrl, s};
use crossterm::event::{KeyCode, KeyEvent};
use serde_json::{Value, json};

pub struct MemoryWorkbench {
    pub bot: String,
    pub view: Option<Value>,
    pub section: usize,
    pub node: usize,
    pub scroll: usize,
    pub action: Option<Value>,
    pub fields: Vec<Editor>,
    pub field: usize,
    pub picking: Option<usize>,
    pub confirming: bool,
    pub busy: bool,
    pub error: Option<String>,
}

impl MemoryWorkbench {
    pub fn section(&self) -> Value {
        self.view.as_ref().and_then(|v| v["sections"].get(self.section)).cloned().unwrap_or(Value::Null)
    }

    pub fn node(&self) -> Value {
        self.section()["items"].get(self.node).cloned().unwrap_or(Value::Null)
    }

    pub fn choices(&self) -> Vec<Value> {
        let mut choices: Vec<Value> = self.section()["actions"].as_array().cloned().unwrap_or_default();
        choices.extend(self.node()["actions"].as_array().cloned().unwrap_or_default());
        choices.extend(
            self.node()["links"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|l| json!({"link": l["id"], "label": format!("Open {}", s(l, "label"))})),
        );
        choices
    }

    pub fn editor(&mut self) -> Option<&mut Editor> {
        if self.busy || self.confirming {
            return None;
        }
        let action = self.action.as_ref()?;
        if action["fields"][self.field]["options"].as_array().is_some_and(|v| !v.is_empty()) {
            return None;
        }
        self.fields.get_mut(self.field)
    }

    fn open(&mut self, action: Value) {
        self.fields = action["fields"].as_array().into_iter().flatten().map(|f| Editor::with(&s(f, "value"))).collect();
        self.field = 0;
        self.action = Some(action);
        self.confirming = false;
        self.picking = None;
        self.error = None;
    }

    fn body(&self) -> Value {
        let action = self.action.as_ref().unwrap_or(&Value::Null);
        let mut args = action["args"].clone();
        for (i, field) in action["fields"].as_array().into_iter().flatten().enumerate() {
            args[s(field, "key")] = self.fields[i].text.clone().into();
        }
        json!({"botId": self.bot, "action": action["id"], "args": args, "confirmed": self.confirming})
    }
}

impl App {
    pub(in crate::tui) fn open_memory_workbench(&mut self, bot: String) {
        self.sheet("memoryWorkbench", json!({"botId": bot}), Reply::MemoryWorkbench(bot.clone(), false));
        self.overlays.push(Overlay::MemoryWorkbench(Box::new(MemoryWorkbench {
            bot,
            view: None,
            section: 0,
            node: 0,
            scroll: 0,
            action: None,
            fields: vec![],
            field: 0,
            picking: None,
            confirming: false,
            busy: true,
            error: None,
        })));
    }

    pub(in crate::tui) fn memory_workbench_reply(&mut self, bot: &str, changed: bool, result: Result<Value, String>) {
        for overlay in &mut self.overlays {
            if let Overlay::MemoryWorkbench(sheet) = overlay
                && sheet.bot == bot
            {
                sheet.busy = false;
                match &result {
                    Ok(view) => {
                        sheet.view = Some(view.clone());
                        sheet.error = None;
                        if changed {
                            sheet.action = None;
                            sheet.confirming = false;
                        }
                        let len = sheet.section()["items"].as_array().map_or(0, Vec::len);
                        sheet.node = sheet.node.min(len.saturating_sub(1));
                    }
                    Err(error) => sheet.error = Some(error.clone()),
                }
            }
        }
    }

    pub(in crate::tui) fn memory_workbench_key(
        &mut self,
        mut sheet: Box<MemoryWorkbench>,
        key: KeyEvent,
    ) -> Option<Overlay> {
        if sheet.busy {
            return Some(Overlay::MemoryWorkbench(sheet));
        }
        if sheet.confirming {
            match key.code {
                KeyCode::Char('y') => {
                    sheet.busy = true;
                    self.sheet("memoryWorkbenchAction", sheet.body(), Reply::MemoryWorkbench(sheet.bot.clone(), true));
                }
                KeyCode::Esc | KeyCode::Char('n') => sheet.confirming = false,
                _ => {}
            }
        } else if let Some(action) = sheet.action.clone() {
            match key.code {
                KeyCode::Esc => sheet.action = None,
                KeyCode::Char('s') if ctrl(key) => {
                    if s(&action, "confirmation").is_empty() {
                        sheet.busy = true;
                        self.sheet(
                            "memoryWorkbenchAction",
                            sheet.body(),
                            Reply::MemoryWorkbench(sheet.bot.clone(), true),
                        );
                    } else {
                        sheet.confirming = true;
                    }
                }
                KeyCode::Tab => sheet.field = (sheet.field + 1) % sheet.fields.len().max(1),
                KeyCode::BackTab => {
                    sheet.field = (sheet.field + sheet.fields.len().max(1) - 1) % sheet.fields.len().max(1)
                }
                KeyCode::Enter if action["fields"][sheet.field]["multiline"] == true => {
                    if let Some(editor) = sheet.editor() {
                        editor.insert("\n");
                    }
                }
                KeyCode::Left | KeyCode::Right
                    if action["fields"][sheet.field]["options"].as_array().is_some_and(|v| !v.is_empty()) =>
                {
                    let options = action["fields"][sheet.field]["options"].as_array().cloned().unwrap_or_default();
                    let at = options.iter().position(|v| s(v, "id") == sheet.fields[sheet.field].text).unwrap_or(0);
                    let next = if key.code == KeyCode::Right {
                        (at + 1) % options.len()
                    } else {
                        (at + options.len() - 1) % options.len()
                    };
                    let field = sheet.field;
                    sheet.fields[field] = Editor::with(&s(&options[next], "id"));
                }
                _ => {
                    if let Some(editor) = sheet.editor() {
                        editor.key(key);
                    }
                }
            }
        } else if let Some(at) = sheet.picking {
            let choices = sheet.choices();
            match key.code {
                KeyCode::Esc => sheet.picking = None,
                KeyCode::Down => sheet.picking = Some((at + 1).min(choices.len().saturating_sub(1))),
                KeyCode::Up => sheet.picking = Some(at.saturating_sub(1)),
                KeyCode::Enter => {
                    if let Some(choice) = choices.get(at) {
                        if let Some(link) = choice["link"].as_str() {
                            sheet.node = sheet.section()["items"]
                                .as_array()
                                .and_then(|items| items.iter().position(|v| v["id"] == link))
                                .unwrap_or(sheet.node);
                            sheet.picking = None;
                            sheet.scroll = 0;
                        } else {
                            sheet.open(choice.clone());
                        }
                    }
                }
                _ => {}
            }
        } else {
            let len = sheet.section()["items"].as_array().map_or(0, Vec::len);
            let tabs = sheet.view.as_ref().and_then(|v| v["sections"].as_array()).map_or(0, Vec::len);
            match key.code {
                KeyCode::Esc | KeyCode::Char('q') => return None,
                KeyCode::Down => {
                    sheet.node = (sheet.node + 1).min(len.saturating_sub(1));
                    sheet.scroll = 0;
                }
                KeyCode::Up => {
                    sheet.node = sheet.node.saturating_sub(1);
                    sheet.scroll = 0;
                }
                KeyCode::Right | KeyCode::Tab => {
                    sheet.section = (sheet.section + 1) % tabs.max(1);
                    sheet.node = 0;
                    sheet.scroll = 0;
                }
                KeyCode::Left | KeyCode::BackTab => {
                    sheet.section = (sheet.section + tabs.max(1) - 1) % tabs.max(1);
                    sheet.node = 0;
                    sheet.scroll = 0;
                }
                KeyCode::PageDown => sheet.scroll = sheet.scroll.saturating_add(10),
                KeyCode::PageUp => sheet.scroll = sheet.scroll.saturating_sub(10),
                KeyCode::Char('a') => sheet.picking = Some(0),
                KeyCode::Char('r') => {
                    sheet.busy = true;
                    self.sheet(
                        "memoryWorkbench",
                        json!({"botId": sheet.bot}),
                        Reply::MemoryWorkbench(sheet.bot.clone(), false),
                    );
                }
                _ => {}
            }
        }
        Some(Overlay::MemoryWorkbench(sheet))
    }
}
