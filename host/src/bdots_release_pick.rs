#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/MacUpdate.swift`: which GitHub release
//! is this Mac's, whether it is newer than the one running, and what to say about it — plus the rules
//! for when to look and when to keep quiet about a version somebody put off.
//!
//! `bdots_app_update` compares the app's own versions and `bdots_github` reads the pulse of a repo;
//! neither picks a release out of `GET /releases` nor decides when to announce it. Only
//! `botInsights` uses this.

use serde_json::{Value, json};

/// How often to look, once the person said yes (GitHub allows 60 unauthenticated calls an hour).
pub const CHECK_EVERY_MS: u64 = 6 * 3_600_000;

/// How long "Later" hides one version (a newer one shows at once).
pub const SNOOZE_MS: u64 = 24 * 3_600_000;

/// The asset the Mac build downloads.
pub const MAC_ASSET: &str = "Coucou.zip";

/// The most of a headline kept.
pub const HEADLINE_MAX: usize = 70;

/// The page size asked of `GET /releases`.
pub const RELEASES_PER_PAGE: u32 = 20;

/// The hosts the update may come from (the assets redirect to githubusercontent.com).
pub const ALLOWED_HOSTS: [&str; 3] = ["github.com", "api.github.com", ".githubusercontent.com"];

/// The parents an app may replace itself from (a build run from Xcode only points at the page).
pub const REPLACE_PARENTS: [&str; 2] = ["/Applications", "$HOME/Applications"];

/// The heading that starts a release's "What's new".
pub const WHATS_NEW: [&str; 1] = ["## what"];

/// The version a release's tag carries, when it is this Mac's (`v0.5.1` → `0.5.1`; `windows-v0.5.0`
/// and `linux-latest` are not).
pub fn mac_version(tag: &str) -> Option<String> {
    let rest = tag.strip_prefix('v')?;
    let parts: Vec<&str> = rest.split('.').collect();
    if !(2..=4).contains(&parts.len()) {
        return None;
    }
    if !parts.iter().all(|part| !part.is_empty() && part.chars().all(|ch| ch.is_ascii_digit())) {
        return None;
    }
    Some(rest.to_owned())
}

/// Numeric version comparison: 0.10.0 is newer than 0.9.3, and 0.5.1 newer than 0.5.
/// Reuses the app's own comparison once both sides have the same shape.
pub fn is_newer(candidate: &str, current: &str) -> bool {
    crate::bdots_app_update::compare_versions(candidate, current) > 0
}

/// The bold part of the first bullet under "## What's new", else the bullet's start, cut short.
pub fn headline(body: Option<&str>) -> Option<String> {
    let body = body?;
    let lines: Vec<&str> = body.lines().collect();
    let start = lines.iter().position(|line| {
        let lower = line.trim().to_lowercase();
        WHATS_NEW.iter().any(|heading| lower.starts_with(heading))
    })?;
    for line in lines.iter().skip(start + 1) {
        let trimmed = line.trim();
        if trimmed.starts_with("## ") {
            break;
        }
        let Some(item) = trimmed.strip_prefix("- ").or_else(|| trimmed.strip_prefix("* ")) else {
            continue;
        };
        if let Some(inner) = item.strip_prefix("**") {
            if let Some(end) = inner.find("**") {
                return Some(crate::bdots_agent_input::clip(&inner[..end], HEADLINE_MAX));
            }
        }
        let plain = item.replace("**", "").replace('*', "");
        let plain = plain.trim();
        if plain.is_empty() {
            continue;
        }
        return Some(crate::bdots_agent_input::clip(plain, HEADLINE_MAX));
    }
    None
}

