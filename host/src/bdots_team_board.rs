#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/features/team/logic.ts` and the team views behind it
//! (`packages/client/src/lib/agent-groups.ts`, `team-views.ts`) (Apache 2.0): the phone's Equipe — its sections by
//! sector, its org chart by the person or role each agent answers to, and its map by channel, with the right hand left
//! out.
//!
//! The chart draws each agent once even if the stored lines loop; a role that answers for agents is a column of its own
//! (`role:<id>`), and the agents with nobody are last. The map puts an agent in every channel it is in, then the ones in
//! none. Only `botInsights` uses this.

use std::collections::BTreeSet;

use serde_json::{Value, json};

/// The phone's views of the team.
pub const TEAM_VIEWS: &[&str] = &["list", "chart", "map"];

/// The key of the section of agents with nobody.
pub const NONE_SECTION: &str = "none";

const ROLE_OWNER_PREFIX: &str = "role:";

/// An agent as the team lists it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TeamAgent {
    pub id: String,
    pub name: String,
    pub handle: String,
    pub role: String,
    pub channel_ids: Vec<String>,
    pub reports_to_agent_id: Option<String>,
    pub owner_user_id: Option<String>,
    /// Whoever holds this role answers for the agent, instead of a person.
    pub owner_role_id: Option<String>,
}

/// A sector.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AgentGroup {
    pub id: String,
    pub name: String,
    pub agent_ids: Vec<String>,
    pub lead_user_id: Option<String>,
    pub backup_user_id: Option<String>,
}

/// A person of the workspace.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Member {
    pub user_id: String,
    pub name: String,
}

/// A channel.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Channel {
    pub id: String,
    pub name: String,
}

/// A workspace role.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OrgRole {
    pub id: String,
    pub name: String,
}

/// An agent on the chart with the agents that report to it under it, all the way down.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChartNode {
    pub agent: TeamAgent,
    pub reports: Vec<ChartNode>,
}

/// A column of the org chart: a person, a role, or nobody.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChartColumn {
    pub person_id: Option<String>,
    pub role_id: Option<String>,
    pub agents: Vec<TeamAgent>,
    pub nodes: Vec<ChartNode>,
}

/// A column of the map: a channel, or the agents in none.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MapColumn {
    pub channel_id: Option<String>,
    pub agents: Vec<TeamAgent>,
}

/// One section of the phone's Equipe: a title (a sector, a person or a channel) and its agents.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TeamSection {
    pub key: String,
    /// A sector's, a person's or a channel's name; none for the "none" section.
    pub title: Option<String>,
    /// A sector's lead and substitute by name.
    pub lead: Option<String>,
    pub backup: Option<String>,
    pub agents: Vec<TeamAgent>,
}

/// The sector an agent is in, if any.
pub fn group_of<'a>(groups: &'a [AgentGroup], agent_id: &str) -> Option<&'a AgentGroup> {
    groups.iter().find(|group| group.agent_ids.iter().any(|id| id == agent_id))
}

/// The agents by sector, each sector in the workspace's order with its agents in the sector's, and the rest as they came.
pub fn agent_sections(
    agents: &[TeamAgent],
    groups: &[AgentGroup],
) -> (Vec<TeamAgent>, Vec<(AgentGroup, Vec<TeamAgent>)>) {
    let mut placed: BTreeSet<String> = BTreeSet::new();
    let mut sections = Vec::new();
    for group in groups {
        let mut items = Vec::new();
        for id in &group.agent_ids {
            if placed.contains(id) {
                continue;
            }
            if let Some(agent) = agents.iter().find(|agent| &agent.id == id) {
                placed.insert(id.clone());
                items.push(agent.clone());
            }
        }
        sections.push((group.clone(), items));
    }
    let ungrouped = agents.iter().filter(|agent| !placed.contains(&agent.id)).cloned().collect();
    (ungrouped, sections)
}

