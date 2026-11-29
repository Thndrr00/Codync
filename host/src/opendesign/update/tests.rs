//! The updater's rules without a network: which release a channel and a pin pick, which asset it
//! downloads, the checksum it insists on, the archive it accepts and the build it refuses when the
//! smoke test doesn't pass.

use super::*;
use crate::store::Store;

const HASH: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

fn release_json(tag: &str, prerelease: bool, draft: bool, assets: &[(&str, &str)]) -> Value {
    json!({
        "tag_name": tag,
        "draft": draft,
        "prerelease": prerelease,
        "body": format!("Notes for {tag}."),
        "assets": assets
            .iter()
            .map(|(name, url)| json!({"name": name, "browser_download_url": url, "size": 1024}))
            .collect::<Vec<_>>(),
    })
}

fn releases(list: Vec<Value>) -> Vec<Release> {
    releases_of(&Value::Array(list))
}

/// An asset name cut for this computer, and one cut for another one.
fn host_asset() -> String {
    let [os, arch] = platform_tokens();
    format!("opendesign-daemon-{}-{}.tar.gz", os[0], arch[0])
}

fn other_asset() -> String {
    let [os, _] = platform_tokens();
    let other = if os.contains(&"linux") { "macos" } else { "linux" };
    format!("opendesign-daemon-{other}-arm64.tar.gz")
}

