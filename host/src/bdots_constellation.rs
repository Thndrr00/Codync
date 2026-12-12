#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/features/constellation/logic.ts` (Apache 2.0): a sky of
//! what the team knows — agents, the pages they read and what they learned as stars, with the real links between
//! them, the map's framing and the small squares a sky draws with.
//!
//! A memory map keeps the most used memories that still exist, each tied to its agent and lit when used in the last
//! day. The wiki map links pages to each other and agents to what they read this week; the web's pages map weighs a
//! page by how linked it is. Names that would cover each other give way, and a small sky keeps the strongest stars.
//! The graph layout itself stays out (it is not pure here). Only `botInsights` uses this.
//!
//! `bdots_wiki` reads the pages; this draws them.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

/// How many memories a map draws (the most used).
pub const MAP_MEMORIES: usize = 60;

/// A page's pixels: a four-pointed star.
pub const STAR_SPRITE: &[(i64, i64)] = &[
    (0, -3),
    (0, -2),
    (0, -1),
    (-3, 0),
    (-2, 0),
    (-1, 0),
    (0, 0),
    (1, 0),
    (2, 0),
    (3, 0),
    (0, 1),
    (0, 2),
    (0, 3),
    (-1, -1),
    (1, -1),
    (-1, 1),
    (1, 1),
];

/// A memory's pixels: a small diamond.
pub const MEMORY_SPRITE: &[(i64, i64)] = &[(0, -1), (-1, 0), (0, 0), (1, 0), (0, 1)];

const DAY_MS: i64 = 86_400_000;
const LABEL_WIDTH: f64 = 112.0;
const LABEL_HEIGHT: f64 = 38.0;
const FIT_SIDE: f64 = 60.0;
const FIT_TOP: f64 = 28.0;
const FIT_BOTTOM: f64 = 40.0;

/// What a star stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StarKind {
    Agent,
    Page,
    Memory,
}

impl StarKind {
    pub fn as_str(self) -> &'static str {
        match self {
            StarKind::Agent => "agent",
            StarKind::Page => "page",
            StarKind::Memory => "memory",
        }
    }
}

/// A star of the sky.
#[derive(Clone, Debug, PartialEq)]
pub struct Star {
    pub id: String,
    pub kind: StarKind,
    pub title: String,
    /// The agent it belongs to (a memory), or that it is.
    pub agent_id: Option<String>,
    /// A page's folder.
    pub folder: Option<String>,
    /// How much it is used: reads or uses.
    pub weight: i64,
}

/// A real link between two stars.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StarLink {
    pub from: String,
    pub to: String,
    /// Used lately: a light passes along it.
    pub recent: bool,
}

/// The stars and the links between them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StarMap {
    pub stars: Vec<Star>,
    pub links: Vec<StarLink>,
}

/// A point of a sky.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// A memory that may become a star.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Memory {
    pub id: String,
    pub text: String,
    pub agent_id: String,
    pub uses: i64,
    pub last_used_at: Option<i64>,
    pub archived: bool,
}

/// An agent that may become a star.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentRef {
    pub id: String,
    pub name: String,
}

/// A page of the wiki graph.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WikiNode {
    pub slug: String,
    pub title: String,
    pub folder: String,
    pub agent_id: Option<String>,
}

/// A `[[link]]` between two pages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WikiEdge {
    pub from: String,
    pub to: String,
}

/// The wiki as a graph.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WikiGraph {
    pub nodes: Vec<WikiNode>,
    pub edges: Vec<WikiEdge>,
}

/// What the agents read of a page this week.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WikiRead {
    pub slug: String,
    pub total: i64,
    pub agent_ids: Vec<String>,
}

/// A title cut to the room a star's name has.
fn short(text: &str, max: usize) -> String {
    let one = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let chars: Vec<char> = one.chars().collect();
    if chars.len() > max {
        let head: String = chars[..max.saturating_sub(1)].iter().collect();
        format!("{}…", head.trim_end())
    } else {
        one
    }
}

/// The agents among the ids as stars (only those in the map), each once, in first-seen order.
fn agent_stars(ids: &[String], agents: &[AgentRef]) -> Vec<Star> {
    let mut seen: Vec<&str> = Vec::new();
    let mut out = Vec::new();
    for id in ids {
        if seen.contains(&id.as_str()) {
            continue;
        }
        seen.push(id);
        if let Some(agent) = agents.iter().find(|agent| &agent.id == id) {
            out.push(Star {
                id: id.clone(),
                kind: StarKind::Agent,
                title: agent.name.clone(),
                agent_id: Some(id.clone()),
                folder: None,
                weight: 0,
            });
        }
    }
    out
}

