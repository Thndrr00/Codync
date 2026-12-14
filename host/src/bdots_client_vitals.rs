#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/vitals.ts` (Apache 2.0): how fast an app runs where people use it.
//!
//! The launch the app reports: the cold start to its first screen and its first rows; the JavaScript thread's lag, kept
//! between two reports and cut at its newest, with a turn late enough to be the computer asleep counting none; the heap;
//! the reads a return to the app counts; and the socket's reconnects. A launch's phase by phase (the bundle, the splash's
//! first frame, the session ready, the splash gone, the first rows, the home's saved copy, the first five seconds'
//! requests, and whether nobody waited through it), sent once with the first report.
//!
//! Times are milliseconds on one steady clock; epoch milliseconds in the state below (`at` fields), already read from the
//! server's timestamps. Only `botInsights` uses this.

use serde_json::{Value, json};

/// How often the stall probe asks the JavaScript thread for a turn: how late each turn comes is the thread's lag.
pub const LAG_PROBE_MS: i64 = 250;

/// Lags kept between two reports, the newest.
pub const LAGS_KEPT: usize = 1200;

/// A turn later than this is the computer asleep or the process suspended, not the thread busy: it counts no lag.
pub const SUSPENDED_MS: i64 = 60_000;

/// The reads a return to the app counts: those asked within this long of it.
pub const RETURN_WINDOW_MS: i64 = 10_000;

/// The first report waits this long after the launch for the first rows, then goes without them.
pub const FIRST_ROWS_WAIT_MS: i64 = 15_000;

/// An app that reports its launch's phases sends its first report no sooner than this after its start.
pub const STARTUP_WINDOW_MS: i64 = 5_000;

/// The apps that report: each one's web view is its own.
pub const VITALS_PLATFORMS: &[&str] = &["ios", "android", "web", "macos", "windows", "linux"];

/// In use; in between (a phone's notification shade: no return); away (hidden, in the background).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Presence {
    Front,
    Between,
    Away,
}

impl Presence {
    /// The word the server reads.
    pub fn as_str(self) -> &'static str {
        match self {
            Presence::Front => "front",
            Presence::Between => "between",
            Presence::Away => "away",
        }
    }

    /// A presence read from the server's word.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "front" => Some(Presence::Front),
            "between" => Some(Presence::Between),
            "away" => Some(Presence::Away),
            _ => None,
        }
    }
}

/// The lags' 95th percentile and worst, rounded; nothing for none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LagStats {
    pub p95: Option<i64>,
    pub max: Option<i64>,
}

/// What a launch has marked so far: one cold start, however many places the app opens since.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Marks {
    pub launched: bool,
    pub cold_start: Option<i64>,
    pub first_rows: Option<i64>,
    pub reported: bool,
}

/// A phone's launch phase by phase, sent once with its first report; a field left out when it wasn't measured.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StartupPhases {
    pub bundle_start_ms: Option<i64>,
    pub first_frame_ms: Option<i64>,
    pub ready_ms: Option<i64>,
    pub launched_ms: Option<i64>,
    pub first_rows_ms: Option<i64>,
    pub snapshot_hit: Option<bool>,
    pub snapshot_bytes: Option<i64>,
    pub snapshot_parse_ms: Option<i64>,
    pub requests_first5s: Option<i64>,
    pub warm: Option<bool>,
}

/// `values`' 95th percentile and worst; nothing for none.
pub fn lag_stats(values: &[i64]) -> LagStats {
    if values.is_empty() {
        return LagStats::default();
    }
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let index = ((0.95 * sorted.len() as f64) as usize).min(sorted.len() - 1);
    LagStats { p95: sorted.get(index).copied(), max: sorted.last().copied() }
}

/// One turn of the stall probe: the lag counted unless the turn came too late, and when the next turn is due.
pub fn probe_tick(now: i64, due: i64, lags: &mut Vec<i64>) -> i64 {
    let late = now - due;
    if late <= SUSPENDED_MS {
        lags.push(late.max(0));
        if lags.len() > LAGS_KEPT {
            lags.remove(0);
        }
    }
    now + LAG_PROBE_MS
}

/// How long since the app's start; nothing when this opening can't be timed.
pub fn since_start(now: i64, started_at: Option<i64>) -> Option<i64> {
    started_at.map(|start| now - start)
}

/// The heap a report carries: only a positive one.
pub fn heap_bytes(heap: Option<i64>) -> Option<i64> {
    heap.filter(|bytes| *bytes > 0)
}

