#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/access-levels.ts` (Apache 2.0): one access model for everything an agent
//! can use.
//!
//! Per connector (and per built-in area such as Drive or Issues), a level: none, read or write. Levels are read from and
//! written to the existing grants (no level is stored on its own): a connector's read level is its read scopes (so read
//! tools added later come too) and its write level the whole connection; a built-in area's read level is its `:read`
//! scopes (`sandbox:files` included) and its write level every scope of the area. Sensitive tools (merge, deploy) keep
//! asking a person at any level. Grants that don't match a level show as `custom` until someone picks one.
//!
//! The resources a tree offers (connectors first, then the built-in areas in the order the UI shows them, `memory:*`
//! joining the context area and `artifacts:*` the drive); what each level gives (and what still asks); a resource's level
//! from its tools' states; the level everyone has; the next level of a matrix cell; and the agent's grants as a PUT body,
//! read back from the tree (with the rows the tree doesn't show) and with some resources set to a level while everything
//! else stays.
//!
//! Only `botInsights` uses this.

use std::collections::BTreeMap;

use serde_json::{Value, json};

/// The levels, in the order a matrix cell cycles through them.
pub const LEVELS: [&str; 3] = ["none", "read", "write"];

/// Built-in areas, in the order the UI shows them. `memory:*` joins the context area.
pub const AREA_ORDER: [&str; 10] =
    ["context", "drive", "issues", "calendar", "wiki", "skills", "schedule", "sandbox", "browser", "desktop"];

/// Areas "all tools" doesn't cover: running code, and the agent's browser and desktop.
pub const NOT_IN_ALL_AREAS: [&str; 3] = ["sandbox", "browser", "desktop"];

/// "Files only": the running-code area's middle level, its file tools without commands.
pub const FILES_ONLY_SCOPE: &str = "sandbox:files";

/// A level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    None,
    Read,
    Write,
}

impl Level {
    /// The word a level is stored and shown by.
    pub fn as_str(self) -> &'static str {
        match self {
            Level::None => "none",
            Level::Read => "read",
            Level::Write => "write",
        }
    }

    /// A level read from its word.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "none" => Some(Level::None),
            "read" => Some(Level::Read),
            "write" => Some(Level::Write),
            _ => None,
        }
    }
}

/// A resource's level, or `custom` for grants that match none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LevelState {
    Level(Level),
    Custom,
}

impl LevelState {
    /// The word a resource's level is stored and shown by.
    pub fn as_str(self) -> &'static str {
        match self {
            LevelState::Level(level) => level.as_str(),
            LevelState::Custom => "custom",
        }
    }

    /// A resource's level read from its word.
    pub fn parse(text: &str) -> Option<Self> {
        if text == "custom" { Some(LevelState::Custom) } else { Level::parse(text).map(LevelState::Level) }
    }
}

/// One tool an agent can use, as the access tree carries it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AccessTool {
    pub name: String,
    pub scope: String,
    pub connection_id: Option<String>,
    pub sensitive: bool,
    /// `granted`, `inherited`, `denied` or `none`.
    pub state: String,
}

/// One scope of a connector or a built-in area.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AccessScope {
    pub scope: String,
    pub label: String,
    pub state: String,
    pub tools: Vec<AccessTool>,
}

/// A connector an agent may use.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Connector {
    pub connection_id: String,
    pub connector: Option<String>,
    pub label: String,
    pub custom: bool,
    pub state: String,
    pub scopes: Vec<AccessScope>,
}

/// An agent's access tree: built-ins, then connectors with their scopes and tools.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AgentAccess {
    /// "All tools (current and future)".
    pub all: bool,
    pub builtins: Vec<AccessScope>,
    pub connectors: Vec<Connector>,
}

/// What can be given to an agent, from its tree.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AccessResource {
    /// `connector:{connectionId}` or `area:{area}`.
    pub id: String,
    /// `connector` or `builtin`.
    pub kind: &'static str,
    pub connection_id: Option<String>,
    pub connector: Option<String>,
    pub area: Option<String>,
    pub label: String,
    pub custom: bool,
    /// The levels this resource offers, in order.
    pub levels: Vec<Level>,
    /// Scopes granted by "read".
    pub read_scopes: Vec<String>,
    /// Built-ins: scopes granted by "write".
    pub write_scopes: Vec<String>,
    /// Every scope the tree shows for it.
    pub scopes: Vec<String>,
    pub tools: Vec<AccessTool>,
    /// The connection itself is granted (`connector:*`) or inherited.
    pub whole: bool,
    /// Not covered by "all tools".
    pub not_in_all: bool,
}

/// One tool in a grant body.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ToolRef {
    pub connection_id: Option<String>,
    pub name: String,
}

/// One scope row: a grant to read back, or one the tree doesn't show.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScopeRow {
    pub connection_id: Option<String>,
    pub scope: String,
}

