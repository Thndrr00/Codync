//! `codync-host`: runs coding-agent bots over ACP and serves the Codync apps.

#![allow(dead_code, reason = "some host code is reached from clients and each other")]
#![recursion_limit = "512"]

mod agent;
mod analytics;
mod analytics_cli;
mod api;
mod apps_access;
#[allow(dead_code, unused_imports, reason = "OpenMausBot scaffolding, not wired into the host yet")]
mod audit;
mod background;
mod bdots_access;
mod bdots_access_levels;
mod bdots_accounts;
mod bdots_acp_registry;
mod bdots_activity;
mod bdots_advice;
mod bdots_agent;
mod bdots_agent_backdrop;
mod bdots_agent_brain;
mod bdots_agent_cursor;
mod bdots_agent_edit;
mod bdots_agent_input;
mod bdots_agent_setup;
mod bdots_agent_work;
mod bdots_agenteschat;
mod bdots_agents;
mod bdots_agents_owner;
mod bdots_analytics_queue;
mod bdots_anim;
mod bdots_apierror;
mod bdots_app_accounts;
mod bdots_app_clients;
mod bdots_app_links;
mod bdots_app_shell;
mod bdots_app_update;
mod bdots_appearance;
mod bdots_approval_card;
mod bdots_approval_queue;
mod bdots_approval_review;
mod bdots_approval_rules;
mod bdots_approval_words;
mod bdots_approvals;
mod bdots_apps_directory;
mod bdots_artifacts;
mod bdots_audience;
mod bdots_audit_rows;
mod bdots_aurora_field;
mod bdots_auth_invites;
mod bdots_auth_return;
mod bdots_autofill;
mod bdots_avatar;
mod bdots_backup_file;
mod bdots_backups;
mod bdots_billing_plans;
mod bdots_blocks;
mod bdots_blueprint;
mod bdots_bot_bundle;
mod bdots_bot_screens;
mod bdots_bot_store;
mod bdots_brain_picker;
mod bdots_calendar;
mod bdots_calendar_detail;
mod bdots_calendar_pager;
mod bdots_canvas_board;
mod bdots_canvas_camera;
mod bdots_caption_box;
mod bdots_channel_access;
mod bdots_channel_refs;
mod bdots_characters;
mod bdots_charts;
mod bdots_chat_composer;
mod bdots_chat_goals;
mod bdots_chat_look;
mod bdots_chat_notices;
mod bdots_chat_peek;
mod bdots_chat_pull;
mod bdots_chat_reach;
mod bdots_chat_rows;
mod bdots_chats_arrange;
mod bdots_choices;
mod bdots_claude_host;
mod bdots_client_vitals;
mod bdots_clipboard_paste;
mod bdots_closed;
mod bdots_cloud_cache;
mod bdots_cloud_export;
mod bdots_cloud_files;
mod bdots_cloud_pages;
mod bdots_cmd_policy;
mod bdots_code_sessions;
mod bdots_color_pick;
mod bdots_composio;
mod bdots_computer_entry;
mod bdots_computer_queue;
mod bdots_computer_rules;
mod bdots_computer_view;
mod bdots_connector_gallery;
mod bdots_connectors;
mod bdots_connstate;
mod bdots_connstate_extra;
mod bdots_constellation;
mod bdots_consultations;
mod bdots_context;
mod bdots_context_blocks;
mod bdots_context_pin;
mod bdots_context_select;
mod bdots_contributions;
mod bdots_conversation;
mod bdots_conversations;
mod bdots_coucou_mail;
mod bdots_credit;
mod bdots_cron;
mod bdots_crypto_quotes;
mod bdots_csi;
mod bdots_dashboard_board;
mod bdots_dashboard_kinds;
mod bdots_deletion;
mod bdots_desk;
mod bdots_desktop_frames;
mod bdots_device_login;
mod bdots_device_notices;
mod bdots_devices;
mod bdots_dictation;
mod bdots_dictation_cleanup;
mod bdots_dictation_keys;
mod bdots_dictation_lanes;
mod bdots_dictation_stats;
mod bdots_diff;
mod bdots_diff_card;
mod bdots_digest;
mod bdots_direct_apps;
mod bdots_directory;
mod bdots_doc_blocks;
mod bdots_doc_edit;
mod bdots_doc_sheets;
mod bdots_dock_places;
mod bdots_documents;
mod bdots_draft_stash;
mod bdots_echo_filter;
mod bdots_energy_vad;
mod bdots_engine;
mod bdots_entity_resolve;
mod bdots_error_facts;
mod bdots_eval;
mod bdots_eval_extra;
mod bdots_extra;
mod bdots_failures;
mod bdots_fallbacks;
mod bdots_fenced_blocks;
mod bdots_file_view;
mod bdots_files;
mod bdots_flow;
mod bdots_flow_dictionary;
mod bdots_flow_history;
mod bdots_flow_languages;
mod bdots_flow_settings;
mod bdots_flow_text;
mod bdots_focus_clock;
mod bdots_focus_display;
mod bdots_fonts;
mod bdots_foreground;
mod bdots_forge_card;
mod bdots_frame_gate;
mod bdots_fresh;
mod bdots_fsm;
mod bdots_github;
mod bdots_global_defaults;
mod bdots_greeting;
mod bdots_groups;
mod bdots_guards;
mod bdots_handoffs;
mod bdots_health;
mod bdots_history;
mod bdots_hooks;
mod bdots_hub_pages;
mod bdots_hub_themes;
mod bdots_human_check;
mod bdots_i18n;
mod bdots_identity;
mod bdots_import_phone;
mod bdots_inbox_sweep;
mod bdots_input_recorder;
mod bdots_insight_bars;
mod bdots_integration_cards;
mod bdots_island_layout;
mod bdots_island_placement;
mod bdots_issue_board;
mod bdots_iteration;
mod bdots_key_combos;
mod bdots_launch;
mod bdots_launch_script;
mod bdots_layout_tree;
mod bdots_library;
mod bdots_link_admission;
mod bdots_link_pills;
mod bdots_link_protocol;
mod bdots_linked_computer;
mod bdots_links;
mod bdots_lists_limits;
mod bdots_live_activity;
mod bdots_live_blocks;
mod bdots_live_frames;
mod bdots_live_room;
mod bdots_live_routes;
mod bdots_live_talk;
mod bdots_liveness;
mod bdots_localfmt;
mod bdots_logins;
mod bdots_long_work;
mod bdots_machine_outages;
mod bdots_machine_setup;
mod bdots_mail;
mod bdots_mail_plan;
mod bdots_mail_triage;
mod bdots_mailtext;
mod bdots_markdown;
mod bdots_mcp_bridge;
mod bdots_mcp_remote;
mod bdots_md_tables;
mod bdots_me;
mod bdots_media;
mod bdots_member_invites;
mod bdots_memory;
mod bdots_memory_embed;
mod bdots_memoryctx;
mod bdots_message_length;
mod bdots_message_marks;
mod bdots_message_receipts;
mod bdots_message_refs;
mod bdots_message_search;
mod bdots_mini_bots;
mod bdots_mission_track;
mod bdots_missions;
mod bdots_mochi_desktop;
mod bdots_mochi_geometry;
mod bdots_mochi_troupe;
mod bdots_model_catalog;
mod bdots_model_download;
mod bdots_model_prefs;
mod bdots_more;
mod bdots_no_ai;
mod bdots_note_builder;
mod bdots_note_correct;
mod bdots_note_summary;
mod bdots_notices;
mod bdots_notify;
mod bdots_now_playing_bar;
mod bdots_ogg;
mod bdots_onboarding;
mod bdots_openbot;
mod bdots_opendots;
mod bdots_os_notices;
mod bdots_outside_api;
mod bdots_pair_grants;
mod bdots_palette;
mod bdots_pcm_audio;
mod bdots_phone_actions;
mod bdots_phone_chat_coucou;
mod bdots_phone_instructions;
mod bdots_phone_notify;
mod bdots_phone_push;
mod bdots_picker;
mod bdots_picker_sections;
mod bdots_picture_zoom;
mod bdots_pill_colors;
mod bdots_pill_frame;
mod bdots_pill_sessions;
mod bdots_pills;
mod bdots_pixel_strips;
mod bdots_plan;
mod bdots_plan_limits;
mod bdots_plan_pills;
mod bdots_plans;
mod bdots_plugins;
mod bdots_portfolio;
mod bdots_power;
mod bdots_presence_board;
mod bdots_profile;
mod bdots_promo;
mod bdots_prompt_actions;
mod bdots_prompts;
mod bdots_provider_profiles;
mod bdots_provider_updates;
mod bdots_providers;
mod bdots_pulse_events;
mod bdots_pure;
mod bdots_question_queue;
mod bdots_quota;
mod bdots_quotes;
mod bdots_recap;
mod bdots_recap_phone;
mod bdots_recents;
mod bdots_release_pick;
mod bdots_reminders;
mod bdots_reply_policy;
mod bdots_retries;
mod bdots_review;
mod bdots_right_hand;
mod bdots_roles;
mod bdots_router;
mod bdots_routine_board;
mod bdots_routine_view;
mod bdots_routines;
mod bdots_rrule;
mod bdots_scopes;
mod bdots_screen_control;
mod bdots_screen_viewport;
mod bdots_search;
mod bdots_search_extra;
mod bdots_secret_cleanup;
mod bdots_server_places;
mod bdots_service;
mod bdots_service_detail;
mod bdots_service_snapshot;
mod bdots_session;
mod bdots_session_board;
mod bdots_settings_board;
mod bdots_settings_file;
mod bdots_settings_search;
mod bdots_share_card;
mod bdots_sheet_camera;
mod bdots_sheet_edit;
mod bdots_shortcut_specs;
mod bdots_shortcuts;
mod bdots_shortcuts_coucou;
mod bdots_side_threads;
mod bdots_sign_in_steps;
mod bdots_skill_links;
mod bdots_skills;
mod bdots_sky_field;
mod bdots_slide_deck;
mod bdots_slide_layout;
mod bdots_sound;
mod bdots_spend;
mod bdots_spotify;
mod bdots_spotlight_index;
mod bdots_state;
mod bdots_storage;
mod bdots_storage_scopes;
mod bdots_stream;
mod bdots_stripe_balance;
mod bdots_subscriptions;
mod bdots_table_cells;
mod bdots_tailscale;
mod bdots_task_manager;
mod bdots_teach;
mod bdots_team_board;
mod bdots_team_lines;
mod bdots_telegram;
mod bdots_text;
mod bdots_textfmt;
mod bdots_threads;
mod bdots_ticker;
mod bdots_timeline;
mod bdots_timezone;
mod bdots_today_digest;
mod bdots_tool_labels;
mod bdots_tool_replay;
mod bdots_tool_review;
mod bdots_transcript_log;
mod bdots_trust;
mod bdots_tuning;
mod bdots_turn_archive;
mod bdots_turn_end;
mod bdots_turn_snapshot;
mod bdots_type_scale;
mod bdots_update_resume;
mod bdots_update_state;
mod bdots_upload_canvas;
mod bdots_upload_sequence;
mod bdots_usage_db;
mod bdots_usage_limits;
mod bdots_usage_logs;
mod bdots_usage_sources;
mod bdots_vault;
mod bdots_vault_shelf;
mod bdots_verify;
mod bdots_video_controls;
mod bdots_view_rules;
mod bdots_voice_answer;
mod bdots_voice_followup;
mod bdots_voice_gesture;
mod bdots_voice_intents;
mod bdots_voice_mail;
mod bdots_voice_notes;
mod bdots_voice_parse;
mod bdots_voice_pick;
mod bdots_voice_settings;
mod bdots_voice_text;
mod bdots_voice_topics;
mod bdots_voice_web;
mod bdots_waiting_now;
mod bdots_wake_phrase;
mod bdots_wallpaper;
mod bdots_wardrobe;
mod bdots_week;
mod bdots_whats_new;
mod bdots_whats_new_view;
mod bdots_whatsapp;
mod bdots_whatsapp_gateway;
mod bdots_whatsapp_rest;
mod bdots_wiki;
mod bdots_work;
mod bdots_work_notes;
mod bdots_work_streak;
mod bdots_workspace;
mod bdots_you_sky;
mod browser;
mod budget;
mod bundle;
mod channels;
mod chat;
mod cli;
mod cloud_cli;
mod compat;
mod computer;
mod dev_servers;
mod diagnostics;
mod discord;
mod doctor;
mod documents;
mod egress;
mod email;
mod enterprise;
mod environment;
mod external;
mod github;
mod health;
mod hub;
mod icons;
mod import;
mod import_cli;
mod keeper;
mod local_api;
mod market;
mod mcp;
mod n8n;
mod n8n_program;
mod n8n_remote;
mod native_channels;
mod network;
mod network_cli;
mod proactive;
mod prompt;
mod remote;
mod research;
mod routines;
mod screen;
mod send_cli;
mod sentinel;
mod service;
mod shell;
mod slack;
mod store;
mod telegram;
mod theme;
mod tools;
mod tui;
mod update;
mod usage;
mod voice;
mod whatsapp;