/// The chart's columns, the roles that answer for agents first.
pub fn roles_first(columns: Vec<ChartColumn>) -> Vec<ChartColumn> {
    let (roles, people): (Vec<ChartColumn>, Vec<ChartColumn>) =
        columns.into_iter().partition(|column| column.role_id.is_some());
    roles.into_iter().chain(people).collect()
}

/// The agent reports to (its supervisor), when it is still on the team.
pub fn supervisor_of<'a>(agent: &TeamAgent, agents: &'a [TeamAgent]) -> Option<&'a TeamAgent> {
    let id = agent.reports_to_agent_id.as_deref()?;
    if id == agent.id {
        return None;
    }
    agents.iter().find(|candidate| candidate.id == id)
}

/// The agents that report to `agent_id` directly, in the team's order.
pub fn reports_of<'a>(agent_id: &str, agents: &'a [TeamAgent]) -> Vec<&'a TeamAgent> {
    agents
        .iter()
        .filter(|agent| agent.reports_to_agent_id.as_deref() == Some(agent_id) && agent.id != agent_id)
        .collect()
}

/// The top of an agent's line: itself when it reports to no agent.
pub fn line_top<'a>(agent: &'a TeamAgent, agents: &'a [TeamAgent]) -> &'a TeamAgent {
    let mut at = agent;
    let mut seen = BTreeSet::from([agent.id.clone()]);
    while let Some(up) = supervisor_of(at, agents) {
        if seen.contains(&up.id) {
            break;
        }
        seen.insert(up.id.clone());
        at = up;
    }
    at
}

/// A picker's value for a role (a person's is their id): `role:<id>`.
fn role_owner_value(role_id: &str) -> String {
    format!("{ROLE_OWNER_PREFIX}{role_id}")
}

/// The role a picked value names, or none for a person.
fn role_of_owner_value(value: &str) -> Option<String> {
    value.strip_prefix(ROLE_OWNER_PREFIX).map(str::to_owned)
}

/// Who an agent reports to on the chart: its line's top agent's owner, else that agent's sector's lead.
pub fn reports_to(
    agent: &TeamAgent,
    groups: &[AgentGroup],
    members: &BTreeSet<String>,
    agents: &[TeamAgent],
) -> Option<String> {
    let top = line_top(agent, agents);
    if let Some(user) = &top.owner_user_id {
        if members.contains(user) {
            return Some(user.clone());
        }
    }
    if let Some(role) = &top.owner_role_id {
        return Some(role_owner_value(role));
    }
    let lead = group_of(groups, &top.id).and_then(|group| group.lead_user_id.clone());
    lead.filter(|lead| members.contains(lead))
}

/// `top` and its line as a tree (an agent drawn once even if the stored lines loop).
fn node_of(top: &TeamAgent, shown: &[TeamAgent], seen: &mut BTreeSet<String>) -> ChartNode {
    seen.insert(top.id.clone());
    let candidates: Vec<&TeamAgent> =
        reports_of(&top.id, shown).into_iter().filter(|agent| !seen.contains(&agent.id)).collect();
    let reports = candidates.into_iter().map(|agent| node_of(agent, shown, seen)).collect();
    ChartNode { agent: top.clone(), reports }
}

/// One chart column, its nodes from the tops of its lines and any line that loops.
fn column_of(
    key: Option<String>,
    list: Vec<TeamAgent>,
    shown: &[TeamAgent],
    seen: &mut BTreeSet<String>,
) -> ChartColumn {
    let mut nodes: Vec<ChartNode> = list
        .iter()
        .filter(|agent| line_top(agent, shown).id == agent.id)
        .map(|agent| node_of(agent, shown, seen))
        .collect();
    for agent in &list {
        if !seen.contains(&agent.id) {
            nodes.push(node_of(agent, shown, seen));
        }
    }
    let role_id = key.as_deref().and_then(role_of_owner_value);
    ChartColumn { person_id: if role_id.is_some() { None } else { key }, role_id, agents: list, nodes }
}