/// The reconnects a report carries: only when the socket came back.
pub fn counts_reconnect(count: i64) -> Option<i64> {
    (count > 0).then_some(count)
}

/// The reads a return to the app counts: those asked since it left.
pub fn reads_per_return(reads: i64, before: i64) -> i64 {
    reads - before
}

/// The first screen is in view: the cold start ends here, the first mark kept.
pub fn mark_in_view(cold_start: Option<i64>, since: Option<i64>) -> Option<i64> {
    cold_start.or(since)
}

/// The app is in use: its launch screen left, or its first screen painted.
pub fn mark_launched_at(marks: Marks, since: Option<i64>) -> Marks {
    if marks.launched {
        return marks;
    }
    Marks { launched: true, cold_start: marks.cold_start.or(since), ..marks }
}

/// The first list with rows is on screen.
pub fn mark_first_rows(first_rows: Option<i64>, since: Option<i64>) -> Option<i64> {
    first_rows.or(since)
}

/// The stall probe runs only while the app is in front.
pub fn probes_front(presence: Presence) -> bool {
    presence == Presence::Front
}

/// A launch already reported, or one not yet launched and away: no timer goes round.
pub fn skips_row_wait(marks: &Marks, presence: Presence) -> bool {
    marks.reported || (!marks.launched && presence == Presence::Away)
}

/// The app came back: in front now, away before.
pub fn return_to_front(last: Presence, presence: Presence) -> bool {
    presence == Presence::Front && last == Presence::Away
}

/// What the last presence is after a change: in between (a phone's shade) keeps the one before.
pub fn next_last(last: Presence, presence: Presence) -> Presence {
    if presence == Presence::Between { last } else { presence }
}

/// The first report's wait for the first rows is over.
pub fn waited_for_rows(since: Option<i64>) -> bool {
    since.is_none_or(|since| since > FIRST_ROWS_WAIT_MS)
}

/// The first report's startup window is over (an app without phases has none).
pub fn startup_window_over(since: Option<i64>, has_startup: bool) -> bool {
    !has_startup || since.is_none_or(|since| since >= STARTUP_WINDOW_MS)
}

/// Whether the first report goes now: the app is in use, its first rows are drawn (or the wait is over), and the
/// startup window has passed.
pub fn first_report_ready(marks: &Marks, since: Option<i64>, has_startup: bool) -> bool {
    marks.launched && (marks.first_rows.is_some() || waited_for_rows(since)) && startup_window_over(since, has_startup)
}

/// The launch's phases that were measured, by their report's names.
pub fn startup_measured(phases: &StartupPhases) -> Vec<&'static str> {
    let mut measured = Vec::new();
    if phases.bundle_start_ms.is_some() {
        measured.push("bundleStartMs");
    }
    if phases.first_frame_ms.is_some() {
        measured.push("firstFrameMs");
    }
    if phases.ready_ms.is_some() {
        measured.push("readyMs");
    }
    if phases.launched_ms.is_some() {
        measured.push("launchedMs");
    }
    if phases.first_rows_ms.is_some() {
        measured.push("firstRowsMs");
    }
    if phases.snapshot_hit.is_some() {
        measured.push("snapshotHit");
    }
    if phases.snapshot_bytes.is_some() {
        measured.push("snapshotBytes");
    }
    if phases.snapshot_parse_ms.is_some() {
        measured.push("snapshotParseMs");
    }
    if phases.requests_first5s.is_some() {
        measured.push("requestsFirst5s");
    }
    if phases.warm.is_some() {
        measured.push("warm");
    }
    measured
}

/// A launch's phases as its report carries them: a field left out when it wasn't measured.
pub fn startup_json(phases: &StartupPhases) -> Value {
    let mut object = serde_json::Map::new();
    if let Some(value) = phases.bundle_start_ms {
        object.insert("bundleStartMs".to_owned(), json!(value));
    }
    if let Some(value) = phases.first_frame_ms {
        object.insert("firstFrameMs".to_owned(), json!(value));
    }
    if let Some(value) = phases.ready_ms {
        object.insert("readyMs".to_owned(), json!(value));
    }
    if let Some(value) = phases.launched_ms {
        object.insert("launchedMs".to_owned(), json!(value));
    }
    if let Some(value) = phases.first_rows_ms {
        object.insert("firstRowsMs".to_owned(), json!(value));
    }
    if let Some(value) = phases.snapshot_hit {
        object.insert("snapshotHit".to_owned(), json!(value));
    }
    if let Some(value) = phases.snapshot_bytes {
        object.insert("snapshotBytes".to_owned(), json!(value));
    }
    if let Some(value) = phases.snapshot_parse_ms {
        object.insert("snapshotParseMs".to_owned(), json!(value));
    }
    if let Some(value) = phases.requests_first5s {
        object.insert("requestsFirst5s".to_owned(), json!(value));
    }
    if let Some(value) = phases.warm {
        object.insert("warm".to_owned(), json!(value));
    }
    Value::Object(object)
}