use agent::backends;
use remote::identity;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use serde_json::json;
use std::fmt::Write as _;
use std::future::IntoFuture;
use std::io::Read;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

/// Poison-tolerant locking. Every critical section in the host is a short,
/// self-contained update, so a panic elsewhere never leaves the data half
/// written — and a daemon must not wedge every later caller over one panic.
pub trait LockExt<T> {
    fn locked(&self) -> MutexGuard<'_, T>;
}

impl<T> LockExt<T> for Mutex<T> {
    fn locked(&self) -> MutexGuard<'_, T> {
        self.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// One shared HTTP client (connection pool + TLS config) for the whole process.
pub fn http() -> &'static reqwest::Client {
    static CLIENT: LazyLock<reqwest::Client> = LazyLock::new(|| {
        // Only fails without system CA certificates (bare containers).
        reqwest::Client::builder().build().expect("TLS setup failed: install the ca-certificates package")
    });
    &CLIENT
}

#[derive(Parser)]
#[command(
    name = "codync-host",
    version,
    about = "Codync host: runs your coding-agent bots and serves the Codync phone app"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Option<Sub>,
}

#[derive(Subcommand)]
enum Sub {
    /// Run the host in the foreground (what the background service runs).
    Serve {
        #[arg(long, default_value_t = service::DEFAULT_PORT)]
        port: u16,
        /// Address to bind. Defaults to all interfaces so the phone can reach it over Tailscale/LAN.
        #[arg(long, default_value = "0.0.0.0")]
        bind: String,
    },
    /// Show a one-time pairing QR code for the Codync iOS app (the host must be running).
    Pair {
        #[arg(long, default_value_t = service::DEFAULT_PORT)]
        port: u16,
        /// Print machine-readable JSON instead of a QR code.
        #[arg(long)]
        json: bool,
    },
    /// This computer's identity and local API details (for SSH setups).
    Info {
        #[arg(long, default_value_t = service::DEFAULT_PORT)]
        port: u16,
        #[arg(long)]
        json: bool,
    },
    /// List or revoke the devices allowed to use this computer.
    Devices {
        #[arg(long, default_value_t = service::DEFAULT_PORT)]
        port: u16,
        #[command(subcommand)]
        action: Option<DevicesAction>,
    },
    /// List, approve or deny account devices asking to use this computer.
    Access {
        #[arg(long, default_value_t = service::DEFAULT_PORT)]
        port: u16,
        #[command(subcommand)]
        action: Option<AccessAction>,
    },
    /// Show or change the Codync cloud (reach this computer from anywhere).
    Cloud(cloud_cli::CloudArgs),
    /// Your other computers: create a network, invite them, see who is around.
    Network(network_cli::NetworkArgs),
    /// Share or stop sharing usage analytics from the command line.
    Analytics(analytics_cli::AnalyticsArgs),
    /// Install and start the host as a background service (launchd / systemd --user).
    Install {
        #[arg(long, default_value_t = service::DEFAULT_PORT)]
        port: u16,
    },
    /// Stop and remove the background service.
    Uninstall {
        /// Also delete the user's ComfyUI data: models, custom nodes, images and settings.
        #[arg(long)]
        remove_comfy: bool,
    },
    /// Stop the background service, keeping its configuration and all data.
    Stop,
    /// Update a standalone host, or inspect/configure its automatic updates.
    Update {
        #[arg(long, conflicts_with_all = ["status", "worker"])]
        check: bool,
        /// Read update progress without checking or installing a release.
        #[arg(long, conflicts_with = "worker")]
        status: bool,
        #[arg(long, value_parser = ["on", "off"], conflicts_with_all = ["check", "status", "worker"])]
        auto: Option<String>,
        /// Allow a manual update to interrupt active bots (their sessions resume).
        #[arg(long)]
        force: bool,
        /// Install this release instead of the latest (never one older than the running host).
        #[arg(long, conflicts_with_all = ["check", "status", "auto"])]
        target: Option<String>,
        #[arg(long, default_value_t = service::DEFAULT_PORT)]
        port: u16,
        #[arg(long)]
        json: bool,
        #[arg(long, hide = true)]
        worker: bool,
    },
    /// The versions and environment of this host (JSON). The desktop app reads `environment`
    /// from it before installing the host; hosts before 2.19.3 also read `minApp` from a
    /// downloaded update.
    #[command(hide = true)]
    Compat,
    /// Check every bot's setup (folder, agent, fallbacks, group members); exits 1 if any can't run.
    Doctor {
        #[arg(long, default_value_t = service::DEFAULT_PORT)]
        port: u16,
        #[arg(long)]
        json: bool,
    },
    /// Show whether the host is installed and running.
    Status {
        #[arg(long, default_value_t = service::DEFAULT_PORT)]
        port: u16,
    },
    /// Claude Code statusLine command: forwards usage limits to the host, then prints
    /// the wrapped command's status line (`statusline -- <command>`) or a short default.
    Statusline {
        #[arg(long, default_value_t = service::DEFAULT_PORT)]
        port: u16,
        #[arg(last = true)]
        wrapped: Vec<String>,
    },
    /// Relay one hook event of an agent running in a terminal (what Claude Code's hooks run).
    Hook {
        #[arg(long, default_value_t = service::DEFAULT_PORT)]
        port: u16,
        /// The agent this hook belongs to: `gemini`, `antigravity`, `codex`, `copilot`. Empty for Claude Code.
        #[arg(long, default_value = "")]
        agent: String,
        /// The event name, for agents that don't name it in the payload.
        event: Option<String>,
        /// Wait for a person to answer a question or approve a plan from any Codync client.
        #[arg(long)]
        ask: bool,
    },
    /// Add, remove or check the hook that shows Claude Code's terminal sessions in Codync.
    Hooks {
        #[command(subcommand)]
        action: Option<HooksAction>,
    },
    /// Rotate the local API token used by this computer's own apps and helpers.
    ResetToken,
    /// Scan the database in read-only WAL mode for recurring tool errors, retry loops and queue lag.
    Sentinel {
        #[arg(long)]
        json: bool,
        /// Lookback window in hours (default: 168 = 7 days).
        #[arg(long, default_value_t = 168)]
        hours: i64,
    },
    /// Send a message to a bot, optionally waiting for its reply.
    Send(cli::send::Args),
    /// Call a built-in host tool from a script, without a model turn.
    Tool(cli::tool::Args),
    /// Message your bots from this terminal.
    Tui {
        /// Host to connect to (default: this computer). The API only answers local
        /// callers: for another computer, forward its port with `ssh -L` and use the tunnel.
        #[arg(long)]
        url: Option<String>,
        /// Token for `--url` (default: this computer's `~/.codync/token`).
        #[arg(long, env = "CODYNC_TOKEN", hide_env_values = true)]
        token: Option<String>,
        #[arg(long, default_value_t = service::DEFAULT_PORT)]
        port: u16,
    },
    /// npm on this computer's Node, else on Codync's own (downloaded first): what setup
    /// terminals install npm CLIs with.
    #[command(hide = true)]
    Npm {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Add Codync's own Node.js, for agents that run on it (an agent's setup step).
    #[command(hide = true)]
    Node,
    /// Keep a Codync Cloud computer's secrets, so its agents can use them but never read them (its own system
    /// service there).
    #[command(hide = true)]
    Keeper,
    /// Built-in MCP servers that bots are started with (stdio).
    #[command(hide = true)]
    Mcp {
        #[command(subcommand)]
        server: McpServer,
    },
}