/// The org chart by person or role: one column per person someone answers to, in the order their first agent came,
/// and the agents with nobody last.
pub fn chart_by_person(agents: &[TeamAgent], groups: &[AgentGroup], members: &BTreeSet<String>) -> Vec<ChartColumn> {
    let mut columns: Vec<(Option<String>, Vec<TeamAgent>)> = Vec::new();
    for agent in agents {
        let to = reports_to(agent, groups, members, agents);
        match columns.iter().position(|(key, _)| key == &to) {
            Some(index) => columns[index].1.push(agent.clone()),
            None => columns.push((to, vec![agent.clone()])),
        }
    }
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    let mut none: Option<Vec<TeamAgent>> = None;
    for (key, list) in columns {
        if key.is_none() {
            none = Some(list);
            continue;
        }
        out.push(column_of(key, list, agents, &mut seen));
    }
    if let Some(list) = none {
        out.push(column_of(None, list, agents, &mut seen));
    }
    out
}

/// The map's columns: one per channel with agents in it, in the sidebar's order, then the agents in none.
pub fn map_columns(agents: &[TeamAgent], channel_order: &[String]) -> Vec<MapColumn> {
    let known: BTreeSet<&str> = channel_order.iter().map(String::as_str).collect();
    let mut columns: Vec<MapColumn> = channel_order
        .iter()
        .map(|channel_id| MapColumn {
            channel_id: Some(channel_id.clone()),
            agents: agents.iter().filter(|agent| agent.channel_ids.contains(channel_id)).cloned().collect(),
        })
        .filter(|column| !column.agents.is_empty())
        .collect();
    let nowhere: Vec<TeamAgent> = agents
        .iter()
        .filter(|agent| !agent.channel_ids.iter().any(|id| known.contains(id.as_str())))
        .cloned()
        .collect();
    if !nowhere.is_empty() {
        columns.push(MapColumn { channel_id: None, agents: nowhere });
    }
    columns
}

/// The name of a person here, if the id is one.
fn name_of(members: &[Member], id: Option<&str>) -> Option<String> {
    let id = id?;
    members.iter().find(|member| member.user_id == id).map(|member| member.name.clone())
}

/// The phone's Equipe as sections, one view at a time; the right hand is never in them.
pub fn team_sections(
    view: &str,
    agents: &[TeamAgent],
    groups: &[AgentGroup],
    members: &[Member],
    channels: &[Channel],
    roles: &[OrgRole],
    right_hand_id: Option<&str>,
) -> Vec<TeamSection> {
    let shown: Vec<TeamAgent> =
        agents.iter().filter(|agent| right_hand_id != Some(agent.id.as_str())).cloned().collect();
    if view == "list" {
        let (ungrouped, sections) = agent_sections(&shown, groups);
        let mut out: Vec<TeamSection> = sections
            .into_iter()
            .filter(|(_, items)| !items.is_empty())
            .map(|(group, items)| TeamSection {
                key: group.id.clone(),
                title: Some(group.name.clone()),
                lead: name_of(members, group.lead_user_id.as_deref()),
                backup: name_of(members, group.backup_user_id.as_deref()),
                agents: items,
            })
            .collect();
        if !ungrouped.is_empty() {
            out.push(TeamSection {
                key: NONE_SECTION.to_owned(),
                title: None,
                lead: None,
                backup: None,
                agents: ungrouped,
            });
        }
        return out;
    }
    if view == "chart" {
        let member_ids: BTreeSet<String> = members.iter().map(|member| member.user_id.clone()).collect();
        return roles_first(chart_by_person(&shown, groups, &member_ids))
            .into_iter()
            .map(|column| {
                let key = column.role_id.as_ref().map_or_else(
                    || column.person_id.clone().unwrap_or_else(|| NONE_SECTION.to_owned()),
                    |role| role_owner_value(role),
                );
                let title = column.role_id.as_ref().map_or_else(
                    || name_of(members, column.person_id.as_deref()),
                    |role| roles.iter().find(|known| &known.id == role).map(|known| known.name.clone()),
                );
                TeamSection { key, title, lead: None, backup: None, agents: column.agents }
            })
            .collect();
    }
    let order: Vec<String> = channels.iter().map(|channel| channel.id.clone()).collect();
    map_columns(&shown, &order)
        .into_iter()
        .map(|column| {
            let key = column.channel_id.clone().unwrap_or_else(|| NONE_SECTION.to_owned());
            let title = column.channel_id.as_ref().and_then(|id| {
                channels.iter().find(|channel| &channel.id == id).map(|channel| format!("#{}", channel.name))
            });
            TeamSection { key, title, lead: None, backup: None, agents: column.agents }
        })
        .collect()
}