fn policy(channel: Channel, pin: Option<&str>) -> Policy {
    Policy { channel, minor_pin: pin.map(str::to_owned), auto: true }
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("opendesign-{name}-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("a folder");
    dir
}

fn temp_store() -> Store {
    let dir = temp_dir("update-store");
    Store::open(&dir.join("codync.db")).expect("a store")
}

#[test]
fn the_stable_channel_never_takes_a_pre_release() {
    let list = releases(vec![
        release_json("v0.12.0", false, false, &[]),
        release_json("v0.13.0", false, false, &[]),
        release_json("v0.14.0-rc.1", true, false, &[]),
        release_json("v0.15.0", false, true, &[]),
        release_json("nightly", false, false, &[]),
    ]);
    assert_eq!(pick_release(&list, &policy(Channel::Stable, None)).expect("a release").version, "0.13.0");
    assert_eq!(pick_release(&list, &policy(Channel::Prerelease, None)).expect("a release").version, "0.14.0-rc.1");
    assert_eq!(list.len(), 3, "a draft and a tag that isn't a version are left out");
}

#[test]
fn a_pre_release_tag_counts_even_when_github_does_not_say_so() {
    let list = releases(vec![release_json("v0.14.0-beta.2", false, false, &[])]);
    assert!(list[0].prerelease);
    assert!(pick_release(&list, &policy(Channel::Stable, None)).is_none());
}

#[test]
fn a_minor_pin_holds_the_update_to_its_minor() {
    let list = releases(vec![
        release_json("v0.12.0", false, false, &[]),
        release_json("v0.12.5", false, false, &[]),
        release_json("v0.13.0", false, false, &[]),
    ]);
    assert_eq!(pick_release(&list, &policy(Channel::Stable, Some("0.12"))).expect("a release").version, "0.12.5");
    assert_eq!(pick_release(&list, &policy(Channel::Stable, Some("0.13"))).expect("a release").version, "0.13.0");
    assert!(pick_release(&list, &policy(Channel::Stable, Some("0.11"))).is_none());
    assert!(pinned(Some("0.13"), "0.13.4"));
    assert!(!pinned(Some("0.13"), "0.14.0"));
    assert!(pinned(None, "1.0.0"));
}

#[test]
fn a_pin_is_a_major_and_minor_version() {
    assert_eq!(parse_pin("0.13").expect("a pin"), "0.13");
    assert_eq!(parse_pin(" v0.13.2 ").expect("a pin"), "0.13");
    for bad in ["", "0", "v", "0.x", "0.13.x", "-1.2"] {
        assert!(parse_pin(bad).is_err(), "accepted {bad}");
    }
}

#[test]
fn a_saved_policy_survives_a_restart() {
    let store = temp_store();
    assert_eq!(load_policy(&store), Policy::default());
    let saved = Policy { channel: Channel::Prerelease, minor_pin: Some("0.14".to_owned()), auto: false };
    save_policy(&store, &saved).expect("saved");
    assert_eq!(load_policy(&store), saved);
    // A value that isn't a policy falls back to the defaults instead of failing a start.
    store.kv_set(KV_POLICY, "{not json").expect("written");
    assert_eq!(load_policy(&store), Policy::default());
}

#[test]
fn the_release_downloads_the_archive_cut_for_this_computer() {
    let host = host_asset();
    let other = other_asset();
    let list = releases(vec![release_json(
        "v0.13.0",
        false,
        false,
        &[
            ("checksums.txt", "https://example.com/checksums.txt"),
            (&other, &format!("https://example.com/{other}")),
            (&host, &format!("https://example.com/{host}")),
            ("notes.pdf", "https://example.com/notes.pdf"),
        ],
    )]);
    let release = &list[0];
    assert_eq!(asset_for(release).expect("an archive").name, host);
    assert_eq!(checksum_asset(release).expect("checksums").name, "checksums.txt");
    assert!(is_daemon_asset("od-windows-x64.zip"));
    assert!(!is_daemon_asset("notes.pdf"), "only an archive is a daemon");
}

#[test]
fn a_desktop_installer_is_reported_for_a_manual_install() {
    let [os, arch] = platform_tokens();
    let extension = if cfg!(windows) {
        "exe"
    } else if cfg!(target_os = "macos") {
        "dmg"
    } else {
        "AppImage"
    };
    let installer = format!("open-design-0.27.2-{}-{}.{extension}", os[0], arch[0]);
    let list = releases(vec![release_json(
        "v0.27.2",
        false,
        false,
        &[(&installer, &format!("https://example.com/{installer}"))],
    )]);
    let release = &list[0];
    assert!(asset_for(release).is_none(), "0.27 has no daemon archive");
    assert_eq!(installer_for(release).expect("an installer").name, installer);
    assert!(is_installer_asset(&installer));
    let error = plan(release, Some(HASH)).expect_err("an installer isn't unpacked").to_string();
    assert!(error.contains("desktop installer"), "{error}");
}

#[test]
fn a_checksum_line_is_read_for_its_asset() {
    let text = format!(
        "{HASH}  opendesign-daemon-linux-x64.tar.gz\n{}\nSHA256 (opendesign-daemon-macos-arm64.tar.gz) = {}\n",
        "f".repeat(64),
        "e".repeat(64)
    );
    let bsd = "e".repeat(64);
    assert_eq!(checksum_for(&text, "opendesign-daemon-linux-x64.tar.gz").as_deref(), Some(HASH), "the plain form");
    assert_eq!(
        checksum_for(&text, "opendesign-daemon-macos-arm64.tar.gz").as_deref(),
        Some(bsd.as_str()),
        "the BSD form"
    );
    assert_eq!(checksum_for(&text, "opendesign-daemon-windows-x64.zip"), None);
    assert_eq!(checksum_for("not a checksum file", "x"), None);
}

#[test]
fn a_release_without_a_checksum_is_refused() {
    let host = host_asset();
    let list =
        releases(vec![release_json("v0.13.0", false, false, &[(&host, &format!("https://example.com/{host}"))])]);
    let release = &list[0];
    let refused = plan(release, None).expect_err("no checksum, no install").to_string();
    assert!(refused.contains("no checksum"), "{refused}");
    assert!(refused.ends_with('.'), "one sentence: {refused}");
    // A checksum file without this asset's line is the same refusal.
    assert!(plan(release, Some(&format!("{HASH}  another.tar.gz"))).is_err());
    // With its line, the plan names the archive and its digest.
    let ready = plan(release, Some(&format!("{HASH}  {host}"))).expect("a plan");
    assert_eq!(ready.version, "0.13.0");
    assert_eq!(ready.checksum, HASH);
}

#[test]
fn a_download_must_match_its_checksum() {
    let bytes = b"the daemon archive";
    let asset = Asset { name: "opendesign-daemon.tar.gz".into(), url: "https://example.com/x".into(), size: 1 };
    let good = Plan { version: "0.13.0".into(), asset: asset.clone(), checksum: sha256(bytes) };
    assert!(verify(bytes, &good).is_ok());
    let wrong = Plan { version: "0.13.0".into(), asset, checksum: "0".repeat(64) };
    let refused = verify(bytes, &wrong).expect_err("a changed download").to_string();
    assert!(refused.contains("checksum"), "{refused}");
}

#[test]
fn a_version_comes_from_a_tag_and_never_leaves_the_versions_folder() {
    assert_eq!(normalize_version("v0.13.0").as_deref(), Some("0.13.0"));
    assert_eq!(normalize_version("0.13").as_deref(), Some("0.13.0"));
    assert_eq!(normalize_version("nightly"), None);
    let root = temp_dir("versions");
    assert!(version_dir(&root, "0.13.0").is_ok());
    assert!(version_dir(&root, "../escape").is_err());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn an_archive_is_unpacked_below_its_folder_and_never_outside_it() {
    let escape = format!("escape-{}.txt", uuid::Uuid::new_v4());
    let mut buffer = Vec::new();
    {
        let mut writer = zip::ZipWriter::new(std::io::Cursor::new(&mut buffer));
        let entries = [
            ("opendesign/dist/cli.js".to_owned(), "console.log('serve')".to_owned(), 0o100644),
            ("opendesign/package.json".to_owned(), json!({"version": "0.13.0"}).to_string(), 0o100644),
            (format!("../{escape}"), "outside".to_owned(), 0o100644),
            ("/absolute.txt".to_owned(), "outside".to_owned(), 0o100644),
            // A link is never unpacked, whatever it points at.
            ("opendesign/link".to_owned(), "/etc/passwd".to_owned(), 0o120777),
        ];
        for (name, body, mode) in entries {
            // `unix_permissions` keeps only the low 9 bits; a symlink needs the file-type bits in
            // the external attributes instead.
            let options = if mode & 0o170_000 == 0o120_000 {
                zip::write::SimpleFileOptions::default()
                    .system(zip::System::Unix)
                    .unix_permissions(0o777)
                    .external_attributes(mode << 16)
            } else {
                zip::write::SimpleFileOptions::default().unix_permissions(mode)
            };
            writer.start_file(name, options).expect("entry");
            std::io::Write::write_all(&mut writer, body.as_bytes()).expect("body");
        }
        writer.finish().expect("zip");
    }
    let dest = temp_dir("unpacked");
    unpack(&buffer, "opendesign-daemon-linux-x64.zip", &dest).expect("unpacked");
    assert!(dest.join("dist").join("cli.js").is_file(), "the wrapper folder is dropped");
    assert_eq!(package_version(&dest).as_deref(), Some("0.13.0"));
    let outside = dest.parent().expect("a parent").join(&escape);
    assert!(!outside.exists(), "a path that leaves the archive never lands");
    assert!(!dest.join("absolute.txt").exists());
    assert!(!dest.join("link").exists(), "a link never lands");
    let _ = std::fs::remove_dir_all(dest);

    // A gzipped tar with a link is unpacked by the same rules.
    let gz = {
        let mut out = Vec::new();
        {
            let encoder = flate2::write::GzEncoder::new(&mut out, flate2::Compression::fast());
            let mut builder = tar::Builder::new(encoder);
            for (name, body) in [
                ("opendesign/dist/cli.js", "console.log('serve')"),
                ("opendesign/package.json", "{\"version\":\"0.13.0\"}"),
            ] {
                let mut header = tar::Header::new_gnu();
                header.set_size(body.len() as u64);
                header.set_mode(0o644);
                header.set_cksum();
                builder.append_data(&mut header, name, body.as_bytes()).expect("entry");
            }
            let mut header = tar::Header::new_gnu();
            header.set_entry_type(tar::EntryType::Symlink);
            header.set_size(0);
            header.set_mode(0o777);
            builder.append_link(&mut header, "opendesign/link", "passwd").expect("link");
            builder.into_inner().expect("tar").finish().expect("gzip");
        }
        out
    };
    let dest = temp_dir("untarred");
    unpack(&gz, "opendesign-daemon-linux-x64.tar.gz", &dest).expect("unpacked");
    assert!(dest.join("dist").join("cli.js").is_file());
    assert!(!dest.join("link").exists());
    let _ = std::fs::remove_dir_all(dest);
}

#[test]
fn an_archive_path_that_escapes_is_never_written() {
    for bad in ["../x", "/etc/passwd", "C:/Windows/x", "a/../../b", ".", ".."] {
        assert_eq!(safe_path(bad), None, "accepted {bad}");
    }
    assert_eq!(safe_path("dist/cli.js").as_deref(), Some("dist/cli.js"));
    assert_eq!(safe_path(r"dist\cli.js").as_deref(), Some("dist/cli.js"));
    assert_eq!(safe_path("dist//cli.js").as_deref(), Some("dist/cli.js"));
}

#[test]
fn automatic_updates_stop_at_a_major_and_at_the_pin() {
    assert!(patch_or_minor("0.13.0", "0.13.4", None), "a patch");
    assert!(patch_or_minor("0.13.0", "0.14.0", None), "a minor");
    assert!(!patch_or_minor("0.13.0", "1.0.0", None), "never a major");
    assert!(!patch_or_minor("0.13.4", "0.13.4", None), "already current");
    assert!(!patch_or_minor("0.13.0", "0.14.0", Some("0.13")), "outside the pin");
    assert!(patch_or_minor("0.13.0", "0.13.9", Some("0.13")));
}

#[test]
fn the_view_says_when_a_newer_release_is_available() {
    let updater = Updater { latest: Some("0.14.0".to_owned()), ..Updater::default() };
    let view = updater.view(Some("0.13.0"));
    assert_eq!(view["available"], true);
    assert_eq!(view["channel"], "stable");
    assert_eq!(view["auto"], true);
    assert_eq!(view["installed"], "0.13.0");
    assert_eq!(view["latest"], "0.14.0");
    assert_eq!(updater.view(Some("0.14.0"))["available"], false);
    assert_eq!(updater.view(None)["available"], false, "an unknown install offers nothing");
}

#[tokio::test]
async fn a_build_that_fails_its_smoke_test_is_never_installed() {
    let install = temp_dir("smoke");
    std::fs::create_dir_all(install.join("dist")).expect("a build");
    std::fs::write(install.join("dist").join("cli.js"), "").expect("an entry");
    std::fs::write(install.join("package.json"), json!({"version": "0.12.0"}).to_string()).expect("a version");
    let refused = smoke(&install, "0.13.0", "vault-token").await.expect_err("another version").to_string();
    assert!(refused.contains("0.12.0"), "{refused}");
    assert!(refused.ends_with('.'), "one sentence: {refused}");
    // A folder that isn't a build fails before Node.js is asked for anything.
    let empty = temp_dir("smoke-empty");
    assert!(smoke(&empty, "0.13.0", "vault-token").await.is_err());
    let _ = std::fs::remove_dir_all(install);
    let _ = std::fs::remove_dir_all(empty);
}