#[derive(Subcommand)]
enum DevicesAction {
    /// Show every allowed device (the default).
    List,
    /// Remove a device's access; it disconnects at once.
    Revoke { key: String },
}

#[derive(Subcommand)]
enum HooksAction {
    /// Point Claude Code's hooks at Codync.
    Install,
    /// Take Codync's hooks out of Claude Code's settings.
    Uninstall,
    /// Whether Claude Code reports to Codync (the default).
    Status,
}

#[derive(Subcommand)]
enum AccessAction {
    /// Show pending requests with the code each device shows (the default).
    List,
    /// Approve a request, by its id or by the 6-digit code shown on the device.
    Approve { request: String },
    /// Deny a request.
    Deny { request: String },
}

#[derive(Subcommand)]
enum McpServer {
    /// Launch a local connector without exposing its credentials in ACP config.
    Local {
        #[arg(long)]
        connector: String,
        #[arg(long, default_value_t = service::DEFAULT_PORT)]
        port: u16,
    },
    /// Invite the user to connect services securely.
    Connectors {
        #[arg(long)]
        bot: String,
        #[arg(long, default_value_t = service::DEFAULT_PORT)]
        port: u16,
    },
    /// Scheduled and event-triggered bot routines.
    Routines {
        #[arg(long)]
        bot: String,
        #[arg(long, default_value_t = service::DEFAULT_PORT)]
        port: u16,
    },
    /// Send the user chat messages.
    Chat {
        #[arg(long)]
        bot: String,
        #[arg(long, default_value_t = service::DEFAULT_PORT)]
        port: u16,
    },
    /// Discover and ask the user's other bots for help.
    Team {
        #[arg(long)]
        bot: String,
        #[arg(long, default_value_t = service::DEFAULT_PORT)]
        port: u16,
    },
    /// Create bots and change any bot's setup, for a bot that may manage the team.
    Manage {
        #[arg(long)]
        bot: String,
        #[arg(long, default_value_t = service::DEFAULT_PORT)]
        port: u16,
    },
    /// Make images with the ComfyUI on this computer, for a bot whose owner turned it on.
    Comfy {
        #[arg(long)]
        bot: String,
        #[arg(long, default_value_t = service::DEFAULT_PORT)]
        port: u16,
    },
    /// Search the bot's own chat history.
    Memory {
        #[arg(long)]
        bot: String,
        #[arg(long, default_value_t = service::DEFAULT_PORT)]
        port: u16,
    },
    /// For a Claude Code, Codex or other agent session on this computer that isn't a Codync bot:
    /// list the user's bots (here and on their other computers), message one, read its reply.
    /// Add it to the agent, for example `claude mcp add codync -- codync-host mcp network --name "Claude Code"`.
    Network {
        /// How the bots' chats show this agent.
        #[arg(long, default_value = "Agent")]
        name: String,
        #[arg(long, default_value_t = service::DEFAULT_PORT)]
        port: u16,
    },
    /// Tools of the apps connected through Composio.
    Composio {
        #[arg(long)]
        bot: String,
        #[arg(long, default_value_t = service::DEFAULT_PORT)]
        port: u16,
    },
    /// A remote connector, with its sign-in handled by the host.
    Remote {
        #[arg(long)]
        connector: String,
        #[arg(long, default_value_t = service::DEFAULT_PORT)]
        port: u16,
    },
    /// See and operate this computer's desktop.
    Computer {
        #[arg(long)]
        bot: String,
        #[arg(long, default_value_t = service::DEFAULT_PORT)]
        port: u16,
    },
}

