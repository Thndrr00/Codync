#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/roles.ts` (Apache 2.0): a workspace's roles on screen (ADR 0085).
//!
//! Every key with `administrator` spread out and what each computer key gives; the agents' computers as one choice per role
//! (its level, what `everyone` already gives, the levels offered and the reach its lines speak of); a role's keys with that
//! level set; an area's rows (the four computer keys as one); a row's level (0 or 1, or the computers' step), set back; a
//! row on a role (its own level, `everyone`'s, the higher one and whether it comes from `everyone`); the roles once a "who
//! can" change is saved; whom it takes the row from or gives it to (owners always can); the rows a role adds; what a role
//! adds (permissions, channels, agents, or everything as Administrador); a "who can" dialog's choice and who it starts
//! ticked with; who sees a channel (everyone, some roles, only who is added) and whether a role sees it; who deleting a role
//! takes out of channels; and the cargos' order and names as the list shows them.
//!
//! Reuses nothing beyond the standard library; only `botInsights` uses this.

use serde_json::{Value, json};

/// The computers' ladder, lowest first: step n holds the n-th, step 0 none.
pub const COMPUTER_KEYS: [&str; 4] = ["own_browsers", "own_computers", "control_browsers", "control_computers"];

/// The one row the four computer keys make: a ladder of five steps.
pub const COMPUTERS_ROW: &str = "computers";

/// The keys the summary names first: what tells roles apart.
pub const SUMMARY_ORDER: [&str; 30] = [
    "administrator",
    "approve_actions",
    "manage_agents",
    "control_computers",
    "control_browsers",
    "manage_connectors",
    "manage_credentials",
    "manage_members",
    "manage_roles",
    "view_usage",
    "configure",
    "view_audit",
    "manage_billing",
    "create_agents",
    "manage_channels",
    "mention_everyone",
    "manage_routines",
    "review_memory",
    "invite_people",
    "pair_computers",
    "own_computers",
    "own_browsers",
    "talk_to_agents",
    "dm_agents",
    "view_all_agents",
    "assign_work",
    "post",
    "create_channels",
    "edit_wiki",
    "upload_files",
];

/// A workspace's cargos at most.
pub const ROLES_MAX: i64 = 100;

/// A workspace's role.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Role {
    pub id: String,
    /// `everyone`, `custom` or another.
    pub kind: String,
    pub name: String,
    /// Top first.
    pub position: i64,
    /// The viewer may change it.
    pub editable: bool,
    pub permissions: Vec<String>,
    pub channel_ids: Vec<String>,
    /// The channels the viewer doesn't see.
    pub hidden_channels: i64,
    pub agent_ids: Vec<String>,
    pub icon: Option<String>,
    pub color: Option<String>,
}

/// A person of the workspace.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Person {
    pub user_id: String,
    /// `owner`, `member` or another.
    pub role: String,
    pub role_ids: Vec<String>,
    /// An outside collaborator.
    pub outside_of: bool,
}

/// An area of permissions.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Area {
    pub keys: Vec<String>,
    /// Its "use" keys.
    pub use_keys: Vec<String>,
}

/// Who holds a row: `everyone`'s level and the listed roles'.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RowHolders {
    pub everyone: i64,
    pub roles: Vec<(String, i64)>,
}

/// The agents' computers as the roles screen offers them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ComputerLevel {
    #[default]
    None,
    Browser,
    Full,
}

impl ComputerLevel {
    /// The word the level is stored and read by.
    pub fn as_str(self) -> &'static str {
        match self {
            ComputerLevel::None => "none",
            ComputerLevel::Browser => "browser",
            ComputerLevel::Full => "full",
        }
    }

    /// A level read from its word.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "none" => Some(ComputerLevel::None),
            "browser" => Some(ComputerLevel::Browser),
            "full" => Some(ComputerLevel::Full),
            _ => None,
        }
    }
}

/// An area's level: nothing past `everyone`, its "use" keys, all of them, or a mix.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AreaLevel {
    #[default]
    None,
    Use,
    Manage,
    Custom,
}

impl AreaLevel {
    /// The word the level is stored and read by.
    pub fn as_str(self) -> &'static str {
        match self {
            AreaLevel::None => "none",
            AreaLevel::Use => "use",
            AreaLevel::Manage => "manage",
            AreaLevel::Custom => "custom",
        }
    }
}

const IMPLIED: [(&str, &[&str]); 3] = [
    ("control_computers", &["control_browsers", "own_computers", "own_browsers"]),
    ("control_browsers", &["own_computers", "own_browsers"]),
    ("own_computers", &["own_browsers"]),
];

fn is_everyone(role: &Role) -> bool {
    role.kind == "everyone"
}

fn is_admin(role: &Role) -> bool {
    !is_everyone(role) && role.permissions.iter().any(|key| key == "administrator")
}

fn contains(keys: &[String], key: &str) -> bool {
    keys.iter().any(|known| known == key)
}

