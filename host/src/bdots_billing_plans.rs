#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/billing.ts` (Apache 2.0): a workspace's standing and its plan. The
//! billing hold it is on (only the told codes, said in the person's words, never as they come); nothing held and no
//! suspension meaning its plan is in force; where its payer may move the plan (their other workspaces, on a hold, that
//! they manage billing for); the paid return a Checkout leaves (`paid=1`, the plan's key and period); the one line the
//! plan in force reads as and the workspace's own computer; what the plan gives (paid seats and room for files, a
//! workspace's own bucket counting against none); the moment a plan turns on from a hold this device last saw; the
//! workspaces last seen on a hold; the plan the onboarding offers (the recommended one, or by its key, from the billing
//! service's public list) with its name, price and people; and the discount on a plan (a percent, its months and the
//! price meanwhile).
//!
//! The core server never names a plan nor a price: keys and the billing service's own words only. Only `botInsights`
//! uses this. `bdots_storage` says a size in bytes as people read it.

use serde_json::{Map, Value, json};

/// A workspace's billing holds, mirroring the server's.
pub const BILLING_HOLDS: &[&str] = &["payment", "unpaid", "ended"];

/// The periods a plan is paid for.
pub const PLAN_PERIODS: &[&str] = &["month", "year"];

/// Where a workspace stands.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Standing {
    pub state: String,
    pub reason: Option<String>,
}

/// A workspace, as moving a plan and watching a turned-on plan need it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Org {
    pub id: String,
    pub deletion: bool,
    pub manage_billing: bool,
    pub pays_plan: bool,
    pub standing: Option<Standing>,
}

/// What a paid return says it bought, when the billing service names it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PaidReturn {
    pub plan: Option<String>,
    pub period: Option<String>,
}

/// The plan in force, as one line.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlanLine {
    pub key: &'static str,
    pub plan: Option<String>,
}

/// What the plan in force gives.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Limits {
    pub members: Option<i64>,
    pub storage: Option<i64>,
    pub own_storage: bool,
}

/// The room a plan gives, as one line.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Room {
    pub key: &'static str,
    pub people: Option<i64>,
    pub files: Option<String>,
}

/// The plan the onboarding offers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlanOffer {
    pub key: String,
    pub name: String,
    pub price: Option<String>,
    pub people: Option<i64>,
}

/// What the billing service takes off a plan for this workspace.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlanDiscount {
    pub percent: i64,
    pub months: i64,
    pub price: String,
}

/// The workspaces last seen on a hold, after a look.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HeldNext {
    pub held: Vec<String>,
    pub turned_on: bool,
}

/// The billing hold a workspace is on, or none: only a hold whose told reason is one of the codes.
pub fn billing_hold_of(standing: Option<&Standing>) -> Option<&'static str> {
    let standing = standing.filter(|standing| standing.state == "hold")?;
    let reason = standing.reason.as_deref()?;
    BILLING_HOLDS.iter().find(|code| **code == reason).copied()
}

/// Nothing held over the workspace and no suspension: the server's only word that its plan is in force.
pub fn standing_active(standing: Option<&Standing>) -> bool {
    standing.map_or(true, |standing| standing.state == "active")
}

/// Where its payer may move the workspace's plan: their other workspaces on a hold they manage billing for.
pub fn plan_move_targets(orgs: &[Org], from: &Org) -> Vec<String> {
    if !from.pays_plan {
        return Vec::new();
    }
    orgs.iter()
        .filter(|org| {
            org.id != from.id && !org.deletion && org.manage_billing && billing_hold_of(org.standing.as_ref()).is_some()
        })
        .map(|org| org.id.clone())
        .collect()
}

/// Back from a paid Checkout, the billing service adds `paid=1` to the return path.
pub fn is_paid_return(search: &Map<String, Value>) -> bool {
    match search.get("paid") {
        Some(Value::Bool(paid)) => *paid,
        Some(Value::Number(number)) => number.as_f64() == Some(1.0),
        Some(Value::String(text)) => text == "1",
        _ => false,
    }
}