/// The database id + local API token live in the database; the token is mirrored to
/// `~/.codync/token` (0600) for local helpers like the statusline command.
fn open_store() -> Result<(store::Store, String, String)> {
    let dir = service::data_dir();
    std::fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;
    let db = dir.join("codync.db");
    let store = store::Store::open(&db).with_context(|| format!("opening {}", db.display()))?;
    let host_id = if let Some(v) = store.kv_get("host_id") {
        v
    } else {
        let v = uuid::Uuid::new_v4().to_string();
        store.kv_set("host_id", &v)?;
        // A new install, whichever command made it: its first start is `host_started.first_run`.
        store.kv_set(analytics::KV_STARTED, "")?;
        v
    };
    let token = match store.kv_get("token") {
        Some(v) => v,
        None => rotate_token(&store)?,
    };
    Ok((store, host_id, token))
}

fn rotate_token(store: &store::Store) -> Result<String> {
    let t = format!("{}{}", uuid::Uuid::new_v4().simple(), uuid::Uuid::new_v4().simple());
    store.kv_set("token", &t)?;
    write_token_file(&t)?;
    Ok(t)
}

fn write_token_file(token: &str) -> Result<()> {
    let path = service::data_dir().join("token");
    std::fs::write(&path, token).with_context(|| format!("writing {}", path.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))
            .with_context(|| format!("restricting {}", path.display()))?;
    }
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    // Every TLS connection (the relay, HTTPS) uses aws-lc-rs, also in builds that have ring too.
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    let cli = Cli::parse();
    match cli.cmd.unwrap_or(Sub::Serve { port: service::DEFAULT_PORT, bind: "0.0.0.0".into() }) {
        Sub::Serve { port, bind } => serve(&bind, port).await,
        Sub::Pair { port, json } => pair(port, json).await,
        Sub::Info { port, json } => info(port, json).await,
        Sub::Tool(args) => cli::tool::run(&args).await,
        Sub::Send(args) => {
            let code = cli::send::run(args).await;
            if code != 0 {
                std::process::exit(code);
            }
            Ok(())
        }
        Sub::Devices { port, action } => match action.unwrap_or(DevicesAction::List) {
            DevicesAction::List => {
                let v = local_call(port, "devices", json!({})).await?;
                for d in v["devices"].as_array().into_iter().flatten() {
                    println!(
                        "{}  {} ({}, {}){}",
                        d["key"].as_str().unwrap_or_default(),
                        d["name"].as_str().unwrap_or_default(),
                        d["platform"].as_str().unwrap_or_default(),
                        d["source"].as_str().unwrap_or_default(),
                        if d["connected"] == true { "  connected" } else { "" }
                    );
                }
                Ok(())
            }
            DevicesAction::Revoke { key } => {
                local_call(port, "revokeDevice", json!({"key": key})).await?;
                println!("Revoked.");
                Ok(())
            }
        },
        Sub::Doctor { port, json } => doctor(port, json).await,
        Sub::Access { port, action } => access(port, action.unwrap_or(AccessAction::List)).await,
        Sub::Cloud(args) => cloud_cli::run(args).await,
        Sub::Network(args) => network_cli::run(args).await,
        Sub::Analytics(args) => analytics_cli::run(args).await,
        Sub::Install { port } => {
            open_store()?;
            // Windows: the shell Claude Code runs status lines in varies (Git Bash, PowerShell), so
            // the line stays the user's; usage still comes from `claude -p /usage` and ACP.
            if cfg!(unix)
                && environment::Environment::current() == environment::Environment::Main
                && let Some(home) = dirs::home_dir()
            {
                match service::ensure_statusline(&home.join(".claude/settings.json")) {
                    Ok(true) => println!(
                        "Claude Code's status line now also reports usage limits to Codync (your own status line still shows)."
                    ),
                    Ok(false) => {}
                    Err(e) => eprintln!("Couldn't set Claude Code's status line: {e}"),
                }
            }
            service::install(port)?;
            println!("Codync host installed and started on port {port}. Run `codync-host pair` to connect your phone.");
            Ok(())
        }
        Sub::Compat => {
            println!(
                "{}",
                serde_json::json!({"version": env!("CARGO_PKG_VERSION"), "minApp": compat::MIN_APP, "environment": environment::Environment::current().name()})
            );
            Ok(())
        }
        Sub::Update { check, status, auto, force, target, port, json, worker } => {
            let status = if let Some(auto) = auto {
                update::set_automatic(auto == "on")?
            } else if status {
                update::status()?
            } else if check {
                update::check().await?
            } else if !worker && service::installed() {
                tokio::task::spawn_blocking(move || update::spawn_worker(port, force, target.as_deref())).await??;
                update::status()?
            } else {
                update::apply(port, force, worker, target.as_deref()).await?
            };
            if json {
                println!("{}", serde_json::to_string_pretty(&status)?);
            } else {
                println!(
                    "Host {} · {}",
                    status["currentVersion"].as_str().unwrap_or("unknown"),
                    status["state"]["phase"].as_str().unwrap_or("ready")
                );
                println!("Automatic updates: {}", if status["automatic"] == true { "on" } else { "off" });
                if let Some(version) = status["state"]["availableVersion"].as_str() {
                    println!("Available version: {version}");
                }
                if let Some(error) = status["state"]["error"].as_str() {
                    println!("Last error: {error}");
                }
            }
            Ok(())
        }
        Sub::Stop => {
            tokio::task::spawn_blocking(service::stop).await??;
            println!("Codync host stopped.");
            Ok(())
        }
        Sub::Uninstall { remove_comfy } => {
            service::uninstall();
            if remove_comfy {
                tokio::task::spawn_blocking(tools::comfy::remove_data).await??;
                println!("ComfyUI data removed.");
            }
            if environment::Environment::current() == environment::Environment::Main
                && let Some(home) = dirs::home_dir()
                && let Err(e) = service::restore_statusline(&home.join(".claude/settings.json"))
            {
                eprintln!("Couldn't restore Claude Code's status line: {e:#}");
            }
            println!("Codync host service removed. Data is kept in {}", service::data_dir().display());
            Ok(())
        }
        Sub::Status { port } => {
            let running = http()
                .get(format!("http://127.0.0.1:{port}/health"))
                .timeout(Duration::from_secs(2))
                .send()
                .await
                .is_ok_and(|r| r.status().is_success());
            println!(
                "installed: {}\nrunning:   {running}\nport:      {port}\ndata:      {}",
                service::installed(),
                service::data_dir().display()
            );
            Ok(())
        }
        Sub::Node => agent::node::add().await,
        Sub::Keeper => keeper::run().await,
        Sub::Npm { args } => std::process::exit(agent::node::npm(&args).await?),
        Sub::Statusline { port, wrapped } => {
            statusline(port, wrapped.join(" ")).await;
            Ok(())
        }
        Sub::Hook { port, agent, event, ask } => {
            let code = cli::hook::run(port, agent, event, ask).await;
            std::process::exit(i32::from(code != std::process::ExitCode::SUCCESS));
        }
        Sub::Hooks { action } => {
            match action.unwrap_or(HooksAction::Status) {
                HooksAction::Install => cli::hook::install()?,
                HooksAction::Uninstall => cli::hook::uninstall()?,
                HooksAction::Status => cli::hook::status()?,
            }
            Ok(())
        }
        Sub::Sentinel { json, hours } => {
            let db = service::data_dir().join("codync.db");
            let lookback_ms = hours.clamp(1, 720) * 3_600_000;
            let report = sentinel::scan_db_path(&db, lookback_ms)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else if report.issues.is_empty() {
                println!("Sentinel: no issues found ({} entries examined).", report.entries_examined);
            } else {
                println!(
                    "Sentinel: {} issues found ({} entries examined):",
                    report.issues.len(),
                    report.entries_examined
                );
                for issue in &report.issues {
                    println!(
                        "  [{}] {} (bot={}, count={}, wasted_turns={}) — {}",
                        issue.signature,
                        issue.kind.as_str(),
                        issue.bot_id,
                        issue.count,
                        issue.wasted_turns,
                        issue.title
                    );
                }
            }
            Ok(())
        }
        Sub::ResetToken => {
            let (store, _, _) = open_store()?;
            rotate_token(&store)?;
            println!("Token rotated. Restart the host so local helpers pick it up.");
            Ok(())
        }
        Sub::Mcp { server: McpServer::Connectors { bot, port } } => {
            mcp::serve(bot, port, mcp::Server::Connectors).await
        }
        Sub::Mcp { server: McpServer::Computer { bot, port } } => mcp::serve(bot, port, mcp::Server::Computer).await,
        Sub::Mcp { server: McpServer::Routines { bot, port } } => mcp::serve(bot, port, mcp::Server::Routines).await,
        Sub::Mcp { server: McpServer::Chat { bot, port } } => mcp::serve(bot, port, mcp::Server::Chat).await,
        Sub::Mcp { server: McpServer::Team { bot, port } } => mcp::serve(bot, port, mcp::Server::Team).await,
        Sub::Mcp { server: McpServer::Manage { bot, port } } => mcp::serve(bot, port, mcp::Server::Manage).await,
        Sub::Mcp { server: McpServer::Memory { bot, port } } => mcp::serve(bot, port, mcp::Server::Memory).await,
        Sub::Mcp { server: McpServer::Comfy { bot, port } } => mcp::serve(bot, port, mcp::Server::Comfy).await,
        Sub::Mcp { server: McpServer::Composio { bot, port } } => mcp::serve(bot, port, mcp::Server::Composio).await,
        Sub::Mcp { server: McpServer::Network { name, port } } => mcp::serve(name, port, mcp::Server::Network).await,
        Sub::Mcp { server: McpServer::Local { connector, port } } => mcp::serve_local(connector, port).await,
        Sub::Mcp { server: McpServer::Remote { connector, port } } => mcp::serve_remote(connector, port).await,
        Sub::Tui { url, token, port } => tui::run(url, port, token).await,
    }
}