fn add_unique(keys: &mut Vec<String>, key: &str) {
    if !contains(keys, key) {
        keys.push(key.to_owned());
    }
}

/// Every key with `administrator` spread out, and what each computer key gives.
pub fn grants(keys: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for key in keys {
        add_unique(&mut out, key);
    }
    if contains(&out, "administrator") {
        for key in SUMMARY_ORDER {
            if key != "administrator" {
                add_unique(&mut out, key);
            }
        }
    }
    let snapshot = out.clone();
    for key in snapshot {
        if let Some((_, implied)) = IMPLIED.iter().find(|(known, _)| *known == key) {
            for key in *implied {
                add_unique(&mut out, key);
            }
        }
    }
    out
}

fn computer_keys_of(role: &Role) -> (&'static str, &'static str) {
    if is_everyone(role) { ("own_browsers", "own_computers") } else { ("control_browsers", "control_computers") }
}

fn level_in(keys: &[String], role: &Role) -> ComputerLevel {
    let (browser, full) = computer_keys_of(role);
    if contains(keys, full) {
        ComputerLevel::Full
    } else if contains(keys, browser) {
        ComputerLevel::Browser
    } else {
        ComputerLevel::None
    }
}

fn base_of(role: &Role, everyone: Option<&Role>) -> Vec<String> {
    match everyone {
        Some(everyone) if !is_everyone(role) => grants(&everyone.permissions),
        _ => Vec::new(),
    }
}

/// The role's computer level, and what `everyone` already gives it.
pub fn computer_level_of(role: &Role, everyone: Option<&Role>) -> (ComputerLevel, ComputerLevel) {
    (level_in(&grants(&role.permissions), role), level_in(&base_of(role, everyone), role))
}

/// The role's keys with its computer level set, the rest untouched.
pub fn with_computer_level(role: &Role, level: ComputerLevel) -> Vec<String> {
    let mut keys: Vec<String> =
        role.permissions.iter().filter(|key| !COMPUTER_KEYS.contains(&key.as_str())).cloned().collect();
    if level != ComputerLevel::None {
        let (browser, full) = computer_keys_of(role);
        add_unique(&mut keys, if level == ComputerLevel::Full { full } else { browser });
    }
    keys
}

fn area_rows(area: &Area) -> Vec<String> {
    let mut rows: Vec<String> = Vec::new();
    for key in &area.keys {
        if key == COMPUTER_KEYS[0] {
            add_unique(&mut rows, COMPUTERS_ROW);
        } else if !COMPUTER_KEYS.contains(&key.as_str()) {
            add_unique(&mut rows, key);
        }
    }
    rows
}

fn row_max(row: &str) -> i64 {
    if row == COMPUTERS_ROW { COMPUTER_KEYS.len() as i64 } else { 1 }
}

/// A set of keys' level on a row: 0 or 1 for a key, the computers' step (0 to 4).
pub fn level_on(keys: &[String], row: &str) -> i64 {
    let own: Vec<String> = keys.iter().filter(|key| *key != "administrator").cloned().collect();
    let own = grants(&own);
    if row != COMPUTERS_ROW {
        return i64::from(contains(&own, row));
    }
    COMPUTER_KEYS
        .iter()
        .enumerate()
        .fold(0, |step, (index, key)| if contains(&own, key) { index as i64 + 1 } else { step })
}

/// `keys` with `row` at `level`, the rest untouched.
pub fn with_row(keys: &[String], row: &str, level: i64) -> Vec<String> {
    let row_keys: Vec<&str> = if row == COMPUTERS_ROW { COMPUTER_KEYS.to_vec() } else { vec![row] };
    let key = if row == COMPUTERS_ROW {
        COMPUTER_KEYS.get((level - 1).max(0) as usize).copied().filter(|_| level > 0)
    } else if level > 0 {
        Some(row)
    } else {
        None
    };
    let mut out: Vec<String> = keys.iter().filter(|known| !row_keys.contains(&known.as_str())).cloned().collect();
    if let Some(key) = key {
        add_unique(&mut out, key);
    }
    out
}

/// A row on a role: its own level, `everyone`'s, the higher one, and whether it comes from `everyone`.
pub fn row_state(role: &Role, everyone: Option<&Role>, row: &str) -> (i64, i64, i64, bool) {
    let own = level_on(&role.permissions, row);
    let base =
        if is_everyone(role) { own } else { everyone.map_or(0, |everyone| level_on(&everyone.permissions, row)) };
    (own, base, own.max(base), base > 0 && base >= own)
}

/// The roles once a "who can" change is saved, as the server applies it.
pub fn with_row_holders(roles: &[Role], row: &str, holders: &RowHolders) -> Vec<Role> {
    roles
        .iter()
        .map(|role| {
            if !is_everyone(role) && (!role.editable || is_admin(role)) {
                return role.clone();
            }
            let level = if is_everyone(role) {
                holders.everyone
            } else {
                holders.roles.iter().find(|(id, _)| *id == role.id).map_or(0, |(_, level)| *level)
            };
            Role { permissions: with_row(&role.permissions, row, level), ..role.clone() }
        })
        .collect()
}