/// The PUT body that replaces an agent's grants.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AccessInput {
    pub all: bool,
    /// The connection ids granted whole.
    pub connectors: Vec<String>,
    pub scopes: Vec<ScopeRow>,
    pub allow: Vec<ToolRef>,
    pub deny: Vec<ToolRef>,
}

fn on(state: &str) -> bool {
    state == "granted" || state == "inherited"
}

/// "drive:read" to "drive"; "memory:write" to "context"; "artifacts:write" to "drive"; "" to none.
pub fn builtin_area(scope: &str) -> Option<String> {
    if scope.is_empty() {
        return None;
    }
    let prefix = scope.split(':').next().unwrap_or("");
    match prefix {
        "memory" => Some("context".to_owned()),
        "artifacts" => Some("drive".to_owned()),
        "" => None,
        other => Some(other.to_owned()),
    }
}

fn is_read_scope(scope: &str) -> bool {
    scope.ends_with(":read") || scope.ends_with(".read")
}

/// A built-in area's scopes its middle level grants: its reads, and for running code its files.
pub fn is_middle_scope(scope: &str) -> bool {
    is_read_scope(scope) || scope == FILES_ONLY_SCOPE
}

/// The word a level goes by for an area: running code's middle level is "Files only".
pub fn level_word(area: Option<&str>, level: LevelState) -> &'static str {
    if area == Some("sandbox") && level == LevelState::Level(Level::Read) { "files" } else { level.as_str() }
}

fn connector_resource(connector: &Connector) -> AccessResource {
    let tools: Vec<AccessTool> = connector.scopes.iter().flat_map(|scope| scope.tools.iter().cloned()).collect();
    let read_scopes: Vec<String> = if connector.custom {
        vec![format!("custom:{}:read", connector.connection_id)]
    } else {
        connector
            .scopes
            .iter()
            .filter(|scope| is_read_scope(&scope.scope) && !scope.tools.iter().any(|tool| tool.sensitive))
            .map(|scope| scope.scope.clone())
            .collect()
    };
    // "Read" on a connector with no read tool would save nothing and read back as none: it isn't offered. A server not
    // reviewed yet (no tools) keeps every level.
    let readable = tools.is_empty() || tools.iter().any(|tool| read_scopes.contains(&tool.scope));
    let levels = if readable { vec![Level::None, Level::Read, Level::Write] } else { vec![Level::None, Level::Write] };
    AccessResource {
        id: format!("connector:{}", connector.connection_id),
        kind: "connector",
        connection_id: Some(connector.connection_id.clone()),
        connector: connector.connector.clone(),
        area: None,
        label: connector.label.clone(),
        custom: connector.custom,
        levels,
        read_scopes,
        write_scopes: Vec::new(),
        scopes: connector.scopes.iter().map(|scope| scope.scope.clone()).collect(),
        tools,
        whole: on(&connector.state),
        not_in_all: false,
    }
}

fn builtin_resources(builtins: &[AccessScope], all: bool) -> Vec<AccessResource> {
    let mut by: Vec<(String, Vec<&AccessScope>)> = Vec::new();
    for scope in builtins {
        let Some(area) = builtin_area(&scope.scope) else { continue };
        // A scope with no tools has no level to show; its grant is still read back.
        if scope.tools.is_empty() {
            continue;
        }
        match by.iter_mut().find(|(known, _)| *known == area) {
            Some((_, scopes)) => scopes.push(scope),
            None => by.push((area, vec![scope])),
        }
    }
    let order = |area: &str| AREA_ORDER.iter().position(|known| *known == area).unwrap_or(AREA_ORDER.len());
    by.sort_by_key(|(area, _)| order(area));
    by.into_iter()
        .map(|(area, scopes)| {
            let names: Vec<String> = scopes.iter().map(|scope| scope.scope.clone()).collect();
            let read_scopes: Vec<String> = names.iter().filter(|scope| is_middle_scope(scope)).cloned().collect();
            let mut levels = vec![Level::None];
            if !read_scopes.is_empty() {
                levels.push(Level::Read);
            }
            if read_scopes.len() < names.len() {
                levels.push(Level::Write);
            }
            let not_in_all = NOT_IN_ALL_AREAS.contains(&area.as_str());
            let label = scopes
                .first()
                .map(|scope| scope.label.clone())
                .filter(|label| !label.is_empty())
                .unwrap_or_else(|| area.clone());
            AccessResource {
                id: format!("area:{area}"),
                kind: "builtin",
                connection_id: None,
                connector: None,
                area: Some(area),
                label,
                custom: false,
                levels,
                read_scopes,
                write_scopes: names.clone(),
                scopes: names,
                tools: scopes.iter().flat_map(|scope| scope.tools.iter().cloned()).collect(),
                whole: all && !not_in_all,
                not_in_all,
            }
        })
        .collect()
}

