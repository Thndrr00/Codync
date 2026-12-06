//! Typed calls for the behaviors brought from agentes.chat. The TUI renders host state; it never
//! decides any of it. Mirrors the methods in `chat/*`.

use super::Client;
use serde_json::{Value, json};

impl Client {
    pub async fn presence(&self, bot: &str) -> Result<Option<Value>, String> {
        let res = self.call("botPresence", &json!({"botId": bot})).await?;
        let status = res["status"].clone();
        Ok((!status.is_null()).then_some(status))
    }

    pub async fn set_presence(&self, bot: &str, status: &str, until: Option<i64>) -> Result<Option<Value>, String> {
        let res = self.call("botPresence", &json!({"botId": bot, "status": status, "until": until})).await?;
        let status = res["status"].clone();
        Ok((!status.is_null()).then_some(status))
    }

    pub async fn setup(&self, bot: &str) -> Result<Value, String> {
        self.call("botSetup", &json!({"botId": bot})).await
    }

    pub async fn stretch_card(&self, agent: &str, reason: &str) -> Result<Value, String> {
        self.call("stretchCard", &json!({"agent": agent, "reason": reason})).await
    }

    pub async fn approval_card(&self, agent: &str, reason: &str, request: &str) -> Result<Value, String> {
        self.call("agentApproval", &json!({"agent": agent, "reason": reason, "requestId": request})).await
    }

    pub async fn decide_approval(&self, card: &Value, option: &str) -> Result<Value, String> {
        self.call("agentApproval", &json!({"op": "decide", "card": card, "option": option})).await
    }

    pub async fn vault_mask(&self, name: &str, secret: &str, source: &str) -> Result<Value, String> {
        self.call("vaultMask", &json!({"name": name, "secret": secret, "source": source})).await
    }

    pub async fn agent_quality(&self, weeks: &[Value]) -> Result<Value, String> {
        self.call("agentQuality", &json!({"weeks": weeks})).await
    }

    pub async fn agent_proxy(&self, address: Option<&str>, tested: bool, text: &str) -> Result<Value, String> {
        self.call("agentProxy", &json!({"address": address, "tested": tested, "text": text})).await
    }

    pub async fn mcp_tool(
        &self,
        enabled: bool,
        hidden: bool,
        approved: bool,
        vault_key: Option<&str>,
    ) -> Result<Value, String> {
        self.call(
            "mcpTool",
            &json!({"enabled": enabled, "hidden": hidden, "approved": approved, "vaultKey": vault_key}),
        )
        .await
    }

    pub async fn mcp_tools(&self, tools: &[Value], hidden: &[String]) -> Result<Value, String> {
        self.call("mcpTools", &json!({"tools": tools, "hidden": hidden})).await
    }

    pub async fn egress_allowed(&self, address: &str, listed: &[String]) -> Result<Value, String> {
        self.call("egressAllowed", &json!({"address": address, "listed": listed})).await
    }

    pub async fn turn_thread(&self, parts: usize, threads_on: bool, finished: bool) -> Result<Value, String> {
        self.call("turnThread", &json!({"parts": parts, "threadsOn": threads_on, "finished": finished})).await
    }

    pub async fn routine_report(&self, today_post: Option<&str>, text: &str, day: i64) -> Result<Value, String> {
        self.call("routineReport", &json!({"todayPost": today_post, "text": text, "day": day})).await
    }

    pub async fn attachment_tiles(&self, count: usize) -> Result<Value, String> {
        self.call("attachmentTiles", &json!({"count": count})).await
    }

    pub async fn boot_read(&self, returning: bool, live: bool) -> Result<Value, String> {
        self.call("bootRead", &json!({"returning": returning, "live": live})).await
    }

    pub async fn frame_clock(
        &self,
        paused: bool,
        holds: u32,
        idle_holds: u32,
        work_listeners: u32,
        idle_listeners: u32,
    ) -> Result<Value, String> {
        self.call(
            "frameClock",
            &json!({"paused": paused, "holds": holds, "idleHolds": idle_holds, "workListeners": work_listeners, "idleListeners": idle_listeners}),
        )
        .await
    }

    pub async fn chat_scroll(&self, appended: &[Value], landed: &[String], opened_at: i64) -> Result<Value, String> {
        self.call("chatScroll", &json!({"appended": appended, "landed": landed, "openedAt": opened_at})).await
    }

    pub async fn savepoint_event(&self, body: &Value) -> Result<Value, String> {
        self.call("savepointEvent", body).await
    }

    pub async fn message_split(&self, text: &str, max: usize) -> Result<Value, String> {
        self.call("messageSplit", &json!({"text": text, "max": max})).await
    }

    pub async fn message_part_posting(&self, parts: usize, index: usize) -> Result<Value, String> {
        self.call("messagePartPosting", &json!({"parts": parts, "index": index})).await
    }

    pub async fn fact_lead(&self, text: &str, facts: &str) -> Result<Value, String> {
        self.call("factLead", &json!({"text": text, "facts": facts})).await
    }

    pub async fn talk_work(&self, state: &str, mine: bool, for_me: bool) -> Result<Value, String> {
        self.call("talkWork", &json!({"state": state, "mine": mine, "forMe": for_me})).await
    }

    pub async fn talk_folds(&self, rows: &[Value]) -> Result<Value, String> {
        self.call("talkFolds", &json!({"rows": rows})).await
    }

    pub async fn claim_quotes(&self, sides: &[Value], agents: &[Value]) -> Result<Value, String> {
        self.call("claimQuotes", &json!({"sides": sides, "agents": agents})).await
    }

    pub async fn withheld_mcp(&self, withheld: &[Value], noted: &[String]) -> Result<Value, String> {
        self.call("withheldMcp", &json!({"withheld": withheld, "noted": noted})).await
    }
}