fn person_level(person: &Person, roles: &[Role], row: &str) -> i64 {
    if person.role == "owner" {
        return row_max(row);
    }
    roles
        .iter()
        .filter(|role| is_everyone(role) || contains(&person.role_ids, &role.id))
        .map(|role| if is_admin(role) { row_max(row) } else { level_on(&role.permissions, row) })
        .max()
        .unwrap_or(0)
}

/// Who a "who can" change takes the row from, or lowers on the computers' ladder, and who it gives it to.
pub fn holders_after(people: &[Person], roles: &[Role], row: &str, holders: &RowHolders) -> (Vec<String>, Vec<String>) {
    let next = with_row_holders(roles, row, holders);
    let mut losing = Vec::new();
    let mut gaining = Vec::new();
    for person in people {
        let was = person_level(person, roles, row);
        let now = person_level(person, &next, row);
        if now < was {
            losing.push(person.user_id.clone());
        } else if now > was {
            gaining.push(person.user_id.clone());
        }
    }
    (losing, gaining)
}

fn reach_rows(role: &Role, everyone: Option<&Role>, areas: &[Area]) -> Vec<String> {
    let mut rows: Vec<String> = Vec::new();
    for area in areas {
        for row in area_rows(area) {
            let (own, base, _, _) = row_state(role, everyone, &row);
            let adds = if is_everyone(role) { own > 0 } else { own > base };
            if adds {
                add_unique(&mut rows, &row);
            }
        }
    }
    rows
}

/// What a role adds: everything as Administrador, its rows, its channels and its agents.
pub fn reach_of(role: &Role, everyone: Option<&Role>, areas: &[Area]) -> (bool, i64, i64, i64) {
    (
        is_admin(role),
        reach_rows(role, everyone, areas).len() as i64,
        role.channel_ids.len() as i64 + role.hidden_channels,
        role.agent_ids.len() as i64,
    )
}

fn writable_roles(roles: &[Role]) -> Vec<&Role> {
    roles.iter().filter(|role| !is_everyone(role) && role.editable && !is_admin(role)).collect()
}

/// A "who can" dialog's choice: everyone at `keep`, or only the ticked roles keep it while `everyone` goes to `low`.
pub fn row_holders(
    roles: &[Role],
    row: &str,
    everyone: bool,
    ticked: &[String],
    keep: i64,
    low: i64,
    from: Option<(&str, i64)>,
) -> RowHolders {
    let holders: Vec<(String, i64)> = writable_roles(roles)
        .iter()
        .map(|role| {
            let own = level_on(&role.permissions, row);
            let level = if everyone {
                own
            } else if contains(ticked, &role.id) {
                own.max(keep)
            } else if from.is_some_and(|(id, _)| id == role.id) {
                from.map_or(own, |(_, level)| level)
            } else {
                own.min(keep - 1).max(0)
            };
            (role.id.clone(), level)
        })
        .collect();
    RowHolders { everyone: if everyone { keep } else { low }, roles: holders }
}

/// Who a "who can" dialog starts with ticked: the holders, every writable role, or every one but that.
pub fn who_start(roles: &[Role], row: &str, keep: i64, start: &str, but: Option<&str>) -> Vec<String> {
    let writable = writable_roles(roles);
    let picked: Vec<&Role> = match start {
        "holders" => writable.into_iter().filter(|role| level_on(&role.permissions, row) >= keep).collect(),
        "all" => writable,
        _ => writable.into_iter().filter(|role| Some(role.id.as_str()) != but).collect(),
    };
    picked.into_iter().map(|role| role.id.clone()).collect()
}

/// Who sees a channel: every member (public), the people of some roles, or only who is added.
pub fn channel_reach(visibility: &str, audience: &[String]) -> (&'static str, Vec<String>) {
    if visibility == "public" {
        ("everyone", Vec::new())
    } else if !audience.is_empty() {
        ("roles", audience.to_vec())
    } else {
        ("private", Vec::new())
    }
}

/// Whether people with `role` see a channel through it: a public one, or one limited to it.
pub fn role_sees(role: &Role, visibility: &str, audience: &[String]) -> bool {
    visibility == "public" || (!is_everyone(role) && contains(audience, &role.id))
}

