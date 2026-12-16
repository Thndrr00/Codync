#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/app-clients.ts` (Apache 2.0): every fact about connecting an AI app to
//! this server.
//!
//! The name the app lists the server under and the token placeholder a config carries; the cards (most used first within
//! each group, "another app" alone at the end) and their groups; and each vendor's own commands, files and links as its
//! docs write them: Claude Code's command at user scope, Cursor's install link (its config as base64 JSON), VS Code's
//! install link (the server as URL-encoded JSON), Codex's commands and TOML, Gemini CLI's command and `httpUrl` config,
//! and the JSON configs of Devin, JetBrains, the Copilot IDEs (a token), Visual Studio, Zed, Warp (a token), OpenCode and
//! Continue (a token); Goose's install link and YAML; Cline's and Copilot CLI's commands; what to tell Grok Bot in its
//! chat, Hermes' YAML and OpenClaw's commands with the Gateway stopped.
//!
//! Only `botInsights` uses this.

use serde_json::{Value, json};

/// The name the app lists this server under.
pub const MCP_SERVER_NAME: &str = "agentes";

/// Where a token goes in a config, for the person to swap for a personal token.
pub const TOKEN_PLACEHOLDER: &str = "<token>";

/// The groups in order; none is "another app" on its own, under no heading.
pub const APP_CLIENT_GROUPS: &[Option<&str>] = &[Some("chat"), Some("code"), None];

/// The cards in order, as (id, the product's name, group): most used worldwide first within each group, and "another app"
/// last on its own.
pub const APP_CLIENTS: &[(&str, &str, Option<&str>)] = &[
    ("chatgpt", "ChatGPT", Some("chat")),
    ("claude", "Claude", Some("chat")),
    ("gemini", "Gemini", Some("chat")),
    ("grok", "Grok", Some("chat")),
    ("perplexity", "Perplexity", Some("chat")),
    ("le_chat", "Le Chat", Some("chat")),
    ("raycast", "Raycast", Some("chat")),
    ("claude_code", "Claude Code", Some("code")),
    ("cursor", "Cursor", Some("code")),
    ("codex", "Codex", Some("code")),
    ("vscode", "VS Code", Some("code")),
    ("gemini_cli", "Gemini CLI", Some("code")),
    ("devin", "Devin Desktop", Some("code")),
    ("jetbrains", "JetBrains AI Assistant", Some("code")),
    ("copilot_ides", "GitHub Copilot", Some("code")),
    ("zed", "Zed", Some("code")),
    ("cline", "Cline", Some("code")),
    ("warp", "Warp", Some("code")),
    ("goose", "Goose", Some("code")),
    ("opencode", "OpenCode", Some("code")),
    ("visual_studio", "Visual Studio", Some("code")),
    ("continue", "Continue", Some("code")),
    ("copilot_cli", "Copilot CLI", Some("code")),
    ("other", "Other app", None),
];

fn pretty(value: Value) -> String {
    serde_json::to_string_pretty(&value).unwrap_or_default()
}

fn compact(value: Value) -> String {
    serde_json::to_string(&value).unwrap_or_default()
}

fn bearer() -> String {
    format!("Bearer {TOKEN_PLACEHOLDER}")
}

/// Standard base64 with padding, as the browser's `btoa` writes it.
fn base64(text: &str) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let bytes = text.as_bytes();
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let first = u32::from(chunk[0]);
        let second = u32::from(chunk.get(1).copied().unwrap_or(0));
        let third = u32::from(chunk.get(2).copied().unwrap_or(0));
        let triple = (first << 16) | (second << 8) | third;
        out.push(char::from(ALPHABET[((triple >> 18) & 63) as usize]));
        out.push(char::from(ALPHABET[((triple >> 12) & 63) as usize]));
        out.push(if chunk.len() > 1 { char::from(ALPHABET[((triple >> 6) & 63) as usize]) } else { '=' });
        out.push(if chunk.len() > 2 { char::from(ALPHABET[(triple & 63) as usize]) } else { '=' });
    }
    out
}

