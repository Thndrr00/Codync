//! Tests for the event webhooks: the metadata they carry, their catalogue, several subscriptions
//! per computer, and real delivery against a local HTTP receiver (signature, retry and backoff).
use super::*;
use crate::LockExt as _;
use crate::remote::identity::Identity;
use tokio::io::AsyncWriteExt as _;
use zeroize::Zeroizing;

fn entry_event(kind: &str, data: Value) -> Value {
    json!({"type":"entry","rev":4,"entry":{"id":"e","botId":"b","kind":kind,"data":data}})
}

#[test]
fn payloads_contain_only_approved_metadata() {
    let payload =
        metadata(&entry_event("user", json!({"text":"private message","token":"secret","path":"/private"}))).unwrap();
    assert_eq!(payload["event"], "entry");
    assert_eq!(payload["entityId"], "e");
    assert_eq!(payload["botId"], "b");
    let text = payload.to_string();
    for private in ["private message", "secret", "/private", "data"] {
        assert!(!text.contains(private), "{private} never leaves the host");
    }
    assert!(metadata(&json!({"type":"call","rev":4,"call":"private"})).is_none());
    assert!(metadata(&entry_event("user", json!({"internal":true}))).is_none());
    for (kind, data) in [("agent", json!({"text":"partial"})), ("tool", json!({})), ("notice", json!({"text":"x"}))] {
        let event = json!({"type":"entry","rev":5,"entry":{"id":"e","botId":"b","kind":kind,"data":data}});
        assert!(metadata(&event).is_none(), "{kind} is not a settled message");
    }
    let reply = json!({"type":"entry","rev":6,"entry":{"id":"e","botId":"b","kind":"agent","data":{"final":true}}});
    assert!(metadata(&reply).is_some());
}

/// A card waiting for the person is an approval, and so is its answer; a card that never was
/// pending (a tool update) is neither.
#[test]
fn an_approval_card_is_its_own_kind_and_never_carries_its_prompt() {
    let pending = metadata(&entry_event("permission", json!({"status":"pending","title":"Run rm -rf?"}))).unwrap();
    assert_eq!(pending["event"], "approval");
    assert_eq!(pending["entityId"], "e");
    assert_eq!(pending["state"], "pending");
    assert!(!pending.to_string().contains("Run rm -rf?"), "the card's text is not exported");
    let answered = metadata(&entry_event("permission", json!({"status":"answered","selected":"allow"}))).unwrap();
    assert_eq!(answered["state"], "answered");
    assert!(!answered.to_string().contains("allow"));
    for state in ["cancelled", "expired"] {
        assert!(metadata(&entry_event("permission", json!({"status":state}))).is_none(), "{state} is not news");
    }
}

/// A finished routine run and a problem report carry their id and state, never their text.
#[test]
fn routine_and_report_events_name_the_entity_and_its_state() {
    let routine = metadata(&json!({"type":"routine","rev":7,"routine":{
        "id":"run-1","routineId":"routine-1","botId":"b","state":"failed","detail":"private detail"}}))
    .unwrap();
    assert_eq!(routine["event"], "routine");
    assert_eq!(routine["entityId"], "run-1");
    assert_eq!(routine["routineId"], "routine-1");
    assert_eq!(routine["state"], "failed");
    assert!(!routine.to_string().contains("private detail"));
    let report = metadata(&json!({"type":"report","rev":8,"report":{
        "id":"report-1","state":"sent","kind":"crash","description":"private words"}}))
    .unwrap();
    assert_eq!(report["event"], "report");
    assert_eq!(report["entityId"], "report-1");
    assert_eq!(report["state"], "sent");
    assert!(report["botId"].is_null(), "a report need not belong to a bot");
    assert!(!report.to_string().contains("private words"));
}

#[test]
fn endpoints_kinds_and_secrets_are_validated_before_saving() {
    assert!(checked("http://127.0.0.1:9000/hook", &json!(["entry"])).is_ok());
    let (url, events) = checked("https://example.com", &json!(["artifact", "bot", "bot"])).unwrap();
    assert_eq!(url, "https://example.com/");
    assert_eq!(events, vec!["bot", "artifact"], "each selected kind is kept once, in the catalog order");
    for url in ["http://example.com", "https://user:password@example.com", "https://example.com/#fragment"] {
        assert!(checked(url, &json!(["entry"])).is_err());
    }
    assert!(checked("https://example.com", &json!([])).is_err());
    assert!(checked("https://example.com", &json!(["call"])).is_err());
    let all = ["bot", "entry", "artifact", "routine", "approval", "report"];
    assert!(checked("https://example.com", &json!(all)).is_ok());
    for kind in KINDS {
        assert!(checked("https://example.com", &json!([kind])).is_ok(), "{kind} is offered");
    }
}