/// Who deleting a role takes out of channels: the members of a channel limited to it who hold none of its other roles,
/// its creator aside.
pub fn delete_leavers(
    role_id: &str,
    channels: &[(String, String, Vec<String>, Option<String>)],
    members_of: &[(String, Vec<String>)],
    people: &[Person],
) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (channel_id, visibility, audience, creator) in channels {
        if visibility != "private" || !contains(audience, role_id) {
            continue;
        }
        let kept: Vec<String> = audience.iter().filter(|id| *id != role_id).cloned().collect();
        let members: Vec<String> =
            members_of.iter().find(|(id, _)| id == channel_id).map(|(_, members)| members.clone()).unwrap_or_default();
        for person in people {
            if contains(&members, &person.user_id)
                && creator.as_deref() != Some(person.user_id.as_str())
                && contains(&person.role_ids, role_id)
                && !kept.iter().any(|id| contains(&person.role_ids, id))
            {
                add_unique(&mut out, &person.user_id);
            }
        }
    }
    out
}

fn area_reach(role: &Role, area: &Area, everyone: Option<&Role>) -> Vec<String> {
    let own = grants(&role.permissions);
    let base = base_of(role, everyone);
    area.keys
        .iter()
        .filter(|key| !COMPUTER_KEYS.contains(&key.as_str()))
        .filter(|key| contains(&own, key) || contains(&base, key))
        .cloned()
        .collect()
}

fn same(first: &[String], second: &[String]) -> bool {
    first.len() == second.len() && first.iter().all(|key| contains(second, key))
}

fn area_keys(area: &Area) -> Vec<String> {
    area.keys.iter().filter(|key| !COMPUTER_KEYS.contains(&key.as_str())).cloned().collect()
}

/// The area's level: nothing past `everyone`, its use keys, all of them, or a mix.
pub fn level_of(role: &Role, area: &Area, everyone: Option<&Role>) -> AreaLevel {
    let base = base_of(role, everyone);
    let base: Vec<String> = area_keys(area).into_iter().filter(|key| contains(&base, key)).collect();
    let reach = area_reach(role, area, everyone);
    if same(&reach, &base) {
        return AreaLevel::None;
    }
    let mut with_use = base.clone();
    for key in &area.use_keys {
        add_unique(&mut with_use, key);
    }
    if same(&reach, &with_use) {
        return AreaLevel::Use;
    }
    if same(&reach, &area_keys(area)) {
        return AreaLevel::Manage;
    }
    AreaLevel::Custom
}

/// The role's keys with the area set to `level`, the rest untouched.
pub fn with_level(role: &Role, area: &Area, level: AreaLevel) -> Vec<String> {
    if level == AreaLevel::Custom {
        return role.permissions.clone();
    }
    let keys = area_keys(area);
    let mut out: Vec<String> = role.permissions.iter().filter(|key| !keys.contains(key)).cloned().collect();
    let add: Vec<String> = match level {
        AreaLevel::Use => area.use_keys.clone(),
        AreaLevel::Manage => keys,
        AreaLevel::None | AreaLevel::Custom => Vec::new(),
    };
    for key in add {
        add_unique(&mut out, &key);
    }
    out
}

/// What sums a role up, most telling first: its own keys past what `everyone` gives.
pub fn summary_keys(role: &Role, everyone: Option<&Role>) -> Vec<String> {
    if role.permissions.iter().any(|key| key == "administrator") {
        return vec!["administrator".to_owned()];
    }
    let base = base_of(role, everyone);
    SUMMARY_ORDER
        .iter()
        .filter(|key| contains(&role.permissions, key) && !contains(&base, key))
        .map(|key| (*key).to_owned())
        .collect()
}

/// Top first, `everyone` last, each by position and then name.
pub fn sort_roles(roles: &[Role]) -> Vec<String> {
    let mut sorted: Vec<&Role> = roles.iter().collect();
    sorted.sort_by(|a, b| {
        i32::from(is_everyone(a))
            .cmp(&i32::from(is_everyone(b)))
            .then(a.position.cmp(&b.position))
            .then(a.name.cmp(&b.name))
    });
    sorted.iter().map(|role| role.id.clone()).collect()
}

