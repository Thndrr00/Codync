#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/StripePoller.swift`: a payment account's
//! balance and its last charges, as the card shows them.
//!
//! The balance is summed per currency across the available and pending buckets, because a charge that
//! just came in lands in pending and should show at once. An amount is in the currency's smallest unit
//! and always shown with two decimals. Only `botInsights` uses this.
//!
//! The polling, the Keychain and the animation stay in the app: what is here is the arithmetic and the
//! words.

use serde_json::{Value, json};

/// How many charges the card keeps.
pub const KEEP_CHARGES: usize = 3;

/// The Stripe endpoint the balance comes from.
pub const BALANCE_URL: &str = "https://api.stripe.com/v1/balance";

/// The charges endpoint, asking for the newest few.
pub const CHARGES_URL: &str = "https://api.stripe.com/v1/charges?limit=3";

/// How long a poll waits before asking again, in seconds.
pub const POLL_S: u64 = 30;

/// The first poll waits this long after the app opens, in seconds.
pub const FIRST_DELAY_S: u64 = 6;

/// A key that can read a live balance starts like this; a publishable one cannot.
pub const SECRET_PREFIXES: [&str; 2] = ["sk_live_", "sk_test_"];

/// The publishable prefixes, which the balance endpoint refuses.
pub const PUBLISHABLE_PREFIXES: [&str; 2] = ["pk_live_", "pk_test_"];

/// The currencies the card writes with their own symbol.
pub const SYMBOLS: [(&str, &str); 3] = [("usd", "$"), ("eur", "€"), ("gbp", "£")];

/// Why a poll failed, in words a person can act on.
pub fn error_text(code: u16, detail: &str) -> String {
    match code {
        401 => "Invalid API key (401)".to_owned(),
        403 => "Use secret key (sk_live_… not pk_live_…)".to_owned(),
        0 => {
            if detail.is_empty() {
                "No connection".to_owned()
            } else {
                detail.to_owned()
            }
        }
        other => format!("API error {other}"),
    }
}

/// Whether a key may read a balance: a secret one, not a publishable one.
pub fn key_kind(key: &str) -> &'static str {
    let trimmed = key.trim();
    if SECRET_PREFIXES.iter().any(|prefix| trimmed.starts_with(prefix)) {
        return "secret";
    }
    if PUBLISHABLE_PREFIXES.iter().any(|prefix| trimmed.starts_with(prefix)) {
        return "publishable";
    }
    if trimmed.is_empty() { "missing" } else { "unknown" }
}

/// Whether a key can be used at all.
pub fn is_usable_key(key: &str) -> bool {
    key_kind(key) == "secret"
}

/// The balance in one currency: the sum of the available and pending amounts of that currency. The
/// currency is the first bucket's, so a charge that only landed in pending still counts.
pub fn balance(buckets: &Value) -> Option<(String, i64)> {
    let available = buckets.get("available").and_then(Value::as_array);
    let pending = buckets.get("pending").and_then(Value::as_array);
    let all: Vec<&Value> =
        available.iter().flat_map(|list| list.iter()).chain(pending.iter().flat_map(|list| list.iter())).collect();
    let currency = all.first()?.get("currency")?.as_str()?.to_owned();
    let amount = all
        .iter()
        .filter(|bucket| bucket.get("currency").and_then(Value::as_str) == Some(currency.as_str()))
        .filter_map(|bucket| bucket.get("amount").and_then(Value::as_i64))
        .sum();
    Some((currency, amount))
}

/// The balance of every currency, in the order they first appear.
pub fn balances(buckets: &Value) -> Vec<(String, i64)> {
    let available = buckets.get("available").and_then(Value::as_array);
    let pending = buckets.get("pending").and_then(Value::as_array);
    let all: Vec<&Value> =
        available.iter().flat_map(|list| list.iter()).chain(pending.iter().flat_map(|list| list.iter())).collect();
    let mut out: Vec<(String, i64)> = Vec::new();
    for bucket in all {
        let Some(currency) = bucket.get("currency").and_then(Value::as_str) else {
            continue;
        };
        let amount = bucket.get("amount").and_then(Value::as_i64).unwrap_or(0);
        match out.iter_mut().find(|(known, _)| known == currency) {
            Some(entry) => entry.1 += amount,
            None => out.push((currency.to_owned(), amount)),
        }
    }
    out
}