/// Memory's sky: each agent with what it learned; a link is "this agent knows this", lit when used in the last day.
pub fn memory_map(memories: &[Memory], agents: &[AgentRef], now: i64) -> StarMap {
    let known: BTreeSet<&str> = agents.iter().map(|agent| agent.id.as_str()).collect();
    let mut shown: Vec<&Memory> =
        memories.iter().filter(|memory| !memory.archived && known.contains(memory.agent_id.as_str())).collect();
    shown.sort_by(|left, right| right.uses.cmp(&left.uses));
    shown.truncate(MAP_MEMORIES);
    let agent_ids: Vec<String> = shown.iter().map(|memory| memory.agent_id.clone()).collect();
    let mut stars = agent_stars(&agent_ids, agents);
    stars.extend(shown.iter().map(|memory| Star {
        id: memory.id.clone(),
        kind: StarKind::Memory,
        title: short(&memory.text, 34),
        agent_id: Some(memory.agent_id.clone()),
        folder: None,
        weight: memory.uses,
    }));
    let links = shown
        .iter()
        .map(|memory| StarLink {
            from: memory.agent_id.clone(),
            to: memory.id.clone(),
            recent: memory.last_used_at.is_some_and(|at| now - at < DAY_MS),
        })
        .collect();
    StarMap { stars, links }
}

/// Wiki's sky: the pages and their links, and each agent tied to what it read this week (a light on those).
pub fn wiki_map(graph: &WikiGraph, reads: &[WikiRead], agents: &[AgentRef]) -> StarMap {
    let pages: BTreeSet<&str> = graph.nodes.iter().map(|node| node.slug.as_str()).collect();
    let total: BTreeMap<&str, i64> = reads.iter().map(|read| (read.slug.as_str(), read.total)).collect();
    let read_links: Vec<StarLink> = reads
        .iter()
        .filter(|read| pages.contains(read.slug.as_str()))
        .flat_map(|read| {
            read.agent_ids.iter().map(move |agent_id| StarLink {
                from: agent_id.clone(),
                to: read.slug.clone(),
                recent: true,
            })
        })
        .collect();
    let read_ids: Vec<String> = read_links.iter().map(|link| link.from.clone()).collect();
    let mut stars = agent_stars(&read_ids, agents);
    let here: BTreeSet<&str> = stars.iter().map(|star| star.id.as_str()).collect();
    stars.extend(graph.nodes.iter().map(|node| Star {
        id: node.slug.clone(),
        kind: StarKind::Page,
        title: node.title.clone(),
        agent_id: None,
        folder: Some(node.folder.clone()),
        weight: total.get(node.slug.as_str()).copied().unwrap_or(0),
    }));
    let mut links: Vec<StarLink> = graph
        .edges
        .iter()
        .filter(|edge| pages.contains(edge.from.as_str()) && pages.contains(edge.to.as_str()))
        .map(|edge| StarLink { from: edge.from.clone(), to: edge.to.clone(), recent: false })
        .collect();
    links.extend(read_links.into_iter().filter(|link| here.contains(link.from.as_str())));
    StarMap { stars, links }
}

/// The wiki as the web's graph draws it: only the pages and their links, each star as big as it is linked.
pub fn pages_map(graph: &WikiGraph) -> StarMap {
    let pages: BTreeSet<&str> = graph.nodes.iter().map(|node| node.slug.as_str()).collect();
    let edges: Vec<&WikiEdge> = graph
        .edges
        .iter()
        .filter(|edge| edge.from != edge.to && pages.contains(edge.from.as_str()) && pages.contains(edge.to.as_str()))
        .collect();
    let mut degree: BTreeMap<&str, i64> = BTreeMap::new();
    for edge in &edges {
        *degree.entry(edge.from.as_str()).or_default() += 1;
        *degree.entry(edge.to.as_str()).or_default() += 1;
    }
    StarMap {
        stars: graph
            .nodes
            .iter()
            .map(|node| Star {
                id: node.slug.clone(),
                kind: StarKind::Page,
                title: node.title.clone(),
                agent_id: node.agent_id.clone(),
                folder: Some(node.folder.clone()),
                weight: degree.get(node.slug.as_str()).copied().unwrap_or(0),
            })
            .collect(),
        links: edges
            .iter()
            .map(|edge| StarLink { from: edge.from.clone(), to: edge.to.clone(), recent: false })
            .collect(),
    }
}