/// A plan's key: a lower-case word, then lower-case letters, digits or underscores.
fn valid_plan_key(key: &str) -> bool {
    let length = key.chars().count();
    if length == 0 || length > 32 {
        return false;
    }
    let mut chars = key.chars();
    let first = chars.next().unwrap_or(' ');
    first.is_ascii_lowercase() && chars.all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_')
}

/// A short text the billing service wrote: trimmed, non-empty and no longer than that.
fn short_text(value: Option<&Value>, max: usize) -> Option<String> {
    let text = value?.as_str()?;
    let trimmed = text.trim();
    if trimmed.is_empty() || trimmed.chars().count() > max { None } else { Some(trimmed.to_owned()) }
}

/// What a paid return says it bought: the plan's key and its period; none when the address isn't a paid return.
pub fn paid_return_of(search: &Map<String, Value>) -> Option<PaidReturn> {
    if !is_paid_return(search) {
        return None;
    }
    let plan = search.get("plan").and_then(Value::as_str).filter(|plan| valid_plan_key(plan)).map(str::to_owned);
    let period =
        search.get("period").and_then(Value::as_str).filter(|period| PLAN_PERIODS.contains(period)).map(str::to_owned);
    Some(PaidReturn { plan, period })
}

/// The search a redirect forwards a paid return with: `paid`, and what it bought. Nothing when it isn't one.
pub fn paid_search(search: &Map<String, Value>) -> Value {
    match paid_return_of(search) {
        Some(paid) => {
            let mut out = Map::new();
            out.insert("paid".to_owned(), Value::Bool(true));
            if let Some(plan) = paid.plan {
                out.insert("plan".to_owned(), Value::String(plan));
            }
            if let Some(period) = paid.period {
                out.insert("period".to_owned(), Value::String(period));
            }
            Value::Object(out)
        }
        None => json!({}),
    }
}

/// The plan in force, in one line: by its name and period when the paid return carried them, else only that it is on.
pub fn paid_line(plan: Option<&str>, period: Option<&str>) -> PlanLine {
    match plan.filter(|plan| !plan.is_empty()) {
        None => PlanLine { key: "paidMoment.on", plan: None },
        Some(plan) => PlanLine {
            key: match period {
                Some("month") => "paidMoment.onMonth",
                Some("year") => "paidMoment.onYear",
                _ => "paidMoment.onPlan",
            },
            plan: Some(plan.to_owned()),
        },
    }
}

/// The workspace's own computer as it is now: on, or getting ready (its owners are told when it is on).
pub fn paid_computer_line(on: bool, owner: bool) -> &'static str {
    if on {
        "paidMoment.computer.on"
    } else if owner {
        "paidMoment.computer.startingTold"
    } else {
        "paidMoment.computer.starting"
    }
}

/// What the plan in force gives, in one line, from the limits the billing service set: none while they aren't known.
pub fn paid_room(limits: Option<&Limits>) -> Option<Room> {
    let limits = limits?;
    let files = if limits.own_storage {
        None
    } else {
        limits.storage.filter(|bytes| *bytes >= 0).map(|bytes| crate::bdots_storage::human_bytes(bytes as u64))
    };
    let key = match (limits.members, &files) {
        (Some(_), Some(_)) => "paidMoment.room.both",
        (Some(_), None) => "paidMoment.room.people",
        (None, Some(_)) => "paidMoment.room.files",
        (None, None) => "paidMoment.room.none",
    };
    Some(Room { key, people: limits.members, files })
}

/// The phone's trigger for the moment a plan turns on: it was on a hold the last time this device looked and is in
/// force now. Never on the first look.
pub fn plan_turned_on(was_held: Option<bool>, standing: Option<&Standing>) -> bool {
    was_held == Some(true) && standing_active(standing)
}

