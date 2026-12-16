#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/features/devices/logic.ts` (Apache 2.0): a device's
//! notification (what it is about, the ids it carries and what the agent is doing), a run waiting for a device, where a
//! device's page is, the computers that can take a phone, the phone in hand among a computer's, and the setup steps of
//! an Android phone and an iPhone.
//!
//! A notification that names no device kind reads as none; a run's wait is over once its state leaves "waiting". The
//! phone in hand is a real phone of this platform whose model matches, else the only one there. Only `botInsights` uses
//! this.
//!
//! `bdots_app_links` tells a safe id for a device's page.

use serde_json::{Value, json};

/// The notifications about devices.
pub const DEVICE_NOTICES: &[&str] = &[
    "device.join_request",
    "device.in_use",
    "device.access_request",
    "device.waiting",
    "device.tool_request",
    "device.cli_request",
    "device.folder_request",
    "device.internet_shared",
];

/// The iPhone guide's steps, in order.
pub const IPHONE_STEPS: &[&str] = &["plug", "trust", "devmode", "automation", "helper"];

/// The reasons the iPhone guide's steps already say.
pub const IPHONE_STEP_REASONS: &[&str] = &[
    "untrusted",
    "locked",
    "developer_mode_off",
    "ui_automation_off",
    "helper_missing",
    "helper_expired",
    "helper_untrusted",
];

/// What the Mac reports while it sets up the test helper (the last step).
pub const HELPER_STEPS: &[&str] = &[
    "ios_behind_xcode",
    "helper_missing",
    "helper_expired",
    "helper_untrusted",
    "team_limit",
    "apple_account_missing",
    "apple_team_missing",
];

/// A device notification's ids and words.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeviceNotice {
    pub kind: String,
    pub request_id: Option<String>,
    pub phone_id: Option<String>,
    pub machine_id: Option<String>,
    pub device: String,
    pub for_user_id: Option<String>,
    pub doing: Option<String>,
    /// `device.tool_request`: the tool to turn on; `device.cli_request`: the coding CLI to install.
    pub tool: Option<String>,
    /// `device.folder_request`: the folder an agent waits for on this computer.
    pub path: Option<String>,
}

/// A run waiting for a device, from its message's meta.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeviceWaitInfo {
    pub run_id: Option<String>,
    pub device: String,
    pub host: Option<String>,
    pub reason: Option<String>,
    pub last_seen_at: Option<String>,
    /// It came back, or the wait ended: the card is a decided pill.
    pub over: bool,
}

/// A phone of a computer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PhoneRef {
    pub id: String,
    pub platform: String,
    /// `device` for a real phone, else a simulator or an emulator.
    pub phone_kind: String,
    pub model: String,
    /// `ready`, `in_use`, `busy`, `offline`…
    pub status_kind: String,
    pub reason: Option<String>,
}

/// A computer with the phones it sees.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComputerRef {
    pub id: String,
    /// `connected` for a computer of its own.
    pub machine_kind: String,
    pub owner_user_id: Option<String>,
    pub system_mode: bool,
    pub os: String,
    pub phones: Vec<PhoneRef>,
}

/// A device found by id, with the computer it is on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceMatch {
    pub computer: ComputerRef,
    pub phone: Option<PhoneRef>,
}

/// A non-empty string of a JSON field.
fn field(value: Option<&Value>, key: &str) -> Option<String> {
    value.and_then(|value| value.get(key)).and_then(Value::as_str).filter(|text| !text.is_empty()).map(str::to_owned)
}

/// A string of a JSON field, even empty.
fn text(value: Option<&Value>, key: &str) -> Option<String> {
    value.and_then(|value| value.get(key)).and_then(Value::as_str).map(str::to_owned)
}

/// Whether a notification kind is about devices.
pub fn is_device_notice(kind: &str) -> bool {
    DEVICE_NOTICES.contains(&kind)
}