/// launchd appends to `host.log` forever. The service already holds it open as
/// stdout (append mode), so truncate in place rather than rotating.
fn cap_log() {
    let log = service::data_dir().join("host.log");
    if std::fs::metadata(&log).is_ok_and(|m| m.len() > 10 * 1024 * 1024)
        && let Ok(f) = std::fs::OpenOptions::new().write(true).open(&log)
    {
        let _ = f.set_len(0);
    }
}

async fn serve(bind: &str, port: u16) -> Result<()> {
    let _instance_lock = tokio::task::spawn_blocking(service::lock_host).await??;
    tokio::task::spawn_blocking(service::capture_binary_identity).await??;
    let listener =
        tokio::net::TcpListener::bind((bind, port)).await.with_context(|| format!("binding {bind}:{port}"))?;
    cap_log();
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "codync_host=info".into()),
        )
        // A failed log write would be reported with `eprintln!`, which panics when stderr is gone
        // too (a closed terminal, a full disk): a log line must never take a task down.
        .log_internal_errors(false)
        .init();
    let (store, host_id, token) = open_store()?;
    write_token_file(&token)?;
    let identity = identity::Identity::load_or_create(&service::data_dir())?;
    tokio::task::spawn_blocking(backends::hydrate_path).await?;
    let hub = hub::Hub::new(store, host_id, identity, token, port);
    hub.start()?;
    network::start(&hub).await;
    analytics::host_started(&hub, service::started_by_service());
    let agent_checks = background::start(&hub);
    tracing::info!(version = env!("CARGO_PKG_VERSION"), bind, port, "codync-host listening");
    // Peer addresses: some settings may only be changed from this computer.
    let app = api::router(hub.clone()).into_make_service_with_connect_info::<std::net::SocketAddr>();
    // SSE/WebSocket clients can stay connected forever. Stop agents immediately
    // on the signal instead of waiting for those connections to finish.
    let server = axum::serve(listener, app).into_future();
    tokio::pin!(server);
    tokio::select! {
        result = &mut server => result?,
        () = shutdown_signal() => {},
    }
    hub.shutdown().await;
    background::stop_agent_checks(agent_checks).await;
    agent::acp::stop_all().await;
    analytics::flush_now(&hub).await;
    tracing::info!("codync-host stopped");
    Ok(())
}