/// What can be given to an agent, from its tree: connectors first, then the built-in areas.
pub fn resources_of(access: &AgentAccess) -> Vec<AccessResource> {
    let mut resources: Vec<AccessResource> = access.connectors.iter().map(connector_resource).collect();
    resources.extend(builtin_resources(&access.builtins, access.all));
    resources
}

/// The tools a level gives (sensitive ones included: they still ask).
pub fn tools_at(resource: &AccessResource, level: LevelState) -> Vec<AccessTool> {
    match level {
        LevelState::Level(Level::Write) => resource.tools.clone(),
        LevelState::Level(Level::Read) => {
            resource.tools.iter().filter(|tool| resource.read_scopes.contains(&tool.scope)).cloned().collect()
        }
        LevelState::Custom => resource.tools.iter().filter(|tool| on(&tool.state)).cloned().collect(),
        LevelState::Level(Level::None) => Vec::new(),
    }
}

/// The sensitive tools a level gives: they always ask a person.
pub fn asks_at(resource: &AccessResource, level: LevelState) -> Vec<AccessTool> {
    if level == LevelState::Level(Level::None) {
        Vec::new()
    } else {
        tools_at(resource, level).into_iter().filter(|tool| tool.sensitive).collect()
    }
}

/// The resource's level, from the effective state of its tools.
pub fn level_of(resource: &AccessResource) -> LevelState {
    let top = if resource.levels.contains(&Level::Write) { Level::Write } else { Level::Read };
    // Nothing to compare (a server not reviewed yet): only the whole connection says something.
    if resource.tools.is_empty() {
        return LevelState::Level(if resource.whole { top } else { Level::None });
    }
    let granted: Vec<&AccessTool> = resource.tools.iter().filter(|tool| on(&tool.state)).collect();
    if granted.is_empty() {
        return LevelState::Level(Level::None);
    }
    let reads = tools_at(resource, LevelState::Level(Level::Read));
    let only_reads = reads.len() == resource.tools.len();
    if granted.len() == resource.tools.len() {
        // Every tool is a read tool: "read" unless the whole connection is granted.
        if only_reads && resource.levels.contains(&Level::Read) && !resource.whole {
            return LevelState::Level(Level::Read);
        }
        return LevelState::Level(top);
    }
    if resource.levels.contains(&Level::Read)
        && granted.len() == reads.len()
        && granted.iter().all(|tool| reads.iter().any(|read| read.name == tool.name && read.scope == tool.scope))
    {
        return LevelState::Level(Level::Read);
    }
    LevelState::Custom
}

/// Every resource's level, by id.
pub fn levels_of(access: &AgentAccess) -> Vec<(String, LevelState)> {
    resources_of(access)
        .into_iter()
        .map(|resource| {
            let level = level_of(&resource);
            (resource.id, level)
        })
        .collect()
}

/// One resource's level; none when unknown.
pub fn level_in(access: &AgentAccess, resource_id: &str) -> LevelState {
    levels_of(access)
        .into_iter()
        .find(|(id, _)| id == resource_id)
        .map(|(_, level)| level)
        .unwrap_or(LevelState::Level(Level::None))
}

/// The level everyone has, or none when they differ (or there is nobody).
pub fn shared_level(levels: &[LevelState]) -> Option<LevelState> {
    let first = *levels.first()?;
    levels.iter().all(|level| *level == first).then_some(first)
}

/// The next level of a matrix cell: none to read to write to none (`custom` to the first after none).
pub fn next_level(levels: &[Level], current: LevelState) -> Level {
    if levels.is_empty() {
        return Level::None;
    }
    let index: i64 = match current {
        LevelState::Custom => 0,
        LevelState::Level(level) => levels.iter().position(|known| *known == level).map_or(-1, |index| index as i64),
    };
    levels[((index + 1) % levels.len() as i64) as usize]
}

/// Grant rows that aren't plain scopes (`*`, `connector:*`, `tool:*`, `deny:*`): the tree already says them.
fn special(scope: &str) -> bool {
    scope == "*" || scope == "connector:*" || scope.starts_with("tool:") || scope.starts_with("deny:")
}

fn take(input: &mut AccessInput, connection_id: Option<&str>, scopes: &[AccessScope]) {
    for scope in scopes {
        let scope_granted = !scope.scope.is_empty() && scope.state == "granted";
        if scope_granted {
            input.scopes.push(ScopeRow { connection_id: connection_id.map(str::to_owned), scope: scope.scope.clone() });
        }
        for tool in &scope.tools {
            let tool_ref = ToolRef { connection_id: connection_id.map(str::to_owned), name: tool.name.clone() };
            if tool.state == "denied" {
                input.deny.push(tool_ref);
            } else if tool.state == "granted" && !scope_granted {
                input.allow.push(tool_ref);
            }
        }
    }
}

