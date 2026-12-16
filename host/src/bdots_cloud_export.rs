#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/cloudExport.ts`
//! (Apache 2.0): what an export leaves out, redaction of secrets, zip CRC-32 and DOS timestamps.
//! Only `botInsights` calls this.

use serde_json::{Value, json};

/// Files of the data folder that never go in an export (secrets and machine state).
pub const EXCLUDED_DATA_FILES: [&str; 20] = [
    "agent-keys.json",
    "vault.json",
    "connect.json",
    "apps.json",
    "connectors.json",
    "devices.json",
    "grants-seen.json",
    "sent-ids.json",
    "model-endpoints.json",
    "cloud-state.json",
    "cloud-wake.json",
    "cloud.json",
    "login-item.json",
    "analytics-id",
    "analytics-version",
    "update-attempt.json",
    "version-policy.json",
    "provider-choices.json",
    "model-catalog.json",
    "agent-auth.json",
];

/// Folders of the data folder left out.
pub const EXCLUDED_DATA_DIRS: [&str; 12] = [
    "vault-keys",
    "logs",
    "agents",
    "agent-tmp",
    "agent-homes",
    "agent-probe",
    "character-studio",
    "profiles",
    "voice-models",
    "npm",
    "uv",
    "electron",
];

/// Folders inside the bots' folder left out.
pub const EXCLUDED_BOT_DIRS: [&str; 7] =
    ["node_modules", ".git", ".venv", "venv", "__pycache__", ".cache", ".pnpm-store"];

/// Prefix of the export's own name.
pub const EXPORT_PREFIX: &str = "appubot-export-";

/// Largest file that fits a zip entry without ZIP64 sizes.
pub const ENTRY_MAX: u64 = 0xffff_ffff;

/// Files smaller than this are stored as they are.
pub const STORE_UNDER: u64 = 64;

/// Whether a data file is excluded by name.
pub fn is_excluded_data_file(name: &str) -> bool {
    EXCLUDED_DATA_FILES.contains(&name)
}

/// Whether a data folder is excluded.
pub fn is_excluded_data_dir(name: &str) -> bool {
    EXCLUDED_DATA_DIRS.contains(&name)
}

/// Whether a bot folder is excluded from the walk.
pub fn is_excluded_bot_dir(name: &str) -> bool {
    EXCLUDED_BOT_DIRS.contains(&name)
}

/// Whether a name is an export of this app.
pub fn is_export_name(name: &str) -> bool {
    name.starts_with(EXPORT_PREFIX)
}

/// Export file name for a day stamp.
pub fn export_name(stamp: &str) -> String {
    format!("{EXPORT_PREFIX}{stamp}.zip")
}

/// Whether a file is too large for a plain zip entry.
pub fn entry_too_large(size: u64) -> bool {
    size >= ENTRY_MAX
}

/// Zip method for a payload: 0 stored, 8 deflated.
pub fn zip_method(size: u64) -> u8 {
    if size < STORE_UNDER { 0 } else { 8 }
}

/// Whether a data-folder path is kept by the export.
pub fn keeps_data_file(rel: &str) -> bool {
    let top = rel.split('/').next().unwrap_or(rel);
    if rel.contains('/') {
        return !is_excluded_data_dir(top);
    }
    !is_excluded_data_file(top) && !rel.ends_with(".tmp")
}

/// CRC-32 used by zip (reflected polynomial 0xedb88320).
pub fn crc32(bytes: &[u8], seed: u32) -> u32 {
    let mut crc = !seed;
    for byte in bytes {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = if crc & 1 != 0 { 0xedb8_8320 ^ (crc >> 1) } else { crc >> 1 };
        }
    }
    !crc
}

/// MS-DOS time field for a moment.
pub fn dos_time(hour: u16, minute: u16, second: u16) -> u16 {
    (hour << 11) | (minute << 5) | (second >> 1)
}

/// MS-DOS date field for a day.
pub fn dos_date(year: i32, month: i32, day: i32) -> u16 {
    (((year.max(1980) - 1980) << 9) | (month << 5) | day) as u16
}

/// channels.json with every Telegram token removed (redactChannels).
pub fn redact_channels(text: &str) -> String {
    let Ok(value) = serde_json::from_str::<Value>(text) else {
        return text.to_owned();
    };
    let Some(list) = value.as_array() else {
        return text.to_owned();
    };
    let redacted: Vec<Value> = list
        .iter()
        .map(|channel| {
            let mut out = channel.clone();
            if let Some(object) = out.as_object_mut() {
                object.remove("token");
            }
            out
        })
        .collect();
    serde_json::to_string_pretty(&Value::Array(redacted)).unwrap_or_else(|_| text.to_owned())
}