/// The most linked star (where a map opens); none on an empty map.
pub fn most_linked(map: &StarMap) -> Option<String> {
    let mut stars = map.stars.clone();
    stars.sort_by(|left, right| right.weight.cmp(&left.weight).then_with(|| left.title.cmp(&right.title)));
    stars.first().map(|star| star.id.clone())
}

/// How many links touch a star.
pub fn link_count(map: &StarMap, id: &str) -> usize {
    map.links.iter().filter(|link| link.from == id || link.to == id).count()
}

/// What a page links to, each once, in the graph's order.
pub fn links_out_of(graph: &WikiGraph, slug: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for edge in &graph.edges {
        if edge.from == slug && edge.to != slug && !out.contains(&edge.to) {
            out.push(edge.to.clone());
        }
    }
    out
}

/// The `count` most linked stars and the links between them: a small sky that stays legible on a big wiki.
pub fn strongest(map: &StarMap, count: usize) -> StarMap {
    if map.stars.len() <= count {
        return map.clone();
    }
    let mut stars = map.stars.clone();
    stars.sort_by(|left, right| right.weight.cmp(&left.weight).then_with(|| left.title.cmp(&right.title)));
    let keep: BTreeSet<String> = stars.into_iter().take(count).map(|star| star.id).collect();
    StarMap {
        stars: map.stars.iter().filter(|star| keep.contains(&star.id)).cloned().collect(),
        links: map.links.iter().filter(|link| keep.contains(&link.from) && keep.contains(&link.to)).cloned().collect(),
    }
}

/// The stars spread over a window of its own shape: no zoom, so every star and name keeps its real size.
pub fn fit_stars(at: &BTreeMap<String, Point>, width: f64, height: f64) -> BTreeMap<String, Point> {
    if at.is_empty() {
        return at.clone();
    }
    let xs: Vec<f64> = at.values().map(|point| point.x).collect();
    let ys: Vec<f64> = at.values().map(|point| point.y).collect();
    let reduce = |values: &[f64], pick: fn(f64, f64) -> f64| values.iter().copied().reduce(pick).unwrap_or(0.0);
    let (x0, x1) = (reduce(&xs, f64::min), reduce(&xs, f64::max));
    let (y0, y1) = (reduce(&ys, f64::min), reduce(&ys, f64::max));
    let room_w = (width - FIT_SIDE * 2.0).max(1.0);
    let room_h = (height - FIT_TOP - FIT_BOTTOM).max(1.0);
    let place = |value: f64, low: f64, high: f64, room: f64, start: f64| {
        if high - low < 1.0 { start + room / 2.0 } else { start + ((value - low) / (high - low)) * room }
    };
    at.iter()
        .map(|(id, point)| {
            (
                id.clone(),
                Point {
                    x: place(point.x, x0, x1, room_w, FIT_SIDE).round(),
                    y: place(point.y, y0, y1, room_h, FIT_TOP).round(),
                },
            )
        })
        .collect()
}

/// A star and what touches it, for the small sky over a page or a memory.
pub fn around_star(map: &StarMap, id: &str) -> StarMap {
    let links: Vec<StarLink> = map.links.iter().filter(|link| link.from == id || link.to == id).cloned().collect();
    let mut near: BTreeSet<&str> = BTreeSet::new();
    near.insert(id);
    for link in &links {
        near.insert(link.from.as_str());
        near.insert(link.to.as_str());
    }
    StarMap { stars: map.stars.iter().filter(|star| near.contains(star.id.as_str())).cloned().collect(), links }
}

/// The side of the square a map is laid out in: enough room per star for a label.
pub fn world_side(stars: usize) -> i64 {
    (96.0 * (stars as f64).sqrt()).max(340.0).round() as i64
}

