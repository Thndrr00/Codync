#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/composioAccounts.ts`
//! (Apache 2.0): several accounts of one app, labels, defaults and picking by what the bot said.
//! Only `botInsights` calls this.

use serde_json::{Map, Value, json};

/// Keys tried for an account's label, in order.
pub const LABEL_KEYS: [&str; 10] = [
    "email",
    "emailAddress",
    "email_address",
    "username",
    "login",
    "name",
    "display_name",
    "team_name",
    "workspace_name",
    "team",
];

/// Maximum length of an account label.
pub const MAX_LABEL: usize = 120;

/// Text Composio returns when a call names no account (NEEDS_ACCOUNT).
pub const NEEDS_ACCOUNT: &str = "multiple accounts connected";

/// Who an account is from the app's `user_info`: its address, else a name (accountLabel).
pub fn account_label(info: Option<&Value>) -> Option<String> {
    let object = info?.as_object()?;
    for key in LABEL_KEYS {
        if let Some(text) = object.get(key).and_then(Value::as_str) {
            let trimmed = text.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.chars().take(MAX_LABEL).collect());
            }
        }
    }
    None
}

/// Accounts that are actually connected (workingAccounts).
pub fn working_accounts(accounts: Option<&[Value]>) -> Vec<Value> {
    accounts.unwrap_or(&[]).iter().filter(|account| account["status"].as_str() == Some("ACTIVE")).cloned().collect()
}

/// Whether an account id is active.
pub fn is_active(account: &Value) -> bool {
    account["status"].as_str() == Some("ACTIVE")
}

/// Id of an account.
pub fn account_id(account: &Value) -> &str {
    account["connectedAccountId"].as_str().unwrap_or("")
}

/// Plain label of an account: label, alias or id (plain in accountNames).
pub fn plain_name(account: &Value) -> &str {
    for key in ["label", "alias"] {
        let text = account[key].as_str().unwrap_or("");
        if !text.is_empty() {
            return text;
        }
    }
    account_id(account)
}

/// The default account: chosen id, else Composio's default, else the first (defaultAccount).
pub fn default_account(accounts: &[Value], chosen: Option<&str>) -> Option<Value> {
    let working = working_accounts(Some(accounts));
    if let Some(id) = chosen {
        if let Some(found) = working.iter().find(|account| account_id(account) == id) {
            return Some(found.clone());
        }
    }
    working.iter().find(|account| account["isDefault"].as_bool() == Some(true)).or_else(|| working.first()).cloned()
}

/// Names by account id, with ids added when two accounts share a name (accountNames).
pub fn account_names(accounts: &[Value]) -> Map<String, Value> {
    let mut counts: Vec<(String, usize)> = Vec::new();
    for account in accounts {
        let name = plain_name(account).to_ascii_lowercase();
        if let Some(entry) = counts.iter_mut().find(|(candidate, _)| *candidate == name) {
            entry.1 += 1;
        } else {
            counts.push((name, 1));
        }
    }
    let mut out = Map::new();
    for account in accounts {
        let name = plain_name(account);
        let shared = counts
            .iter()
            .find(|(candidate, _)| *candidate == name.to_ascii_lowercase())
            .is_some_and(|(_, count)| *count > 1);
        let label = if shared { format!("{name} [{}]", account_id(account)) } else { name.to_owned() };
        out.insert(account_id(account).to_owned(), Value::String(label));
    }
    out
}

/// Account id inside a label written as "name [id]".
pub fn id_from_label(text: &str) -> &str {
    text.trim().strip_suffix(']').and_then(|rest| rest.rsplit_once('[')).map_or(text.trim(), |(_, id)| id)
}

/// The account a bot meant: by id, or by a unique label/alias (pickAccount).
pub fn pick_account(accounts: &[Value], said: &str) -> Option<Value> {
    let text = said.trim().to_ascii_lowercase();
    let id = id_from_label(&text);
    if let Some(found) = accounts.iter().find(|account| account_id(account).to_ascii_lowercase() == id) {
        return Some(found.clone());
    }
    let alike: Vec<&Value> = accounts
        .iter()
        .filter(|account| {
            ["label", "alias"]
                .iter()
                .any(|key| account[*key].as_str().is_some_and(|name| name.to_ascii_lowercase() == text))
        })
        .collect();
    if alike.len() == 1 { Some((*alike[0]).clone()) } else { None }
}

/// Accounts in words for a bot (accountsText).
pub fn accounts_text(name: &str, accounts: &[Value], chosen: Option<&str>) -> String {
    let working = working_accounts(Some(accounts));
    let names = account_names(&working);
    let first = default_account(&working, chosen);
    let mut list: Vec<String> = working
        .iter()
        .map(|account| {
            let label = names.get(account_id(account)).and_then(Value::as_str).unwrap_or("");
            let suffix = if first.as_ref().is_some_and(|default| account_id(default) == account_id(account)) {
                " (the default)"
            } else {
                ""
            };
            format!("{label}{suffix}")
        })
        .collect();
    if list.is_empty() {
        return format!("{name} has no accounts");
    }
    let last = list.pop().unwrap_or_default();
    let joined = list.join(", ");
    if joined.is_empty() {
        format!("{name} has 1 account: {last}")
    } else {
        format!("{name} has {} accounts: {joined} and {last}", working.len())
    }
}