/// The agent's current grants as a PUT body, read back from the tree: explicit scopes, connectors and per-tool
/// allows/denials (what's only inherited is left out, as it comes from a broader grant that is kept). `raw` (the agent's
/// grant rows) keeps scopes the tree doesn't show.
pub fn input_from_access(access: &AgentAccess, raw: &[ScopeRow]) -> AccessInput {
    let mut input = AccessInput { all: access.all, ..AccessInput::default() };
    take(&mut input, None, &access.builtins);
    for connector in &access.connectors {
        if connector.state == "granted" && !input.connectors.contains(&connector.connection_id) {
            input.connectors.push(connector.connection_id.clone());
        }
        take(&mut input, Some(&connector.connection_id), &connector.scopes);
    }
    let mut known: Vec<(String, String)> =
        access.builtins.iter().map(|scope| (String::new(), scope.scope.clone())).collect();
    for connector in &access.connectors {
        for scope in &connector.scopes {
            known.push((connector.connection_id.clone(), scope.scope.clone()));
        }
    }
    let active: Vec<&str> = access.connectors.iter().map(|connector| connector.connection_id.as_str()).collect();
    for grant in raw {
        // Only active connections: the server refuses grants on anything else.
        let Some(connection_id) = grant.connection_id.as_deref().filter(|id| !id.is_empty()) else { continue };
        if !active.contains(&connection_id) || special(&grant.scope) {
            continue;
        }
        if !known.iter().any(|(known_id, known_scope)| known_id == connection_id && *known_scope == grant.scope) {
            input.scopes.push(grant.clone());
        }
    }
    input
}

/// Replaces what a resource grants with a level (or, for `custom`, the tools it has on now).
fn apply(input: &mut AccessInput, resource: &AccessResource, level: LevelState) {
    let owns = |connection_id: Option<&str>, scope: &str| -> bool {
        if resource.kind == "connector" {
            connection_id == resource.connection_id.as_deref()
        } else {
            connection_id.is_none() && resource.scopes.iter().any(|known| known == scope)
        }
    };
    let names: Vec<&str> = resource.tools.iter().map(|tool| tool.name.as_str()).collect();
    let owns_tool = |tool: &ToolRef| -> bool {
        if resource.kind == "connector" {
            tool.connection_id == resource.connection_id
        } else {
            tool.connection_id.is_none() && names.contains(&tool.name.as_str())
        }
    };
    if level == LevelState::Custom {
        // Keep it as it is, tool by tool (when "all tools" goes away).
        for tool in &resource.tools {
            if tool.state == "inherited"
                && !input.allow.iter().any(|known| known.connection_id == tool.connection_id && known.name == tool.name)
            {
                input.allow.push(ToolRef { connection_id: tool.connection_id.clone(), name: tool.name.clone() });
            }
        }
        return;
    }
    if let Some(connection_id) = &resource.connection_id {
        input.connectors.retain(|known| known != connection_id);
    }
    input.scopes.retain(|row| !owns(row.connection_id.as_deref(), &row.scope));
    input.allow.retain(|tool| !owns_tool(tool));
    input.deny.retain(|tool| !owns_tool(tool));
    let scopes: Vec<String> = match level {
        LevelState::Level(Level::Read) => resource.read_scopes.clone(),
        LevelState::Level(Level::Write) if resource.kind == "builtin" => resource.write_scopes.clone(),
        _ => Vec::new(),
    };
    for scope in scopes {
        input.scopes.push(ScopeRow { connection_id: resource.connection_id.clone(), scope });
    }
    if level == LevelState::Level(Level::Write) {
        if let Some(connection_id) = &resource.connection_id {
            if !input.connectors.contains(connection_id) {
                input.connectors.push(connection_id.clone());
            }
        }
    }
}

/// The PUT body that sets some resources to a level and keeps everything else. "All tools" is spelled out per resource
/// first, so lowering one doesn't leave it granted.
pub fn input_with_levels(access: &AgentAccess, raw: &[ScopeRow], changes: &BTreeMap<String, Level>) -> AccessInput {
    let mut input = input_from_access(access, raw);
    let resources = resources_of(access);
    let changed: Vec<&AccessResource> =
        resources.iter().filter(|resource| changes.contains_key(&resource.id)).collect();
    if changed.is_empty() {
        return input;
    }
    if input.all {
        input.all = false;
        for resource in &resources {
            if resource.not_in_all || changes.contains_key(&resource.id) {
                continue;
            }
            let level = level_of(resource);
            apply(&mut input, resource, level);
        }
    }
    for resource in changed {
        apply(&mut input, resource, LevelState::Level(changes[&resource.id]));
    }
    input
}

/// How a catalog connector's tool is used: sensitive ones always ask; `*.read` scopes only read.
pub fn catalog_tool_class(scope: &str, sensitive: bool) -> &'static str {
    if sensitive {
        return "approval";
    }
    if scope.ends_with(".read") { "read" } else { "write" }
}

