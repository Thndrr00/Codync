//! The open catalog: every program the document "Qué cabe dentro de Codync" puts in reach, area by
//! area, with its license, how it enters Codync, the document's own verdict and the commands it is
//! known by. The data is `catalog.toml`, next to this file; adding a tool is one `[[area.tool]]`
//! entry there and nothing else.
//!
//! The mode is the document's ("los tres modos, y su costo"), and it decides what Codync can do
//! with a tool: `binary` and `process` with commands are launched and read; `library` is linked into
//! the host; `engine` needs a port and its own runner; `url` is a service the user already runs. A
//! tool with no `commands` can't be run, whatever its mode.

use std::sync::LazyLock;

/// The catalog, embedded so a release carries it.
const DATA: &str = include_str!("catalog.toml");

/// How a tool enters Codync (the document's "modo").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// The host launches the program and reads its output: no port, no daemon.
    Binary,
    /// A crate linked into the host.
    Library,
    /// A process with a port, under its own runner.
    Engine,
    /// A program that stays resident, or one driven by its own window.
    Process,
    /// A service the user already runs, reached by URL.
    Url,
}

impl Mode {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Binary => "Binario",
            Self::Library => "Librería",
            Self::Engine => "Motor",
            Self::Process => "Proceso",
            Self::Url => "Solo URL",
        }
    }

    fn parse(text: &str) -> Self {
        match text {
            "binary" => Self::Binary,
            "library" => Self::Library,
            "engine" => Self::Engine,
            "process" => Self::Process,
            "url" => Self::Url,
            other => panic!("catalog.toml: unknown mode `{other}`"),
        }
    }
}

/// One program of the catalog.
#[derive(Clone, Debug)]
pub struct Tool {
    /// The stable name the host uses (`whisper-cpp`, `ripgrep`): what a bot passes to `run_tool`.
    pub id: String,
    pub name: String,
    pub license: String,
    pub mode: Mode,
    /// The document's verdict for this row, as it wrote it.
    pub stance: String,
    /// What it brings, in one line.
    pub note: String,
    /// The executable names to look for, in order. Empty: not a program the host can launch.
    pub commands: Vec<String>,
    /// The port an engine listens on, when the host can start it.
    pub port: Option<u16>,
    /// The arguments the host passes when it starts it.
    pub run: Vec<String>,
    /// Its health endpoint, when it has one.
    pub health: Option<String>,
}

impl Tool {
    /// Whether the host can launch it: it is a binary or a process, and its entry names a program.
    pub fn runnable(&self) -> bool {
        matches!(self.mode, Mode::Binary | Mode::Process) && !self.commands.is_empty()
    }

    /// Whether the host can look for it on this computer. An engine names its program too, so a listing can
    /// say it is installed even though starting it needs its own runner.
    pub fn detectable(&self) -> bool {
        !self.commands.is_empty()
    }

    /// Whether the host can start it: an engine that names a program and a port.
    pub fn startable(&self) -> bool {
        self.mode == Mode::Engine && !self.commands.is_empty() && self.port.is_some()
    }
}

/// One of the document's thirty areas.
#[derive(Clone, Debug)]
pub struct Area {
    pub id: String,
    pub number: u8,
    pub title: String,
    /// Why the area exists: what Codync does today and what this opens.
    pub note: String,
    pub tools: Vec<Tool>,
}

/// Every area, in the document's order.
pub fn areas() -> &'static [Area] {
    static AREAS: LazyLock<Vec<Area>> = LazyLock::new(|| parse(DATA));
    &AREAS
}

/// Every tool, in catalog order.
pub fn tools() -> impl Iterator<Item = &'static Tool> {
    areas().iter().flat_map(|area| area.tools.iter())
}

pub fn area(id: &str) -> Option<&'static Area> {
    areas().iter().find(|area| area.id == id)
}

/// A tool by its id, its display name or one of its commands (all case-insensitive).
pub fn find(name: &str) -> Option<&'static Tool> {
    let name = name.trim().to_ascii_lowercase();
    tools().find(|tool| {
        tool.id == name
            || tool.name.eq_ignore_ascii_case(&name)
            || tool.commands.iter().any(|command| command.eq_ignore_ascii_case(&name))
    })
}

