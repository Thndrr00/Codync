//! Brand kits: one workspace for a brand's logos, fonts, colors and rules.
//!
//! A kit owns an imported design system (`design.custom.<id>`) with the same id, so a bot follows
//! it through the ordinary `designSystem` field and every picker lists it. The kit keeps what a
//! design system can't hold — logos, font roles and the rules the person wrote — and generates
//! `tokens.css` and `DESIGN.md` from the same resolved values. `applyBrandKit` sets the kit's
//! system on the bots the person chose.
//!
//! Logos are addresses only, never files: a mark stays on its owner's server, and every answer
//! repeats the licensing warning (`design::assets`).

use super::custom::{self, Custom};
use super::tokens::{self, Patch, Resolved};
use crate::hub::Hub;
use crate::store::{BotConfig, BotKind, Store, now_ms};
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::HashSet;
use std::sync::Arc;

/// Methods this module answers (see `api::route`). They are async because applying a kit saves
/// bots through the hub, which announces the identity change to a running agent.
pub const METHODS: &[&str] = &[
    "brandKits",
    "brandKit",
    "brandKitBaseTokens",
    "brandKitDocument",
    "saveBrandKit",
    "deleteBrandKit",
    "applyBrandKit",
];

/// Brand kits this computer can hold; enough for a person's projects, not a marketplace.
pub const MAX_KITS: usize = 20;
const PREFIX: &str = "design.kit.";
const MAX_NAME: usize = 80;
const MAX_DESCRIPTION: usize = 400;
const MAX_LOGOS: usize = 12;
const MAX_FONTS: usize = 6;
const MAX_RULES: usize = 20;
const MAX_RULE: usize = 240;
const MAX_APPLY: usize = 200;
const LOGO_KINDS: &[&str] =
    &["logo", "wordmark", "mark", "icon", "apple-touch-icon", "mask-icon", "og:image", "twitter:image", "other"];
const FONT_ROLES: &[&str] = &["heading", "body"];

/// One brand kit, stored as `design.kit.<id>`.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Kit {
    /// Also the id of the imported design system bots follow.
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    /// The public page its marks and families came from, when the person started from one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_url: Option<String>,
    /// The design system the kit starts from.
    pub base: String,
    /// The token edits over the base (colors, type and shape).
    #[serde(default, skip_serializing_if = "Patch::is_empty")]
    pub overrides: Patch,
    /// The palette `designTokens {theme: "dark"}` answers for the kit.
    #[serde(default, skip_serializing_if = "Patch::is_empty")]
    pub dark: Patch,
    /// What the brand does and doesn't do, one rule per line.
    #[serde(default)]
    pub rules: Vec<String>,
    #[serde(default)]
    pub logos: Vec<Logo>,
    #[serde(default)]
    pub fonts: Vec<Font>,
    pub created_at: i64,
    pub updated_at: i64,
}

/// A mark the kit lists. `kind` is a role (`logo`, `wordmark`, `mark`, …) or the HTML rel/meta
/// name `extractBrandAssets` reported.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Logo {
    pub kind: String,
    pub url: String,
}

/// A family the brand uses and the part it plays. Availability is checked when the kit is read,
/// not stored, because a computer's fonts can change.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Font {
    pub family: String,
    /// `heading` or `body`.
    pub role: String,
}

pub async fn call(hub: &Arc<Hub>, method: &str, b: &Value) -> Result<Value> {
    match method {
        "brandKits" => list_answer(&hub.store),
        "brandKit" => detail(&hub.store, b),
        "brandKitBaseTokens" => base_tokens(&hub.store, b),
        "saveBrandKit" => save(&hub.store, b),
        "deleteBrandKit" => delete(&hub.store, b),
        "brandKitDocument" => document(&hub.store, b),
        "applyBrandKit" => apply(hub, b),
        other => bail!("unknown brand kit method {other}"),
    }
}

fn key(id: &str) -> String {
    format!("{PREFIX}{id}")
}

