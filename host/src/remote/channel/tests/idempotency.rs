//! A channel write follows the HTTP API's idempotency rule, with its key in the envelope.

use super::*;

#[tokio::test]
async fn the_envelope_key_never_reaches_the_method() {
    let hub = temp_hub();
    let key = paired_phone(&hub).await;
    let mut phone = Phone::direct(&hub, key);
    assert!(matches!(phone.hello(&hub, false).await, Out::Msg(v) if v["t"] == "welcome"));
    // resolveAction takes only id and decision: a leaked `ik` in the body fails its parse.
    let reply = phone.call_keyed(1, "resolveAction", json!({"id": "missing", "decision": "approve"}), "k1").await;
    assert_eq!(reply["err"]["message"], "unknown document review", "{reply}");
}

#[tokio::test]
async fn a_key_kept_by_the_http_api_replays_on_the_channel() {
    let hub = temp_hub();
    let key = paired_phone(&hub).await;
    let mut phone = Phone::direct(&hub, key);
    assert!(matches!(phone.hello(&hub, false).await, Out::Msg(v) if v["t"] == "welcome"));
    let body = json!({"allowedAgentEndpoints": []});
    // What POST /api/{method} does around dispatch: the same helper, caller and store.
    let caller = Caller::Device { key: phone.dk(), scopes: Vec::new() };
    let kept = api::idempotency::execute(&hub.store, &caller, "setServerSettings", Some("shared"), &body, || async {
        Ok(json!({"from": "http"}))
    })
    .await
    .expect("the HTTP call runs");
    assert_eq!(kept, json!({"from": "http"}));
    let replay = phone.call_keyed(1, "setServerSettings", body, "shared").await;
    assert_eq!(replay["ok"], kept, "the channel replays the answer HTTP kept");
}