#[test]
fn a_subscription_delivers_only_the_kinds_it_selected() {
    let subscription = Subscription {
        id: "one".into(),
        url: "https://example.com/hook".into(),
        events: vec!["approval".into(), "report".into()],
    };
    assert!(subscription.wants("approval"));
    assert!(subscription.wants("report"));
    assert!(!subscription.wants("entry"), "a chat message is not an approval");
    assert!(!subscription.wants("bot"));
}

#[test]
fn the_retry_policy_waits_longer_after_each_failed_attempt() {
    assert_eq!(retry_delays(), vec![Duration::from_secs(1), Duration::from_secs(2)]);
    assert_eq!(ATTEMPTS, 3, "the first attempt and its two retries");
}

#[test]
fn only_the_computer_owner_can_configure_external_delivery() {
    use crate::api::devices::{Caller, permit};
    use crate::store::Scope;
    let device = Caller::Device { key: "phone".into(), scopes: vec![Scope::Control] };
    for method in ["eventWebhooks", "setEventWebhook", "deleteEventWebhook"] {
        assert!(permit(&Caller::Local, method).is_ok());
        assert!(permit(&device, method).is_err());
    }
}

#[test]
fn a_refusal_the_receiver_means_is_not_retried() {
    assert!(!retryable(Some(400)));
    assert!(!retryable(Some(404)));
    assert!(!retryable(Some(422)));
    assert!(retryable(Some(408)));
    assert!(retryable(Some(429)));
    assert!(retryable(Some(500)));
    assert!(retryable(None), "a connection error is tried again");
}