/// One line describing an account.
pub fn account_line(account: &Value) -> String {
    format!("{} · {}", plain_name(account), account_id(account))
}

/// Whether a message means "several accounts connected" (NEEDS_ACCOUNT).
pub fn needs_account(message: &str) -> bool {
    let lower = message.to_ascii_lowercase();
    lower.contains("multiple") && lower.contains("accounts connected")
}

/// Labels of the working accounts, in order.
pub fn account_labels(accounts: &[Value]) -> Vec<String> {
    working_accounts(Some(accounts)).iter().map(|account| plain_name(account).to_owned()).collect()
}

/// Accounts matching a name or alias, case-insensitively.
pub fn accounts_named(accounts: &[Value], name: &str) -> Vec<Value> {
    let wanted = name.trim().to_ascii_lowercase();
    accounts
        .iter()
        .filter(|account| {
            ["label", "alias"]
                .iter()
                .any(|key| account[*key].as_str().is_some_and(|value| value.to_ascii_lowercase() == wanted))
        })
        .cloned()
        .collect()
}

/// Whether a chosen id names a working account.
pub fn is_chosen_valid(accounts: &[Value], chosen: &str) -> bool {
    working_accounts(Some(accounts)).iter().any(|account| account_id(account) == chosen)
}

/// Count of working accounts.
pub fn working_count(accounts: Option<&[Value]>) -> usize {
    working_accounts(accounts).len()
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(accounts: Option<&[Value]>, chosen: Option<&str>) -> Vec<(&'static str, String)> {
    let working = working_accounts(accounts);
    let default = default_account(&working, chosen);
    vec![
        ("total", count_label(accounts.unwrap_or(&[]).len())),
        ("working", count_label(working.len())),
        ("default", default.map(|account| plain_name(&account).to_owned()).unwrap_or_default()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn accounts() -> Vec<Value> {
        json!([
            {"connectedAccountId":"a1","status":"ACTIVE","isDefault":true,"label":"Gmail","user_info":{"email":"one@example.com"}},
            {"connectedAccountId":"a2","status":"ACTIVE","label":"Gmail","alias":"work","user_info":{"name":"Work"}},
            {"connectedAccountId":"a3","status":"INACTIVE","label":"Old"}
        ])
        .as_array()
        .unwrap()
        .clone()
    }

    #[test]
    fn labels() {
        assert_eq!(LABEL_KEYS.len(), 10);
        assert_eq!(MAX_LABEL, 120);
        assert_eq!(account_label(Some(&json!({"email":" a@b.com ","name":"N"}))), Some("a@b.com".to_owned()));
        assert_eq!(account_label(Some(&json!({"name":"N"}))), Some("N".to_owned()));
        assert_eq!(account_label(Some(&json!({}))), None);
        assert_eq!(account_label(None), None);
        assert_eq!(account_id(&json!({"connectedAccountId":"a1"})), "a1");
        assert_eq!(plain_name(&json!({"alias":"w","connectedAccountId":"a1"})), "w");
        assert_eq!(plain_name(&json!({"connectedAccountId":"a1"})), "a1");
    }

    #[test]
    fn working_and_defaults() {
        let all = accounts();
        assert_eq!(working_accounts(Some(&all)).len(), 2);
        assert!(working_accounts(None).is_empty());
        assert!(is_active(&all[0]));
        assert!(!is_active(&all[2]));
        assert_eq!(account_id(&default_account(&all, None).unwrap()), "a1");
        assert_eq!(account_id(&default_account(&all, Some("a2")).unwrap()), "a2");
        assert_eq!(account_id(&default_account(&all, Some("missing")).unwrap()), "a1");
        assert!(default_account(&[], None).is_none());
    }

    #[test]
    fn names_and_picking() {
        let all = accounts();
        let names = account_names(&working_accounts(Some(&all)));
        assert_eq!(names["a1"], json!("Gmail [a1]"));
        assert_eq!(names["a2"], json!("Gmail [a2]"));
        assert_eq!(id_from_label("Gmail [a2]"), "a2");
        assert_eq!(id_from_label("work"), "work");
        assert_eq!(account_id(&pick_account(&all, "A2").unwrap()), "a2");
        assert_eq!(account_id(&pick_account(&all, "Gmail [a2]").unwrap()), "a2");
        assert_eq!(account_id(&pick_account(&all, "work").unwrap()), "a2");
        assert!(pick_account(&all, "Gmail").is_none());
    }

    #[test]
    fn presentation() {
        let text = accounts_text("Gmail", &accounts(), None);
        assert!(text.contains("2 accounts"));
        assert!(text.contains("(the default)"));
        assert!(accounts_text("Gmail", &[], None).contains("no accounts"));
        assert!(account_line(&accounts()[0]).contains("Gmail"));
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(Some(&accounts()), None).len(), 3);
    }
}
