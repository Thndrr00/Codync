//! The remaining agentes.chat host methods. The TUI renders host state; it never decides it.

use super::Client;
use serde_json::Value;

impl Client {
    async fn agentes_call(&self, method: &str, body: &Value) -> Result<Value, String> {
        self.call(method, body).await
    }

    pub async fn routine_poll_due(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("routinePollDue", body).await
    }
    pub async fn attachment_cap(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("attachmentCap", body).await
    }
    pub async fn appended_keys(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("appendedKeys", body).await
    }
    pub async fn arrives_now(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("arrivesNow", body).await
    }
    pub async fn waiting_on_you(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("waitingOnYou", body).await
    }
    pub async fn approval_order(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("approvalOrder", body).await
    }
    pub async fn approval_may_run(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("approvalMayRun", body).await
    }
    pub async fn sight(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("sight", body).await
    }
    pub async fn outage_notice(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("outageNotice", body).await
    }
    pub async fn connect_routine(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("connectRoutine", body).await
    }
    pub async fn tmp_pressure(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("tmpPressure", body).await
    }
    pub async fn message_origin(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("messageOrigin", body).await
    }
    pub async fn os_permission_wait(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("osPermissionWait", body).await
    }
    pub async fn improvement_apply(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("improvementApply", body).await
    }
    pub async fn ask_kind(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("askKind", body).await
    }
    pub async fn ask_speed(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("askSpeed", body).await
    }
    pub async fn run_stages(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("runStages", body).await
    }
    pub async fn approvals_level(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("approvalsLevel", body).await
    }
    pub async fn approval_asks(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("approvalAsks", body).await
    }
    pub async fn keep_running(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("keepRunning", body).await
    }
    pub async fn agent_intent(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("agentIntent", body).await
    }
    pub async fn computer_maintenance(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("computerMaintenance", body).await
    }
    pub async fn proposed_agent(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("proposedAgent", body).await
    }
    pub async fn shared_setup(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("sharedSetup", body).await
    }
    pub async fn resourceful(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("resourceful", body).await
    }
    pub async fn live_block(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("liveBlock", body).await
    }
    pub async fn ui_action(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("uiAction", body).await
    }
    pub async fn personal_mode(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("personalMode", body).await
    }
    pub async fn agent_pass(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("agentPass", body).await
    }
    pub async fn context_window(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("contextWindow", body).await
    }
    pub async fn team_coordinator(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("teamCoordinator", body).await
    }
    pub async fn handoff_result(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("handoffResult", body).await
    }
    pub async fn connector_account(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("connectorAccount", body).await
    }
    pub async fn sign_in_method(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("signInMethod", body).await
    }
    pub async fn agent_tombstone(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("agentTombstone", body).await
    }
    pub async fn burst_request(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("burstRequest", body).await
    }
    pub async fn catch_up_check(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("catchUpCheck", body).await
    }
    pub async fn resume_anchor(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("resumeAnchor", body).await
    }
    pub async fn turn_verdict(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("turnVerdict", body).await
    }
    pub async fn claim_admissible(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("claimAdmissible", body).await
    }
    pub async fn choice_card(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("choiceCard", body).await
    }
    pub async fn message_link(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("messageLink", body).await
    }
    pub async fn agent_voice(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("agentVoice", body).await
    }
    pub async fn tool_set(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("toolSet", body).await
    }
    pub async fn mission_worktree(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("missionWorktree", body).await
    }
    pub async fn person_facts(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("personFacts", body).await
    }
    pub async fn routine_handoff(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("routineHandoff", body).await
    }
    pub async fn untrusted_block(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("untrustedBlock", body).await
    }
    pub async fn public_url(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("publicUrl", body).await
    }
    pub async fn stuck_run(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("stuckRun", body).await
    }
    pub async fn autonomy(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("autonomy", body).await
    }
    pub async fn may_call(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("mayCall", body).await
    }
    pub async fn code_verdict(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("codeVerdict", body).await
    }
    pub async fn mission_limits(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("missionLimits", body).await
    }
    pub async fn image_size(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("imageSize", body).await
    }
    pub async fn routine_pause(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("routinePause", body).await
    }
    pub async fn routine_catch_up(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("routineCatchUp", body).await
    }
    pub async fn routine_exhausted(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("routineExhausted", body).await
    }
    pub async fn memory_decay(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("memoryDecay", body).await
    }
    pub async fn message_preview(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("messagePreview", body).await
    }
    pub async fn file_gate(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("fileGate", body).await
    }
    pub async fn approval_cover(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("approvalCover", body).await
    }
    pub async fn cron_next(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("cronNext", body).await
    }
    pub async fn token_verdict(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("tokenVerdict", body).await
    }
    pub async fn loop_stopped(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("loopStopped", body).await
    }
    pub async fn later_delay(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("laterDelay", body).await
    }
    pub async fn wake_verdict(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("wakeVerdict", body).await
    }
    pub async fn room_clear(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("roomClear", body).await
    }
    pub async fn room_rank(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("roomRank", body).await
    }
    pub async fn key_line_retry(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("keyLineRetry", body).await
    }
    pub async fn rate_limited(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("rateLimited", body).await
    }
    pub async fn follow_due(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("followDue", body).await
    }
    pub async fn follow_may_schedule(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("followMaySchedule", body).await
    }
    pub async fn follow_verdict(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("followVerdict", body).await
    }
    pub async fn consult_expires(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("consultExpires", body).await
    }
    pub async fn consult_chain_ok(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("consultChainOk", body).await
    }
    pub async fn office_within(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("officeWithin", body).await
    }
    pub async fn routine_make_way(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("routineMakeWay", body).await
    }
    pub async fn device_power_refusal(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("devicePowerRefusal", body).await
    }
    pub async fn connect_link_commands(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("connectLinkCommands", body).await
    }
    pub async fn connect_link_usable(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("connectLinkUsable", body).await
    }
    pub async fn connect_link_state(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("connectLinkState", body).await
    }
    pub async fn profile_holder(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("profileHolder", body).await
    }
    pub async fn profile_take(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("profileTake", body).await
    }
    pub async fn viewer_slot_free(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("viewerSlotFree", body).await
    }
    pub async fn terminal_slot_free(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("terminalSlotFree", body).await
    }
    pub async fn stream_backlog(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("streamBacklog", body).await
    }
    pub async fn device_poll_state(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("devicePollState", body).await
    }
    pub async fn reconnect_ok(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("reconnectOk", body).await
    }
    pub async fn sign_in_verdict(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("signInVerdict", body).await
    }
    pub async fn sign_in_spent(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("signInSpent", body).await
    }
    pub async fn rrule_next(&self, body: &Value) -> Result<Value, String> {
        self.agentes_call("rruleNext", body).await
    }
}