fn tool(name: &str, scope: &str, connection_id: Option<&str>, sensitive: bool, state: &str) -> AccessTool {
    AccessTool {
        name: name.to_owned(),
        scope: scope.to_owned(),
        connection_id: connection_id.map(str::to_owned),
        sensitive,
        state: state.to_owned(),
    }
}

fn scope(scope: &str, label: &str, state: &str, tools: Vec<AccessTool>) -> AccessScope {
    AccessScope { scope: scope.to_owned(), label: label.to_owned(), state: state.to_owned(), tools }
}

fn sample() -> AgentAccess {
    let github = Connector {
        connection_id: "c1".to_owned(),
        connector: Some("github".to_owned()),
        label: "GitHub".to_owned(),
        custom: false,
        state: "granted".to_owned(),
        scopes: vec![
            scope("github.read", "Ler", "granted", vec![tool("list_prs", "github.read", Some("c1"), false, "granted")]),
            scope(
                "github.write",
                "Escrever",
                "inherited",
                vec![tool("merge", "github.write", Some("c1"), true, "inherited")],
            ),
        ],
    };
    AgentAccess {
        all: false,
        builtins: vec![
            scope("drive:read", "Drive", "granted", vec![tool("read_file", "drive:read", None, false, "inherited")]),
            scope("drive:write", "Drive", "inherited", vec![tool("write_file", "drive:write", None, false, "none")]),
            scope(
                "calendar:read",
                "Agenda",
                "inherited",
                vec![tool("list_events", "calendar:read", None, false, "inherited")],
            ),
            scope(
                "calendar:write",
                "Agenda",
                "granted",
                vec![tool("create_event", "calendar:write", None, false, "granted")],
            ),
            scope(
                "skills:read",
                "Habilidades",
                "inherited",
                vec![tool("use_skill", "skills:read", None, false, "inherited")],
            ),
            scope(
                "sandbox:files",
                "Areia",
                "inherited",
                vec![tool("read_file", "sandbox:files", None, false, "granted")],
            ),
            scope(
                "sandbox:commands",
                "Areia",
                "inherited",
                vec![tool("run", "sandbox:commands", None, true, "denied")],
            ),
            scope("memory:read", "Memória", "none", vec![]),
        ],
        connectors: vec![github],
    }
}