/// Resolves on Ctrl-C or SIGTERM.
async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(error) = tokio::signal::ctrl_c().await {
            tracing::warn!(%error, "can't listen for Ctrl-C");
            std::future::pending::<()>().await;
        }
    };
    #[cfg(unix)]
    let term = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut s) => {
                s.recv().await;
            }
            Err(error) => {
                tracing::warn!(%error, "can't listen for SIGTERM");
                std::future::pending::<()>().await;
            }
        }
    };
    #[cfg(not(unix))]
    let term = std::future::pending::<()>();
    tokio::select! {
        () = ctrl_c => {}
        () = term => {}
    }
}

/// Calls the running host's local API (`~/.codync/token` over loopback).
async fn doctor(port: u16, json: bool) -> Result<()> {
    let report = local_call(port, "doctor", json!({})).await?;
    if json {
        println!("{report}");
    } else {
        for f in report["findings"].as_array().into_iter().flatten() {
            let label = if f["severity"] == "error" { "error  " } else { "warning" };
            println!("{label}  {}", f["message"].as_str().unwrap_or_default());
        }
        println!("Checked {} bots: {} with errors.", report["checked"], report["errors"]);
    }
    if report["errors"].as_u64().unwrap_or(0) > 0 {
        std::process::exit(1);
    }
    Ok(())
}