/// The kit `id` names, when this computer has it.
pub fn get(store: &Store, id: &str) -> Option<Kit> {
    store.kv_get(&key(id)).and_then(|text| serde_json::from_str(&text).ok())
}

/// Whether `id` is a brand kit's design system, which is edited here instead of `mergeDesignSystem`.
pub fn is_kit(store: &Store, id: &str) -> bool {
    get(store, id).is_some()
}

/// Every kit, by name.
pub fn list(store: &Store) -> Vec<Kit> {
    let mut kits: Vec<Kit> = store
        .kv_prefix(PREFIX)
        .into_iter()
        .filter_map(|key| store.kv_get(&key))
        .filter_map(|text| serde_json::from_str(&text).ok())
        .collect();
    kits.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then_with(|| a.id.cmp(&b.id)));
    kits
}

/// Saves the kit and the design system bots follow. The system is written first: a kit without a
/// system would put an id no bot can resolve in every picker.
fn save(store: &Store, b: &Value) -> Result<Value> {
    let existing = match b.get("id") {
        Some(Value::String(id)) if !id.trim().is_empty() => {
            Some(get(store, id.trim()).with_context(|| format!("unknown brand kit {}", id.trim()))?)
        }
        Some(Value::Null) | None => None,
        Some(_) => bail!("`id` must be a string"),
    };
    let creating = existing.is_none();
    let mut kit = match existing {
        Some(kit) => kit,
        None => {
            ensure!(list(store).len() < MAX_KITS, "this computer can hold at most {MAX_KITS} brand kits");
            let name = text(b.get("name").context("`name` is required")?, "name", MAX_NAME)?;
            let now = now_ms();
            Kit {
                id: new_id(&name),
                name,
                description: String::new(),
                source_url: None,
                base: "neutral".into(),
                overrides: Patch::default(),
                dark: Patch::default(),
                rules: Vec::new(),
                logos: Vec::new(),
                fonts: Vec::new(),
                created_at: now,
                updated_at: now,
            }
        }
    };
    if !creating && let Some(value) = b.get("name") {
        kit.name = text(value, "name", MAX_NAME)?;
    }
    if let Some(value) = b.get("description") {
        kit.description = optional_text(value, "description", MAX_DESCRIPTION)?;
    }
    if let Some(value) = b.get("sourceUrl") {
        kit.source_url = match value {
            Value::Null => None,
            Value::String(url) if url.trim().is_empty() => None,
            _ => Some(public_url(value, "sourceUrl")?),
        };
    }
    if let Some(value) = b.get("base") {
        let base = text(value, "base", 80)?;
        ensure!(base != kit.id, "a brand kit can't use its own design system as its base");
        super::resolved(store, &base).with_context(|| format!("unknown base design system {base}"))?;
        kit.base = base;
    }
    if let Some(value) = b.get("overrides") {
        kit.overrides = match value {
            Value::Null => Patch::default(),
            Value::Object(object) => {
                let mut object = object.clone();
                object.remove("dark");
                super::manage::parse_patch(&Value::Object(object), false)?
            }
            _ => bail!("`overrides` must be an object"),
        };
    }
    if let Some(value) = b.get("dark") {
        kit.dark = match value {
            Value::Null => Patch::default(),
            other => super::manage::parse_patch(other, true)?,
        };
    }
    if let Some(value) = b.get("rules") {
        kit.rules = rules_of(value)?;
    }
    if let Some(value) = b.get("logos") {
        kit.logos = logos_of(value)?;
    }
    if let Some(value) = b.get("fonts") {
        kit.fonts = fonts_of(value)?;
    }
    kit.updated_at = now_ms();
    let tokens = resolved(store, &kit)?;
    let system = system_of(store, &kit, &tokens);
    custom::save(store, &system)?;
    store.kv_set(&key(&kit.id), &serde_json::to_string(&kit)?)?;
    Ok(json!({"kit": summary(store, &kit)?, "systemId": kit.id}))
}

