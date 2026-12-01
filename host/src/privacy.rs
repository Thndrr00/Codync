//! The data map is product policy, owned by the host rather than copied into each client.
use serde_json::{Value, json};

pub fn data_map() -> Value {
    json!({"policyUrl": "https://codync.dev/privacy", "entries": [
        entry("work", "Bots, conversations and routines", "This computer's host database; phones cache conversations.",
            "Kept until removed; deleting an account does not erase the computer.",
            "Prompts go to the agent's provider. Paired-device traffic is end-to-end encrypted.",
            "https://codync.dev/docs/privacy#removing-your-data"),
        entry("memory", "Memory", "This computer's memory files and local version history.",
            "Current memory stays until forgotten; earlier file versions stay for 30 days.",
            "Relevant memory can be included in agent and voice-provider context.",
            "https://codync.dev/docs/memory"),
        entry("artifacts", "Artifacts and shared links", "This computer's artifact files and metadata; published copies in the cloud.",
            "Local files stay until removed; public links expire after the chosen 7, 30 or 90 days, or on revocation.",
            "Publishing makes the selected artifact readable through its public link.",
            "https://codync.dev/docs/artifacts"),
        entry("credentials", "Credentials and keys", "Encrypted vault on this computer; its key is in the system credential store.",
            "Kept until the credential or service is removed.",
            "Credentials go only to the service that uses them, never to the Codync relay.",
            "https://codync.dev/docs/privacy#what-stays-on-your-computer"),
        entry("audit", "Security activity", "This computer's audit log; no conversation content.",
            "At most 500 events for at most 90 days; clear it in Diagnostics on the computer.",
            "The security center shares safe event summaries with paired devices.",
            "https://codync.dev/docs/privacy#what-stays-on-your-computer"),
        entry("account", "Account and devices", "Clerk sign-in and the cloud's account, computer and device directory.",
            "Account deletion removes the cloud account and access grants; local work stays on computers.",
            "Email, device names, public keys, platforms, connection times and traffic sizes; not encrypted channel contents.",
            "https://codync.dev/docs/remote-access#deleting-your-account"),
        entry("backup", "Encrypted cloud backups", "This computer builds the account file; the Codync cloud keeps only its ciphertext.",
            "The newest 14 uploads are kept; the cloud removes backups older than 90 days or belonging to a closed account.",
            "Only ciphertext, its size, digest and time leave. This computer keeps the key, so the cloud can't read a backup.",
            "https://codync.dev/docs/privacy#the-relay"),
        entry("relay", "Offline messages and webhooks", "The configured relay.",
            "Encrypted offline messages wait up to 24 hours; public webhook deliveries wait up to 72 hours.",
            "Offline messages are encrypted. Public webhooks and enabled cloud assistant requests are readable by the relay.",
            "https://codync.dev/docs/privacy#the-relay"),
        entry("analytics", "Usage analytics", "Each device controls its own analytics; sent events go to PostHog in the US.",
            "Turning analytics off drops unsent events; contact Codync about deletion of sent data under the privacy policy.",
            "Feature counts, platform, version, model and sanitized errors; no prompts, file contents, paths or credentials.",
            "https://codync.dev/docs/privacy#usage-analytics"),
        entry("voice", "Voice and notifications", "Voice engine on the device or the chosen provider; transcripts in the host conversation.",
            "Transcripts follow the conversation; provider retention follows its policy. The push service does not store notifications.",
            "Cloud voice engines receive audio and context. Push carries encrypted previews and routing IDs; Live Activities carry status.",
            "https://codync.dev/docs/privacy#voice")
    ]})
}

fn entry(id: &str, title: &str, location: &str, retention: &str, egress: &str, manage_url: &str) -> Value {
    json!({"id": id, "title": title, "location": location, "retention": retention,
        "egress": egress, "manageUrl": manage_url})
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_category_explains_storage_retention_egress_and_management() {
        let map = data_map();
        let entries = map["entries"].as_array().unwrap();
        assert_eq!(entries.len(), 10);
        let mut ids = std::collections::HashSet::new();
        for entry in entries {
            assert!(ids.insert(entry["id"].as_str().unwrap()));
            for field in ["title", "location", "retention", "egress"] {
                assert!(!entry[field].as_str().unwrap().is_empty());
            }
            assert!(entry["manageUrl"].as_str().unwrap().starts_with("https://codync.dev/docs/"));
        }
    }
}
