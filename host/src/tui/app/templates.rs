//! The project's prompt templates (`/template`): a saved prompt with `{{variables}}` the host fills and the ones the
//! person types. Filling validates the required variables on the host (`previewPromptTemplate`) before the text reaches
//! the composer.
//!
//! Debugging tip: `r` lists them again after another device saves one.

use super::{After, App, Editor, Overlay};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use serde_json::{Value, json};

pub struct Templates {
    pub bot: String,
    pub items: Option<Vec<Value>>,
    pub error: Option<String>,
    pub busy: bool,
    pub cursor: usize,
    /// The template being filled, once one is picked.
    pub filling: Option<Value>,
    /// The value typed for each `{{variable}}`, in the order they first appear.
    pub values: Vec<(String, Editor)>,
    /// The filled text, and the required variables still empty, as the host previews it.
    pub preview: Option<(String, Vec<String>)>,
    pub field: usize,
}

impl App {
    pub(super) fn open_templates(&mut self) {
        let Some(bot) = self.selected.clone() else { return };
        self.call("promptTemplates", json!({"botId": bot}), After::Templates);
        self.overlays.push(Overlay::Templates(Box::new(Templates {
            bot,
            items: None,
            error: None,
            busy: true,
            cursor: 0,
            filling: None,
            values: Vec::new(),
            preview: None,
            field: 0,
        })));
    }

    pub(super) fn templates_key(&mut self, mut s: Box<Templates>, key: KeyEvent) -> Option<Overlay> {
        if key.code == KeyCode::Esc {
            if s.filling.take().is_some() {
                s.preview = None;
                return Some(Overlay::Templates(s));
            }
            return None;
        }
        if s.busy {
            return Some(Overlay::Templates(s));
        }
        if s.filling.is_some() {
            match key.code {
                KeyCode::Tab | KeyCode::Down => s.field = (s.field + 1).min(s.values.len().saturating_sub(1)),
                KeyCode::Up => s.field = s.field.saturating_sub(1),
                KeyCode::Enter => {
                    if s.preview.as_ref().is_none_or(|(_, missing)| !missing.is_empty()) {
                        return Some(Overlay::Templates(s));
                    }
                    if let Some((text, _)) = s.preview.take() {
                        self.overlays.retain(|overlay| !matches!(overlay, Overlay::Templates(_)));
                        let draft = self.drafts.entry(s.bot.clone()).or_default();
                        if draft.text.trim_start().starts_with('/') {
                            draft.clear();
                        }
                        draft.insert(&text);
                        self.typing = true;
                    }
                    return None;
                }
                KeyCode::Char('p') if key.modifiers.contains(KeyModifiers::CONTROL) => self.templates_preview(&s),
                _ if s.field < s.values.len() => {
                    let used = s.values.get_mut(s.field).is_some_and(|(_, value)| value.key(key));
                    if used {
                        self.templates_preview(&s);
                    }
                }
                _ => {}
            }
            return Some(Overlay::Templates(s));
        }
        let items = s.items.as_deref().unwrap_or_default();
        let current = items.get(s.cursor).cloned();
        match key.code {
            KeyCode::Down | KeyCode::Char('j') => s.cursor = (s.cursor + 1).min(items.len().saturating_sub(1)),
            KeyCode::Up | KeyCode::Char('k') => s.cursor = s.cursor.saturating_sub(1),
            KeyCode::Char('r') => {
                s.busy = true;
                self.call("promptTemplates", json!({"botId": s.bot}), After::Templates);
            }
            KeyCode::Enter => {
                if let Some(template) = current {
                    s.values = crate::chat::templates::declared(template["text"].as_str().unwrap_or_default())
                        .into_iter()
                        .map(|name| (name, Editor::default()))
                        .collect();
                    s.field = 0;
                    s.filling = Some(template);
                    s.preview = None;
                    self.templates_preview(&s);
                }
            }
            _ => {}
        }
        Some(Overlay::Templates(s))
    }

    /// The filled text as the host would send it (`previewPromptTemplate`), for the form's preview line.
    fn templates_preview(&mut self, s: &Templates) {
        let Some(template) = &s.filling else { return };
        let values: serde_json::Map<String, Value> = s
            .values
            .iter()
            .filter(|(_, value)| !value.text.trim().is_empty())
            .map(|(name, value)| (name.clone(), json!(value.text.trim())))
            .collect();
        self.call(
            "previewPromptTemplate",
            json!({"botId": s.bot, "id": template["id"], "values": Value::Object(values)}),
            After::TemplatePreview,
        );
    }

    pub(super) fn templates_loaded(&mut self, result: Result<Value, String>) {
        for overlay in &mut self.overlays {
            let Overlay::Templates(s) = overlay else { continue };
            s.busy = false;
            match &result {
                Ok(value) => {
                    s.items = value["templates"].as_array().cloned();
                    s.error = None;
                    s.cursor = s.cursor.min(s.items.as_ref().map_or(0, Vec::len).saturating_sub(1));
                }
                Err(error) => s.error = Some(error.clone()),
            }
        }
    }

    /// The preview of the template being filled: its text and the required variables still empty.
    pub(super) fn template_preview(&mut self, result: Result<Value, String>) {
        for overlay in &mut self.overlays {
            let Overlay::Templates(s) = overlay else { continue };
            match &result {
                Ok(value) => {
                    let text = value["text"].as_str().unwrap_or_default().to_owned();
                    let missing = value["missing"]
                        .as_array()
                        .map(|names| names.iter().filter_map(Value::as_str).map(str::to_owned).collect())
                        .unwrap_or_default();
                    s.preview = Some((text, missing));
                }
                Err(error) => s.error = Some(error.clone()),
            }
        }
    }
}