async fn local_call(port: u16, method: &str, body: serde_json::Value) -> Result<serde_json::Value> {
    let not_running =
        || anyhow::anyhow!("codync-host isn't running here. Start it with `codync-host install` (or `serve`).");
    let token = std::fs::read_to_string(service::data_dir().join("token")).map_err(|_| not_running())?;
    let res = http()
        .post(format!("http://127.0.0.1:{port}/api/{method}"))
        .bearer_auth(token.trim())
        .json(&body)
        .timeout(Duration::from_secs(20))
        .send()
        .await
        .map_err(|_| not_running())?;
    let status = res.status();
    let v: serde_json::Value = res.json().await.context("reading the host's answer")?;
    if !status.is_success() {
        anyhow::bail!("{}", v["error"].as_str().unwrap_or("the host refused"));
    }
    Ok(v)
}

async fn pair(port: u16, as_json: bool) -> Result<()> {
    let hello = local_call(port, "hello", json!({})).await?;
    let p = local_call(port, "pairing", json!({})).await?;
    if as_json {
        println!(
            "{}",
            json!({
                "name": hello["name"], "computerId": hello["computerId"], "signKey": hello["signKey"],
                "boxKey": hello["boxKey"], "urls": p["urls"], "cloud": hello["cloud"],
                "pairingUrl": p["pairingUrl"], "expiresAt": p["expiresAt"],
            })
        );
        return Ok(());
    }
    let url = p["pairingUrl"].as_str().unwrap_or_default();
    let code = qrcode::QrCode::new(url.as_bytes())?;
    println!("{}", code.render::<qrcode::render::unicode::Dense1x2>().quiet_zone(true).build());
    println!("Scan with the Codync iOS app within 10 minutes, or open this link on the phone:\n{url}\n");
    if hello["cloud"].is_null()
        && p["urls"].as_array().is_none_or(|u| {
            !u.iter().any(|u| {
                u.as_str().is_some_and(|u| u.contains("://100.") || u.contains(".ts.net") || u.starts_with("https://"))
            })
        })
    {
        println!(
            "Tip: the phone reaches this computer on the same network only. Turn on the Codync cloud or Tailscale to reach it from anywhere."
        );
    }
    Ok(())
}

