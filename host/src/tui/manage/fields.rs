//! The labeled text fields sheet: keys, connector setup, a pasted MCP config, a handoff.

use crossterm::event::{KeyCode, KeyEvent};
use serde_json::{Value, json};

use super::super::app::{App, Editor, Entry, Overlay};
use super::market::connector_inputs;
use super::{Fields, Input, Reply, Submit, ctrl, newline, person_body};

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
            KeyCode::Char('p') if ctrl(k) && matches!(f.submit, Submit::HermesRuntime { .. }) => {
                if let Submit::HermesRuntime { bot, revision, config } = &f.submit {
                    if config["enabled"] == true {
                        self.sheet(
                            "hermesEnvironmentHealth",
                            json!({"botId":bot,"ifRevision":revision}),
                            Reply::HermesEnvironment { bot: bot.clone(), revision: revision.clone() },
                        );
                        f.saving = true;
                    } else {
                        f.error = Some("Apply an enabled runtime before checking its environment.".into());
                    }
                }
            }
            _ if newline(k) && multiline => {
                if let Some(i) = f.current() {
                    i.ed.insert("\n");
                }
            }
            KeyCode::Enter if matches!(&f.submit, Submit::Composio(c) if c.step == super::composio::Step::Done) => {
                return None;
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
            Submit::HermesRuntime { .. } => match super::hermes_runtime::request(f, &values) {
                Ok(body) => self.sheet("setHermesRuntime", body, Reply::FieldsSaved),
                Err(error) => {
                    f.saving = false;
                    f.error = Some(error.to_string());
                }
            },
            Submit::AllowedEndpoints => {
                let text = f.inputs.first().map(|input| input.ed.text.clone()).unwrap_or_default();
                let entries: Vec<&str> =
                    text.split(['\n', ',']).map(str::trim).filter(|entry| !entry.is_empty()).collect();
                self.sheet("setServerSettings", json!({"allowedAgentEndpoints": entries}), Reply::FieldsSaved);
            }
            Submit::Connection(_) => self.submit_connection(f, &values),
            Submit::AgentEnv(backend) => {
                if values.is_empty() {
                    f.saving = false;
                    f.error = Some("Type at least one key.".into());
                    return;
                }
                self.sheet("setAgentEnv", json!({"backend": backend, "vars": values}), Reply::FieldsSaved);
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
            Submit::App(item) => {
                self.sheet("installMarketApp", json!({"id": item["id"], "values": values}), Reply::FieldsSaved);
            }
            Submit::ComposioKey => self.submit_composio_key(&values),
            Submit::Composio(_) => self.submit_composio(f, &values),
            Submit::RoutineKey { bot, id } => {
                self.sheet("routineWebhook", json!({"botId": bot, "id": id, "key": values["key"]}), Reply::Webhook);
            }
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
            Submit::VoiceKey { provider } => {
                self.sheet(
                    "setVoiceKey",
                    json!({"provider": provider, "key": values.get("key").cloned().unwrap_or_default()}),
                    Reply::VoiceKeySaved,
                );
            }
            Submit::VoiceServer => {
                // Empty fields count here: emptying one turns that part of the setting off.
                let typed = |name: &str| {
                    f.inputs.iter().find(|i| i.name == name).map(|i| i.ed.text.trim().to_owned()).unwrap_or_default()
                };
                let mut body = json!({
                    "baseUrl": typed("baseUrl"),
                    "transcribeModel": typed("transcribeModel"),
                    "speechModel": typed("speechModel"),
                });
                // An empty key field keeps the saved key, unless the form says to remove it.
                let key = typed("key");
                if !key.is_empty() {
                    body["key"] = Value::String(key);
                } else if !f.choices.is_empty() && f.choice == 1 {
                    body["key"] = Value::String(String::new());
                }
                self.sheet("setVoiceServer", body, Reply::VoiceServerSaved);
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
            Submit::Person { id } => {
                let body = person_body(id.as_deref(), &values);
                self.sheet(if id.is_some() { "updatePerson" } else { "addPerson" }, body, Reply::PeopleSaved);
            }
            Submit::MemberInvite => {
                let mut body = json!({"email": values.get("email").and_then(Value::as_str).unwrap_or_default()});
                if let Some(name) = values.get("name").and_then(Value::as_str).filter(|name| !name.is_empty()) {
                    body["name"] = json!(name);
                }
                self.sheet("inviteMember", body, Reply::MemberInvited);
            }
            Submit::Section(bot) => {
                let name = values.get("name").and_then(Value::as_str).unwrap_or_default().trim().to_owned();
                let section = if name.is_empty() { Value::Null } else { Value::String(name) };
                self.sheet("updateBot", json!({"id": bot, "section": section}), Reply::FieldsSaved);
            }
            Submit::RenameSection(from) => {
                let name = values.get("name").and_then(Value::as_str).unwrap_or_default().trim().to_owned();
                let to = if name.is_empty() { Value::Null } else { Value::String(name) };
                self.sheet("renameSection", json!({"from": from, "to": to}), Reply::FieldsSaved);
            }
        }
    }
}

