//! Keyboard equivalent of the apps' host-owned routine tools.
use super::super::app::{App, Editor, Overlay};
use super::Reply;
use crossterm::event::{KeyCode, KeyEvent};
use serde_json::{Value, json};

pub struct RoutineTools {
    pub bot: String,
    pub data: Option<Value>,
    pub error: Option<String>,
    pub cursor: usize,
    pub field: usize,
    pub draft: Editor,
    pub values: serde_json::Map<String, Value>,
    pub busy: bool,
    pub scroll: usize,
}
impl RoutineTools {
    pub fn actions(&self) -> Vec<Value> {
        self.data
            .as_ref()
            .into_iter()
            .flat_map(|d| d["cards"].as_array().into_iter().flatten())
            .flat_map(|c| c["actions"].as_array().into_iter().flatten())
            .cloned()
            .collect()
    }
    pub fn rows(&self) -> Vec<(String, String)> {
        let mut rows = Vec::new();
        let mut index = 0;
        for card in self.data.as_ref().into_iter().flat_map(|d| d["cards"].as_array().into_iter().flatten()) {
            push(&mut rows, text(card, "title"), &text(card, "detail"));
            for column in card["columns"].as_array().into_iter().flatten() {
                push(&mut rows, text(column, "title"), &text(column, "detail"));
            }
            for action in card["actions"].as_array().into_iter().flatten() {
                rows.push((
                    format!("{} {}", if index == self.cursor { ">" } else { " " }, text(action, "label")),
                    String::new(),
                ));
                if index == self.cursor {
                    for (i, field) in action["fields"].as_array().into_iter().flatten().enumerate() {
                        let value = self
                            .values
                            .get(field["key"].as_str().unwrap_or_default())
                            .cloned()
                            .unwrap_or_else(|| default_value(field));
                        let options = field["options"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .map(|o| format!("{}={}", text(o, "value"), text(o, "label")))
                            .collect::<Vec<_>>()
                            .join("; ");
                        push(
                            &mut rows,
                            &format!("{} {}", if i == self.field { ">" } else { " " }, text(field, "label")),
                            &format!(
                                "{}{}  {}",
                                value.as_str().unwrap_or_default(),
                                if i == self.field {
                                    format!(" [editing: {}]", self.draft.text)
                                } else {
                                    String::new()
                                },
                                options
                            ),
                        );
                    }
                }
                index += 1;
            }
        }
        rows
    }
}
fn text(v: &Value, key: &str) -> String {
    v[key].as_str().unwrap_or_default().into()
}
/// One row per line of a detail, so a multi-line card (a webhook body, a diff) reads in the terminal.
fn push(rows: &mut Vec<(String, String)>, label: &str, detail: &str) {
    let mut lines = detail.split('\n');
    rows.push((label.to_owned(), lines.next().unwrap_or_default().to_owned()));
    for line in lines {
        rows.push((String::new(), line.to_owned()));
    }
}
fn default_value(f: &Value) -> Value {
    if f["value"].as_str().is_some_and(|v| !v.is_empty()) {
        f["value"].clone()
    } else {
        f["options"][0]["value"].as_str().unwrap_or_default().into()
    }
}
impl App {
    pub fn open_routine_tools(&mut self, bot: String) {
        self.sheet("routineWorkbench", json!({"botId":bot}), Reply::RoutineTools);
        self.overlays.push(Overlay::RoutineTools(RoutineTools {
            bot,
            data: None,
            error: None,
            cursor: 0,
            field: 0,
            draft: Editor::default(),
            values: Default::default(),
            busy: true,
            scroll: 0,
        }));
    }
    pub(in crate::tui) fn routine_tools_key(&mut self, mut tools: RoutineTools, k: KeyEvent) -> Option<Overlay> {
        if k.code == KeyCode::Esc {
            return None;
        }
        let actions = tools.actions();
        let action = actions.get(tools.cursor);
        let fields = action.and_then(|a| a["fields"].as_array());
        let field = fields.and_then(|f| f.get(tools.field));
        match k.code {
            KeyCode::Down | KeyCode::Up => {
                tools.cursor = if k.code == KeyCode::Down {
                    (tools.cursor + 1).min(actions.len().saturating_sub(1))
                } else {
                    tools.cursor.saturating_sub(1)
                };
                tools.field = 0;
                tools.draft = Editor::default();
                tools.values.clear();
            }
            KeyCode::PageDown => {
                let rows = tools.rows().len();
                tools.scroll = (tools.scroll + 10).min(rows.saturating_sub(1));
            }
            KeyCode::PageUp => tools.scroll = tools.scroll.saturating_sub(10),
            KeyCode::Tab => {
                if let Some(field) = field {
                    if !tools.draft.text.is_empty() {
                        tools.values.insert(text(field, "key"), json!(tools.draft.text));
                    }
                }
                tools.field = (tools.field + 1) % fields.map_or(1, |f| f.len().max(1));
                tools.draft = Editor::default();
            }
            KeyCode::Left | KeyCode::Right => {
                if let Some(field) = field {
                    let options = field["options"].as_array().cloned().unwrap_or_default();
                    if !options.is_empty() {
                        let current =
                            tools.values.get(&text(field, "key")).cloned().unwrap_or_else(|| default_value(field));
                        let index = options.iter().position(|o| o["value"] == current).unwrap_or(0);
                        let next = if k.code == KeyCode::Right {
                            (index + 1) % options.len()
                        } else {
                            (index + options.len() - 1) % options.len()
                        };
                        tools.values.insert(text(field, "key"), options[next]["value"].clone());
                    }
                }
            }
            KeyCode::Enter if !tools.busy => {
                if let Some(action) = action {
                    let mut values = action["values"].as_object().cloned().unwrap_or_default();
                    for f in fields.into_iter().flatten() {
                        values.insert(
                            text(f, "key"),
                            tools.values.get(&text(f, "key")).cloned().unwrap_or_else(|| default_value(f)),
                        );
                    }
                    if let Some(field) = field {
                        if !tools.draft.text.is_empty() {
                            values.insert(text(field, "key"), json!(tools.draft.text));
                        }
                    }
                    self.sheet(
                        "routineWorkbench",
                        json!({"botId":tools.bot,"action":action["name"],"values":values}),
                        Reply::RoutineTools,
                    );
                    tools.busy = true;
                }
            }
            KeyCode::F(5) if !tools.busy => {
                let section = tools.data.as_ref().and_then(|d| d["section"].as_str()).unwrap_or("planner");
                self.sheet(
                    "routineWorkbench",
                    json!({"botId":tools.bot,"values":{"section":section}}),
                    Reply::RoutineTools,
                );
                tools.busy = true;
            }
            KeyCode::Char(c) if field.is_some() => tools.draft.insert(&c.to_string()),
            KeyCode::Backspace => {
                tools.draft.text.pop();
            }
            _ => {}
        }
        Some(Overlay::RoutineTools(tools))
    }
}