/// The state the card reads.
pub fn view() -> Value {
    let lags: Vec<i64> = (1..=100).collect();
    let stats = lag_stats(&lags);
    let phases = StartupPhases {
        bundle_start_ms: Some(40),
        first_frame_ms: Some(120),
        ready_ms: Some(300),
        launched_ms: Some(360),
        first_rows_ms: Some(900),
        snapshot_hit: Some(true),
        snapshot_bytes: Some(204_800),
        snapshot_parse_ms: Some(12),
        requests_first5s: Some(18),
        warm: Some(false),
    };
    let marks = Marks { launched: true, cold_start: Some(150), first_rows: Some(900), reported: false };
    let earlier = Marks::default();
    let mut probes = vec![1, 2];
    let probe_due = probe_tick(1_250, 1_000, &mut probes);
    let mut suspended = vec![1];
    let suspended_due = probe_tick(70_000, 1_000, &mut suspended);
    json!({
        "headline": format!("{} platforms · {} lags kept", VITALS_PLATFORMS.len(), LAGS_KEPT),
        "tone": "accent",
        "icon": "chart.line.uptrend.xyaxis",
        "probeMs": LAG_PROBE_MS,
        "lagsKept": LAGS_KEPT,
        "suspendedMs": SUSPENDED_MS,
        "returnWindowMs": RETURN_WINDOW_MS,
        "firstRowsWaitMs": FIRST_ROWS_WAIT_MS,
        "startupWindowMs": STARTUP_WINDOW_MS,
        "platforms": VITALS_PLATFORMS,
        "lag": { "p95": stats.p95, "max": stats.max, "none": lag_stats(&[]).p95 },
        "report": {
            "heap": heap_bytes(Some(104_857_600)),
            "noHeap": heap_bytes(Some(0)),
            "noneHeap": heap_bytes(None),
            "reconnects": counts_reconnect(2),
            "noReconnects": counts_reconnect(0),
            "reads": reads_per_return(9, 2),
        },
        "probe": {
            "counted": probes.len(),
            "due": probe_due,
            "suspended": suspended.len(),
            "suspendedDue": suspended_due,
        },
        "marks": {
            "inView": mark_in_view(None, Some(120)),
            "kept": mark_in_view(Some(100), Some(120)),
            "launched": mark_launched_at(earlier.clone(), Some(150)).cold_start,
            "rows": mark_first_rows(None, Some(400)),
            "rowsKept": mark_first_rows(Some(300), Some(400)),
            "since": since_start(1_000, Some(700)),
            "sinceNone": since_start(1_000, None),
        },
        "wait": {
            "ready": first_report_ready(&marks, Some(20_000), false),
            "early": first_report_ready(&marks, Some(1_000), true),
            "pending": first_report_ready(&earlier, Some(20_000), false),
            "startup": first_report_ready(&marks, Some(6_000), true),
            "waited": waited_for_rows(Some(20_000)),
            "notWaited": waited_for_rows(Some(1_000)),
            "windowOver": startup_window_over(Some(6_000), true),
            "noWindow": startup_window_over(Some(1_000), false),
            "skips": skips_row_wait(&Marks::default(), Presence::Away),
            "keeps": skips_row_wait(&Marks::default(), Presence::Front),
        },
        "presence": {
            "front": Presence::Front.as_str(),
            "parsed": Presence::parse("between").map_or("", Presence::as_str),
            "unknown": Presence::parse("nope").map_or("none", Presence::as_str),
            "probeFront": probes_front(Presence::Front),
            "probeAway": probes_front(Presence::Away),
            "returns": return_to_front(Presence::Away, Presence::Front),
            "same": return_to_front(Presence::Front, Presence::Front),
            "kept": next_last(Presence::Front, Presence::Between).as_str(),
            "moved": next_last(Presence::Front, Presence::Away).as_str(),
        },
        "startup": {
            "measured": startup_measured(&phases),
            "empty": startup_measured(&StartupPhases::default()),
            "warm": phases.warm,
            "snapshotHit": phases.snapshot_hit,
            "requests": phases.requests_first5s,
            "bundleMs": phases.bundle_start_ms,
            "readyMs": phases.ready_ms,
        },
        "line": format!("{} · {}", stats.p95.unwrap_or_default(), Presence::Front.as_str()),
        "summary": [
            { "key": "p95", "value": stats.p95.map_or(String::new(), |p95| p95.to_string()) },
            { "key": "max", "value": stats.max.map_or(String::new(), |max| max.to_string()) },
            { "key": "platforms", "value": VITALS_PLATFORMS.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lags_and_the_probe() {
        // the 95th percentile and the worst
        assert_eq!(lag_stats(&[]), LagStats::default());
        assert_eq!(lag_stats(&[4]), LagStats { p95: Some(4), max: Some(4) });
        assert_eq!(lag_stats(&[40, 4, 12, 8]), LagStats { p95: Some(40), max: Some(40) });
        let hundred: Vec<i64> = (1..=100).collect();
        assert_eq!(lag_stats(&hundred), LagStats { p95: Some(96), max: Some(100) });
        // a turn counts its lag unless it is too late (the computer asleep), and the next is due a probe later
        let mut lags = vec![1, 2];
        assert_eq!(probe_tick(1_250, 1_000, &mut lags), 1_500);
        assert_eq!(lags, [1, 2, 250]);
        let mut late = vec![1, 2];
        assert_eq!(probe_tick(1_000, 1_400, &mut late), 1_250);
        assert_eq!(late, [1, 2, 0]);
        let mut asleep = vec![1];
        assert_eq!(probe_tick(61_001, 1_000, &mut asleep), 61_251);
        assert_eq!(asleep, [1]);
        let mut edge = vec![];
        probe_tick(61_000, 1_000, &mut edge);
        assert_eq!(edge, [60_000]);
    }

    #[test]
    fn the_report() {
        // how long since the app's start
        assert_eq!(since_start(1_000, Some(700)), Some(300));
        assert_eq!(since_start(1_000, None), None);
        // the heap, only a positive one; the reconnects, only when the socket came back
        assert_eq!(heap_bytes(Some(100)), Some(100));
        assert_eq!(heap_bytes(Some(0)), None);
        assert_eq!(heap_bytes(Some(-5)), None);
        assert_eq!(heap_bytes(None), None);
        assert_eq!(counts_reconnect(2), Some(2));
        assert_eq!(counts_reconnect(0), None);
        assert_eq!(reads_per_return(9, 2), 7);
        assert_eq!(reads_per_return(9, 9), 0);
    }

    #[test]
    fn the_marks_and_the_wait() {
        // the first mark is kept
        assert_eq!(mark_in_view(None, Some(120)), Some(120));
        assert_eq!(mark_in_view(Some(100), Some(120)), Some(100));
        assert_eq!(mark_in_view(None, None), None);
        let launched = mark_launched_at(Marks::default(), Some(150));
        assert!(launched.launched);
        assert_eq!(launched.cold_start, Some(150));
        let again = mark_launched_at(Marks { launched: true, cold_start: Some(100), ..Marks::default() }, Some(150));
        assert_eq!(again.cold_start, Some(100));
        assert_eq!(mark_first_rows(None, Some(400)), Some(400));
        assert_eq!(mark_first_rows(Some(300), Some(400)), Some(300));
        // the first report's wait
        let marks = Marks { launched: true, first_rows: Some(900), ..Marks::default() };
        assert!(first_report_ready(&marks, Some(20_000), false));
        assert!(!first_report_ready(&marks, Some(1_000), true));
        assert!(!first_report_ready(&Marks::default(), Some(20_000), false));
        assert!(first_report_ready(&marks, Some(6_000), true));
        assert!(waited_for_rows(Some(20_000)));
        assert!(!waited_for_rows(Some(1_000)));
        assert!(waited_for_rows(None));
        assert!(startup_window_over(Some(6_000), true));
        assert!(!startup_window_over(Some(1_000), true));
        assert!(startup_window_over(Some(1_000), false));
        // a launch already reported, or one not yet launched and away, waits for no rows
        assert!(skips_row_wait(&Marks::default(), Presence::Away));
        assert!(!skips_row_wait(&Marks::default(), Presence::Front));
        assert!(skips_row_wait(&Marks { reported: true, ..Marks::default() }, Presence::Front));
        assert!(!skips_row_wait(&Marks { launched: true, ..Marks::default() }, Presence::Away));
    }

    #[test]
    fn the_presence() {
        assert_eq!(Presence::Front.as_str(), "front");
        assert_eq!(Presence::Between.as_str(), "between");
        assert_eq!(Presence::Away.as_str(), "away");
        assert_eq!(Presence::parse("front"), Some(Presence::Front));
        assert_eq!(Presence::parse("between"), Some(Presence::Between));
        assert_eq!(Presence::parse("away"), Some(Presence::Away));
        assert_eq!(Presence::parse("nope"), None);
        // the probe runs only in front; a return is away then front; in between keeps the one before
        assert!(probes_front(Presence::Front));
        assert!(!probes_front(Presence::Between));
        assert!(!probes_front(Presence::Away));
        assert!(return_to_front(Presence::Away, Presence::Front));
        assert!(!return_to_front(Presence::Front, Presence::Front));
        assert!(!return_to_front(Presence::Away, Presence::Away));
        assert_eq!(next_last(Presence::Front, Presence::Between), Presence::Front);
        assert_eq!(next_last(Presence::Front, Presence::Away), Presence::Away);
        assert_eq!(next_last(Presence::Away, Presence::Front), Presence::Front);
    }

    #[test]
    fn the_startup() {
        // a field left out when it wasn't measured
        assert!(startup_measured(&StartupPhases::default()).is_empty());
        assert_eq!(startup_json(&StartupPhases::default()), json!({}));
        let phases = StartupPhases {
            bundle_start_ms: Some(40),
            ready_ms: Some(300),
            snapshot_hit: Some(true),
            requests_first5s: Some(18),
            warm: Some(false),
            ..StartupPhases::default()
        };
        assert_eq!(startup_measured(&phases), ["bundleStartMs", "readyMs", "snapshotHit", "requestsFirst5s", "warm"]);
        assert_eq!(
            startup_json(&phases),
            json!({ "bundleStartMs": 40, "readyMs": 300, "snapshotHit": true, "requestsFirst5s": 18, "warm": false })
        );
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["probeMs"], 250);
        assert_eq!(state["lagsKept"], 1200);
        assert_eq!(state["returnWindowMs"], 10_000);
        assert_eq!(state["platforms"].as_array().unwrap().len(), 6);
        assert_eq!(state["lag"]["p95"], 96);
        assert_eq!(state["lag"]["max"], 100);
        assert_eq!(state["lag"]["none"], null);
        assert_eq!(state["report"]["heap"], 104_857_600);
        assert_eq!(state["report"]["noHeap"], null);
        assert_eq!(state["report"]["reconnects"], 2);
        assert_eq!(state["report"]["reads"], 7);
        assert_eq!(state["probe"]["counted"], 3);
        assert_eq!(state["probe"]["due"], 1_500);
        assert_eq!(state["probe"]["suspended"], 1);
        assert_eq!(state["probe"]["suspendedDue"], 70_250);
        assert_eq!(state["marks"]["inView"], 120);
        assert_eq!(state["marks"]["kept"], 100);
        assert_eq!(state["marks"]["launched"], 150);
        assert_eq!(state["marks"]["rows"], 400);
        assert_eq!(state["marks"]["since"], 300);
        assert_eq!(state["marks"]["sinceNone"], null);
        assert_eq!(state["wait"]["ready"], true);
        assert_eq!(state["wait"]["early"], false);
        assert_eq!(state["wait"]["pending"], false);
        assert_eq!(state["wait"]["startup"], true);
        assert_eq!(state["wait"]["skips"], true);
        assert_eq!(state["wait"]["keeps"], false);
        assert_eq!(state["presence"]["front"], "front");
        assert_eq!(state["presence"]["parsed"], "between");
        assert_eq!(state["presence"]["unknown"], "none");
        assert_eq!(state["presence"]["returns"], true);
        assert_eq!(state["presence"]["kept"], "front");
        assert_eq!(state["presence"]["moved"], "away");
        assert_eq!(state["startup"]["measured"].as_array().unwrap().len(), 10);
        assert_eq!(state["startup"]["empty"].as_array().unwrap().len(), 0);
        assert_eq!(state["startup"]["snapshotHit"], true);
        assert_eq!(state["startup"]["requests"], 18);
        assert_eq!(state["startup"]["bundleMs"], 40);
        assert_eq!(state["line"], "96 · front");
        assert_eq!(state["summary"][0]["key"], "p95");
    }
}
