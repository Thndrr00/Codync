//! A plugin's details sheet: its manifest, capabilities and the owner's verdict. Nothing a plugin
//! carries is used until it is approved here (`docs/features/plugins.md`).

use std::cell::Cell;

use crossterm::event::{KeyCode, KeyEvent};
use serde_json::{Value, json};

use super::super::app::{App, Overlay};
use super::{Reply, ctrl, plugin_install_fields, plugin_scaffold_fields, s};

pub struct PluginSheet {
    /// One entry of `plugins`, as the host lists it.
    pub plugin: Value,
    /// Lines down from the top.
    pub scroll: usize,
    /// Set by the last draw, for clamping the scroll and paging.
    pub max_scroll: Cell<usize>,
    pub page: Cell<usize>,
}

impl App {
    /// Opens the manifest of a plugin (`Row::Plugin`).
    pub(in crate::tui) fn open_plugin(&mut self, v: &Value) {
        self.overlays.push(Overlay::Plugin(PluginSheet {
            plugin: v.clone(),
            scroll: 0,
            max_scroll: Cell::default(),
            page: Cell::default(),
        }));
    }

    /// Whether the plugin's files are there and usable, which `a` needs.
    pub(in crate::tui) fn plugin_approvable(p: &PluginSheet) -> bool {
        p.plugin["installed"] == true && p.plugin["revoked"] != true && p.plugin["approved"] != true
    }

    pub(in crate::tui) fn plugin_key(&mut self, mut p: PluginSheet, k: KeyEvent) -> Option<Overlay> {
        let max = p.max_scroll.get();
        let half = (p.page.get() / 2).max(1);
        let id = s(&p.plugin, "id");
        let version = s(&p.plugin, "version");
        match k.code {
            KeyCode::Esc | KeyCode::Char('q') => return None,
            KeyCode::Char('a') if Self::plugin_approvable(&p) => {
                self.flash("Approving the plugin…");
                self.sheet("approvePlugin", json!({"id": id, "version": version}), Reply::Plugins);
            }
            KeyCode::Char('x') if p.plugin["approved"] == true && p.plugin["revoked"] != true => {
                self.flash("Revoking the plugin…");
                self.sheet("revokePlugin", json!({"id": id, "version": version}), Reply::Plugins);
            }
            KeyCode::Char('i') => {
                self.overlays.push(Overlay::Plugin(p));
                self.overlays.push(Overlay::Fields(Box::new(plugin_install_fields())));
                return None;
            }
            KeyCode::Char('n') => {
                self.overlays.push(Overlay::Plugin(p));
                self.overlays.push(Overlay::Fields(Box::new(plugin_scaffold_fields())));
                return None;
            }
            KeyCode::Down | KeyCode::Char('j') => p.scroll = (p.scroll + 1).min(max),
            KeyCode::Up | KeyCode::Char('k') => p.scroll = p.scroll.saturating_sub(1),
            KeyCode::PageDown => p.scroll = (p.scroll + half).min(max),
            KeyCode::PageUp => p.scroll = p.scroll.saturating_sub(half),
            KeyCode::Char('d') if ctrl(k) => p.scroll = (p.scroll + half).min(max),
            KeyCode::Char('u') if ctrl(k) => p.scroll = p.scroll.saturating_sub(half),
            _ => {}
        }
        Some(Overlay::Plugin(p))
    }

    /// The registry came back: the open sheet shows the same plugin's new state.
    pub(in crate::tui) fn plugins_loaded(&mut self, items: &[Value]) {
        if let Some(Overlay::Market(m)) = self.overlays.iter_mut().rev().find(|o| matches!(o, Overlay::Market(_))) {
            m.plugins = Some(items.to_vec());
        }
        for o in &mut self.overlays {
            let Overlay::Plugin(p) = o else { continue };
            let id = p.plugin["id"].as_str().unwrap_or_default();
            let version = p.plugin["version"].as_str().unwrap_or_default();
            let next = items.iter().find(|v| v["id"] == id && v["version"] == version).map(|v| (*v).clone());
            if let Some(next) = next {
                p.plugin = next;
            }
        }
    }
}
