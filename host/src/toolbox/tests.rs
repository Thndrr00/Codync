use super::catalog::{self, Mode};
use super::{MODEL_BYTES, arguments, cut};
use serde_json::json;
use std::collections::HashSet;

#[test]
fn every_area_is_numbered_once_and_in_order() {
    let numbers: Vec<u8> = catalog::areas().iter().map(|area| area.number).collect();
    assert_eq!(numbers, (1..=30).collect::<Vec<u8>>());
}

#[test]
fn tool_ids_are_unique() {
    let mut seen = HashSet::new();
    for tool in catalog::tools() {
        assert!(seen.insert(tool.id.as_str()), "{} appears twice", tool.id);
    }
}

#[test]
fn a_command_belongs_to_one_tool() {
    // The document puts ntfy's server and its client in two areas, and Apprise in automation and in
    // communication: one binary, two entries. Every other command names exactly one tool.
    const SHARED: &[&str] = &["ntfy", "apprise"];
    let mut seen = HashSet::new();
    for tool in catalog::tools() {
        for command in &tool.commands {
            if SHARED.contains(&command.as_str()) {
                continue;
            }
            assert!(seen.insert(command.as_str()), "{command} is claimed by two tools");
        }
    }
}

#[test]
fn every_area_has_tools() {
    for area in catalog::areas() {
        assert!(!area.tools.is_empty(), "{} has no tools", area.id);
    }
}

#[test]
fn a_binary_entry_names_the_program_it_runs() {
    for tool in catalog::tools() {
        if tool.mode == Mode::Binary {
            assert!(!tool.commands.is_empty(), "{} is a binary with no command", tool.id);
        }
        assert!(tool.commands.iter().all(|command| !command.is_empty()), "{} names an empty command", tool.id);
    }
}

#[test]
fn an_engine_can_be_looked_for_without_being_runnable() {
    let engine = catalog::find("ollama").expect("ollama is in the catalog");
    assert!(engine.detectable(), "an engine names the program it installs");
    assert!(!engine.runnable(), "an engine needs its own runner, not a call");
    let library = catalog::find("tree-sitter").expect("tree-sitter is in the catalog");
    assert!(!library.detectable() && !library.runnable(), "a library isn't looked for either");
}

#[test]
fn the_engines_the_host_starts_name_a_port() {
    for id in [
        "ollama",
        "omniroute",
        "qdrant",
        "meilisearch",
        "node-red",
        "victoriametrics",
        "syncthing",
        "minio",
        "ntfy",
        "mailpit",
    ] {
        let tool = catalog::find(id).unwrap_or_else(|| panic!("{id} is not in the catalog"));
        assert!(tool.startable(), "{id} names no port");
    }
}

#[test]
fn only_binaries_and_processes_are_runnable() {
    for tool in catalog::tools() {
        if tool.runnable() {
            assert!(matches!(tool.mode, Mode::Binary | Mode::Process), "{} runs as {}", tool.id, tool.mode.label());
        }
    }
}

#[test]
fn the_priority_list_names_tools_that_exist_once() {
    let mut seen = HashSet::new();
    for id in catalog::PRIORITY {
        assert!(catalog::find(id).is_some(), "{id} is not in the catalog");
        assert!(seen.insert(*id), "{id} is listed twice");
    }
}

#[test]
fn a_tool_is_found_by_id_name_or_command() {
    assert_eq!(catalog::find("ffmpeg").map(|tool| tool.id.clone()), Some("ffmpeg".to_owned()));
    assert_eq!(catalog::find("FFmpeg").map(|tool| tool.id.clone()), Some("ffmpeg".to_owned()));
    assert_eq!(catalog::find("rg").map(|tool| tool.id.clone()), Some("ripgrep".to_owned()));
    assert_eq!(catalog::find("whisper.cpp").map(|tool| tool.id.clone()), Some("whisper-cpp".to_owned()));
    assert!(catalog::find("not-a-tool").is_none());
}

#[test]
fn every_tool_knows_its_area() {
    for tool in catalog::tools() {
        assert!(catalog::area_of(tool).is_some(), "{} has no area", tool.id);
    }
}

#[test]
fn rank_counts_from_one() {
    assert_eq!(catalog::rank("whisper-cpp"), Some(1));
    assert_eq!(catalog::rank("llama-cpp"), catalog::PRIORITY.iter().position(|id| *id == "llama-cpp").map(|at| at + 1));
    assert_eq!(catalog::rank("not-a-tool"), None);
}

#[test]
fn arguments_must_be_strings() {
    assert_eq!(arguments(&json!({"args": ["-i", "a.mp4"]})).expect("valid arguments"), ["-i", "a.mp4"]);
    assert!(arguments(&json!({"args": [1]})).is_err());
    assert!(arguments(&json!({"args": "-i"})).is_err());
    assert_eq!(arguments(&json!({})).expect("no arguments"), Vec::<String>::new());
}

#[test]
fn a_long_output_is_cut_on_a_character_boundary() {
    let text = "é".repeat(MODEL_BYTES);
    let shortened = cut(&text);
    assert!(shortened.ends_with("bytes more]"), "{shortened}");
    assert!(std::str::from_utf8(shortened.as_bytes()).is_ok());
    assert_eq!(cut("short"), "short");
}
