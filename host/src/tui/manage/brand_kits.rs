//! The brand kits this computer keeps (`brandKits`), read-only: logos, fonts, colors and rules in
//! one place, and the bots that follow each kit. The desktop edits a kit and applies it to bots.

use crossterm::event::{KeyCode, KeyEvent};
use serde_json::{Value, json};

use super::super::app::{App, Overlay};
use super::Reply;

pub struct BrandKits {
    /// The host's `kits`; `None` while it loads.
    pub kits: Option<Vec<Value>>,
    pub error: Option<String>,
    pub scroll: usize,
}

impl BrandKits {
    /// The whole page as label/detail rows; a row without a detail is a heading.
    pub fn rows(&self) -> Vec<(String, String)> {
        let Some(kits) = &self.kits else { return Vec::new() };
        let mut rows = Vec::new();
        if kits.is_empty() {
            rows.push(("No brand kit yet".into(), "Make one in Settings → Brand kits on the desktop".into()));
            return rows;
        }
        for kit in kits {
            let name = kit["name"].as_str().filter(|name| !name.is_empty()).unwrap_or("Brand kit");
            rows.push((name.to_owned(), String::new()));
            let color = |key: &str| kit["swatch"][key].as_str().unwrap_or_default();
            rows.push((
                "Palette".into(),
                format!("{} · {} · {} · {}", color("background"), color("surface"), color("text"), color("accent")),
            ));
            rows.push(("Base".into(), kit["base"].as_str().unwrap_or("neutral").into()));
            rows.push(("Followed by".into(), bots_line(&kit["bots"])));
            let logos: Vec<String> = kit["logos"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|logo| {
                    let url = logo["url"].as_str()?;
                    Some(format!("{} {}", logo["kind"].as_str().unwrap_or("logo"), url))
                })
                .collect();
            rows.push(("Logos".into(), if logos.is_empty() { "None listed".into() } else { logos.join("; ") }));
            let fonts: Vec<String> = kit["fonts"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|font| {
                    let family = font["family"].as_str()?;
                    let role = font["role"].as_str().unwrap_or("body");
                    Some(match font["available"].as_bool() {
                        Some(true) => format!("{family} ({role}, installed)"),
                        Some(false) => format!(
                            "{family} ({role}, not installed; use {})",
                            font["fallback"].as_str().unwrap_or("a fallback")
                        ),
                        None => format!("{family} ({role})"),
                    })
                })
                .collect();
            rows.push(("Fonts".into(), if fonts.is_empty() { "None listed".into() } else { fonts.join("; ") }));
            let rules: Vec<&str> = kit["rules"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
            if rules.is_empty() {
                rows.push(("Rules".into(), "Its base system's rules apply".into()));
            } else {
                rows.push(("Rules".into(), String::new()));
                for rule in rules {
                    rows.push((format!("  {rule}"), String::new()));
                }
            }
        }
        rows.push(("Editing".into(), "Settings → Brand kits on the desktop".into()));
        rows
    }
}

fn bots_line(bots: &Value) -> String {
    let names: Vec<&str> = bots.as_array().into_iter().flatten().filter_map(|bot| bot["name"].as_str()).collect();
    if names.is_empty() { "No bot follows it yet".into() } else { names.join(", ") }
}

impl App {
    /// Opens the brand kits; an older host answers an unknown method and the page says so.
    pub fn open_brand_kits(&mut self) {
        self.sheet("brandKits", json!({}), Reply::BrandKits);
        self.overlays.push(Overlay::BrandKits(BrandKits { kits: None, error: None, scroll: 0 }));
    }

    pub(in crate::tui) fn brand_kits_key(&mut self, mut b: BrandKits, k: KeyEvent) -> Option<Overlay> {
        let n = b.rows().len();
        match k.code {
            KeyCode::Esc | KeyCode::Char('q') => return None,
            KeyCode::Down | KeyCode::Char('j') => b.scroll = (b.scroll + 1).min(n.saturating_sub(1)),
            KeyCode::Up | KeyCode::Char('k') => b.scroll = b.scroll.saturating_sub(1),
            KeyCode::PageDown => b.scroll = (b.scroll + 10).min(n.saturating_sub(1)),
            KeyCode::PageUp => b.scroll = b.scroll.saturating_sub(10),
            KeyCode::Char('r') => {
                self.sheet("brandKits", json!({}), Reply::BrandKits);
                b.kits = None;
                b.error = None;
            }
            _ => {}
        }
        Some(Overlay::BrandKits(b))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_brand_kit_page_names_its_palette_followers_fonts_logos_and_rules() {
        let page = BrandKits {
            kits: Some(vec![json!({
                "id": "kit-acme-1a2b", "name": "Acme", "base": "neutral",
                "swatch": {"background": "#ffffff", "surface": "#f4f4f4", "text": "#141414", "accent": "#ff4d00"},
                "bots": [{"id": "b1", "name": "Mika"}],
                "logoCount": 1,
                "logos": [{"kind": "icon", "url": "https://acme.example/favicon.ico"}],
                "fonts": [{"family": "Inter", "role": "heading", "available": true, "fallback": "Inter"}],
                "rules": ["Use the accent for actions only."],
            })]),
            error: None,
            scroll: 0,
        };
        let rows = page.rows();
        assert!(rows.iter().any(|(label, _)| label == "Acme"));
        assert!(rows.iter().any(|(label, detail)| label == "Palette" && detail.contains("#ff4d00")));
        assert!(rows.iter().any(|(label, detail)| label == "Followed by" && detail == "Mika"));
        assert!(rows.iter().any(|(label, detail)| label == "Fonts" && detail.contains("installed")));
        assert!(rows.iter().any(|(label, detail)| label == "Logos" && detail.contains("favicon.ico")));
        assert!(rows.iter().any(|(label, _)| label == "  Use the accent for actions only."));
        assert!(rows.iter().any(|(label, detail)| label == "Editing" && detail.contains("desktop")));
    }

    #[test]
    fn an_empty_page_says_where_to_make_a_kit() {
        let page = BrandKits { kits: Some(vec![]), error: None, scroll: 0 };
        let rows = page.rows();
        assert!(rows.iter().any(|(label, detail)| label == "No brand kit yet" && detail.contains("desktop")));
    }
}