async fn access(port: u16, action: AccessAction) -> Result<()> {
    let list = local_call(port, "accessRequests", json!({})).await?;
    let requests = list["requests"].as_array().cloned().unwrap_or_default();
    let (request, approve) = match action {
        AccessAction::List => {
            if requests.is_empty() {
                println!("No devices are asking for access.");
            }
            for r in &requests {
                println!(
                    "{}  {} ({}, {})  code {}",
                    r["requestId"].as_str().unwrap_or_default(),
                    r["deviceName"].as_str().unwrap_or_default(),
                    r["platform"].as_str().unwrap_or_default(),
                    r["email"].as_str().unwrap_or("no email"),
                    r["code"].as_str().unwrap_or("(waiting for the device)"),
                );
            }
            return Ok(());
        }
        AccessAction::Approve { request } => (request, true),
        AccessAction::Deny { request } => (request, false),
    };
    // A 6-digit code picks the request showing it; it must be the only one.
    let matching: Vec<&serde_json::Value> =
        requests.iter().filter(|r| r["requestId"] == request.as_str() || r["code"] == request.as_str()).collect();
    let [r] = matching.as_slice() else {
        anyhow::bail!("No single request matches {request}. See `codync-host access list`.");
    };
    let id = r["requestId"].as_str().unwrap_or_default();
    local_call(port, "decideAccessRequest", json!({"requestId": id, "approve": approve})).await?;
    println!("{}", if approve { "Approved." } else { "Denied." });
    Ok(())
}

/// Reads the identity and token only; never creates them (that's `serve`'s job).
async fn info(port: u16, as_json: bool) -> Result<()> {
    let dir = service::data_dir();
    let (Some(id), Ok(token)) = (identity::Identity::load(&dir)?, std::fs::read_to_string(dir.join("token"))) else {
        eprintln!("start codync-host once first");
        std::process::exit(1);
    };
    let running = http()
        .get(format!("http://127.0.0.1:{port}/health"))
        .timeout(Duration::from_secs(2))
        .send()
        .await
        .is_ok_and(|r| r.status().is_success());
    let v = json!({
        "name": service::host_name(),
        "computerId": id.computer_id(),
        "signKey": id.sign_pub_b64(),
        "boxKey": id.box_pub_b64(),
        "version": env!("CARGO_PKG_VERSION"),
        "port": port,
        "token": token.trim(),
        "running": running,
    });
    if as_json {
        println!("{v}");
    } else {
        println!(
            "name:     {}\ncomputer: {}\nversion:  {}\nport:     {port}\nrunning:  {running}",
            v["name"].as_str().unwrap_or_default(),
            v["computerId"].as_str().unwrap_or_default(),
            env!("CARGO_PKG_VERSION"),
        );
    }
    Ok(())
}

/// Never blocks Claude Code: 1 s budget, all errors ignored.
async fn statusline(port: u16, wrapped: String) {
    let mut input = String::new();
    let _ = std::io::stdin().read_to_string(&mut input);
    let v: serde_json::Value = serde_json::from_str(&input).unwrap_or_default();
    if let Ok(token) = std::fs::read_to_string(service::data_dir().join("token")) {
        let _ = http()
            .post(format!("http://127.0.0.1:{port}/ingest/statusline"))
            .bearer_auth(token.trim())
            .json(&v)
            .timeout(Duration::from_secs(1))
            .send()
            .await;
    }
    if !wrapped.trim().is_empty() {
        // The user's own status line gets the same JSON on stdin.
        use std::io::Write;
        if let Ok(mut child) = shell::line(&wrapped).std().stdin(std::process::Stdio::piped()).spawn() {
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(input.as_bytes());
            }
            let _ = child.wait();
        }
        return;
    }
    let model = v["model"]["display_name"].as_str().unwrap_or("Claude");
    let mut line = model.to_owned();
    for (k, label) in [("five_hour", "5h"), ("seven_day", "7d")] {
        if let Some(p) = v["rate_limits"][k]["used_percentage"].as_f64() {
            let _ = write!(line, " · {label} {p:.0}%");
        }
    }
    println!("{line}");
}