/// The state the card reads.
pub fn view() -> Value {
    let access = sample();
    let resources = resources_of(&access);
    let levels = levels_of(&access);
    let level_of_id = |id: &str| levels.iter().find(|(known, _)| known == id).map(|(_, level)| *level);
    let drive = resources.iter().find(|resource| resource.id == "area:drive").cloned().unwrap_or_default();
    let github = resources.iter().find(|resource| resource.id == "connector:c1").cloned().unwrap_or_default();
    let sandbox = resources.iter().find(|resource| resource.id == "area:sandbox").cloned().unwrap_or_default();
    let raw = vec![
        ScopeRow { connection_id: Some("c1".to_owned()), scope: "extra".to_owned() },
        ScopeRow { connection_id: None, scope: "drive:extra".to_owned() },
        ScopeRow { connection_id: Some("c9".to_owned()), scope: "x".to_owned() },
        ScopeRow { connection_id: Some("c1".to_owned()), scope: "connector:*".to_owned() },
        ScopeRow { connection_id: Some("c1".to_owned()), scope: "github.read".to_owned() },
    ];
    let input = input_from_access(&access, &raw);
    let mut changes = BTreeMap::new();
    changes.insert("area:skills".to_owned(), Level::None);
    let all_access = AgentAccess { all: true, ..access.clone() };
    let changed = input_with_levels(&all_access, &[], &changes);
    json!({
        "headline": format!("{} areas · {} resources", AREA_ORDER.len(), resources.len()),
        "tone": "accent",
        "icon": "lock.shield",
        "levelList": LEVELS,
        "areas": AREA_ORDER,
        "notInAll": NOT_IN_ALL_AREAS,
        "filesOnly": FILES_ONLY_SCOPE,
        "words": {
            "sandboxRead": level_word(Some("sandbox"), LevelState::Level(Level::Read)),
            "driveRead": level_word(Some("drive"), LevelState::Level(Level::Read)),
            "write": level_word(None, LevelState::Level(Level::Write)),
            "none": level_word(None, LevelState::Level(Level::None)),
        },
        "areasOf": {
            "drive": builtin_area("drive:read").unwrap_or_default(),
            "memory": builtin_area("memory:write").unwrap_or_default(),
            "artifacts": builtin_area("artifacts:write").unwrap_or_default(),
            "none": builtin_area("").unwrap_or_default(),
        },
        "resources": {
            "count": resources.len(),
            "connectors": resources.iter().filter(|resource| resource.kind == "connector").count(),
            "builtins": resources.iter().filter(|resource| resource.kind == "builtin").count(),
            "first": resources.first().map(|resource| resource.id.clone()).unwrap_or_default(),
            "skillsLevel": level_of_id("area:skills").map(LevelState::as_str).unwrap_or("none"),
            "sandboxWhole": sandbox.whole,
            "driveWhole": drive.whole,
        },
        "levels": {
            "github": level_of_id("connector:c1").map(LevelState::as_str).unwrap_or("none"),
            "drive": level_of_id("area:drive").map(LevelState::as_str).unwrap_or("none"),
            "calendar": level_of_id("area:calendar").map(LevelState::as_str).unwrap_or("none"),
            "skills": level_of_id("area:skills").map(LevelState::as_str).unwrap_or("none"),
            "sandbox": level_of_id("area:sandbox").map(LevelState::as_str).unwrap_or("none"),
            "unknown": level_in(&access, "area:nope").as_str(),
        },
        "shared": {
            "same": shared_level(&[LevelState::Level(Level::Read), LevelState::Level(Level::Read)]).map(LevelState::as_str),
            "differ": shared_level(&[LevelState::Level(Level::Read), LevelState::Custom]).map(LevelState::as_str),
            "none": shared_level(&[]).map(LevelState::as_str),
        },
        "next": {
            "none": next_level(&[Level::None, Level::Read, Level::Write], LevelState::Level(Level::None)).as_str(),
            "read": next_level(&[Level::None, Level::Read, Level::Write], LevelState::Level(Level::Read)).as_str(),
            "write": next_level(&[Level::None, Level::Read, Level::Write], LevelState::Level(Level::Write)).as_str(),
            "custom": next_level(&[Level::None, Level::Read, Level::Write], LevelState::Custom).as_str(),
            "offList": next_level(&[Level::None, Level::Write], LevelState::Level(Level::Read)).as_str(),
        },
        "tools": {
            "read": tools_at(&drive, LevelState::Level(Level::Read)).len(),
            "write": tools_at(&drive, LevelState::Level(Level::Write)).len(),
            "custom": tools_at(&drive, LevelState::Custom).len(),
            "none": tools_at(&drive, LevelState::Level(Level::None)).len(),
        },
        "asks": {
            "read": asks_at(&drive, LevelState::Level(Level::Read)).len(),
            "write": asks_at(&github, LevelState::Level(Level::Write)).len(),
        },
        "input": {
            "scopes": input.scopes.len(),
            "allow": input.allow.len(),
            "deny": input.deny.len(),
            "connectors": input.connectors.len(),
            "all": input.all,
        },
        "changed": {
            "all": changed.all,
            "scopes": changed.scopes.len(),
            "allow": changed.allow.len(),
            "connectors": changed.connectors.len(),
        },
        "classes": {
            "sensitive": catalog_tool_class("github.write", true),
            "read": catalog_tool_class("github.read", false),
            "write": catalog_tool_class("github.write", false),
        },
        "line": format!("{} · {} scopes", resources.len(), input.scopes.len()),
        "summary": [
            { "key": "resources", "value": resources.len().to_string() },
            { "key": "levels", "value": LEVELS.len().to_string() },
            { "key": "scopes", "value": input.scopes.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn level(state: &str) -> LevelState {
        LevelState::parse(state).unwrap_or(LevelState::Custom)
    }

    #[test]
    fn the_areas_and_the_words() {
        assert_eq!(builtin_area("drive:read").as_deref(), Some("drive"));
        assert_eq!(builtin_area("memory:write").as_deref(), Some("context"));
        assert_eq!(builtin_area("artifacts:write").as_deref(), Some("drive"));
        assert_eq!(builtin_area("skills:read").as_deref(), Some("skills"));
        assert_eq!(builtin_area(""), None);
        // a built-in area's middle level: its reads, and for running code its files
        assert!(is_middle_scope("drive:read"));
        assert!(is_middle_scope("github.read"));
        assert!(is_middle_scope(FILES_ONLY_SCOPE));
        assert!(!is_middle_scope("drive:write"));
        assert_eq!(level_word(Some("sandbox"), LevelState::Level(Level::Read)), "files");
        assert_eq!(level_word(Some("sandbox"), LevelState::Level(Level::Write)), "write");
        assert_eq!(level_word(Some("drive"), LevelState::Level(Level::Read)), "read");
        assert_eq!(level_word(None, LevelState::Level(Level::None)), "none");
        // the words both ways
        assert_eq!(Level::parse("read"), Some(Level::Read));
        assert_eq!(Level::parse("custom"), None);
        assert_eq!(LevelState::parse("custom"), Some(LevelState::Custom));
        assert_eq!(LevelState::parse("nope"), None);
        assert_eq!(LevelState::Custom.as_str(), "custom");
    }

    #[test]
    fn the_resources_and_their_levels() {
        let access = sample();
        let resources = resources_of(&access);
        // connectors first, then the built-in areas in the UI's order; a scope with no tools shows no level
        let ids: Vec<&str> = resources.iter().map(|resource| resource.id.as_str()).collect();
        assert_eq!(ids, ["connector:c1", "area:drive", "area:calendar", "area:skills", "area:sandbox"]);
        // a connector: read scopes are its reads without sensitive tools; the connection granted is whole
        let github = &resources[0];
        assert_eq!(github.kind, "connector");
        assert_eq!(github.read_scopes, ["github.read"]);
        assert_eq!(github.levels, [Level::None, Level::Read, Level::Write]);
        assert!(github.whole);
        assert_eq!(level_of(github), LevelState::Level(Level::Write));
        // a whole connection with no read tool offers no read level
        let opaque = Connector {
            connection_id: "c2".to_owned(),
            custom: false,
            state: "granted".to_owned(),
            scopes: vec![scope(
                "posthog.exec",
                "Exec",
                "granted",
                vec![tool("exec", "posthog.exec", Some("c2"), false, "granted")],
            )],
            ..Connector::default()
        };
        let opaque = connector_resource(&opaque);
        assert_eq!(opaque.levels, [Level::None, Level::Write]);
        assert_eq!(level_of(&opaque), LevelState::Level(Level::Write));
        // a server not reviewed yet keeps every level, and only the whole connection says something
        let unreviewed =
            Connector { connection_id: "c3".to_owned(), state: "granted".to_owned(), ..Connector::default() };
        let unreviewed = connector_resource(&unreviewed);
        assert_eq!(unreviewed.levels, [Level::None, Level::Read, Level::Write]);
        assert_eq!(level_of(&unreviewed), LevelState::Level(Level::Write));
        // built-in areas: reads, write only when there is a scope that isn't a read, and files count as reads
        let drive = resources.iter().find(|resource| resource.id == "area:drive").unwrap();
        assert_eq!(drive.levels, [Level::None, Level::Read, Level::Write]);
        assert_eq!(drive.read_scopes, ["drive:read"]);
        assert_eq!(drive.write_scopes, ["drive:read", "drive:write"]);
        assert!(!drive.whole);
        assert_eq!(level_of(drive), LevelState::Level(Level::Read));
        let skills = resources.iter().find(|resource| resource.id == "area:skills").unwrap();
        assert_eq!(skills.levels, [Level::None, Level::Read]);
        assert_eq!(level_of(skills), LevelState::Level(Level::Read));
        let calendar = resources.iter().find(|resource| resource.id == "area:calendar").unwrap();
        assert_eq!(level_of(calendar), LevelState::Custom);
        let sandbox = resources.iter().find(|resource| resource.id == "area:sandbox").unwrap();
        assert!(sandbox.not_in_all);
        assert!(!sandbox.whole);
        assert_eq!(sandbox.read_scopes, [FILES_ONLY_SCOPE]);
        assert_eq!(level_of(sandbox), LevelState::Level(Level::Read));
        // "all tools" makes every area but those it doesn't cover whole
        let all = resources_of(&AgentAccess { all: true, ..access.clone() });
        assert!(all.iter().find(|resource| resource.id == "area:drive").unwrap().whole);
        assert!(!all.iter().find(|resource| resource.id == "area:sandbox").unwrap().whole);
        // every resource's level, by id; a resource nobody knows is none
        assert_eq!(level_in(&access, "area:drive"), LevelState::Level(Level::Read));
        assert_eq!(level_in(&access, "connector:c1"), LevelState::Level(Level::Write));
        assert_eq!(level_in(&access, "area:nope"), LevelState::Level(Level::None));
        assert_eq!(levels_of(&access).len(), 5);
        // a level everyone has, or none
        assert_eq!(shared_level(&[level("read"), level("read")]), Some(LevelState::Level(Level::Read)));
        assert_eq!(shared_level(&[level("read"), level("custom")]), None);
        assert_eq!(shared_level(&[]), None);
        // the next level of a cell, and custom to the first after none
        let three = [Level::None, Level::Read, Level::Write];
        assert_eq!(next_level(&three, level("none")), Level::Read);
        assert_eq!(next_level(&three, level("read")), Level::Write);
        assert_eq!(next_level(&three, level("write")), Level::None);
        assert_eq!(next_level(&three, LevelState::Custom), Level::None);
        assert_eq!(next_level(&[Level::None, Level::Write], level("read")), Level::None);
        assert_eq!(next_level(&[], level("read")), Level::None);
        // the tools a level gives, and the sensitive ones that still ask
        assert_eq!(tools_at(drive, level("read")).len(), 1);
        assert_eq!(tools_at(drive, level("write")).len(), 2);
        assert_eq!(tools_at(drive, level("custom")).len(), 1);
        assert!(tools_at(drive, level("none")).is_empty());
        assert!(asks_at(drive, level("read")).is_empty());
        assert_eq!(asks_at(github, level("write")).len(), 1);
        assert!(asks_at(github, level("none")).is_empty());
        // a catalog connector's tool
        assert_eq!(catalog_tool_class("github.write", true), "approval");
        assert_eq!(catalog_tool_class("github.read", false), "read");
        assert_eq!(catalog_tool_class("github.write", false), "write");
        assert_eq!(catalog_tool_class("github", false), "write");
    }

    #[test]
    fn the_put_body() {
        let access = sample();
        let raw = vec![
            ScopeRow { connection_id: Some("c1".to_owned()), scope: "extra".to_owned() },
            ScopeRow { connection_id: None, scope: "drive:extra".to_owned() },
            ScopeRow { connection_id: Some("c9".to_owned()), scope: "x".to_owned() },
            ScopeRow { connection_id: Some("c1".to_owned()), scope: "connector:*".to_owned() },
            ScopeRow { connection_id: Some("c1".to_owned()), scope: "github.read".to_owned() },
        ];
        let input = input_from_access(&access, &raw);
        // granted scopes only, per-tool allows and denials, and the connections granted whole
        assert!(!input.all);
        let scopes: Vec<(&str, Option<&str>)> =
            input.scopes.iter().map(|row| (row.scope.as_str(), row.connection_id.as_deref())).collect();
        assert_eq!(
            scopes,
            [("drive:read", None), ("calendar:write", None), ("github.read", Some("c1")), ("extra", Some("c1"))]
        );
        assert_eq!(input.allow, [ToolRef { connection_id: None, name: "read_file".to_owned() }]);
        assert_eq!(input.deny, [ToolRef { connection_id: None, name: "run".to_owned() }]);
        assert_eq!(input.connectors, ["c1"]);
        // a body with some resources set, "all tools" spelled out first
        let all = AgentAccess { all: true, ..access.clone() };
        let mut changes = BTreeMap::new();
        changes.insert("area:skills".to_owned(), Level::None);
        let changed = input_with_levels(&all, &[], &changes);
        assert!(!changed.all);
        let scopes: Vec<&str> = changed.scopes.iter().map(|row| row.scope.as_str()).collect();
        assert_eq!(scopes, ["drive:read"]);
        assert_eq!(changed.allow, [ToolRef { connection_id: None, name: "list_events".to_owned() }]);
        assert_eq!(changed.connectors, ["c1"]);
        // the sandbox isn't covered, so its denial stays
        assert_eq!(changed.deny, [ToolRef { connection_id: None, name: "run".to_owned() }]);
        // no change leaves the body as it is
        assert_eq!(input_with_levels(&access, &raw, &BTreeMap::new()), input_from_access(&access, &raw));
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["levelList"], json!(["none", "read", "write"]));
        assert_eq!(state["areas"].as_array().unwrap().len(), 10);
        assert_eq!(state["notInAll"], json!(["sandbox", "browser", "desktop"]));
        assert_eq!(state["filesOnly"], "sandbox:files");
        assert_eq!(state["words"]["sandboxRead"], "files");
        assert_eq!(state["words"]["driveRead"], "read");
        assert_eq!(state["areasOf"]["memory"], "context");
        assert_eq!(state["areasOf"]["artifacts"], "drive");
        assert_eq!(state["areasOf"]["none"], "");
        assert_eq!(state["resources"]["count"], 5);
        assert_eq!(state["resources"]["connectors"], 1);
        assert_eq!(state["resources"]["first"], "connector:c1");
        assert_eq!(state["resources"]["skillsLevel"], "read");
        assert_eq!(state["resources"]["sandboxWhole"], false);
        assert_eq!(state["levels"]["github"], "write");
        assert_eq!(state["levels"]["drive"], "read");
        assert_eq!(state["levels"]["calendar"], "custom");
        assert_eq!(state["levels"]["unknown"], "none");
        assert_eq!(state["shared"]["same"], "read");
        assert_eq!(state["shared"]["differ"], null);
        assert_eq!(state["shared"]["none"], null);
        assert_eq!(state["next"]["none"], "read");
        assert_eq!(state["next"]["write"], "none");
        assert_eq!(state["next"]["custom"], "none");
        assert_eq!(state["next"]["offList"], "none");
        assert_eq!(state["tools"]["read"], 1);
        assert_eq!(state["tools"]["write"], 2);
        assert_eq!(state["tools"]["none"], 0);
        assert_eq!(state["asks"]["write"], 1);
        assert_eq!(state["input"]["scopes"], 4);
        assert_eq!(state["input"]["allow"], 1);
        assert_eq!(state["input"]["deny"], 1);
        assert_eq!(state["input"]["connectors"], 1);
        assert_eq!(state["changed"]["all"], false);
        assert_eq!(state["changed"]["scopes"], 1);
        assert_eq!(state["changed"]["allow"], 1);
        assert_eq!(state["changed"]["connectors"], 1);
        assert_eq!(state["classes"]["sensitive"], "approval");
        assert_eq!(state["classes"]["read"], "read");
        assert_eq!(state["line"], "5 · 4 scopes");
        assert_eq!(state["summary"][0]["key"], "resources");
    }
}