/// An amount in the currency's smallest unit, written with two decimals.
pub fn format_amount(amount: i64, currency: &str) -> String {
    let value = amount as f64 / 100.0;
    let number = format!("{value:.2}");
    match SYMBOLS.iter().find(|(code, _)| *code == currency.to_lowercase()) {
        Some((_, symbol)) => format!("{symbol}{number}"),
        None => format!("{number} {}", currency.to_uppercase()),
    }
}

/// One charge as the card reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct Charge {
    pub id: String,
    pub amount: i64,
    pub currency: String,
    /// The description, else the payer's name, else nothing.
    pub label: Option<String>,
    /// Seconds since the epoch.
    pub created: u64,
    /// "succeeded", "pending", "failed"…
    pub status: String,
}

/// What the card shows of a charge: its label, else its amount.
pub fn charge_line(charge: &Charge) -> String {
    charge.label.clone().unwrap_or_else(|| format_amount(charge.amount, &charge.currency))
}

/// Reads one charge, or nothing when a required field is missing.
pub fn parse_charge(value: &Value) -> Option<Charge> {
    let id = value.get("id")?.as_str()?.to_owned();
    let amount = value.get("amount")?.as_i64()?;
    let currency = value.get("currency")?.as_str()?.to_owned();
    let status = value.get("status")?.as_str()?.to_owned();
    let label = value.get("description").and_then(Value::as_str).map(str::to_owned).or_else(|| {
        value.get("billing_details").and_then(|details| details.get("name")).and_then(Value::as_str).map(str::to_owned)
    });
    let created = value.get("created").and_then(Value::as_u64).unwrap_or(0);
    Some(Charge { id, amount, currency, label, created, status })
}

/// Reads the charge list the API answered with.
pub fn parse_charges(data: &Value) -> Vec<Charge> {
    data.get("data")
        .and_then(Value::as_array)
        .map(|list| list.iter().filter_map(parse_charge).collect())
        .unwrap_or_default()
}

/// The list after a new charge arrived: it enters at the top and only the newest few are kept.
pub fn with_newest(existing: &[Charge], newest: Charge) -> Vec<Charge> {
    let mut out = vec![newest];
    out.extend(existing.iter().cloned());
    out.truncate(KEEP_CHARGES);
    out
}

/// Whether a poll found a charge the card had not shown yet.
pub fn has_new(envelope: &[Charge], newest: Option<&Charge>) -> bool {
    match newest {
        None => false,
        Some(charge) => envelope.first().map(|shown| shown.id.as_str()) != Some(charge.id.as_str()),
    }
}

/// The line a card shows: the balance and how many charges are listed.
pub fn balance_line(balances: &[(String, i64)], charges: usize) -> String {
    match balances.first() {
        None => "No balance yet".to_owned(),
        Some((currency, amount)) => format!("{} · {charges} charges", format_amount(*amount, currency)),
    }
}

/// Summary rows for the card.
pub fn summary(balances: &[(String, i64)], charges: usize) -> Vec<(&'static str, String)> {
    vec![
        (
            "balance",
            balances.first().map_or_else(|| "-".to_owned(), |(currency, amount)| format_amount(*amount, currency)),
        ),
        ("currencies", balances.len().to_string()),
        ("charges", charges.to_string()),
        ("poll", format!("{POLL_S} s")),
    ]
}