/// The state the card reads.
pub fn view() -> Value {
    let everyone = Role {
        id: "everyone".to_owned(),
        kind: "everyone".to_owned(),
        name: "Todos".to_owned(),
        position: 0,
        editable: false,
        permissions: vec!["post".to_owned(), "talk_to_agents".to_owned(), "control_browsers".to_owned()],
        ..Role::default()
    };
    let admin = Role {
        id: "r0".to_owned(),
        kind: "custom".to_owned(),
        name: "Admin".to_owned(),
        position: 1,
        editable: true,
        permissions: vec!["administrator".to_owned()],
        ..Role::default()
    };
    let dev = Role {
        id: "r1".to_owned(),
        kind: "custom".to_owned(),
        name: "Dev".to_owned(),
        position: 2,
        editable: true,
        permissions: vec!["create_agents".to_owned(), "control_computers".to_owned()],
        channel_ids: vec!["c1".to_owned()],
        hidden_channels: 2,
        agent_ids: vec!["a1".to_owned(), "a2".to_owned()],
        ..Role::default()
    };
    let chat_area = Area {
        keys: vec!["post".to_owned(), "create_channels".to_owned(), "manage_channels".to_owned()],
        use_keys: vec!["post".to_owned()],
    };
    let agents_area = Area {
        keys: vec![
            "create_agents".to_owned(),
            "manage_agents".to_owned(),
            "control_browsers".to_owned(),
            "control_computers".to_owned(),
        ],
        use_keys: vec!["create_agents".to_owned()],
    };
    let areas = vec![chat_area.clone(), agents_area.clone()];
    let people = vec![
        Person { user_id: "u1".to_owned(), role: "owner".to_owned(), role_ids: vec![], ..Person::default() },
        Person {
            user_id: "u2".to_owned(),
            role: "member".to_owned(),
            role_ids: vec!["r1".to_owned()],
            ..Person::default()
        },
        Person {
            user_id: "u3".to_owned(),
            role: "member".to_owned(),
            role_ids: vec!["r0".to_owned()],
            ..Person::default()
        },
        Person { user_id: "u4".to_owned(), role: "member".to_owned(), role_ids: vec![], ..Person::default() },
    ];
    let roles = vec![everyone.clone(), admin.clone(), dev.clone()];
    let holders = RowHolders { everyone: 1, roles: vec![("r1".to_owned(), 1), ("r0".to_owned(), 0)] };
    let (level, base) = computer_level_of(&dev, Some(&everyone));
    let (losing, gaining) =
        holders_after(&people, &roles, "create_agents", &RowHolders { everyone: 0, roles: vec![("r1".to_owned(), 0)] });
    let (all, permissions, channels, agents) = reach_of(&dev, Some(&everyone), &areas);
    let (reach_kind, reach_roles) = channel_reach("private", &["r1".to_owned(), "r0".to_owned()]);
    let leavers = delete_leavers(
        "r0",
        &[("c2".to_owned(), "private".to_owned(), vec!["r0".to_owned()], Some("u1".to_owned()))],
        &[("c2".to_owned(), vec!["u3".to_owned()])],
        &people,
    );
    json!({
        "headline": format!("{} roles · {} keys", roles.len(), SUMMARY_ORDER.len()),
        "tone": "accent",
        "icon": "person.3",
        "limits": { "max": ROLES_MAX, "computersRow": COMPUTERS_ROW, "steps": COMPUTER_KEYS.len() },
        "grants": {
            "admin": grants(&["administrator".to_owned()]).len(),
            "computers": grants(&["control_computers".to_owned()]),
            "plain": grants(&["post".to_owned()]),
        },
        "computers": {
            "level": level.as_str(),
            "base": base.as_str(),
            "dev": with_computer_level(&dev, ComputerLevel::Full),
            "none": with_computer_level(&dev, ComputerLevel::None),
            "everyone": with_computer_level(&everyone, ComputerLevel::Browser),
            "everyoneBase": computer_level_of(&everyone, None).1.as_str(),
        },
        "rows": {
            "alone": group_rows(&chat_area),
            "withComputers": group_rows(&agents_area),
            "maxKey": row_max("post"),
            "maxComputers": row_max(COMPUTERS_ROW),
            "levelKey": level_on(&dev.permissions, "create_agents"),
            "levelComputers": level_on(&dev.permissions, COMPUTERS_ROW),
            "setKey": with_row(&dev.permissions, "manage_agents", 1),
            "setComputers": with_row(&dev.permissions, COMPUTERS_ROW, 2),
            "clear": with_row(&dev.permissions, "create_agents", 0),
        },
        "state": {
            "chat": row_json(row_state(&dev, Some(&everyone), "post")),
            "agents": row_json(row_state(&dev, Some(&everyone), "create_agents")),
            "computers": row_json(row_state(&dev, Some(&everyone), COMPUTERS_ROW)),
            "everyone": row_json(row_state(&everyone, None, "post")),
        },
        "holders": {
            "after": with_row_holders(&roles, "post", &holders).iter().map(|role| role.id.clone()).collect::<Vec<_>>(),
            "everyone": with_row_holders(&roles, "post", &holders).first().map(|role| role.permissions.clone()),
            "dev": with_row_holders(&roles, "post", &holders).get(2).map(|role| role.permissions.clone()),
            "losing": losing,
            "gaining": gaining,
        },
        "reach": {
            "rows": reach_rows(&dev, Some(&everyone), &areas),
            "everyone": reach_rows(&everyone, None, &areas),
            "all": all,
            "permissions": permissions,
            "channels": channels,
            "agents": agents,
        },
        "dialog": {
            "everyone": holders_json(&row_holders(&roles, "post", true, &[], 1, 0, None)),
            "ticked": holders_json(&row_holders(&roles, "post", false, &["r1".to_owned()], 1, 0, None)),
            "from": holders_json(&row_holders(&roles, "post", false, &[], 1, 0, Some(("r1", 2)))),
            "holders": who_start(&roles, "post", 0, "holders", None),
            "all": who_start(&roles, "post", 0, "all", None),
            "but": who_start(&roles, "post", 0, "but", Some("r1")),
        },
        "channels": {
            "public": channel_reach("public", &[]).0,
            "private": channel_reach("private", &["r1".to_owned()]).0,
            "roles": channel_reach("private", &["r1".to_owned()]).1,
            "sees": [role_sees(&dev, "private", &["r1".to_owned()]), role_sees(&everyone, "private", &["r1".to_owned()]), role_sees(&dev, "public", &[])],
            "kind": reach_kind,
            "kindRoles": reach_roles,
            "leavers": leavers,
        },
        "levels": {
            "chat": level_of(&dev, &chat_area, Some(&everyone)).as_str(),
            "agents": level_of(&dev, &agents_area, Some(&everyone)).as_str(),
            "everyone": level_of(&everyone, &chat_area, None).as_str(),
            "manage": with_level(&dev, &chat_area, AreaLevel::Manage),
            "none": with_level(&dev, &chat_area, AreaLevel::None),
        },
        "summary": {
            "dev": summary_keys(&dev, Some(&everyone)),
            "admin": summary_keys(&admin, Some(&everyone)),
            "order": sort_roles(&roles),
        },
        "line": format!("{} · {}", dev.name, sort_roles(&roles).len()),
    })
}

