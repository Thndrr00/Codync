#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `features/auth/sign-in-flow.ts`, `auth/arrive.ts`, `agents/setup/steps.ts`
//! and `chats/thread-work.ts` (Apache 2.0): sign in and sign up as pushed screens — the e-mail first, then each step the
//! server's answer asks for — where someone arrives after an invitation (#general), which setup steps a solo workspace
//! keeps, and which threads still have work before closing or archiving them.
//!
//! A step's address carries its flow, how many screens stand over the e-mail and, for the reset, where it came from.
//! Alone in a personal workspace, "who talks to it" leaves the checklist while the audience is a default. Only
//! `botInsights` uses this.

use std::collections::BTreeMap;

use serde_json::{Value, json};

/// The steps after the e-mail, each a screen of its own.
pub const SIGN_IN_STEPS: &[&str] = &["password", "social", "noPassword", "name", "closed", "expired", "forgot"];

/// Where each step's screen lives.
pub const SIGN_IN_STEP_PATHS: &[(&str, &str)] = &[
    ("password", "/sign-in/password"),
    ("social", "/sign-in/social"),
    ("noPassword", "/sign-in/no-password"),
    ("name", "/sign-in/name"),
    ("closed", "/sign-in/closed"),
    ("expired", "/sign-in/expired"),
    ("forgot", "/sign-in/forgot"),
];

/// The screens the e-mail can be typed on.
pub const SIGN_IN_STARTS: &[&str] = &["in", "up"];

/// A step after the e-mail.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignInStep {
    Password,
    Social,
    NoPassword,
    Name,
    Closed,
    Expired,
    Forgot,
}

impl SignInStep {
    pub fn as_str(self) -> &'static str {
        match self {
            SignInStep::Password => "password",
            SignInStep::Social => "social",
            SignInStep::NoPassword => "noPassword",
            SignInStep::Name => "name",
            SignInStep::Closed => "closed",
            SignInStep::Expired => "expired",
            SignInStep::Forgot => "forgot",
        }
    }

    pub fn of(name: &str) -> Option<SignInStep> {
        match name {
            "password" => Some(SignInStep::Password),
            "social" => Some(SignInStep::Social),
            "noPassword" => Some(SignInStep::NoPassword),
            "name" => Some(SignInStep::Name),
            "closed" => Some(SignInStep::Closed),
            "expired" => Some(SignInStep::Expired),
            "forgot" => Some(SignInStep::Forgot),
            _ => None,
        }
    }
}

/// The screen the e-mail was typed on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignInStart {
    In,
    Up,
}

impl SignInStart {
    pub fn as_str(self) -> &'static str {
        match self {
            SignInStart::In => "in",
            SignInStart::Up => "up",
        }
    }
}

/// How the address's account signs in, from the server's answer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SignInOptions {
    pub password: bool,
    pub providers: Vec<String>,
}

/// What the e-mail's screen found out, for the steps after it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SignInFlow {
    pub start: String,
    /// An early-access link's token, for the sign-up.
    pub access: Option<String>,
    pub email: String,
    pub options: Option<SignInOptions>,
}

/// A screen to open.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Href {
    pub pathname: String,
    pub params: BTreeMap<String, String>,
}

/// A step of sign-in, from its name.
pub fn sign_in_step_of(name: &str) -> Option<SignInStep> {
    SignInStep::of(name)
}

/// Where a step's screen lives.
pub fn sign_in_step_path(step: SignInStep) -> &'static str {
    SIGN_IN_STEP_PATHS.iter().find(|(name, _)| *name == step.as_str()).map_or("", |(_, path)| *path)
}

/// A step's address: its flow, how many steps stand over the e-mail, and where the reset came from.
pub fn sign_in_step_href(step: SignInStep, flow: &str, depth: i64, from: Option<SignInStep>) -> Href {
    let mut params = BTreeMap::from([("flow".to_owned(), flow.to_owned()), ("depth".to_owned(), depth.to_string())]);
    if let Some(from) = from {
        params.insert("from".to_owned(), from.as_str().to_owned());
    }
    Href { pathname: sign_in_step_path(step).to_owned(), params }
}

/// How many steps stand over the e-mail, read from a step's address (one when it says nothing usable).
pub fn step_depth(raw: Option<&str>) -> i64 {
    raw.and_then(|raw| raw.trim().parse::<i64>().ok()).filter(|depth| *depth > 0).unwrap_or(1)
}

/// A number in base 36, as the flow's id writes the clock.
fn base36(mut value: u64) -> String {
    if value == 0 {
        return "0".to_owned();
    }
    let mut out = Vec::new();
    while value > 0 {
        let digit = (value % 36) as u8;
        out.push(char::from(if digit < 10 { b'0' + digit } else { b'a' + digit - 10 }));
        value /= 36;
    }
    out.iter().rev().collect()
}

/// A new flow's id, for an e-mail screen that just opened.
pub fn new_sign_in_flow_id(now_ms: u64, sequence: u64) -> String {
    format!("sign-in-{}-{sequence}", base36(now_ms))
}

