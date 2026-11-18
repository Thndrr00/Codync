//! The labeled text fields sheet: keys, connector setup, a pasted MCP config, a handoff.

use crossterm::event::{KeyCode, KeyEvent};
use serde_json::{Value, json};

use super::super::app::{App, Editor, Entry, Overlay};
use super::market::connector_inputs;
use super::{Fields, Input, Reply, Submit, ctrl, newline};

impl App {
    pub(in crate::tui) fn fields_key(&mut self, mut f: Box<Fields>, k: KeyEvent) -> Option<Overlay> {
        if f.saving {
            return if k.code == KeyCode::Esc { None } else { Some(Overlay::Fields(f)) };
        }
        let rows = f.offset() + f.inputs.len();
        let on_choice = f.offset() == 1 && f.cursor == 0;
        let multiline = f.current().is_some_and(|i| i.multiline);
        match k.code {
            KeyCode::Esc => return None,
            _ if newline(k) && multiline => {
                if let Some(i) = f.current() {
                    i.ed.insert("\n");
                }
            }
            KeyCode::Enter => self.save_fields(&mut f),
            KeyCode::Char('s') if ctrl(k) => self.save_fields(&mut f),
            KeyCode::Tab | KeyCode::Down => f.cursor = (f.cursor + 1) % rows.max(1),
            KeyCode::BackTab | KeyCode::Up => f.cursor = (f.cursor + rows.max(1) - 1) % rows.max(1),
            KeyCode::Left | KeyCode::Right | KeyCode::Char(' ') if on_choice => {
                f.choice = (f.choice + 1) % f.choices.len();
                connector_inputs(&mut f);
                super::super::connections::option_fields(&mut f);
            }
            _ => {
                if let Some(i) = f.current() {
                    i.ed.key(k);
                }
            }
        }
        Some(Overlay::Fields(f))
    }

    fn save_fields(&mut self, f: &mut Fields) {
        if f.saving {
            return;
        }
        if let Some(i) = f.inputs.iter().find(|i| i.required && i.ed.text.trim().is_empty()) {
            f.error = Some(format!("{} is required.", i.label));
            return;
        }
        let values: serde_json::Map<String, Value> = f
            .inputs
            .iter()
            .filter(|i| !i.ed.text.trim().is_empty())
            .map(|i| (i.name.clone(), if i.secret { i.ed.text.as_str() } else { i.ed.text.trim() }.into()))
            .collect();
        f.saving = true;
        f.error = None;
        match &f.submit {
            Submit::Connection(_) => self.submit_connection(f, &values),
            Submit::AgentEnv(backend) => {
                if values.is_empty() {
                    f.saving = false;
                    f.error = Some("Type at least one key.".into());
                    return;
                }
                self.sheet("setAgentEnv", json!({"backend": backend, "vars": values}), Reply::FieldsSaved);
            }
            Submit::ImageProvider => {
                // An empty key keeps the saved one; the endpoint and model are always sent, and the
                // audio fields go to their own method (anything left empty falls back to the image one).
                self.sheet(
                    "setImageProvider",
                    json!({
                        "url": values["url"],
                        "model": values["model"],
                        "key": values.get("key").cloned().unwrap_or(Value::Null),
                    }),
                    Reply::FieldsSaved,
                );
                let has_audio = ["audioUrl", "audioModel", "audioVoice", "audioKey"]
                    .iter()
                    .any(|name| values.get(*name).is_some_and(|v| !v.as_str().unwrap_or_default().is_empty()));
                if has_audio {
                    self.sheet(
                        "setAudioProvider",
                        json!({
                            "url": values.get("audioUrl").cloned().unwrap_or(Value::Null),
                            "model": values.get("audioModel").cloned().unwrap_or(Value::Null),
                            "voice": values.get("audioVoice").cloned().unwrap_or(Value::Null),
                            "key": values.get("audioKey").cloned().unwrap_or(Value::Null),
                        }),
                        Reply::Changed,
                    );
                }
            }
            Submit::InstallPlugin => {
                self.flash("Installing the plugin…");
                self.sheet("installPlugin", json!({"source": values["source"]}), Reply::Plugins);
            }
            Submit::ScaffoldPlugin => {
                self.flash("Writing the plugin…");
                self.sheet(
                    "pluginScaffold",
                    json!({"id": values["id"], "title": values.get("title").cloned().unwrap_or(Value::Null)}),
                    Reply::PluginScaffolded,
                );
            }
            Submit::Connector(item) => {
                let option = item["options"][f.choice]["id"].clone();
                self.sheet(
                    "installConnector",
                    json!({"registryName": item["name"], "option": option, "inputs": values}),
                    Reply::FieldsSaved,
                );
            }
            Submit::Import => self.sheet("importConnectors", json!({"config": values["config"]}), Reply::FieldsSaved),
            Submit::Handoff(entry) => {
                self.sheet("editHandoff", json!({"entryId": entry, "text": values["text"]}), Reply::FieldsSaved);
            }
            Submit::VoiceDecisions { bot, receipt } => {
                self.sheet(
                    "confirmVoiceDecisions",
                    json!({"botId":bot,"receiptId":receipt,"summary":values["summary"]}),
                    Reply::FieldsSaved,
                );
            }
            Submit::ProtectedFill { id, code } => {
                let mut body = json!({"id":id});
                body[if *code { "code" } else { "loginId" }] = values["value"].clone();
                self.sheet(if *code { "fillProtectedCode" } else { "fillProtectedLogin" }, body, Reply::FieldsSaved);
            }
            Submit::RenameArtifact { bot, artifact } => {
                let body = json!({"botId": bot, "artifactId": artifact, "title": values["title"]});
                self.sheet("renameArtifact", body, Reply::FieldsSaved);
            }
        }
    }
}