/// The state the card reads.
pub fn state(buckets: &Value, charges_data: &Value) -> Value {
    let balances = balances(buckets);
    let charges = parse_charges(charges_data);
    json!({
        "balances": balances.iter().map(|(currency, amount)| json!({ "currency": currency, "amount": amount, "formatted": format_amount(*amount, currency) })).collect::<Vec<Value>>(),
        "charges": charges.iter().map(|charge| json!({ "id": charge.id, "line": charge_line(charge), "status": charge.status })).collect::<Vec<Value>>(),
        "primary": balances.first().map(|(currency, amount)| format_amount(*amount, currency)),
        "line": balance_line(&balances, charges.len()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bucket(currency: &str, amount: i64) -> Value {
        json!({ "currency": currency, "amount": amount })
    }

    #[test]
    fn constants() {
        assert_eq!(KEEP_CHARGES, 3);
        assert_eq!(BALANCE_URL, "https://api.stripe.com/v1/balance");
        assert_eq!(POLL_S, 30);
        assert_eq!(FIRST_DELAY_S, 6);
        assert_eq!(SECRET_PREFIXES.len(), 2);
        assert_eq!(SYMBOLS.len(), 3);
    }

    #[test]
    fn what_a_refusal_says() {
        assert_eq!(error_text(401, ""), "Invalid API key (401)");
        assert!(error_text(403, "").contains("sk_live_"));
        assert_eq!(error_text(0, ""), "No connection");
        assert_eq!(error_text(0, "Timed out"), "Timed out");
        assert_eq!(error_text(500, ""), "API error 500");
    }

    #[test]
    fn which_key_it_is() {
        assert_eq!(key_kind("sk_live_abc"), "secret");
        assert_eq!(key_kind("sk_test_abc"), "secret");
        assert_eq!(key_kind("pk_live_abc"), "publishable");
        assert_eq!(key_kind("pk_test_abc"), "publishable");
        assert_eq!(key_kind("  sk_live_x  "), "secret");
        assert_eq!(key_kind("nonsense"), "unknown");
        assert_eq!(key_kind(""), "missing");
        assert!(is_usable_key("sk_live_x"));
        assert!(!is_usable_key("pk_live_x"));
        assert!(!is_usable_key(""));
    }

    #[test]
    fn the_balance_across_buckets() {
        let buckets = json!({
            "available": [ bucket("usd", 1000), bucket("eur", 250) ],
            "pending": [ bucket("usd", 500) ]
        });
        // the primary currency sums available and pending
        assert_eq!(balance(&buckets), Some(("usd".to_owned(), 1500)));
        // every currency, in the order they appeared
        assert_eq!(balances(&buckets), vec![("usd".to_owned(), 1500), ("eur".to_owned(), 250)]);
        // nothing at all
        assert_eq!(balance(&json!({})), None);
        assert!(balances(&json!({})).is_empty());
        // a bucket with no currency is skipped
        let odd = json!({ "available": [ { "amount": 100 } ], "pending": [] });
        assert_eq!(balance(&odd), None);
        assert!(balances(&odd).is_empty());
    }

    #[test]
    fn money_with_two_decimals() {
        assert_eq!(format_amount(1500, "usd"), "$15.00");
        assert_eq!(format_amount(9, "usd"), "$0.09");
        assert_eq!(format_amount(0, "usd"), "$0.00");
        assert_eq!(format_amount(250, "eur"), "€2.50");
        assert_eq!(format_amount(100, "gbp"), "£1.00");
        // a currency with no symbol still reads
        assert_eq!(format_amount(1000, "chf"), "10.00 CHF");
        // upper or lower case code both work
        assert_eq!(format_amount(100, "USD"), "$1.00");
        // a negative amount (a refund) keeps its sign
        assert_eq!(format_amount(-500, "usd"), "$-5.00");
    }

    #[test]
    fn reading_a_charge() {
        let full = json!({
            "id": "ch_1", "amount": 4999, "currency": "usd", "status": "succeeded",
            "created": 1_700_000_000u64, "description": "Pro plan"
        });
        let charge = parse_charge(&full).unwrap();
        assert_eq!(charge.id, "ch_1");
        assert_eq!(charge.amount, 4999);
        assert_eq!(charge.label.as_deref(), Some("Pro plan"));
        assert_eq!(charge_line(&charge), "Pro plan");
        // no description: the payer's name
        let named = json!({
            "id": "ch_2", "amount": 100, "currency": "eur", "status": "pending",
            "billing_details": { "name": "Ana" }
        });
        assert_eq!(parse_charge(&named).unwrap().label.as_deref(), Some("Ana"));
        // neither: the amount
        let bare = json!({ "id": "ch_3", "amount": 250, "currency": "usd", "status": "succeeded" });
        let charge = parse_charge(&bare).unwrap();
        assert_eq!(charge.label, None);
        assert_eq!(charge_line(&charge), "$2.50");
        // a required field missing
        assert!(parse_charge(&json!({ "amount": 100 })).is_none());
    }

    #[test]
    fn the_charge_list() {
        let data = json!({ "data": [
            { "id": "a", "amount": 100, "currency": "usd", "status": "succeeded" },
            { "id": "b", "amount": 200, "currency": "usd", "status": "succeeded" },
            { "amount": 300 }
        ] });
        let charges = parse_charges(&data);
        assert_eq!(charges.len(), 2);
        assert_eq!(charges[0].id, "a");
        assert!(parse_charges(&json!({})).is_empty());
        assert!(parse_charges(&json!({ "data": "no" })).is_empty());
    }

    #[test]
    fn a_new_charge_enters_at_the_top() {
        let one = Charge {
            id: "a".to_owned(),
            amount: 100,
            currency: "usd".to_owned(),
            label: None,
            created: 1,
            status: "succeeded".to_owned(),
        };
        let two = Charge { id: "b".to_owned(), ..one.clone() };
        let three = Charge { id: "c".to_owned(), ..one.clone() };
        let four = Charge { id: "d".to_owned(), ..one.clone() };
        let mut list = with_newest(&[], one.clone());
        assert_eq!(list.len(), 1);
        list = with_newest(&list, two.clone());
        list = with_newest(&list, three.clone());
        list = with_newest(&list, four.clone());
        // only the newest three stay
        assert_eq!(list.len(), KEEP_CHARGES);
        assert_eq!(list[0].id, "d");
        assert_eq!(list[2].id, "b");
        assert!(!list.iter().any(|charge| charge.id == "a"));
    }

    #[test]
    fn when_a_charge_is_new() {
        let old = Charge {
            id: "a".to_owned(),
            amount: 100,
            currency: "usd".to_owned(),
            label: None,
            created: 1,
            status: "succeeded".to_owned(),
        };
        let fresh = Charge { id: "b".to_owned(), ..old.clone() };
        assert!(has_new(&[fresh.clone(), old.clone()], Some(&fresh)));
        // the same newest charge as the card already shows is not news
        assert!(!has_new(&[old.clone()], Some(&old)));
        // nothing on the first load
        assert!(!has_new(&[], None));
    }

    #[test]
    fn words_and_state() {
        assert_eq!(balance_line(&[], 0), "No balance yet");
        assert_eq!(balance_line(&[("usd".to_owned(), 1500)], 3), "$15.00 · 3 charges");
        let buckets = json!({ "available": [ bucket("usd", 1500) ], "pending": [] });
        let charges = json!({ "data": [ { "id": "a", "amount": 4999, "currency": "usd", "status": "succeeded", "description": "Pro" } ] });
        let state = state(&buckets, &charges);
        assert_eq!(state["primary"], "$15.00");
        assert_eq!(state["balances"].as_array().unwrap().len(), 1);
        assert_eq!(state["charges"][0]["line"], "Pro");
        assert_eq!(summary(&[("usd".to_owned(), 1500)], 1).len(), 4);
        assert_eq!(summary(&[], 0)[0].1, "-");
    }
}