/// The imported system bots follow for this kit, with the font roles folded into its overrides.
fn system_of(store: &Store, kit: &Kit, tokens: &Resolved) -> Custom {
    Custom {
        id: kit.id.clone(),
        name: kit.name.clone(),
        description: if kit.description.is_empty() {
            "Brand kit made in Codync.".into()
        } else {
            format!("Brand kit made in Codync. {}", kit.description)
        },
        swatch: tokens.swatch(),
        brief: super::kits_document::brief(kit, tokens, &rules(store, kit)),
        source_url: kit.source_url.clone(),
        overrides: effective_overrides(kit),
        dark: kit.dark.clone(),
    }
}

/// The rules the kit teaches, falling back to its base system's rules.
fn rules(store: &Store, kit: &Kit) -> Vec<String> {
    let base = super::brief_of(store, &kit.base);
    super::kits_document::rules(kit, base.as_deref())
}

/// The kit's token edits plus one `font-heading`/`font-body` per role its fonts fill, unless the
/// person edited that token themselves.
fn effective_overrides(kit: &Kit) -> Patch {
    let mut patch = kit.overrides.clone();
    for font in &kit.fonts {
        let token = if font.role == "heading" { "font-heading" } else { "font-body" };
        if !patch.type_scale.contains_key(token) {
            let status = super::font::status(&font.family);
            let stack =
                if status.available { font.family.clone() } else { format!("{}, {}", font.family, status.fallback) };
            patch.type_scale.insert(token.to_owned(), stack);
        }
    }
    patch
}

/// `tokens.css` and `DESIGN.md` for a kit, shared with `exportBrandKit` so the zip and the
/// workspace preview carry the same files.
pub(crate) fn documents(store: &Store, kit: &Kit) -> Result<(String, String)> {
    let tokens = resolved(store, kit)?;
    let css = tokens::css_resolved(&kit.name, &kit.id, &tokens);
    let md = super::kits_document::design_md(kit, &tokens, &rules(store, kit));
    Ok((css, md))
}

/// The kit's tokens: its base, its edits and the fonts it declares.
fn resolved(store: &Store, kit: &Kit) -> Result<Resolved> {
    let (_, mut tokens) = super::resolved(store, &kit.base)?;
    tokens.apply(&effective_overrides(kit));
    tokens.dark = kit.dark.clone();
    Ok(tokens)
}

/// `brandKits`: every kit with its swatch, lists, followers and licensing warning.
fn list_answer(store: &Store) -> Result<Value> {
    let mut kits = Vec::new();
    for kit in list(store) {
        kits.push(summary(store, &kit)?);
    }
    Ok(json!({
        "kits": kits,
        "count": kits.len(),
        "licenseWarning": super::assets::WARNING,
    }))
}

/// `brandKit {id}`: the kit, its resolved and base tokens, its bots and both documents.
fn detail(store: &Store, b: &Value) -> Result<Value> {
    let id = arg(b, "id")?;
    let kit = get(store, id).with_context(|| format!("unknown brand kit {id}"))?;
    let tokens = resolved(store, &kit)?;
    let (_, base_tokens) = super::resolved(store, &kit.base)?;
    Ok(json!({
        "kit": summary(store, &kit)?,
        "tokens": groups(&tokens),
        "baseTokens": groups(&base_tokens),
        "css": tokens::css_resolved(&kit.name, &kit.id, &tokens),
        "designMd": super::kits_document::design_md(&kit, &tokens, &rules(store, &kit)),
        "filenames": {"tokens": "tokens.css", "design": "DESIGN.md"},
        "licenseWarning": super::assets::WARNING,
    }))
}

/// `brandKitBaseTokens {base}`: a base system's resolved groups, so the editor can tell an
/// inherited value from an override without parsing a stylesheet itself.
fn base_tokens(store: &Store, b: &Value) -> Result<Value> {
    let base = arg(b, "base")?;
    let (name, tokens) = super::resolved(store, base).with_context(|| format!("unknown base design system {base}"))?;
    Ok(json!({"base": base, "name": name, "tokens": groups(&tokens)}))
}