/// The flow an e-mail screen keeps for its steps.
pub fn flow_for(start: SignInStart, access: Option<&str>, email: &str, options: Option<SignInOptions>) -> SignInFlow {
    SignInFlow {
        start: start.as_str().to_owned(),
        access: access.filter(|access| !access.is_empty()).map(str::to_owned),
        email: email.to_owned(),
        options,
    }
}

/// #general's channel after an invitation or an approved request lets someone in.
pub fn arrive_target(channels: &[(String, String)]) -> Option<String> {
    channels.iter().find(|(_, name)| name == "general").map(|(id, _)| id.clone())
}

/// A new agent's checklist steps as a solo workspace sees them: "who talks to it" leaves while the audience is a default.
pub fn setup_steps_in_sight(steps: &[String], audience_mode: &str, solo: bool) -> Vec<String> {
    if solo && audience_mode != "people" {
        steps.iter().filter(|step| step.as_str() != "who").cloned().collect()
    } else {
        steps.to_vec()
    }
}

/// The threads with work still on, from (id, has work).
pub fn threads_with_work(threads: &[(String, bool)]) -> Vec<String> {
    threads.iter().filter(|(_, working)| *working).map(|(id, _)| id.clone()).collect()
}

/// Whether closing or archiving asks first: some thread still has work.
pub fn needs_work_ask(threads: &[(String, bool)]) -> bool {
    threads.iter().any(|(_, working)| *working)
}

/// Which words the work prompt uses: one thread, many, or none.
pub fn thread_work_prompt(threads: &[(String, bool)]) -> &'static str {
    match threads_with_work(threads).len() {
        0 => "none",
        1 => "one",
        _ => "many",
    }
}