/// The newest published Mac release in `GET /releases`: drafts and prereleases skipped, and a
/// release must carry the Mac asset and say it is this Mac's tag.
pub fn latest(releases: &[Value]) -> Option<Value> {
    let mut best: Option<(String, Value)> = None;
    for release in releases {
        if release["draft"].as_bool().unwrap_or(false) || release["prerelease"].as_bool().unwrap_or(false) {
            continue;
        }
        let Some(tag) = release["tag_name"].as_str() else {
            continue;
        };
        let Some(version) = mac_version(tag) else {
            continue;
        };
        let zip = release["assets"]
            .as_array()
            .and_then(|assets| assets.iter().find(|asset| asset["name"].as_str() == Some(MAC_ASSET)));
        let Some(zip) = zip else {
            continue;
        };
        let asset_url = zip["browser_download_url"].as_str().unwrap_or("");
        let page_url = release["html_url"].as_str().unwrap_or("");
        if asset_url.is_empty() || page_url.is_empty() {
            continue;
        }
        let row = json!({
            "version": version,
            "tag": tag,
            "zipURL": asset_url,
            "pageURL": page_url,
            "size": zip["size"].as_u64().unwrap_or(0),
            "headline": headline(release["body"].as_str()),
        });
        let better = best.as_ref().is_none_or(|(seen, _)| is_newer(&version, seen));
        if better {
            best = Some((version, row));
        }
    }
    best.map(|(_, row)| row)
}

/// Only GitHub serves the update.
pub fn allowed_host(host: Option<&str>) -> bool {
    let Some(host) = host.map(|text| text.to_lowercase()) else {
        return false;
    };
    ALLOWED_HOSTS.iter().any(|allowed| {
        if let Some(suffix) = allowed.strip_prefix('.') {
            host.ends_with(&format!(".{suffix}"))
        } else {
            host == *allowed
        }
    })
}

/// Whether the app may replace itself where it is (a build run from Xcode only points at the page).
pub fn can_replace(bundle_path: &str, home: &str) -> bool {
    let Some(parent) = bundle_path.rsplit_once('/').map(|(parent, _)| parent) else {
        return false;
    };
    if !bundle_path.ends_with(".app") {
        return false;
    }
    parent == "/Applications" || parent == format!("{home}/Applications")
}

/// Whether it is time to look again (never looked, the interval passed, or the clock went back).
pub fn should_check(last: Option<u64>, now: u64) -> bool {
    let Some(last) = last else {
        return true;
    };
    now.saturating_sub(last) >= CHECK_EVERY_MS || now < last
}

/// Whether an announcement is due: newer than what runs, and not put off a moment ago.
pub fn should_announce(release: Option<&Value>, current: &str, snoozed: Option<&Value>, now: u64) -> bool {
    let Some(release) = release else {
        return false;
    };
    let Some(version) = release["version"].as_str() else {
        return false;
    };
    if !is_newer(version, current) {
        return false;
    }
    if let Some(snoozed) = snoozed {
        let same = snoozed["version"].as_str() == Some(version);
        let at = snoozed["at"].as_u64().unwrap_or(0);
        if same && now >= at && now.saturating_sub(at) < SNOOZE_MS {
            return false;
        }
    }
    true
}

/// Whether the hint shows, once the person said yes to looking.
pub fn shows_hint(
    release: Option<&Value>,
    current: &str,
    consent: Option<bool>,
    snoozed: Option<&Value>,
    now: u64,
) -> bool {
    consent == Some(true) && should_announce(release, current, snoozed, now)
}

/// Whether the app in the zip is the one announced: the right bundle id and the release's version.
pub fn matches(info_plist: &Value, bundle_id: &str, version: &str) -> bool {
    info_plist["CFBundleIdentifier"].as_str() == Some(bundle_id)
        && info_plist["CFBundleShortVersionString"].as_str() == Some(version)
}

/// The line a card shows: the version waiting, or that none is.
pub fn update_line(release: Option<&Value>, current: &str) -> String {
    match release.and_then(|release| release["version"].as_str()) {
        Some(version) if is_newer(version, current) => match release.and_then(|release| release["headline"].as_str()) {
            Some(headline) => format!("{version}: {headline}"),
            None => format!("{version} is out"),
        },
        _ => "Up to date".to_owned(),
    }
}