/// Names that fit without covering each other: the selected, the agents, its neighbors, then the most used.
pub fn named_stars(map: &StarMap, at: &BTreeMap<String, Point>, selected: Option<&str>) -> BTreeSet<String> {
    let near: BTreeSet<&str> = map
        .links
        .iter()
        .filter_map(|link| {
            if Some(link.from.as_str()) == selected {
                Some(link.to.as_str())
            } else if Some(link.to.as_str()) == selected {
                Some(link.from.as_str())
            } else {
                None
            }
        })
        .collect();
    let rank = |star: &Star| {
        if Some(star.id.as_str()) == selected {
            0
        } else if star.kind == StarKind::Agent {
            1
        } else if near.contains(star.id.as_str()) {
            2
        } else {
            3
        }
    };
    let mut order = map.stars.clone();
    order.sort_by(|left, right| rank(left).cmp(&rank(right)).then_with(|| right.weight.cmp(&left.weight)));
    let mut taken: Vec<Point> = Vec::new();
    let mut named = BTreeSet::new();
    for star in order {
        let Some(point) = at.get(&star.id) else {
            continue;
        };
        if taken.iter().any(|other| (other.x - point.x).abs() < LABEL_WIDTH && (other.y - point.y).abs() < LABEL_HEIGHT)
        {
            continue;
        }
        taken.push(*point);
        named.insert(star.id);
    }
    named
}

/// The small squares a line between two stars is drawn with, on a 2-point grid.
pub fn pixels_along(a: Point, b: Point) -> Vec<Point> {
    let steps = ((b.x - a.x).hypot(b.y - a.y) / 4.0).floor() as i64;
    let mut out = Vec::new();
    for index in 1..steps {
        let t = index as f64 / steps as f64;
        out.push(Point {
            x: ((a.x + (b.x - a.x) * t) / 2.0).round() * 2.0,
            y: ((a.y + (b.y - a.y) * t) / 2.0).round() * 2.0,
        });
    }
    out
}

/// The selected star's ring: twelve small squares around it.
pub fn ring_around(at: Point, radius: f64) -> Vec<Point> {
    (0..12)
        .map(|index| {
            let angle = (index as f64 / 12.0) * std::f64::consts::TAU;
            Point { x: (at.x + angle.cos() * radius).round() - 1.0, y: (at.y + angle.sin() * radius).round() - 1.0 }
        })
        .collect()
}

/// The zoom and the world's point at the middle that frame every star in a window (never closer than 1:1).
pub fn frame_stars(at: &BTreeMap<String, Point>, width: f64, height: f64) -> (f64, Point) {
    if at.is_empty() {
        return (1.0, Point::default());
    }
    let xs: Vec<f64> = at.values().map(|point| point.x).collect();
    let ys: Vec<f64> = at.values().map(|point| point.y).collect();
    let reduce = |values: &[f64], pick: fn(f64, f64) -> f64| values.iter().copied().reduce(pick).unwrap_or(0.0);
    let (x0, x1) = (reduce(&xs, f64::min), reduce(&xs, f64::max));
    let (y0, y1) = (reduce(&ys, f64::min), reduce(&ys, f64::max));
    let room = 96.0;
    let zoom = 1.0_f64.min((width - room) / (x1 - x0).max(1.0)).min((height - room) / (y1 - y0).max(1.0));
    (zoom, Point { x: (x0 + x1) / 2.0, y: (y0 + y1) / 2.0 })
}

/// A star's pixels: a page is a four-pointed star, a memory (and an agent) a small diamond.
pub fn sprite_of(kind: StarKind) -> &'static [(i64, i64)] {
    if kind == StarKind::Page { STAR_SPRITE } else { MEMORY_SPRITE }
}

/// A star for the card.
fn star_json(star: &Star) -> Value {
    json!({
        "id": star.id,
        "kind": star.kind.as_str(),
        "title": star.title,
        "agentId": star.agent_id,
        "folder": star.folder,
        "weight": star.weight,
    })
}

/// A star map for the card.
fn map_json(map: &StarMap) -> Value {
    json!({
        "stars": map.stars.iter().map(star_json).collect::<Vec<_>>(),
        "links": map.links.iter().map(|link| json!({ "from": link.from, "to": link.to, "recent": link.recent })).collect::<Vec<_>>(),
    })
}

/// A point for the card.
fn point_json(point: Point) -> Value {
    json!({ "x": point.x, "y": point.y })
}