/// The chart's rows top to bottom: each line, a report one step in.
pub fn chart_rows(nodes: &[ChartNode]) -> Vec<(TeamAgent, usize)> {
    let mut out = Vec::new();
    fn walk(nodes: &[ChartNode], depth: usize, out: &mut Vec<(TeamAgent, usize)>) {
        for node in nodes {
            out.push((node.agent.clone(), depth));
            walk(&node.reports, depth + 1, out);
        }
    }
    walk(nodes, 0, &mut out);
    out
}

/// Whether the line of `level` runs on past row `index`: a row of that level follows before the line climbs above it.
pub fn line_continues(depths: &[usize], index: usize, level: usize) -> bool {
    for depth in depths.iter().skip(index + 1) {
        if *depth < level {
            return false;
        }
        if *depth == level {
            return true;
        }
    }
    false
}

/// The names of a list of agents, for the card.
fn names(agents: &[TeamAgent]) -> Vec<String> {
    agents.iter().map(|agent| agent.name.clone()).collect()
}

/// The state the card reads.
pub fn view() -> Value {
    let agents = vec![
        TeamAgent {
            id: "a1".to_owned(),
            name: "Ada".to_owned(),
            handle: "ada".to_owned(),
            role: "Lead".to_owned(),
            channel_ids: vec!["c1".to_owned(), "c2".to_owned()],
            reports_to_agent_id: None,
            owner_user_id: Some("u1".to_owned()),
            owner_role_id: None,
        },
        TeamAgent {
            id: "a2".to_owned(),
            name: "Bo".to_owned(),
            handle: "bo".to_owned(),
            role: "Dev".to_owned(),
            channel_ids: vec!["c2".to_owned()],
            reports_to_agent_id: Some("a1".to_owned()),
            owner_user_id: Some("u2".to_owned()),
            owner_role_id: None,
        },
        TeamAgent {
            id: "a3".to_owned(),
            name: "Cy".to_owned(),
            handle: "cy".to_owned(),
            role: "Dev".to_owned(),
            channel_ids: vec!["c1".to_owned()],
            reports_to_agent_id: Some("a2".to_owned()),
            owner_user_id: None,
            owner_role_id: None,
        },
        TeamAgent {
            id: "a4".to_owned(),
            name: "Di".to_owned(),
            handle: "di".to_owned(),
            role: "Right hand".to_owned(),
            channel_ids: vec!["c2".to_owned()],
            reports_to_agent_id: None,
            owner_user_id: Some("u3".to_owned()),
            owner_role_id: None,
        },
    ];
    let groups = vec![
        AgentGroup {
            id: "g1".to_owned(),
            name: "Ventas".to_owned(),
            agent_ids: vec!["a3".to_owned(), "a1".to_owned()],
            lead_user_id: Some("u1".to_owned()),
            backup_user_id: Some("u2".to_owned()),
        },
        AgentGroup {
            id: "g2".to_owned(),
            name: "Vacío".to_owned(),
            agent_ids: Vec::new(),
            lead_user_id: None,
            backup_user_id: None,
        },
    ];
    let members = vec![
        Member { user_id: "u1".to_owned(), name: "Ada".to_owned() },
        Member { user_id: "u2".to_owned(), name: "Bo".to_owned() },
        Member { user_id: "u3".to_owned(), name: "Di".to_owned() },
    ];
    let channels = vec![
        Channel { id: "c1".to_owned(), name: "Ventas".to_owned() },
        Channel { id: "c2".to_owned(), name: "Prod".to_owned() },
    ];
    let roles = vec![OrgRole { id: "r1".to_owned(), name: "Finanzas".to_owned() }];
    let list = team_sections("list", &agents, &groups, &members, &channels, &roles, Some("a4"));
    let chart = team_sections("chart", &agents, &groups, &members, &channels, &roles, Some("a4"));
    let shown: Vec<TeamAgent> = agents.iter().filter(|agent| agent.id != "a4").cloned().collect();
    let member_ids: BTreeSet<String> = members.iter().map(|member| member.user_id.clone()).collect();
    let columns = chart_by_person(&shown, &groups, &member_ids);
    let rows = chart_rows(&columns[0].nodes);
    let depths: Vec<usize> = rows.iter().map(|(_, depth)| *depth).collect();
    let map = team_sections("map", &agents, &groups, &members, &channels, &roles, Some("a4"));
    json!({
        "headline": format!("{} sectors · {} columns · {} channels", list.len(), chart.len(), map.len()),
        "tone": "accent",
        "icon": "person.3",
        "views": TEAM_VIEWS,
        "sections": list.iter().map(|section| json!({
            "key": section.key,
            "title": section.title,
            "lead": section.lead,
            "backup": section.backup,
            "agents": names(&section.agents),
        })).collect::<Vec<_>>(),
        "chart": chart.iter().map(|section| json!({
            "key": section.key,
            "title": section.title,
            "agents": names(&section.agents),
        })).collect::<Vec<_>>(),
        "map": map.iter().map(|section| json!({
            "key": section.key,
            "title": section.title,
            "agents": names(&section.agents),
        })).collect::<Vec<_>>(),
        "rows": rows.iter().map(|(agent, depth)| json!({ "name": agent.name, "depth": depth })).collect::<Vec<_>>(),
        "lines": {
            "top": line_continues(&depths, 0, 0),
            "middle": line_continues(&depths, 1, 1),
            "last": line_continues(&depths, 2, 2),
            "gone": line_continues(&depths, 1, 0),
        },
        "rightHand": { "views": TEAM_VIEWS.len(), "none": NONE_SECTION },
        "columns": columns.iter().map(|column| json!({
            "person": column.person_id,
            "role": column.role_id,
            "agents": names(&column.agents),
        })).collect::<Vec<_>>(),
        "line": format!("{} · {}", list[0].key, list[1].key),
        "summary": [
            { "key": "sections", "value": list.len().to_string() },
            { "key": "columns", "value": chart.len().to_string() },
            { "key": "channels", "value": map.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn agent(id: &str, name: &str, reports: Option<&str>, channels: &[&str]) -> TeamAgent {
        TeamAgent {
            id: id.to_owned(),
            name: name.to_owned(),
            handle: name.to_lowercase(),
            role: "Dev".to_owned(),
            channel_ids: channels.iter().map(|channel| (*channel).to_owned()).collect(),
            reports_to_agent_id: reports.map(str::to_owned),
            owner_user_id: Some(format!("u-{id}")),
            owner_role_id: None,
        }
    }

    fn members() -> Vec<Member> {
        vec![
            Member { user_id: "u-a".to_owned(), name: "Ada".to_owned() },
            Member { user_id: "u-b".to_owned(), name: "Bo".to_owned() },
        ]
    }

    fn member_ids() -> BTreeSet<String> {
        members().into_iter().map(|member| member.user_id).collect()
    }

    #[test]
    fn the_sectors() {
        let agents = vec![
            agent("a", "Ada", None, &["c1", "c2"]),
            agent("b", "Bo", Some("a"), &["c2"]),
            agent("c", "Cy", Some("b"), &["c1"]),
        ];
        let groups = vec![
            AgentGroup {
                id: "g1".to_owned(),
                name: "Ventas".to_owned(),
                agent_ids: vec!["c".to_owned(), "a".to_owned()],
                lead_user_id: Some("u-a".to_owned()),
                backup_user_id: Some("u-b".to_owned()),
            },
            AgentGroup {
                id: "g2".to_owned(),
                name: "Vacío".to_owned(),
                agent_ids: Vec::new(),
                lead_user_id: None,
                backup_user_id: None,
            },
        ];
        assert_eq!(group_of(&groups, "c").unwrap().name, "Ventas");
        assert_eq!(group_of(&groups, "b"), None);
        let (ungrouped, sections) = agent_sections(&agents, &groups);
        // the sector's own order, then the rest as they came
        assert_eq!(sections.len(), 2);
        assert_eq!(names(&sections[0].1), ["Cy", "Ada"]);
        assert!(sections[1].1.is_empty());
        assert_eq!(names(&ungrouped), ["Bo"]);
        // the list skips empty sectors and the right hand
        let list = team_sections("list", &agents, &groups, &members(), &[], &[], Some("a"));
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].key, "g1");
        assert_eq!(list[0].lead.as_deref(), Some("Ada"));
        assert_eq!(list[0].backup.as_deref(), Some("Bo"));
        assert_eq!(names(&list[0].agents), ["Cy"]);
        assert_eq!(list[1].key, NONE_SECTION);
        assert_eq!(names(&list[1].agents), ["Bo"]);
        assert_eq!(list[1].title, None);
    }

    #[test]
    fn the_lines_and_the_chart() {
        let agents = vec![
            agent("a", "Ada", None, &["c1", "c2"]),
            agent("b", "Bo", Some("a"), &["c2"]),
            agent("c", "Cy", Some("b"), &["c1"]),
        ];
        assert_eq!(supervisor_of(&agents[1], &agents).map(|agent| agent.name.as_str()), Some("Ada"));
        assert_eq!(reports_of("a", &agents).len(), 1);
        assert_eq!(reports_of("c", &agents).len(), 0);
        assert_eq!(line_top(&agents[2], &agents).name, "Ada");
        // a loop in storage still has a top's line bounded
        let mut looping = agents.clone();
        looping[0].reports_to_agent_id = Some("c".to_owned());
        assert!(line_top(&looping[0], &looping).id.len() <= 1);
        // one column per person someone answers to, the agents still first
        let columns = chart_by_person(&agents, &[], &member_ids());
        assert_eq!(columns.len(), 1);
        assert_eq!(columns[0].person_id.as_deref(), Some("u-a"));
        assert_eq!(names(&columns[0].agents), ["Ada", "Bo", "Cy"]);
        let rows = chart_rows(&columns[0].nodes);
        assert_eq!(
            rows.iter().map(|(agent, depth)| (agent.name.as_str(), *depth)).collect::<Vec<_>>(),
            [("Ada", 0), ("Bo", 1), ("Cy", 2)]
        );
        // a role that answers for agents becomes a column of its own
        let mut by_role = agents.clone();
        by_role[0].owner_user_id = None;
        by_role[0].owner_role_id = Some("r1".to_owned());
        let columns = chart_by_person(&by_role, &[], &member_ids());
        assert_eq!(columns[0].role_id.as_deref(), Some("r1"));
        assert_eq!(columns[0].person_id, None);
        // a sector's lead answers when no owner does
        let mut by_lead = agents.clone();
        by_lead[0].owner_user_id = None;
        let groups = vec![AgentGroup {
            id: "g1".to_owned(),
            name: "Ventas".to_owned(),
            agent_ids: vec!["a".to_owned()],
            lead_user_id: Some("u-b".to_owned()),
            backup_user_id: None,
        }];
        assert_eq!(reports_to(&by_lead[0], &groups, &member_ids(), &by_lead).as_deref(), Some("u-b"));
        // the row lines
        let depths = [0, 1, 2, 1];
        assert!(line_continues(&depths, 0, 0));
        assert!(line_continues(&depths, 1, 1));
        assert!(!line_continues(&depths, 2, 2));
        assert!(!line_continues(&depths, 1, 0));
        assert!(!line_continues(&depths, 3, 0));
    }

    #[test]
    fn the_map() {
        let agents = vec![
            agent("a", "Ada", None, &["c1", "c2"]),
            agent("b", "Bo", Some("a"), &["c2"]),
            agent("c", "Cy", Some("b"), &["c9"]),
        ];
        let order = vec!["c1".to_owned(), "c2".to_owned(), "gone".to_owned()];
        let columns = map_columns(&agents, &order);
        // a channel with nobody is left out; an unknown channel counts as nowhere
        assert_eq!(columns.len(), 3);
        assert_eq!(columns[0].channel_id.as_deref(), Some("c1"));
        assert_eq!(names(&columns[0].agents), ["Ada"]);
        assert_eq!(names(&columns[1].agents), ["Ada", "Bo"]);
        assert_eq!(columns[2].channel_id, None);
        assert_eq!(names(&columns[2].agents), ["Cy"]);
        // the map's sections name their channels
        let channels = vec![
            Channel { id: "c1".to_owned(), name: "Ventas".to_owned() },
            Channel { id: "c2".to_owned(), name: "Prod".to_owned() },
        ];
        let map = team_sections("map", &agents, &[], &members(), &channels, &[], None);
        assert_eq!(map[0].key, "c1");
        assert_eq!(map[0].title.as_deref(), Some("#Ventas"));
        assert_eq!(map.last().unwrap().key, NONE_SECTION);
        assert_eq!(map.last().unwrap().title, None);
    }

    #[test]
    fn the_chart_sections() {
        let agents = vec![agent("a", "Ada", None, &[]), agent("b", "Bo", Some("a"), &[])];
        let roles = vec![OrgRole { id: "r1".to_owned(), name: "Finanzas".to_owned() }];
        let mut by_role = agents.clone();
        by_role[0].owner_user_id = None;
        by_role[0].owner_role_id = Some("r1".to_owned());
        let chart = team_sections("chart", &by_role, &[], &members(), &[], &roles, None);
        // the role's column first, named by the workspace's role
        assert_eq!(chart[0].key, "role:r1");
        assert_eq!(chart[0].title.as_deref(), Some("Finanzas"));
        // the right hand is left out of every view
        let skipped = team_sections("chart", &agents, &[], &members(), &[], &roles, Some("b"));
        assert_eq!(skipped.iter().map(|section| section.agents.len()).sum::<usize>(), 1);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["views"].as_array().unwrap().len(), 3);
        assert_eq!(state["sections"].as_array().unwrap().len(), 2);
        assert_eq!(state["sections"][0]["key"], "g1");
        assert_eq!(state["sections"][1]["agents"], json!(["Bo"]));
        assert_eq!(state["chart"][0]["key"], "u1");
        assert_eq!(state["chart"][0]["agents"], json!(["Ada", "Bo", "Cy"]));
        assert_eq!(state["map"][0]["key"], "c1");
        assert_eq!(state["map"][0]["title"], "#Ventas");
        assert_eq!(state["rows"][2]["name"], "Cy");
        assert_eq!(state["rows"][2]["depth"], 2);
        assert_eq!(state["lines"]["top"], true);
        assert_eq!(state["lines"]["last"], false);
        assert_eq!(state["lines"]["gone"], false);
        assert_eq!(state["columns"][0]["person"], "u1");
        assert_eq!(state["summary"][1]["key"], "columns");
    }
}