fn hub(name: &str) -> (Arc<Hub>, std::path::PathBuf) {
    let dir = std::env::temp_dir().join(format!("codync-{name}-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let store = Store::open(&dir.join("codync.db")).unwrap();
    *store.secret_key.locked() = Some(Zeroizing::new(vec![0; 32]));
    let hub =
        Hub::new(store, "event-webhook-test".into(), Identity::load_or_create(&dir).unwrap(), "token".into(), 19226);
    (hub, dir)
}

/// Two subscriptions, one per kind: each hears its own event and its receipt is separate.
#[tokio::test]
async fn every_subscription_hears_the_event_it_selected() {
    let (hub, dir) = hub("webhook-fan-out");
    let entry_receiver = Receiver::start(&[200]).await;
    let approval_receiver = Receiver::start(&[200]).await;
    for (url, events, secret) in [
        (entry_receiver.url.clone(), json!(["entry"]), "a".repeat(32)),
        (approval_receiver.url.clone(), json!(["approval"]), "b".repeat(32)),
    ] {
        set(&hub, &json!({"url": url, "events": events, "secret": secret, "create": true})).await.unwrap();
    }
    let answer = view(&hub.store).unwrap();
    assert_eq!(answer["subscriptions"].as_array().unwrap().len(), 2);
    assert_eq!(answer["kinds"], json!(KINDS));

    let message = metadata(&entry_event("user", json!({"text":"one"}))).unwrap();
    fan_out(&hub, &message).await.unwrap();
    let approval = metadata(&entry_event("permission", json!({"status":"pending"}))).unwrap();
    fan_out(&hub, &approval).await.unwrap();

    let heard = entry_receiver.finish().await;
    assert_eq!(heard.len(), 1, "the entry subscription heard only the message");
    assert!(heard[0].1.contains("\"event\":\"entry\""));
    let heard = approval_receiver.finish().await;
    assert_eq!(heard.len(), 1, "the approval subscription heard only the card");
    assert!(heard[0].1.contains("\"event\":\"approval\""));
    // Each receipt names its own last delivery, so one endpoint's failure is not the other's.
    let rows = view(&hub.store).unwrap();
    for subscription in rows["subscriptions"].as_array().unwrap() {
        assert_eq!(subscription["lastDelivery"]["state"], "delivered");
    }
    drop(hub);
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn saving_an_unknown_or_duplicate_address_is_refused() {
    let (hub, dir) = hub("webhook-checked");
    let first =
        set(&hub, &json!({"url":"https://example.com/one","events":["entry"],"secret":"a".repeat(32)})).await.unwrap();
    let id = first["subscriptions"][0]["id"].as_str().unwrap().to_owned();
    let duplicate = set(&hub, &json!({"url":"https://example.com/one","events":["bot"],"secret":"b".repeat(32)}))
        .await
        .unwrap_err();
    assert!(duplicate.to_string().contains("already has an event webhook"), "{duplicate}");
    // Without an id and without `create`, a save edits the first (what an older client expects).
    let edited =
        set(&hub, &json!({"url":"https://example.com/one","events":["bot"],"secret":"c".repeat(32)})).await.unwrap();
    assert_eq!(edited["subscriptions"].as_array().unwrap().len(), 1, "editing the first adds nothing");
    assert_eq!(edited["subscriptions"][0]["events"], json!(["bot"]));
    // `create` adds a second.
    let added =
        set(&hub, &json!({"create":true,"url":"https://example.com/two","events":["report"],"secret":"d".repeat(32)}))
            .await
            .unwrap();
    assert_eq!(added["subscriptions"].as_array().unwrap().len(), 2, "create adds a subscription");
    let unknown =
        set(&hub, &json!({"id":"nope","url":"https://example.com/three","events":["bot"],"secret":"e".repeat(32)}))
            .await
            .unwrap_err();
    assert!(unknown.to_string().contains("not saved"), "{unknown}");
    // An edit keeps the saved secret when the field is left out.
    set(&hub, &json!({"id":id,"url":"https://example.com/one","events":["bot","report"]})).await.unwrap();
    let rows = view(&hub.store).unwrap();
    assert_eq!(rows["subscriptions"][0]["secret"], true);
    assert_eq!(rows["subscriptions"][0]["events"], json!(["bot", "report"]));
    // Removing one leaves the other and clears only its own secret.
    delete(&hub, &json!({"id":id})).unwrap();
    assert_eq!(view(&hub.store).unwrap()["subscriptions"].as_array().unwrap().len(), 1);
    assert!(hub.store.kv_get(&secret_slot(&id)).is_none());
    drop(hub);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_single_webhook_of_an_earlier_host_reads_as_the_first_subscription() {
    let store = Store::open(std::path::Path::new(":memory:")).unwrap();
    assert_eq!(saved(&store).unwrap(), vec![]);
    store.kv_set(LEGACY_CONFIG, r#"{"url":"https://example.com/hook","events":["entry"]}"#).unwrap();
    store.kv_set("events.webhook.secret", "vault:v1:kept").unwrap();
    let rows = saved(&store).unwrap();
    assert_eq!(rows.len(), 1, "one saved webhook is one subscription");
    assert_eq!(rows[0].id, DEFAULT_ID);
    assert_eq!(rows[0].events, vec!["entry"]);
    let answer = view(&store).unwrap();
    assert_eq!(answer["subscriptions"][0]["url"], "https://example.com/hook");
    assert_eq!(answer["subscriptions"][0]["secret"], true, "the earlier secret slot is reused");
    assert_eq!(answer["url"], "https://example.com/hook", "the flat fields still describe the first webhook");
    // The first save writes the new list and drops the old key, so the legacy row never returns.
    write(&store, &[]).unwrap();
    assert!(store.kv_get(LEGACY_CONFIG).is_none());
    assert_eq!(saved(&store).unwrap(), Vec::new());
}

/// One signed delivery, with the receiver answering 500 twice and then 200.
#[tokio::test]
async fn delivery_retries_the_signed_body_until_the_receiver_accepts() {
    let receiver = Receiver::retrying(3).await;
    let secret = "a".repeat(32);
    let payload = json!({"version":1,"id":"e1","event":"entry","at":1,"rev":2,"entityId":"x","botId":"b"});
    let client = reqwest::Client::builder().redirect(reqwest::redirect::Policy::none()).build().unwrap();
    let waited = vec![Duration::ZERO, Duration::ZERO];
    let attempted = post(&client, &receiver.url, &secret, &payload, &waited, || true).await;
    assert!(attempted.delivered);
    assert_eq!(attempted.attempts, 3);
    assert_eq!(attempted.status, Some(200));
    for (head, body) in receiver.finish().await {
        let signature = signature_of(&head).expect("the signature header");
        assert_eq!(signature, crate::design::webhooks::signature(&secret, body.as_bytes()));
        assert!(body.contains("\"id\":\"e1\""), "the metadata body is unchanged");
    }
}

/// The real policy: each failed attempt waits before the next, and the receiver sees it.
#[tokio::test(start_paused = true)]
async fn the_retry_policy_backs_off_between_attempts() {
    let receiver = Receiver::retrying(3).await;
    let secret = "c".repeat(32);
    let payload = json!({"version":1,"id":"e2","event":"routine","at":1,"rev":3,"entityId":"run","botId":"b"});
    let client = reqwest::Client::builder().redirect(reqwest::redirect::Policy::none()).build().unwrap();
    let attempted = post(&client, &receiver.url, &secret, &payload, &retry_delays(), || true).await;
    assert!(attempted.delivered);
    let heard = receiver.finish_timed().await;
    assert_eq!(heard.len(), 3);
    assert!(
        heard[1].0.saturating_duration_since(heard[0].0) >= Duration::from_secs(1),
        "the first retry waits a second"
    );
    assert!(heard[2].0.saturating_duration_since(heard[1].0) >= Duration::from_secs(2), "the second retry waits two");
}

/// A 400 means the receiver will not take it: one attempt, no waiting.
#[tokio::test]
async fn a_definite_refusal_stops_after_one_attempt() {
    let receiver = Receiver::start(&[400]).await;
    let client = reqwest::Client::builder().redirect(reqwest::redirect::Policy::none()).build().unwrap();
    let payload = json!({"version":1,"id":"e3","event":"bot","at":1,"rev":1,"entityId":"b","botId":"b"});
    let attempted = post(&client, &receiver.url, &"b".repeat(32), &payload, &retry_delays(), || true).await;
    assert!(!attempted.delivered);
    assert_eq!(attempted.attempts, 1);
    assert_eq!(attempted.status, Some(400));
    receiver.finish().await;
}

/// A local HTTP receiver: answers each request with the next status in `statuses`, and records when
/// each request arrived so a test can check the backoff.
struct Receiver {
    url: String,
    task: tokio::task::JoinHandle<Vec<(std::time::Instant, String, String)>>,
}

impl Receiver {
    /// Answers `500` to every request but the last, which gets `200`.
    async fn retrying(requests: usize) -> Self {
        let statuses: Vec<u16> = (1..=requests).map(|n| if n == requests { 200 } else { 500 }).collect();
        Self::start(&statuses).await
    }

    async fn start(statuses: &[u16]) -> Self {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/hook", listener.local_addr().unwrap());
        let statuses = statuses.to_vec();
        let task = tokio::spawn(async move {
            let mut heard = Vec::new();
            for status in statuses {
                let (mut socket, _) = listener.accept().await.unwrap();
                let arrived = std::time::Instant::now();
                let request = read_request(&mut socket).await;
                let (head, body) = request.split_once("\r\n\r\n").expect("a request");
                let line = format!("HTTP/1.1 {status} X\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                socket.write_all(line.as_bytes()).await.unwrap();
                heard.push((arrived, head.to_owned(), body.to_owned()));
            }
            heard
        });
        Self { url, task }
    }

    async fn finish(self) -> Vec<(String, String)> {
        self.task.await.unwrap().into_iter().map(|(_, head, body)| (head, body)).collect()
    }

    async fn finish_timed(self) -> Vec<(std::time::Instant, String)> {
        self.task.await.unwrap().into_iter().map(|(at, head, _)| (at, head)).collect()
    }
}

fn signature_of(head: &str) -> Option<String> {
    head.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        name.eq_ignore_ascii_case("x-codync-signature").then(|| value.trim().to_owned())
    })
}

/// Reads one HTTP request, headers and body, so the test can check the exact bytes signed.
async fn read_request(socket: &mut tokio::net::TcpStream) -> String {
    use tokio::io::AsyncReadExt as _;
    let mut data = Vec::new();
    let mut buffer = [0_u8; 4096];
    loop {
        let read = socket.read(&mut buffer).await.unwrap();
        if read == 0 {
            break;
        }
        data.extend_from_slice(&buffer[..read]);
        let Some(start) = body_start(&data) else { continue };
        let head = String::from_utf8_lossy(&data[..start]).to_string();
        let length = head
            .lines()
            .find_map(|line| {
                line.to_ascii_lowercase()
                    .strip_prefix("content-length:")
                    .map(|value| value.trim().parse::<usize>().unwrap_or(0))
            })
            .unwrap_or(0);
        if data.len() >= start + length {
            break;
        }
    }
    String::from_utf8_lossy(&data).into_owned()
}

fn body_start(data: &[u8]) -> Option<usize> {
    data.windows(4).position(|window| window == b"\r\n\r\n").map(|at| at + 4)
}