/// The tool's place in [`PRIORITY`], counting from 1.
pub fn rank(id: &str) -> Option<usize> {
    PRIORITY.iter().position(|other| *other == id).map(|at| at + 1)
}

/// Which area holds a tool.
pub fn area_of(tool: &Tool) -> Option<&'static Area> {
    areas().iter().find(|area| area.tools.iter().any(|other| other.id == tool.id))
}

fn parse(text: &str) -> Vec<Area> {
    let document: toml_edit::DocumentMut = text.parse().expect("catalog.toml is valid TOML");
    let areas = document["area"].as_array_of_tables().expect("catalog.toml has an `[[area]]` table");
    areas
        .iter()
        .map(|table| Area {
            id: text_of(table, "id"),
            number: number_of(table, "number"),
            title: text_of(table, "title"),
            note: text_of(table, "note"),
            tools: table["tool"]
                .as_array_of_tables()
                .map_or_else(Vec::new, |tools| tools.iter().map(tool_of).collect()),
        })
        .collect()
}

fn tool_of(table: &toml_edit::Table) -> Tool {
    Tool {
        id: text_of(table, "id"),
        name: text_of(table, "name"),
        license: text_of(table, "license"),
        mode: Mode::parse(&text_of(table, "mode")),
        stance: text_of(table, "stance"),
        note: text_of(table, "note"),
        commands: table
            .get("commands")
            .and_then(toml_edit::Item::as_array)
            .into_iter()
            .flatten()
            .filter_map(|command| command.as_str().map(str::to_owned))
            .collect(),
        port: table.get("port").and_then(toml_edit::Item::as_integer).and_then(|port| u16::try_from(port).ok()),
        run: table
            .get("run")
            .and_then(toml_edit::Item::as_array)
            .into_iter()
            .flatten()
            .filter_map(|arg| arg.as_str().map(str::to_owned))
            .collect(),
        health: table.get("health").and_then(toml_edit::Item::as_str).map(str::to_owned),
    }
}

fn text_of(table: &toml_edit::Table, key: &str) -> String {
    table
        .get(key)
        .and_then(|value| value.as_str())
        .unwrap_or_else(|| panic!("catalog.toml: `{key}` is a string"))
        .to_owned()
}

fn number_of(table: &toml_edit::Table, key: &str) -> u8 {
    table
        .get(key)
        .and_then(toml_edit::Item::as_integer)
        .and_then(|number| u8::try_from(number).ok())
        .unwrap_or_else(|| panic!("catalog.toml: `{key}` is a small number"))
}

/// The document's "orden por valor y esfuerzo", expanded to one id per program and in its order.
/// Repeat mentions (gitleaks, osv-scanner) keep their first place.
pub const PRIORITY: &[&str] = &[
    "whisper-cpp",
    "piper",
    "pdfium",
    "docling",
    "tesseract",
    "ripgrep",
    "tantivy",
    "sqlite-vec",
    "searxng",
    "ffmpeg",
    "yt-dlp",
    "rembg",
    "llama-cpp",
    "apprise",
    "rclone",
    "restic",
    "ast-grep",
    "gitleaks",
    "trivy",
    "vaultwarden",
    "gitea",
    "jq",
    "miller",
    "csvkit",
    "repomix",
    "code2prompt",
    "mermaid-cli",
    "d2",
    "graphviz",
    "libmagic",
    "exiftool",
    "mat2",
    "ntfy-cli",
    "lighthouse",
    "axe-core",
    "pa11y",
    "fzf",
    "zoxide",
    "atuin",
    "bat",
    "osv-scanner",
    "clamav",
    "adb",
    "scrcpy",
    "frida",
    "promptfoo",
    "garak",
    "sqlite-utils",
    "litecli",
    "data-diff",
    "ssh-audit",
    "testssl",
    "visidata",
    "xlsx2csv",
    "fonttools",
    "glyphhanger",
    "localsend",
    "croc",
    "bats",
    "pytest",
    "schemathesis",
    "sox",
    "deepfilternet",
    "ccextractor",
    "syft",
    "cosign",
    "cargo-deny",
    "himalaya",
    "mbsync",
    "khal",
    "rustdesk",
    "tigervnc",
];
