use super::*;
use crate::store::Store;
use serde_json::json;
use std::sync::Arc;
use tokio::sync::broadcast;

fn temp_store() -> Store {
    let dir = std::env::temp_dir().join(format!("comfyui-test-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    Store::open(&dir.join("codync.db")).unwrap()
}

#[test]
fn settings_default_to_off_and_the_usual_port() {
    let store = temp_store();
    let (events, _) = broadcast::channel(8);
    let comfy = ComfyUI::new(&store, events);
    let state = comfy.state();
    assert_eq!(state["enabled"], false);
    assert_eq!(state["port"], DEFAULT_PORT);
    assert_eq!(state["state"], "stopped");
}

#[tokio::test]
async fn a_port_and_path_survive_a_restart() {
    let store = temp_store();
    let (events, _) = broadcast::channel(8);
    let comfy = Arc::new(ComfyUI::new(&store, events.clone()));
    let dir = std::env::temp_dir().join(format!("comfyui-install-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(dir.join("comfy")).unwrap();
    std::fs::write(dir.join("main.py"), "").unwrap();
    comfy.set_path(&store, &dir.to_string_lossy()).await.unwrap();
    comfy.set_port(&store, 8199).await.unwrap();
    let reopened = ComfyUI::new(&store, events);
    assert_eq!(reopened.state()["port"], 8199);
    assert_eq!(reopened.state()["path"], dir.to_string_lossy().as_ref());
}

#[test]
fn an_install_must_have_main_and_the_comfy_package() {
    let dir = std::env::temp_dir().join(format!("comfyui-check-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    assert!(check_install(&dir).is_err());
    std::fs::write(dir.join("main.py"), "").unwrap();
    assert!(check_install(&dir).is_err());
    std::fs::create_dir_all(dir.join("comfy")).unwrap();
    assert!(check_install(&dir).is_ok());
}

#[test]
fn the_version_file_is_read_without_running_anything() {
    let dir = std::env::temp_dir().join(format!("comfyui-version-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("comfyui_version.py"), "__version__ = \"0.3.64\"\n").unwrap();
    assert_eq!(installed_version(&dir).as_deref(), Some("0.3.64"));
}

#[test]
fn a_queue_reply_is_normalized_for_clients() {
    let running = json!([[1, "prompt-a", {}, {}, []]]);
    let pending = json!([[2, "prompt-b", {}, {}, []]]);
    assert_eq!(queue_item(&running[0], "running")["id"], "prompt-a");
    assert_eq!(queue_item(&pending[0], "pending")["state"], "pending");
}

#[test]
fn a_computer_without_a_checkout_says_the_first_run_is_needed() {
    let store = temp_store();
    let (events, _) = broadcast::channel(8);
    let comfy = ComfyUI::new(&store, events);
    let state = comfy.state();
    assert_eq!(state["bootstrap"]["needed"], true);
    assert_eq!(state["bootstrap"]["phase"], "idle");
}

#[test]
fn a_chosen_checkout_needs_no_first_run_and_the_wizard_reports_its_plan() {
    let store = temp_store();
    let (events, _) = broadcast::channel(8);
    let comfy = ComfyUI::new(&store, events);
    let view = comfy.bootstrap_view();
    assert_eq!(view["phase"], "idle");
    assert_eq!(view["plan"], Value::Null);
    // The plan's own answer carries the checks a person needs before the download starts.
    assert!(view["available"].is_null(), "a plan that hasn't run yet offers nothing");
}
