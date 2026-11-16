//! Codync's own design systems: the brand contract a bot follows when it makes anything visual.
//!
//! Every system is original to Codync. A package in the style of OpenDesign's `DESIGN.md`
//! (a folder with tokens and rules) can become one later; the ids here are the ones a bot
//! stores (`BotConfig::design_system`).

use super::tokens::Tokens;
use serde::Serialize;

/// The colors a client shows in the picker.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Swatch {
    pub background: &'static str,
    pub surface: &'static str,
    pub text: &'static str,
    pub accent: &'static str,
}

/// One design system: what it is called, how it looks in a picker, and what the agent is told.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct System {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub swatch: Swatch,
    /// What `tokens.css` carries for this system (`design::tokens`); never sent to clients.
    #[serde(skip)]
    pub tokens: Tokens,
    /// The compact brief added to a bot's profile; never sent to clients.
    #[serde(skip)]
    pub(crate) brief: &'static str,
}

/// The systems this host ships. Adding one is additive: an id a bot stored keeps working.
pub const SYSTEMS: &[System] = &[
    System {
        id: "neutral",
        name: "Neutral Modern",
        description: "Black and white, system type, quiet gray surfaces. The default for product work.",
        swatch: Swatch { background: "#ffffff", surface: "#f4f4f4", text: "#141414", accent: "#000000" },
        tokens: Tokens {
            scheme: "light",
            colors: &[
                ("color-background", "#ffffff"),
                ("color-surface", "#f4f4f4"),
                ("color-text", "#141414"),
                ("color-text-secondary", "#6b6b6b"),
                ("color-border", "#e6e6e6"),
                ("color-accent", "#000000"),
                ("color-on-accent", "#ffffff"),
            ],
            type_scale: &[
                ("font-heading", r#"ui-sans-serif, -apple-system, "Segoe UI", Roboto, Helvetica, Arial"#),
                ("font-body", r#"ui-sans-serif, -apple-system, "Segoe UI", Roboto, Helvetica, Arial"#),
                ("text-body-size", "15px"),
                ("text-body-leading", "1.55"),
                ("weight-heading", "600"),
                ("tracking-heading", "-0.02em"),
            ],
            shape: &[
                ("radius-sm", "6px"),
                ("radius-md", "10px"),
                ("radius-lg", "12px"),
                ("radius-xl", "16px"),
                ("radius-2xl", "22px"),
                ("shadow-sm", "0 2px 20px rgba(0,0,0,.06)"),
                ("shadow-lg", "0 8px 40px rgba(0,0,0,.25)"),
            ],
            layout: &[
                ("space-base", "8px"),
                ("space-inset", "16px"),
                ("space-section", "28px"),
                ("content-max", "1180px"),
            ],
        },
        brief: "Design system: Neutral Modern (neutral). Follow it for anything visual you make (HTML artifacts, slides, emails, image briefs) unless the user's own brand says otherwise.\n\
Palette: background #ffffff; surface #f4f4f4; text #141414; secondary #6b6b6b; border #e6e6e6; accent #000000; on accent #ffffff. Dark mode inverts ground and text and keeps the accent monochrome.\n\
Type: system UI (ui-sans-serif, -apple-system, \"Segoe UI\", Roboto, Helvetica, Arial); body 15px/1.55; headings 600 weight, letter-spacing -0.02em; never a display serif.\n\
Shape: radii 6, 10, 12, 16, 22px; one shadow scale from 0 2px 20px rgba(0,0,0,.06) to 0 8px 40px rgba(0,0,0,.25); a filled surface carries no border.\n\
Layout: 8px spacing base, 16px insets, 28px between sections, content no wider than 1180px.\n\
Rules: one accent only; color comes from content, not chrome; no gradients, glass or glow unless asked; label every control with text; keep body text at 4.5:1 contrast or better; motion only to show cause and effect, and respect prefers-reduced-motion.",
    },
    System {
        id: "editorial",
        name: "Warm Editorial",
        description: "Warm paper, a display serif for headings and generous margins. For reports and stories.",
        swatch: Swatch { background: "#faf7f2", surface: "#f1ece3", text: "#1d1a16", accent: "#8a3b2a" },
        tokens: Tokens {
            scheme: "light",
            colors: &[
                ("color-background", "#faf7f2"),
                ("color-surface", "#f1ece3"),
                ("color-text", "#1d1a16"),
                ("color-text-secondary", "#6b6257"),
                ("color-border", "#e2d9cc"),
                ("color-accent", "#8a3b2a"),
                ("color-on-accent", "#ffffff"),
            ],
            type_scale: &[
                ("font-heading", r#""Iowan Old Style", "Palatino Linotype", Georgia, serif"#),
                ("font-body", r#"ui-sans-serif, -apple-system, "Segoe UI", Roboto, Helvetica, Arial"#),
                ("text-body-size", "17px"),
                ("text-body-leading", "1.6"),
                ("weight-heading", "600"),
                ("tracking-heading", "-0.01em"),
            ],
            shape: &[("radius-sm", "2px"), ("radius-md", "4px"), ("radius-lg", "6px")],
            layout: &[("space-inset", "32px")],
        },
        brief: "Design system: Warm Editorial (editorial). Follow it for anything visual you make (HTML artifacts, slides, emails, image briefs) unless the user's own brand says otherwise.\n\
Palette: background #faf7f2; surface #f1ece3; text #1d1a16; secondary #6b6257; border #e2d9cc; accent #8a3b2a; on accent #ffffff.\n\
Type: display serif (\"Iowan Old Style\", \"Palatino Linotype\", Georgia, serif) for headings only; body system UI 17px/1.6; headings 500-600, tracking -0.01em.\n\
Shape: radii 2, 4, 6px; hairlines instead of fills; at most one soft card shadow.\n\
Layout: margins of 32px or more, measure 62-72 characters, asymmetric grid and generous white space.\n\
Rules: serif never on UI labels or buttons; one warm accent; full-bleed photography; never pure black; rules and captions carry structure instead of boxes.",
    },
    System {
        id: "terminal",
        name: "Terminal",
        description: "Monospace, dark, dense and aligned. For dashboards, logs and technical readouts.",
        swatch: Swatch { background: "#0b0b0b", surface: "#141414", text: "#e8e8e8", accent: "#7ee787" },
        tokens: Tokens {
            scheme: "dark",
            colors: &[
                ("color-background", "#0b0b0b"),
                ("color-surface", "#141414"),
                ("color-text", "#e8e8e8"),
                ("color-text-secondary", "#9a9a9a"),
                ("color-border", "#2a2a2a"),
                ("color-accent", "#7ee787"),
                ("color-warning", "#f0b23c"),
                ("color-danger", "#ff6b6b"),
            ],
            type_scale: &[
                ("font-heading", r#"ui-monospace, "SF Mono", "Cascadia Code", Consolas, monospace"#),
                ("font-body", r#"ui-monospace, "SF Mono", "Cascadia Code", Consolas, monospace"#),
                ("text-body-size", "13px"),
                ("text-body-leading", "1.5"),
                ("tracking-heading", ".06em"),
            ],
            shape: &[("radius-sm", "4px"), ("border-width", "1px")],
            layout: &[("space-base", "4px"), ("space-inset", "12px"), ("content-max", "1280px")],
        },
        brief: "Design system: Terminal (terminal). Follow it for anything visual you make (HTML artifacts, slides, emails, image briefs) unless the user's own brand says otherwise.\n\
Palette: background #0b0b0b; surface #141414; text #e8e8e8; secondary #9a9a9a; border #2a2a2a; accent #7ee787; warning #f0b23c; danger #ff6b6b.\n\
Type: ui-monospace (\"SF Mono\", \"Cascadia Code\", Consolas, monospace) everywhere, 13px/1.5; headings uppercase with letter-spacing .06em.\n\
Shape: radius 4px; 1px borders; no shadows or gradients.\n\
Layout: 4px base, dense rows 28-32px, 12px insets, full width up to 1280px.\n\
Rules: monospace for every label and number; color only for status (green ok, amber waiting, red error); no images unless asked; prefer aligned columns and short labels over decoration.",
    },
    System {
        id: "bold",
        name: "Bold Display",
        description: "Huge type, hard edges and one saturated accent. For launches, pitches and covers.",
        swatch: Swatch { background: "#ffffff", surface: "#111111", text: "#0a0a0a", accent: "#ff4d00" },
        tokens: Tokens {
            scheme: "light",
            colors: &[
                ("color-background", "#ffffff"),
                ("color-surface", "#111111"),
                ("color-text", "#0a0a0a"),
                ("color-on-surface", "#ffffff"),
                ("color-accent", "#ff4d00"),
                ("color-on-accent", "#ffffff"),
            ],
            type_scale: &[
                ("font-heading", r#""Inter Tight", "Helvetica Neue", Arial, sans-serif"#),
                ("font-body", r#"ui-sans-serif, -apple-system, "Segoe UI", Roboto, Helvetica, Arial"#),
                ("text-body-size", "16px"),
                ("text-body-leading", "1.5"),
                ("weight-heading", "800"),
                ("tracking-heading", "-0.04em"),
                ("text-display-size", "clamp(32px, 6vw, 96px)"),
            ],
            shape: &[("radius-sm", "0"), ("radius-md", "8px")],
            layout: &[("columns", "12"), ("space-section", "96px")],
        },
        brief: "Design system: Bold Display (bold). Follow it for anything visual you make (HTML artifacts, slides, emails, image briefs) unless the user's own brand says otherwise.\n\
Palette: background #ffffff; surface #111111; text #0a0a0a; on surface #ffffff; accent #ff4d00; on accent #ffffff.\n\
Type: display sans (\"Inter Tight\", \"Helvetica Neue\", Arial, sans-serif) at 700-800, sizes clamp(32px, 6vw, 96px), tracking -0.04em; body 16px/1.5 at 400.\n\
Shape: radii 0-8px; hard edges; one heavy shadow or none.\n\
Layout: 12 columns, 96px section spacing, full-bleed blocks; text over an image only with a solid scrim.\n\
Rules: one saturated accent; type is the image, so no stock photos to fill space; at most two weights; never center running body text.",
    },
    System {
        id: "product",
        name: "Soft Product",
        description: "Tinted surfaces, soft shadows and a blue action color. For dashboards and settings.",
        swatch: Swatch { background: "#ffffff", surface: "#f6f8fb", text: "#0f172a", accent: "#2563eb" },
        tokens: Tokens {
            scheme: "light",
            colors: &[
                ("color-background", "#ffffff"),
                ("color-surface", "#f6f8fb"),
                ("color-text", "#0f172a"),
                ("color-text-secondary", "#5b6474"),
                ("color-border", "#e3e8ef"),
                ("color-accent", "#2563eb"),
                ("color-on-accent", "#ffffff"),
            ],
            type_scale: &[
                ("font-heading", r#"Inter, ui-sans-serif, -apple-system, "Segoe UI", Roboto, sans-serif"#),
                ("font-body", r#"Inter, ui-sans-serif, -apple-system, "Segoe UI", Roboto, sans-serif"#),
                ("text-body-size", "15px"),
                ("text-body-leading", "1.55"),
                ("weight-heading", "600"),
                ("tracking-heading", "-0.02em"),
            ],
            shape: &[
                ("radius-md", "8px"),
                ("radius-lg", "12px"),
                ("radius-xl", "16px"),
                ("shadow-sm", "0 1px 2px rgba(16,24,40,.06)"),
                ("shadow-lg", "0 8px 24px rgba(16,24,40,.08)"),
            ],
            layout: &[
                ("space-base", "4px"),
                ("columns", "8"),
                ("space-inset", "24px"),
                ("content-max", "1200px"),
            ],
        },
        brief: "Design system: Soft Product (product). Follow it for anything visual you make (HTML artifacts, slides, emails, image briefs) unless the user's own brand says otherwise.\n\
Palette: background #ffffff; surface #f6f8fb; text #0f172a; secondary #5b6474; border #e3e8ef; accent #2563eb; on accent #ffffff.\n\
Type: Inter or system UI, body 15px/1.55, headings 600 tracking -0.02em; tabular numbers for data.\n\
Shape: radii 8, 12, 16px; soft shadows 0 1px 2px rgba(16,24,40,.06) and 0 8px 24px rgba(16,24,40,.08); tinted surfaces instead of borders.\n\
Layout: 4px base, 8-column grid for panels, 24px card padding, max width 1200px.\n\
Rules: blue only for actions and links, never decoration; every number gets a unit and a label; empty states say what to do next; tables stay readable at 12px minimum.",
    },
];

/// The system with `id`, if this host has it.
pub fn get(id: &str) -> Option<&'static System> {
    SYSTEMS.iter().find(|s| s.id == id)
}

/// Whether `id` names one of this host's systems.
pub fn is_known(id: &str) -> bool {
    get(id).is_some()
}