/// Summary rows for the card.
pub fn summary(current: &str, releases: usize, newer: bool) -> Vec<(&'static str, String)> {
    vec![
        ("current", current.to_owned()),
        ("releases", crate::bdots_desk::compact_count(releases as u64)),
        ("newer", if newer { "yes" } else { "no" }.to_owned()),
        ("every", format!("{} h", CHECK_EVERY_MS / 3_600_000)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(tag: &str, prerelease: bool, draft: bool, asset: bool) -> Value {
        json!({
            "tag_name": tag,
            "draft": draft,
            "prerelease": prerelease,
            "html_url": format!("https://github.com/x/y/releases/tag/{tag}"),
            "body": "## What's new\n\n- **Faster sync** and other things\n- another",
            "assets": if asset { json!([{ "name": MAC_ASSET, "size": 1000, "browser_download_url": "https://github.com/x/y.zip" }]) } else { json!([]) },
        })
    }

    #[test]
    fn constants() {
        assert_eq!(CHECK_EVERY_MS, 21_600_000);
        assert_eq!(SNOOZE_MS, 86_400_000);
        assert_eq!(MAC_ASSET, "Coucou.zip");
        assert_eq!(HEADLINE_MAX, 70);
        assert_eq!(ALLOWED_HOSTS.len(), 3);
        assert_eq!(RELEASES_PER_PAGE, 20);
    }

    #[test]
    fn versions_from_tags() {
        assert_eq!(mac_version("v0.5.1"), Some("0.5.1".to_owned()));
        assert_eq!(mac_version("v1.0"), Some("1.0".to_owned()));
        assert_eq!(mac_version("v1.2.3.4"), Some("1.2.3.4".to_owned()));
        assert_eq!(mac_version("v1.2.3.4.5"), None);
        assert_eq!(mac_version("windows-v0.5.0"), None);
        assert_eq!(mac_version("linux-latest"), None);
        assert_eq!(mac_version("android-v0.2.0"), None);
        assert_eq!(mac_version("v1..2"), None);
        assert_eq!(mac_version("v"), None);
        assert_eq!(mac_version("1.0.0"), None);
    }

    #[test]
    fn newer_versions() {
        assert!(is_newer("0.10.0", "0.9.3"));
        assert!(is_newer("0.5.1", "0.5"));
        assert!(!is_newer("0.5", "0.5.1"));
        assert!(!is_newer("1.0.0", "1.0.0"));
    }

    #[test]
    fn headlines() {
        assert_eq!(headline(Some("## What's new\n\n- **Faster sync** and more")), Some("Faster sync".to_owned()));
        assert_eq!(headline(Some("## What's new\n- plain item")), Some("plain item".to_owned()));
        assert_eq!(headline(Some("## What's new\n* starred item")), Some("starred item".to_owned()));
        assert_eq!(headline(Some("## What's new\n\n## Other\n- nope")), None);
        assert_eq!(headline(Some("nothing here")), None);
        assert_eq!(headline(None), None);
        let long = format!("## What's new\n- {}", "x".repeat(200));
        assert!(headline(Some(&long)).unwrap().chars().count() <= HEADLINE_MAX);
        // a bullet of only asterisks is skipped
        assert_eq!(headline(Some("## What's new\n- **\n- real")), Some("real".to_owned()));
    }

    #[test]
    fn newest_release() {
        let list = vec![
            release("v0.5.0", false, false, true),
            release("v0.5.1", false, false, true),
            release("v0.4.0", false, false, true),
        ];
        let best = latest(&list).unwrap();
        assert_eq!(best["version"], "0.5.1");
        assert_eq!(best["size"], 1000);
        assert_eq!(best["headline"], "Faster sync");
        assert!(latest(&[]).is_none());
        // a prerelease or a draft is not "the newest"
        assert_eq!(
            latest(&[release("v0.5.0", false, false, true), release("v0.6.0", true, false, true)]).unwrap()["version"],
            "0.5.0"
        );
        assert_eq!(
            latest(&[release("v0.5.0", false, false, true), release("v0.6.0", false, true, true)]).unwrap()["version"],
            "0.5.0"
        );
        // one without the Mac asset is skipped
        assert!(latest(&[release("v0.5.0", false, false, false)]).is_none());
        // a Windows tag is not this Mac's
        assert!(latest(&[release("windows-v0.9.0", false, false, true)]).is_none());
    }

    #[test]
    fn hosts() {
        assert!(allowed_host(Some("github.com")));
        assert!(allowed_host(Some("api.github.com")));
        assert!(allowed_host(Some("objects.githubusercontent.com")));
        assert!(allowed_host(Some("GitHub.com")));
        assert!(!allowed_host(Some("evil.example.com")));
        assert!(!allowed_host(Some("notgithub.com")));
        assert!(!allowed_host(None));
    }

    #[test]
    fn replacing() {
        assert!(can_replace("/Applications/Coucou.app", "/Users/ana"));
        assert!(can_replace("/Users/ana/Applications/Coucou.app", "/Users/ana"));
        assert!(!can_replace("/Users/ana/Downloads/Coucou.app", "/Users/ana"));
        assert!(!can_replace("/Applications/Coucou", "/Users/ana"));
        assert!(!can_replace("Coucou.app", "/Users/ana"));
    }

    #[test]
    fn when_to_look() {
        assert!(should_check(None, 0));
        assert!(should_check(Some(0), CHECK_EVERY_MS));
        assert!(!should_check(Some(CHECK_EVERY_MS), CHECK_EVERY_MS + 1));
        // the clock went back
        assert!(should_check(Some(10_000), 5_000));
    }

    #[test]
    fn announcing_and_hints() {
        let release = release("v0.5.1", false, false, true);
        let best = latest(&[release.clone()]).unwrap();
        assert!(should_announce(Some(&best), "0.5.0", None, 0));
        assert!(!should_announce(Some(&best), "0.5.1", None, 0));
        assert!(!should_announce(None, "0.5.0", None, 0));
        let snoozed = json!({"version": "0.5.1", "at": 1_000});
        assert!(!should_announce(Some(&best), "0.5.0", Some(&snoozed), 2_000));
        assert!(should_announce(Some(&best), "0.5.0", Some(&snoozed), 1_000 + SNOOZE_MS));
        // another version's snooze doesn't hide this one
        let other = json!({"version": "0.9.9", "at": 1_000});
        assert!(should_announce(Some(&best), "0.5.0", Some(&other), 2_000));

        assert!(!shows_hint(Some(&best), "0.5.0", None, None, 0));
        assert!(!shows_hint(Some(&best), "0.5.0", Some(false), None, 0));
        assert!(shows_hint(Some(&best), "0.5.0", Some(true), None, 0));
        assert!(!shows_hint(None, "0.5.0", Some(true), None, 0));
    }

    #[test]
    fn matching_the_zip() {
        let plist = json!({"CFBundleIdentifier": "fr.x.y", "CFBundleShortVersionString": "0.5.1"});
        assert!(matches(&plist, "fr.x.y", "0.5.1"));
        assert!(!matches(&plist, "fr.x.y", "0.5.0"));
        assert!(!matches(&plist, "fr.other", "0.5.1"));
        assert!(!matches(&json!({}), "fr.x.y", "0.5.1"));
    }

    #[test]
    fn words() {
        let best = latest(&[release("v0.5.1", false, false, true)]).unwrap();
        assert_eq!(update_line(Some(&best), "0.5.0"), "0.5.1: Faster sync");
        assert_eq!(update_line(Some(&best), "0.5.1"), "Up to date");
        assert_eq!(update_line(None, "0.5.0"), "Up to date");
        let plain = json!({"version": "1.0.0"});
        assert_eq!(update_line(Some(&plain), "0.9.0"), "1.0.0 is out");
        assert_eq!(summary("0.5.0", 3, true).len(), 4);
        assert_eq!(summary("0.5.0", 3, false)[2].1, "no");
    }
}