/// The private AG-UI agent hosts this computer allows: one per line, a host or host:port.
pub fn allowed_endpoint_fields(saved: &str) -> Fields {
    let empty = saved.trim().is_empty();
    let note = if empty {
        "No private addresses are allowed. AG-UI agents can still run at public HTTPS addresses and on this computer. Add one per line: a host, or host:port to pin one port. Matching is exact, with no wildcards or suffixes."
    } else {
        "Private addresses an AG-UI agent may run at: one per line, a host or host:port to pin one port. A host alone covers every port. Matching is exact, with no wildcards or suffixes. The list covers agent endpoints only, and the addresses holding Codync cloud credentials can never be listed."
    };
    Fields {
        title: "Allowed agent endpoints".into(),
        note: note.into(),
        choices: vec![],
        choice: 0,
        inputs: vec![Input {
            name: "hosts".into(),
            label: "Hosts".into(),
            secret: false,
            required: false,
            multiline: true,
            placeholder: "agents.internal\n10.0.0.42:9000".into(),
            ed: Editor::with(saved),
        }],
        cursor: 0,
        error: None,
        saving: false,
        submit: Submit::AllowedEndpoints,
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
/// The sender's own signing secret of a webhook routine (`s` in its list): a Standard Webhooks
/// sender such as Composio or Svix signs with it, so the routine's key becomes it.
pub fn routine_key_fields(bot: &str, id: &str, name: &str) -> Fields {
    Fields {
        title: format!("Webhook secret of {name}"),
        note: "Paste the signing secret the sender shows (it starts whsec_). Senders using the old key stop working."
            .into(),
        choices: vec![],
        choice: 0,
        inputs: vec![Input {
            name: "key".into(),
            label: "Signing secret".into(),
            secret: true,
            required: true,
            multiline: false,
            placeholder: "whsec_…".into(),
            ed: Editor::default(),
        }],
        cursor: 0,
        error: None,
        saving: false,
        submit: Submit::RoutineKey { bot: bot.into(), id: id.into() },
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

/// A voice provider's key: pasted here, checked by the host with the provider, then kept on this computer.
pub fn voice_key_fields(provider: &str, name: &str) -> Fields {
    let placeholder = match provider {
        "openai" => "sk-…",
        "gemini" => "AIza…",
        "elevenlabs" => "sk_…",
        "xai" => "xai-…",
        "groq" => "gsk_…",
        _ => "",
    };
    Fields {
        title: format!("{name} key"),
        note: super::super::l10n::tr(
            "The key stays on this computer. The host checks it with the provider before keeping it.",
        )
        .into_owned(),
        choices: vec![],
        choice: 0,
        inputs: vec![Input {
            name: "key".into(),
            label: "API key".into(),
            secret: true,
            required: true,
            multiline: false,
            placeholder: placeholder.into(),
            ed: Editor::default(),
        }],
        cursor: 0,
        error: None,
        saving: false,
        submit: Submit::VoiceKey { provider: provider.into() },
    }
}

/// The local voice server: its URL, the models it serves, and an optional key. Edited on this
/// computer only (the host takes `setVoiceServer` from loopback), because the server runs here.
pub fn voice_server_fields(state: Option<&Value>) -> Fields {
    let value = |key: &str| state.and_then(|v| v[key].as_str()).unwrap_or_default();
    let saved = state.and_then(|v| v["keySaved"].as_bool()).unwrap_or(false);
    let note = super::super::l10n::tr(
        "Codync ships no models. Run an OpenAI-compatible server on this computer, such as a sherpa-onnx or whisper server, and enter its URL here.",
    )
    .into_owned();
    // An empty key field keeps the saved one.
    let placeholder = if saved { "Saved. Type a new one to replace it." } else { "No key needed" };
    Fields {
        title: super::super::l10n::tr("Local voice server").into_owned(),
        note,
        // Only a saved key needs the choice: the empty field keeps it otherwise.
        choices: if saved { vec!["Keep the saved key".into(), "Remove the saved key".into()] } else { Vec::new() },
        choice: 0,
        inputs: vec![
            Input {
                name: "baseUrl".into(),
                label: "Server URL".into(),
                secret: false,
                required: false,
                multiline: false,
                placeholder: "http://127.0.0.1:8890".into(),
                ed: Editor::with(value("baseUrl")),
            },
            Input {
                name: "transcribeModel".into(),
                label: "Dictation model".into(),
                secret: false,
                required: false,
                multiline: false,
                placeholder: "parakeet-tdt-0.6b-v3".into(),
                ed: Editor::with(value("transcribeModel")),
            },
            Input {
                name: "speechModel".into(),
                label: "Speech model".into(),
                secret: false,
                required: false,
                multiline: false,
                placeholder: "supertonic-3".into(),
                ed: Editor::with(value("speechModel")),
            },
            Input {
                name: "speechVoice".into(),
                label: "Speech voice".into(),
                secret: false,
                required: false,
                multiline: false,
                placeholder: "F1".into(),
                ed: Editor::with(value("speechVoice")),
            },
            Input {
                name: "key".into(),
                label: "Optional key".into(),
                secret: true,
                required: false,
                multiline: false,
                placeholder: placeholder.into(),
                ed: Editor::default(),
            },
        ],
        cursor: 0,
        error: None,
        saving: false,
        submit: Submit::VoiceServer,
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