/// What `encodeURIComponent` leaves as is, every other byte as `%XX`.
fn urlencode(text: &str) -> String {
    let mut out = String::new();
    for byte in text.bytes() {
        let ch = char::from(byte);
        if ch.is_ascii_alphanumeric() || "-_.!~*'()".contains(ch) {
            out.push(ch);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// User scope: the server is there in every folder Claude Code opens, not only the one it was added in.
pub fn claude_code_command(url: &str) -> String {
    format!("claude mcp add --transport http --scope user {MCP_SERVER_NAME} {url}")
}

/// Cursor's one-click install: the config as base64 JSON.
pub fn cursor_install_link(url: &str) -> String {
    let config = base64(&compact(json!({ "url": url })));
    format!("cursor://anysphere.cursor-deeplink/mcp/install?name={MCP_SERVER_NAME}&config={config}")
}

/// `~/.cursor/mcp.json`.
pub fn cursor_config(url: &str) -> String {
    pretty(json!({ "mcpServers": { MCP_SERVER_NAME: { "url": url } } }))
}

/// VS Code's install link: the server as URL-encoded JSON.
pub fn vscode_install_link(url: &str) -> String {
    let server = compact(json!({ "name": MCP_SERVER_NAME, "type": "http", "url": url }));
    format!("vscode:mcp/install?{}", urlencode(&server))
}

/// `.vscode/mcp.json`.
pub fn vscode_config(url: &str) -> String {
    pretty(json!({ "servers": { MCP_SERVER_NAME: { "type": "http", "url": url } } }))
}

/// The ChatGPT desktop app, the Codex CLI and its IDE extension share this config.
pub fn codex_commands(url: &str) -> String {
    format!("codex mcp add {MCP_SERVER_NAME} --url {url}\ncodex mcp login {MCP_SERVER_NAME}")
}

/// `~/.codex/config.toml`.
pub fn codex_config(url: &str) -> String {
    format!("[mcp_servers.{MCP_SERVER_NAME}]\nurl = \"{url}\"")
}

/// Gemini CLI's command.
pub fn gemini_cli_command(url: &str) -> String {
    format!("gemini mcp add --transport http {MCP_SERVER_NAME} {url}")
}

/// `httpUrl` is Streamable HTTP in Gemini CLI; `url` would be SSE.
pub fn gemini_cli_config(url: &str) -> String {
    pretty(json!({ "mcpServers": { MCP_SERVER_NAME: { "httpUrl": url } } }))
}

/// `~/.config/devin/mcp_config.json`.
pub fn devin_config(url: &str) -> String {
    pretty(json!({ "mcpServers": { MCP_SERVER_NAME: { "url": url, "transport": "http" } } }))
}

/// JetBrains' JSON config.
pub fn jetbrains_config(url: &str) -> String {
    pretty(json!({ "mcpServers": { MCP_SERVER_NAME: { "url": url } } }))
}

/// Copilot in JetBrains, Xcode and Eclipse: GitHub documents only a header for a remote server, so a token.
pub fn copilot_ides_config(url: &str) -> String {
    let bearer = bearer();
    pretty(json!({
        "servers": { MCP_SERVER_NAME: { "url": url, "requestInit": { "headers": { "Authorization": bearer } } } }
    }))
}

/// `%USERPROFILE%\.mcp.json`.
pub fn visual_studio_config(url: &str) -> String {
    pretty(json!({ "servers": { MCP_SERVER_NAME: { "url": url } } }))
}

/// Zed's settings config.
pub fn zed_config(url: &str) -> String {
    pretty(json!({ "context_servers": { MCP_SERVER_NAME: { "url": url } } }))
}

/// Cline's command.
pub fn cline_command(url: &str) -> String {
    format!("cline mcp add {MCP_SERVER_NAME} {url} --transport http")
}

/// Warp's sign-in returns to a custom scheme this server refuses, so a token.
pub fn warp_config(url: &str) -> String {
    let bearer = bearer();
    pretty(json!({ MCP_SERVER_NAME: { "url": url, "headers": { "Authorization": bearer } } }))
}

/// Goose's install link.
pub fn goose_install_link(url: &str) -> String {
    format!("goose://extension?url={}&type=streamable_http&id={MCP_SERVER_NAME}&name=agentes.chat", urlencode(url))
}

/// `~/.config/goose/config.yaml`.
pub fn goose_config(url: &str) -> String {
    [
        "extensions:".to_owned(),
        format!("  {MCP_SERVER_NAME}:"),
        "    name: agentes.chat".to_owned(),
        "    type: streamable_http".to_owned(),
        format!("    uri: \"{url}\""),
        "    enabled: true".to_owned(),
        "    timeout: 300".to_owned(),
    ]
    .join("\n")
}

/// `opencode.json`.
pub fn opencode_config(url: &str) -> String {
    pretty(json!({
        "$schema": "https://opencode.ai/config.json",
        "mcp": { MCP_SERVER_NAME: { "type": "remote", "url": url } }
    }))
}

/// Continue documents no OAuth for MCP; its headers take the models' `requestOptions` form.
pub fn continue_config(url: &str) -> String {
    let bearer = bearer();
    [
        "mcpServers:".to_owned(),
        format!("  - name: {MCP_SERVER_NAME}"),
        "    type: streamable-http".to_owned(),
        format!("    url: {url}"),
        "    requestOptions:".to_owned(),
        "      headers:".to_owned(),
        format!("        Authorization: {bearer}"),
    ]
    .join("\n")
}

/// Copilot CLI's command.
pub fn copilot_cli_command(url: &str) -> String {
    format!("copilot mcp add --transport http {MCP_SERVER_NAME} {url}")
}

/// Grok Bot's settings have no field for an address: the bot adds a custom server when asked in its chat.
pub fn grok_bot_message(url: &str) -> String {
    format!("Add a custom MCP server called {MCP_SERVER_NAME} at {url}")
}

/// `~/.hermes/config.yaml`.
pub fn hermes_config(url: &str) -> String {
    [
        "mcp_servers:".to_owned(),
        format!("  {MCP_SERVER_NAME}:"),
        format!("    url: \"{url}\""),
        "    auth: oauth".to_owned(),
    ]
    .join("\n")
}

/// `openclaw mcp login` only runs with the Gateway stopped; pasted together, the Gateway starts again once it ends.
pub fn openclaw_commands(url: &str) -> String {
    let server = compact(json!({ "url": url, "transport": "streamable-http", "auth": "oauth" }));
    [
        "openclaw gateway stop".to_owned(),
        format!("openclaw mcp set {MCP_SERVER_NAME} '{server}'"),
        format!("openclaw mcp login {MCP_SERVER_NAME}"),
        "openclaw gateway start".to_owned(),
    ]
    .join("\n")
}

/// The state the card reads.
pub fn view() -> Value {
    let url = "https://acme.agentes.chat/mcp";
    let chat = APP_CLIENTS.iter().filter(|(_, _, group)| *group == Some("chat")).count();
    let code = APP_CLIENTS.iter().filter(|(_, _, group)| *group == Some("code")).count();
    let other = APP_CLIENTS.iter().filter(|(_, _, group)| group.is_none()).count();
    let last = APP_CLIENTS.last().map(|(_, name, _)| *name).unwrap_or_default();
    json!({
        "headline": format!("{} clients · {} groups", APP_CLIENTS.len(), APP_CLIENT_GROUPS.len()),
        "tone": "accent",
        "icon": "app.badge",
        "serverName": MCP_SERVER_NAME,
        "tokenPlaceholder": TOKEN_PLACEHOLDER,
        "groups": APP_CLIENT_GROUPS.iter().map(|group| group.unwrap_or_default()).collect::<Vec<_>>(),
        "clients": {
            "total": APP_CLIENTS.len(),
            "chat": chat,
            "code": code,
            "other": other,
            "last": last,
            "chatNames": APP_CLIENTS.iter().filter(|(_, _, group)| *group == Some("chat")).map(|(_, name, _)| *name).collect::<Vec<_>>(),
            "codeNames": APP_CLIENTS.iter().filter(|(_, _, group)| *group == Some("code")).map(|(_, name, _)| *name).collect::<Vec<_>>(),
        },
        "commands": {
            "claudeCode": claude_code_command(url),
            "codex": codex_commands(url),
            "gemini": gemini_cli_command(url),
            "cline": cline_command(url),
            "copilotCli": copilot_cli_command(url),
            "openclaw": openclaw_commands(url),
        },
        "links": {
            "cursor": cursor_install_link(url),
            "vscode": vscode_install_link(url),
            "goose": goose_install_link(url),
        },
        "files": {
            "codex": codex_config(url),
            "goose": goose_config(url),
            "hermes": hermes_config(url),
            "continue": continue_config(url),
        },
        "configs": {
            "cursor": cursor_config(url),
            "vscode": vscode_config(url),
            "gemini": gemini_cli_config(url),
            "devin": devin_config(url),
            "jetbrains": jetbrains_config(url),
            "copilotIdes": copilot_ides_config(url),
            "visualStudio": visual_studio_config(url),
            "zed": zed_config(url),
            "warp": warp_config(url),
            "opencode": opencode_config(url),
        },
        "grokBot": grok_bot_message(url),
        "line": format!("{} · {} chat · {} code", APP_CLIENTS.len(), chat, code),
        "summary": [
            { "key": "clients", "value": APP_CLIENTS.len().to_string() },
            { "key": "chat", "value": chat.to_string() },
            { "key": "code", "value": code.to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(text: &str) -> Value {
        serde_json::from_str(text).unwrap_or(Value::Null)
    }

    #[test]
    fn the_encoders() {
        // base64, as the browser's btoa writes it
        assert_eq!(base64(""), "");
        assert_eq!(base64("f"), "Zg==");
        assert_eq!(base64("fo"), "Zm8=");
        assert_eq!(base64("foo"), "Zm9v");
        assert_eq!(base64("foob"), "Zm9vYg==");
        assert_eq!(base64("fooba"), "Zm9vYmE=");
        assert_eq!(base64("foobar"), "Zm9vYmFy");
        // encodeURIComponent
        assert_eq!(urlencode("a b"), "a%20b");
        assert_eq!(urlencode("a/b?c=d&e"), "a%2Fb%3Fc%3Dd%26e");
        assert_eq!(urlencode("-_.!~*'()"), "-_.!~*'()");
        assert_eq!(urlencode("\"x\""), "%22x%22");
    }

    #[test]
    fn the_commands_and_the_links() {
        let url = "https://x.dev/mcp";
        assert_eq!(claude_code_command(url), "claude mcp add --transport http --scope user agentes https://x.dev/mcp");
        assert_eq!(codex_commands(url), "codex mcp add agentes --url https://x.dev/mcp\ncodex mcp login agentes");
        assert_eq!(gemini_cli_command(url), "gemini mcp add --transport http agentes https://x.dev/mcp");
        assert_eq!(cline_command(url), "cline mcp add agentes https://x.dev/mcp --transport http");
        assert_eq!(copilot_cli_command(url), "copilot mcp add --transport http agentes https://x.dev/mcp");
        assert_eq!(grok_bot_message(url), "Add a custom MCP server called agentes at https://x.dev/mcp");
        // the install links carry the config as base64 JSON, the server as URL-encoded JSON, or the URL encoded
        assert_eq!(
            cursor_install_link("u"),
            "cursor://anysphere.cursor-deeplink/mcp/install?name=agentes&config=eyJ1cmwiOiJ1In0="
        );
        assert_eq!(
            vscode_install_link("u"),
            "vscode:mcp/install?%7B%22name%22%3A%22agentes%22%2C%22type%22%3A%22http%22%2C%22url%22%3A%22u%22%7D"
        );
        assert_eq!(
            goose_install_link(url),
            "goose://extension?url=https%3A%2F%2Fx.dev%2Fmcp&type=streamable_http&id=agentes&name=agentes.chat"
        );
        assert_eq!(codex_config(url), "[mcp_servers.agentes]\nurl = \"https://x.dev/mcp\"");
    }

    #[test]
    fn the_files_and_the_configs() {
        let url = "https://x.dev/mcp";
        // a config the person copies into a file
        assert_eq!(parsed(&cursor_config(url)), json!({ "mcpServers": { "agentes": { "url": "https://x.dev/mcp" } } }));
        assert_eq!(
            parsed(&vscode_config(url)),
            json!({ "servers": { "agentes": { "type": "http", "url": "https://x.dev/mcp" } } })
        );
        assert_eq!(
            parsed(&gemini_cli_config(url)),
            json!({ "mcpServers": { "agentes": { "httpUrl": "https://x.dev/mcp" } } })
        );
        assert_eq!(
            parsed(&devin_config(url)),
            json!({ "mcpServers": { "agentes": { "url": "https://x.dev/mcp", "transport": "http" } } })
        );
        assert_eq!(
            parsed(&jetbrains_config(url)),
            json!({ "mcpServers": { "agentes": { "url": "https://x.dev/mcp" } } })
        );
        // a header with the token where the vendor documents only one
        assert_eq!(
            parsed(&copilot_ides_config(url)),
            json!({ "servers": { "agentes": { "url": "https://x.dev/mcp", "requestInit": { "headers": { "Authorization": "Bearer <token>" } } } } })
        );
        assert_eq!(
            parsed(&visual_studio_config(url)),
            json!({ "servers": { "agentes": { "url": "https://x.dev/mcp" } } })
        );
        assert_eq!(
            parsed(&zed_config(url)),
            json!({ "context_servers": { "agentes": { "url": "https://x.dev/mcp" } } })
        );
        assert_eq!(
            parsed(&warp_config(url)),
            json!({ "agentes": { "url": "https://x.dev/mcp", "headers": { "Authorization": "Bearer <token>" } } })
        );
        assert_eq!(
            parsed(&opencode_config(url)),
            json!({ "$schema": "https://opencode.ai/config.json", "mcp": { "agentes": { "type": "remote", "url": "https://x.dev/mcp" } } })
        );
        // a YAML file, a TOML pair and the commands with the Gateway stopped
        assert_eq!(
            goose_config(url),
            "extensions:\n  agentes:\n    name: agentes.chat\n    type: streamable_http\n    uri: \"https://x.dev/mcp\"\n    enabled: true\n    timeout: 300"
        );
        assert_eq!(hermes_config(url), "mcp_servers:\n  agentes:\n    url: \"https://x.dev/mcp\"\n    auth: oauth");
        assert_eq!(
            continue_config(url),
            "mcpServers:\n  - name: agentes\n    type: streamable-http\n    url: https://x.dev/mcp\n    requestOptions:\n      headers:\n        Authorization: Bearer <token>"
        );
        assert_eq!(
            openclaw_commands(url),
            "openclaw gateway stop\nopenclaw mcp set agentes '{\"url\":\"https://x.dev/mcp\",\"transport\":\"streamable-http\",\"auth\":\"oauth\"}'\nopenclaw mcp login agentes\nopenclaw gateway start"
        );
    }

    #[test]
    fn the_cards() {
        // most used first within each group, and "another app" last on its own
        assert_eq!(APP_CLIENTS.len(), 24);
        assert_eq!(APP_CLIENTS.first().map(|(id, _, _)| *id), Some("chatgpt"));
        assert_eq!(APP_CLIENTS.last().map(|(id, _, group)| (*id, *group)), Some(("other", None)));
        assert_eq!(APP_CLIENT_GROUPS, [Some("chat"), Some("code"), None].as_slice());
        let chat = APP_CLIENTS.iter().filter(|(_, _, group)| *group == Some("chat")).count();
        let code = APP_CLIENTS.iter().filter(|(_, _, group)| *group == Some("code")).count();
        assert_eq!((chat, code), (7, 16));
        // every card has its own id
        let mut ids: Vec<&str> = APP_CLIENTS.iter().map(|(id, _, _)| *id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), APP_CLIENTS.len());
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["serverName"], "agentes");
        assert_eq!(state["tokenPlaceholder"], "<token>");
        assert_eq!(state["groups"], json!(["chat", "code", ""]));
        assert_eq!(state["clients"]["total"], 24);
        assert_eq!(state["clients"]["chat"], 7);
        assert_eq!(state["clients"]["code"], 16);
        assert_eq!(state["clients"]["other"], 1);
        assert_eq!(state["clients"]["last"], "Other app");
        assert_eq!(state["clients"]["chatNames"][0], "ChatGPT");
        assert_eq!(state["commands"]["claudeCode"].as_str().unwrap().starts_with("claude mcp add"), true);
        assert_eq!(state["commands"]["openclaw"].as_str().unwrap().lines().count(), 4);
        assert_eq!(state["links"]["cursor"].as_str().unwrap().starts_with("cursor://anysphere"), true);
        assert_eq!(state["links"]["vscode"].as_str().unwrap().starts_with("vscode:mcp/install?"), true);
        assert_eq!(state["files"]["codex"].as_str().unwrap().contains("[mcp_servers.agentes]"), true);
        assert_eq!(parsed(state["configs"]["opencode"].as_str().unwrap())["mcp"]["agentes"]["type"], "remote");
        assert_eq!(state["grokBot"].as_str().unwrap().contains("agentes"), true);
        assert_eq!(state["line"], "24 · 7 chat · 16 code");
        assert_eq!(state["summary"][0]["key"], "clients");
    }
}
