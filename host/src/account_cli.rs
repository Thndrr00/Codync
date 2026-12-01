//! `codync-host account`: export, preview and import one portable account file from a terminal
//! (proposal 38). It talks to the running host over its loopback API, like `devices` and `access`.
use crate::service::DEFAULT_PORT;
use anyhow::{Context, Result, bail};
use clap::{Subcommand, ValueEnum};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::time::Duration;

#[derive(clap::Args)]
pub struct Args {
    #[arg(long, global = true, default_value_t = DEFAULT_PORT)]
    pub port: u16,
    #[command(subcommand)]
    action: Action,
}

#[derive(Subcommand)]
enum Action {
    /// Write this computer's whole account to a file.
    Export {
        file: PathBuf,
        /// Write over an existing file.
        #[arg(long)]
        force: bool,
    },
    /// Show what importing a file would do, without changing anything.
    Preview {
        file: PathBuf,
        #[arg(long, default_value = "skip")]
        resolution: Resolution,
        /// Comma-separated: bots,routines,memory,artifacts,settings (default: all).
        #[arg(long)]
        sections: Option<String>,
    },
    /// Import a file after showing the same preview.
    Import {
        file: PathBuf,
        #[arg(long, default_value = "skip")]
        resolution: Resolution,
        #[arg(long)]
        sections: Option<String>,
        /// The folder new bots work in (required only when the file has a bot this computer lacks).
        #[arg(long)]
        cwd: Option<String>,
        /// Import without waiting for a person to read the preview.
        #[arg(long)]
        yes: bool,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum Resolution {
    Skip,
    #[value(name = "keep-both", alias = "keepBoth")]
    KeepBoth,
}

impl Resolution {
    fn as_str(self) -> &'static str {
        match self {
            Self::Skip => "skip",
            Self::KeepBoth => "keepBoth",
        }
    }
}

const SECTIONS: [&str; 5] = ["bots", "routines", "memory", "artifacts", "settings"];

pub async fn run(args: Args) -> Result<()> {
    match args.action {
        Action::Export { file, force } => export(args.port, &file, force).await,
        Action::Preview { file, resolution, sections } => {
            let preview = preview(args.port, &file, resolution, sections.as_deref(), None).await?;
            print_preview(&preview);
            Ok(())
        }
        Action::Import { file, resolution, sections, cwd, yes } => {
            let preview = preview(args.port, &file, resolution, sections.as_deref(), cwd.as_deref()).await?;
            print_preview(&preview);
            if !yes {
                println!("\nNothing was imported. Run again with --yes after checking the preview.");
                return Ok(());
            }
            import(args.port, &file, resolution, sections.as_deref(), cwd.as_deref()).await
        }
    }
}

async fn export(port: u16, file: &std::path::Path, force: bool) -> Result<()> {
    if file.exists() && !force {
        bail!("{} already exists; pass --force to write over it", file.display());
    }
    let archive = crate::local_call_for(port, "exportAccount", json!({}), Duration::from_secs(120)).await?;
    if let Some(parent) = file.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
    }
    std::fs::write(file, serde_json::to_string_pretty(&archive)?)
        .with_context(|| format!("writing {}", file.display()))?;
    println!(
        "Exported {} bots, {} routines, {} memory notes and {} artifacts to {}",
        count(&archive, "bots"),
        count(&archive, "routines"),
        count(&archive, "memory"),
        count(&archive, "artifacts"),
        file.display()
    );
    Ok(())
}

async fn preview(
    port: u16,
    file: &std::path::Path,
    resolution: Resolution,
    sections: Option<&str>,
    cwd: Option<&str>,
) -> Result<Value> {
    let archive = read(file)?;
    let mut body = json!({"archive": archive, "resolution": resolution.as_str()});
    if let Some(sections) = parse_sections(sections)? {
        body["sections"] = serde_json::to_value(sections)?;
    }
    if let Some(cwd) = cwd.filter(|cwd| !cwd.trim().is_empty()) {
        body["cwd"] = cwd.trim().into();
    }
    crate::local_call_for(port, "previewAccountImport", body, Duration::from_secs(120)).await
}

async fn import(
    port: u16,
    file: &std::path::Path,
    resolution: Resolution,
    sections: Option<&str>,
    cwd: Option<&str>,
) -> Result<()> {
    let mut body = json!({"archive": read(file)?, "resolution": resolution.as_str()});
    if let Some(sections) = parse_sections(sections)? {
        body["sections"] = serde_json::to_value(sections)?;
    }
    if let Some(cwd) = cwd.filter(|cwd| !cwd.trim().is_empty()) {
        body["cwd"] = cwd.trim().into();
    }
    let report = crate::local_call_for(port, "importAccount", body, Duration::from_secs(120)).await?;
    for section in report["sections"].as_array().into_iter().flatten() {
        println!(
            "{}: {} imported, {} skipped",
            section["section"].as_str().unwrap_or_default(),
            section["imported"].as_u64().unwrap_or(0),
            section["skipped"].as_u64().unwrap_or(0)
        );
    }
    let failed = report["failed"].as_array().map_or(0, Vec::len);
    for failure in report["failed"].as_array().into_iter().flatten() {
        println!(
            "{}: {}",
            failure["title"].as_str().unwrap_or_default(),
            failure["error"].as_str().unwrap_or_default()
        );
    }
    if failed > 0 {
        bail!("{failed} item(s) couldn't be imported; everything else was");
    }
    Ok(())
}

fn read(file: &std::path::Path) -> Result<Value> {
    let text = std::fs::read_to_string(file).with_context(|| format!("reading {}", file.display()))?;
    serde_json::from_str(&text).with_context(|| format!("{} isn't JSON", file.display()))
}

fn parse_sections(value: Option<&str>) -> Result<Option<Vec<&'static str>>> {
    let Some(value) = value.filter(|value| !value.trim().is_empty()) else { return Ok(None) };
    let mut out = Vec::new();
    for name in value.split(',').map(str::trim).filter(|name| !name.is_empty()) {
        let section = SECTIONS.iter().copied().find(|s| s.eq_ignore_ascii_case(name));
        let Some(section) = section else {
            bail!("unknown section {name}; use bots, routines, memory, artifacts or settings")
        };
        out.push(section);
    }
    Ok((!out.is_empty()).then_some(out))
}

fn print_preview(preview: &Value) {
    println!("Checked {} section(s).", preview["sections"].as_array().map_or(0, Vec::len));
    for section in preview["sections"].as_array().into_iter().flatten() {
        println!(
            "\n{}: {} new, {} conflicts, {} already here, {} unavailable",
            section["section"].as_str().unwrap_or_default(),
            section["new"].as_u64().unwrap_or(0),
            section["conflicts"].as_u64().unwrap_or(0),
            section["same"].as_u64().unwrap_or(0),
            section["unavailable"].as_u64().unwrap_or(0)
        );
        for item in section["items"].as_array().into_iter().flatten() {
            println!(
                "  {:12} {} — {}",
                item["status"].as_str().unwrap_or_default(),
                item["title"].as_str().unwrap_or_default(),
                item["detail"].as_str().unwrap_or_default()
            );
        }
    }
    if let Some(notice) = preview["notice"].as_str() {
        println!("\n{notice}");
    }
}

fn count(archive: &Value, key: &str) -> usize {
    archive[key].as_array().map_or(0, Vec::len)
}
