//! Five named directions a bot can offer when the user wants a look, each mapped to the
//! built-in system that comes closest (`designDirections`, the `set_design_direction` tool).
//!
//! A direction is a conversation aid, not another system: choosing one saves the built-in
//! system, so `BotConfig::design_system` keeps naming a catalog entry and older clients see
//! the same picker they always did.

use serde::Serialize;

/// One direction: how it is described in a picker and the built-in system it stands for.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Direction {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    /// One line the agent follows while the look is being chosen.
    pub brief: &'static str,
    /// The built-in design system this direction saves.
    #[serde(skip)]
    pub system: &'static str,
}

pub const DIRECTIONS: &[Direction] = &[
    Direction {
        id: "editorial",
        name: "Editorial",
        description: "Warm paper, a display serif for headings and generous margins.",
        brief: "An editorial look: one display serif for headings, a measured column, warm paper and rules instead of boxes.",
        system: "editorial",
    },
    Direction {
        id: "swiss",
        name: "Swiss",
        description: "Strict grid, system sans, black on white, color only when it carries meaning.",
        brief: "A Swiss look: a visible grid, one system sans in two weights, black on white, aligned left and nothing decorative.",
        system: "neutral",
    },
    Direction {
        id: "warm",
        name: "Warm",
        description: "Tinted surfaces, soft shadows and a friendly, rounded tone.",
        brief: "A warm product look: tinted surfaces, soft shadows, rounded corners and plain, friendly labels.",
        system: "product",
    },
    Direction {
        id: "terminal",
        name: "Terminal",
        description: "Monospace, dark, dense and aligned, like a log or a readout.",
        brief: "A terminal look: monospace everywhere, a dark ground, dense aligned rows and color only for status.",
        system: "terminal",
    },
    Direction {
        id: "bold",
        name: "Bold",
        description: "Huge type, hard edges and one saturated accent.",
        brief: "A bold look: type at poster scale, hard edges, one saturated accent and no decoration to fill space.",
        system: "bold",
    },
];

/// The direction `id` names (its id or its name, case-insensitively).
pub fn get(id: &str) -> Option<&'static Direction> {
    let id = id.trim();
    DIRECTIONS.iter().find(|d| d.id.eq_ignore_ascii_case(id) || d.name.eq_ignore_ascii_case(id))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::design::is_known;

    #[test]
    fn every_direction_names_a_built_in_system() {
        assert_eq!(DIRECTIONS.len(), 5);
        for direction in DIRECTIONS {
            assert!(is_known(direction.system), "{} → {}", direction.id, direction.system);
            assert_eq!(get(direction.name).map(|d| d.id), Some(direction.id));
        }
        assert_eq!(get("  BOLD ").map(|d| d.id), Some("bold"));
        assert!(get("nope").is_none());
    }

    #[test]
    fn directions_are_only_offered_to_clients_without_their_system_id() {
        let shown = serde_json::to_value(DIRECTIONS).expect("json");
        let first = &shown[0];
        assert!(first.get("brief").is_some());
        assert!(first.get("system").is_none());
    }
}
