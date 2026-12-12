#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/bridgeEnv.ts`
//! (Apache 2.0): the stdio MCP bridge spec, its environment flags and loopback gateway URL.
//! Only `botInsights` calls this.

use serde_json::{Map, Value, json};

/// Name the bridge registers under (name in buildBridgeServer).
pub const BRIDGE_NAME: &str = "appubot";

/// Prefix of every bridge environment variable.
pub const ENV_PREFIX: &str = "APPUBOT_";

/// Environment keys a bridge always carries.
pub const ENV_KEYS: [&str; 10] = [
    "APPUBOT_GATEWAY_URL",
    "APPUBOT_TOKEN",
    "APPUBOT_THREAD_ID",
    "APPUBOT_BOT_ID",
    "APPUBOT_BOT_NAME",
    "APPUBOT_COMPUTER_USE",
    "APPUBOT_APPS",
    "APPUBOT_CONNECTORS",
    "APPUBOT_CLOUD",
    "APPUBOT_MAC_FILES",
];

/// Loopback host the gateway listens on.
pub const LOOPBACK: &str = "127.0.0.1";

/// Flag value for an enabled option.
pub const FLAG_ON: &str = "1";

/// Flag value for a disabled option.
pub const FLAG_OFF: &str = "0";

/// Gateway URL for a port (APPUBOT_GATEWAY_URL).
pub fn gateway_url(port: u16) -> String {
    format!("http://{LOOPBACK}:{port}")
}

/// Whether a port can be listened on.
pub fn is_valid_port(port: u16) -> bool {
    port > 0
}

/// Arguments the launcher receives (the bridge path).
pub fn bridge_args(bridge_path: &str) -> Vec<String> {
    if bridge_path.is_empty() { Vec::new() } else { vec![bridge_path.to_owned()] }
}

/// Flag string for a boolean option.
pub fn flag(enabled: bool) -> &'static str {
    if enabled { FLAG_ON } else { FLAG_OFF }
}

/// Whether a flag string means enabled.
pub fn is_flag_on(value: &str) -> bool {
    value == FLAG_ON || value.eq_ignore_ascii_case("true")
}

/// Environment key for a short name (`computerUse` → `APPUBOT_COMPUTER_USE`).
pub fn env_key(name: &str) -> String {
    let mut out = String::from(ENV_PREFIX);
    for (index, character) in name.chars().enumerate() {
        if character.is_ascii_uppercase() && index > 0 {
            out.push('_');
        }
        out.push(character.to_ascii_uppercase());
    }
    out
}

/// Whether a bridge token is usable.
pub fn is_valid_token(token: &str) -> bool {
    !token.trim().is_empty()
}

/// Whether a thread or bot id is usable.
pub fn is_valid_id(id: &str) -> bool {
    !id.trim().is_empty()
}

/// The bridge environment from options.
pub fn bridge_env(options: &Value) -> Value {
    let mut env = Map::new();
    env.insert(
        "APPUBOT_GATEWAY_URL".to_owned(),
        Value::String(gateway_url(options["port"].as_u64().unwrap_or(0) as u16)),
    );
    env.insert("APPUBOT_TOKEN".to_owned(), Value::String(options["token"].as_str().unwrap_or("").to_owned()));
    env.insert("APPUBOT_THREAD_ID".to_owned(), Value::String(options["threadId"].as_str().unwrap_or("").to_owned()));
    env.insert("APPUBOT_BOT_ID".to_owned(), Value::String(options["botId"].as_str().unwrap_or("").to_owned()));
    env.insert("APPUBOT_BOT_NAME".to_owned(), Value::String(options["botName"].as_str().unwrap_or("").to_owned()));
    env.insert(
        "APPUBOT_COMPUTER_USE".to_owned(),
        Value::String(flag(options["computerUse"].as_bool() == Some(true)).to_owned()),
    );
    env.insert("APPUBOT_APPS".to_owned(), Value::String(flag(options["apps"].as_bool() == Some(true)).to_owned()));
    if options["connectors"].as_bool() == Some(true) {
        env.insert("APPUBOT_CONNECTORS".to_owned(), Value::String(FLAG_ON.to_owned()));
    }
    if options["cloud"].as_bool() == Some(true) {
        env.insert("APPUBOT_CLOUD".to_owned(), Value::String(FLAG_ON.to_owned()));
    }
    if let Some(name) = options["macFiles"].as_str().filter(|name| !name.is_empty()) {
        env.insert("APPUBOT_MAC_FILES".to_owned(), Value::String(name.to_owned()));
    }
    Value::Object(env)
}

/// The MCP server spec as JSON (name, command, args, env).
pub fn bridge_server(options: &Value) -> Value {
    let command = options["command"].as_str().filter(|command| !command.is_empty()).unwrap_or("node");
    json!({
        "name": BRIDGE_NAME,
        "command": command,
        "args": bridge_args(options["bridgePath"].as_str().unwrap_or("")),
        "env": bridge_env(options),
    })
}

