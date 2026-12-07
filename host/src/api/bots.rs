//! Bot and chat methods: roster, messages, uploads, memory, artifacts, routines and the bots' own MCP calls.

use super::devices::Caller;
use super::str_arg;
use crate::agent::bot::Cmd;
use crate::hub::Hub;
use crate::store::{EntryKind, Lane};
use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Value, json};
use std::ops::ControlFlow;
use std::sync::Arc;

pub(super) async fn call(hub: &Arc<Hub>, caller: &Caller, method: &str, b: Value) -> Result<ControlFlow<Value, Value>> {
    if let Some(answer) = crate::routines::flow::api_call(hub, method, &b)? {
        return Ok(ControlFlow::Break(answer));
    }
    Ok(ControlFlow::Break(match method {
        "routineSchedule" => crate::routines::schedule_preview(&b, crate::store::now_ms())?,
        "browserProxy" => {
            let bot = str_arg(&b, "botId")?;
            crate::market::vault::unlock(hub.clone()).await?;
            let proxy = crate::browser::proxy::load(&hub.store, bot)?;
            json!({"proxy": proxy.as_ref().map(crate::browser::proxy::Proxy::masked), "authenticated": proxy.is_some_and(|p| p.username.is_some())})
        }
        "setBrowserProxy" => {
            let bot = str_arg(&b, "botId")?;
            let proxy = crate::browser::proxy::parse(str_arg(&b, "address")?)?;
            crate::market::vault::unlock(hub.clone()).await?;
            crate::browser::proxy::save(&hub.store, bot, &proxy)?;
            json!({"proxy": proxy.masked(), "authenticated": proxy.username.is_some()})
        }
        "clearBrowserProxy" => {
            let bot = str_arg(&b, "botId")?;
            crate::market::vault::unlock(hub.clone()).await?;
            crate::browser::proxy::clear(&hub.store, bot)?;
            json!({"proxy": null, "authenticated": false})
        }
        "routines" => hub.routines.list(str_arg(&b, "botId")?, |_| false),
        "routineCalendar" => hub.routines.calendar(
            str_arg(&b, "botId")?,
            b["from"].as_i64().context("from is required")?,
            b["to"].as_i64().context("to is required")?,
        )?,
        "saveRoutine" => hub.routines.save(hub, str_arg(&b, "botId")?, &b)?,
        // The chat's Undo on a routine receipt: the routine comes back as it was, or a new one goes.
        "undoRoutineChange" => crate::routines::undo(hub, &b)?,
        "setRoutineEnabled" => hub.routines.set_enabled(
            &hub.store,
            str_arg(&b, "botId")?,
            str_arg(&b, "id")?,
            b["enabled"].as_bool().context("enabled is required")?,
        )?,
        "deleteEntry" => json!({"deleted": hub.delete_entry(str_arg(&b, "entryId")?)?}),
        "deleteRoutine" => hub.routines.remove(hub, str_arg(&b, "botId")?, str_arg(&b, "id")?)?,
        "runRoutine" => hub.routines.enqueue(
            &hub.store,
            str_arg(&b, "botId")?,
            str_arg(&b, "id")?,
            json!({"source":"test"}),
            None,
            true,
        )?,
        "retryRoutineRun" => hub.routines.retry(hub, str_arg(&b, "botId")?, str_arg(&b, "runId")?)?,
        "routineWebhook" => hub.routines.credentials(
            hub,
            str_arg(&b, "botId")?,
            str_arg(&b, "id")?,
            b["rotate"].as_bool().unwrap_or(false),
        )?,
        "routineCall" => crate::routines::call(hub, str_arg(&b, "botId")?, str_arg(&b, "name")?, &b["arguments"])?,
        "memoryCall" => {
            crate::chat::memory::tool_call(hub, str_arg(&b, "botId")?, str_arg(&b, "name")?, &b["arguments"]).await?
        }
        "listBotApps" | "createAppLink" | "revokeAppLink" | "deleteBotApp" => {
            crate::chat::apps::api_call(hub, method, &b)?
        }
        "appRequest" => super::apps_bridge::request(hub, &b).await?,
        "listOpenItems" | "dismissOpenItem" | "listBookmarks" | "saveBookmark" | "deleteBookmark" => {
            crate::chat::open_items::api_call(hub, method, &b)?
        }
        // agentes.chat — pass 9/10: recurrence, connect links, browser profiles, stream slots, device codes, sign-in codes.
        "rruleNext" => crate::chat::rrule::from_body(&b),
        "connectLinkCommands" => {
            let base = str_arg(&b, "base")?;
            let code = str_arg(&b, "code")?;
            if code.chars().count() != crate::chat::connect_link::CODE_LEN
                || !code.bytes().all(|byte| byte.is_ascii_alphanumeric())
            {
                return Err(anyhow!("code must be eight ASCII alphanumerics"));
            }
            crate::chat::connect_link::commands(&base, &code)
        }
        "connectLinkUsable" => json!({"usable": crate::chat::connect_link::usable(
            b["usedAt"].as_i64(),
            b["expiresAt"].as_i64().unwrap_or(0),
            crate::store::now_ms(),
            b["denied"] == true,
        )}),
        "connectLinkState" => json!({"state": crate::chat::connect_link::state(
            b["usedAt"].as_i64(),
            b["expiresAt"].as_i64().unwrap_or(0),
            crate::store::now_ms(),
            b["asking"] == true,
            b["approved"] == true,
            b["denied"] == true,
        )}),
        "profileHolder" => json!({"holder": crate::chat::browser_profile::holder(
            b["heldUntil"].as_i64(),
            b["agentId"].as_str(),
            b["userId"].as_str(),
            crate::store::now_ms(),
        )}),
        "profileTake" => json!({"verdict": crate::chat::browser_profile::take_turn(
            b["heldUntil"].as_i64(),
            b["heldByRun"].as_str(),
            str_arg(&b, "runId")?,
            b["granted"] == true,
            b["deleted"] == true,
            crate::store::now_ms(),
        )}),
        "viewerSlotFree" => json!({"free": crate::chat::stream_limits::viewer_slot_free(
            usize::try_from(b["viewers"].as_u64().unwrap_or(0)).unwrap_or(usize::MAX),
            usize::try_from(b["previews"].as_u64().unwrap_or(0)).unwrap_or(usize::MAX),
            b["fullViewerWaiting"] == true,
        )}),
        "terminalSlotFree" => json!({"free": crate::chat::stream_limits::terminal_slot_free(
            usize::try_from(b["forAgent"].as_u64().unwrap_or(0)).unwrap_or(usize::MAX),
            usize::try_from(b["onMachine"].as_u64().unwrap_or(0)).unwrap_or(usize::MAX),
        )}),
        "streamBacklog" => json!({"closed": crate::chat::stream_limits::backlog_closed(
            b["buffered"].as_u64().unwrap_or(0),
            b["viewer"] == true,
        )}),
        "devicePollState" => json!({"state": crate::chat::device_code::poll_state(
            b["elapsedMs"].as_i64().unwrap_or(0),
            b["denied"] == true,
            b["confirmed"] == true,
        )}),
        "reconnectOk" => json!({"ok": crate::chat::device_code::reconnect_ok(
            b["previousKnown"] == true,
            b["tokenMatches"] == true,
        )}),
        "signInVerdict" => json!({"verdict": crate::chat::sign_in_token::verdict(
            b["hashed"].as_str(),
            str_arg(&b, "supplied")?,
            b["triesCode"].as_u64().unwrap_or(0),
            b["triesNetwork"].as_u64().unwrap_or(0),
            crate::store::now_ms(),
            b["issuedAt"].as_i64().unwrap_or(0),
        )}),
        "signInSpent" => json!({"spent": crate::chat::sign_in_token::spent(
            b["used"] == true,
            b["expiresAt"].as_i64().unwrap_or(0),
            crate::store::now_ms(),
        )}),
        // agentes.chat — earlier passes, in arrival order.
        "keyLineRetry" => json!({"retryAt": crate::chat::key_line::retry_at(
            crate::store::now_ms(),
            b["aheadAt"].as_i64(),
            b["callOut"] == true,
            b["person"] == true,
        )}),
        "rateLimited" => json!({"limited": crate::chat::key_line::rate_limited(
            u16::try_from(b["status"].as_u64().unwrap_or(0)).unwrap_or(0),
            b["retryable"] == true,
        )}),
        "followDue" => json!({"valid": crate::chat::follow_through::valid_due(
            b["due"].as_i64().unwrap_or(0),
            crate::store::now_ms(),
        )}),
        "followMaySchedule" => json!({"allowed": crate::chat::follow_through::may_schedule(
            usize::try_from(b["runCount"].as_u64().unwrap_or(0)).unwrap_or(usize::MAX),
            usize::try_from(b["conversationCount"].as_u64().unwrap_or(0)).unwrap_or(usize::MAX),
        )}),
        "followVerdict" => json!({"verdict": crate::chat::follow_through::verdict(
            b["probability"].as_f64(),
            b["choice"].as_str(),
        )}),
        "consultExpires" => json!({"expired": crate::chat::consultation::expired(
            b["state"].as_str().unwrap_or("working"),
            b["since"].as_i64().unwrap_or(0),
            crate::store::now_ms(),
        )}),
        "consultChainOk" => json!({"ok": crate::chat::consultation::chain_ok(
            usize::try_from(b["depth"].as_u64().unwrap_or(0)).unwrap_or(usize::MAX)
        )}),
        "officeWithin" => json!({"within": crate::chat::office_limits::within(
            str_arg(&b, "kind")?,
            b["value"].as_u64().unwrap_or(0),
        )}),
        "routineMakeWay" => json!({"verdict": crate::chat::routine_firing::make_way(
            b["state"].as_str().unwrap_or("queued"),
            b["silentMs"].as_i64().unwrap_or(0),
        )}),
        "devicePowerRefusal" => json!({"refusal": crate::chat::device_power::refusal(
            b["protocolOk"] == true,
            b["simulator"] == true,
            b["toolMissing"] == true,
            b["busy"] == true,
        )}),
        "cronNext" => crate::chat::cron::from_body(&b),
        "tokenVerdict" => json!({"verdict": crate::chat::run_tool_token::verify(
            b["prefixOk"] == true,
            b["known"] == true,
            b["revoked"] == true,
            b["machineOk"] == true,
            b["expired"] == true,
            b["state"].as_str().unwrap_or("running"),
            b["waitingMachine"] == true,
            b["isTask"] == true,
            b["taskExists"] == true,
            b["taskEnded"] == true,
        )}),
        "loopStopped" => json!({"stopped": crate::chat::autonomy_brakes::loop_stopped(
            usize::try_from(b["attempts"].as_u64().unwrap_or(0)).unwrap_or(usize::MAX)
        )}),
        "laterDelay" => json!({"ms": crate::chat::autonomy_brakes::later_delay(
            usize::try_from(b["looks"].as_u64().unwrap_or(0)).unwrap_or(usize::MAX)
        )}),
        "wakeVerdict" => crate::chat::wake_intent::verdict(
            b["score"].as_i64().unwrap_or(0),
            &b["signals"]
                .as_array()
                .map(|a| a.iter().filter_map(|v| v.as_str()).collect::<Vec<_>>())
                .unwrap_or_default(),
            b["launched"] == true,
            b["appRecent"] == true,
        ),
        "roomClear" => json!({"clear": crate::chat::room_queue::room_is_clear(
            b["freeBytes"].as_u64().unwrap_or(0),
            b["recentAsks"].as_u64().unwrap_or(0),
        )}),
        "roomRank" => json!({"rank": crate::chat::room_queue::rank(
            b["personWaiting"] == true,
            b["recentRequest"] == true,
            b["waitedLong"] == true,
        )}),
        "imageSize" => crate::chat::image_size::from_body(&b),
        "routinePause" => crate::chat::routine_state::paused(str_arg(&b, "reason")?),
        "routineCatchUp" => json!({"verdict": crate::chat::routine_state::catch_up(
            b["waitingSince"].as_i64().unwrap_or(0),
            crate::store::now_ms(),
        )}),
        "routineExhausted" => json!({"exhausted": crate::chat::routine_state::exhausted(
            usize::try_from(b["failures"].as_u64().unwrap_or(0)).unwrap_or(usize::MAX)
        )}),
        "memoryDecay" => crate::chat::memory_decay::decision(
            b["base"].as_f64().unwrap_or(1.0),
            b["unusedDays"].as_i64().unwrap_or(0),
            b["ageDays"].as_i64().unwrap_or(0),
            b["pinned"] == true,
            b["useCount"].as_u64().unwrap_or(0),
            b["recurrence"].as_u64().unwrap_or(0),
        ),
        "messagePreview" => crate::chat::message_preview::preview(
            b["body"].as_str().unwrap_or(""),
            b["noticeKind"].as_str(),
            b["voiceText"].as_str(),
            b["answer"].as_str(),
        ),
        "fileGate" => crate::chat::file_reader::gate(str_arg(&b, "name")?, b["bytes"].as_u64().unwrap_or(0)),
        "approvalCover" => crate::chat::approval_cover::from_body(&b),
        "untrustedBlock" => crate::chat::untrusted_text::neutralize(
            b["source"].as_str().unwrap_or("external"),
            str_arg(&b, "text")?,
            usize::try_from(b["max"].as_u64().unwrap_or(8_000)).unwrap_or(8_000),
        ),
        "publicUrl" => json!({"allowed": crate::chat::public_url::public_url(
            str_arg(&b, "url")?,
            b["localMcp"] == true,
        )}),
        "stuckRun" => crate::chat::stuck_run::decision(
            usize::try_from(b["calls"].as_u64().unwrap_or(0)).unwrap_or(usize::MAX),
            usize::try_from(b["errors"].as_u64().unwrap_or(0)).unwrap_or(usize::MAX),
            usize::try_from(b["failing"].as_u64().unwrap_or(0)).unwrap_or(usize::MAX),
            usize::try_from(b["stale"].as_u64().unwrap_or(0)).unwrap_or(usize::MAX),
            b["probability"].as_f64(),
        ),
        "autonomy" => crate::chat::autonomy::normalize(&b["settings"]),
        "mayCall" => json!({"allowed": crate::chat::autonomy::may_call(
            b["mode"].as_str().unwrap_or("all"),
            &b["listed"]
                .as_array()
                .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect::<Vec<_>>())
                .unwrap_or_default(),
            str_arg(&b, "agentId")?,
            b["sameProject"] == true,
            b["otherProjects"] == true,
        )}),
        "codeVerdict" => json!({"verdict": crate::chat::confirmation_code::verdict(
            b["hashed"].as_str(),
            str_arg(&b, "suppliedHash")?,
            b["tries"].as_u64().unwrap_or(0),
            b["now"].as_i64().unwrap_or_else(crate::store::now_ms),
            b["sentAt"].as_i64().unwrap_or(0),
        )}),
        "missionLimits" => crate::chat::mission_limits::table(),
        "messageSplit" => json!({"parts": crate::chat::message_split::split(
            str_arg(&b, "text")?,
            usize::try_from(b["max"].as_u64().unwrap_or(crate::chat::message_split::MAX_MESSAGE_LENGTH as u64))
                .unwrap_or(crate::chat::message_split::MAX_MESSAGE_LENGTH),
        )}),
        "messagePartPosting" => crate::chat::message_split::posting(
            usize::try_from(b["parts"].as_u64().unwrap_or(1)).unwrap_or(1),
            usize::try_from(b["index"].as_u64().unwrap_or(0)).unwrap_or(0),
        ),
        "factLead" => json!({"lead": crate::chat::fact_numbers::lead(
            str_arg(&b, "text")?,
            str_arg(&b, "facts")?,
        )}),
        "talkWork" => json!({"state": crate::chat::talk_line::state_of_work(
            b["state"].as_str().unwrap_or(""),
            b["mine"] == true,
            b["forMe"] == true,
        )}),
        "talkFolds" => json!({"hidden": crate::chat::talk_line::folds(
            &b["rows"].as_array().cloned().unwrap_or_default()
        )}),
        "claimQuotes" => json!({"accepted": crate::chat::claim_check::accept(
            &b["sides"].as_array().cloned().unwrap_or_default(),
            &b["agents"].as_array().cloned().unwrap_or_default(),
        )}),
        "withheldMcp" => json!({"step": crate::chat::withheld_mcp::step(
            &b["withheld"].as_array().cloned().unwrap_or_default(),
            &b["noted"]
                .as_array()
                .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect::<Vec<_>>())
                .unwrap_or_default(),
        )}),
        "agentProxy" => crate::chat::agent_proxy::decision(
            b["address"].as_str(),
            b["tested"] == true,
            b["text"].as_str().unwrap_or(""),
        ),
        "mcpTool" => crate::chat::mcp_access::decision(
            b["enabled"] == true,
            b["hidden"] == true,
            b["approved"] == true,
            b["vaultKey"].as_str(),
        ),
        "mcpTools" => json!({"tools": crate::chat::mcp_access::visible_tools(
            &b["tools"].as_array().cloned().unwrap_or_default(),
            &b["hidden"]
                .as_array()
                .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect::<Vec<_>>())
                .unwrap_or_default(),
        )}),
        "egressAllowed" => json!({"allowed": crate::chat::egress_allow::allowed(
            str_arg(&b, "address")?,
            &b["listed"]
                .as_array()
                .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect::<Vec<_>>())
                .unwrap_or_default(),
        )}),
        "turnThread" => crate::chat::turn_thread::decision(
            usize::try_from(b["parts"].as_u64().unwrap_or(1)).unwrap_or(1),
            b["threadsOn"] == true,
            b["finished"] == true,
        ),
        "routineReport" => crate::chat::routine_report::delivery(
            b["todayPost"].as_str(),
            str_arg(&b, "text")?,
            b["day"].as_i64().unwrap_or(0),
        ),
        "routinePollDue" => json!({"due": crate::chat::routine_report::poll_due(
            b["lastAt"].as_i64().unwrap_or(0),
            crate::store::now_ms(),
        )}),
        "attachmentCap" => json!({
            "cap": crate::chat::attachment::cap(
                usize::try_from(b["files"].as_u64().unwrap_or(0)).unwrap_or(usize::MAX)
            ),
            "posts": crate::chat::attachment::posts(b["kind"].as_str().unwrap_or("")),
        }),
        "attachmentTiles" => {
            crate::chat::attachment::tiles(usize::try_from(b["count"].as_u64().unwrap_or(0)).unwrap_or(usize::MAX))
        }
        "bootRead" => crate::chat::boot_read::plan(b["returning"] == true, b["live"] == true),
        "frameClock" => crate::chat::frame_clock::state(
            b["paused"] == true,
            u32::try_from(b["holds"].as_u64().unwrap_or(0)).unwrap_or(u32::MAX),
            u32::try_from(b["idleHolds"].as_u64().unwrap_or(0)).unwrap_or(u32::MAX),
            u32::try_from(b["workListeners"].as_u64().unwrap_or(0)).unwrap_or(u32::MAX),
            u32::try_from(b["idleListeners"].as_u64().unwrap_or(0)).unwrap_or(u32::MAX),
        ),
        "chatScroll" => crate::chat::chat_scroll::from_body(&b),
        "appendedKeys" => json!({"keys": crate::chat::chat_scroll::appended_keys(
            &b["previous"]
                .as_array()
                .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect::<Vec<_>>())
                .unwrap_or_default(),
            &b["next"]
                .as_array()
                .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect::<Vec<_>>())
                .unwrap_or_default(),
        )}),
        "arrivesNow" => json!({"now": crate::chat::chat_scroll::arrives_now(
            b["createdAt"].as_i64(),
            b["openedAt"].as_i64().unwrap_or_else(crate::store::now_ms),
        )}),
        "savepointEvent" => crate::chat::savepoint_event::event(&b),
        "waitingOnYou" => crate::chat::waiting_on_you::list(
            &b["rows"].as_array().cloned().unwrap_or_default(),
            crate::store::now_ms(),
            usize::try_from(b["limit"].as_u64().unwrap_or(100)).unwrap_or(100),
        ),
        "agentQuality" => {
            let weeks =
                b.get("weeks").ok_or_else(|| anyhow!("weeks is required"))?.as_array().cloned().unwrap_or_default();
            crate::chat::agent_quality::from_weeks(&weeks)
        }
        "approvalOrder" => json!({"order": crate::chat::approval_order::line(
            &b["requests"].as_array().cloned().unwrap_or_default()
        )}),
        "approvalMayRun" => json!({"allowed": crate::chat::approval_order::may_run(
            &b["requests"].as_array().cloned().unwrap_or_default(),
            str_arg(&b, "runId")?,
        )}),
        "sight" => crate::chat::sight::sight(
            b["visible"].as_bool().unwrap_or(true),
            b["focused"].as_bool().unwrap_or(true),
            b["pointerOver"].as_bool().unwrap_or(false),
            b["lastInput"].as_i64().unwrap_or_else(crate::store::now_ms),
            crate::store::now_ms(),
        ),
        "outageNotice" => crate::chat::outage_notice::notice(
            str_arg(&b, "computer")?,
            usize::try_from(b["runs"].as_u64().unwrap_or(0)).unwrap_or(usize::MAX),
            usize::try_from(b["calls"].as_u64().unwrap_or(0)).unwrap_or(usize::MAX),
            b["back"].as_bool().unwrap_or(false),
        ),
        "connectRoutine" => crate::chat::connect_routine::offer(str_arg(&b, "app")?, b["bot"].as_str().unwrap_or("")),
        "tmpPressure" => crate::chat::tmp_budget::pressure(
            b["freeRatio"].as_f64().unwrap_or(1.0),
            b["idleTmpBytes"].as_u64().unwrap_or(0),
            usize::try_from(b["idleDesktops"].as_u64().unwrap_or(0)).unwrap_or(usize::MAX),
        ),
        "messageOrigin" => crate::chat::message_origin::origin(b["origin"].as_str()),
        "osPermissionWait" => crate::chat::os_permission::wait(
            str_arg(&b, "permission")?,
            b["agent"].as_str().unwrap_or("an agent"),
            b["what"].as_str().unwrap_or("do the work"),
            crate::store::now_ms(),
        )
        .map_err(|e| anyhow!(e))?,
        "improvementApply" => crate::chat::improvement::apply(
            str_arg(&b, "text")?,
            b["by"].as_str().unwrap_or("owner"),
            crate::store::now_ms(),
        ),
        "askKind" => json!({
            "kind": crate::chat::ask_metrics::kind_from_work(
                usize::try_from(b["toolCalls"].as_u64().unwrap_or(0)).unwrap_or(usize::MAX),
                usize::try_from(b["replyChars"].as_u64().unwrap_or(0)).unwrap_or(usize::MAX),
            ),
        }),
        "askSpeed" => json!({"index": crate::chat::ask_metrics::speed_index(
            b["kind"].as_str().unwrap_or("chat"),
            b["firstReplyMs"].as_i64().unwrap_or(0),
        )}),
        "runStages" => crate::chat::ask_metrics::stages(
            b["waitMs"].as_i64().unwrap_or(0),
            b["modelMs"].as_i64().unwrap_or(0),
            b["toolsMs"].as_i64().unwrap_or(0),
        ),
        "approvalsLevel" => crate::chat::approvals_level::level(b["level"].as_str()),
        "approvalAsks" => json!({"asks": crate::chat::approvals_level::asks(
            b["level"].as_str().unwrap_or("risky"),
            b["sensitive"].as_bool().unwrap_or(false),
        )}),
        "keepRunning" => crate::chat::keep_running::hold(
            str_arg(&b, "what")?,
            b["why"].as_str().unwrap_or(""),
            b["until"].as_i64().unwrap_or(0),
            crate::store::now_ms(),
        )
        .map_err(|e| anyhow!(e))?,
        "agentIntent" => crate::chat::intent_line::intent(str_arg(&b, "text")?).map_err(|e| anyhow!(e))?,
        "computerMaintenance" => crate::chat::computer_maintenance::state(
            b["kind"].as_str(),
            b["since"].as_i64().unwrap_or(0),
            b["eta"].as_i64(),
            crate::store::now_ms(),
        ),
        "proposedAgent" => crate::chat::proposed_agent::proposal(
            str_arg(&b, "by")?,
            str_arg(&b, "name")?,
            b["agent"].as_str().unwrap_or(""),
            str_arg(&b, "instructions")?,
        )?,
        "sharedSetup" => crate::chat::shared_setup::patch(&b["source"]),
        "resourceful" => crate::chat::resourceful::keep_going(
            usize::try_from(b["failures"].as_u64().unwrap_or(0)).unwrap_or(usize::MAX),
            b["evidenced"].as_bool().unwrap_or(false),
            b["userStopped"].as_bool().unwrap_or(false),
        ),
        "liveBlock" => crate::chat::live_block::block(
            b["kind"].as_str().unwrap_or("choice"),
            str_arg(&b, "title")?,
            &b["payload"],
        )?,
        "uiAction" => crate::chat::ui_action::action(str_arg(&b, "method")?, &b["arguments"]),
        "personalMode" => {
            crate::chat::personal_mode::mode(usize::try_from(b["members"].as_u64().unwrap_or(1)).unwrap_or(1))
        }
        "agentPass" => crate::chat::pass::outcome(str_arg(&b, "reply")?),
        "contextWindow" => crate::chat::context_window::should_compact(
            b["used"].as_u64().unwrap_or(0),
            b["total"].as_u64().unwrap_or(0),
        ),
        "teamCoordinator" => {
            let bots = b["bots"].as_array().cloned().unwrap_or_default();
            match crate::chat::coordinator::pick(&bots) {
                Some(id) => crate::chat::coordinator::hand_back(&id),
                None => json!({"to": Value::Null}),
            }
        }
        "handoffResult" => {
            crate::chat::handback::result(str_arg(&b, "from")?, str_arg(&b, "to")?, str_arg(&b, "text")?)
        }
        "connectorAccount" => crate::chat::connector_accounts::account_for(
            &b["message"],
            &b["accounts"].as_array().cloned().unwrap_or_default(),
            b["default"].as_str(),
        ),
        "signInMethod" => crate::chat::signin_method::method(b["saved"].as_str()),
        "agentTombstone" => crate::chat::agent_tombstone::tombstone(
            str_arg(&b, "botId")?,
            str_arg(&b, "name")?,
            usize::try_from(b["memory"].as_u64().unwrap_or(0)).unwrap_or(0),
            usize::try_from(b["files"].as_u64().unwrap_or(0)).unwrap_or(0),
            usize::try_from(b["routines"].as_u64().unwrap_or(0)).unwrap_or(0),
        ),
        "burstRequest" => crate::chat::burst::request(
            &b["messages"]
                .as_array()
                .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect::<Vec<_>>())
                .unwrap_or_default(),
        ),
        "catchUpCheck" => {
            let paused_until = b.get("pausedUntil").ok_or_else(|| anyhow!("pausedUntil is required"))?.as_i64();
            crate::chat::catchup_check::may_catch_up(paused_until, crate::store::now_ms())
        }
        "resumeAnchor" => {
            let since = b.get("since").ok_or_else(|| anyhow!("since is required"))?.as_i64();
            crate::chat::latest::anchor(b["newest"].as_i64().unwrap_or(0), since)
        }
        "turnVerdict" => crate::chat::continuation::verdict(
            b["stopped"].as_bool().unwrap_or(false),
            b["failed"].as_bool().unwrap_or(false),
            b["waiting"].as_bool().unwrap_or(false),
        ),
        "claimAdmissible" => crate::chat::provenance::admissible(
            str_arg(&b, "claim")?,
            b["produced"].as_bool().unwrap_or(false),
            b["source"].as_str(),
        ),
        "botPresence" => match b["status"].as_str() {
            Some(status) => {
                crate::chat::presence::set(&hub.store, str_arg(&b, "botId")?, Some(status), b["until"].as_i64())?
            }
            None => json!({
                "status": crate::chat::presence::get(&hub.store, str_arg(&b, "botId")?, crate::store::now_ms())
            }),
        },
        "botSetup" => {
            let bot = hub.store.bot(str_arg(&b, "botId")?)?.context("unknown bot")?;
            crate::chat::setup::checklist(&serde_json::to_value(&bot.config)?)
        }
        "stretchCard" => crate::chat::stretch::paused_card(
            b["agent"].as_str().unwrap_or("the bot"),
            b["reason"].as_str().unwrap_or("runs"),
        ),
        "agentApproval" => match b["op"].as_str().unwrap_or("card") {
            "decide" => crate::chat::agent_request::decide(
                serde_json::from_value(b["card"].clone()).map_err(|_| anyhow!("invalid card"))?,
                str_arg(&b, "option")?,
            )?,
            _ => crate::chat::agent_request::card(
                b["agent"].as_str().unwrap_or("the bot"),
                str_arg(&b, "reason")?,
                b["requestId"].as_str().unwrap_or("request"),
            )?,
        },
        "vaultMask" => crate::chat::vault::entry(
            str_arg(&b, "name")?,
            b["source"].as_str().unwrap_or("keychain"),
            &crate::chat::vault::mask(str_arg(&b, "secret")?),
        ),
        "choiceCard" => match b["op"].as_str().unwrap_or("get") {
            "create" => {
                crate::chat::choices::create(&hub.store, str_arg(&b, "id")?, str_arg(&b, "question")?, &b["options"])?
            }
            "answer" => crate::chat::choices::answer(&hub.store, str_arg(&b, "id")?, str_arg(&b, "option")?)?,
            _ => json!({"card": crate::chat::choices::create(
                &hub.store,
                str_arg(&b, "id")?,
                str_arg(&b, "question")?,
                &b["options"],
            )?}),
        },
        "messageLink" => crate::chat::message_link::cite(
            str_arg(&b, "botId")?,
            str_arg(&b, "entryId")?,
            b["label"].as_str().unwrap_or("message"),
        ),
        "agentVoice" => match b["voice"].as_str() {
            Some(voice) => crate::chat::voice::set(&hub.store, str_arg(&b, "botId")?, voice)?,
            None => json!({"voice": crate::chat::voice::get(&hub.store, str_arg(&b, "botId")?)}),
        },
        "toolSet" => {
            let kind = str_arg(&b, "kind")?;
            match kind.as_str() {
                "routine" => crate::chat::toolset::routine(),
                "conversation" => crate::chat::toolset::conversation(),
                other => return Err(anyhow!("unknown toolSet kind: {other}")),
            }
        }
        "missionWorktree" => {
            crate::chat::mission_worktree::names(str_arg(&b, "missionId")?, b["title"].as_str().unwrap_or_default())
        }
        "personFacts" => {
            let person = str_arg(&b, "personId")?;
            match b["op"].as_str().unwrap_or("list") {
                "add" => crate::chat::person::add(&hub.store, person, str_arg(&b, "text")?)?,
                "remove" => crate::chat::person::remove(&hub.store, person, str_arg(&b, "text")?)?,
                _ => json!({"facts": crate::chat::person::list(&hub.store, person)}),
            }
        }
        "routineHandoff" => {
            // A conversation run takes the pending handoff from a quiet routine and says it once.
            json!({"message": crate::routines::handoff::take(&hub.store, str_arg(&b, "botId")?)})
        }
        "chatCall" => {
            let (bot, name) = (str_arg(&b, "botId")?, str_arg(&b, "name")?);
            if name == "research_sources" {
                crate::research::sources(hub, bot, str_arg(&b["arguments"], "objective")?, b["arguments"].get("urls"))
                    .await?
            } else if crate::documents::TOOLS.contains(&name) {
                crate::documents::call(hub, bot, name, &b["arguments"]).await?
            } else if name == "query_database" {
                crate::sql::call(hub, bot, &b["arguments"])?
            } else if crate::chat::profile::TOOLS.contains(&name) {
                crate::chat::profile::call(hub, bot, name, &b["arguments"]).await?
            } else if crate::chat::scratchpad::TOOLS.contains(&name) {
                crate::chat::scratchpad::call(hub, bot, name, &b["arguments"])?
            } else if crate::chat::teach::TOOLS.contains(&name) {
                crate::chat::teach::call(hub, bot, name, &b["arguments"])?
            } else if crate::chat::apps::TOOLS.contains(&name) {
                crate::chat::apps::call(hub, bot, name, &b["arguments"])?
            } else if crate::chat::open_items::TOOLS.contains(&name) {
                crate::chat::open_items::call(hub, bot, name, &b["arguments"])?
            } else if crate::chat::missions::TOOLS.contains(&name) {
                crate::chat::missions::call(hub, bot, name, &b["arguments"])?
            } else if name == crate::chat::skills::TOOL {
                crate::chat::skills::call(hub, bot, &b["arguments"]).await?
            } else if crate::chat::fallbacks::TOOLS.contains(&name) {
                crate::chat::fallbacks::call(hub, bot, name, &b["arguments"]).await?
            } else if crate::chat::artifacts::TOOLS.contains(&name) {
                crate::chat::artifacts::call(hub, bot, name, &b["arguments"]).await?
            } else {
                crate::chat::outbox::call(hub, bot, name, &b["arguments"]).await?
            }
        }
        // An agent on this computer that isn't a bot (`codync-host mcp network`).
        "agentCall" => {
            crate::chat::team::assistant::local_call(hub, str_arg(&b, "botId")?, str_arg(&b, "name")?, &b["arguments"])
                .await?
        }
        "teamCall" => {
            crate::chat::team::call_async(hub, str_arg(&b, "botId")?, str_arg(&b, "name")?, &b["arguments"]).await?
        }
        "messageResult" => {
            let bot = str_arg(&b, "botId")?;
            hub.store.bot(bot)?.filter(|row| !row.deleted).context("Unknown bot.")?;
            let entry = hub
                .store
                .entry(str_arg(&b, "id")?)
                .filter(|entry| {
                    entry.bot_id == bot
                        && entry.kind == EntryKind::User.as_str()
                        && !crate::store::is_internal(&entry.data)
                })
                .context("Unknown user message.")?;
            json!({"id":entry.id,"botId":entry.bot_id,"threadId":entry.thread_id,"status":entry.data["status"],"result":entry.data["turnResult"]})
        }
        "manageCall" => {
            crate::chat::manage::call(hub, str_arg(&b, "botId")?, str_arg(&b, "name")?, &b["arguments"]).await?
        }
        "history" => {
            let bot = str_arg(&b, "botId")?;
            let before = b["beforeSeq"].as_i64().unwrap_or(i64::MAX);
            let limit = b["limit"].as_i64().unwrap_or(100).clamp(1, 500);
            json!({"entries": hub.store.history(bot, before, limit)?})
        }
        // A side conversation (a document's `doc:<id>`, a routine's thread, a Slack thread's `slack-…`);
        // the chat itself has none.
        "thread" => {
            let root = str_arg(&b, "rootId")?;
            let bot = str_arg(&b, "botId")?;
            if !(root.starts_with("doc:") || root.starts_with("slack-") || root.starts_with("routine-thread-")) {
                bail!("threads are gone: replies are in the chat");
            }
            let entries = hub.store.thread(bot, root, 500)?;
            hub.mark_thread_read(bot, root)?;
            json!({"entries": entries, "unread": 0})
        }
        // Notices between a bot and one peer (the newest 200), for the read-only bot conversation sheet.
        "botConversation" => {
            json!({"entries": hub.store.bot_conversation(str_arg(&b, "botId")?, str_arg(&b, "peerId")?, 200)?})
        }
        "createBot" => {
            let mut b = b;
            // Only a bot's `create_bot` records who made one.
            b["createdBy"] = Value::Null;
            let cfg = crate::agent::new_bot::with_defaults(hub, b).await?;
            let hub = hub.clone();
            json!({"bot": tokio::task::spawn_blocking(move || hub.create_bot(cfg)).await??})
        }
        // Bots from another app's export file on this computer (`import`).
        "previewImport" => crate::import::preview(&b).await?,
        "importBots" => crate::import::apply(hub, &b).await?,
        "importSkill" => json!({"name": "codync-export", "text": crate::import::EXPORT_SKILL}),
        "updateBot" => {
            // Edits through the API are the user's; only the bot's own tool says otherwise.
            let mut b = b;
            if let Some(patch) = b.as_object_mut() {
                patch.remove(crate::chat::instruction_history::AUTHOR);
            }
            let hub = hub.clone();
            json!({"bot": tokio::task::spawn_blocking(move || hub.update_bot(&b)).await??})
        }
        // The versions of a bot's instructions, what changed between two, and going back to one.
        "instructionHistory" => {
            let row = hub.store.bot(str_arg(&b, "botId")?)?.context("unknown bot")?;
            crate::chat::instruction_history::list(&hub.store, &row.config)?
        }
        "instructionDiff" => {
            let version =
                |key: &str| b[key].as_u64().and_then(|v| u32::try_from(v).ok()).context("from and to are versions");
            json!({"diff": crate::chat::instruction_history::diff(&hub.store, str_arg(&b, "botId")?, version("from")?, version("to")?)?})
        }
        "restoreInstructions" => {
            use crate::chat::instruction_history as history;
            let bot = str_arg(&b, "botId")?.to_owned();
            let version = b["version"].as_u64().and_then(|v| u32::try_from(v).ok()).context("version is required")?;
            let patch = json!({"id": bot, "description": history::text(&hub.store, &bot, version)?,
                history::REASON: format!("Restored version {version}")});
            let hub = hub.clone();
            let saved = tokio::task::spawn_blocking(move || {
                let saved = hub.update_bot(&patch)?;
                let notice = json!({"text": format!("Instructions restored to version {version}")});
                hub.add_entry(&Lane::main(&bot), EntryKind::Notice, hub.store.max_turn(&bot), &notice);
                anyhow::Ok(saved)
            })
            .await??;
            json!({"bot": saved})
        }
        // The roster as the user dragged it, top first.
        "reorderBots" => {
            let ids: Vec<String> = serde_json::from_value(b["ids"].clone()).context("ids is required")?;
            let hub = hub.clone();
            tokio::task::spawn_blocking(move || hub.reorder_bots(&ids)).await??;
            json!({})
        }
        // Every bot in section `from` moves to `to`; `null` or an empty name removes the section.
        "renameSection" => {
            const TO: &str = "`to` must be a section name or null";
            let from = str_arg(&b, "from")?.to_owned();
            // A missing `to` is refused, not read as null: a client bug must not strip every section.
            let to: Option<String> = serde_json::from_value(b.get("to").cloned().context(TO)?).context(TO)?;
            let hub = hub.clone();
            tokio::task::spawn_blocking(move || hub.rename_section(&from, to.as_deref())).await??;
            json!({})
        }
        "duplicateBot" => {
            let hub = hub.clone();
            let id = str_arg(&b, "botId")?.to_owned();
            json!({"bot": tokio::task::spawn_blocking(move || hub.duplicate_bot(&id)).await??})
        }
        "botUsage" => hub.budget.bot_usage(str_arg(&b, "botId")?, crate::store::now_ms()),
        // What this bot waits on: open approvals, routine runs and threads with unread replies.
        "botTasks" => {
            let bot = str_arg(&b, "botId")?;
            let approvals: Vec<Value> = hub
                .store
                .pending_approvals(bot)?
                .into_iter()
                .map(|entry| {
                    json!({
                        "id": entry.id,
                        "title": entry.data["title"].as_str().unwrap_or("Approval"),
                        "detail": entry.data["detail"].as_str().unwrap_or_default(),
                        "since": entry.created_at,
                    })
                })
                .collect();
            let runs: Vec<Value> = hub
                .routines
                .runs_for(bot)
                .into_iter()
                .map(|run| {
                    json!({
                        "id": run.id,
                        "routineId": run.routine_id,
                        "status": run.status,
                        "startedAt": run.started_at,
                        "finishedAt": run.finished_at,
                        "detail": run.detail,
                        "threadRoot": run.thread_root,
                    })
                })
                .collect();
            let threads: Vec<Value> = hub
                .store
                .thread_roots(bot)?
                .into_iter()
                .filter_map(|id| {
                    let unread = hub.store.thread_unread(&id);
                    (unread > 0).then(|| json!({"id": id, "unread": unread}))
                })
                .collect();
            json!({"approvals": approvals, "runs": runs, "threads": threads})
        }
        "deleteBot" => {
            hub.delete_bot(str_arg(&b, "botId")?)?;
            json!({})
        }
        // The user makes this bot the lead, in place of the one before.
        "setLead" => {
            crate::chat::lead::set(hub, str_arg(&b, "botId")?)?;
            json!({})
        }
        "markRead" => {
            hub.mark_read(str_arg(&b, "botId")?)?;
            json!({})
        }
        // One chunk of a file for a later `send` (`attachments`); base64 `data` at `offset`.
        "upload" => {
            use base64::Engine as _;
            let row = hub.store.bot(str_arg(&b, "botId")?)?.filter(|r| !r.deleted);
            let root = crate::chat::uploads::root(&row.ok_or_else(|| anyhow!("unknown bot"))?.config);
            let (id, name) = (str_arg(&b, "uploadId")?.to_owned(), str_arg(&b, "name")?.to_owned());
            let data =
                base64::engine::general_purpose::STANDARD.decode(str_arg(&b, "data")?).context("invalid data")?;
            let (offset, done) = (b["offset"].as_u64().unwrap_or(0), b["done"] == true);
            let attachment = tokio::task::spawn_blocking(move || {
                crate::chat::uploads::append(&root, &id, &name, offset, &data, done)
            })
            .await??;
            json!({"attachment": attachment})
        }
        // A sent file, back in chunks (chat previews on other devices).
        "readUpload" => {
            use base64::Engine as _;
            let row = hub.store.bot(str_arg(&b, "botId")?)?.filter(|r| !r.deleted);
            let root = crate::chat::uploads::root(&row.ok_or_else(|| anyhow!("unknown bot"))?.config);
            let id = str_arg(&b, "uploadId")?.to_owned();
            let offset = b["offset"].as_u64().unwrap_or(0);
            let (data, size) =
                tokio::task::spawn_blocking(move || crate::chat::uploads::read(&root, &id, offset, 384 * 1024))
                    .await??;
            json!({"data": base64::engine::general_purpose::STANDARD.encode(data), "size": size})
        }
        "send" => {
            let bot = str_arg(&b, "botId")?;
            let text = b["text"].as_str().unwrap_or_default().trim();
            let uploads: Vec<&str> =
                b["attachments"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
            if text.is_empty() && uploads.is_empty() {
                bail!("empty message");
            }
            let nonce = b["clientNonce"].as_str().unwrap_or_default();
            // A reply to a pending `ask_member` card answers it instead of starting a turn.
            if let Some(card) = b["replyTo"].as_str().filter(|id| !id.is_empty())
                && !text.is_empty()
                && hub.members.waiting(card)
                && hub.members.answer(card, "You", text)
            {
                return Ok(ControlFlow::Break(json!({"answered": true})));
            }
            if !nonce.is_empty()
                && let Some(e) = hub.store.find_by_nonce(bot, nonce)
            {
                return Ok(ControlFlow::Break(json!({"entry": e})));
            }
            let row = hub.store.bot(bot)?.filter(|r| !r.deleted).ok_or_else(|| anyhow!("unknown bot"))?;
            if crate::external::is_external(&row.config) {
                bail!("this bot runs in your terminal: reply there, or use its approval cards here");
            }
            // `threadId`: a side conversation (a document's `doc:<id>`, a routine's thread); the chat itself has none.
            let side = match b["threadId"].as_str().filter(|t| !t.is_empty()) {
                Some(root) if root.starts_with("doc:") => {
                    let id = root.strip_prefix("doc:").context("unknown document conversation")?;
                    hub.store.document(id)?.filter(|doc| doc.bot_id == bot).context("unknown document conversation")?;
                    Some(root.to_owned())
                }
                Some(root) => Some(root.to_owned()),
                None => None,
            };
            // `replyTo`: the message of this chat it answers (`chat::replies`).
            let reply = match b["replyTo"].as_str().filter(|id| !id.is_empty()) {
                Some(id) => Some(crate::chat::replies::quote(&hub.store, bot, id)?),
                None => None,
            };
            let lane = side.map_or_else(|| Lane::main(bot), |root| Lane::in_thread(bot, &root));
            let mut attachments = Vec::new();
            if !uploads.is_empty() {
                let root = crate::chat::uploads::root(&row.config);
                for id in uploads {
                    attachments.push(crate::chat::uploads::resolve(&root, id)?.1);
                }
            }
            let mut data = json!({"text": text, "clientNonce": nonce, "attachments": attachments});
            // What the user pasted rather than typed: memory never takes it as the user's own words.
            let pasted: Vec<&str> = b["pasted"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(str::trim)
                .filter(|p| !p.is_empty() && text.contains(p))
                .collect();
            if !pasted.is_empty() {
                data["pasted"] = json!(pasted);
            }
            if let Some(reply) = reply {
                data["replyTo"] = reply;
            }
            // Said on a voice call (on-device or speech to text): the apps show it in the call's conversation.
            if let Some(call) = b["call"].as_str() {
                data["call"] = crate::chat::calls::checked(call)?.into();
                crate::chat::calls::heard(hub, bot, call, caller.device_key())?;
            }
            json!({"entry": crate::chat::messages::post_in_lane(hub, &row.config, lane, data)?})
        }
        // A message sent on to another chat (the message menu's "Send to a channel").
        "forward" => {
            json!({"entry": crate::chat::forward::forward(hub, str_arg(&b, "entryId")?, str_arg(&b, "botId")?).await?})
        }
        // A voice call is on (its audio flows): the lead speaks first.
        "callStarted" => {
            let call = b["callId"].as_str().map(crate::chat::calls::checked).transpose()?;
            crate::chat::lead::call_started(hub, str_arg(&b, "botId")?, call)?;
            json!({})
        }
        // A finished voice call, as a line in the chat ("Voice chat · 0:16").
        "logCall" => crate::voice::receipts::log(hub, &b)?,
        // A voice call, owned by the host (`chat::calls`); only the device that starts it hears what its voice should
        // say.
        "startCall" => crate::chat::calls::start(hub, &b, caller.device_key()).await?,
        // `lines`: what was said on the call that the app hadn't sent yet, which the tool may hand on.
        "callTool" => {
            let call = crate::chat::calls::checked(str_arg(&b, "callId")?)?;
            let result = crate::chat::calls::tools::call(hub, call, str_arg(&b, "name")?, &b["arguments"], &b["lines"]);
            json!({"result": result.await})
        }
        "callLines" => {
            crate::chat::calls::add_lines(hub, crate::chat::calls::checked(str_arg(&b, "callId")?)?, &b["lines"])?;
            json!({})
        }
        // What a call carried, for its conversation: the chat an app holds may not reach back that far.
        "callEntries" => {
            let bot = str_arg(&b, "botId")?;
            let call = crate::chat::calls::checked(str_arg(&b, "callId")?)?;
            json!({"entries": hub.store.call_entries(bot, call, crate::chat::calls::CALL_ENTRIES)?})
        }
        "endCall" => {
            let call = crate::chat::calls::checked(str_arg(&b, "callId")?)?;
            let seconds = b["seconds"].as_u64().unwrap_or(0);
            json!({"entry": crate::chat::calls::end(hub, str_arg(&b, "botId")?, call, seconds, &b["lines"])?})
        }
        "stop" => {
            hub.stop_bot(str_arg(&b, "botId")?)?;
            json!({})
        }
        "tokenBudgets" => hub.budget.status(crate::store::now_ms()),
        "setTokenBudget" => {
            let limit = b["limit"].as_u64();
            hub.budget.set_limit(&hub.store, str_arg(&b, "botId")?, limit)?;
            hub.budget.status(crate::store::now_ms())
        }
        "clearFailedRuns" => {
            let cleared = hub.routines.clear_failed(&hub.store, b["botId"].as_str())?;
            json!({"cleared": cleared})
        }
        "exportBot" => {
            let row = hub.store.bot(str_arg(&b, "botId")?)?.context("unknown bot")?;
            crate::bundle::export(&[row.config])?
        }
        "retireDormantSkills" => {
            let hub = hub.clone();
            let turned_off =
                tokio::task::spawn_blocking(move || crate::market::retire_dormant_skills(&hub, crate::store::now_ms()))
                    .await??;
            json!({"turnedOff": turned_off})
        }
        "doctor" => crate::doctor::report(hub)?,
        "stopAll" => json!({"stopped": hub.stop_all()?}),
        "switchBack" => {
            hub.send_cmd(str_arg(&b, "botId")?, Cmd::SwitchBack)?;
            json!({})
        }
        "newSession" => {
            let bot = str_arg(&b, "botId")?;
            if !hub.store.bot(bot)?.is_some_and(|r| crate::external::is_external(&r.config)) {
                hub.send_cmd(bot, Cmd::NewSession)?;
            }
            json!({})
        }
        "memory" | "memoryFile" | "brains" | "createBrain" | "renameBrain" | "joinBrain" | "leaveBrain"
        | "deleteBrain" | "exportBrain" | "importBrain" => crate::chat::memory::call(hub, method, &b).await?,
        "importAgentMemory" => {
            crate::chat::memory::import_agent_memory(hub, str_arg(&b, "botId")?, &b["facts"]).await?
        }
        "library" => crate::chat::library::list(hub, str_arg(&b, "botId")?)?,
        "readArtifact" | "renameArtifact" => crate::chat::artifacts::api(hub, method, &b).await?,
        "editHandoff" | "keepConversation" => crate::chat::handoff::call(hub, method, &b)?,
        "react" => {
            let e = hub.react(str_arg(&b, "entryId")?, str_arg(&b, "emoji")?)?;
            json!({"entry": e})
        }
        // What the bot would do with a command: the same decision a real request gets, so a rule editor tests rules
        // without copying their logic. `rules` tests an unsaved list; without it the bot's saved rules. The quick rules
        // come from `actionRules`/`actionRulesOn` when sent, else from the bot.
        "testApprovalRule" => {
            let row =
                hub.store.bot(str_arg(&b, "botId")?)?.filter(|r| !r.deleted).ok_or_else(|| anyhow!("unknown bot"))?;
            let rules: Vec<crate::agent::approval_rules::ApprovalRule> = match b.get("rules") {
                Some(list) if !list.is_null() => serde_json::from_value(list.clone())?,
                _ => row.config.approval_rules.clone(),
            };
            crate::agent::approval_rules::validate(&rules)?;
            // An unsaved quick setting is tried as sent; `actionRulesOn` false keeps it off. Without it, the bot's own.
            let sent_quick = b.get("actionRules").is_some_and(Value::is_object);
            let quick: Vec<crate::agent::approval_rules::ApprovalRule> = if sent_quick {
                if b.get("actionRulesOn").and_then(Value::as_bool).unwrap_or(true) {
                    crate::agent::approval_rules::quick_rules(&serde_json::from_value(b["actionRules"].clone())?)
                } else {
                    Vec::new()
                }
            } else if row.config.action_rules_on {
                crate::agent::approval_rules::quick_rules(&row.config.action_rules)
            } else {
                Vec::new()
            };
            let command = str_arg(&b, "command")?;
            let kind = b["kind"].as_str().unwrap_or("execute");
            let evaluation = crate::agent::approval_rules::evaluate(
                &rules,
                &quick,
                row.config.permission,
                kind,
                Some(command),
                command,
            );
            let quick_not_enforced: Vec<Value> = crate::agent::approval_rules::QUICK_UNENFORCED
                .iter()
                .map(|(class, reason)| json!({"class": class, "reason": reason}))
                .collect();
            json!({"evaluation": evaluation, "quickNotEnforced": quick_not_enforced})
        }
        // The rule an "always allow" answer to this card means, to show (and let the person edit) before it is saved.
        "proposeRule" => {
            let e = hub.store.entry(str_arg(&b, "entryId")?).ok_or_else(|| anyhow!("unknown card"))?;
            if e.kind != EntryKind::Permission.as_str() {
                bail!("That isn't an approval card");
            }
            match crate::agent::always_rule::propose(&e.data) {
                Ok(rule) => json!({"rule": rule}),
                Err(refusal) => json!({"rule": null, "refusal": refusal, "reason": refusal.reason()}),
            }
        }
        "respondPermission" => {
            let entry_id = str_arg(&b, "entryId")?;
            let e = hub.store.entry(entry_id).ok_or_else(|| anyhow!("unknown card"))?;
            if e.kind != EntryKind::Permission.as_str() {
                bail!("That isn't an approval card");
            }
            let option_id = b["optionId"].as_str().map(str::to_owned);
            // The card is the effect's key: the first decision is the one that happens. The same
            // answer again (another device, a retry) gets the card back; a different one is refused.
            match e.data["status"].as_str() {
                Some("pending") => {}
                Some("answered") if e.data["selected"].as_str() == option_id.as_deref() => {
                    return Ok(ControlFlow::Break(json!({"entry": e})));
                }
                Some("answered") => bail!("This approval was already answered with another choice"),
                _ => bail!("This approval is closed: its turn ended or was stopped"),
            }
            // "Always allow" with a rule: check it, and keep it for the bot before the answer goes out.
            if let Some(rule) = b.get("rule").filter(|r| r.is_object()) {
                save_always_rule(hub, &e, option_id.as_deref(), rule)?;
            }
            if e.data["mcpToolCallId"].is_string() {
                crate::market::vault::unlock(hub.clone()).await?;
            }
            if crate::mcp::policy::respond(hub, entry_id, option_id.as_deref())? {
                return Ok(ControlFlow::Break(json!({})));
            }
            // A terminal session's hook is waiting for this, not a bot actor.
            if hub.external.answer(hub, entry_id, option_id.as_deref()) {
                return Ok(ControlFlow::Break(json!({})));
            }
            // A card in a group belongs to the bot that asked.
            let bot = e.data["author"].as_str().unwrap_or(&e.bot_id);
            let actor = Some(crate::api::devices::actor(hub, caller));
            hub.send_cmd(bot, Cmd::Permission { entry_id: entry_id.to_owned(), option_id, actor })?;
            json!({})
        }
        // The person picks the step up (a CAPTCHA, a login): the card names who has it and the bot's agent
        // starts nothing new until it is done.
        "takeTakeover" => {
            let entry_id = str_arg(&b, "entryId")?;
            let e = hub.store.entry(entry_id).ok_or_else(|| anyhow!("unknown card"))?;
            let actor = crate::api::devices::actor(hub, caller);
            let taken = crate::chat::takeover::taken(&e.data, &actor, crate::store::now_ms())
                .ok_or_else(|| anyhow!("this takeover request isn't waiting"))?;
            let reason = e.data["takeoverRequest"]["reason"].as_str().unwrap_or("a step for you");
            // A card in a group belongs to the bot that asked.
            let bot = e.data["author"].as_str().unwrap_or(&e.bot_id).to_owned();
            hub.set_entry(entry_id, &taken);
            crate::chat::takeover::take(hub, &bot, entry_id, &actor, reason);
            json!({"entry": hub.store.entry(entry_id)})
        }
        // The person did the step a bot asked for (a CAPTCHA, a login): the card closes, the agent is let go
        // and it goes on with what they say they did.
        "resolveTakeover" => {
            let entry_id = str_arg(&b, "entryId")?;
            let e = hub.store.entry(entry_id).ok_or_else(|| anyhow!("unknown card"))?;
            let note = b["note"].as_str().unwrap_or_default();
            let actor = crate::api::devices::actor(hub, caller);
            let done = crate::chat::takeover::resolved(&e.data, note, &actor, crate::store::now_ms())
                .ok_or_else(|| anyhow!("this takeover request isn't waiting or taken"))?;
            let bot = e.data["author"].as_str().unwrap_or(&e.bot_id).to_owned();
            // Let the agent go before the note lands, so the message it posts starts the turn.
            crate::chat::takeover::release(hub, &bot, entry_id);
            let row = hub.store.bot(&e.bot_id)?.filter(|r| !r.deleted).ok_or_else(|| anyhow!("unknown bot"))?;
            let note = note.trim();
            let text = if note.is_empty() { "I did it.".to_owned() } else { format!("I did it: {note}") };
            crate::chat::messages::post_in_lane(hub, &row.config, Lane::main(&e.bot_id), json!({"text": text}))?;
            hub.set_entry(entry_id, &done);
            json!({"entry": hub.store.entry(entry_id)})
        }
        "botDatabase" => {
            let bot = str_arg(&b, "botId")?;
            json!({"database": crate::sql::database(hub, bot)})
        }
        "setBotDatabase" => {
            let bot = str_arg(&b, "botId")?;
            hub.store.bot(bot)?.filter(|row| !row.deleted).ok_or_else(|| anyhow!("unknown bot"))?;
            crate::sql::set_database(&hub.store, bot, b["path"].as_str())?;
            json!({"database": crate::sql::database(hub, bot)})
        }
        "approvalHistory" => {
            let bot = str_arg(&b, "botId")?;
            json!({"approvals": hub.store.approvals_recent(bot, 100)})
        }
        "approvalLessons" => {
            let bot = str_arg(&b, "botId")?;
            json!({"lessons": hub.store.approval_lessons(bot, None)})
        }
        "decideApprovalLesson" => {
            let lesson =
                hub.store.approval_lesson(str_arg(&b, "lessonId")?).ok_or_else(|| anyhow!("unknown lesson"))?;
            let accept = b["accept"].as_bool().ok_or_else(|| anyhow!("`accept` is required"))?;
            if accept {
                // The rule only exists once the person keeps it; a refused save leaves the lesson waiting.
                let row = hub.store.bot(&lesson.bot_id)?.ok_or_else(|| anyhow!("unknown bot"))?;
                let rule: crate::agent::approval_rules::ApprovalRule = serde_json::from_value(lesson.rule.clone())?;
                let rules = crate::agent::always_rule::added(&row.config.approval_rules, rule);
                hub.update_bot(&json!({"id": lesson.bot_id, "approvalRules": rules}))?;
            }
            let status = if accept { "accepted" } else { "dismissed" };
            if !hub.store.decide_approval_lesson(&lesson.id, status)? {
                bail!("This lesson was already decided");
            }
            json!({"lesson": hub.store.approval_lesson(&lesson.id)})
        }
        _ => return Ok(ControlFlow::Continue(b)),
    }))
}

/// Adds the rule that goes with an "always allow" answer to the card's bot. Only `allow_always` carries one, and a rule
/// that chains commands or allows what no bot may run is refused (`agent::always_rule`).
fn save_always_rule(hub: &Hub, card: &crate::store::Entry, option_id: Option<&str>, rule: &Value) -> Result<()> {
    let chosen_always = card.data["options"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|o| o["optionId"].as_str() == option_id && o["kind"] == "allow_always");
    if !chosen_always {
        bail!("A rule is saved only with \"always allow\"");
    }
    let rule: crate::agent::approval_rules::ApprovalRule = serde_json::from_value(rule.clone())?;
    crate::agent::always_rule::check(&rule).map_err(|refusal| anyhow!(refusal.reason()))?;
    let row = hub.store.bot(&card.bot_id)?.filter(|r| !r.deleted).ok_or_else(|| anyhow!("unknown bot"))?;
    let rules = crate::agent::always_rule::added(&row.config.approval_rules, rule);
    hub.update_bot(&json!({"id": card.bot_id, "approvalRules": rules}))?;
    Ok(())
}
