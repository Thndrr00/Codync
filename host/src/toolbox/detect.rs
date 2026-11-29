//! Where a catalog tool is on this computer: a bundled `tools` folder first, then `PATH` and the
//! places a GUI-launched app misses. Each folder is listed once ([`Paths`]) and then hundreds of
//! commands are hash lookups, not a stat per candidate; the host never guesses further than this.

use super::catalog::Tool;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// A tool that is on this computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub path: PathBuf,
    /// The first line its `--version` (or `-version`) printed, shortened.
    pub version: Option<String>,
}

/// How long a version probe gets before it is killed: a `--version` that hangs is not a version.
const VERSION_TIMEOUT: Duration = Duration::from_secs(4);
/// Longest version line kept.
const MAX_VERSION: usize = 120;

/// Every folder a program may be in, with its files read once.
pub struct Paths {
    dirs: Vec<PathBuf>,
    /// Per folder: lowercased file name -> the name as it is on disk.
    files: Vec<HashMap<String, String>>,
}

impl Paths {
    /// Reads every folder. One `scan` builds this once and asks it for every tool.
    pub async fn build() -> Self {
        let dirs = search_dirs();
        let mut files = Vec::with_capacity(dirs.len());
        for dir in &dirs {
            files.push(index_of(dir).await);
        }
        Self { dirs, files }
    }

    /// Where `command` is: the first folder in priority order that has one of its names.
    pub fn find(&self, command: &str) -> Option<PathBuf> {
        if command.contains(['/', '\\']) {
            let path = Path::new(command);
            return path.is_file().then(|| path.to_path_buf());
        }
        let names: Vec<String> = names(command).iter().map(|name| name.to_lowercase()).collect();
        for (dir, files) in self.dirs.iter().zip(&self.files) {
            for name in &names {
                if let Some(actual) = files.get(name) {
                    return Some(dir.join(actual));
                }
            }
        }
        None
    }
}

/// The folder a build can ship tools in: `tools` next to the host, or the app's resources.
pub fn bundled_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("CODYNC_TOOLS") {
        return Some(PathBuf::from(dir));
    }
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    // macOS: `Codync.app/Contents/MacOS/codync-host` -> `Contents/Resources/tools`.
    let resources = dir.parent().map(|contents| contents.join("Resources").join("tools"));
    let beside = dir.join("tools");
    [beside, resources.unwrap_or_default()].into_iter().find(|path| path.is_dir())
}

/// The tool's program, from the first of its commands that exists.
pub async fn locate_tool(tool: &Tool) -> Option<PathBuf> {
    let paths = Paths::build().await;
    tool.commands.iter().find_map(|command| paths.find(command))
}

/// Finds the tool and asks its version. The version is what its own `--version` says; a program
/// that doesn't answer one is still found.
pub async fn probe(tool: &Tool) -> Option<Found> {
    let path = locate_tool(tool).await?;
    let version = version_of(&path).await;
    Some(Found { path, version })
}

/// Every place a program may live, most specific first.
fn search_dirs() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Some(bundled) = bundled_dir() {
        dirs.push(bundled);
    }
    if let Some(path) = std::env::var_os("PATH") {
        dirs.extend(std::env::split_paths(&path));
    }
    dirs.extend(platform_dirs());
    let mut seen = std::collections::HashSet::new();
    dirs.retain(|dir| !dir.as_os_str().is_empty() && seen.insert(dir.clone()));
    dirs
}