/// A device notification's ids and words; none for another kind.
pub fn device_notice_of(kind: &str, source: Option<&Value>, latest: Option<&Value>) -> Option<DeviceNotice> {
    if !is_device_notice(kind) {
        return None;
    }
    let tool =
        if kind == "device.tool_request" || kind == "device.cli_request" { field(latest, "reason") } else { None };
    let path = if kind == "device.folder_request" { field(latest, "title") } else { None };
    Some(DeviceNotice {
        kind: kind.to_owned(),
        request_id: field(source, "requestId"),
        phone_id: field(source, "phoneId"),
        machine_id: field(source, "machineId"),
        device: field(source, "label").or_else(|| field(latest, "title")).unwrap_or_default(),
        for_user_id: field(source, "userId"),
        doing: text(latest, "text"),
        tool,
        path,
    })
}

/// Where a device's page is: a phone's, a computer's, or the list.
pub fn device_href(phone_id: Option<&str>, machine_id: Option<&str>) -> String {
    if let Some(phone) = phone_id.filter(|id| crate::bdots_app_links::is_safe_id(id)) {
        return format!("/settings/devices/phone/{phone}");
    }
    if let Some(machine) = machine_id.filter(|id| crate::bdots_app_links::is_safe_id(id)) {
        return format!("/settings/devices/{machine}");
    }
    "/settings/devices".to_owned()
}

/// A run waiting for a device, from its message's meta (`deviceWait`, or `brainUnavailable` with `kind: "device"`).
pub fn device_wait_of(meta: Option<&Value>) -> Option<DeviceWaitInfo> {
    let meta = meta?;
    let device_wait = meta.get("deviceWait").filter(|value| !value.is_null());
    let raw = device_wait.or_else(|| meta.get("brainUnavailable").filter(|value| !value.is_null()))?;
    if !raw.is_object() {
        return None;
    }
    if device_wait.is_none() && raw.get("kind").and_then(Value::as_str) != Some("device") {
        return None;
    }
    let state = field(Some(raw), "state");
    Some(DeviceWaitInfo {
        run_id: field(Some(raw), "runId"),
        device: field(Some(raw), "deviceName").or_else(|| field(Some(raw), "device")).unwrap_or_default(),
        host: field(Some(raw), "hostName").or_else(|| field(Some(raw), "host")),
        reason: field(Some(raw), "reason").or_else(|| field(Some(raw), "code")),
        last_seen_at: field(Some(raw), "lastSeenAt"),
        over: state.is_some_and(|state| state != "waiting"),
    })
}

/// A computer or a phone by id, with the computer it's on.
pub fn find_device(devices: &[ComputerRef], id: &str) -> Option<DeviceMatch> {
    for computer in devices {
        if computer.id == id {
            return Some(DeviceMatch { computer: computer.clone(), phone: None });
        }
        if let Some(phone) = computer.phones.iter().find(|phone| phone.id == id) {
            return Some(DeviceMatch { computer: computer.clone(), phone: Some(phone.clone()) });
        }
    }
    None
}

/// Computers that can take a phone from this person: theirs, single-user.
pub fn phone_hosts(devices: &[ComputerRef], me_id: Option<&str>, platform: &str) -> Vec<ComputerRef> {
    devices
        .iter()
        .filter(|computer| {
            computer.machine_kind == "connected"
                && computer.owner_user_id.as_deref() == me_id
                && !computer.system_mode
                && (platform == "android" || computer.os.to_lowercase().contains("mac"))
        })
        .cloned()
        .collect()
}

/// A model without its case or punctuation ("Pixel 8" and "pixel_8" are the same).
fn norm(text: &str) -> String {
    text.to_lowercase().chars().filter(|ch| ch.is_ascii_alphanumeric()).collect()
}

/// The phone in hand among a computer's phones: this platform's model, else the only real one of the platform.
pub fn this_phone_on(phones: &[PhoneRef], platform: &str, model: Option<&str>) -> Option<PhoneRef> {
    let real: Vec<&PhoneRef> =
        phones.iter().filter(|phone| phone.platform == platform && phone.phone_kind == "device").collect();
    let same: Vec<&PhoneRef> = model
        .map(|model| real.iter().copied().filter(|phone| norm(&phone.model) == norm(model)).collect())
        .unwrap_or_default();
    if let Some(phone) = same.first() {
        return Some((*phone).clone());
    }
    if real.len() == 1 { Some(real[0].clone()) } else { None }
}

/// Which of a device's states can take work.
pub fn is_up(kind: &str) -> bool {
    matches!(kind, "ready" | "in_use" | "busy")
}