/// The workspaces this device last saw on a hold, after a look: the ones held now added, the one on screen whose plan
/// turned on taken out (and said).
pub fn plan_held_next(held: &[String], orgs: &[Org], current: Option<&str>) -> HeldNext {
    let org = current.and_then(|current| orgs.iter().find(|org| org.id == current));
    let turned_on = org.is_some_and(|org| plan_turned_on(Some(held.contains(&org.id)), org.standing.as_ref()));
    let now: Vec<String> =
        orgs.iter().filter(|org| billing_hold_of(org.standing.as_ref()).is_some()).map(|org| org.id.clone()).collect();
    let mut next: Vec<String> = Vec::new();
    for id in held.iter().filter(|id| !(turned_on && Some(id.as_str()) == current)) {
        if !next.contains(*id) {
            next.push((*id).clone());
        }
    }
    for id in now {
        if !next.contains(&id) {
            next.push(id);
        }
    }
    HeldNext { held: next, turned_on }
}

/// The recommended plan (or the one whose key is given) from the billing service's public list, or none when the list
/// isn't one: the app then names no plan. `alone` (a personal workspace) takes the list's plan for one person.
pub fn plan_offer_of(json: &Value, key: Option<&str>, alone: bool) -> Option<PlanOffer> {
    let object = json.as_object()?;
    let recommended = object.get("recommended").and_then(Value::as_str);
    let recommended_alone = object.get("recommendedAlone").and_then(Value::as_str);
    let plans = object.get("plans")?.as_array()?;
    let wanted = key.or_else(|| if alone { recommended_alone } else { recommended })?;
    if !valid_plan_key(wanted) {
        return None;
    }
    let plan = plans
        .iter()
        .filter_map(Value::as_object)
        .find(|plan| plan.get("key").and_then(Value::as_str) == Some(wanted))?;
    let name = short_text(plan.get("name"), 40)?;
    let price = short_text(plan.get("price"), 24);
    let people = plan
        .get("people")
        .and_then(Value::as_f64)
        .filter(|people| people.fract() == 0.0 && *people > 0.0 && *people <= 10_000.0)
        .map(|people| people as i64);
    Some(PlanOffer { key: wanted.to_owned(), name, price, people })
}

/// The discount on a plan in the billing service's answer for this workspace, or none when it takes nothing off it.
pub fn plan_discount_of(json: &Value, key: Option<&str>) -> Option<PlanDiscount> {
    let key = key.filter(|key| !key.is_empty())?;
    let offer = json.as_object()?.get("offer")?.as_object()?;
    let prices = offer.get("prices")?.as_object()?;
    let price = short_text(prices.get(key), 24)?;
    let percent = offer.get("discount_percent").and_then(Value::as_f64)?;
    let months = offer.get("months").and_then(Value::as_f64)?;
    if percent.fract() != 0.0
        || months.fract() != 0.0
        || percent <= 0.0
        || percent >= 100.0
        || months <= 0.0
        || months > 120.0
    {
        return None;
    }
    Some(PlanDiscount { percent: percent as i64, months: months as i64, price })
}

fn offer_json(offer: &PlanOffer) -> Value {
    json!({ "key": offer.key, "name": offer.name, "price": offer.price, "people": offer.people })
}

fn room_json(room: &Room) -> Value {
    json!({ "key": room.key, "people": room.people, "files": room.files })
}

fn line_json(line: &PlanLine) -> Value {
    json!({ "key": line.key, "plan": line.plan })
}