/// Edits what a handoff card carries into the next conversation.
pub fn protected_fill_fields(id: &str, code: bool) -> Fields {
    Fields {
        title:if code {"Fill one-time code"} else {"Fill saved password"}.into(),
        note:"Local Windows only. First open the protected browser and focus its exact approved-origin input. Enter confirms filling; no automatic retry on failure.".into(),
        choices:vec![],choice:0,inputs:vec![Input{name:"value".into(),label:if code {"One-time code"} else {"Saved login ID"}.into(),secret:code,required:true,multiline:false,placeholder:String::new(),ed:Editor::default()}],
        cursor:0,error:None,saving:false,submit:Submit::ProtectedFill{id:id.into(),code},
    }
}
pub fn voice_decision_fields(bot: &str, receipt: &str) -> Fields {
    Fields {
        title: "Confirm call decisions".into(),
        note: "Write only decisions you personally confirm. Enter saves an immutable receipt; no actions execute. Shift+Enter adds a line.".into(),
        choices: vec![], choice: 0,
        inputs: vec![Input { name:"summary".into(),label:"Decisions".into(),secret:false,required:true,multiline:true,placeholder:String::new(),ed:Editor::default() }],
        cursor:0,error:None,saving:false,submit:Submit::VoiceDecisions{bot:bot.into(),receipt:receipt.into()},
    }
}

