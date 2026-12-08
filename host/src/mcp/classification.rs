//! Which MCP tool calls count as writes, decided by where the connector came from.
//!
//! Behaviour ported from CopilotKit/OpenBot's governed MCP (MIT; see `THIRD-PARTY-NOTICES.md`):
//!
//! - a connector installed from the shipped catalogue answers by that entry's reviewed write
//!   list: a tool named there is a write, and any other tool the server advertises is a read;
//! - a custom server has no reviewed list, so every tool it offers is a write, whatever its own
//!   annotations claim about being read-only;
//! - the broker Codync runs itself (`market::composio`) is neither: its annotations are Codync's
//!   own and are believed.
//!
//! A tool nobody has advertised yet is a write too: the policy then asks, which is the fail-closed
//! default the store already applies.

/// The reviewed write list of the catalogue entry this connector was installed from.
pub fn reviewed_writes(connector: &crate::market::Connector) -> Option<&'static [String]> {
    let app = crate::market::copilotkit::app(connector.catalog.as_deref()?).ok()?;
    Some(app.write_tools.as_slice())
}

/// Whether Codync itself runs this connector's server, so its annotations are ours to trust.
pub fn ran_by_codync(connector: &str) -> bool {
    connector.starts_with(crate::market::composio::PREFIX)
}

/// Whether a tool may run without an approval.
///
/// `reviewed` is the connector's catalogue write list (`None` for a custom server, and for a tool
/// the server has not advertised); `ran_by_codync` says Codync runs the server itself;
/// `claims_read_only` is the server's own `readOnlyHint`, believed only for Codync's own server.
pub fn read_only(reviewed: Option<&[String]>, ran_by_codync: bool, tool: &str, claims_read_only: bool) -> bool {
    match reviewed {
        Some(writes) => !writes.iter().any(|name| name == tool),
        None if ran_by_codync => claims_read_only,
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_catalogue_tool_is_a_read_unless_its_entry_names_it_a_write() {
        let writes = vec!["notion-update-page".to_owned()];
        assert!(!read_only(Some(&writes), false, "notion-update-page", true));
        assert!(read_only(Some(&writes), false, "notion-search", false));
    }

    #[test]
    fn a_custom_servers_own_read_only_claim_is_not_believed() {
        assert!(!read_only(None, false, "search", true));
    }

    #[test]
    fn the_broker_codync_runs_keeps_its_own_annotations() {
        assert!(read_only(None, true, "search_tools", true));
        assert!(!read_only(None, true, "execute", false));
    }

    #[test]
    fn an_unknown_connector_is_treated_as_custom() {
        assert!(!read_only(None, false, "list", true));
    }

    fn connector(catalog: Option<&str>, id: &str) -> crate::market::Connector {
        crate::market::Connector {
            id: id.into(),
            name: "N".into(),
            description: String::new(),
            registry_name: None,
            catalog: catalog.map(str::to_owned),
            command: None,
            args: vec![],
            login: vec![],
            env: Default::default(),
            url: None,
            headers: Default::default(),
            oauth: None,
            person: None,
        }
    }

    #[test]
    fn a_catalogue_connector_carries_its_reviewed_write_list() {
        let writes = reviewed_writes(&connector(Some("notion"), "notion")).expect("reviewed");
        assert!(writes.iter().any(|name| name == "notion-update-page"));
        assert!(!writes.iter().any(|name| name == "notion-search"));
    }

    #[test]
    fn a_custom_connector_has_no_reviewed_list_and_is_not_one_codync_runs() {
        let custom = connector(None, "my-server");
        assert!(reviewed_writes(&custom).is_none());
        assert!(!ran_by_codync("my-server"));
        assert!(ran_by_codync("composio-gmail"));
    }
}