/// Where an Android phone is in its setup, from what its computer reports.
pub fn android_stage(status: Option<&str>) -> &'static str {
    match status {
        None | Some("offline") => "looking",
        Some(kind) if is_up(kind) => "done",
        Some(_) => "allow",
    }
}

/// The iPhone guide's step to do now (5: all done).
pub fn iphone_step(status: Option<&str>, reason: Option<&str>) -> usize {
    let Some(status) = status else {
        return 0;
    };
    if status == "offline" || status == "unsupported" {
        return 0;
    }
    if is_up(status) {
        return IPHONE_STEPS.len();
    }
    let reason = reason.unwrap_or("");
    if matches!(reason, "wifi_away" | "wifi_asleep" | "tunnel_down") {
        return 0;
    }
    if matches!(reason, "untrusted" | "locked" | "wifi_untrusted") {
        return 1;
    }
    if matches!(reason, "ui_automation_off" | "ui_not_authorized") {
        return 3;
    }
    if HELPER_STEPS.contains(&reason) {
        return 4;
    }
    2
}

/// "Connect a device"'s `?kind=`: another computer through its app, or a one-line link for a server or one.
pub fn connect_kind_of(kind: Option<&str>) -> Option<&'static str> {
    match kind {
        Some("app") => Some("app"),
        Some("server") => Some("server"),
        Some("computer") => Some("computer"),
        _ => None,
    }
}

/// A notice for the card.
fn notice_json(notice: &DeviceNotice) -> Value {
    json!({
        "kind": notice.kind,
        "requestId": notice.request_id,
        "phoneId": notice.phone_id,
        "machineId": notice.machine_id,
        "device": notice.device,
        "forUserId": notice.for_user_id,
        "doing": notice.doing,
        "tool": notice.tool,
        "path": notice.path,
    })
}

/// A wait for the card.
fn wait_json(wait: &DeviceWaitInfo) -> Value {
    json!({
        "runId": wait.run_id,
        "device": wait.device,
        "host": wait.host,
        "reason": wait.reason,
        "lastSeenAt": wait.last_seen_at,
        "over": wait.over,
    })
}