/// Launcher environment for a normal Node or Electron run.
pub fn launcher_env(electron: bool) -> Value {
    if electron { json!({"ELECTRON_RUN_AS_NODE": FLAG_ON}) } else { json!({}) }
}

/// Bot name, with a fallback.
pub fn bot_name(name: &str) -> &str {
    if name.trim().is_empty() { "AppuBot" } else { name }
}

/// Whether the bridge offers connected apps.
pub fn offers_apps(options: &Value) -> bool {
    options["apps"].as_bool() == Some(true)
}

/// Whether the bridge offers a custom connector's tools.
pub fn offers_connectors(options: &Value) -> bool {
    options["connectors"].as_bool() == Some(true)
}

/// Whether the bridge is for an AppuBot Cloud computer.
pub fn is_cloud(options: &Value) -> bool {
    options["cloud"].as_bool() == Some(true)
}

/// Name of the computer lending files, if any.
pub fn mac_files(options: &Value) -> Option<&str> {
    options["macFiles"].as_str().filter(|name| !name.is_empty())
}

/// One line describing a bridge.
pub fn bridge_line(options: &Value) -> String {
    format!(
        "{} · :{} · apps {} · connectors {}",
        bot_name(options["botName"].as_str().unwrap_or("")),
        options["port"].as_u64().unwrap_or(0),
        flag(offers_apps(options)),
        flag(offers_connectors(options))
    )
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(options: &Value) -> Vec<(&'static str, String)> {
    vec![
        ("env", count_label(ENV_KEYS.len())),
        ("port", format!("{}", options["port"].as_u64().unwrap_or(0))),
        ("apps", flag(offers_apps(options)).to_owned()),
        ("connectors", flag(offers_connectors(options)).to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn options() -> Value {
        json!({
            "bridgePath": "/opt/appubot/bridge.mjs",
            "port": 4317,
            "token": "secret",
            "threadId": "t1",
            "botId": "b1",
            "botName": "Mochi",
            "computerUse": true,
            "apps": true,
            "connectors": true,
            "cloud": true,
            "macFiles": "macbook"
        })
    }

    #[test]
    fn constants_and_urls() {
        assert_eq!(BRIDGE_NAME, "appubot");
        assert_eq!(ENV_PREFIX, "APPUBOT_");
        assert_eq!(ENV_KEYS.len(), 10);
        assert_eq!(LOOPBACK, "127.0.0.1");
        assert_eq!(FLAG_ON, "1");
        assert_eq!(FLAG_OFF, "0");
        assert_eq!(gateway_url(4317), "http://127.0.0.1:4317");
        assert!(is_valid_port(4317));
        assert!(!is_valid_port(0));
        assert_eq!(bridge_args("/x"), ["/x"]);
        assert!(bridge_args("").is_empty());
        assert_eq!(env_key("computerUse"), "APPUBOT_COMPUTER_USE");
        assert_eq!(env_key("macFiles"), "APPUBOT_MAC_FILES");
    }

    #[test]
    fn flags_and_validation() {
        assert_eq!(flag(true), "1");
        assert_eq!(flag(false), "0");
        assert!(is_flag_on("1"));
        assert!(is_flag_on("TRUE"));
        assert!(!is_flag_on("0"));
        assert!(is_valid_token("secret"));
        assert!(!is_valid_token("  "));
        assert!(is_valid_id("t1"));
        assert!(!is_valid_id(""));
        assert_eq!(bot_name("Mochi"), "Mochi");
        assert_eq!(bot_name(""), "AppuBot");
    }

    #[test]
    fn environment() {
        let env = bridge_env(&options());
        assert_eq!(env["APPUBOT_GATEWAY_URL"], "http://127.0.0.1:4317");
        assert_eq!(env["APPUBOT_TOKEN"], "secret");
        assert_eq!(env["APPUBOT_COMPUTER_USE"], "1");
        assert_eq!(env["APPUBOT_APPS"], "1");
        assert_eq!(env["APPUBOT_CONNECTORS"], "1");
        assert_eq!(env["APPUBOT_CLOUD"], "1");
        assert_eq!(env["APPUBOT_MAC_FILES"], "macbook");
        let minimal = bridge_env(&json!({"port": 1, "computerUse": false}));
        assert_eq!(minimal["APPUBOT_COMPUTER_USE"], "0");
        assert!(minimal.get("APPUBOT_CONNECTORS").is_none());
        let server = bridge_server(&options());
        assert_eq!(server["name"], "appubot");
        assert_eq!(server["args"][0], "/opt/appubot/bridge.mjs");
        assert_eq!(launcher_env(true)["ELECTRON_RUN_AS_NODE"], "1");
        assert_eq!(launcher_env(false).as_object().map_or(0, |object| object.len()), 0);
    }

    #[test]
    fn presentation() {
        let options = options();
        assert!(offers_apps(&options));
        assert!(offers_connectors(&options));
        assert!(is_cloud(&options));
        assert_eq!(mac_files(&options), Some("macbook"));
        assert!(bridge_line(&options).contains("Mochi"));
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(&options).len(), 4);
    }
}