/// Places a GUI-launched app doesn't always get on `PATH`.
fn platform_dirs() -> Vec<PathBuf> {
    let home = dirs::home_dir().unwrap_or_default();
    let mut dirs = vec![home.join(".local").join("bin"), home.join(".cargo").join("bin")];
    #[cfg(windows)]
    {
        if let Some(local) = dirs::data_local_dir() {
            dirs.push(local.join("Microsoft").join("WinGet").join("Links"));
            dirs.push(local.join("Programs"));
            dirs.push(local.join("Programs").join("Python").join("Scripts"));
        }
        dirs.push(home.join("scoop").join("shims"));
        if let Some(data) = dirs::data_dir() {
            dirs.push(data.join("chocolatey").join("bin"));
        }
        for var in ["ProgramFiles", "ProgramFiles(x86)", "ProgramData"] {
            if let Some(dir) = std::env::var_os(var) {
                dirs.push(PathBuf::from(dir));
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        dirs.push(PathBuf::from("/opt/homebrew/bin"));
        dirs.push(PathBuf::from("/usr/local/bin"));
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        for dir in [
            "/usr/local/bin",
            "/snap/bin",
            // Nix and NixOS put a program's own name here, so a catalog command is found as is.
            "/nix/var/nix/profiles/default/bin",
            "/run/current-system/sw/bin",
            "/home/linuxbrew/.linuxbrew/bin",
        ] {
            dirs.push(PathBuf::from(dir));
        }
        dirs.push(home.join(".nix-profile").join("bin"));
        dirs.push(home.join(".linuxbrew").join("bin"));
        dirs.push(home.join(".guix-profile").join("bin"));
        dirs.push(home.join("bin"));
    }
    dirs
}

/// The files of one folder, by lowercased name. A folder that can't be read has none.
async fn index_of(dir: &Path) -> HashMap<String, String> {
    let mut files = HashMap::new();
    let Ok(mut entries) = tokio::fs::read_dir(dir).await else { return files };
    while let Ok(Some(entry)) = entries.next_entry().await {
        if !entry.file_type().await.is_ok_and(|kind| kind.is_file()) {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        files.insert(name.to_lowercase(), name);
    }
    files
}

/// The file names a command may be: itself, and on Windows each `PATHEXT`.
fn names(command: &str) -> Vec<String> {
    let mut names = vec![command.to_owned()];
    if cfg!(windows) && Path::new(command).extension().is_none() {
        let exts = std::env::var("PATHEXT").unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".into());
        for ext in exts.split(';').map(str::trim).filter(|ext| !ext.is_empty()) {
            names.push(format!("{command}{}", ext.to_lowercase()));
        }
    }
    names
}

/// What the program says its version is. `--version` first, then `-version`, then `version`, which
/// is what most Go tools answer.
pub async fn version_of(path: &Path) -> Option<String> {
    for flag in ["--version", "-version", "version"] {
        if let Some(line) = ask_version(path, flag).await {
            return Some(line);
        }
    }
    None
}

async fn ask_version(path: &Path, flag: &str) -> Option<String> {
    let mut command = tokio::process::Command::new(path);
    command
        .arg(flag)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true);
    #[cfg(windows)]
    {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let output = tokio::time::timeout(VERSION_TIMEOUT, command.output()).await.ok()?.ok()?;
    let text = if output.stdout.iter().any(u8::is_ascii_graphic) { &output.stdout } else { &output.stderr };
    let text = String::from_utf8_lossy(text);
    let line = text.lines().map(str::trim).find(|line| !line.is_empty())?;
    // A program that answers with a usage block, or with bytes that aren't text, isn't telling us a version.
    if line.len() > MAX_VERSION || line.to_ascii_lowercase().contains("usage") || line.chars().any(char::is_control) {
        return None;
    }
    Some(line.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_command_is_its_own_name_and_its_windows_extensions() {
        let names = names("ffmpeg");
        assert_eq!(names[0], "ffmpeg");
        if cfg!(windows) {
            let exe = |name: &str| Path::new(name).extension().is_some_and(|ext| ext.eq_ignore_ascii_case("exe"));
            assert!(names.iter().any(|name| exe(name)), "{names:?}");
        } else {
            assert_eq!(names.len(), 1);
        }
    }

    #[tokio::test]
    async fn a_program_that_is_not_there_is_not_found() {
        assert!(Paths::build().await.find("codync-this-program-does-not-exist-42").is_none());
    }

    #[tokio::test]
    async fn a_folder_is_read_once_and_its_files_found_by_name() {
        let dir = std::env::temp_dir().join(format!("codync-toolbox-{}", uuid::Uuid::new_v4()));
        tokio::fs::create_dir_all(&dir).await.expect("a folder in a test");
        tokio::fs::write(dir.join("Hello.Tool"), b"").await.expect("a file in a test");
        let files = index_of(&dir).await;
        let paths = Paths { dirs: vec![dir.clone()], files: vec![files] };
        assert_eq!(paths.find("hello.tool"), Some(dir.join("Hello.Tool")));
        tokio::fs::remove_dir_all(&dir).await.ok();
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    #[test]
    fn linux_also_looks_where_nix_linuxbrew_and_guix_put_programs() {
        let dirs = platform_dirs();
        assert!(dirs.contains(&PathBuf::from("/nix/var/nix/profiles/default/bin")));
        assert!(dirs.contains(&PathBuf::from("/run/current-system/sw/bin")));
        assert!(dirs.iter().any(|dir| dir.ends_with(".linuxbrew/bin")), "{dirs:?}");
        assert!(dirs.iter().any(|dir| dir.ends_with(".nix-profile/bin")), "{dirs:?}");
        assert!(dirs.iter().any(|dir| dir.ends_with(".guix-profile/bin")), "{dirs:?}");
    }

    #[tokio::test]
    async fn a_name_with_a_separator_is_a_path() {
        let dir = std::env::temp_dir().join(format!("codync-toolbox-{}", uuid::Uuid::new_v4()));
        tokio::fs::create_dir_all(&dir).await.expect("a folder in a test");
        let file = dir.join("hello");
        tokio::fs::write(&file, b"").await.expect("a file in a test");
        let paths = Paths { dirs: Vec::new(), files: Vec::new() };
        assert_eq!(paths.find(file.to_str().expect("a temp path")), Some(file.clone()));
        tokio::fs::remove_dir_all(&dir).await.ok();
    }
}
