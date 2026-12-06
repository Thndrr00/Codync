//! A local MCP server left out of a run is explained once, with its reason, not repeated on every
//! context step (agentes.chat, HASH d3fe077c65). The host owns the servers and the Vault keys.

use serde_json::{Value, json};

fn name(row: &Value) -> &str {
    row["name"].as_str().unwrap_or("")
}

/// Withheld servers that have not already been noted in this run.
pub fn unseen(withheld: &[Value], noted: &[String]) -> Vec<Value> {
    withheld.iter().filter(|row| !noted.iter().any(|n| n == name(row))).cloned().collect()
}

/// One context step for the newly withheld servers, or nothing when all were already noted.
pub fn step(withheld: &[Value], noted: &[String]) -> Option<Value> {
    let new = unseen(withheld, noted);
    (!new.is_empty()).then(|| json!({"ownMcpMissing": new}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_server_is_noted_once_per_run() {
        let withheld = [
            json!({"name": "local-db", "reason": "vault_off", "keys": ["DB_KEY"]}),
            json!({"name": "local-shell", "reason": "computer"}),
        ];
        let first = step(&withheld, &[]).expect("first step");
        assert_eq!(first["ownMcpMissing"].as_array().map(Vec::len), Some(2));
        let second = step(&withheld, &["local-db".to_owned(), "local-shell".to_owned()]);
        assert!(second.is_none());
    }

    #[test]
    fn a_server_already_noted_is_left_out_of_the_next_step() {
        let withheld =
            [json!({"name": "local-db", "reason": "vault_off"}), json!({"name": "local-shell", "reason": "computer"})];
        let next = step(&withheld, &["local-db".to_owned()]).expect("one remains");
        assert_eq!(next["ownMcpMissing"][0]["name"], "local-shell");
    }
}