/// The state the card reads.
pub fn view() -> Value {
    let source = json!({
        "requestId": "r1",
        "phoneId": "phone-1",
        "machineId": "mac-1",
        "label": "Pixel 8",
        "userId": "u1",
    });
    let latest = json!({ "title": "Pixel 8", "text": "trabajando", "reason": "files" });
    let join = device_notice_of("device.join_request", Some(&source), Some(&latest));
    let tool = device_notice_of("device.tool_request", Some(&source), Some(&latest));
    let folder = device_notice_of("device.folder_request", Some(&source), Some(&latest));
    let none = device_notice_of("mention", Some(&source), Some(&latest));
    let waiting = device_wait_of(Some(&json!({
        "deviceWait": { "runId": "run1", "deviceName": "Pixel 8", "hostName": "Mac", "reason": "no_driver", "state": "waiting" }
    })));
    let back = device_wait_of(Some(&json!({
        "brainUnavailable": { "kind": "device", "device": "iPhone", "code": "offline", "lastSeenAt": "2026-10-17T10:00:00Z", "state": "back" }
    })));
    let other = device_wait_of(Some(&json!({ "brainUnavailable": { "kind": "model" } })));
    let devices = vec![
        ComputerRef {
            id: "mac-1".to_owned(),
            machine_kind: "connected".to_owned(),
            owner_user_id: Some("u1".to_owned()),
            system_mode: false,
            os: "macOS".to_owned(),
            phones: vec![
                PhoneRef {
                    id: "phone-1".to_owned(),
                    platform: "ios".to_owned(),
                    phone_kind: "device".to_owned(),
                    model: "iPhone 16".to_owned(),
                    status_kind: "ready".to_owned(),
                    reason: None,
                },
                PhoneRef {
                    id: "sim-1".to_owned(),
                    platform: "ios".to_owned(),
                    phone_kind: "simulator".to_owned(),
                    model: "iPhone 16".to_owned(),
                    status_kind: "offline".to_owned(),
                    reason: None,
                },
            ],
        },
        ComputerRef {
            id: "box".to_owned(),
            machine_kind: "server".to_owned(),
            owner_user_id: Some("u1".to_owned()),
            system_mode: true,
            os: "linux".to_owned(),
            phones: Vec::new(),
        },
        ComputerRef {
            id: "pc".to_owned(),
            machine_kind: "connected".to_owned(),
            owner_user_id: Some("u2".to_owned()),
            system_mode: false,
            os: "windows".to_owned(),
            phones: Vec::new(),
        },
    ];
    let found = find_device(&devices, "phone-1");
    let hosts = phone_hosts(&devices, Some("u1"), "ios");
    let hand = this_phone_on(&devices[0].phones, "ios", Some("iphone_16"));
    let only = this_phone_on(
        &[PhoneRef {
            id: "phone-2".to_owned(),
            platform: "android".to_owned(),
            phone_kind: "device".to_owned(),
            model: "Pixel 8".to_owned(),
            status_kind: "busy".to_owned(),
            reason: None,
        }],
        "android",
        Some("otro"),
    );
    json!({
        "headline": format!("{} notices · {} steps", DEVICE_NOTICES.len(), IPHONE_STEPS.len()),
        "tone": "accent",
        "icon": "laptopcomputer.and.iphone",
        "notices": {
            "join": join.as_ref().map(notice_json),
            "tool": tool.as_ref().map(notice_json),
            "folder": folder.as_ref().map(notice_json),
            "none": none.as_ref().map(notice_json),
            "known": is_device_notice("device.waiting"),
            "other": is_device_notice("mention"),
        },
        "waits": {
            "waiting": waiting.as_ref().map(wait_json),
            "back": back.as_ref().map(wait_json),
            "other": other.as_ref().map(wait_json),
        },
        "hrefs": {
            "phone": device_href(Some("phone-1"), Some("mac-1")),
            "machine": device_href(None, Some("mac-1")),
            "bad": device_href(Some("a b"), None),
        },
        "devices": {
            "foundPhone": found.as_ref().and_then(|found| found.phone.as_ref()).map(|phone| phone.model.clone()),
            "foundComputer": found.as_ref().map(|found| found.computer.id.clone()),
            "hosts": hosts.iter().map(|computer| computer.id.clone()).collect::<Vec<_>>(),
            "hand": hand.as_ref().map(|phone| phone.id.clone()),
            "only": only.as_ref().map(|phone| phone.id.clone()),
            "up": is_up("busy"),
            "down": is_up("offline"),
        },
        "stages": {
            "android": [android_stage(None), android_stage(Some("offline")), android_stage(Some("preparing")), android_stage(Some("busy"))],
            "iphone": [
                iphone_step(None, None),
                iphone_step(Some("needs_you"), Some("untrusted")),
                iphone_step(Some("needs_you"), Some("offline")),
                iphone_step(Some("preparing"), Some("ui_automation_off")),
                iphone_step(Some("preparing"), Some("helper_missing")),
                iphone_step(Some("preparing"), Some("other")),
                iphone_step(Some("ready"), None),
            ],
        },
        "steps": IPHONE_STEPS,
        "connect": {
            "app": connect_kind_of(Some("app")),
            "server": connect_kind_of(Some("server")),
            "other": connect_kind_of(Some("other")),
            "none": connect_kind_of(None),
        },
        "line": format!("{} · {}", join.as_ref().map(|notice| notice.device.clone()).unwrap_or_default(), IPHONE_STEP_REASONS.len()),
        "summary": [
            { "key": "notices", "value": DEVICE_NOTICES.len().to_string() },
            { "key": "steps", "value": IPHONE_STEPS.len().to_string() },
            { "key": "hosts", "value": hosts.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_notices() {
        assert!(is_device_notice("device.waiting"));
        assert!(!is_device_notice("mention"));
        let source =
            json!({ "requestId": "r1", "phoneId": "p1", "machineId": "m1", "label": "Pixel 8", "userId": "u1" });
        let latest = json!({ "title": "Pixel", "text": "trabajando", "reason": "files" });
        let notice = device_notice_of("device.join_request", Some(&source), Some(&latest)).unwrap();
        assert_eq!(notice.kind, "device.join_request");
        assert_eq!(notice.request_id.as_deref(), Some("r1"));
        assert_eq!(notice.phone_id.as_deref(), Some("p1"));
        assert_eq!(notice.machine_id.as_deref(), Some("m1"));
        assert_eq!(notice.device, "Pixel 8");
        assert_eq!(notice.for_user_id.as_deref(), Some("u1"));
        assert_eq!(notice.doing.as_deref(), Some("trabajando"));
        assert_eq!(notice.tool, None);
        // the tool and the folder only where they belong
        let tool = device_notice_of("device.tool_request", Some(&source), Some(&latest)).unwrap();
        assert_eq!(tool.tool.as_deref(), Some("files"));
        let folder = device_notice_of("device.folder_request", Some(&source), Some(&latest)).unwrap();
        assert_eq!(folder.path.as_deref(), Some("Pixel"));
        // the label missing: the latest title
        let unnamed = device_notice_of("device.waiting", Some(&json!({})), Some(&latest)).unwrap();
        assert_eq!(unnamed.device, "Pixel");
        assert!(device_notice_of("mention", Some(&source), Some(&latest)).is_none());
        assert!(device_notice_of("device.waiting", None, None).is_some());
        // where a device's page is
        assert_eq!(device_href(Some("p1"), Some("m1")), "/settings/devices/phone/p1");
        assert_eq!(device_href(None, Some("m1")), "/settings/devices/m1");
        assert_eq!(device_href(Some("a b"), Some("m1")), "/settings/devices/m1");
        assert_eq!(device_href(Some("a b"), None), "/settings/devices");
    }

    #[test]
    fn the_waits() {
        let waiting = device_wait_of(Some(&json!({
            "deviceWait": { "runId": "r1", "deviceName": "Pixel 8", "hostName": "Mac", "reason": "no_driver", "lastSeenAt": "now", "state": "waiting" }
        })))
        .unwrap();
        assert_eq!(waiting.run_id.as_deref(), Some("r1"));
        assert_eq!(waiting.device, "Pixel 8");
        assert_eq!(waiting.host.as_deref(), Some("Mac"));
        assert_eq!(waiting.reason.as_deref(), Some("no_driver"));
        assert_eq!(waiting.last_seen_at.as_deref(), Some("now"));
        assert!(!waiting.over);
        // the other shape, with the shorter names, and a decided wait
        let back = device_wait_of(Some(&json!({
            "brainUnavailable": { "kind": "device", "device": "iPhone", "host": "Mac", "code": "offline", "state": "back" }
        })))
        .unwrap();
        assert_eq!(back.device, "iPhone");
        assert_eq!(back.reason.as_deref(), Some("offline"));
        assert!(back.over);
        // a model's own wait is not a device's
        assert!(device_wait_of(Some(&json!({ "brainUnavailable": { "kind": "model" } }))).is_none());
        assert!(device_wait_of(Some(&json!({ "deviceWait": "nope" }))).is_none());
        assert!(device_wait_of(None).is_none());
        assert!(device_wait_of(Some(&json!({}))).is_none());
    }

    fn phone(id: &str, platform: &str, kind: &str, model: &str) -> PhoneRef {
        PhoneRef {
            id: id.to_owned(),
            platform: platform.to_owned(),
            phone_kind: kind.to_owned(),
            model: model.to_owned(),
            status_kind: "ready".to_owned(),
            reason: None,
        }
    }

    fn computer(id: &str, kind: &str, owner: Option<&str>, system: bool, os: &str) -> ComputerRef {
        ComputerRef {
            id: id.to_owned(),
            machine_kind: kind.to_owned(),
            owner_user_id: owner.map(str::to_owned),
            system_mode: system,
            os: os.to_owned(),
            phones: Vec::new(),
        }
    }

    #[test]
    fn the_devices() {
        let mut mac = computer("mac", "connected", Some("u1"), false, "macOS");
        mac.phones = vec![
            phone("p1", "ios", "device", "iPhone 16"),
            phone("s1", "ios", "simulator", "iPhone 16"),
            phone("p2", "ios", "device", "iPhone 15"),
        ];
        let devices = vec![
            mac,
            computer("box", "server", Some("u1"), true, "linux"),
            computer("pc", "connected", Some("u2"), false, "windows"),
        ];
        let found = find_device(&devices, "p2").unwrap();
        assert_eq!(found.computer.id, "mac");
        assert_eq!(found.phone.unwrap().model, "iPhone 15");
        let by_computer = find_device(&devices, "box").unwrap();
        assert_eq!(by_computer.computer.id, "box");
        assert!(by_computer.phone.is_none());
        assert!(find_device(&devices, "nope").is_none());
        // the phone in hand: this model, else the only real one
        assert_eq!(this_phone_on(&devices[0].phones, "ios", Some("iphone_16")).unwrap().id, "p1");
        let only = [phone("p3", "android", "device", "Pixel 8")];
        assert_eq!(this_phone_on(&only, "android", Some("otro")).unwrap().id, "p3");
        assert_eq!(this_phone_on(&only, "ios", None), None);
        assert_eq!(this_phone_on(&devices[0].phones, "ios", Some("nada")), None);
        // computers that can take a phone: mine, single-user, and the platform's
        assert_eq!(phone_hosts(&devices, Some("u1"), "ios").iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ["mac"]);
        assert_eq!(
            phone_hosts(&devices, Some("u1"), "android").iter().map(|c| c.id.as_str()).collect::<Vec<_>>(),
            ["mac"]
        );
        assert!(phone_hosts(&devices, None, "ios").is_empty());
        assert_eq!(connect_kind_of(Some("app")), Some("app"));
        assert_eq!(connect_kind_of(Some("server")), Some("server"));
        assert_eq!(connect_kind_of(Some("computer")), Some("computer"));
        assert_eq!(connect_kind_of(Some("x")), None);
        assert_eq!(connect_kind_of(None), None);
        assert!(is_up("ready") && is_up("in_use") && is_up("busy"));
        assert!(!is_up("offline"));
    }

    #[test]
    fn the_setup_steps() {
        assert_eq!((android_stage(None), android_stage(Some("offline"))), ("looking", "looking"));
        assert_eq!(android_stage(Some("preparing")), "allow");
        assert_eq!(android_stage(Some("busy")), "done");
        // the iPhone's guide
        assert_eq!(IPHONE_STEPS.len(), 5);
        assert_eq!(iphone_step(None, None), 0);
        assert_eq!(iphone_step(Some("offline"), Some("untrusted")), 0);
        assert_eq!(iphone_step(Some("unsupported"), None), 0);
        assert_eq!(iphone_step(Some("ready"), None), 5);
        assert_eq!(iphone_step(Some("needs_you"), Some("wifi_away")), 0);
        assert_eq!(iphone_step(Some("needs_you"), Some("tunnel_down")), 0);
        assert_eq!(iphone_step(Some("needs_you"), Some("untrusted")), 1);
        assert_eq!(iphone_step(Some("needs_you"), Some("locked")), 1);
        assert_eq!(iphone_step(Some("needs_you"), Some("ui_automation_off")), 3);
        assert_eq!(iphone_step(Some("needs_you"), Some("helper_missing")), 4);
        assert_eq!(iphone_step(Some("needs_you"), Some("other")), 2);
        assert_eq!(iphone_step(Some("needs_you"), None), 2);
        assert_eq!(IPHONE_STEP_REASONS.len(), 7);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["headline"].as_str().unwrap(), "8 notices · 5 steps");
        assert_eq!(state["notices"]["join"]["device"], "Pixel 8");
        assert_eq!(state["notices"]["tool"]["tool"], "files");
        assert_eq!(state["notices"]["none"], null);
        assert_eq!(state["notices"]["known"], true);
        assert_eq!(state["waits"]["waiting"]["over"], false);
        assert_eq!(state["waits"]["back"]["over"], true);
        assert_eq!(state["waits"]["other"], null);
        assert_eq!(state["hrefs"]["phone"], "/settings/devices/phone/phone-1");
        assert_eq!(state["hrefs"]["bad"], "/settings/devices");
        assert_eq!(state["devices"]["foundPhone"], "iPhone 16");
        assert_eq!(state["devices"]["hosts"], json!(["mac-1"]));
        assert_eq!(state["devices"]["only"], "phone-2");
        assert_eq!(state["stages"]["android"], json!(["looking", "looking", "allow", "done"]));
        assert_eq!(state["stages"]["iphone"][5], 2);
        assert_eq!(state["connect"]["other"], null);
        assert_eq!(state["summary"][0]["key"], "notices");
    }
}