/// The image provider: an OpenAI-compatible endpoint, its model, and the key this computer keeps.
/// The audio provider is the same form's second group: an endpoint, a model and a voice, with its
/// own or the image provider's key behind it.
pub fn image_fields(status: &Value, audio: Option<&Value>) -> Fields {
    let text = |status: &Value, name: &str, fallback: &str| -> String {
        status[name].as_str().map(str::trim).filter(|value| !value.is_empty()).unwrap_or(fallback).to_owned()
    };
    let configured = status["configured"].as_bool() == Some(true);
    let key_label = if configured { "New key" } else { "Key" };
    let note = if configured {
        "An OpenAI-compatible endpoint. Leave the key empty to keep the one on this computer."
    } else {
        "An OpenAI-compatible endpoint. Its key is stored on this computer, never sent to a phone."
    };
    let audio_configured = audio.is_some_and(|a| a["configured"].as_bool() == Some(true));
    let audio_key_label = if audio_configured { "New audio key" } else { "Audio key" };
    let mut inputs = vec![
        Input {
            name: "url".into(),
            label: "Endpoint".into(),
            secret: false,
            required: true,
            multiline: false,
            placeholder: "https://api.openai.com/v1".into(),
            ed: Editor::with(&text(status, "url", crate::chat::image::DEFAULT_URL)),
        },
        Input {
            name: "model".into(),
            label: "Model".into(),
            secret: false,
            required: true,
            multiline: false,
            placeholder: "gpt-image-1".into(),
            ed: Editor::with(&text(status, "model", crate::chat::image::DEFAULT_MODEL)),
        },
        Input {
            name: "key".into(),
            label: key_label.into(),
            secret: true,
            required: false,
            multiline: false,
            placeholder: "The key from your image provider".into(),
            ed: Editor::default(),
        },
    ];
    if let Some(audio) = audio {
        inputs.extend([
            Input {
                name: "audioUrl".into(),
                label: "Audio endpoint".into(),
                secret: false,
                required: false,
                multiline: false,
                placeholder: crate::chat::audio::DEFAULT_URL.into(),
                ed: Editor::with(&text(audio, "url", crate::chat::audio::DEFAULT_URL)),
            },
            Input {
                name: "audioModel".into(),
                label: "Audio model".into(),
                secret: false,
                required: false,
                multiline: false,
                placeholder: crate::chat::audio::DEFAULT_MODEL.into(),
                ed: Editor::with(&text(audio, "model", crate::chat::audio::DEFAULT_MODEL)),
            },
            Input {
                name: "audioVoice".into(),
                label: "Voice".into(),
                secret: false,
                required: false,
                multiline: false,
                placeholder: crate::chat::audio::DEFAULT_VOICE.into(),
                ed: Editor::with(&text(audio, "voice", crate::chat::audio::DEFAULT_VOICE)),
            },
            Input {
                name: "audioKey".into(),
                label: audio_key_label.into(),
                secret: true,
                required: false,
                multiline: false,
                placeholder: "The key from your speech provider".into(),
                ed: Editor::default(),
            },
        ]);
    }
    Fields {
        title: "Image and audio".into(),
        note: note.into(),
        choices: vec![],
        choice: 0,
        inputs,
        cursor: 0,
        error: None,
        saving: false,
        submit: Submit::ImageProvider,
    }
}

/// A plugin's source: a folder, an https archive, or an id this computer's registry has.
pub fn plugin_install_fields() -> Fields {
    Fields {
        title: "Install a plugin".into(),
        note: "A new payload always waits unapproved: an approval is about the files. Nothing is installed until you approve it.".into(),
        choices: vec![],
        choice: 0,
        inputs: vec![Input {
            name: "source".into(),
            label: "Folder or URL".into(),
            secret: false,
            required: true,
            multiline: false,
            placeholder: "~/plugins/my-plugin or https://example.com/plugin.zip".into(),
            ed: Editor::default(),
        }],
        cursor: 0,
        error: None,
        saving: false,
        submit: Submit::InstallPlugin,
    }
}

/// A new plugin's id and title: a minimal skill plugin is written to edit.
pub fn plugin_scaffold_fields() -> Fields {
    Fields {
        title: "Create a plugin".into(),
        note: "Writes open-design.json, skill/SKILL.md and README.md under this computer's plugins folder. A folder that isn't empty is never overwritten.".into(),
        choices: vec![],
        choice: 0,
        inputs: vec![
            Input {
                name: "id".into(),
                label: "Id".into(),
                secret: false,
                required: true,
                multiline: false,
                placeholder: "od-logo".into(),
                ed: Editor::default(),
            },
            Input {
                name: "title".into(),
                label: "Title".into(),
                secret: false,
                required: false,
                multiline: false,
                placeholder: "Logo system".into(),
                ed: Editor::default(),
            },
        ],
        cursor: 0,
        error: None,
        saving: false,
        submit: Submit::ScaffoldPlugin,
    }
}

/// Edits what a handoff card carries into the next conversation.
pub fn handoff_fields(entry: &Entry) -> Fields {
    Fields {
        title: "Edit the handoff".into(),
        note: "Your next message starts a fresh conversation that begins with this. ⇧↵ new line, ↵ saves.".into(),
        choices: vec![],
        choice: 0,
        inputs: vec![Input {
            name: "text".into(),
            label: "What it carries".into(),
            secret: false,
            required: true,
            multiline: true,
            placeholder: String::new(),
            ed: Editor::with(entry.data["handoff"]["text"].as_str().unwrap_or_default()),
        }],
        cursor: 0,
        error: None,
        saving: false,
        submit: Submit::Handoff(entry.id.clone()),
    }
}