/// `brandKitDocument {id}`: just `tokens.css` and `DESIGN.md`, for a copy or a preview.
fn document(store: &Store, b: &Value) -> Result<Value> {
    let id = arg(b, "id")?;
    let kit = get(store, id).with_context(|| format!("unknown brand kit {id}"))?;
    let tokens = resolved(store, &kit)?;
    Ok(json!({
        "id": kit.id,
        "name": kit.name,
        "tokensCss": tokens::css_resolved(&kit.name, &kit.id, &tokens),
        "designMd": super::kits_document::design_md(&kit, &tokens, &rules(store, &kit)),
        "filenames": {"tokens": "tokens.css", "design": "DESIGN.md"},
    }))
}

/// `applyBrandKit {id, botIds}`: gives every named bot the kit's design system, after checking
/// every id.
fn apply(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let id = arg(b, "id")?;
    let kit = get(&hub.store, id).with_context(|| format!("unknown brand kit {id}"))?;
    let ids = b["botIds"].as_array().context("`botIds` is required")?;
    ensure!(!ids.is_empty(), "choose at least one bot");
    ensure!(ids.len() <= MAX_APPLY, "a kit can be applied to at most {MAX_APPLY} bots at once");
    let mut seen = HashSet::new();
    let mut configs: Vec<BotConfig> = Vec::new();
    for item in ids {
        let bot_id = item.as_str().map(str::trim).filter(|id| !id.is_empty()).context("a bot id can't be empty")?;
        ensure!(seen.insert(bot_id.to_owned()), "{bot_id} is listed twice");
        let row = hub.store.bot(bot_id)?.with_context(|| format!("unknown bot {bot_id}"))?;
        ensure!(!row.deleted, "unknown bot {bot_id}");
        ensure!(
            row.config.kind != BotKind::Group,
            "{bot_id} is a group chat; apply the kit to its bots or set the group's design system"
        );
        configs.push(row.config);
    }
    let mut bots = Vec::with_capacity(configs.len());
    for cfg in &configs {
        let updated = hub.update_bot(&json!({"id": cfg.id.clone(), "designSystem": kit.id.clone()}))?;
        bots.push(json!({"id": updated["id"].clone(), "name": updated["name"].clone()}));
    }
    Ok(json!({"id": kit.id, "applied": bots.len(), "bots": bots}))
}

/// `deleteBrandKit {id}`: deletes a kit and its system, refusing while a bot or group follows it.
fn delete(store: &Store, b: &Value) -> Result<Value> {
    let id = arg(b, "id")?;
    let kit = get(store, id).with_context(|| format!("unknown brand kit {id}"))?;
    let followers = followers(store, id)?;
    ensure!(
        followers.is_empty(),
        "{} still {} this kit: {}. Apply another kit or None first.",
        count(followers.len(), "bot"),
        if followers.len() == 1 { "uses" } else { "use" },
        names(&followers)
    );
    store.kv_delete(&key(id))?;
    custom::delete(store, id)?;
    Ok(json!({"id": id, "name": kit.name, "deleted": true}))
}

/// The kit as clients read it: every field, its swatch, its fonts checked on this computer and
/// the bots that follow it.
fn summary(store: &Store, kit: &Kit) -> Result<Value> {
    let tokens = resolved(store, kit)?;
    let mut value = serde_json::to_value(kit)?;
    value["systemId"] = json!(kit.id.clone());
    value["swatch"] = json!(tokens.swatch());
    value["fonts"] = json!(font_values(&kit.fonts));
    value["bots"] = json!(followers(store, &kit.id)?);
    value["licenseWarning"] = json!(super::assets::WARNING);
    Ok(value)
}