/// The state the card reads.
pub fn view() -> Value {
    let flow = flow_for(
        SignInStart::Up,
        Some("tok"),
        "ada@example.com",
        Some(SignInOptions { password: true, providers: vec!["apple".to_owned()] }),
    );
    let href = sign_in_step_href(SignInStep::Forgot, "sign-in-abc-1", 2, Some(SignInStep::Password));
    let plain = sign_in_step_href(SignInStep::Name, "f1", 1, None);
    let channels = vec![("c1".to_owned(), "random".to_owned()), ("c2".to_owned(), "general".to_owned())];
    let steps = vec!["who".to_owned(), "model".to_owned(), "memory".to_owned()];
    let solo = setup_steps_in_sight(&steps, "everyone", true);
    let people = setup_steps_in_sight(&steps, "people", true);
    let shared = setup_steps_in_sight(&steps, "everyone", false);
    let threads = vec![("t1".to_owned(), false), ("t2".to_owned(), true), ("t3".to_owned(), true)];
    json!({
        "headline": format!("{} steps · {} starts", SIGN_IN_STEPS.len(), SIGN_IN_STARTS.len()),
        "tone": "accent",
        "icon": "person.badge.key",
        "steps": SIGN_IN_STEPS,
        "paths": SIGN_IN_STEP_PATHS.iter().map(|(step, path)| json!({ "step": step, "path": path })).collect::<Vec<_>>(),
        "starts": SIGN_IN_STARTS,
        "step": {
            "password": sign_in_step_of("password").map(SignInStep::as_str),
            "unknown": sign_in_step_of("nope").map(SignInStep::as_str),
            "path": sign_in_step_path(SignInStep::NoPassword),
        },
        "href": { "pathname": href.pathname, "params": href.params },
        "plain": { "pathname": plain.pathname, "params": plain.params },
        "depth": {
            "two": step_depth(Some("2")),
            "zero": step_depth(Some("0")),
            "word": step_depth(Some("x")),
            "none": step_depth(None),
            "array": step_depth(Some(" 3 ")),
        },
        "ids": {
            "one": new_sign_in_flow_id(1_792_287_000_000, 1),
            "two": new_sign_in_flow_id(1_792_287_000_000, 2),
            "zero": base36(0),
        },
        "flow": {
            "start": flow.start,
            "access": flow.access,
            "email": flow.email,
            "password": flow.options.as_ref().map(|options| options.password),
            "providers": flow.options.as_ref().map(|options| options.providers.clone()),
        },
        "arrive": {
            "general": arrive_target(&channels),
            "none": arrive_target(&[("c1".to_owned(), "random".to_owned())]),
        },
        "setup": {
            "solo": solo,
            "people": people,
            "shared": shared,
        },
        "threads": {
            "working": threads_with_work(&threads),
            "ask": needs_work_ask(&threads),
            "noneAsk": needs_work_ask(&[("t1".to_owned(), false)]),
            "prompt": thread_work_prompt(&threads),
            "one": thread_work_prompt(&[("t1".to_owned(), true)]),
            "none": thread_work_prompt(&[("t1".to_owned(), false)]),
        },
        "line": format!("{} · {}", sign_in_step_path(SignInStep::Forgot), threads_with_work(&threads).len()),
        "summary": [
            { "key": "steps", "value": SIGN_IN_STEPS.len().to_string() },
            { "key": "starts", "value": SIGN_IN_STARTS.len().to_string() },
            { "key": "threads", "value": threads.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sign_in_steps() {
        assert_eq!(SIGN_IN_STEPS.len(), 7);
        assert_eq!(sign_in_step_of("noPassword"), Some(SignInStep::NoPassword));
        assert_eq!(sign_in_step_of("nope"), None);
        assert_eq!(sign_in_step_path(SignInStep::NoPassword), "/sign-in/no-password");
        assert_eq!(sign_in_step_path(SignInStep::Forgot), "/sign-in/forgot");
        // an address: flow, depth and where the reset came from
        let href = sign_in_step_href(SignInStep::Forgot, "f1", 2, Some(SignInStep::Password));
        assert_eq!(href.pathname, "/sign-in/forgot");
        assert_eq!(href.params["flow"], "f1");
        assert_eq!(href.params["depth"], "2");
        assert_eq!(href.params["from"], "password");
        let plain = sign_in_step_href(SignInStep::Social, "f1", 1, None);
        assert!(!plain.params.contains_key("from"));
        // the depth read back
        assert_eq!(step_depth(Some("3")), 3);
        assert_eq!(step_depth(Some(" 4 ")), 4);
        assert_eq!(step_depth(Some("0")), 1);
        assert_eq!(step_depth(Some("x")), 1);
        assert_eq!(step_depth(None), 1);
        // flow ids: base 36, each new one counted
        assert_eq!(base36(0), "0");
        assert_eq!(base36(35), "z");
        assert_eq!(base36(36), "10");
        assert_eq!(new_sign_in_flow_id(1_000, 1), "sign-in-rs-1");
        assert_eq!(new_sign_in_flow_id(1_000, 2), "sign-in-rs-2");
        // the flow the e-mail keeps for its steps
        let flow =
            flow_for(SignInStart::Up, Some("tok"), "a@b.c", Some(SignInOptions { password: true, providers: vec![] }));
        assert_eq!(flow.start, "up");
        assert_eq!(flow.access.as_deref(), Some("tok"));
        assert_eq!(flow.email, "a@b.c");
        assert!(flow.options.as_ref().unwrap().password);
        assert_eq!(flow_for(SignInStart::In, Some(""), "a@b.c", None).access, None);
    }

    #[test]
    fn the_arrival_and_the_setup() {
        let channels = vec![("c1".to_owned(), "random".to_owned()), ("c2".to_owned(), "general".to_owned())];
        assert_eq!(arrive_target(&channels).as_deref(), Some("c2"));
        assert_eq!(arrive_target(&[("c1".to_owned(), "x".to_owned())]), None);
        assert_eq!(arrive_target(&[]), None);
        let steps = vec!["who".to_owned(), "model".to_owned(), "memory".to_owned()];
        // alone and a default audience: who leaves
        assert_eq!(setup_steps_in_sight(&steps, "everyone", true), ["model", "memory"]);
        assert_eq!(setup_steps_in_sight(&steps, "owner", true), ["model", "memory"]);
        // picked people keep it, and a shared workspace keeps it
        assert_eq!(setup_steps_in_sight(&steps, "people", true), steps);
        assert_eq!(setup_steps_in_sight(&steps, "everyone", false), steps);
    }

    #[test]
    fn the_thread_work() {
        let threads = vec![("t1".to_owned(), false), ("t2".to_owned(), true), ("t3".to_owned(), true)];
        assert_eq!(threads_with_work(&threads), ["t2", "t3"]);
        assert!(needs_work_ask(&threads));
        assert!(!needs_work_ask(&[("t1".to_owned(), false)]));
        assert_eq!(thread_work_prompt(&threads), "many");
        assert_eq!(thread_work_prompt(&[("t1".to_owned(), true)]), "one");
        assert_eq!(thread_work_prompt(&[("t1".to_owned(), false)]), "none");
        assert!(threads_with_work(&[]).is_empty());
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["step"]["password"], "password");
        assert_eq!(state["step"]["unknown"], null);
        assert_eq!(state["step"]["path"], "/sign-in/no-password");
        assert_eq!(state["href"]["params"]["from"], "password");
        assert_eq!(state["plain"]["params"]["depth"], "1");
        assert_eq!(state["depth"]["two"], 2);
        assert_eq!(state["depth"]["zero"], 1);
        assert_eq!(state["ids"]["zero"], "0");
        assert!(state["ids"]["one"].as_str().unwrap().starts_with("sign-in-"));
        assert_eq!(state["flow"]["start"], "up");
        assert_eq!(state["arrive"]["general"], "c2");
        assert_eq!(state["setup"]["solo"], json!(["model", "memory"]));
        assert_eq!(state["threads"]["working"], json!(["t2", "t3"]));
        assert_eq!(state["threads"]["prompt"], "many");
        assert_eq!(state["summary"][0]["key"], "steps");
    }
}