/// providers.json with every `env` value blanked (redactEnv).
pub fn redact_env(text: &str) -> String {
    let Ok(value) = serde_json::from_str::<Value>(text) else {
        return text.to_owned();
    };
    fn scrub(value: &Value) -> Value {
        match value {
            Value::Array(list) => Value::Array(list.iter().map(scrub).collect()),
            Value::Object(object) => {
                let mut out = serde_json::Map::new();
                for (key, entry) in object {
                    if key == "env" {
                        if let Some(env) = entry.as_object() {
                            let blanked = env.keys().map(|name| (name.clone(), Value::String(String::new()))).collect();
                            out.insert(key.clone(), Value::Object(blanked));
                            continue;
                        }
                    }
                    out.insert(key.clone(), scrub(entry));
                }
                Value::Object(out)
            }
            other => other.clone(),
        }
    }
    serde_json::to_string_pretty(&scrub(&value)).unwrap_or_else(|_| text.to_owned())
}

/// Length of a zip local header with a name.
pub fn local_header_len(name_len: usize) -> usize {
    30 + name_len
}

/// Length of a central-directory record.
pub fn central_dir_len(name_len: usize, extra_len: usize) -> usize {
    46 + name_len + extra_len
}

/// Whether an entry's offset needs the ZIP64 extra field.
pub fn needs_zip64(offset: u64) -> bool {
    offset >= ENTRY_MAX
}

/// Whether a stored file counts as an old export to replace.
pub fn is_old_export(name: &str, has_thread: bool) -> bool {
    is_export_name(name) && !has_thread
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(entries: usize, skipped: usize, size: u64) -> Vec<(&'static str, String)> {
    vec![
        ("entries", count_label(entries)),
        ("skipped", count_label(skipped)),
        ("size", format!("{size}")),
        ("files", count_label(EXCLUDED_DATA_FILES.len())),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exclusions() {
        assert_eq!(EXCLUDED_DATA_FILES.len(), 20);
        assert_eq!(EXCLUDED_DATA_DIRS.len(), 12);
        assert_eq!(EXCLUDED_BOT_DIRS.len(), 7);
        assert_eq!(EXPORT_PREFIX, "appubot-export-");
        assert_eq!(ENTRY_MAX, 0xffff_ffff);
        assert_eq!(STORE_UNDER, 64);
        assert!(is_excluded_data_file("vault.json"));
        assert!(!is_excluded_data_file("channels.json"));
        assert!(is_excluded_data_dir("logs"));
        assert!(!is_excluded_data_dir("files"));
        assert!(is_excluded_bot_dir("node_modules"));
        assert!(!is_excluded_bot_dir("skills"));
        assert!(is_export_name("appubot-export-2026.zip"));
        assert_eq!(export_name("2026-12-05"), "appubot-export-2026-12-05.zip");
        assert!(is_old_export("appubot-export-x.zip", false));
        assert!(!is_old_export("appubot-export-x.zip", true));
    }

    #[test]
    fn sizes_and_times() {
        assert!(entry_too_large(ENTRY_MAX));
        assert!(!entry_too_large(ENTRY_MAX - 1));
        assert_eq!(zip_method(10), 0);
        assert_eq!(zip_method(64), 8);
        assert!(keeps_data_file("channels.json"));
        assert!(!keeps_data_file("vault.json"));
        assert!(!keeps_data_file("agent-keys.json"));
        assert!(!keeps_data_file("logs/run.txt"));
        assert!(keeps_data_file("files/123/name.txt"));
        assert!(!keeps_data_file("scratch.tmp"));
        assert_eq!(dos_time(13, 45, 30), (13 << 11) | (45 << 5) | 15);
        assert_eq!(dos_date(2026, 12, 5), ((2026 - 1980) << 9) | (12 << 5) | 5);
        assert_eq!(dos_date(1970, 1, 1), 1 << 5 | 1);
        assert_eq!(local_header_len(10), 40);
        assert_eq!(central_dir_len(10, 0), 56);
        assert!(needs_zip64(ENTRY_MAX));
        assert!(!needs_zip64(ENTRY_MAX - 1));
    }

    #[test]
    fn crc_and_redaction() {
        assert_eq!(crc32(b"", 0), 0);
        assert_eq!(crc32(b"123456789", 0), 0xcbf4_3926);
        assert_eq!(crc32(b"", 0xffff_ffff), 0xffff_ffff);
        let channels = r#"[{"name":"tg","token":"secret","users":[1]}]"#;
        let redacted = redact_channels(channels);
        assert!(!redacted.contains("secret"));
        assert!(redacted.contains("\"name\": \"tg\""));
        let providers = r#"{"id":"a","env":{"KEY":"secret"},"nested":[{"env":{"B":"x"}}]}"#;
        let clean = redact_env(providers);
        assert!(!clean.contains("secret"));
        assert!(!clean.contains("\"B\": \"x\""));
        assert!(clean.contains("\"KEY\": \"\""));
        assert_eq!(redact_env("not json"), "not json");
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(3, 1, 100).len(), 4);
    }
}