/// The bots and groups that follow `id`, as the kit's row names them.
fn followers(store: &Store, id: &str) -> Result<Vec<Value>> {
    let mut followers = Vec::new();
    for row in store.bots()? {
        if row.deleted || row.config.design_system.as_deref() != Some(id) {
            continue;
        }
        followers.push(json!({
            "id": row.config.id,
            "name": row.config.name,
            "kind": if row.config.kind == BotKind::Group { "group" } else { "bot" },
        }));
    }
    followers.sort_by(|a, b| {
        a["name"]
            .as_str()
            .unwrap_or_default()
            .to_lowercase()
            .cmp(&b["name"].as_str().unwrap_or_default().to_lowercase())
    });
    Ok(followers)
}

fn font_values(fonts: &[Font]) -> Vec<Value> {
    fonts
        .iter()
        .map(|font| {
            let status = super::font::status(&font.family);
            json!({
                "family": status.family,
                "role": font.role,
                "available": status.available,
                "fallback": status.fallback,
            })
        })
        .collect()
}

fn groups(tokens: &Resolved) -> Value {
    json!({
        "colors": map(&tokens.colors),
        "type": map(&tokens.type_scale),
        "shape": map(&tokens.shape),
        "layout": map(&tokens.layout),
    })
}

fn map(group: &[(String, String)]) -> Value {
    let mut map = Map::new();
    for (token, value) in group {
        map.insert(token.clone(), Value::String(value.clone()));
    }
    Value::Object(map)
}

/// A new kit id: a slug of its name and four hex digits, valid as a design system id.
fn new_id(name: &str) -> String {
    let mut slug = String::new();
    for ch in name.to_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch);
        } else if !slug.ends_with('-') && !slug.is_empty() {
            slug.push('-');
        }
        if slug.len() >= 24 {
            break;
        }
    }
    let slug = slug.trim_matches('-');
    let suffix = uuid::Uuid::new_v4().simple().to_string();
    let suffix = &suffix[..4];
    if slug.is_empty() { format!("kit-{suffix}") } else { format!("kit-{slug}-{suffix}") }
}

fn text(value: &Value, field: &str, max: usize) -> Result<String> {
    let text = value.as_str().with_context(|| format!("`{field}` must be a string"))?.trim();
    ensure!(!text.is_empty(), "`{field}` can't be empty");
    ensure!(text.chars().count() <= max, "`{field}` must be at most {max} characters");
    ensure!(!text.chars().any(char::is_control), "`{field}` can't contain control characters");
    Ok(text.to_owned())
}

fn optional_text(value: &Value, field: &str, max: usize) -> Result<String> {
    let text = value.as_str().with_context(|| format!("`{field}` must be a string"))?.trim();
    ensure!(text.chars().count() <= max, "`{field}` must be at most {max} characters");
    ensure!(!text.chars().any(char::is_control), "`{field}` can't contain control characters");
    Ok(text.to_owned())
}

fn public_url(value: &Value, field: &str) -> Result<String> {
    let raw = value.as_str().with_context(|| format!("`{field}` must be a string"))?.trim();
    let url = reqwest::Url::parse(raw).with_context(|| format!("`{field}` must be a web address"))?;
    ensure!(matches!(url.scheme(), "http" | "https"), "`{field}` must be an http or https address");
    ensure!(url.host_str().is_some(), "`{field}` must name a host");
    ensure!(url.username().is_empty() && url.password().is_none(), "`{field}` can't carry a password");
    Ok(url.to_string())
}

/// Rules as an array, or as one string with a rule per line.
fn rules_of(value: &Value) -> Result<Vec<String>> {
    let lines: Vec<String> = match value {
        Value::String(text) => text.lines().map(str::trim).filter(|line| !line.is_empty()).map(str::to_owned).collect(),
        Value::Array(items) => items
            .iter()
            .map(|item| {
                item.as_str()
                    .map(str::trim)
                    .filter(|line| !line.is_empty())
                    .map(str::to_owned)
                    .with_context(|| "every rule must be a string")
            })
            .collect::<Result<Vec<_>>>()?,
        _ => bail!("`rules` must be a list of lines or one string"),
    };
    ensure!(lines.len() <= MAX_RULES, "a kit can teach at most {MAX_RULES} rules");
    for line in &lines {
        ensure!(line.chars().count() <= MAX_RULE, "a rule must be at most {MAX_RULE} characters");
        ensure!(!line.chars().any(char::is_control), "a rule can't contain control characters");
    }
    Ok(lines)
}