fn group_rows(area: &Area) -> Vec<String> {
    area_rows(area)
}

fn holders_json(holders: &RowHolders) -> Value {
    json!({
        "everyone": holders.everyone,
        "roles": holders.roles.iter().map(|(id, level)| json!({ "id": id, "level": level })).collect::<Vec<_>>(),
    })
}

fn row_json(state: (i64, i64, i64, bool)) -> Value {
    json!({ "own": state.0, "everyone": state.1, "level": state.2, "fromEveryone": state.3 })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn role(id: &str, kind: &str, permissions: &[&str]) -> Role {
        Role {
            id: id.to_owned(),
            kind: kind.to_owned(),
            name: id.to_owned(),
            editable: true,
            permissions: permissions.iter().map(|key| (*key).to_owned()).collect(),
            ..Role::default()
        }
    }

    fn person(user_id: &str, role: &str, role_ids: &[&str]) -> Person {
        Person {
            user_id: user_id.to_owned(),
            role: role.to_owned(),
            role_ids: role_ids.iter().map(|id| (*id).to_owned()).collect(),
            ..Person::default()
        }
    }

    #[test]
    fn the_grants_and_the_computers() {
        // administrator spreads out; the ladder implies the ones below
        assert_eq!(grants(&["administrator".to_owned()]).len(), SUMMARY_ORDER.len() - 1 + 1);
        assert!(grants(&["administrator".to_owned()]).contains(&"manage_roles".to_owned()));
        let computers = grants(&["control_computers".to_owned()]);
        assert!(computers.contains(&"own_browsers".to_owned()));
        assert!(computers.contains(&"control_browsers".to_owned()));
        assert_eq!(grants(&["post".to_owned()]), ["post"]);
        // the role's computer level, and what everyone gives
        let everyone = role("everyone", "everyone", &["own_browsers"]);
        let dev = role("r1", "custom", &["control_computers"]);
        assert_eq!(computer_level_of(&dev, Some(&everyone)), (ComputerLevel::Full, ComputerLevel::None));
        assert_eq!(computer_level_of(&everyone, None).1, ComputerLevel::None);
        assert_eq!(with_computer_level(&dev, ComputerLevel::None), Vec::<String>::new());
        assert_eq!(with_computer_level(&dev, ComputerLevel::Browser), ["control_browsers"]);
        assert_eq!(with_computer_level(&everyone, ComputerLevel::Full), ["own_computers"]);
        assert_eq!(ComputerLevel::parse("full"), Some(ComputerLevel::Full));
        assert_eq!(ComputerLevel::None.as_str(), "none");
        // a row's level, set back
        assert_eq!(level_on(&["create_agents".to_owned()], "create_agents"), 1);
        assert_eq!(level_on(&["create_agents".to_owned()], "manage_agents"), 0);
        assert_eq!(level_on(&["own_browsers".to_owned()], COMPUTERS_ROW), 1);
        assert_eq!(level_on(&["control_computers".to_owned()], COMPUTERS_ROW), 4);
        assert_eq!(level_on(&["administrator".to_owned()], "create_agents"), 0);
        assert_eq!(with_row(&["create_agents".to_owned()], "manage_agents", 1), ["create_agents", "manage_agents"]);
        assert_eq!(with_row(&["create_agents".to_owned()], "create_agents", 0), Vec::<String>::new());
        let ladder = with_row(&["own_browsers".to_owned(), "post".to_owned()], COMPUTERS_ROW, 2);
        assert_eq!(ladder, ["post", "own_computers"]);
        // a row on a role
        let state = row_state(&dev, Some(&everyone), "control_computers");
        assert_eq!(state.0, 4);
        assert_eq!(row_state(&everyone, None, "post").2, 0);
        let both = role("r2", "custom", &["post"]);
        let everyone_post = role("everyone", "everyone", &["post"]);
        assert_eq!(row_state(&both, Some(&everyone_post), "post"), (1, 1, 1, true));
    }

    #[test]
    fn the_holders_and_the_reach() {
        let everyone = role("everyone", "everyone", &["post"]);
        let dev = role("r1", "custom", &["create_agents", "control_computers"]);
        let admin = role("r0", "custom", &["administrator"]);
        let mut locked = role("r9", "custom", &["post"]);
        locked.editable = false;
        let roles = vec![everyone.clone(), dev.clone(), admin.clone(), locked.clone()];
        // the roles once a change is saved: the locked and Administrador ones as they were
        let holders = RowHolders { everyone: 1, roles: vec![("r1".to_owned(), 1)] };
        let after = with_row_holders(&roles, "post", &holders);
        assert_eq!(after[0].permissions, ["post"]);
        assert_eq!(after[1].permissions, ["create_agents", "control_computers", "post"]);
        assert_eq!(after[2].permissions, ["administrator"]);
        assert_eq!(after[3].permissions, ["post"]);
        // whom it takes the row from and gives it to
        let people = vec![
            person("u1", "owner", &[]),
            person("u2", "member", &["r1"]),
            person("u3", "member", &[]),
            person("u4", "member", &["r0"]),
        ];
        let (losing, gaining) = holders_after(
            &people,
            &roles,
            "create_agents",
            &RowHolders { everyone: 0, roles: vec![("r1".to_owned(), 0)] },
        );
        assert_eq!(losing, ["u2"]);
        assert!(gaining.is_empty());
        let (_, gaining) = holders_after(
            &people,
            &roles,
            "manage_agents",
            &RowHolders { everyone: 0, roles: vec![("r1".to_owned(), 1)] },
        );
        assert_eq!(gaining, ["u2"]);
        // what a role adds
        let chat =
            Area { keys: vec!["post".to_owned(), "create_channels".to_owned()], use_keys: vec!["post".to_owned()] };
        let agents = Area {
            keys: vec!["create_agents".to_owned(), "control_browsers".to_owned(), "control_computers".to_owned()],
            use_keys: vec!["create_agents".to_owned()],
        };
        let areas = vec![chat.clone(), agents.clone()];
        let dev =
            Role { channel_ids: vec!["c1".to_owned()], hidden_channels: 1, agent_ids: vec!["a1".to_owned()], ..dev };
        assert_eq!(reach_rows(&dev, Some(&everyone), &areas), ["create_agents", COMPUTERS_ROW]);
        assert_eq!(reach_of(&dev, Some(&everyone), &areas), (false, 2, 2, 1));
        assert_eq!(reach_of(&admin, Some(&everyone), &areas).0, true);
        // a "who can" dialog's choice and who it starts with
        let choice = row_holders(&roles, "post", true, &[], 1, 0, None);
        assert_eq!(choice.everyone, 1);
        assert_eq!(choice.roles, [("r1".to_owned(), 0)]);
        let choice = row_holders(&roles, "post", false, &["r1".to_owned()], 1, 0, None);
        assert_eq!(choice.everyone, 0);
        assert_eq!(choice.roles, [("r1".to_owned(), 1)]);
        let choice = row_holders(&roles, "post", false, &[], 1, 0, Some(("r1", 0)));
        assert_eq!(choice.roles, [("r1".to_owned(), 0)]);
        assert_eq!(who_start(&roles, "post", 0, "holders", None), ["r1"]);
        assert_eq!(who_start(&roles, "post", 1, "all", None), ["r1"]);
        assert_eq!(who_start(&roles, "post", 1, "but", Some("r1")), Vec::<String>::new());
    }

    #[test]
    fn the_channels_and_the_summary() {
        // who sees a channel
        assert_eq!(channel_reach("public", &[]), ("everyone", Vec::<String>::new()));
        assert_eq!(channel_reach("private", &["r1".to_owned()]), ("roles", vec!["r1".to_owned()]));
        assert_eq!(channel_reach("private", &[]), ("private", Vec::<String>::new()));
        let dev = role("r1", "custom", &[]);
        let everyone = role("everyone", "everyone", &[]);
        assert!(role_sees(&dev, "public", &[]));
        assert!(role_sees(&dev, "private", &["r1".to_owned()]));
        assert!(!role_sees(&dev, "private", &["r2".to_owned()]));
        assert!(!role_sees(&everyone, "private", &["r1".to_owned()]));
        // who deleting a role takes out of channels
        let people = vec![
            person("u1", "member", &["r1"]),
            person("u2", "member", &["r1", "r2"]),
            person("u3", "member", &["r2"]),
        ];
        let channels = vec![
            ("c1".to_owned(), "private".to_owned(), vec!["r1".to_owned()], None),
            ("c2".to_owned(), "private".to_owned(), vec!["r1".to_owned(), "r2".to_owned()], None),
            ("c3".to_owned(), "public".to_owned(), vec![], Some("u1".to_owned())),
            ("c4".to_owned(), "private".to_owned(), vec!["r1".to_owned()], Some("u1".to_owned())),
        ];
        let members = vec![
            ("c1".to_owned(), vec!["u1".to_owned(), "u2".to_owned()]),
            ("c2".to_owned(), vec!["u2".to_owned()]),
            ("c4".to_owned(), vec!["u1".to_owned()]),
        ];
        assert_eq!(delete_leavers("r1", &channels, &members, &people), ["u1", "u2"]);
        // the area's level and its keys
        let chat = Area {
            keys: vec!["post".to_owned(), "create_channels".to_owned(), "manage_channels".to_owned()],
            use_keys: vec!["post".to_owned()],
        };
        let everyone = role("everyone", "everyone", &["post"]);
        assert_eq!(level_of(&everyone, &chat, None), AreaLevel::Use);
        assert_eq!(level_of(&role("r1", "custom", &["post"]), &chat, Some(&everyone)), AreaLevel::None);
        assert_eq!(
            level_of(&role("r1", "custom", &["post", "create_channels"]), &chat, Some(&everyone)),
            AreaLevel::Custom
        );
        assert_eq!(
            level_of(&role("r1", "custom", &["post", "create_channels", "manage_channels"]), &chat, Some(&everyone)),
            AreaLevel::Manage
        );
        assert_eq!(level_of(&role("r1", "custom", &["create_channels"]), &chat, Some(&everyone)), AreaLevel::Custom);
        assert_eq!(with_level(&role("r1", "custom", &["create_channels"]), &chat, AreaLevel::Use), ["post"]);
        assert_eq!(
            with_level(&role("r1", "custom", &["create_channels"]), &chat, AreaLevel::Manage),
            ["post", "create_channels", "manage_channels"]
        );
        assert_eq!(
            with_level(&role("r1", "custom", &["create_channels"]), &chat, AreaLevel::None),
            Vec::<String>::new()
        );
        assert_eq!(
            with_level(&role("r1", "custom", &["create_channels"]), &chat, AreaLevel::Custom),
            ["create_channels"]
        );
        // what sums a role up, and the list's order
        let admin = role("r0", "custom", &["administrator"]);
        assert_eq!(summary_keys(&admin, Some(&everyone)), ["administrator"]);
        let dev = role("r1", "custom", &["post", "create_channels", "view_usage", "manage_roles"]);
        assert_eq!(summary_keys(&dev, Some(&everyone)), ["manage_roles", "view_usage", "create_channels"]);
        let mut first = role("r2", "custom", &[]);
        first.position = 1;
        let mut second = role("r3", "custom", &[]);
        second.position = 2;
        let roles = vec![everyone.clone(), first, second];
        assert_eq!(sort_roles(&roles), ["r2", "r3", "everyone"]);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["limits"]["max"], 100);
        assert_eq!(state["limits"]["steps"], 4);
        assert_eq!(state["grants"]["plain"], json!(["post"]));
        assert!(state["grants"]["computers"].as_array().unwrap().contains(&json!("own_browsers")));
        assert_eq!(state["computers"]["level"], "full");
        assert_eq!(state["computers"]["base"], "browser");
        assert_eq!(state["computers"]["everyone"], json!(["post", "talk_to_agents", "own_browsers"]));
        assert_eq!(state["rows"]["withComputers"], json!(["create_agents", "manage_agents", "computers"]));
        assert_eq!(state["rows"]["maxComputers"], 4);
        assert_eq!(state["rows"]["levelComputers"], 4);
        assert_eq!(state["state"]["agents"], json!({ "own": 1, "everyone": 0, "level": 1, "fromEveryone": false }));
        assert_eq!(state["state"]["everyone"], json!({ "own": 1, "everyone": 1, "level": 1, "fromEveryone": true }));
        assert_eq!(state["holders"]["losing"], json!(["u2"]));
        assert_eq!(state["reach"]["permissions"], 2);
        assert_eq!(state["dialog"]["everyone"]["everyone"], 1);
        assert_eq!(state["dialog"]["holders"], json!(["r1"]));
        assert_eq!(state["channels"]["kind"], "roles");
        assert_eq!(state["channels"]["sees"], json!([true, false, true]));
        assert_eq!(state["channels"]["leavers"], json!(["u3"]));
        assert_eq!(state["levels"]["everyone"], "use");
        assert_eq!(state["summary"]["order"], json!(["r0", "r1", "everyone"]));
        assert_eq!(state["line"], "Dev · 3");
    }
}