/// The state the card reads.
pub fn view() -> Value {
    let now = 1_792_287_000_000_i64;
    let agents = vec![
        AgentRef { id: "a1".to_owned(), name: "Ada".to_owned() },
        AgentRef { id: "a2".to_owned(), name: "Bo".to_owned() },
    ];
    let memories = vec![
        Memory {
            id: "m1".to_owned(),
            text: "Prefiere respuestas cortas y ejemplos".to_owned(),
            agent_id: "a1".to_owned(),
            uses: 9,
            last_used_at: Some(now - 3_600_000),
            archived: false,
        },
        Memory {
            id: "m2".to_owned(),
            text: "Trabaja de noche".to_owned(),
            agent_id: "a2".to_owned(),
            uses: 4,
            last_used_at: None,
            archived: false,
        },
        Memory {
            id: "m3".to_owned(),
            text: "Olvidada".to_owned(),
            agent_id: "a1".to_owned(),
            uses: 99,
            last_used_at: Some(now),
            archived: true,
        },
    ];
    let graph = WikiGraph {
        nodes: vec![
            WikiNode {
                slug: "p1".to_owned(),
                title: "Guía".to_owned(),
                folder: "Guía".to_owned(),
                agent_id: Some("a1".to_owned()),
            },
            WikiNode { slug: "p2".to_owned(), title: "Uso".to_owned(), folder: "Guía".to_owned(), agent_id: None },
            WikiNode { slug: "p3".to_owned(), title: "Notas".to_owned(), folder: String::new(), agent_id: None },
        ],
        edges: vec![
            WikiEdge { from: "p1".to_owned(), to: "p2".to_owned() },
            WikiEdge { from: "p2".to_owned(), to: "p1".to_owned() },
            WikiEdge { from: "p1".to_owned(), to: "p1".to_owned() },
            WikiEdge { from: "p2".to_owned(), to: "p3".to_owned() },
        ],
    };
    let reads = vec![
        WikiRead { slug: "p1".to_owned(), total: 7, agent_ids: vec!["a1".to_owned()] },
        WikiRead { slug: "gone".to_owned(), total: 3, agent_ids: vec!["a2".to_owned()] },
    ];
    let memory = memory_map(&memories, &agents, now);
    let wiki = wiki_map(&graph, &reads, &agents);
    let pages = pages_map(&graph);
    let points = BTreeMap::from([
        ("p1".to_owned(), Point { x: 0.0, y: 0.0 }),
        ("p2".to_owned(), Point { x: 300.0, y: 0.0 }),
        ("p3".to_owned(), Point { x: 380.0, y: 0.0 }),
    ]);
    let fitted = fit_stars(
        &BTreeMap::from([("a".to_owned(), Point { x: 0.0, y: 0.0 }), ("b".to_owned(), Point { x: 10.0, y: 20.0 })]),
        300.0,
        200.0,
    );
    let (zoom, center) = frame_stars(&points, 400.0, 300.0);
    json!({
        "headline": format!("{} stars · {} links", pages.stars.len(), pages.links.len()),
        "tone": "accent",
        "icon": "sparkles",
        "memory": map_json(&memory),
        "wiki": map_json(&wiki),
        "pages": map_json(&pages),
        "mostLinked": most_linked(&pages),
        "links": {
            "p2": link_count(&pages, "p2"),
            "m1": link_count(&memory, "m1"),
        },
        "outOf": links_out_of(&graph, "p2"),
        "strongest": {
            "stars": strongest(&pages, 2).stars.len(),
            "links": strongest(&pages, 2).links.len(),
        },
        "fit": fitted.iter().map(|(id, point)| json!({ "id": id, "x": point.x, "y": point.y })).collect::<Vec<_>>(),
        "around": {
            "stars": around_star(&wiki, "p1").stars.len(),
            "links": around_star(&wiki, "p1").links.len(),
        },
        "named": named_stars(&pages, &points, Some("p2")),
        "world": { "one": world_side(1), "hundred": world_side(100) },
        "pixels": pixels_along(Point { x: 0.0, y: 0.0 }, Point { x: 10.0, y: 0.0 }).iter().map(|point| point_json(*point)).collect::<Vec<_>>(),
        "ring": ring_around(Point { x: 0.0, y: 0.0 }, 10.0).iter().map(|point| point_json(*point)).collect::<Vec<_>>(),
        "frame": { "zoom": zoom, "center": point_json(center) },
        "sprites": {
            "star": STAR_SPRITE.len(),
            "memory": MEMORY_SPRITE.len(),
            "agent": sprite_of(StarKind::Agent).len(),
        },
        "line": format!("{} memories · {} pages", memory.stars.len(), wiki.stars.len()),
        "summary": [
            { "key": "memory", "value": memory.stars.len().to_string() },
            { "key": "wiki", "value": wiki.stars.len().to_string() },
            { "key": "links", "value": pages.links.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn agents() -> Vec<AgentRef> {
        vec![
            AgentRef { id: "a1".to_owned(), name: "Ada".to_owned() },
            AgentRef { id: "a2".to_owned(), name: "Bo".to_owned() },
        ]
    }

    fn memory(id: &str, agent: &str, uses: i64, last_used_at: Option<i64>, archived: bool) -> Memory {
        Memory {
            id: id.to_owned(),
            text: format!("Memoria {id}"),
            agent_id: agent.to_owned(),
            uses,
            last_used_at,
            archived,
        }
    }

    fn graph() -> WikiGraph {
        WikiGraph {
            nodes: vec![
                WikiNode {
                    slug: "p1".to_owned(),
                    title: "Guía".to_owned(),
                    folder: "Guía".to_owned(),
                    agent_id: Some("a1".to_owned()),
                },
                WikiNode { slug: "p2".to_owned(), title: "Uso".to_owned(), folder: "Guía".to_owned(), agent_id: None },
                WikiNode { slug: "p3".to_owned(), title: "Notas".to_owned(), folder: String::new(), agent_id: None },
            ],
            edges: vec![
                WikiEdge { from: "p1".to_owned(), to: "p2".to_owned() },
                WikiEdge { from: "p2".to_owned(), to: "p1".to_owned() },
                WikiEdge { from: "p1".to_owned(), to: "p1".to_owned() },
                WikiEdge { from: "p2".to_owned(), to: "p3".to_owned() },
            ],
        }
    }

    #[test]
    fn the_memory_sky() {
        let now = 1_000 * DAY_MS;
        let memories = vec![
            memory("m1", "a1", 9, Some(now - 3_600_000), false),
            memory("m2", "a2", 4, Some(now - 2 * DAY_MS), false),
            memory("m3", "gone", 7, None, false),
            memory("m4", "a1", 99, Some(now), true),
        ];
        let map = memory_map(&memories, &agents(), now);
        // two agents and two memories (the archived and the deleted agent's left out)
        assert_eq!(map.stars.len(), 4);
        assert_eq!(map.stars[0].kind, StarKind::Agent);
        assert_eq!(map.stars[0].title, "Ada");
        assert_eq!(map.stars[2].title, "Memoria m1");
        // used in the last day lights the link; two days back does not
        assert_eq!(map.links.len(), 2);
        assert!(map.links[0].recent);
        assert!(!map.links[1].recent);
        // titles are cut to the room of a name
        let long = memory_map(&[memory("m5", "a1", 1, None, false)], &agents(), now);
        let text = "una memoria bastante larga que no cabe en el nombre";
        let mut wide = long;
        wide.stars[1].title = short(text, 20);
        assert_eq!(wide.stars[1].title.chars().count(), 20);
        assert!(wide.stars[1].title.ends_with('…'));
        // nothing at all
        assert!(memory_map(&[], &[], now).stars.is_empty());
    }

    #[test]
    fn the_wiki_skies() {
        let reads = vec![
            WikiRead { slug: "p1".to_owned(), total: 7, agent_ids: vec!["a1".to_owned()] },
            WikiRead { slug: "gone".to_owned(), total: 3, agent_ids: vec!["a2".to_owned()] },
        ];
        let map = wiki_map(&graph(), &reads, &agents());
        // the agent that read, then the three pages
        assert_eq!(map.stars.len(), 4);
        assert_eq!(map.stars[0].id, "a1");
        assert_eq!(map.stars[1].weight, 7);
        // page links (the self one kept here), then the read link
        assert_eq!(map.links.len(), 5);
        assert!(map.links.iter().any(|link| link.from == "a1" && link.to == "p1" && link.recent));
        assert!(map.links.iter().all(|link| link.from != "gone"));
        // the web's map: pages only, weighed by their links
        let pages = pages_map(&graph());
        assert_eq!(pages.stars.len(), 3);
        assert_eq!(pages.links.len(), 3);
        assert_eq!(most_linked(&pages).as_deref(), Some("p2"));
        assert_eq!(link_count(&pages, "p2"), 3);
        assert_eq!(link_count(&pages, "p3"), 1);
        assert_eq!(links_out_of(&graph(), "p2"), ["p1", "p3"]);
        assert!(links_out_of(&graph(), "p3").is_empty());
        // a small sky keeps the strongest stars and the links between them
        let small = strongest(&pages, 2);
        assert_eq!(small.stars.len(), 2);
        assert_eq!(small.links.len(), 2);
        assert_eq!(strongest(&pages, 9), pages);
    }

    #[test]
    fn the_laying_out() {
        // stretched to the window's shape, names keeping their size
        let at =
            BTreeMap::from([("a".to_owned(), Point { x: 0.0, y: 0.0 }), ("b".to_owned(), Point { x: 10.0, y: 20.0 })]);
        let fitted = fit_stars(&at, 300.0, 200.0);
        assert_eq!(fitted["a"], Point { x: 60.0, y: 28.0 });
        assert_eq!(fitted["b"], Point { x: 240.0, y: 160.0 });
        // an empty sky stays empty
        assert!(fit_stars(&BTreeMap::new(), 100.0, 100.0).is_empty());
        // a square with room per star
        assert_eq!(world_side(1), 340);
        assert_eq!(world_side(100), 960);
        // the selected star and its neighbors, names that would cover giving way
        let pages = pages_map(&graph());
        let points = BTreeMap::from([
            ("p1".to_owned(), Point { x: 0.0, y: 0.0 }),
            ("p2".to_owned(), Point { x: 300.0, y: 0.0 }),
            ("p3".to_owned(), Point { x: 380.0, y: 0.0 }),
        ]);
        let named = named_stars(&pages, &points, Some("p2"));
        assert!(named.contains("p2"));
        assert!(named.contains("p1"));
        assert!(!named.contains("p3"));
        // what touches a star, and nothing else
        let around = around_star(&pages, "p2");
        assert_eq!(around.stars.len(), 3);
        assert_eq!(around.links.len(), 3);
        // small squares on a 2-point grid
        assert_eq!(pixels_along(Point { x: 0.0, y: 0.0 }, Point { x: 10.0, y: 0.0 }), [Point { x: 6.0, y: 0.0 }]);
        assert!(pixels_along(Point::default(), Point { x: 2.0, y: 0.0 }).is_empty());
        // the ring: twelve squares around
        let ring = ring_around(Point::default(), 10.0);
        assert_eq!(ring.len(), 12);
        assert_eq!(ring[0], Point { x: 9.0, y: -1.0 });
        // the frame never comes closer than 1:1
        let (zoom, center) = frame_stars(&points, 600.0, 300.0);
        assert_eq!(zoom, 1.0);
        assert_eq!(center, Point { x: 190.0, y: 0.0 });
        let (small_zoom, _) = frame_stars(&points, 200.0, 300.0);
        assert!(small_zoom < 1.0);
        assert_eq!(frame_stars(&BTreeMap::new(), 10.0, 10.0), (1.0, Point::default()));
    }

    #[test]
    fn the_sprites() {
        assert_eq!(STAR_SPRITE.len(), 17);
        assert_eq!(MEMORY_SPRITE.len(), 5);
        assert_eq!(sprite_of(StarKind::Page).len(), 17);
        assert_eq!(sprite_of(StarKind::Memory).len(), 5);
        assert_eq!(sprite_of(StarKind::Agent).len(), 5);
        assert_eq!(StarKind::Memory.as_str(), "memory");
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["memory"]["stars"].as_array().unwrap().len(), 4);
        assert_eq!(state["memory"]["links"].as_array().unwrap().len(), 2);
        assert_eq!(state["wiki"]["stars"].as_array().unwrap().len(), 4);
        assert_eq!(state["pages"]["links"].as_array().unwrap().len(), 3);
        assert_eq!(state["mostLinked"], "p2");
        assert_eq!(state["links"]["p2"], 3);
        assert_eq!(state["outOf"], json!(["p1", "p3"]));
        assert_eq!(state["strongest"]["stars"], 2);
        assert_eq!(state["fit"][0]["id"], "a");
        assert_eq!(state["around"]["links"], 4);
        assert_eq!(state["named"], json!(["p1", "p2"]));
        assert_eq!(state["world"]["hundred"], 960);
        assert_eq!(state["pixels"].as_array().unwrap().len(), 1);
        assert_eq!(state["ring"].as_array().unwrap().len(), 12);
        assert_eq!(state["sprites"]["star"], 17);
        assert_eq!(state["summary"][0]["key"], "memory");
    }
}