/// The state the card reads.
pub fn view() -> Value {
    let active = Standing { state: "active".to_owned(), reason: None };
    let hold = Standing { state: "hold".to_owned(), reason: Some("payment".to_owned()) };
    let other = Standing { state: "hold".to_owned(), reason: Some("nowhere".to_owned()) };
    let from = Org {
        id: "o1".to_owned(),
        manage_billing: true,
        pays_plan: true,
        standing: Some(active.clone()),
        ..Org::default()
    };
    let orgs = vec![
        from.clone(),
        Org { id: "o2".to_owned(), manage_billing: true, standing: Some(hold.clone()), ..Org::default() },
        Org { id: "o3".to_owned(), manage_billing: true, standing: Some(active.clone()), ..Org::default() },
        Org { id: "o4".to_owned(), manage_billing: false, standing: Some(hold.clone()), ..Org::default() },
        Org {
            id: "o5".to_owned(),
            deletion: true,
            manage_billing: true,
            standing: Some(hold.clone()),
            ..Org::default()
        },
        Org { id: "o6".to_owned(), manage_billing: true, standing: Some(other), ..Org::default() },
    ];
    let targets = plan_move_targets(&orgs, &from);
    let after_hold = plan_held_next(&["o1".to_owned()], &orgs, Some("o1"));
    let silently = plan_held_next(&[], &orgs, None);
    let mut search = Map::new();
    search.insert("paid".to_owned(), Value::String("1".to_owned()));
    search.insert("plan".to_owned(), Value::String("team".to_owned()));
    search.insert("period".to_owned(), Value::String("year".to_owned()));
    let mut plain = Map::new();
    plain.insert("paid".to_owned(), Value::Bool(false));
    let plans = json!({
        "recommended": "team",
        "recommendedAlone": "solo",
        "plans": [
            { "key": "solo", "name": "Solo", "price": "US$ 9", "people": 1 },
            { "key": "team", "name": "Team", "price": "US$ 29", "people": 5 },
            { "key": "Bad key", "name": "Nope" }
        ]
    });
    let offer = plan_offer_of(&plans, None, false);
    let alone = plan_offer_of(&plans, None, true);
    let discount = plan_discount_of(
        &json!({ "offer": { "discount_percent": 20, "months": 3, "prices": { "team": "US$ 23" } } }),
        Some("team"),
    );
    let limits = Limits { members: Some(5), storage: Some(10_000_000_000), own_storage: false };
    let own = Limits { members: None, storage: Some(10_000_000_000), own_storage: true };
    json!({
        "headline": format!("{} holds · {} periods", BILLING_HOLDS.len(), PLAN_PERIODS.len()),
        "tone": "accent",
        "icon": "creditcard",
        "holds": BILLING_HOLDS,
        "periods": PLAN_PERIODS,
        "standing": {
            "active": standing_active(Some(&active)),
            "none": standing_active(None),
            "held": standing_active(Some(&hold)),
            "payment": billing_hold_of(Some(&hold)),
            "unknown": billing_hold_of(Some(&Standing { state: "hold".to_owned(), reason: Some("nowhere".to_owned()) })),
            "activeHold": billing_hold_of(Some(&active)),
        },
        "move": targets,
        "paid": {
            "isPaid": is_paid_return(&search),
            "plan": paid_return_of(&search).and_then(|paid| paid.plan),
            "period": paid_return_of(&search).and_then(|paid| paid.period),
            "search": paid_search(&search),
            "nothing": paid_search(&plain),
            "notPaid": is_paid_return(&plain),
        },
        "line": {
            "on": line_json(&paid_line(None, None)),
            "month": line_json(&paid_line(Some("Team"), Some("month"))),
            "year": line_json(&paid_line(Some("Team"), Some("year"))),
            "plan": line_json(&paid_line(Some("Team"), None)),
        },
        "room": {
            "both": paid_room(Some(&limits)).map(|room| room_json(&room)),
            "own": paid_room(Some(&own)).map(|room| room_json(&room)),
            "none": paid_room(None),
            "people": paid_room(Some(&Limits { members: Some(3), storage: None, own_storage: false })).map(|room| room_json(&room)),
        },
        "computer": {
            "on": paid_computer_line(true, false),
            "startingTold": paid_computer_line(false, true),
            "starting": paid_computer_line(false, false),
        },
        "held": {
            "turnedOn": after_hold.turned_on,
            "after": after_hold.held,
            "silently": silently.turned_on,
            "none": silently.held,
            "firstLook": plan_turned_on(None, Some(&active)),
        },
        "offer": offer.as_ref().map(offer_json),
        "alone": alone.as_ref().map(offer_json),
        "discount": discount.as_ref().map(|discount| json!({
            "percent": discount.percent,
            "months": discount.months,
            "price": discount.price,
        })),
        "none": plan_offer_of(&json!({ "recommended": "Bad key", "plans": [{ "key": "team", "name": "Team" }] }), None, false),
        "lineText": format!("{} · {}", targets.len(), after_hold.held.len()),
        "summary": [
            { "key": "holds", "value": BILLING_HOLDS.len().to_string() },
            { "key": "targets", "value": targets.len().to_string() },
            { "key": "offer", "value": offer.as_ref().map_or("", |offer| offer.key.as_str()).to_owned() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn org(id: &str) -> Org {
        Org { id: id.to_owned(), manage_billing: true, ..Org::default() }
    }

    fn hold(reason: &str) -> Standing {
        Standing { state: "hold".to_owned(), reason: Some(reason.to_owned()) }
    }

    #[test]
    fn the_standing() {
        let active = Standing { state: "active".to_owned(), reason: None };
        // only a hold whose told reason is one of the codes
        assert_eq!(billing_hold_of(Some(&hold("payment"))), Some("payment"));
        assert_eq!(billing_hold_of(Some(&hold("unpaid"))), Some("unpaid"));
        assert_eq!(billing_hold_of(Some(&hold("ended"))), Some("ended"));
        assert_eq!(billing_hold_of(Some(&hold("nowhere"))), None);
        assert_eq!(billing_hold_of(Some(&active)), None);
        assert_eq!(billing_hold_of(None), None);
        // in force
        assert!(standing_active(Some(&active)));
        assert!(standing_active(None));
        assert!(!standing_active(Some(&hold("payment"))));
        // where its plan may move
        let from = Org { id: "o1".to_owned(), pays_plan: true, ..org("o1") };
        let orgs = vec![
            from.clone(),
            Org { id: "o2".to_owned(), standing: Some(hold("payment")), ..org("o2") },
            Org { id: "o3".to_owned(), standing: Some(active.clone()), ..org("o3") },
            Org { id: "o4".to_owned(), manage_billing: false, standing: Some(hold("unpaid")), ..org("o4") },
            Org { id: "o5".to_owned(), deletion: true, standing: Some(hold("ended")), ..org("o5") },
            Org { id: "o6".to_owned(), standing: Some(hold("nowhere")), ..org("o6") },
        ];
        assert_eq!(plan_move_targets(&orgs, &from), ["o2"]);
        let not_payer = Org { id: "o1".to_owned(), pays_plan: false, ..org("o1") };
        assert!(plan_move_targets(&orgs, &not_payer).is_empty());
    }

    #[test]
    fn the_paid_return() {
        let mut search = Map::new();
        search.insert("paid".to_owned(), Value::String("1".to_owned()));
        search.insert("plan".to_owned(), Value::String("team".to_owned()));
        search.insert("period".to_owned(), Value::String("year".to_owned()));
        assert!(is_paid_return(&search));
        let paid = paid_return_of(&search).unwrap_or_default();
        assert_eq!(paid.plan.as_deref(), Some("team"));
        assert_eq!(paid.period.as_deref(), Some("year"));
        assert_eq!(paid_search(&search), json!({ "paid": true, "plan": "team", "period": "year" }));
        // the address's words
        for paid in [json!(1), json!(true), json!("1")] {
            let mut one = Map::new();
            one.insert("paid".to_owned(), paid);
            assert!(is_paid_return(&one));
        }
        for paid in [json!(0), json!(false), json!("0"), json!("yes")] {
            let mut one = Map::new();
            one.insert("paid".to_owned(), paid);
            assert!(!is_paid_return(&one));
        }
        let mut plain = Map::new();
        plain.insert("paid".to_owned(), Value::Bool(false));
        assert_eq!(paid_return_of(&plain), None);
        assert_eq!(paid_search(&plain), json!({}));
        // keys only, never a name: a bad key or period is left out
        let mut bad = Map::new();
        bad.insert("paid".to_owned(), json!(1));
        bad.insert("plan".to_owned(), json!("Bad key"));
        bad.insert("period".to_owned(), json!("week"));
        let paid = paid_return_of(&bad).unwrap_or_default();
        assert_eq!(paid.plan, None);
        assert_eq!(paid.period, None);
        assert_eq!(paid_search(&bad), json!({ "paid": true }));
        // the line the plan in force reads as
        let on = paid_line(None, None);
        assert_eq!(on.key, "paidMoment.on");
        assert_eq!(on.plan, None);
        let month = paid_line(Some("Team"), Some("month"));
        assert_eq!(month.key, "paidMoment.onMonth");
        assert_eq!(month.plan.as_deref(), Some("Team"));
        assert_eq!(paid_line(Some("Team"), Some("year")).key, "paidMoment.onYear");
        assert_eq!(paid_line(Some("Team"), None).key, "paidMoment.onPlan");
        assert_eq!(paid_line(Some(""), None).key, "paidMoment.on");
        // the computer and what the plan gives
        assert_eq!(paid_computer_line(true, false), "paidMoment.computer.on");
        assert_eq!(paid_computer_line(false, true), "paidMoment.computer.startingTold");
        assert_eq!(paid_computer_line(false, false), "paidMoment.computer.starting");
        assert_eq!(paid_room(None), None);
        let both = paid_room(Some(&Limits { members: Some(5), storage: Some(10_000_000_000), own_storage: false }))
            .unwrap_or_default();
        assert_eq!(both.key, "paidMoment.room.both");
        assert_eq!(both.people, Some(5));
        assert_eq!(both.files.as_deref(), Some("10 GB"));
        let own =
            paid_room(Some(&Limits { members: None, storage: Some(1_000), own_storage: true })).unwrap_or_default();
        assert_eq!(own.key, "paidMoment.room.none");
        assert_eq!(own.files, None);
        let people =
            paid_room(Some(&Limits { members: Some(3), storage: None, own_storage: false })).unwrap_or_default();
        assert_eq!(people.key, "paidMoment.room.people");
    }

    #[test]
    fn the_turned_on() {
        let active = Standing { state: "active".to_owned(), reason: None };
        assert!(plan_turned_on(Some(true), Some(&active)));
        assert!(!plan_turned_on(None, Some(&active)));
        assert!(!plan_turned_on(Some(false), Some(&active)));
        assert!(!plan_turned_on(Some(true), Some(&hold("payment"))));
        // a look: the ones held now added, the one whose plan turned on taken out
        let orgs = vec![
            Org { id: "o1".to_owned(), standing: Some(active.clone()), ..org("o1") },
            Org { id: "o2".to_owned(), standing: Some(hold("payment")), ..org("o2") },
        ];
        let after = plan_held_next(&["o1".to_owned()], &orgs, Some("o1"));
        assert!(after.turned_on);
        assert_eq!(after.held, ["o2"]);
        let elsewhere = plan_held_next(&["o1".to_owned(), "o2".to_owned()], &orgs, Some("o2"));
        assert!(!elsewhere.turned_on);
        assert_eq!(elsewhere.held, ["o1", "o2"]);
        let first = plan_held_next(&[], &orgs, None);
        assert!(!first.turned_on);
        assert_eq!(first.held, ["o2"]);
        let gone = plan_held_next(&["o9".to_owned()], &orgs, None);
        assert_eq!(gone.held, ["o9", "o2"]);
    }

    #[test]
    fn the_offer() {
        let plans = json!({
            "recommended": "team",
            "recommendedAlone": "solo",
            "plans": [
                { "key": "solo", "name": "Solo", "price": "US$ 9", "people": 1 },
                { "key": "team", "name": "Team", "price": "US$ 29", "people": 5 },
                { "key": "Bad key", "name": "Nope" }
            ]
        });
        let team = plan_offer_of(&plans, None, false).unwrap_or_default();
        assert_eq!(team.key, "team");
        assert_eq!(team.name, "Team");
        assert_eq!(team.price.as_deref(), Some("US$ 29"));
        assert_eq!(team.people, Some(5));
        assert_eq!(plan_offer_of(&plans, None, true).map(|offer| offer.key), Some("solo".to_owned()));
        assert_eq!(plan_offer_of(&plans, Some("solo"), false).map(|offer| offer.key), Some("solo".to_owned()));
        // a list that names no plan, or a bad key
        assert_eq!(plan_offer_of(&json!({ "recommended": "Bad key", "plans": [] }), None, false), None);
        assert_eq!(plan_offer_of(&json!({ "plans": [] }), None, false), None);
        assert_eq!(plan_offer_of(&json!({ "recommended": "team" }), None, false), None);
        assert_eq!(plan_offer_of(&json!({ "recommended": "team", "plans": [{ "key": "team" }] }), None, false), None);
        // people held to a whole number in range
        let odd = json!({ "recommended": "team", "plans": [{ "key": "team", "name": "Team", "people": 1.5 }] });
        assert_eq!(plan_offer_of(&odd, None, false).unwrap_or_default().people, None);
        // a discount: a whole percent, its months and the price meanwhile
        let answer = json!({ "offer": { "discount_percent": 20, "months": 3, "prices": { "team": "US$ 23" } } });
        let discount = plan_discount_of(&answer, Some("team")).unwrap_or_default();
        assert_eq!(discount.percent, 20);
        assert_eq!(discount.months, 3);
        assert_eq!(discount.price, "US$ 23");
        assert_eq!(plan_discount_of(&answer, Some("solo")), None);
        assert_eq!(plan_discount_of(&answer, None), None);
        assert_eq!(plan_discount_of(&json!({}), Some("team")), None);
        let free = json!({ "offer": { "discount_percent": 0, "months": 3, "prices": { "team": "x" } } });
        assert_eq!(plan_discount_of(&free, Some("team")), None);
        let too_many = json!({ "offer": { "discount_percent": 20, "months": 121, "prices": { "team": "x" } } });
        assert_eq!(plan_discount_of(&too_many, Some("team")), None);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["holds"].as_array().unwrap().len(), 3);
        assert_eq!(state["standing"]["active"], true);
        assert_eq!(state["standing"]["none"], true);
        assert_eq!(state["standing"]["held"], false);
        assert_eq!(state["standing"]["payment"], "payment");
        assert_eq!(state["standing"]["unknown"], null);
        assert_eq!(state["move"], json!(["o2"]));
        assert_eq!(state["paid"]["plan"], "team");
        assert_eq!(state["paid"]["search"]["paid"], true);
        assert_eq!(state["paid"]["nothing"], json!({}));
        assert_eq!(state["line"]["month"]["key"], "paidMoment.onMonth");
        assert_eq!(state["line"]["year"]["plan"], "Team");
        assert_eq!(state["room"]["both"]["key"], "paidMoment.room.both");
        assert_eq!(state["room"]["both"]["files"], "10 GB");
        assert_eq!(state["room"]["own"]["key"], "paidMoment.room.none");
        assert_eq!(state["computer"]["starting"], "paidMoment.computer.starting");
        assert_eq!(state["held"]["turnedOn"], true);
        assert_eq!(state["held"]["after"], json!(["o2", "o4", "o5"]));
        assert_eq!(state["held"]["firstLook"], false);
        assert_eq!(state["offer"]["key"], "team");
        assert_eq!(state["alone"]["key"], "solo");
        assert_eq!(state["discount"]["percent"], 20);
        assert_eq!(state["none"], null);
        assert_eq!(state["summary"][2]["key"], "offer");
    }
}
