use super::Store;
use crate::LockExt;
use anyhow::Result;
use rusqlite::{OptionalExtension, params};
use serde_json::Value;

impl Store {
    pub fn set_turn_marker(&self, bot: &str, value: &str, sources: Option<&Value>) -> Result<()> {
        let mut db = self.db.locked();
        let tx = db.transaction()?;
        tx.execute(
            "INSERT INTO kv(k,v) VALUES(?1,?2) ON CONFLICT(k) DO UPDATE SET v=excluded.v",
            params![format!("turn.inflight.{bot}"), value],
        )?;
        let source_key = format!("turn.sources.{bot}");
        if let Some(sources) = sources {
            tx.execute(
                "INSERT INTO kv(k,v) VALUES(?1,?2) ON CONFLICT(k) DO UPDATE SET v=excluded.v",
                params![source_key, serde_json::to_string(sources)?],
            )?;
        } else {
            tx.execute("DELETE FROM kv WHERE k=?1", [source_key])?;
        }
        tx.commit()?;
        Ok(())
    }

    /// openbot 0.84.0 agent-service.ts (#22579): the open answer of a turn whose end never reached
    /// the disk. It is left open on purpose (that is what an interrupted turn looks like here) until
    /// the write that ends it succeeds. Returns the id of that answer, if the turn still has one.
    pub fn open_answer_of_turn(&self, bot: &str, turn: i64) -> Result<Option<String>> {
        self.with_connection(|c| {
            Ok(c.query_row(
                "SELECT id FROM entries WHERE bot_id = ?1 AND turn = ?2 AND kind = 'agent'
                   AND COALESCE(json_extract(data, '$.final'), 0) != 1
                 ORDER BY seq DESC LIMIT 1",
                params![bot, turn],
                |r| r.get::<_, String>(0),
            )
            .optional()?)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{BotConfig, EntryKind, Lane};
    use serde_json::json;

    #[test]
    fn the_open_answer_of_a_lost_turn_is_found() {
        let s = Store::open(std::path::Path::new(":memory:")).unwrap();
        let config: BotConfig = serde_json::from_value(json!({"id":"a","name":"A"})).unwrap();
        s.save_bot(&config).unwrap();
        let open = s.insert_entry(&Lane::main("a"), EntryKind::Agent, 7, &json!({"text":"still writing"})).unwrap();
        assert_eq!(s.open_answer_of_turn("a", 7).unwrap().as_deref(), Some(open.id.as_str()));
    }

    #[test]
    fn a_turn_whose_answer_reached_the_disk_has_no_open_answer() {
        let s = Store::open(std::path::Path::new(":memory:")).unwrap();
        let config: BotConfig = serde_json::from_value(json!({"id":"a","name":"A"})).unwrap();
        s.save_bot(&config).unwrap();
        s.insert_entry(&Lane::main("a"), EntryKind::Agent, 7, &json!({"text":"done","final":true})).unwrap();
        assert!(s.open_answer_of_turn("a", 7).unwrap().is_none(), "nothing was left open");
    }

    #[test]
    fn only_the_turn_that_lost_its_end_has_an_open_answer() {
        let s = Store::open(std::path::Path::new(":memory:")).unwrap();
        let config: BotConfig = serde_json::from_value(json!({"id":"a","name":"A"})).unwrap();
        s.save_bot(&config).unwrap();
        let older = s.insert_entry(&Lane::main("a"), EntryKind::Agent, 6, &json!({"text":"older"})).unwrap();
        let newer = s.insert_entry(&Lane::main("a"), EntryKind::Agent, 7, &json!({"text":"newer"})).unwrap();
        assert_eq!(s.open_answer_of_turn("a", 7).unwrap().as_deref(), Some(newer.id.as_str()));
        assert_eq!(s.open_answer_of_turn("a", 6).unwrap().as_deref(), Some(older.id.as_str()));
    }
}