fn logos_of(value: &Value) -> Result<Vec<Logo>> {
    let items = value.as_array().context("`logos` must be a list")?;
    ensure!(items.len() <= MAX_LOGOS, "a kit can list at most {MAX_LOGOS} logos");
    let mut logos: Vec<Logo> = Vec::new();
    for item in items {
        let (kind, url) = match item {
            Value::String(_) => ("logo".to_owned(), public_url(item, "logo")?.to_string()),
            Value::Object(object) => {
                let kind = object
                    .get("kind")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|kind| !kind.is_empty())
                    .unwrap_or("logo")
                    .to_ascii_lowercase();
                ensure!(
                    LOGO_KINDS.contains(&kind.as_str()),
                    "unknown logo kind {kind}: use {}.",
                    LOGO_KINDS.join(", ")
                );
                let url = public_url(object.get("url").context("every logo needs a `url`")?, "logo url")?;
                (kind, url)
            }
            _ => bail!("every logo is a web address or `{{kind, url}}`"),
        };
        ensure!(!logos.iter().any(|logo| logo.url == url && logo.kind == kind), "the same logo is listed twice");
        logos.push(Logo { kind, url });
    }
    Ok(logos)
}

fn fonts_of(value: &Value) -> Result<Vec<Font>> {
    let items = value.as_array().context("`fonts` must be a list")?;
    ensure!(items.len() <= MAX_FONTS, "a kit can list at most {MAX_FONTS} fonts");
    let mut fonts: Vec<Font> = Vec::new();
    for item in items {
        let (family, role) = match item {
            Value::String(_) => (text(item, "font", 80)?, "body".to_owned()),
            Value::Object(object) => {
                let family = text(object.get("family").context("every font needs a `family`")?, "font family", 80)?;
                let role = object
                    .get("role")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|role| !role.is_empty())
                    .unwrap_or("body")
                    .to_ascii_lowercase();
                (family, role)
            }
            _ => bail!("every font is a family name or `{{family, role}}`"),
        };
        ensure!(FONT_ROLES.contains(&role.as_str()), "a font role is heading or body, not {role}");
        ensure!(
            !fonts.iter().any(|font| font.family.eq_ignore_ascii_case(&family) && font.role == role),
            "the same font is listed twice for one role"
        );
        fonts.push(Font { family, role });
    }
    Ok(fonts)
}

fn count(n: usize, word: &str) -> String {
    if n == 1 { format!("1 {word}") } else { format!("{n} {word}s") }
}

/// At most three names, so a refusal fits one sentence.
fn names(followers: &[Value]) -> String {
    let shown: Vec<String> =
        followers.iter().take(3).filter_map(|bot| bot["name"].as_str()).map(str::to_owned).collect();
    if followers.len() > shown.len() {
        format!("{} and {} more", shown.join(", "), followers.len() - shown.len())
    } else {
        shown.join(", ")
    }
}

fn arg<'a>(b: &'a Value, key: &str) -> Result<&'a str> {
    b[key].as_str().map(str::trim).filter(|id| !id.is_empty()).with_context(|| format!("`{key}` is required"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> Store {
        Store::open(std::path::Path::new(":memory:")).expect("store")
    }

    fn bot(store: &Store, id: &str, name: &str, kind: &str) {
        let cfg: BotConfig = serde_json::from_value(json!({"id": id, "name": name, "kind": kind})).expect("bot config");
        store.save_bot(&cfg).expect("save bot");
    }

    fn saved(store: &Store, body: Value) -> Value {
        save(store, &body).expect("save kit")
    }

    #[test]
    fn a_kit_saves_a_design_system_that_lists_its_palette_type_rules_and_font_roles() {
        let store = store();
        let answer = saved(
            &store,
            json!({
                "name": "Acme",
                "description": "The site and the deck",
                "sourceUrl": "https://acme.example",
                "overrides": {"colors": {"color-accent": "#ff4d00"}},
                "rules": ["Use the accent for actions only.", "Never set body text below 15px."],
                "fonts": [{"family": "Iowan Old Style", "role": "heading"}],
                "logos": [{"kind": "icon", "url": "https://acme.example/favicon.ico"}],
            }),
        );
        let id = answer["kit"]["id"].as_str().expect("id");
        assert!(id.starts_with("kit-acme-"), "{id}");
        let kit = get(&store, id).expect("kit");
        assert_eq!(kit.name, "Acme");
        assert_eq!(kit.base, "neutral");
        let system = custom::get(&store, id).expect("system");
        assert!(system.brief.contains("Use the accent for actions only."));
        assert!(system.brief.contains("Iowan Old Style"));
        assert!(system.brief.contains("heading"));
        assert_eq!(system.swatch.accent, "#ff4d00");
        let design = styles(&store);
        assert!(design.iter().any(|system| system["id"] == id && system["name"] == "Acme"));
        let css = document(&store, &json!({"id": id})).expect("document");
        assert!(css["tokensCss"].as_str().is_some_and(|css| css.contains("--color-accent: #ff4d00;")));
        assert!(css["designMd"].as_str().is_some_and(|md| md.contains("## Rules") && md.contains("## Logos")));
        let base = base_tokens(&store, &json!({"base": "neutral"})).expect("base tokens");
        assert_eq!(base["name"], "Neutral Modern");
        assert!(base["tokens"]["colors"]["color-background"].as_str().is_some());
    }

    fn styles(store: &Store) -> Vec<Value> {
        super::super::call(store, "designSystems", &json!({})).expect("catalog")["systems"]
            .as_array()
            .cloned()
            .expect("systems")
    }

    #[test]
    fn editing_a_kit_updates_its_system_and_keeps_the_previous_state_as_a_version() {
        let store = store();
        let first = saved(&store, json!({"name": "Acme", "overrides": {"colors": {"color-accent": "#ff4d00"}}}));
        let id = first["kit"]["id"].as_str().expect("id").to_owned();
        saved(&store, json!({"id": id, "overrides": {"colors": {"color-accent": "#0066ff"}}}));
        assert_eq!(custom::get(&store, &id).expect("system").swatch.accent, "#0066ff");
        assert_eq!(custom::versions(&store, &id).len(), 1);
        assert_eq!(get(&store, &id).expect("kit").overrides.colors["color-accent"], "#0066ff");
    }

    #[test]
    fn a_logo_must_be_public_https_and_a_font_role_is_heading_or_body() {
        let store = store();
        let bad_logo =
            save(&store, json!({"name": "Acme", "logos": [{"kind": "icon", "url": "ftp://acme.example/logo.png"}]}))
                .unwrap_err()
                .to_string();
        assert!(bad_logo.contains("http or https"), "{bad_logo}");
        let bad_role = save(&store, json!({"name": "Acme", "fonts": [{"family": "Inter", "role": "display"}]}))
            .unwrap_err()
            .to_string();
        assert!(bad_role.contains("heading or body"), "{bad_role}");
        let password = save(
            &store,
            json!({"name": "Acme", "logos": [{"kind": "logo", "url": "https://user:key@acme.example/logo.png"}]}),
        )
        .unwrap_err()
        .to_string();
        assert!(password.contains("password"), "{password}");
    }

    #[tokio::test]
    async fn applying_a_kit_sets_every_named_bot_and_refuses_a_group() {
        let dir = std::env::temp_dir().join(format!("codync-kits-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let store = store();
        bot(&store, "b1", "Mika", "agent");
        bot(&store, "b2", "Owen", "agent");
        bot(&store, "g1", "Crew", "group");
        let kit = saved(&store, json!({"name": "Acme"}));
        let id = kit["kit"]["id"].as_str().expect("id").to_owned();
        let hub = Arc::new(Hub::new(
            store,
            "kits-test".into(),
            crate::remote::identity::Identity::load_or_create(&dir).expect("identity"),
            "test".into(),
            0,
        ));
        let answer = apply(&hub, &json!({"id": id, "botIds": ["b1", "b2"]})).expect("apply");
        assert_eq!(answer["applied"].as_u64(), Some(2));
        assert_eq!(hub.store.bot("b1").expect("b1").expect("row").config.design_system.as_deref(), Some(id.as_str()));
        assert_eq!(hub.store.bot("b2").expect("b2").expect("row").config.design_system.as_deref(), Some(id.as_str()));
        assert_eq!(followers(&hub.store, &id).expect("followers").len(), 2);
        let refused = apply(&hub, &json!({"id": id, "botIds": ["g1"]})).unwrap_err().to_string();
        assert!(refused.contains("group chat"), "{refused}");
        let unknown = apply(&hub, &json!({"id": id, "botIds": ["missing"]})).unwrap_err().to_string();
        assert!(unknown.contains("unknown bot"), "{unknown}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn deleting_a_kit_is_refused_while_a_bot_follows_it_and_then_removes_both() {
        let dir = std::env::temp_dir().join(format!("codync-kits-delete-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let store = store();
        bot(&store, "b1", "Mika", "agent");
        let kit = saved(&store, json!({"name": "Acme"}));
        let id = kit["kit"]["id"].as_str().expect("id").to_owned();
        let hub = Arc::new(Hub::new(
            store,
            "kits-test".into(),
            crate::remote::identity::Identity::load_or_create(&dir).expect("identity"),
            "test".into(),
            0,
        ));
        apply(&hub, &json!({"id": id, "botIds": ["b1"]})).expect("apply");
        let refused = delete(&hub.store, &json!({"id": id})).unwrap_err().to_string();
        assert!(refused.contains("Mika"), "{refused}");
        let mut cfg = hub.store.bot("b1").expect("b1").expect("row").config;
        cfg.design_system = None;
        hub.store.save_bot(&cfg).expect("save");
        delete(&hub.store, &json!({"id": id})).expect("delete");
        assert!(get(&hub.store, &id).is_none());
        assert!(custom::get(&hub.store, &id).is_none());
        assert!(list_answer(&hub.store).expect("list")["kits"].as_array().expect("kits").is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_kit_system_is_edited_in_the_workspace_not_by_merge_or_restore() {
        let store = store();
        let kit = saved(&store, json!({"name": "Acme"}));
        let id = kit["kit"]["id"].as_str().expect("id");
        let merge = super::super::manage::call(
            &store,
            "mergeDesignSystem",
            &json!({"id": id, "base": "neutral", "overrides": {"colors": {"color-accent": "#ff0000"}}}),
        )
        .unwrap_err()
        .to_string();
        assert!(merge.contains("brand kit"), "{merge}");
        let restore =
            super::super::manage::call(&store, "restoreSystem", &json!({"id": id, "at": 0})).unwrap_err().to_string();
        assert!(restore.contains("brand kit"), "{restore}");
    }

    #[test]
    fn a_kit_with_no_base_or_unknown_id_is_refused() {
        let store = store();
        let unknown = save(&store, &json!({"name": "Acme", "base": "figma"})).unwrap_err().to_string();
        assert!(unknown.contains("unknown base design system"), "{unknown}");
        let missing = save(&store, &json!({"id": "kit-missing", "name": "Acme"})).unwrap_err().to_string();
        assert!(missing.contains("unknown brand kit"), "{missing}");
    }
}
