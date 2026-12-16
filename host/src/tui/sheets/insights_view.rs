//! A bot's Insights page: the host-computed summary of its routines, model and daily use.

use serde_json::Value;

use super::{App, Buffer, Rect, centered, footer, frame_box, name_of, page_tabs, put, theme};
use crate::tui::l10n::tr;
use crate::tui::manage::{Insights, Page};

pub fn draw(buf: &mut Buffer, area: Rect, app: &App, i: &Insights) {
    let t = theme();
    let r = centered(area, 76, 24);
    let title = name_of(app, &i.bot);
    let inner = frame_box(buf, r, t.text, t.panel, Some((&title, t.text)));
    let inner = page_tabs(buf, inner, Page::Insights);
    let Some(data) = i.data.as_ref().filter(|v| !v.is_null()) else {
        put(buf, inner.x, inner.y, inner.width, &tr("LoadingÃ¢â‚¬Â¦"), t.dim.patch(t.panel));
        footer(buf, inner, None, "esc Ã‚Â· shift+Ã¢â€ ÂÃ¢â€ â€™ pages");
        return;
    };

    let mut y = inner.y;
    let line = |buf: &mut Buffer, y: &mut u16, text: String, style| {
        put(buf, inner.x, *y, inner.width, &text, style);
        *y += 1;
    };

    let provider = data["provider"].as_str().unwrap_or("");
    let description = data["description"].as_str().unwrap_or("");
    if !description.is_empty() {
        put(
            buf,
            inner.x,
            y,
            inner.width,
            &crate::tui::md::truncate(description, inner.width as usize),
            t.secondary.patch(t.panel),
        );
        y += 2;
    }
    let model = data["model"].as_str().unwrap_or("");
    if !provider.is_empty() || !model.is_empty() {
        line(
            buf,
            &mut y,
            format!("{}: {}", tr("Agent"), if provider.is_empty() { model } else { provider }),
            t.bold.patch(t.panel),
        );
        if !model.is_empty() && !provider.is_empty() {
            line(buf, &mut y, format!("{}: {}", tr("Model"), model), t.secondary.patch(t.panel));
        }
        y += 1;
    }

    let used = data["usage"]["usedText"].as_str().unwrap_or("0");
    let limit = data["usage"]["limit"].as_u64();
    let usage = match limit {
        Some(limit) => format!("{}: {} / {limit}", tr("Tokens"), used),
        None => format!("{}: {}", tr("Tokens"), used),
    };
    line(buf, &mut y, usage, t.text.patch(t.panel));
    line(
        buf,
        &mut y,
        format!("{}: {}", tr("Skills"), data["skills"]["total"].as_u64().unwrap_or(0)),
        t.secondary.patch(t.panel),
    );
    y += 1;

    for field in ["mail", "media", "replypolicy", "notices"] {
        let section = &data[field];
        if section.is_object() {
            let title = match field {
                "mail" => "Mail",
                "media" => "Media",
                "replypolicy" => "Reply policy",
                _ => "Notices",
            };
            line(buf, &mut y, tr(title).into_owned(), t.bold.patch(t.panel));
            let headline = section["headline"].as_str().unwrap_or("");
            line(buf, &mut y, headline.to_owned(), t.text.patch(t.panel));
            y += 1;
        }
    }

    let inputsteps = &data["inputsteps"];
    if inputsteps.is_object() {
        line(buf, &mut y, tr("Input steps").into_owned(), t.bold.patch(t.panel));
        let headline = inputsteps["headline"].as_str().unwrap_or("");
        let steps = inputsteps["steps"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} - {steps} steps"), t.text.patch(t.panel));
        y += 1;
    }

    let mcpremote = &data["mcpremote"];
    if mcpremote.is_object() {
        line(buf, &mut y, tr("Remote MCP").into_owned(), t.bold.patch(t.panel));
        let headline = mcpremote["headline"].as_str().unwrap_or("");
        let servers = mcpremote["servers"].as_u64().unwrap_or(0);
        let tools = mcpremote["tools"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} - {servers} servers - {tools} tools"), t.text.patch(t.panel));
        y += 1;
    }

    let composio = &data["composio"];
    if composio.is_object() {
        line(buf, &mut y, tr("Composio").into_owned(), t.bold.patch(t.panel));
        let headline = composio["headline"].as_str().unwrap_or("");
        let signed_in = composio["signedIn"].as_bool().unwrap_or(false);
        let tools = composio["tools"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} - {signed_in} - {tools} tools"), t.text.patch(t.panel));
        y += 1;
    }

    let computerrules = &data["computerrules"];
    if computerrules.is_object() {
        line(buf, &mut y, tr("Computer use").into_owned(), t.bold.patch(t.panel));
        let headline = computerrules["headline"].as_str().unwrap_or("");
        let actions = computerrules["actions"].as_u64().unwrap_or(0);
        let browsers = computerrules["browsers"].as_u64().unwrap_or(0);
        line(
            buf,
            &mut y,
            format!("{headline} - {actions} window actions - {browsers} browsers"),
            t.text.patch(t.panel),
        );
        y += 1;
    }

    let storage = &data["storage"];
    if storage.is_object() {
        line(buf, &mut y, tr("Storage").into_owned(), t.bold.patch(t.panel));
        let headline = storage["headline"].as_str().unwrap_or("");
        let freed = storage["freed"].as_str().unwrap_or("");
        let stale = storage["stale"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} - {freed} freed - {stale} old"), t.text.patch(t.panel));
        y += 1;
    }

    let groups = &data["groups"];
    if groups.is_object() {
        line(buf, &mut y, tr("Group room").into_owned(), t.bold.patch(t.panel));
        let headline = groups["headline"].as_str().unwrap_or("");
        let members = groups["members"].as_u64().unwrap_or(0);
        let lead = groups["lead"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} - {members} members - lead {lead}"), t.text.patch(t.panel));
        y += 1;
    }

    let focusedwindow = &data["focusedwindow"];
    if focusedwindow.is_object() {
        line(buf, &mut y, tr("Window in front").into_owned(), t.bold.patch(t.panel));
        let headline = focusedwindow["headline"].as_str().unwrap_or("");
        let own = focusedwindow["own"].as_bool().unwrap_or(false);
        line(buf, &mut y, format!("{headline} - own {own}"), t.text.patch(t.panel));
        y += 1;
    }

    let agentupdates = &data["agentupdates"];
    if agentupdates.is_object() {
        line(buf, &mut y, tr("Agent updates").into_owned(), t.bold.patch(t.panel));
        let line_text = agentupdates["line"].as_str().unwrap_or("");
        let kind = agentupdates["kind"].as_str().unwrap_or("");
        let via = agentupdates["via"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - {kind} - {via}"), t.text.patch(t.panel));
        y += 1;
    }

    let directapps = &data["directapps"];
    if directapps.is_object() {
        line(buf, &mut y, tr("App servers").into_owned(), t.bold.patch(t.panel));
        let headline = directapps["headline"].as_str().unwrap_or("");
        let apps = directapps["apps"].as_u64().unwrap_or(0);
        let open = directapps["open"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} - {apps} apps - {open} open"), t.text.patch(t.panel));
        y += 1;
    }

    let pairgrants = &data["pairgrants"];
    if pairgrants.is_object() {
        line(buf, &mut y, tr("Pairing grants").into_owned(), t.bold.patch(t.panel));
        let headline = pairgrants["headline"].as_str().unwrap_or("");
        let kept = pairgrants["kept"].as_u64().unwrap_or(0);
        let cap = pairgrants["cap"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} - {kept}/{cap} kept"), t.text.patch(t.panel));
        y += 1;
    }

    let outsideapi = &data["outsideapi"];
    if outsideapi.is_object() {
        line(buf, &mut y, tr("Outside API").into_owned(), t.bold.patch(t.panel));
        let headline = outsideapi["headline"].as_str().unwrap_or("");
        let keys = outsideapi["keys"].as_u64().unwrap_or(0);
        let mcp = outsideapi["mcp"].as_bool().unwrap_or(false);
        line(buf, &mut y, format!("{headline} - {keys} keys - mcp {mcp}"), t.text.patch(t.panel));
        y += 1;
    }

    let linkedcomputer = &data["linkedcomputer"];
    if linkedcomputer.is_object() {
        line(buf, &mut y, tr("Linked computer").into_owned(), t.bold.patch(t.panel));
        let name = linkedcomputer["name"].as_str().unwrap_or("");
        let linked = linkedcomputer["linked"].as_bool().unwrap_or(false);
        let allowed = linkedcomputer["allowed"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{name} - linked {linked} - {allowed} allowed"), t.text.patch(t.panel));
        y += 1;
    }

    let screencontrol = &data["screencontrol"];
    if screencontrol.is_object() {
        line(buf, &mut y, tr("Screen control").into_owned(), t.bold.patch(t.panel));
        let headline = screencontrol["headline"].as_str().unwrap_or("");
        let via = screencontrol["via"].as_str().unwrap_or("");
        let held = screencontrol["held"].as_bool().unwrap_or(false);
        line(buf, &mut y, format!("{headline} - {via} - held {held}"), t.text.patch(t.panel));
        y += 1;
    }

    let windowrows = &data["windowrows"];
    if windowrows.is_object() {
        line(buf, &mut y, tr("Window rows").into_owned(), t.bold.patch(t.panel));
        let headline = windowrows["headline"].as_str().unwrap_or("");
        let rows = windowrows["rows"].as_u64().unwrap_or(0);
        let changes = windowrows["changes"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} - {rows} rows - {changes} changes"), t.text.patch(t.panel));
        y += 1;
    }

    let memoryembed = &data["memoryembed"];
    if memoryembed.is_object() {
        line(buf, &mut y, tr("Memory vectors").into_owned(), t.bold.patch(t.panel));
        let headline = memoryembed["headline"].as_str().unwrap_or("");
        let dims = memoryembed["dims"].as_u64().unwrap_or(0);
        let alike = memoryembed["similarity"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} - {dims} dims - {alike}% alike"), t.text.patch(t.panel));
        y += 1;
    }

    let modelcatalog = &data["modelcatalog"];
    if modelcatalog.is_object() {
        line(buf, &mut y, tr("Model catalog").into_owned(), t.bold.patch(t.panel));
        let headline = modelcatalog["headline"].as_str().unwrap_or("");
        let models = modelcatalog["models"].as_u64().unwrap_or(0);
        let stale = modelcatalog["stale"].as_bool().unwrap_or(false);
        line(buf, &mut y, format!("{headline} - {models} models - stale {stale}"), t.text.patch(t.panel));
        y += 1;
    }

    let globaldefaults = &data["globaldefaults"];
    if globaldefaults.is_object() {
        line(buf, &mut y, tr("Global defaults").into_owned(), t.bold.patch(t.panel));
        let line_text = globaldefaults["line"].as_str().unwrap_or("");
        let fields = globaldefaults["fields"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {fields} fields"), t.text.patch(t.panel));
        y += 1;
    }

    let dictationflow = &data["dictationflow"];
    if dictationflow.is_object() {
        line(buf, &mut y, tr("Dictation flow").into_owned(), t.bold.patch(t.panel));
        let line_text = dictationflow["line"].as_str().unwrap_or("");
        let streak = dictationflow["streak"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {streak} d"), t.text.patch(t.panel));
        y += 1;
    }

    let voicefollow = &data["voicefollow"];
    if voicefollow.is_object() {
        line(buf, &mut y, tr("Voice follow-ups").into_owned(), t.bold.patch(t.panel));
        let line_text = voicefollow["line"].as_str().unwrap_or("");
        let undo = voicefollow["reversible"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - undo {undo}"), t.text.patch(t.panel));
        y += 1;
    }

    let releasepick = &data["releasepick"];
    if releasepick.is_object() {
        line(buf, &mut y, tr("App release").into_owned(), t.bold.patch(t.panel));
        let line_text = releasepick["line"].as_str().unwrap_or("");
        let newer = releasepick["newer"].as_bool().unwrap_or(false);
        line(buf, &mut y, format!("{line_text} - newer {newer}"), t.text.patch(t.panel));
        y += 1;
    }

    let focusclock = &data["focusclock"];
    if focusclock.is_object() {
        line(buf, &mut y, tr("Focus clock").into_owned(), t.bold.patch(t.panel));
        let line_text = focusclock["line"].as_str().unwrap_or("");
        let clock = focusclock["clock"].as_str().unwrap_or("--:--");
        line(buf, &mut y, format!("{line_text} - {clock}"), t.text.patch(t.panel));
        y += 1;
    }

    let dictationkeys = &data["dictationkeys"];
    if dictationkeys.is_object() {
        line(buf, &mut y, tr("Dictation key").into_owned(), t.bold.patch(t.panel));
        let line_text = dictationkeys["line"].as_str().unwrap_or("");
        let problem = dictationkeys["problem"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - {problem}"), t.text.patch(t.panel));
        y += 1;
    }

    let pillsessions = &data["pillsessions"];
    if pillsessions.is_object() {
        line(buf, &mut y, tr("Card sessions").into_owned(), t.bold.patch(t.panel));
        let line_text = pillsessions["line"].as_str().unwrap_or("");
        let scope = pillsessions["scope"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - {scope}"), t.text.patch(t.panel));
        y += 1;
    }

    let dictationstats = &data["dictationstats"];
    if dictationstats.is_object() {
        line(buf, &mut y, tr("Dictation stats").into_owned(), t.bold.patch(t.panel));
        let line_text = dictationstats["line"].as_str().unwrap_or("");
        let saved = dictationstats["saved"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - {saved} saved"), t.text.patch(t.panel));
        y += 1;
    }

    let dictationlanes = &data["dictationlanes"];
    if dictationlanes.is_object() {
        line(buf, &mut y, tr("Dictation languages").into_owned(), t.bold.patch(t.panel));
        let headline = dictationlanes["headline"].as_str().unwrap_or("");
        let best = dictationlanes["best"].as_str().unwrap_or("");
        let lanes = dictationlanes["lanes"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} - {lanes} langs - best {best}"), t.text.patch(t.panel));
        y += 1;
    }

    let echofilter = &data["echofilter"];
    if echofilter.is_object() {
        line(buf, &mut y, tr("Echo filter").into_owned(), t.bold.patch(t.panel));
        let line_text = echofilter["line"].as_str().unwrap_or("");
        let lag = echofilter["lag"].as_i64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - lag {lag}"), t.text.patch(t.panel));
        y += 1;
    }

    let mailtriage = &data["mailtriage"];
    if mailtriage.is_object() {
        line(buf, &mut y, tr("Mail triage").into_owned(), t.bold.patch(t.panel));
        let line_text = mailtriage["line"].as_str().unwrap_or("");
        let action = mailtriage["action"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - {action}"), t.text.patch(t.panel));
        y += 1;
    }

    let islandplacement = &data["islandplacement"];
    if islandplacement.is_object() {
        line(buf, &mut y, tr("Island corner").into_owned(), t.bold.patch(t.panel));
        let line_text = islandplacement["line"].as_str().unwrap_or("");
        let pills = islandplacement["pills"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {pills} pills"), t.text.patch(t.panel));
        y += 1;
    }

    let focusdisplay = &data["focusdisplay"];
    if focusdisplay.is_object() {
        line(buf, &mut y, tr("Focus pill").into_owned(), t.bold.patch(t.panel));
        let line_text = focusdisplay["line"].as_str().unwrap_or("");
        let pill = focusdisplay["pill"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - {pill}"), t.text.patch(t.panel));
        y += 1;
    }

    let voicepick = &data["voicepick"];
    if voicepick.is_object() {
        line(buf, &mut y, tr("Voice").into_owned(), t.bold.patch(t.panel));
        let line_text = voicepick["line"].as_str().unwrap_or("");
        let count = voicepick["count"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {count} installed"), t.text.patch(t.panel));
        y += 1;
    }

    let linkadmission = &data["linkadmission"];
    if linkadmission.is_object() {
        line(buf, &mut y, tr("Link slots").into_owned(), t.bold.patch(t.panel));
        let line_text = linkadmission["line"].as_str().unwrap_or("");
        let pressure = linkadmission["pressure"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - {pressure}"), t.text.patch(t.panel));
        y += 1;
    }

    let linkprotocol = &data["linkprotocol"];
    if linkprotocol.is_object() {
        line(buf, &mut y, tr("Pairing").into_owned(), t.bold.patch(t.panel));
        let line_text = linkprotocol["line"].as_str().unwrap_or("");
        let instance = linkprotocol["instance"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - {instance}"), t.text.patch(t.panel));
        y += 1;
    }

    let sessionboard = &data["sessionboard"];
    if sessionboard.is_object() {
        line(buf, &mut y, tr("Session board").into_owned(), t.bold.patch(t.panel));
        let line_text = sessionboard["line"].as_str().unwrap_or("");
        let count = sessionboard["sessions"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {count} sessions"), t.text.patch(t.panel));
        y += 1;
    }

    let turnend = &data["turnend"];
    if turnend.is_object() {
        line(buf, &mut y, tr("Turn end").into_owned(), t.bold.patch(t.panel));
        let line_text = turnend["line"].as_str().unwrap_or("");
        let label = turnend["label"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - {label}"), t.text.patch(t.panel));
        y += 1;
    }

    let wakephrase = &data["wakephrase"];
    if wakephrase.is_object() {
        line(buf, &mut y, tr("Wake phrase").into_owned(), t.bold.patch(t.panel));
        let line_text = wakephrase["line"].as_str().unwrap_or("");
        let repeats = wakephrase["repeats"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - heard {repeats}"), t.text.patch(t.panel));
        y += 1;
    }

    let energyvad = &data["energyvad"];
    if energyvad.is_object() {
        line(buf, &mut y, tr("Voice activity").into_owned(), t.bold.patch(t.panel));
        let line_text = energyvad["line"].as_str().unwrap_or("");
        let power = energyvad["power"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - {power}"), t.text.patch(t.panel));
        y += 1;
    }

    let transcriptlog = &data["transcriptlog"];
    if transcriptlog.is_object() {
        line(buf, &mut y, tr("Transcripts").into_owned(), t.bold.patch(t.panel));
        let line_text = transcriptlog["line"].as_str().unwrap_or("");
        let age = transcriptlog["age"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - {age}"), t.text.patch(t.panel));
        y += 1;
    }

    let entityresolve = &data["entityresolve"];
    if entityresolve.is_object() {
        line(buf, &mut y, tr("Name matching").into_owned(), t.bold.patch(t.panel));
        let line_text = entityresolve["line"].as_str().unwrap_or("");
        let by = entityresolve["by"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - {by}"), t.text.patch(t.panel));
        y += 1;
    }

    let voiceintents = &data["voiceintents"];
    if voiceintents.is_object() {
        line(buf, &mut y, tr("Voice commands").into_owned(), t.bold.patch(t.panel));
        let line_text = voiceintents["line"].as_str().unwrap_or("");
        let kind = voiceintents["kind"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - {kind}"), t.text.patch(t.panel));
        y += 1;
    }

    let captionbox = &data["captionbox"];
    if captionbox.is_object() {
        line(buf, &mut y, tr("Caption").into_owned(), t.bold.patch(t.panel));
        let line_text = captionbox["line"].as_str().unwrap_or("");
        let heard = captionbox["heard"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - heard {heard}"), t.text.patch(t.panel));
        y += 1;
    }

    let questionqueue = &data["questionqueue"];
    if questionqueue.is_object() {
        line(buf, &mut y, tr("Waiting answers").into_owned(), t.bold.patch(t.panel));
        let line_text = questionqueue["line"].as_str().unwrap_or("");
        let pill = questionqueue["pill"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - {pill}"), t.text.patch(t.panel));
        y += 1;
    }

    let approvalqueue = &data["approvalqueue"];
    if approvalqueue.is_object() {
        line(buf, &mut y, tr("Permissions").into_owned(), t.bold.patch(t.panel));
        let line_text = approvalqueue["line"].as_str().unwrap_or("");
        let tool = approvalqueue["tool"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - {tool}"), t.text.patch(t.panel));
        y += 1;
    }

    let shortcutspecs = &data["shortcutspecs"];
    if shortcutspecs.is_object() {
        line(buf, &mut y, tr("Shortcut keys").into_owned(), t.bold.patch(t.panel));
        let line_text = shortcutspecs["line"].as_str().unwrap_or("");
        let enabled = shortcutspecs["enabled"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {enabled} on"), t.text.patch(t.panel));
        y += 1;
    }

    let workstreak = &data["workstreak"];
    if workstreak.is_object() {
        line(buf, &mut y, tr("Work stretch").into_owned(), t.bold.patch(t.panel));
        let line_text = workstreak["line"].as_str().unwrap_or("");
        let mood = workstreak["mood"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - {mood}"), t.text.patch(t.panel));
        y += 1;
    }

    let claudehost = &data["claudehost"];
    if claudehost.is_object() {
        line(buf, &mut y, tr("Session host").into_owned(), t.bold.patch(t.panel));
        let line_text = claudehost["line"].as_str().unwrap_or("");
        let hooks = claudehost["hooks"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {hooks} hooks"), t.text.patch(t.panel));
        y += 1;
    }

    let launchscript = &data["launchscript"];
    if launchscript.is_object() {
        line(buf, &mut y, tr("Session launch").into_owned(), t.bold.patch(t.panel));
        let line_text = launchscript["line"].as_str().unwrap_or("");
        let way = launchscript["way"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - {way}"), t.text.patch(t.panel));
        y += 1;
    }

    let settingsfile = &data["settingsfile"];
    if settingsfile.is_object() {
        line(buf, &mut y, tr("Settings file").into_owned(), t.bold.patch(t.panel));
        let line_text = settingsfile["line"].as_str().unwrap_or("");
        let file = settingsfile["file"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - {file}"), t.text.patch(t.panel));
        y += 1;
    }

    let contributions = &data["contributions"];
    if contributions.is_object() {
        line(buf, &mut y, tr("Contributions").into_owned(), t.bold.patch(t.panel));
        let line_text = contributions["line"].as_str().unwrap_or("");
        let active = contributions["active"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {active} active"), t.text.patch(t.panel));
        y += 1;
    }

    let pulseevents = &data["pulseevents"];
    if pulseevents.is_object() {
        line(buf, &mut y, tr("GitHub pulse").into_owned(), t.bold.patch(t.panel));
        let line_text = pulseevents["line"].as_str().unwrap_or("");
        let events = pulseevents["events"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {events} events"), t.text.patch(t.panel));
        y += 1;
    }

    let phoneinstructions = &data["phoneinstructions"];
    if phoneinstructions.is_object() {
        line(buf, &mut y, tr("Phone instructions").into_owned(), t.bold.patch(t.panel));
        let line_text = phoneinstructions["line"].as_str().unwrap_or("");
        let poll = phoneinstructions["poll"].as_u64().unwrap_or(0) / 1_000;
        line(buf, &mut y, format!("{line_text} - {poll} s"), t.text.patch(t.panel));
        y += 1;
    }

    let notebuilder = &data["notebuilder"];
    if notebuilder.is_object() {
        line(buf, &mut y, tr("Call notes").into_owned(), t.bold.patch(t.panel));
        let line_text = notebuilder["line"].as_str().unwrap_or("");
        let speakers = notebuilder["speakers"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {speakers} speakers"), t.text.patch(t.panel));
        y += 1;
    }

    let stripebalance = &data["stripebalance"];
    if stripebalance.is_object() {
        line(buf, &mut y, tr("Payments").into_owned(), t.bold.patch(t.panel));
        let line_text = stripebalance["line"].as_str().unwrap_or("");
        let key = stripebalance["secretKey"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - {key} key"), t.text.patch(t.panel));
        y += 1;
    }

    let nowplayingbar = &data["nowplayingbar"];
    if nowplayingbar.is_object() {
        line(buf, &mut y, tr("Now playing bar").into_owned(), t.bold.patch(t.panel));
        let line_text = nowplayingbar["line"].as_str().unwrap_or("");
        let elapsed = nowplayingbar["elapsed"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - {elapsed}"), t.text.patch(t.panel));
        y += 1;
    }

    let clipboardpaste = &data["clipboardpaste"];
    if clipboardpaste.is_object() {
        line(buf, &mut y, tr("File drop").into_owned(), t.bold.patch(t.panel));
        let line_text = clipboardpaste["line"].as_str().unwrap_or("");
        let outcome = clipboardpaste["outcome"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - {outcome}"), t.text.patch(t.panel));
        y += 1;
    }

    let inboxsweep = &data["inboxsweep"];
    if inboxsweep.is_object() {
        line(buf, &mut y, tr("Inbox").into_owned(), t.bold.patch(t.panel));
        let line_text = inboxsweep["line"].as_str().unwrap_or("");
        let removing = inboxsweep["removing"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {removing} to remove"), t.text.patch(t.panel));
        y += 1;
    }

    let cryptoquotes = &data["cryptoquotes"];
    if cryptoquotes.is_object() {
        line(buf, &mut y, tr("Crypto").into_owned(), t.bold.patch(t.panel));
        let line_text = cryptoquotes["line"].as_str().unwrap_or("");
        let up = cryptoquotes["up"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {up} up"), t.text.patch(t.panel));
        y += 1;
    }

    let portfolio = &data["portfolio"];
    if portfolio.is_object() {
        line(buf, &mut y, tr("Portfolio").into_owned(), t.bold.patch(t.panel));
        let line_text = portfolio["line"].as_str().unwrap_or("");
        let total = portfolio["total"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - {total}"), t.text.patch(t.panel));
        y += 1;
    }

    let spotlightindex = &data["spotlightindex"];
    if spotlightindex.is_object() {
        line(buf, &mut y, tr("Spotlight").into_owned(), t.bold.patch(t.panel));
        let line_text = spotlightindex["line"].as_str().unwrap_or("");
        let records = spotlightindex["records"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {records} records"), t.text.patch(t.panel));
        y += 1;
    }

    let turnarchive = &data["turnarchive"];
    if turnarchive.is_object() {
        line(buf, &mut y, tr("Turn archive").into_owned(), t.bold.patch(t.panel));
        let line_text = turnarchive["line"].as_str().unwrap_or("");
        let turns = turnarchive["turns"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {turns} today"), t.text.patch(t.panel));
        y += 1;
    }

    let agentbackdrop = &data["agentbackdrop"];
    if agentbackdrop.is_object() {
        line(buf, &mut y, tr("Glow").into_owned(), t.bold.patch(t.panel));
        let line_text = agentbackdrop["line"].as_str().unwrap_or("");
        let glow = agentbackdrop["glow"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - {glow}"), t.text.patch(t.panel));
        y += 1;
    }

    let servicedetail = &data["servicedetail"];
    if servicedetail.is_object() {
        line(buf, &mut y, tr("Service detail").into_owned(), t.bold.patch(t.panel));
        let line_text = servicedetail["line"].as_str().unwrap_or("");
        let sections = servicedetail["sections"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {sections} sections"), t.text.patch(t.panel));
        y += 1;
    }

    let servicesnapshot = &data["servicesnapshot"];
    if servicesnapshot.is_object() {
        line(buf, &mut y, tr("Services").into_owned(), t.bold.patch(t.panel));
        let line_text = servicesnapshot["line"].as_str().unwrap_or("");
        let warnings = servicesnapshot["warnings"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {warnings} warnings"), t.text.patch(t.panel));
        y += 1;
    }

    let phonenotify = &data["phonenotify"];
    if phonenotify.is_object() {
        line(buf, &mut y, tr("Phone alerts").into_owned(), t.bold.patch(t.panel));
        let line_text = phonenotify["line"].as_str().unwrap_or("");
        let quiet = phonenotify["quiet"].as_bool().unwrap_or(false);
        line(buf, &mut y, format!("{line_text} - quiet {quiet}"), t.text.patch(t.panel));
        y += 1;
    }

    let liveactivity = &data["liveactivity"];
    if liveactivity.is_object() {
        line(buf, &mut y, tr("Live activity").into_owned(), t.bold.patch(t.panel));
        let line_text = liveactivity["line"].as_str().unwrap_or("");
        let compact = liveactivity["compact"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - {compact}"), t.text.patch(t.panel));
        y += 1;
    }

    let notesummary = &data["notesummary"];
    if notesummary.is_object() {
        line(buf, &mut y, tr("Call summary").into_owned(), t.bold.patch(t.panel));
        let line_text = notesummary["line"].as_str().unwrap_or("");
        let parts = notesummary["parts"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {parts} parts"), t.text.patch(t.panel));
        y += 1;
    }

    let notecorrect = &data["notecorrect"];
    if notecorrect.is_object() {
        line(buf, &mut y, tr("Transcript fix").into_owned(), t.bold.patch(t.panel));
        let line_text = notecorrect["line"].as_str().unwrap_or("");
        let fixed = notecorrect["fixed"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {fixed} fixed"), t.text.patch(t.panel));
        y += 1;
    }

    let flowhistory = &data["flowhistory"];
    if flowhistory.is_object() {
        line(buf, &mut y, tr("Dictation history").into_owned(), t.bold.patch(t.panel));
        let line_text = flowhistory["line"].as_str().unwrap_or("");
        let days = flowhistory["days"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {days} days"), t.text.patch(t.panel));
        y += 1;
    }

    let cleanup = &data["cleanup"];
    if cleanup.is_object() {
        line(buf, &mut y, tr("Clean-up check").into_owned(), t.bold.patch(t.panel));
        let line_text = cleanup["line"].as_str().unwrap_or("");
        let model = cleanup["model"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - {model}"), t.text.patch(t.panel));
        y += 1;
    }

    let insightbars = &data["insightbars"];
    if insightbars.is_object() {
        line(buf, &mut y, tr("Daily chart").into_owned(), t.bold.patch(t.panel));
        let line_text = insightbars["line"].as_str().unwrap_or("");
        let peak = insightbars["peak"].as_u64().map_or_else(|| "-".to_owned(), |peak| peak.to_string());
        line(buf, &mut y, format!("{line_text} - peak {peak}"), t.text.patch(t.panel));
        y += 1;
    }

    let flowsettings = &data["flowsettings"];
    if flowsettings.is_object() {
        line(buf, &mut y, tr("Dictation settings").into_owned(), t.bold.patch(t.panel));
        let line_text = flowsettings["line"].as_str().unwrap_or("");
        let apps = flowsettings["apps"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {apps} apps"), t.text.patch(t.panel));
        y += 1;
    }

    let dictionary = &data["dictionary"];
    if dictionary.is_object() {
        line(buf, &mut y, tr("Dictionary").into_owned(), t.bold.patch(t.panel));
        let line_text = dictionary["line"].as_str().unwrap_or("");
        let useful = dictionary["useful"].as_bool().unwrap_or(false);
        line(buf, &mut y, format!("{line_text} - {}", if useful { "on" } else { "empty" }), t.text.patch(t.panel));
        y += 1;
    }

    let mochitroupe = &data["mochitroupe"];
    if mochitroupe.is_object() {
        line(buf, &mut y, tr("Mochi troupe").into_owned(), t.bold.patch(t.panel));
        let line_text = mochitroupe["line"].as_str().unwrap_or("");
        let walkers = mochitroupe["walkers"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {walkers} walkers"), t.text.patch(t.panel));
        y += 1;
    }

    let pillframe = &data["pillframe"];
    if pillframe.is_object() {
        line(buf, &mut y, tr("Pill frame").into_owned(), t.bold.patch(t.panel));
        let phase = pillframe["phase"].as_str().unwrap_or("");
        let width = pillframe["width"].as_f64().unwrap_or(0.0);
        let height = pillframe["height"].as_f64().unwrap_or(0.0);
        line(buf, &mut y, format!("{phase} - {width:.0}x{height:.0}"), t.text.patch(t.panel));
        y += 1;
    }

    let modeldownload = &data["modeldownload"];
    if modeldownload.is_object() {
        line(buf, &mut y, tr("Speech model").into_owned(), t.bold.patch(t.panel));
        let label = modeldownload["label"].as_str().unwrap_or("");
        let languages = modeldownload["languages"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{label} - {languages} langs"), t.text.patch(t.panel));
        y += 1;
    }

    let flowlanguages = &data["flowlanguages"];
    if flowlanguages.is_object() {
        line(buf, &mut y, tr("Translate to").into_owned(), t.bold.patch(t.panel));
        let chosen = flowlanguages["chosen"].as_str().unwrap_or("");
        let variants = flowlanguages["variants"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{chosen} - {variants} variants"), t.text.patch(t.panel));
        y += 1;
    }

    let voicemail = &data["voicemail"];
    if voicemail.is_object() {
        line(buf, &mut y, tr("Spoken mail").into_owned(), t.bold.patch(t.panel));
        let recipient = voicemail["recipient"].as_str().unwrap_or("");
        let file = voicemail["file"].as_str().unwrap_or("no file");
        line(buf, &mut y, format!("{recipient} - {file}"), t.text.patch(t.panel));
        y += 1;
    }

    let voicetopics = &data["voicetopics"];
    if voicetopics.is_object() {
        line(buf, &mut y, tr("Spoken question").into_owned(), t.bold.patch(t.panel));
        let label = voicetopics["label"].as_str().unwrap_or("");
        let question = voicetopics["question"].as_bool().unwrap_or(false);
        line(
            buf,
            &mut y,
            format!("{label} - {}", if question { "question" } else { "not a question" }),
            t.text.patch(t.panel),
        );
        y += 1;
    }

    let voiceanswer = &data["voiceanswer"];
    if voiceanswer.is_object() {
        line(buf, &mut y, tr("Spoken answer").into_owned(), t.bold.patch(t.panel));
        let service = voiceanswer["service"].as_str().unwrap_or("");
        let answer = voiceanswer["line"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{service} - {answer}"), t.text.patch(t.panel));
        y += 1;
    }

    let voicesettings = &data["voicesettings"];
    if voicesettings.is_object() {
        line(buf, &mut y, tr("Voice settings").into_owned(), t.bold.patch(t.panel));
        let line_text = voicesettings["line"].as_str().unwrap_or("");
        let mic = voicesettings["mic"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - mic {mic}"), t.text.patch(t.panel));
        y += 1;
    }

    let turnsnapshot = &data["turnsnapshot"];
    if turnsnapshot.is_object() {
        line(buf, &mut y, tr("Turn snapshot").into_owned(), t.bold.patch(t.panel));
        let line_text = turnsnapshot["line"].as_str().unwrap_or("");
        let failed = turnsnapshot["failed"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {failed} failed"), t.text.patch(t.panel));
        y += 1;
    }

    let voiceparse = &data["voiceparse"];
    if voiceparse.is_object() {
        line(buf, &mut y, tr("Spoken parse").into_owned(), t.bold.patch(t.panel));
        let line_text = voiceparse["line"].as_str().unwrap_or("");
        let words = voiceparse["words"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {words} words"), t.text.patch(t.panel));
        y += 1;
    }

    let voiceweb = &data["voiceweb"];
    if voiceweb.is_object() {
        line(buf, &mut y, tr("Web search").into_owned(), t.bold.patch(t.panel));
        let query = voiceweb["query"].as_str().unwrap_or("");
        let web = voiceweb["web"].as_bool().unwrap_or(false);
        line(buf, &mut y, format!("{query} - {}", if web { "web" } else { "command" }), t.text.patch(t.panel));
        y += 1;
    }

    let whatsappgateway = &data["whatsappgateway"];
    if whatsappgateway.is_object() {
        line(buf, &mut y, tr("WhatsApp gateway").into_owned(), t.bold.patch(t.panel));
        let name = whatsappgateway["name"].as_str().unwrap_or("");
        let media = whatsappgateway["media"].as_str().unwrap_or("none");
        let verified = whatsappgateway["verified"].as_bool().unwrap_or(false);
        line(
            buf,
            &mut y,
            format!("{name} - {media} - {}", if verified { "signed" } else { "unsigned" }),
            t.text.patch(t.panel),
        );
        y += 1;
    }

    let whatsapprest = &data["whatsapprest"];
    if whatsapprest.is_object() {
        line(buf, &mut y, tr("WhatsApp link").into_owned(), t.bold.patch(t.panel));
        let link = whatsapprest["link"].as_str().unwrap_or("");
        let version = whatsapprest["version"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{link} - {version}"), t.text.patch(t.panel));
        y += 1;
    }

    let hubpages = &data["hubpages"];
    if hubpages.is_object() {
        line(buf, &mut y, tr("Hub pages").into_owned(), t.bold.patch(t.panel));
        let line_text = hubpages["line"].as_str().unwrap_or("");
        let pages = hubpages["pages"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {pages} pages"), t.text.patch(t.panel));
        y += 1;
    }

    let phoneactions = &data["phoneactions"];
    if phoneactions.is_object() {
        line(buf, &mut y, tr("Phone tap").into_owned(), t.bold.patch(t.panel));
        let line_text = phoneactions["line"].as_str().unwrap_or("");
        let unlock = phoneactions["unlock"].as_bool().unwrap_or(false);
        line(buf, &mut y, format!("{line_text} - {}", if unlock { "unlock" } else { "quick" }), t.text.patch(t.panel));
        y += 1;
    }

    let chatpull = &data["chatpull"];
    if chatpull.is_object() {
        line(buf, &mut y, tr("Time pull").into_owned(), t.bold.patch(t.panel));
        let line_text = chatpull["line"].as_str().unwrap_or("");
        let settle = chatpull["settle"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - {settle}"), t.text.patch(t.panel));
        y += 1;
    }

    let applinks = &data["applinks"];
    if applinks.is_object() {
        line(buf, &mut y, tr("App links").into_owned(), t.bold.patch(t.panel));
        let line_text = applinks["line"].as_str().unwrap_or("");
        let sections = applinks["sections"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {sections} sections"), t.text.patch(t.panel));
        y += 1;
    }

    let typescale = &data["typescale"];
    if typescale.is_object() {
        line(buf, &mut y, tr("Type scale").into_owned(), t.bold.patch(t.panel));
        let line_text = typescale["line"].as_str().unwrap_or("");
        let variant = typescale["variant"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - {variant}"), t.text.patch(t.panel));
        y += 1;
    }

    let picturezoom = &data["picturezoom"];
    if picturezoom.is_object() {
        line(buf, &mut y, tr("Picture zoom").into_owned(), t.bold.patch(t.panel));
        let line_text = picturezoom["line"].as_str().unwrap_or("");
        let closes = picturezoom["closes"].as_bool().unwrap_or(false);
        line(buf, &mut y, format!("{line_text} - {}", if closes { "closes" } else { "stays" }), t.text.patch(t.panel));
        y += 1;
    }

    let humancheck = &data["humancheck"];
    if humancheck.is_object() {
        line(buf, &mut y, tr("Bot check").into_owned(), t.bold.patch(t.panel));
        let line_text = humancheck["line"].as_str().unwrap_or("");
        let broken = humancheck["broken"].as_bool().unwrap_or(false);
        line(buf, &mut y, format!("{line_text} - {}", if broken { "broken" } else { "ok" }), t.text.patch(t.panel));
        y += 1;
    }

    let messagereceipts = &data["messagereceipts"];
    if messagereceipts.is_object() {
        line(buf, &mut y, tr("Message receipts").into_owned(), t.bold.patch(t.panel));
        let line_text = messagereceipts["line"].as_str().unwrap_or("");
        let ticks = messagereceipts["ticks"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - {ticks}"), t.text.patch(t.panel));
        y += 1;
    }

    let chatlook = &data["chatlook"];
    if chatlook.is_object() {
        line(buf, &mut y, tr("Chat look").into_owned(), t.bold.patch(t.panel));
        let style = chatlook["style"].as_str().unwrap_or("");
        let chat_tone = chatlook["chatTone"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{style} - {chat_tone}"), t.text.patch(t.panel));
        y += 1;
    }

    let wallpaper = &data["wallpaper"];
    if wallpaper.is_object() {
        line(buf, &mut y, tr("Wallpaper").into_owned(), t.bold.patch(t.panel));
        let line_text = wallpaper["line"].as_str().unwrap_or("");
        let own = wallpaper["own"].as_bool().unwrap_or(false);
        line(buf, &mut y, format!("{line_text} - {}", if own { "own" } else { "shared" }), t.text.patch(t.panel));
        y += 1;
    }

    let canvascamera = &data["canvascamera"];
    if canvascamera.is_object() {
        line(buf, &mut y, tr("Canvas camera").into_owned(), t.bold.patch(t.panel));
        let line_text = canvascamera["line"].as_str().unwrap_or("");
        let dots = canvascamera["dots"].as_f64().unwrap_or(0.0);
        line(buf, &mut y, format!("{line_text} - {dots:.0}px dots"), t.text.patch(t.panel));
        y += 1;
    }

    let sheetcamera = &data["sheetcamera"];
    if sheetcamera.is_object() {
        line(buf, &mut y, tr("Sheet camera").into_owned(), t.bold.patch(t.panel));
        let line_text = sheetcamera["line"].as_str().unwrap_or("");
        let cols = sheetcamera["cols"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {cols} cols"), t.text.patch(t.panel));
        y += 1;
    }

    let serverplaces = &data["serverplaces"];
    if serverplaces.is_object() {
        line(buf, &mut y, tr("Servers").into_owned(), t.bold.patch(t.panel));
        let line_text = serverplaces["line"].as_str().unwrap_or("");
        let places = serverplaces["signedIn"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {places} places"), t.text.patch(t.panel));
        y += 1;
    }

    let conversations = &data["conversations"];
    if conversations.is_object() {
        line(buf, &mut y, tr("Conversations").into_owned(), t.bold.patch(t.panel));
        let line_text = conversations["line"].as_str().unwrap_or("");
        let unread = conversations["unread"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {unread} unread"), t.text.patch(t.panel));
        y += 1;
    }

    let skyfield = &data["skyfield"];
    if skyfield.is_object() {
        line(buf, &mut y, tr("Sky field").into_owned(), t.bold.patch(t.panel));
        let line_text = skyfield["line"].as_str().unwrap_or("");
        let tone = skyfield["webTone"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - tone {tone}"), t.text.patch(t.panel));
        y += 1;
    }

    let canvasboard = &data["canvasboard"];
    if canvasboard.is_object() {
        line(buf, &mut y, tr("Canvas board").into_owned(), t.bold.patch(t.panel));
        let line_text = canvasboard["line"].as_str().unwrap_or("");
        let points = canvasboard["stroke"]["points"].as_array().map_or(0, Vec::len) / 2;
        line(buf, &mut y, format!("{line_text} - {points} points"), t.text.patch(t.panel));
        y += 1;
    }

    let livetalk = &data["livetalk"];
    if livetalk.is_object() {
        line(buf, &mut y, tr("Live talk").into_owned(), t.bold.patch(t.panel));
        let line_text = livetalk["lineKey"].as_str().unwrap_or("");
        let agent = livetalk["agent"].as_str().unwrap_or("no agent");
        line(buf, &mut y, format!("{line_text} - {agent}"), t.text.patch(t.panel));
        y += 1;
    }

    let fileview = &data["fileview"];
    if fileview.is_object() {
        line(buf, &mut y, tr("File cards").into_owned(), t.bold.patch(t.panel));
        let line_text = fileview["line"].as_str().unwrap_or("");
        let tile = fileview["tile"]["width"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {tile}px tile"), t.text.patch(t.panel));
        y += 1;
    }

    let slidedeck = &data["slidedeck"];
    if slidedeck.is_object() {
        line(buf, &mut y, tr("Slide deck").into_owned(), t.bold.patch(t.panel));
        let line_text = slidedeck["line"].as_str().unwrap_or("");
        let start = slidedeck["start"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - starts at #{}", start + 1), t.text.patch(t.panel));
        y += 1;
    }

    let calendarpager = &data["calendarpager"];
    if calendarpager.is_object() {
        line(buf, &mut y, tr("Calendar pager").into_owned(), t.bold.patch(t.panel));
        let line_text = calendarpager["line"].as_str().unwrap_or("");
        let strip = calendarpager["strip"]["len"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {strip} strip"), t.text.patch(t.panel));
        y += 1;
    }

    let connectorgallery = &data["connectorgallery"];
    if connectorgallery.is_object() {
        line(buf, &mut y, tr("Connector gallery").into_owned(), t.bold.patch(t.panel));
        let line_text = connectorgallery["line"].as_str().unwrap_or("");
        let monogram = connectorgallery["monogram"].as_str().unwrap_or("?");
        line(buf, &mut y, format!("{line_text} - {monogram}"), t.text.patch(t.panel));
        y += 1;
    }

    let vaultshelf = &data["vaultshelf"];
    if vaultshelf.is_object() {
        line(buf, &mut y, tr("Vault shelf").into_owned(), t.bold.patch(t.panel));
        let line_text = vaultshelf["lineKey"].as_str().unwrap_or("");
        let listed = vaultshelf["listed"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {listed} listed"), t.text.patch(t.panel));
        y += 1;
    }

    let routineboard = &data["routineboard"];
    if routineboard.is_object() {
        line(buf, &mut y, tr("Routine board").into_owned(), t.bold.patch(t.panel));
        let line_text = routineboard["line"].as_str().unwrap_or("");
        let next = routineboard["next"]["kind"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - {next}"), t.text.patch(t.panel));
        y += 1;
    }

    let settingsboard = &data["settingsboard"];
    if settingsboard.is_object() {
        line(buf, &mut y, tr("Settings board").into_owned(), t.bold.patch(t.panel));
        let line_text = settingsboard["line"].as_str().unwrap_or("");
        let count = settingsboard["count"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {count} sections"), t.text.patch(t.panel));
        y += 1;
    }

    let chatrows = &data["chatrows"];
    if chatrows.is_object() {
        line(buf, &mut y, tr("Chat rows").into_owned(), t.bold.patch(t.panel));
        let line_text = chatrows["line"].as_str().unwrap_or("");
        let pins = chatrows["pins"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {pins} pins"), t.text.patch(t.panel));
        y += 1;
    }

    let yousky = &data["yousky"];
    if yousky.is_object() {
        line(buf, &mut y, tr("You sky").into_owned(), t.bold.patch(t.panel));
        let line_text = yousky["line"].as_str().unwrap_or("");
        let armed = yousky["armed"]["at"].as_bool().unwrap_or(false);
        line(buf, &mut y, format!("{line_text} - {}", if armed { "armed" } else { "resting" }), t.text.patch(t.panel));
        y += 1;
    }

    let dashboardboard = &data["dashboardboard"];
    if dashboardboard.is_object() {
        line(buf, &mut y, tr("Dashboard board").into_owned(), t.bold.patch(t.panel));
        let line_text = dashboardboard["line"].as_str().unwrap_or("");
        let phase = dashboardboard["phase"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - {phase}"), t.text.patch(t.panel));
        y += 1;
    }

    let videocontrols = &data["videocontrols"];
    if videocontrols.is_object() {
        line(buf, &mut y, tr("Video controls").into_owned(), t.bold.patch(t.panel));
        let line_text = videocontrols["line"].as_str().unwrap_or("");
        let rest = videocontrols["rest"].as_bool().unwrap_or(false);
        line(buf, &mut y, format!("{line_text} - {}", if rest { "resting" } else { "shown" }), t.text.patch(t.panel));
        y += 1;
    }

    let issueboard = &data["issueboard"];
    if issueboard.is_object() {
        line(buf, &mut y, tr("Issue board").into_owned(), t.bold.patch(t.panel));
        let line_text = issueboard["line"].as_str().unwrap_or("");
        let late = issueboard["late"].as_bool().unwrap_or(false);
        line(buf, &mut y, format!("{line_text} - {}", if late { "late" } else { "on time" }), t.text.patch(t.panel));
        y += 1;
    }

    let voicegesture = &data["voicegesture"];
    if voicegesture.is_object() {
        line(buf, &mut y, tr("Voice gesture").into_owned(), t.bold.patch(t.panel));
        let line_text = voicegesture["line"].as_str().unwrap_or("");
        let count = voicegesture["played"]["count"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {count} columns"), t.text.patch(t.panel));
        y += 1;
    }

    let codesessions = &data["codesessions"];
    if codesessions.is_object() {
        line(buf, &mut y, tr("Code sessions").into_owned(), t.bold.patch(t.panel));
        let line_text = codesessions["line"].as_str().unwrap_or("");
        let branch = codesessions["branch"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - {branch}"), t.text.patch(t.panel));
        y += 1;
    }

    let screenviewport = &data["screenviewport"];
    if screenviewport.is_object() {
        line(buf, &mut y, tr("Screen viewport").into_owned(), t.bold.patch(t.panel));
        let line_text = screenviewport["line"].as_str().unwrap_or("");
        let control = screenviewport["control"].as_f64().unwrap_or(0.0);
        line(buf, &mut y, format!("{line_text} - {control:.2} control"), t.text.patch(t.panel));
        y += 1;
    }

    let memberinvites = &data["memberinvites"];
    if memberinvites.is_object() {
        line(buf, &mut y, tr("Member invites").into_owned(), t.bold.patch(t.panel));
        let line_text = memberinvites["line"].as_str().unwrap_or("");
        let pending = memberinvites["pending"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {pending} pending"), t.text.patch(t.panel));
        y += 1;
    }

    let dockplaces = &data["dockplaces"];
    if dockplaces.is_object() {
        line(buf, &mut y, tr("Dock places").into_owned(), t.bold.patch(t.panel));
        let line_text = dockplaces["line"].as_str().unwrap_or("");
        let kind = dockplaces["places"]["here"]["kind"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - {kind}"), t.text.patch(t.panel));
        y += 1;
    }

    let reminders = &data["reminders"];
    if reminders.is_object() {
        line(buf, &mut y, tr("Reminders").into_owned(), t.bold.patch(t.panel));
        let line_text = reminders["line"].as_str().unwrap_or("");
        let quick = reminders["presets"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {quick} quick times"), t.text.patch(t.panel));
        y += 1;
    }

    let wiki = &data["wiki"];
    if wiki.is_object() {
        line(buf, &mut y, tr("Wiki").into_owned(), t.bold.patch(t.panel));
        let line_text = wiki["line"].as_str().unwrap_or("");
        let count = wiki["count"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {count} pages"), t.text.patch(t.panel));
        y += 1;
    }

    let constellation = &data["constellation"];
    if constellation.is_object() {
        line(buf, &mut y, tr("Constellation").into_owned(), t.bold.patch(t.panel));
        let line_text = constellation["line"].as_str().unwrap_or("");
        let stars = constellation["pages"]["stars"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {stars} stars"), t.text.patch(t.panel));
        y += 1;
    }

    let accountform = &data["accountform"];
    if accountform.is_object() {
        line(buf, &mut y, tr("Your account").into_owned(), t.bold.patch(t.panel));
        let line_text = accountform["line"].as_str().unwrap_or("");
        let issues = accountform["issues"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {issues} issues"), t.text.patch(t.panel));
        y += 1;
    }

    let colorpick = &data["colorpick"];
    if colorpick.is_object() {
        line(buf, &mut y, tr("Color picker").into_owned(), t.bold.patch(t.panel));
        let line_text = colorpick["line"].as_str().unwrap_or("");
        let top = colorpick["tiles"]["red"]["top"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - {top}"), t.text.patch(t.panel));
        y += 1;
    }

    let agentedit = &data["agentedit"];
    if agentedit.is_object() {
        line(buf, &mut y, tr("Agent editor").into_owned(), t.bold.patch(t.panel));
        let line_text = agentedit["line"].as_str().unwrap_or("");
        let first = agentedit["steps"]["first"].as_str().unwrap_or("ready");
        line(buf, &mut y, format!("{line_text} - {first}"), t.text.patch(t.panel));
        y += 1;
    }

    let dashboardkinds = &data["dashboardkinds"];
    if dashboardkinds.is_object() {
        line(buf, &mut y, tr("Dashboard kinds").into_owned(), t.bold.patch(t.panel));
        let line_text = dashboardkinds["line"].as_str().unwrap_or("");
        let cells = dashboardkinds["grid"]["cells"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {cells} cells"), t.text.patch(t.panel));
        y += 1;
    }

    let teamboard = &data["teamboard"];
    if teamboard.is_object() {
        line(buf, &mut y, tr("Team board").into_owned(), t.bold.patch(t.panel));
        let line_text = teamboard["line"].as_str().unwrap_or("");
        let rows = teamboard["rows"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {rows} rows"), t.text.patch(t.panel));
        y += 1;
    }

    let sheetedit = &data["sheetedit"];
    if sheetedit.is_object() {
        line(buf, &mut y, tr("Sheet editor").into_owned(), t.bold.patch(t.panel));
        let line_text = sheetedit["line"].as_str().unwrap_or("");
        let lines = sheetedit["segments"].as_array().map_or(0, Vec::len) / 4;
        line(buf, &mut y, format!("{line_text} - {lines} lines"), t.text.patch(t.panel));
        y += 1;
    }

    let devicenotices = &data["devicenotices"];
    if devicenotices.is_object() {
        line(buf, &mut y, tr("Device notices").into_owned(), t.bold.patch(t.panel));
        let line_text = devicenotices["line"].as_str().unwrap_or("");
        let hosts = devicenotices["devices"]["hosts"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {hosts} hosts"), t.text.patch(t.panel));
        y += 1;
    }

    let presence = &data["presence"];
    if presence.is_object() {
        line(buf, &mut y, tr("Presence").into_owned(), t.bold.patch(t.panel));
        let line_text = presence["line"].as_str().unwrap_or("");
        let working = presence["faces"]["working"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - {working}"), t.text.patch(t.panel));
        y += 1;
    }

    let docedit = &data["docedit"];
    if docedit.is_object() {
        line(buf, &mut y, tr("Document editor").into_owned(), t.bold.patch(t.panel));
        let line_text = docedit["line"].as_str().unwrap_or("");
        let numbers = docedit["blocks"]["numbers"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {numbers} numbers"), t.text.patch(t.panel));
        y += 1;
    }

    let liveroom = &data["liveroom"];
    if liveroom.is_object() {
        line(buf, &mut y, tr("Live room").into_owned(), t.bold.patch(t.panel));
        let line_text = liveroom["line"].as_str().unwrap_or("");
        let here = liveroom["here"]["shown"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {here} here"), t.text.patch(t.panel));
        y += 1;
    }

    let liveroutes = &data["liveroutes"];
    if liveroutes.is_object() {
        line(buf, &mut y, tr("Live routes").into_owned(), t.bold.patch(t.panel));
        let line_text = liveroutes["line"].as_str().unwrap_or("");
        let screens = liveroutes["screens"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {screens} screens"), t.text.patch(t.panel));
        y += 1;
    }

    let toolreview = &data["toolreview"];
    if toolreview.is_object() {
        line(buf, &mut y, tr("Tool review").into_owned(), t.bold.patch(t.panel));
        let line_text = toolreview["line"].as_str().unwrap_or("");
        let pending = toolreview["pending"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {pending} pending"), t.text.patch(t.panel));
        y += 1;
    }

    let chatpeek = &data["chatpeek"];
    if chatpeek.is_object() {
        line(buf, &mut y, tr("Chat peek").into_owned(), t.bold.patch(t.panel));
        let line_text = chatpeek["line"].as_str().unwrap_or("");
        let faces = chatpeek["team"]["wide"]["faces"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {faces} faces"), t.text.patch(t.panel));
        y += 1;
    }

    let waitingnow = &data["waitingnow"];
    if waitingnow.is_object() {
        line(buf, &mut y, tr("Waiting now").into_owned(), t.bold.patch(t.panel));
        let line_text = waitingnow["line"].as_str().unwrap_or("");
        let count = waitingnow["count"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {count} waiting"), t.text.patch(t.panel));
        y += 1;
    }

    let authinvites = &data["authinvites"];
    if authinvites.is_object() {
        line(buf, &mut y, tr("Invite links").into_owned(), t.bold.patch(t.panel));
        let line_text = authinvites["line"].as_str().unwrap_or("");
        let good = authinvites["tokens"]["good"].as_bool().unwrap_or(false);
        line(buf, &mut y, format!("{line_text} - {good}"), t.text.patch(t.panel));
        y += 1;
    }

    let chatsarrange = &data["chatsarrange"];
    if chatsarrange.is_object() {
        line(buf, &mut y, tr("Chats layout").into_owned(), t.bold.patch(t.panel));
        let line_text = chatsarrange["line"].as_str().unwrap_or("");
        let parts = chatsarrange["parsed"]["layout"]["order"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {parts} parts"), t.text.patch(t.panel));
        y += 1;
    }

    let teamlines = &data["teamlines"];
    if teamlines.is_object() {
        line(buf, &mut y, tr("Team lines").into_owned(), t.bold.patch(t.panel));
        let line_text = teamlines["line"].as_str().unwrap_or("");
        let working = teamlines["working"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {working} working"), t.text.patch(t.panel));
        y += 1;
    }

    let signinsteps = &data["signinsteps"];
    if signinsteps.is_object() {
        line(buf, &mut y, tr("Sign-in steps").into_owned(), t.bold.patch(t.panel));
        let line_text = signinsteps["line"].as_str().unwrap_or("");
        let threads = signinsteps["threads"]["working"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {threads} threads"), t.text.patch(t.panel));
        y += 1;
    }

    let pickersections = &data["pickersections"];
    if pickersections.is_object() {
        line(buf, &mut y, tr("Picker lists").into_owned(), t.bold.patch(t.panel));
        let line_text = pickersections["line"].as_str().unwrap_or("");
        let sections = pickersections["sections"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {sections} sections"), t.text.patch(t.panel));
        y += 1;
    }

    let missiontrack = &data["missiontrack"];
    if missiontrack.is_object() {
        line(buf, &mut y, tr("Mission track").into_owned(), t.bold.patch(t.panel));
        let line_text = missiontrack["line"].as_str().unwrap_or("");
        let waiting = missiontrack["mission"]["waiting"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {waiting} waiting"), t.text.patch(t.panel));
        y += 1;
    }

    let pixelstrips = &data["pixelstrips"];
    if pixelstrips.is_object() {
        line(buf, &mut y, tr("Pixel strips").into_owned(), t.bold.patch(t.panel));
        let line_text = pixelstrips["line"].as_str().unwrap_or("");
        let cells = pixelstrips["strip"]["cells"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {cells} cells"), t.text.patch(t.panel));
        y += 1;
    }

    let importphone = &data["importphone"];
    if importphone.is_object() {
        line(buf, &mut y, tr("Agent import").into_owned(), t.bold.patch(t.panel));
        let line_text = importphone["line"].as_str().unwrap_or("");
        let arrived = importphone["arrived"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {arrived} arrived"), t.text.patch(t.panel));
        y += 1;
    }

    let taskmanager = &data["taskmanager"];
    if taskmanager.is_object() {
        line(buf, &mut y, tr("Task manager").into_owned(), t.bold.patch(t.panel));
        let line_text = taskmanager["line"].as_str().unwrap_or("");
        let waiting = taskmanager["agent"]["waiting"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {waiting} waiting"), t.text.patch(t.panel));
        y += 1;
    }

    let approvalcard = &data["approvalcard"];
    if approvalcard.is_object() {
        line(buf, &mut y, tr("Approval card").into_owned(), t.bold.patch(t.panel));
        let line_text = approvalcard["lineText"].as_str().unwrap_or("");
        let waiting = approvalcard["scope"]["waiting"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {waiting} waiting"), t.text.patch(t.panel));
        y += 1;
    }

    let artifacts = &data["artifacts"];
    if artifacts.is_object() {
        line(buf, &mut y, tr("Artifact kinds").into_owned(), t.bold.patch(t.panel));
        let line_text = artifacts["line"].as_str().unwrap_or("");
        let added = artifacts["patch"]["counts"]["added"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - +{added}"), t.text.patch(t.panel));
        y += 1;
    }

    let liveblocks = &data["liveblocks"];
    if liveblocks.is_object() {
        line(buf, &mut y, tr("Live blocks").into_owned(), t.bold.patch(t.panel));
        let line_text = liveblocks["line"].as_str().unwrap_or("");
        let answered = liveblocks["poll"]["answered"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {answered} answered"), t.text.patch(t.panel));
        y += 1;
    }

    let fencedblocks = &data["fencedblocks"];
    if fencedblocks.is_object() {
        line(buf, &mut y, tr("Fenced blocks").into_owned(), t.bold.patch(t.panel));
        let line_text = fencedblocks["line"].as_str().unwrap_or("");
        let labels = fencedblocks["chart"]["labels"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {labels} labels"), t.text.patch(t.panel));
        y += 1;
    }

    let billingplans = &data["billingplans"];
    if billingplans.is_object() {
        line(buf, &mut y, tr("Billing plans").into_owned(), t.bold.patch(t.panel));
        let line_text = billingplans["lineText"].as_str().unwrap_or("");
        let holds = billingplans["holds"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {holds} holds"), t.text.patch(t.panel));
        y += 1;
    }

    let appshell = &data["appshell"];
    if appshell.is_object() {
        line(buf, &mut y, tr("App shell").into_owned(), t.bold.patch(t.panel));
        let line_text = appshell["line"].as_str().unwrap_or("");
        let pages = appshell["pages"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {pages} pages"), t.text.patch(t.panel));
        y += 1;
    }

    let chatnotices = &data["chatnotices"];
    if chatnotices.is_object() {
        line(buf, &mut y, tr("Chat notices").into_owned(), t.bold.patch(t.panel));
        let line_text = chatnotices["line"].as_str().unwrap_or("");
        let settled = chatnotices["settled"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {settled} settled"), t.text.patch(t.panel));
        y += 1;
    }

    let storagescopes = &data["storagescopes"];
    if storagescopes.is_object() {
        line(buf, &mut y, tr("Storage and scopes").into_owned(), t.bold.patch(t.panel));
        let line_text = storagescopes["line"].as_str().unwrap_or("");
        let granted = storagescopes["summary"]["granted"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {granted} granted"), t.text.patch(t.panel));
        y += 1;
    }

    let chatreach = &data["chatreach"];
    if chatreach.is_object() {
        line(buf, &mut y, tr("Chat reach").into_owned(), t.bold.patch(t.panel));
        let line_text = chatreach["line"].as_str().unwrap_or("");
        let reach = chatreach["reach"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {reach} reach"), t.text.patch(t.panel));
        y += 1;
    }

    let chatcomposer = &data["chatcomposer"];
    if chatcomposer.is_object() {
        line(buf, &mut y, tr("Composer").into_owned(), t.bold.patch(t.panel));
        let line_text = chatcomposer["line"].as_str().unwrap_or("");
        let parts = chatcomposer["parts"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {parts} parts"), t.text.patch(t.panel));
        y += 1;
    }

    let usagelimits = &data["usagelimits"];
    if usagelimits.is_object() {
        line(buf, &mut y, tr("Usage limits").into_owned(), t.bold.patch(t.panel));
        let line_text = usagelimits["line"].as_str().unwrap_or("");
        let percent = usagelimits["pause"]["percent"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {percent}%"), t.text.patch(t.panel));
        y += 1;
    }

    let approvalwords = &data["approvalwords"];
    if approvalwords.is_object() {
        line(buf, &mut y, tr("Approval details").into_owned(), t.bold.patch(t.panel));
        let line_text = approvalwords["line"].as_str().unwrap_or("");
        let values = approvalwords["values"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {values} values"), t.text.patch(t.panel));
        y += 1;
    }

    let errorfacts = &data["errorfacts"];
    if errorfacts.is_object() {
        line(buf, &mut y, tr("Error facts").into_owned(), t.bold.patch(t.panel));
        let line_text = errorfacts["line"].as_str().unwrap_or("");
        let unreachable = errorfacts["unreachable"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {unreachable} unreachable"), t.text.patch(t.panel));
        y += 1;
    }

    let machinesetup = &data["machinesetup"];
    if machinesetup.is_object() {
        line(buf, &mut y, tr("Computer setup").into_owned(), t.bold.patch(t.panel));
        let line_text = machinesetup["line"].as_str().unwrap_or("");
        let parts = machinesetup["storage"]["parts"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {parts} parts"), t.text.patch(t.panel));
        y += 1;
    }

    let listslimits = &data["listslimits"];
    if listslimits.is_object() {
        line(buf, &mut y, tr("Lists and limits").into_owned(), t.bold.patch(t.panel));
        let line_text = listslimits["line"].as_str().unwrap_or("");
        let mine = listslimits["owners"]["split"]["mine"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {mine} mine"), t.text.patch(t.panel));
        y += 1;
    }

    let auditrows = &data["auditrows"];
    if auditrows.is_object() {
        line(buf, &mut y, tr("Audit rows").into_owned(), t.bold.patch(t.panel));
        let line_text = auditrows["line"].as_str().unwrap_or("");
        let shows = auditrows["shows"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {shows} shows"), t.text.patch(t.panel));
        y += 1;
    }

    let skilllinks = &data["skilllinks"];
    if skilllinks.is_object() {
        line(buf, &mut y, tr("Skill links").into_owned(), t.bold.patch(t.panel));
        let line_text = skilllinks["line"].as_str().unwrap_or("");
        let changes = skilllinks["changes"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {changes} changes"), t.text.patch(t.panel));
        y += 1;
    }

    let computerentry = &data["computerentry"];
    if computerentry.is_object() {
        line(buf, &mut y, tr("Agent computer").into_owned(), t.bold.patch(t.panel));
        let line_text = computerentry["line"].as_str().unwrap_or("");
        let states = computerentry["entry"].as_object().map_or(0, |entry| entry.len());
        line(buf, &mut y, format!("{line_text} - {states} states"), t.text.patch(t.panel));
        y += 1;
    }

    let clientvitals = &data["clientvitals"];
    if clientvitals.is_object() {
        line(buf, &mut y, tr("Client vitals").into_owned(), t.bold.patch(t.panel));
        let line_text = clientvitals["line"].as_str().unwrap_or("");
        let measured = clientvitals["startup"]["measured"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {measured} phases"), t.text.patch(t.panel));
        y += 1;
    }

    let accesslevels = &data["accesslevels"];
    if accesslevels.is_object() {
        line(buf, &mut y, tr("Access levels").into_owned(), t.bold.patch(t.panel));
        let line_text = accesslevels["line"].as_str().unwrap_or("");
        let areas = accesslevels["areas"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {areas} areas"), t.text.patch(t.panel));
        y += 1;
    }

    let appclients = &data["appclients"];
    if appclients.is_object() {
        line(buf, &mut y, tr("App clients").into_owned(), t.bold.patch(t.panel));
        let line_text = appclients["line"].as_str().unwrap_or("");
        let groups = appclients["groups"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {groups} groups"), t.text.patch(t.panel));
        y += 1;
    }

    let agentwork = &data["agentwork"];
    if agentwork.is_object() {
        line(buf, &mut y, tr("Agent work").into_owned(), t.bold.patch(t.panel));
        let line_text = agentwork["lineText"].as_str().unwrap_or("");
        let states = agentwork["states"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {states} states"), t.text.patch(t.panel));
        y += 1;
    }

    let agentowners = &data["agentowners"];
    if agentowners.is_object() {
        line(buf, &mut y, tr("Agent owners").into_owned(), t.bold.patch(t.panel));
        let line_text = agentowners["line"].as_str().unwrap_or("");
        let roles = agentowners["roles"]["kept"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {roles} roles"), t.text.patch(t.panel));
        y += 1;
    }

    let approvalreview = &data["approvalreview"];
    if approvalreview.is_object() {
        line(buf, &mut y, tr("Approval review").into_owned(), t.bold.patch(t.panel));
        let line_text = approvalreview["line"].as_str().unwrap_or("");
        let actions = approvalreview["actions"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {actions} actions"), t.text.patch(t.panel));
        y += 1;
    }

    let machineoutages = &data["machineoutages"];
    if machineoutages.is_object() {
        line(buf, &mut y, tr("Machine outages").into_owned(), t.bold.patch(t.panel));
        let line_text = machineoutages["line"].as_str().unwrap_or("");
        let waiting = machineoutages["waiting"]["count"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {waiting} waiting"), t.text.patch(t.panel));
        y += 1;
    }

    let routineview = &data["routineview"];
    if routineview.is_object() {
        line(buf, &mut y, tr("Routine view").into_owned(), t.bold.patch(t.panel));
        let line_text = routineview["line"].as_str().unwrap_or("");
        let codes = routineview["runCodes"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {codes} codes"), t.text.patch(t.panel));
        y += 1;
    }

    let deletion = &data["deletion"];
    if deletion.is_object() {
        line(buf, &mut y, tr("Deletion").into_owned(), t.bold.patch(t.panel));
        let line_text = deletion["line"].as_str().unwrap_or("");
        let deletable = deletion["workspaces"]["deletable"]["count"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {deletable} deletable"), t.text.patch(t.panel));
        y += 1;
    }

    let computerqueue = &data["computerqueue"];
    if computerqueue.is_object() {
        line(buf, &mut y, tr("Computer queue").into_owned(), t.bold.patch(t.panel));
        let line_text = computerqueue["line"].as_str().unwrap_or("");
        let waiting = computerqueue["queue"]["waiting"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {waiting} waiting"), t.text.patch(t.panel));
        y += 1;
    }

    let agentbrain = &data["agentbrain"];
    if agentbrain.is_object() {
        line(buf, &mut y, tr("Agent brain").into_owned(), t.bold.patch(t.panel));
        let line_text = agentbrain["line"].as_str().unwrap_or("");
        let facts = agentbrain["facts"]["list"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {facts} facts"), t.text.patch(t.panel));
        y += 1;
    }

    let longwork = &data["longwork"];
    if longwork.is_object() {
        line(buf, &mut y, tr("Long work").into_owned(), t.bold.patch(t.panel));
        let line_text = longwork["line"].as_str().unwrap_or("");
        let rows = longwork["rows"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {rows} rows"), t.text.patch(t.panel));
        y += 1;
    }

    let righthand = &data["righthand"];
    if righthand.is_object() {
        line(buf, &mut y, tr("Right hand").into_owned(), t.bold.patch(t.panel));
        let line_text = righthand["line"].as_str().unwrap_or("");
        let groups = righthand["memory"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {groups} groups"), t.text.patch(t.panel));
        y += 1;
    }

    let onboarding = &data["onboarding"];
    if onboarding.is_object() {
        line(buf, &mut y, tr("Onboarding").into_owned(), t.bold.patch(t.panel));
        let line_text = onboarding["line"].as_str().unwrap_or("");
        let presets = onboarding["presets"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {presets} presets"), t.text.patch(t.panel));
        y += 1;
    }

    let rolesmatrix = &data["rolesmatrix"];
    if rolesmatrix.is_object() {
        line(buf, &mut y, tr("Roles").into_owned(), t.bold.patch(t.panel));
        let line_text = rolesmatrix["line"].as_str().unwrap_or("");
        let order = rolesmatrix["summary"]["order"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {order} roles"), t.text.patch(t.panel));
        y += 1;
    }

    let audience = &data["audience"];
    if audience.is_object() {
        line(buf, &mut y, tr("Audience").into_owned(), t.bold.patch(t.panel));
        let line_text = audience["line"].as_str().unwrap_or("");
        let mode = audience["private"]["mode"].as_str().unwrap_or("");
        let hidden = audience["hidden"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {mode} - {hidden} hidden"), t.text.patch(t.panel));
        y += 1;
    }

    let timeline = &data["timeline"];
    if timeline.is_object() {
        line(buf, &mut y, tr("Timeline").into_owned(), t.bold.patch(t.panel));
        let line_text = timeline["line"].as_str().unwrap_or("");
        let grouped = timeline["keys"]["grouped"].as_u64().unwrap_or(0);
        let quoted = timeline["keys"]["quoted"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {grouped} grouped - {quoted} quoted"), t.text.patch(t.panel));
        y += 1;
    }

    let threadranges = &data["threadranges"];
    if threadranges.is_object() {
        line(buf, &mut y, tr("Threads").into_owned(), t.bold.patch(t.panel));
        let line_text = threadranges["line"].as_str().unwrap_or("");
        let chips = threadranges["threads"]["chips"].as_array().map_or(0, Vec::len);
        let work = threadranges["threads"]["work"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {chips} chips - {work} working"), t.text.patch(t.panel));
        y += 1;
    }

    let voicenotes = &data["voicenotes"];
    if voicenotes.is_object() {
        line(buf, &mut y, tr("Voice notes").into_owned(), t.bold.patch(t.panel));
        let line_text = voicenotes["line"].as_str().unwrap_or("");
        let peaks = voicenotes["voice"]["peaks"].as_array().map_or(0, Vec::len);
        let max_ms = voicenotes["limits"]["maxMs"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {peaks} peaks - {max_ms} ms"), t.text.patch(t.panel));
        y += 1;
    }

    let quotepassages = &data["quotepassages"];
    if quotepassages.is_object() {
        line(buf, &mut y, tr("Quotes").into_owned(), t.bold.patch(t.panel));
        let line_text = quotepassages["line"].as_str().unwrap_or("");
        let max_quotes = quotepassages["limits"]["maxQuotes"].as_u64().unwrap_or(0);
        let characters = quotepassages["limits"]["chars"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {max_quotes} max - {characters} chars"), t.text.patch(t.panel));
        y += 1;
    }

    let channelrefs = &data["channelrefs"];
    if channelrefs.is_object() {
        line(buf, &mut y, tr("Channel refs").into_owned(), t.bold.patch(t.panel));
        let line_text = channelrefs["line"].as_str().unwrap_or("");
        let names = channelrefs["names"].as_array().map_or(0, Vec::len);
        let options = channelrefs["options"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {names} names - {options} options"), t.text.patch(t.panel));
        y += 1;
    }

    let linkpills = &data["linkpills"];
    if linkpills.is_object() {
        line(buf, &mut y, tr("Link pills").into_owned(), t.bold.patch(t.panel));
        let line_text = linkpills["line"].as_str().unwrap_or("");
        let services = linkpills["limits"]["services"].as_u64().unwrap_or(0);
        let pages = linkpills["limits"]["pages"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {services} services - {pages} pages"), t.text.patch(t.panel));
        y += 1;
    }

    let msgmarks = &data["msgmarks"];
    if msgmarks.is_object() {
        line(buf, &mut y, tr("Marks").into_owned(), t.bold.patch(t.panel));
        let line_text = msgmarks["line"].as_str().unwrap_or("");
        let unread = msgmarks["totals"]["all"].as_i64().unwrap_or(0);
        let waiting = msgmarks["threads"]["waiting"].as_i64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {unread} unread - {waiting} waiting"), t.text.patch(t.panel));
        y += 1;
    }

    let consultations = &data["consultations"];
    if consultations.is_object() {
        line(buf, &mut y, tr("Consultations").into_owned(), t.bold.patch(t.panel));
        let line_text = consultations["line"].as_str().unwrap_or("");
        let found = consultations["consultations"].as_array().map_or(0, Vec::len);
        let minutes = consultations["limits"]["minutes"].as_i64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {found} consulted - {minutes} min"), t.text.patch(t.panel));
        y += 1;
    }

    let chartspec = &data["chartspec"];
    if chartspec.is_object() {
        line(buf, &mut y, tr("Chart").into_owned(), t.bold.patch(t.panel));
        let line_text = chartspec["line"].as_str().unwrap_or("");
        let kind = chartspec["spec"]["kind"].as_str().unwrap_or("");
        let bars = chartspec["segments"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {kind} - {bars} bars"), t.text.patch(t.panel));
        y += 1;
    }

    let choicecards = &data["choicecards"];
    if choicecards.is_object() {
        line(buf, &mut y, tr("Choice card").into_owned(), t.bold.patch(t.panel));
        let line_text = choicecards["line"].as_str().unwrap_or("");
        let questions = choicecards["questions"].as_array().map_or(0, Vec::len);
        let step = choicecards["first"]["step"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {questions} questions - step {step}"), t.text.patch(t.panel));
        y += 1;
    }

    let recents = &data["recents"];
    if recents.is_object() {
        line(buf, &mut y, tr("Recents").into_owned(), t.bold.patch(t.panel));
        let line_text = recents["line"].as_str().unwrap_or("");
        let places = recents["places"].as_array().map_or(0, Vec::len);
        let load = recents["conversations"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{line_text} - {places} places - {load} to load"), t.text.patch(t.panel));
        y += 1;
    }

    let msglength = &data["msglength"];
    if msglength.is_object() {
        line(buf, &mut y, tr("Message length").into_owned(), t.bold.patch(t.panel));
        let line_text = msglength["line"].as_str().unwrap_or("");
        let max = msglength["limits"]["max"].as_i64().unwrap_or(0);
        let clipped = msglength["long"]["clipped"].as_i64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {max} max - {clipped} clipped"), t.text.patch(t.panel));
        y += 1;
    }

    let scopegroups = &data["scopegroups"];
    if scopegroups.is_object() {
        line(buf, &mut y, tr("Scopes").into_owned(), t.bold.patch(t.panel));
        let line_text = scopegroups["line"].as_str().unwrap_or("");
        let groups = scopegroups["groups"].as_array().map_or(0, Vec::len);
        let granted = scopegroups["summary"]["granted"].as_i64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {groups} groups - {granted} granted"), t.text.patch(t.panel));
        y += 1;
    }

    let guards = &data["guards"];
    if guards.is_object() {
        line(buf, &mut y, tr("Guards").into_owned(), t.bold.patch(t.panel));
        let line_text = guards["line"].as_str().unwrap_or("");
        let chars = guards["limits"]["proofChars"].as_u64().unwrap_or(0);
        let landing = guards["workspaces"]["landing"]["kind"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - {chars} chars - {landing}"), t.text.patch(t.panel));
        y += 1;
    }

    let tablecells = &data["tablecells"];
    if tablecells.is_object() {
        line(buf, &mut y, tr("Table").into_owned(), t.bold.patch(t.panel));
        let line_text = tablecells["line"].as_str().unwrap_or("");
        let kinds = tablecells["kinds"].as_array().map_or(0, Vec::len);
        let previewed = tablecells["limits"]["previewed"].as_bool().unwrap_or(false);
        line(buf, &mut y, format!("{line_text} - {kinds} columns - previewed {previewed}"), t.text.patch(t.panel));
        y += 1;
    }

    let msrefs = &data["msrefs"];
    if msrefs.is_object() {
        line(buf, &mut y, tr("Message refs").into_owned(), t.bold.patch(t.panel));
        let line_text = msrefs["line"].as_str().unwrap_or("");
        let keys = msrefs["keys"].as_array().map_or(0, Vec::len);
        let media = msrefs["reply"]["media"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{line_text} - {keys} keys - {media}"), t.text.patch(t.panel));
        y += 1;
    }

    let retries = &data["retries"];
    if retries.is_object() {
        line(buf, &mut y, tr("Retries").into_owned(), t.bold.patch(t.panel));
        let line_text = retries["line"].as_str().unwrap_or("");
        let steps = retries["steps"].as_array().map_or(0, Vec::len);
        let busy = retries["limits"]["busy"].as_i64().unwrap_or(0);
        line(buf, &mut y, format!("{line_text} - {steps} steps - {busy} tries"), t.text.patch(t.panel));
        y += 1;
    }

    let powerlid = &data["powerlid"];
    if powerlid.is_object() {
        line(buf, &mut y, tr("Power").into_owned(), t.bold.patch(t.panel));
        let headline = powerlid["headline"].as_str().unwrap_or("");
        let state = powerlid["state"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {state}"), t.text.patch(t.panel));
        y += 1;
    }

    let tailnet = &data["tailnet"];
    if tailnet.is_object() {
        line(buf, &mut y, tr("Tailnet").into_owned(), t.bold.patch(t.panel));
        let headline = tailnet["headline"].as_str().unwrap_or("");
        let hosts = tailnet["hosts"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} · {hosts} hosts"), t.text.patch(t.panel));
        y += 1;
    }

    let freeday = &data["freeday"];
    if freeday.is_object() {
        line(buf, &mut y, tr("Free day").into_owned(), t.bold.patch(t.panel));
        let headline = freeday["headline"].as_str().unwrap_or("");
        let state = freeday["state"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {state}"), t.text.patch(t.panel));
        y += 1;
    }

    let teachsteps = &data["teachsteps"];
    if teachsteps.is_object() {
        line(buf, &mut y, tr("Teach mode").into_owned(), t.bold.patch(t.panel));
        let headline = teachsteps["headline"].as_str().unwrap_or("");
        let steps = teachsteps["steps"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} · {steps} steps"), t.text.patch(t.panel));
        y += 1;
    }

    let agentprofiles = &data["agentprofiles"];
    if agentprofiles.is_object() {
        line(buf, &mut y, tr("Agent profiles").into_owned(), t.bold.patch(t.panel));
        let headline = agentprofiles["headline"].as_str().unwrap_or("");
        let profiles = agentprofiles["profiles"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} · {profiles} profiles"), t.text.patch(t.panel));
        y += 1;
    }

    let msgsearch = &data["msgsearch"];
    if msgsearch.is_object() {
        line(buf, &mut y, tr("Chat search").into_owned(), t.bold.patch(t.panel));
        let headline = msgsearch["headline"].as_str().unwrap_or("");
        let hits = msgsearch["hits"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} · {hits} hits"), t.text.patch(t.panel));
        y += 1;
    }

    let voicetext = &data["voicetext"];
    if voicetext.is_object() {
        line(buf, &mut y, tr("Voice text").into_owned(), t.bold.patch(t.panel));
        let headline = voicetext["headline"].as_str().unwrap_or("");
        let words = voicetext["words"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} · {words} words"), t.text.patch(t.panel));
        y += 1;
    }

    let docblocks = &data["docblocks"];
    if docblocks.is_object() {
        line(buf, &mut y, tr("Document blocks").into_owned(), t.bold.patch(t.panel));
        let headline = docblocks["headline"].as_str().unwrap_or("");
        let blocks = docblocks["blocks"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} · {blocks} blocks"), t.text.patch(t.panel));
        y += 1;
    }

    let slidelayout = &data["slidelayout"];
    if slidelayout.is_object() {
        line(buf, &mut y, tr("Slide layout").into_owned(), t.bold.patch(t.panel));
        let headline = slidelayout["headline"].as_str().unwrap_or("");
        let kind = slidelayout["kind"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {kind}"), t.text.patch(t.panel));
        y += 1;
    }

    let sidethreads = &data["sidethreads"];
    if sidethreads.is_object() {
        line(buf, &mut y, tr("Side threads").into_owned(), t.bold.patch(t.panel));
        let headline = sidethreads["headline"].as_str().unwrap_or("");
        let live = sidethreads["live"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} · {live} live"), t.text.patch(t.panel));
        y += 1;
    }

    let docsheets = &data["docsheets"];
    if docsheets.is_object() {
        line(buf, &mut y, tr("Document sheets").into_owned(), t.bold.patch(t.panel));
        let headline = docsheets["headline"].as_str().unwrap_or("");
        let sheets = docsheets["sheets"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} · {sheets} sheets"), t.text.patch(t.panel));
        y += 1;
    }

    let worknotes = &data["worknotes"];
    if worknotes.is_object() {
        line(buf, &mut y, tr("Work notes").into_owned(), t.bold.patch(t.panel));
        let headline = worknotes["headline"].as_str().unwrap_or("");
        let sent = worknotes["sent"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} · {sent} sent"), t.text.patch(t.panel));
        y += 1;
    }

    let docmake = &data["docmake"];
    if docmake.is_object() {
        line(buf, &mut y, tr("Documents").into_owned(), t.bold.patch(t.panel));
        let headline = docmake["headline"].as_str().unwrap_or("");
        let made = docmake["made"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} · {made} made"), t.text.patch(t.panel));
        y += 1;
    }

    let todaydigest = &data["todaydigest"];
    if todaydigest.is_object() {
        line(buf, &mut y, tr("Morning digest").into_owned(), t.bold.patch(t.panel));
        let headline = todaydigest["headline"].as_str().unwrap_or("");
        let needs = todaydigest["needs"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} · {needs} need you"), t.text.patch(t.panel));
        y += 1;
    }

    let handoffs = &data["handoffs"];
    if handoffs.is_object() {
        line(buf, &mut y, tr("Hand-offs").into_owned(), t.bold.patch(t.panel));
        let headline = handoffs["headline"].as_str().unwrap_or("");
        let hops = handoffs["hops"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} · {hops} hops"), t.text.patch(t.panel));
        y += 1;
    }

    let chatgoals = &data["chatgoals"];
    if chatgoals.is_object() {
        line(buf, &mut y, tr("Chat goals").into_owned(), t.bold.patch(t.panel));
        let headline = chatgoals["headline"].as_str().unwrap_or("");
        let percent = chatgoals["percent"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} · {percent}%"), t.text.patch(t.panel));
        y += 1;
    }

    let usagesources = &data["usagesources"];
    if usagesources.is_object() {
        line(buf, &mut y, tr("Usage sources").into_owned(), t.bold.patch(t.panel));
        let headline = usagesources["headline"].as_str().unwrap_or("");
        let sources = usagesources["sources"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} · {sources} sources"), t.text.patch(t.panel));
        y += 1;
    }

    let usagedb = &data["usagedb"];
    if usagedb.is_object() {
        line(buf, &mut y, tr("Usage databases").into_owned(), t.bold.patch(t.panel));
        let headline = usagedb["headline"].as_str().unwrap_or("");
        let rows = usagedb["rows"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} · {rows} rows"), t.text.patch(t.panel));
        y += 1;
    }

    let usagelogs = &data["usagelogs"];
    if usagelogs.is_object() {
        line(buf, &mut y, tr("Usage logs").into_owned(), t.bold.patch(t.panel));
        let headline = usagelogs["headline"].as_str().unwrap_or("");
        let models = usagelogs["models"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} · {models} models"), t.text.patch(t.panel));
        y += 1;
    }

    let phonepush = &data["phonepush"];
    if phonepush.is_object() {
        line(buf, &mut y, tr("Phone push").into_owned(), t.bold.patch(t.panel));
        let headline = phonepush["headline"].as_str().unwrap_or("");
        let devices = phonepush["devices"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} · {devices} devices"), t.text.patch(t.panel));
        y += 1;
    }

    let osnotices = &data["osnotices"];
    if osnotices.is_object() {
        line(buf, &mut y, tr("Notifications").into_owned(), t.bold.patch(t.panel));
        let headline = osnotices["headline"].as_str().unwrap_or("");
        let access = osnotices["access"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {access}"), t.text.patch(t.panel));
        y += 1;
    }

    let loginscopes = &data["loginscopes"];
    if loginscopes.is_object() {
        line(buf, &mut y, tr("Logins").into_owned(), t.bold.patch(t.panel));
        let headline = loginscopes["headline"].as_str().unwrap_or("");
        let scope = loginscopes["scope"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {scope}"), t.text.patch(t.panel));
        y += 1;
    }

    let planlimits = &data["planlimits"];
    if planlimits.is_object() {
        line(buf, &mut y, tr("Plan limits").into_owned(), t.bold.patch(t.panel));
        let headline = planlimits["headline"].as_str().unwrap_or("");
        let windows = planlimits["windows"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} · {windows} windows"), t.text.patch(t.panel));
        y += 1;
    }

    let filestore = &data["filestore"];
    if filestore.is_object() {
        line(buf, &mut y, tr("Files").into_owned(), t.bold.patch(t.panel));
        let headline = filestore["headline"].as_str().unwrap_or("");
        let count = filestore["files"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} · {count} files"), t.text.patch(t.panel));
        y += 1;
    }

    let skilllibrary = &data["skilllibrary"];
    if skilllibrary.is_object() {
        line(buf, &mut y, tr("Skills").into_owned(), t.bold.patch(t.panel));
        let headline = skilllibrary["headline"].as_str().unwrap_or("");
        let slug = skilllibrary["slug"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {slug}"), t.text.patch(t.panel));
        y += 1;
    }

    let acpregistry = &data["acpregistry"];
    if acpregistry.is_object() {
        line(buf, &mut y, tr("ACP registry").into_owned(), t.bold.patch(t.panel));
        let headline = acpregistry["headline"].as_str().unwrap_or("");
        let kind = acpregistry["kind"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {kind}"), t.text.patch(t.panel));
        y += 1;
    }

    let agentcursor = &data["agentcursor"];
    if agentcursor.is_object() {
        line(buf, &mut y, tr("Agent cursor").into_owned(), t.bold.patch(t.panel));
        let headline = agentcursor["headline"].as_str().unwrap_or("");
        let support = agentcursor["support"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {support}"), t.text.patch(t.panel));
        y += 1;
    }

    let telegramshared = &data["telegramshared"];
    if telegramshared.is_object() {
        line(buf, &mut y, tr("Telegram").into_owned(), t.bold.patch(t.panel));
        let headline = telegramshared["headline"].as_str().unwrap_or("");
        let channels = telegramshared["channels"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} · {channels} channels"), t.text.patch(t.panel));
        y += 1;
    }

    let botbundle = &data["botbundle"];
    if botbundle.is_object() {
        line(buf, &mut y, tr("Bot bundle").into_owned(), t.bold.patch(t.panel));
        let headline = botbundle["headline"].as_str().unwrap_or("");
        let files = botbundle["files"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} · {files} files"), t.text.patch(t.panel));
        y += 1;
    }

    let backupfile = &data["backupfile"];
    if backupfile.is_object() {
        line(buf, &mut y, tr("Backup file").into_owned(), t.bold.patch(t.panel));
        let headline = backupfile["headline"].as_str().unwrap_or("");
        let frames = backupfile["frames"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} · {frames} frames"), t.text.patch(t.panel));
        y += 1;
    }

    let backups = &data["backups"];
    if backups.is_object() {
        line(buf, &mut y, tr("Backups").into_owned(), t.bold.patch(t.panel));
        let headline = backups["headline"].as_str().unwrap_or("");
        let picked = backups["picked"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {picked}"), t.text.patch(t.panel));
        y += 1;
    }

    let botscreens = &data["botscreens"];
    if botscreens.is_object() {
        line(buf, &mut y, tr("Bot screens").into_owned(), t.bold.patch(t.panel));
        let headline = botscreens["headline"].as_str().unwrap_or("");
        let screens = botscreens["screens"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} · {screens} screens"), t.text.patch(t.panel));
        y += 1;
    }

    let agentsetup = &data["agentsetup"];
    if agentsetup.is_object() {
        line(buf, &mut y, tr("Agent setup").into_owned(), t.bold.patch(t.panel));
        let headline = agentsetup["headline"].as_str().unwrap_or("");
        let state = agentsetup["state"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {state}"), t.text.patch(t.panel));
        y += 1;
    }

    let agentinput = &data["agentinput"];
    if agentinput.is_object() {
        line(buf, &mut y, tr("Agent input").into_owned(), t.bold.patch(t.panel));
        let headline = agentinput["headline"].as_str().unwrap_or("");
        let kind = agentinput["kind"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {kind}"), t.text.patch(t.panel));
        y += 1;
    }

    let characters = &data["characters"];
    if characters.is_object() {
        line(buf, &mut y, tr("Characters").into_owned(), t.bold.patch(t.panel));
        let headline = characters["headline"].as_str().unwrap_or("");
        let count = characters["count"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} · {count} characters"), t.text.patch(t.panel));
        y += 1;
    }

    let updateresume = &data["updateresume"];
    if updateresume.is_object() {
        line(buf, &mut y, tr("Update resume").into_owned(), t.bold.patch(t.panel));
        let headline = updateresume["headline"].as_str().unwrap_or("");
        let verdict = updateresume["verdict"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {verdict}"), t.text.patch(t.panel));
        y += 1;
    }

    let appupdate = &data["appupdate"];
    if appupdate.is_object() {
        line(buf, &mut y, tr("App update").into_owned(), t.bold.patch(t.panel));
        let headline = appupdate["headline"].as_str().unwrap_or("");
        let state = appupdate["state"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {state}"), t.text.patch(t.panel));
        y += 1;
    }

    let cloudexport = &data["cloudexport"];
    if cloudexport.is_object() {
        line(buf, &mut y, tr("Cloud export").into_owned(), t.bold.patch(t.panel));
        let headline = cloudexport["headline"].as_str().unwrap_or("");
        let entries = cloudexport["entries"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} · {entries} entries"), t.text.patch(t.panel));
        y += 1;
    }

    let mochigeometry = &data["mochigeometry"];
    if mochigeometry.is_object() {
        line(buf, &mut y, tr("Mochi geometry").into_owned(), t.bold.patch(t.panel));
        let headline = mochigeometry["headline"].as_str().unwrap_or("");
        let eyes = mochigeometry["eyes"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} · {eyes} eyes"), t.text.patch(t.panel));
        y += 1;
    }

    let devicelogin = &data["devicelogin"];
    if devicelogin.is_object() {
        line(buf, &mut y, tr("Device login").into_owned(), t.bold.patch(t.panel));
        let headline = devicelogin["headline"].as_str().unwrap_or("");
        let code = devicelogin["code"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {code}"), t.text.patch(t.panel));
        y += 1;
    }

    let appsdir = &data["appsdir"];
    if appsdir.is_object() {
        line(buf, &mut y, tr("Apps directory").into_owned(), t.bold.patch(t.panel));
        let headline = appsdir["headline"].as_str().unwrap_or("");
        let reason = appsdir["reason"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {reason}"), t.text.patch(t.panel));
        y += 1;
    }

    let cloudpages = &data["cloudpages"];
    if cloudpages.is_object() {
        line(buf, &mut y, tr("Cloud pages").into_owned(), t.bold.patch(t.panel));
        let headline = cloudpages["headline"].as_str().unwrap_or("");
        let hash = cloudpages["hash"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {hash}"), t.text.patch(t.panel));
        y += 1;
    }

    let cloudfiles = &data["cloudfiles"];
    if cloudfiles.is_object() {
        line(buf, &mut y, tr("Cloud files").into_owned(), t.bold.patch(t.panel));
        let headline = cloudfiles["headline"].as_str().unwrap_or("");
        let size = cloudfiles["size"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {size}"), t.text.patch(t.panel));
        y += 1;
    }

    let analytics = &data["analytics"];
    if analytics.is_object() {
        line(buf, &mut y, tr("Analytics").into_owned(), t.bold.patch(t.panel));
        let headline = analytics["headline"].as_str().unwrap_or("");
        let queued = analytics["queued"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} · {queued} queued"), t.text.patch(t.panel));
        y += 1;
    }

    let credit = &data["credit"];
    if credit.is_object() {
        line(buf, &mut y, tr("Launch credit").into_owned(), t.bold.patch(t.panel));
        let headline = credit["headline"].as_str().unwrap_or("");
        let line_text = credit["line"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {line_text}"), t.text.patch(t.panel));
        y += 1;
    }

    let mailplan = &data["mailplan"];
    if mailplan.is_object() {
        line(buf, &mut y, tr("Mail plan").into_owned(), t.bold.patch(t.panel));
        let headline = mailplan["headline"].as_str().unwrap_or("");
        let status = mailplan["status"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {status}"), t.text.patch(t.panel));
        y += 1;
    }

    let ogg = &data["ogg"];
    if ogg.is_object() {
        line(buf, &mut y, tr("Ogg/Opus").into_owned(), t.bold.patch(t.panel));
        let headline = ogg["headline"].as_str().unwrap_or("");
        let pages = ogg["pages"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} · {pages} pages"), t.text.patch(t.panel));
        y += 1;
    }

    let cloudcache = &data["cloudcache"];
    if cloudcache.is_object() {
        line(buf, &mut y, tr("Cloud cache").into_owned(), t.bold.patch(t.panel));
        let headline = cloudcache["headline"].as_str().unwrap_or("");
        let file = cloudcache["file"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {file}"), t.text.patch(t.panel));
        y += 1;
    }

    let diffcard = &data["diffcard"];
    if diffcard.is_object() {
        line(buf, &mut y, tr("Diff card").into_owned(), t.bold.patch(t.panel));
        let headline = diffcard["headline"].as_str().unwrap_or("");
        let lines = diffcard["lines"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} · {lines} lines"), t.text.patch(t.panel));
        y += 1;
    }

    let authreturn = &data["authreturn"];
    if authreturn.is_object() {
        line(buf, &mut y, tr("Auth return").into_owned(), t.bold.patch(t.panel));
        let headline = authreturn["headline"].as_str().unwrap_or("");
        let path = authreturn["path"].as_str().unwrap_or("/");
        line(buf, &mut y, format!("{headline} · {path}"), t.text.patch(t.panel));
        y += 1;
    }

    let pcmaudio = &data["pcmaudio"];
    if pcmaudio.is_object() {
        line(buf, &mut y, tr("PCM audio").into_owned(), t.bold.patch(t.panel));
        let headline = pcmaudio["headline"].as_str().unwrap_or("");
        let rate = pcmaudio["rate"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} · {rate} Hz"), t.text.patch(t.panel));
        y += 1;
    }

    let mcpbridge = &data["mcpbridge"];
    if mcpbridge.is_object() {
        line(buf, &mut y, tr("MCP bridge").into_owned(), t.bold.patch(t.panel));
        let headline = mcpbridge["headline"].as_str().unwrap_or("");
        let line_text = mcpbridge["line"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {line_text}"), t.text.patch(t.panel));
        y += 1;
    }

    let appaccounts = &data["appaccounts"];
    if appaccounts.is_object() {
        line(buf, &mut y, tr("App accounts").into_owned(), t.bold.patch(t.panel));
        let headline = appaccounts["headline"].as_str().unwrap_or("");
        let text = appaccounts["text"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {text}"), t.text.patch(t.panel));
        y += 1;
    }

    let liveframes = &data["liveframes"];
    if liveframes.is_object() {
        line(buf, &mut y, tr("Live frames").into_owned(), t.bold.patch(t.panel));
        let headline = liveframes["headline"].as_str().unwrap_or("");
        let line_text = liveframes["line"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {line_text}"), t.text.patch(t.panel));
        y += 1;
    }

    let calendardetail = &data["calendardetail"];
    if calendardetail.is_object() {
        line(buf, &mut y, tr("Calendar detail").into_owned(), t.bold.patch(t.panel));
        let headline = calendardetail["headline"].as_str().unwrap_or("");
        let day = calendardetail["day"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {day}"), t.text.patch(t.panel));
        y += 1;
    }

    let whatsnewview = &data["whatsnewview"];
    if whatsnewview.is_object() {
        line(buf, &mut y, tr("What's new").into_owned(), t.bold.patch(t.panel));
        let headline = whatsnewview["headline"].as_str().unwrap_or("");
        let stat = whatsnewview["stat"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {stat}"), t.text.patch(t.panel));
        y += 1;
    }

    let forgecard = &data["forgecard"];
    if forgecard.is_object() {
        line(buf, &mut y, tr("Forge card").into_owned(), t.bold.patch(t.panel));
        let headline = forgecard["headline"].as_str().unwrap_or("");
        let section = forgecard["section"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {section}"), t.text.patch(t.panel));
        y += 1;
    }

    let integrationcards = &data["integrationcards"];
    if integrationcards.is_object() {
        line(buf, &mut y, tr("Integration cards").into_owned(), t.bold.patch(t.panel));
        let headline = integrationcards["headline"].as_str().unwrap_or("");
        let label = integrationcards["label"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {label}"), t.text.patch(t.panel));
        y += 1;
    }

    let flow = &data["flow"];
    if flow.is_object() {
        line(buf, &mut y, tr("Flow").into_owned(), t.bold.patch(t.panel));
        let headline = flow["headline"].as_str().unwrap_or("");
        let clock = flow["clock"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {clock}"), t.text.patch(t.panel));
        y += 1;
    }

    let viewrules = &data["viewrules"];
    if viewrules.is_object() {
        line(buf, &mut y, tr("View rules").into_owned(), t.bold.patch(t.panel));
        let headline = viewrules["headline"].as_str().unwrap_or("");
        let line_text = viewrules["line"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {line_text}"), t.text.patch(t.panel));
        y += 1;
    }

    let desktopframes = &data["desktopframes"];
    if desktopframes.is_object() {
        line(buf, &mut y, tr("Desktop frames").into_owned(), t.bold.patch(t.panel));
        let headline = desktopframes["headline"].as_str().unwrap_or("");
        let awake = desktopframes["awake"].as_f64().unwrap_or(0.0);
        line(buf, &mut y, format!("{headline} · {awake:.1}ms"), t.text.patch(t.panel));
        y += 1;
    }

    let hubthemes = &data["hubthemes"];
    if hubthemes.is_object() {
        line(buf, &mut y, tr("Hub themes").into_owned(), t.bold.patch(t.panel));
        let headline = hubthemes["headline"].as_str().unwrap_or("");
        let color = hubthemes["color"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {color}"), t.text.patch(t.panel));
        y += 1;
    }

    let fonts = &data["fonts"];
    if fonts.is_object() {
        line(buf, &mut y, tr("Fonts").into_owned(), t.bold.patch(t.panel));
        let headline = fonts["headline"].as_str().unwrap_or("");
        let script = fonts["script"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {script}"), t.text.patch(t.panel));
        y += 1;
    }

    let uploadcanvas = &data["uploadcanvas"];
    if uploadcanvas.is_object() {
        line(buf, &mut y, tr("Upload canvas").into_owned(), t.bold.patch(t.panel));
        let headline = uploadcanvas["headline"].as_str().unwrap_or("");
        let button = uploadcanvas["button"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {button}"), t.text.patch(t.panel));
        y += 1;
    }

    let planpills = &data["planpills"];
    if planpills.is_object() {
        line(buf, &mut y, tr("Plan pills").into_owned(), t.bold.patch(t.panel));
        let headline = planpills["headline"].as_str().unwrap_or("");
        let mode = planpills["mode"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {mode}"), t.text.patch(t.panel));
        y += 1;
    }

    let minibots = &data["minibots"];
    if minibots.is_object() {
        line(buf, &mut y, tr("Mini bots").into_owned(), t.bold.patch(t.panel));
        let headline = minibots["headline"].as_str().unwrap_or("");
        let state = minibots["state"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {state}"), t.text.patch(t.panel));
        y += 1;
    }

    let ticker = &data["ticker"];
    if ticker.is_object() {
        line(buf, &mut y, tr("Ticker").into_owned(), t.bold.patch(t.panel));
        let headline = ticker["headline"].as_str().unwrap_or("");
        let queue = ticker["queue"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} · {queue}"), t.text.patch(t.panel));
        y += 1;
    }

    let recapphone = &data["recapphone"];
    if recapphone.is_object() {
        line(buf, &mut y, tr("Phone recap").into_owned(), t.bold.patch(t.panel));
        let headline = recapphone["headline"].as_str().unwrap_or("");
        let agent = recapphone["agent"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {agent}"), t.text.patch(t.panel));
        y += 1;
    }

    let sharecard = &data["sharecard"];
    if sharecard.is_object() {
        line(buf, &mut y, tr("Share card").into_owned(), t.bold.patch(t.panel));
        let headline = sharecard["headline"].as_str().unwrap_or("");
        let line_text = sharecard["line"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {line_text}"), t.text.patch(t.panel));
        y += 1;
    }

    let frames = &data["frames"];
    if frames.is_object() {
        line(buf, &mut y, tr("Frames").into_owned(), t.bold.patch(t.panel));
        let headline = frames["headline"].as_str().unwrap_or("");
        let gate = frames["gate"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {gate}"), t.text.patch(t.panel));
        y += 1;
    }

    let sounds = &data["sounds"];
    if sounds.is_object() {
        line(buf, &mut y, tr("Sounds").into_owned(), t.bold.patch(t.panel));
        let headline = sounds["headline"].as_str().unwrap_or("");
        let file = sounds["file"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {file}"), t.text.patch(t.panel));
        y += 1;
    }

    let subscriptions = &data["subscriptions"];
    if subscriptions.is_object() {
        line(buf, &mut y, tr("Subscriptions").into_owned(), t.bold.patch(t.panel));
        let headline = subscriptions["headline"].as_str().unwrap_or("");
        let chip = subscriptions["chip"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {chip}"), t.text.patch(t.panel));
        y += 1;
    }

    let uploadseq = &data["uploadseq"];
    if uploadseq.is_object() {
        line(buf, &mut y, tr("Upload sequence").into_owned(), t.bold.patch(t.panel));
        let headline = uploadseq["headline"].as_str().unwrap_or("");
        let phase = uploadseq["phase"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {phase}"), t.text.patch(t.panel));
        y += 1;
    }

    let keycombos = &data["keycombos"];
    if keycombos.is_object() {
        line(buf, &mut y, tr("Key combos").into_owned(), t.bold.patch(t.panel));
        let headline = keycombos["headline"].as_str().unwrap_or("");
        let combo = keycombos["combo"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {combo}"), t.text.patch(t.panel));
        y += 1;
    }

    let calendar = &data["calendar"];
    if calendar.is_object() {
        line(buf, &mut y, tr("Calendar").into_owned(), t.bold.patch(t.panel));
        let headline = calendar["headline"].as_str().unwrap_or("");
        let next = calendar["next"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {next}"), t.text.patch(t.panel));
        y += 1;
    }

    let pillcolors = &data["pillcolors"];
    if pillcolors.is_object() {
        line(buf, &mut y, tr("Pill colors").into_owned(), t.bold.patch(t.panel));
        let headline = pillcolors["headline"].as_str().unwrap_or("");
        let color = pillcolors["color"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {color}"), t.text.patch(t.panel));
        y += 1;
    }

    let greeting = &data["greeting"];
    if greeting.is_object() {
        line(buf, &mut y, tr("Greeting").into_owned(), t.bold.patch(t.panel));
        let headline = greeting["headline"].as_str().unwrap_or("");
        let end = greeting["end"].as_f64().unwrap_or(0.0);
        line(buf, &mut y, format!("{headline} · {end:.2}s"), t.text.patch(t.panel));
        y += 1;
    }

    let wardrobe = &data["wardrobe"];
    if wardrobe.is_object() {
        line(buf, &mut y, tr("Wardrobe").into_owned(), t.bold.patch(t.panel));
        let headline = wardrobe["headline"].as_str().unwrap_or("");
        let season = wardrobe["season"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {season}"), t.text.patch(t.panel));
        y += 1;
    }

    let islandagents = &data["islandagents"];
    if islandagents.is_object() {
        line(buf, &mut y, tr("Island agents").into_owned(), t.bold.patch(t.panel));
        let headline = islandagents["headline"].as_str().unwrap_or("");
        let name = islandagents["name"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {name}"), t.text.patch(t.panel));
        y += 1;
    }

    let hooks = &data["hooks"];
    if hooks.is_object() {
        line(buf, &mut y, tr("Hooks").into_owned(), t.bold.patch(t.panel));
        let headline = hooks["headline"].as_str().unwrap_or("");
        let view = hooks["view"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {view}"), t.text.patch(t.panel));
        y += 1;
    }

    let fsm = &data["fsm"];
    if fsm.is_object() {
        line(buf, &mut y, tr("Island FSM").into_owned(), t.bold.patch(t.panel));
        let headline = fsm["headline"].as_str().unwrap_or("");
        let state = fsm["state"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {state}"), t.text.patch(t.panel));
        y += 1;
    }

    let settingssearch = &data["settingssearch"];
    if settingssearch.is_object() {
        line(buf, &mut y, tr("Settings search").into_owned(), t.bold.patch(t.panel));
        let headline = settingssearch["headline"].as_str().unwrap_or("");
        let hit = settingssearch["hit"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {hit}"), t.text.patch(t.panel));
        y += 1;
    }

    let updatestate = &data["updatestate"];
    if updatestate.is_object() {
        line(buf, &mut y, tr("Update state").into_owned(), t.bold.patch(t.panel));
        let headline = updatestate["headline"].as_str().unwrap_or("");
        let phase = updatestate["phase"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {phase}"), t.text.patch(t.panel));
        y += 1;
    }

    let phonechat = &data["phonechat"];
    if phonechat.is_object() {
        line(buf, &mut y, tr("Phone chat").into_owned(), t.bold.patch(t.panel));
        let headline = phonechat["headline"].as_str().unwrap_or("");
        let id = phonechat["id"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {id}"), t.text.patch(t.panel));
        y += 1;
    }

    let state = &data["state"];
    if state.is_object() {
        line(buf, &mut y, tr("State").into_owned(), t.bold.patch(t.panel));
        let headline = state["headline"].as_str().unwrap_or("");
        let task = state["task"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {task}"), t.text.patch(t.panel));
        y += 1;
    }

    let launch = &data["launch"];
    if launch.is_object() {
        line(buf, &mut y, tr("Launch").into_owned(), t.bold.patch(t.panel));
        let headline = launch["headline"].as_str().unwrap_or("");
        let path = launch["path"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {path}"), t.text.patch(t.panel));
        y += 1;
    }

    let diff = &data["diff"];
    if diff.is_object() {
        line(buf, &mut y, tr("File diffs").into_owned(), t.bold.patch(t.panel));
        let headline = diff["headline"].as_str().unwrap_or("");
        let path = diff["path"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {path}"), t.text.patch(t.panel));
        y += 1;
    }

    let plan = &data["plan"];
    if plan.is_object() {
        line(buf, &mut y, tr("Plan usage").into_owned(), t.bold.patch(t.panel));
        let headline = plan["headline"].as_str().unwrap_or("");
        let codex = plan["codex"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {codex}"), t.text.patch(t.panel));
        y += 1;
    }

    let closed = &data["closed"];
    if closed.is_object() {
        line(buf, &mut y, tr("Closed island").into_owned(), t.bold.patch(t.panel));
        let headline = closed["headline"].as_str().unwrap_or("");
        let music = closed["music"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {music}"), t.text.patch(t.panel));
        y += 1;
    }

    let anim = &data["anim"];
    if anim.is_object() {
        line(buf, &mut y, tr("Animation").into_owned(), t.bold.patch(t.panel));
        let headline = anim["headline"].as_str().unwrap_or("");
        let line_text = anim["line"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {line_text}"), t.text.patch(t.panel));
        y += 1;
    }

    let spotify = &data["spotify"];
    if spotify.is_object() {
        line(buf, &mut y, tr("Spotify").into_owned(), t.bold.patch(t.panel));
        let headline = spotify["headline"].as_str().unwrap_or("");
        let track = spotify["track"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {track}"), t.text.patch(t.panel));
        y += 1;
    }

    let mochidesktop = &data["mochidesktop"];
    if mochidesktop.is_object() {
        line(buf, &mut y, tr("Mochi desktop").into_owned(), t.bold.patch(t.panel));
        let headline = mochidesktop["headline"].as_str().unwrap_or("");
        let line_text = mochidesktop["line"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {line_text}"), t.text.patch(t.panel));
        y += 1;
    }

    let whatsnew = &data["whatsnew"];
    if whatsnew.is_object() {
        line(buf, &mut y, tr("What's new").into_owned(), t.bold.patch(t.panel));
        let headline = whatsnew["headline"].as_str().unwrap_or("");
        let version = whatsnew["version"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {version}"), t.text.patch(t.panel));
        y += 1;
    }

    let recap = &data["recap"];
    if recap.is_object() {
        line(buf, &mut y, tr("Weekly recap").into_owned(), t.bold.patch(t.panel));
        let headline = recap["headline"].as_str().unwrap_or("");
        let duration = recap["duration"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {duration}"), t.text.patch(t.panel));
        y += 1;
    }

    let islandlayout = &data["islandlayout"];
    if islandlayout.is_object() {
        line(buf, &mut y, tr("Island layout").into_owned(), t.bold.patch(t.panel));
        let headline = islandlayout["headline"].as_str().unwrap_or("");
        let panel = islandlayout["panel"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {panel}"), t.text.patch(t.panel));
        y += 1;
    }

    let coucoushortcuts = &data["coucoushortcuts"];
    if coucoushortcuts.is_object() {
        line(buf, &mut y, tr("Shortcuts").into_owned(), t.bold.patch(t.panel));
        let headline = coucoushortcuts["headline"].as_str().unwrap_or("");
        let keys = coucoushortcuts["keys"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {keys}"), t.text.patch(t.panel));
        y += 1;
    }

    let pills = &data["pills"];
    if pills.is_object() {
        line(buf, &mut y, tr("Pills").into_owned(), t.bold.patch(t.panel));
        let headline = pills["headline"].as_str().unwrap_or("");
        let main = pills["main"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {main}"), t.text.patch(t.panel));
        y += 1;
    }

    let coucoumail = &data["coucoumail"];
    if coucoumail.is_object() {
        line(buf, &mut y, tr("Mail").into_owned(), t.bold.patch(t.panel));
        let headline = coucoumail["headline"].as_str().unwrap_or("");
        let rule = coucoumail["rule"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {rule}"), t.text.patch(t.panel));
        y += 1;
    }

    let whatsapp = &data["whatsapp"];
    if whatsapp.is_object() {
        line(buf, &mut y, tr("WhatsApp").into_owned(), t.bold.patch(t.panel));
        let headline = whatsapp["headline"].as_str().unwrap_or("");
        let preview = whatsapp["preview"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {preview}"), t.text.patch(t.panel));
        y += 1;
    }

    let aurora = &data["aurora"];
    if aurora.is_object() {
        line(buf, &mut y, tr("Aurora background").into_owned(), t.bold.patch(t.panel));
        let headline = aurora["headline"].as_str().unwrap_or("");
        let ground = aurora["ground"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {ground}"), t.text.patch(t.panel));
        y += 1;
    }

    let github = &data["github"];
    if github.is_object() {
        line(buf, &mut y, tr("GitHub").into_owned(), t.bold.patch(t.panel));
        let headline = github["headline"].as_str().unwrap_or("");
        let prs = github["prs"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {prs}"), t.text.patch(t.panel));
        y += 1;
    }

    let toollabels = &data["toollabels"];
    if toollabels.is_object() {
        line(buf, &mut y, tr("Tool labels").into_owned(), t.bold.patch(t.panel));
        let headline = toollabels["headline"].as_str().unwrap_or("");
        let key = toollabels["key"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {key}"), t.text.patch(t.panel));
        y += 1;
    }

    let contextblocks = &data["contextblocks"];
    if contextblocks.is_object() {
        line(buf, &mut y, tr("Context blocks").into_owned(), t.bold.patch(t.panel));
        let headline = contextblocks["headline"].as_str().unwrap_or("");
        let turns = contextblocks["turns"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} · {turns}"), t.text.patch(t.panel));
        y += 1;
    }

    let work = &data["work"];
    if work.is_object() {
        line(buf, &mut y, tr("Work").into_owned(), t.bold.patch(t.panel));
        let headline = work["headline"].as_str().unwrap_or("");
        let duration = work["duration"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {duration}"), t.text.patch(t.panel));
        y += 1;
    }

    let channelaccess = &data["channelaccess"];
    if channelaccess.is_object() {
        line(buf, &mut y, tr("Channel access").into_owned(), t.bold.patch(t.panel));
        let headline = channelaccess["headline"].as_str().unwrap_or("");
        let summary_line = channelaccess["summaryLine"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {summary_line}"), t.text.patch(t.panel));
        y += 1;
    }

    let layout = &data["layout"];
    if layout.is_object() {
        line(buf, &mut y, tr("Layout").into_owned(), t.bold.patch(t.panel));
        let headline = layout["headline"].as_str().unwrap_or("");
        let active = layout["active"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {active}"), t.text.patch(t.panel));
        y += 1;
    }

    let draftstash = &data["draftstash"];
    if draftstash.is_object() {
        line(buf, &mut y, tr("Draft stash").into_owned(), t.bold.patch(t.panel));
        let headline = draftstash["headline"].as_str().unwrap_or("");
        let title = draftstash["title"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {title}"), t.text.patch(t.panel));
        y += 1;
    }

    let service = &data["service"];
    if service.is_object() {
        line(buf, &mut y, tr("Service").into_owned(), t.bold.patch(t.panel));
        let headline = service["headline"].as_str().unwrap_or("");
        let unit = service["unit"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {unit}"), t.text.patch(t.panel));
        y += 1;
    }

    let plugins = &data["plugins"];
    if plugins.is_object() {
        line(buf, &mut y, tr("Plugins").into_owned(), t.bold.patch(t.panel));
        let headline = plugins["headline"].as_str().unwrap_or("");
        let root = plugins["root"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {root}"), t.text.patch(t.panel));
        y += 1;
    }

    let csiterm = &data["csiterm"];
    if csiterm.is_object() {
        line(buf, &mut y, tr("Terminal sequences").into_owned(), t.bold.patch(t.panel));
        let headline = csiterm["headline"].as_str().unwrap_or("");
        let scroll = csiterm["scroll"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {scroll}"), t.text.patch(t.panel));
        y += 1;
    }

    let promptactions = &data["promptactions"];
    if promptactions.is_object() {
        line(buf, &mut y, tr("Prompt actions").into_owned(), t.bold.patch(t.panel));
        let headline = promptactions["headline"].as_str().unwrap_or("");
        let surface = promptactions["surface"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {surface}"), t.text.patch(t.panel));
        y += 1;
    }

    let botstore = &data["botstore"];
    if botstore.is_object() {
        line(buf, &mut y, tr("Bot store").into_owned(), t.bold.patch(t.panel));
        let headline = botstore["headline"].as_str().unwrap_or("");
        let folder = botstore["folder"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {folder}"), t.text.patch(t.panel));
        y += 1;
    }

    let modelprefs = &data["modelprefs"];
    if modelprefs.is_object() {
        line(buf, &mut y, tr("Model preferences").into_owned(), t.bold.patch(t.panel));
        let headline = modelprefs["headline"].as_str().unwrap_or("");
        let default = modelprefs["modelDefault"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {default}"), t.text.patch(t.panel));
        y += 1;
    }

    let router = &data["router"];
    if router.is_object() {
        line(buf, &mut y, tr("Router").into_owned(), t.bold.patch(t.panel));
        let headline = router["headline"].as_str().unwrap_or("");
        let strategy = router["strategy"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {strategy}"), t.text.patch(t.panel));
        y += 1;
    }

    let cmdpolicy = &data["cmdpolicy"];
    if cmdpolicy.is_object() {
        line(buf, &mut y, tr("Command policy").into_owned(), t.bold.patch(t.panel));
        let headline = cmdpolicy["headline"].as_str().unwrap_or("");
        let verdict = cmdpolicy["verdict"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {verdict}"), t.text.patch(t.panel));
        y += 1;
    }

    let missions = &data["missions"];
    if missions.is_object() {
        line(buf, &mut y, tr("Missions").into_owned(), t.bold.patch(t.panel));
        let headline = missions["headline"].as_str().unwrap_or("");
        let span = missions["span"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {span}"), t.text.patch(t.panel));
        y += 1;
    }

    let noai = &data["noai"];
    if noai.is_object() {
        line(buf, &mut y, tr("No AI").into_owned(), t.bold.patch(t.panel));
        let headline = noai["headline"].as_str().unwrap_or("");
        let state = noai["state"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {state}"), t.text.patch(t.panel));
        y += 1;
    }

    let devices = &data["devices"];
    if devices.is_object() {
        line(buf, &mut y, tr("Devices").into_owned(), t.bold.patch(t.panel));
        let headline = devices["headline"].as_str().unwrap_or("");
        let look = devices["look"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {look}"), t.text.patch(t.panel));
        y += 1;
    }

    let vault = &data["vault"];
    if vault.is_object() {
        line(buf, &mut y, tr("Vault").into_owned(), t.bold.patch(t.panel));
        let headline = vault["headline"].as_str().unwrap_or("");
        let title = vault["title"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {title}"), t.text.patch(t.panel));
        y += 1;
    }

    let toolreplay = &data["toolreplay"];
    if toolreplay.is_object() {
        line(buf, &mut y, tr("Tool replay").into_owned(), t.bold.patch(t.panel));
        let headline = toolreplay["headline"].as_str().unwrap_or("");
        let outcome = toolreplay["outcome"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {outcome}"), t.text.patch(t.panel));
        y += 1;
    }

    let secretcleanup = &data["secretcleanup"];
    if secretcleanup.is_object() {
        line(buf, &mut y, tr("Secret cleanup").into_owned(), t.bold.patch(t.panel));
        let headline = secretcleanup["headline"].as_str().unwrap_or("");
        let kind = secretcleanup["kind"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {kind}"), t.text.patch(t.panel));
        y += 1;
    }

    let avatar = &data["avatar"];
    if avatar.is_object() {
        line(buf, &mut y, tr("Avatar").into_owned(), t.bold.patch(t.panel));
        let headline = avatar["headline"].as_str().unwrap_or("");
        let hex = avatar["hex"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {hex}"), t.text.patch(t.panel));
        y += 1;
    }

    let providers = &data["providers"];
    if providers.is_object() {
        line(buf, &mut y, tr("Providers").into_owned(), t.bold.patch(t.panel));
        let headline = providers["headline"].as_str().unwrap_or("");
        let guess = providers["guess"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {guess}"), t.text.patch(t.panel));
        y += 1;
    }

    let plans = &data["plans"];
    if plans.is_object() {
        line(buf, &mut y, tr("Coding plans").into_owned(), t.bold.patch(t.panel));
        let headline = plans["headline"].as_str().unwrap_or("");
        let choice = plans["choice"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {choice}"), t.text.patch(t.panel));
        y += 1;
    }

    let accounts = &data["accounts"];
    if accounts.is_object() {
        line(buf, &mut y, tr("Accounts").into_owned(), t.bold.patch(t.panel));
        let headline = accounts["headline"].as_str().unwrap_or("");
        let state = accounts["state"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {state}"), t.text.patch(t.panel));
        y += 1;
    }

    let engine = &data["engine"];
    if engine.is_object() {
        line(buf, &mut y, tr("Engine").into_owned(), t.bold.patch(t.panel));
        let headline = engine["headline"].as_str().unwrap_or("");
        let state = engine["state"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {state}"), t.text.patch(t.panel));
        y += 1;
    }

    let brainpicker = &data["brainpicker"];
    if brainpicker.is_object() {
        line(buf, &mut y, tr("Brain picker").into_owned(), t.bold.patch(t.panel));
        let headline = brainpicker["headline"].as_str().unwrap_or("");
        let description = brainpicker["description"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {description}"), t.text.patch(t.panel));
        y += 1;
    }

    let approvalrules = &data["approvalrules"];
    if approvalrules.is_object() {
        line(buf, &mut y, tr("Approval rules").into_owned(), t.bold.patch(t.panel));
        let headline = approvalrules["headline"].as_str().unwrap_or("");
        let tool = approvalrules["tool"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {tool}"), t.text.patch(t.panel));
        y += 1;
    }

    let iteration = &data["iteration"];
    if iteration.is_object() {
        line(buf, &mut y, tr("Iteration").into_owned(), t.bold.patch(t.panel));
        let headline = iteration["headline"].as_str().unwrap_or("");
        let ghosts = iteration["ghosts"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} · {}: {ghosts}", tr("Ghosts")), t.text.patch(t.panel));
        y += 1;
    }

    let rrule = &data["rrule"];
    if rrule.is_object() {
        line(buf, &mut y, tr("Recurrence").into_owned(), t.bold.patch(t.panel));
        let headline = rrule["headline"].as_str().unwrap_or("");
        let freq = rrule["freq"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {freq}"), t.text.patch(t.panel));
        y += 1;
    }

    let autofill = &data["autofill"];
    if autofill.is_object() {
        line(buf, &mut y, tr("Autofill").into_owned(), t.bold.patch(t.panel));
        let headline = autofill["headline"].as_str().unwrap_or("");
        let best = autofill["best"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {}: {best}", tr("Best")), t.text.patch(t.panel));
        y += 1;
    }

    let verify = &data["verify"];
    if verify.is_object() {
        line(buf, &mut y, tr("Verification").into_owned(), t.bold.patch(t.panel));
        let headline = verify["headline"].as_str().unwrap_or("");
        let evidence = verify["evidence"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {}: {evidence}", tr("Evidence")), t.text.patch(t.panel));
        y += 1;
    }

    let contextpin = &data["contextpin"];
    if contextpin.is_object() {
        line(buf, &mut y, tr("Window pin").into_owned(), t.bold.patch(t.panel));
        let headline = contextpin["headline"].as_str().unwrap_or("");
        let marker = contextpin["marker"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {}: {marker}", tr("Marker")), t.text.patch(t.panel));
        y += 1;
    }

    let mdtables = &data["mdtables"];
    if mdtables.is_object() {
        line(buf, &mut y, tr("Markdown tables").into_owned(), t.bold.patch(t.panel));
        let headline = mdtables["headline"].as_str().unwrap_or("");
        let layout = mdtables["layout"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {}: {layout}", tr("Layout")), t.text.patch(t.panel));
        y += 1;
    }

    let contextselect = &data["contextselect"];
    if contextselect.is_object() {
        line(buf, &mut y, tr("Context budget").into_owned(), t.bold.patch(t.panel));
        let headline = contextselect["headline"].as_str().unwrap_or("");
        let kept = contextselect["kept"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} · {}: {kept}", tr("Kept")), t.text.patch(t.panel));
        y += 1;
    }

    let picker = &data["picker"];
    if picker.is_object() {
        line(buf, &mut y, tr("Usage picker").into_owned(), t.bold.patch(t.panel));
        let headline = picker["headline"].as_str().unwrap_or("");
        let used = picker["used"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {}: {used}", tr("Used")), t.text.patch(t.panel));
        y += 1;
    }

    let palette = &data["palette"];
    if palette.is_object() {
        line(buf, &mut y, tr("Command palette").into_owned(), t.bold.patch(t.panel));
        let headline = palette["headline"].as_str().unwrap_or("");
        let results = palette["results"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} · {}: {results}", tr("Results")), t.text.patch(t.panel));
        y += 1;
    }

    let shortcuts = &data["shortcuts"];
    if shortcuts.is_object() {
        line(buf, &mut y, tr("Shortcuts").into_owned(), t.bold.patch(t.panel));
        let headline = shortcuts["headline"].as_str().unwrap_or("");
        let quote = shortcuts["quote"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} · {}: {quote}", tr("Quote")), t.text.patch(t.panel));
        y += 1;
    }

    let evalextra = &data["evalextra"];
    if evalextra.is_object() {
        line(buf, &mut y, tr("Eval metrics").into_owned(), t.bold.patch(t.panel));
        let headline = evalextra["headline"].as_str().unwrap_or("");
        let median = evalextra["median"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} Ã‚Â· {}: {median}", tr("Median")), t.text.patch(t.panel));
        y += 1;
    }

    let connextra = &data["connextra"];
    if connextra.is_object() {
        line(buf, &mut y, tr("Connections extra").into_owned(), t.bold.patch(t.panel));
        let headline = connextra["headline"].as_str().unwrap_or("");
        let channels = connextra["channels"].as_array().map_or(0, Vec::len);
        line(buf, &mut y, format!("{headline} Ã‚Â· {}: {channels}", tr("Channels")), t.text.patch(t.panel));
        y += 1;
    }

    let searchextra = &data["searchextra"];
    if searchextra.is_object() {
        line(buf, &mut y, tr("Ranked search").into_owned(), t.bold.patch(t.panel));
        let headline = searchextra["headline"].as_str().unwrap_or("");
        let matched = searchextra["matched"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} Ã‚Â· {}: {matched}", tr("Matched")), t.text.patch(t.panel));
        y += 1;
    }

    let memoryctx = &data["memoryctx"];
    if memoryctx.is_object() {
        line(buf, &mut y, tr("Memory context").into_owned(), t.bold.patch(t.panel));
        let headline = memoryctx["headline"].as_str().unwrap_or("");
        let hidden = memoryctx["hidden"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} Ã‚Â· {}: {hidden}", tr("Hidden")), t.text.patch(t.panel));
        y += 1;
    }

    let apierror = &data["apierror"];
    if apierror.is_object() {
        line(buf, &mut y, tr("API errors").into_owned(), t.bold.patch(t.panel));
        let headline = apierror["headline"].as_str().unwrap_or("");
        let status = apierror["status"].as_str().unwrap_or("");
        let samples = apierror["samples"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} Ã‚Â· {status} Ã‚Â· {}: {samples}", tr("Samples")), t.text.patch(t.panel));
        y += 1;
    }

    let history = &data["history"];
    if history.is_object() {
        line(buf, &mut y, tr("History").into_owned(), t.bold.patch(t.panel));
        let headline = history["headline"].as_str().unwrap_or("");
        let withheld = history["withheld"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} Ã‚Â· {}: {withheld}", tr("Withheld")), t.text.patch(t.panel));
        y += 1;
    }

    let review = &data["review"];
    if review.is_object() {
        line(buf, &mut y, tr("Review queue").into_owned(), t.bold.patch(t.panel));
        let headline = review["headline"].as_str().unwrap_or("");
        let mode = review["mode"].as_str().unwrap_or("");
        let queued = review["queued"].as_u64().unwrap_or(0);
        line(
            buf,
            &mut y,
            format!("{headline} Ã‚Â· {}: {mode} Ã‚Â· {}: {queued}", tr("Mode"), tr("Queued")),
            t.text.patch(t.panel),
        );
        y += 1;
    }

    let blueprint = &data["blueprint"];
    if blueprint.is_object() {
        line(buf, &mut y, tr("Blueprint").into_owned(), t.bold.patch(t.panel));
        let headline = blueprint["headline"].as_str().unwrap_or("");
        let cron = blueprint["cron"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} Ã‚Â· {}: {cron}", tr("Cron")), t.text.patch(t.panel));
        y += 1;
    }

    let stream = &data["stream"];
    if stream.is_object() {
        line(buf, &mut y, tr("Stream").into_owned(), t.bold.patch(t.panel));
        let headline = stream["headline"].as_str().unwrap_or("");
        let held = stream["held"].as_u64().unwrap_or(0);
        let chunks = stream["chunks"].as_u64().unwrap_or(0);
        line(
            buf,
            &mut y,
            format!("{headline} Ã‚Â· {}: {held} Ã‚Â· {}: {chunks}", tr("Held"), tr("Chunks")),
            t.text.patch(t.panel),
        );
        y += 1;
    }

    let i18n = &data["i18n"];
    if i18n.is_object() {
        line(buf, &mut y, tr("Locale").into_owned(), t.bold.patch(t.panel));
        let headline = i18n["headline"].as_str().unwrap_or("");
        let plural = i18n["plural"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} Ã‚Â· {}: {plural}", tr("Plural")), t.text.patch(t.panel));
        y += 1;
    }

    let quota = &data["quota"];
    if quota.is_object() {
        line(buf, &mut y, tr("Quota").into_owned(), t.bold.patch(t.panel));
        let headline = quota["headline"].as_str().unwrap_or("");
        let status = quota["status"].as_str().unwrap_or("");
        let remaining = quota["remaining"].as_i64().unwrap_or(0);
        line(
            buf,
            &mut y,
            format!("{headline} Ã‚Â· {status} Ã‚Â· {}: {remaining}%", tr("Remaining")),
            t.text.patch(t.panel),
        );
        y += 1;
    }

    let appearance = &data["appearance"];
    if appearance.is_object() {
        line(buf, &mut y, tr("Appearance").into_owned(), t.bold.patch(t.panel));
        let headline = appearance["headline"].as_str().unwrap_or("");
        let accent = appearance["accent"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} Ã‚Â· {}: {accent}", tr("Accent")), t.text.patch(t.panel));
        y += 1;
    }

    let connstate = &data["connstate"];
    if connstate.is_object() {
        line(buf, &mut y, tr("Connections").into_owned(), t.bold.patch(t.panel));
        let headline = connstate["headline"].as_str().unwrap_or("");
        let state = connstate["state"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} Ã‚Â· {}: {state}", tr("State")), t.text.patch(t.panel));
        y += 1;
    }

    let eval_result = &data["eval"];
    if eval_result.is_object() {
        line(buf, &mut y, tr("Evaluation").into_owned(), t.bold.patch(t.panel));
        let headline = eval_result["headline"].as_str().unwrap_or("");
        let verdict = eval_result["verdict"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} Ã‚Â· {}: {verdict}", tr("Verdict")), t.text.patch(t.panel));
        y += 1;
    }

    let search = &data["search"];
    if search.is_object() {
        line(buf, &mut y, tr("Search").into_owned(), t.bold.patch(t.panel));
        let headline = search["headline"].as_str().unwrap_or("");
        let hits = search["hits"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} Ã‚Â· {}: {hits}", tr("Hits")), t.text.patch(t.panel));
        y += 1;
    }

    let mailtext = &data["mailtext"];
    if mailtext.is_object() {
        line(buf, &mut y, tr("Mail & data").into_owned(), t.bold.patch(t.panel));
        let headline = mailtext["headline"].as_str().unwrap_or("");
        let address = mailtext["address"].as_str().unwrap_or("");
        let rows = mailtext["rows"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} Ã‚Â· {address} Ã‚Â· {}: {rows}", tr("Rows")), t.text.patch(t.panel));
        y += 1;
    }

    let notify = &data["notify"];
    if notify.is_object() {
        line(buf, &mut y, tr("Notifications").into_owned(), t.bold.patch(t.panel));
        let headline = notify["headline"].as_str().unwrap_or("");
        let state = notify["state"].as_str().unwrap_or("");
        let failed = notify["failed"].as_u64().unwrap_or(0);
        line(
            buf,
            &mut y,
            format!("{headline} Ã‚Â· {}: {state} Ã‚Â· {}: {failed}", tr("State"), tr("Failed")),
            t.text.patch(t.panel),
        );
        y += 1;
    }

    let markdown = &data["markdown"];
    if markdown.is_object() {
        line(buf, &mut y, tr("Markdown").into_owned(), t.bold.patch(t.panel));
        let headline = markdown["headline"].as_str().unwrap_or("");
        let preview = markdown["preview"].as_str().unwrap_or("");
        let mentions = markdown["mentions"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} Ã‚Â· {}: {mentions}", tr("Mentions")), t.text.patch(t.panel));
        if !preview.is_empty() {
            line(buf, &mut y, preview.to_owned(), t.secondary.patch(t.panel));
        }
        y += 1;
    }

    let localfmt = &data["localfmt"];
    if localfmt.is_object() {
        line(buf, &mut y, tr("Local format").into_owned(), t.bold.patch(t.panel));
        let headline = localfmt["headline"].as_str().unwrap_or("");
        let weekday = localfmt["weekday"].as_str().unwrap_or("");
        let tokens = localfmt["tokens"].as_str().unwrap_or("");
        line(
            buf,
            &mut y,
            format!("{headline} Ã‚Â· {weekday} Ã‚Â· {}: {}", tr("Tokens"), tokens),
            t.text.patch(t.panel),
        );
        y += 1;
    }

    let textfmt = &data["textfmt"];
    if textfmt.is_object() {
        line(buf, &mut y, tr("Text hygiene").into_owned(), t.bold.patch(t.panel));
        let headline = textfmt["headline"].as_str().unwrap_or("");
        let handle = textfmt["handle"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} Ã‚Â· {}: {}", tr("Handle"), handle), t.text.patch(t.panel));
        y += 1;
    }

    let agenteschat = &data["agenteschat"];
    if agenteschat.is_object() {
        line(buf, &mut y, tr("Context budget").into_owned(), t.bold.patch(t.panel));
        let headline = agenteschat["headline"].as_str().unwrap_or("");
        let window = agenteschat["window"].as_str().unwrap_or("");
        let mode = agenteschat["auto"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} Ã‚Â· {}: {}", tr("Window"), window), t.text.patch(t.panel));
        line(buf, &mut y, format!("  {}: {}", tr("Mode"), mode), t.secondary.patch(t.panel));
        y += 1;
    }

    let openbot = &data["openbot"];
    if openbot.is_object() {
        line(buf, &mut y, tr("Run model").into_owned(), t.bold.patch(t.panel));
        let headline = openbot["headline"].as_str().unwrap_or("");
        let effort = openbot["effort"].as_str().unwrap_or("");
        let route = openbot["route"].as_str().unwrap_or("");
        line(
            buf,
            &mut y,
            format!("{headline} Ã‚Â· {}: {} Ã‚Â· {}: {}", tr("Effort"), effort, tr("Route"), route),
            t.text.patch(t.panel),
        );
        y += 1;
    }

    let opendots = &data["opendots"];
    if opendots.is_object() {
        line(buf, &mut y, tr("Learning").into_owned(), t.bold.patch(t.panel));
        let headline = opendots["headline"].as_str().unwrap_or("");
        let container = opendots["container"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} Ã‚Â· {}: {}", tr("Container"), container), t.text.patch(t.panel));
        y += 1;
    }

    let context = &data["context"];
    if context.is_object() {
        line(buf, &mut y, tr("Context window").into_owned(), t.bold.patch(t.panel));
        let headline = context["headline"].as_str().unwrap_or("");
        line(buf, &mut y, headline.to_owned(), t.text.patch(t.panel));
        let page = context["page"].as_str().unwrap_or("");
        let shots = context["screenshots"].as_str().unwrap_or("");
        line(
            buf,
            &mut y,
            format!("  {}: {page} Ã‚Â· {}: {shots}", tr("Page states"), tr("Screenshots")),
            t.secondary.patch(t.panel),
        );
        y += 1;
    }

    let liveness = &data["liveness"];
    if liveness.is_object() {
        line(buf, &mut y, tr("Liveness").into_owned(), t.bold.patch(t.panel));
        let headline = liveness["headline"].as_str().unwrap_or("");
        let outcome = liveness["outcome"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} Ã‚Â· {}: {}", tr("Delivery"), outcome), t.text.patch(t.panel));
        y += 1;
    }

    let dictation = &data["dictation"];
    if dictation.is_object() {
        line(buf, &mut y, tr("Voice dictation").into_owned(), t.bold.patch(t.panel));
        let headline = dictation["headline"].as_str().unwrap_or("");
        let engine = dictation["engine"].as_str().unwrap_or("");
        let model = dictation["model"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} Ã‚Â· {engine} Ã‚Â· {model}"), t.text.patch(t.panel));
        y += 1;
    }

    let access = &data["access"];
    if access.is_object() {
        line(buf, &mut y, tr("Public access").into_owned(), t.bold.patch(t.panel));
        let mode = access["mode"].as_str().unwrap_or("");
        let routing = access["routing"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{mode} Ã‚Â· {routing}"), t.text.patch(t.panel));
        let items: Vec<String> = access["collections"]
            .as_array()
            .map(|a| a.iter().take(8).map(|c| format!("  {}", c["name"].as_str().unwrap_or(""))).collect())
            .unwrap_or_default();
        for item in items {
            line(buf, &mut y, item, t.secondary.patch(t.panel));
        }
        y += 1;
    }

    let blocks = &data["blocks"];
    if blocks.is_object() {
        line(buf, &mut y, tr("Last message").into_owned(), t.bold.patch(t.panel));
        let headline = blocks["headline"].as_str().unwrap_or("");
        let origin = blocks["origin"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} Ã‚Â· {origin}"), t.text.patch(t.panel));
        let items: Vec<String> = blocks["blocks"]
            .as_array()
            .map(|a| {
                a.iter()
                    .take(8)
                    .map(|b| {
                        format!(
                            "  {} {}",
                            if b["says"] == true { "Ã¢â€”Â" } else { "Ã¢â€”â€¹" },
                            b["text"].as_str().unwrap_or("")
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        for item in items {
            line(buf, &mut y, item, t.secondary.patch(t.panel));
        }
        y += 1;
    }

    let directory = &data["directory"];
    if directory.is_object() {
        line(buf, &mut y, tr("Directory").into_owned(), t.bold.patch(t.panel));
        let headline = directory["headline"].as_str().unwrap_or("");
        let bar = directory["bar"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{bar} {headline}"), t.text.patch(t.panel));
        let items: Vec<String> = directory["integrations"]
            .as_array()
            .map(|a| {
                a.iter()
                    .take(8)
                    .map(|i| {
                        format!("  {} Ã‚Â· {}", i["name"].as_str().unwrap_or(""), i["header"].as_str().unwrap_or(""))
                    })
                    .collect()
            })
            .unwrap_or_default();
        for item in items {
            line(buf, &mut y, item, t.secondary.patch(t.panel));
        }
        y += 1;
    }

    let prompts = &data["prompts"];
    if prompts.is_object() {
        line(buf, &mut y, tr("Prompt style").into_owned(), t.bold.patch(t.panel));
        let model = prompts["model"].as_str().unwrap_or("");
        let price = prompts["price"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{model} Ã‚Â· {price}"), t.text.patch(t.panel));
        let lines: Vec<String> = prompts["lines"]
            .as_array()
            .map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect())
            .unwrap_or_default();
        for prompt_line in lines {
            line(buf, &mut y, format!("  {prompt_line}"), t.secondary.patch(t.panel));
        }
        y += 1;
    }

    let fresh = &data["fresh"];
    if fresh.is_object() {
        line(buf, &mut y, tr("Latest from bdots").into_owned(), t.bold.patch(t.panel));
        let agent = fresh["agent"].as_str().unwrap_or("");
        line(buf, &mut y, agent.to_owned(), t.text.patch(t.panel));
        let rows: Vec<String> = fresh["summary"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|r| format!("  {}: {}", r["key"].as_str().unwrap_or(""), r["value"].as_str().unwrap_or("")))
                    .collect()
            })
            .unwrap_or_default();
        for row in rows {
            line(buf, &mut y, row, t.secondary.patch(t.panel));
        }
        y += 1;
    }

    let agent = &data["agent"];
    if agent.is_object() {
        line(buf, &mut y, tr("Agent profile").into_owned(), t.bold.patch(t.panel));
        let label = agent["label"].as_str().unwrap_or("");
        let headline = agent["headline"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{label} Ã‚Â· {headline}"), t.text.patch(t.panel));
        let lines: Vec<String> = agent["lines"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|l| {
                        format!(
                            "  {} {}: {}",
                            if l["set"] == true { "Ã¢â€”Â" } else { "Ã¢â€”â€¹" },
                            l["label"].as_str().unwrap_or(""),
                            l["detail"].as_str().unwrap_or("")
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        for item in lines {
            line(buf, &mut y, item, t.secondary.patch(t.panel));
        }
        y += 1;
    }

    let conversation = &data["conversation"];
    if conversation.is_object() {
        line(buf, &mut y, tr("Conversation").into_owned(), t.bold.patch(t.panel));
        let headline = conversation["headline"].as_str().unwrap_or("");
        let rhythm = conversation["line"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} Ã‚Â· {rhythm}"), t.text.patch(t.panel));
        let kinds: Vec<String> = conversation["kinds"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|k| {
                        format!(
                            "  {} {} {}",
                            k["label"].as_str().unwrap_or(""),
                            k["bar"].as_str().unwrap_or(""),
                            k["count"].as_u64().unwrap_or(0)
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        for kind in kinds {
            line(buf, &mut y, kind, t.secondary.patch(t.panel));
        }
        y += 1;
    }

    let failures = &data["failures"];
    if failures.is_object() && failures["total"].as_str() != Some("0") {
        line(buf, &mut y, tr("Recent failures").into_owned(), t.bold.patch(t.panel));
        let headline = failures["headline"].as_str().unwrap_or("");
        line(buf, &mut y, headline.to_owned(), t.text.patch(t.panel));
        let items: Vec<String> = failures["items"]
            .as_array()
            .map(|a| {
                a.iter()
                    .take(8)
                    .map(|i| {
                        format!("  {} Ã‚Â· {}", i["name"].as_str().unwrap_or(""), i["reason"].as_str().unwrap_or(""))
                    })
                    .collect()
            })
            .unwrap_or_default();
        for item in items {
            line(buf, &mut y, item, t.secondary.patch(t.panel));
        }
        y += 1;
    }

    let approvals = &data["approvals"];
    if approvals.is_object() {
        line(buf, &mut y, tr("Approvals").into_owned(), t.bold.patch(t.panel));
        let headline = approvals["headline"].as_str().unwrap_or("");
        let bar = approvals["bar"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{bar} {headline}"), t.text.patch(t.panel));
        let items: Vec<String> = approvals["items"]
            .as_array()
            .map(|a| {
                a.iter()
                    .take(8)
                    .map(|i| {
                        format!("  {} Ã‚Â· {}", i["title"].as_str().unwrap_or(""), i["age"].as_str().unwrap_or(""))
                    })
                    .collect()
            })
            .unwrap_or_default();
        for item in items {
            line(buf, &mut y, item, t.secondary.patch(t.panel));
        }
        y += 1;
    }

    let zones = &data["timezone"];
    if zones.is_object() {
        line(buf, &mut y, tr("Time zones").into_owned(), t.bold.patch(t.panel));
        let headline = zones["headline"].as_str().unwrap_or("");
        let local = zones["local"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{headline} Ã‚Â· {}: {}", tr("This computer"), local), t.text.patch(t.panel));
        let all: Vec<String> = zones["all"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|z| {
                        format!(
                            "  {} {} {}",
                            z["label"].as_str().unwrap_or(""),
                            z["bar"].as_str().unwrap_or(""),
                            z["count"].as_u64().unwrap_or(0)
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        for zone in all {
            line(buf, &mut y, zone, t.secondary.patch(t.panel));
        }
        y += 1;
    }

    let digest = &data["digest"];
    if digest.is_object() {
        line(buf, &mut y, tr("At a glance").into_owned(), t.bold.patch(t.panel));
        let label = digest["label"].as_str().unwrap_or("");
        let headline = digest["headline"].as_str().unwrap_or("");
        let one_line = digest["oneLine"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{label} Ã‚Â· {headline}"), t.text.patch(t.panel));
        line(buf, &mut y, one_line.to_owned(), t.tertiary.patch(t.panel));
        let stats: Vec<String> = digest["stats"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|s| format!("  {}: {}", s["label"].as_str().unwrap_or(""), s["value"].as_str().unwrap_or("")))
                    .collect()
            })
            .unwrap_or_default();
        for stat_line in stats {
            line(buf, &mut y, stat_line, t.secondary.patch(t.panel));
        }
        y += 1;
    }

    let advice = &data["advice"];
    if advice.is_object() {
        line(buf, &mut y, tr("Suggestions").into_owned(), t.bold.patch(t.panel));
        let label = advice["label"].as_str().unwrap_or("");
        let headline = advice["headline"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{label} Ã‚Â· {headline}"), t.text.patch(t.panel));
        let items: Vec<String> = advice["items"]
            .as_array()
            .map(|a| {
                a.iter()
                    .take(8)
                    .map(|i| {
                        format!(
                            "  {}: {}",
                            i["priorityLabel"].as_str().unwrap_or(""),
                            i["title"].as_str().unwrap_or("")
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        for item in items {
            line(buf, &mut y, item, t.secondary.patch(t.panel));
        }
        y += 1;
    }

    let session = &data["session"];
    if session.is_object() {
        line(buf, &mut y, tr("Session").into_owned(), t.bold.patch(t.panel));
        let label = session["label"].as_str().unwrap_or("");
        let headline = session["headline"].as_str().unwrap_or("");
        let bar = session["bar"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{bar} {label} Ã‚Â· {headline}"), t.text.patch(t.panel));
        let lines: Vec<String> = session["lines"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|l| {
                        format!(
                            "  {} {}: {}",
                            if l["ok"] == true { "Ã¢â€”Â" } else { "Ã¢â€”â€¹" },
                            l["label"].as_str().unwrap_or(""),
                            l["detail"].as_str().unwrap_or("")
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        for item in lines {
            line(buf, &mut y, item, t.secondary.patch(t.panel));
        }
        y += 1;
    }

    let workspace = &data["workspace"];
    if workspace.is_object() {
        line(buf, &mut y, tr("Workspace").into_owned(), t.bold.patch(t.panel));
        let label = workspace["label"].as_str().unwrap_or("");
        let headline = workspace["headline"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{label} Ã‚Â· {headline}"), t.text.patch(t.panel));
        let lines: Vec<String> = workspace["lines"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|l| {
                        format!(
                            "  {} {}: {}",
                            if l["set"] == true { "Ã¢â€”Â" } else { "Ã¢â€”â€¹" },
                            l["label"].as_str().unwrap_or(""),
                            l["detail"].as_str().unwrap_or("")
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        for item in lines {
            line(buf, &mut y, item, t.secondary.patch(t.panel));
        }
        y += 1;
    }

    let memory = &data["memory"];
    if memory.is_object() {
        line(buf, &mut y, tr("Memory").into_owned(), t.bold.patch(t.panel));
        let label = memory["label"].as_str().unwrap_or("");
        let headline = memory["headline"].as_str().unwrap_or("");
        let shared = memory["shared"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{label} Ã‚Â· {headline}"), t.text.patch(t.panel));
        line(buf, &mut y, format!("  {}: {}", tr("Shared notes"), shared), t.secondary.patch(t.panel));
        let items: Vec<String> = memory["lines"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|l| {
                        format!(
                            "  {} {}: {}",
                            if l["on"] == true { "Ã¢â€”Â" } else { "Ã¢â€”â€¹" },
                            l["title"].as_str().unwrap_or(""),
                            l["detail"].as_str().unwrap_or("")
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        for item in items {
            line(buf, &mut y, item, t.tertiary.patch(t.panel));
        }
        y += 1;
    }

    let tuning = &data["tuning"];
    if tuning.is_object() {
        line(buf, &mut y, tr("Model tuning").into_owned(), t.bold.patch(t.panel));
        let effort = tuning["effort"].as_str().unwrap_or("");
        let headline = tuning["headline"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{effort} Ã‚Â· {headline}"), t.text.patch(t.panel));
        let options: Vec<String> = tuning["options"]
            .as_array()
            .map(|a| {
                a.iter()
                    .take(8)
                    .map(|o| format!("  {}: {}", o["title"].as_str().unwrap_or(""), o["value"].as_str().unwrap_or("")))
                    .collect()
            })
            .unwrap_or_default();
        for option in options {
            line(buf, &mut y, option, t.secondary.patch(t.panel));
        }
        y += 1;
    }

    let accounts = &data["connectors"];
    if accounts.is_object() {
        line(buf, &mut y, tr("Connected accounts").into_owned(), t.bold.patch(t.panel));
        let headline = accounts["headline"].as_str().unwrap_or("");
        line(buf, &mut y, headline.to_owned(), t.text.patch(t.panel));
        let cats: Vec<String> = accounts["categories"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|c| {
                        format!(
                            "  {} {} {}",
                            c["kind"].as_str().unwrap_or(""),
                            c["bar"].as_str().unwrap_or(""),
                            c["count"].as_u64().unwrap_or(0)
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        for cat in cats {
            line(buf, &mut y, cat, t.secondary.patch(t.panel));
        }
        let names: Vec<String> = accounts["connectors"]
            .as_array()
            .map(|a| a.iter().map(|n| format!("  Ã¢â‚¬Â¢ {}", n["name"].as_str().unwrap_or(""))).collect())
            .unwrap_or_default();
        for name in names {
            line(buf, &mut y, name, t.tertiary.patch(t.panel));
        }
        y += 1;
    }

    let identity = &data["identity"];
    if identity.is_object() {
        line(buf, &mut y, tr("Identity").into_owned(), t.bold.patch(t.panel));
        let headline = identity["headline"].as_str().unwrap_or("");
        line(buf, &mut y, headline.to_owned(), t.text.patch(t.panel));
        let band = identity["band"].as_str().unwrap_or("");
        let section = identity["section"].as_str().unwrap_or("");
        let rank = identity["rank"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("  {band} Ã‚Â· {section} Ã‚Â· #{}", rank), t.secondary.patch(t.panel));
        let traits: Vec<String> = identity["traits"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|tr| {
                        format!(
                            "  {} {}: {}",
                            if tr["on"] == true { "Ã¢â€”Â" } else { "Ã¢â€”â€¹" },
                            tr["label"].as_str().unwrap_or(""),
                            tr["detail"].as_str().unwrap_or("")
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        for trait_line in traits {
            line(buf, &mut y, trait_line, t.tertiary.patch(t.panel));
        }
        y += 1;
    }

    let resilience = &data["resilience"];
    if resilience.is_object() {
        line(buf, &mut y, tr("Resilience").into_owned(), t.bold.patch(t.panel));
        let label = resilience["label"].as_str().unwrap_or("");
        let headline = resilience["headline"].as_str().unwrap_or("");
        let bar = resilience["bar"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{bar} {label} Ã‚Â· {headline}"), t.text.patch(t.panel));
        let switches: Vec<String> = resilience["switches"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|s| {
                        format!(
                            "{} {}",
                            if s["on"] == true { "Ã¢â€”Â" } else { "Ã¢â€”â€¹" },
                            s["label"].as_str().unwrap_or("")
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        if !switches.is_empty() {
            line(buf, &mut y, format!("  {}", switches.join("  ")), t.secondary.patch(t.panel));
        }
        let fallbacks: Vec<String> = resilience["fallbacks"]
            .as_array()
            .map(|a| a.iter().map(|f| format!("  {}", f["label"].as_str().unwrap_or(""))).collect())
            .unwrap_or_default();
        for fb in fallbacks {
            line(buf, &mut y, fb, t.tertiary.patch(t.panel));
        }
        y += 1;
    }

    let trust = &data["trust"];
    if trust.is_object() {
        line(buf, &mut y, tr("Trust").into_owned(), t.bold.patch(t.panel));
        let label = trust["label"].as_str().unwrap_or("");
        let headline = trust["headline"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{label} Ã‚Â· {headline}"), t.text.patch(t.panel));
        let mode = trust["modeLabel"].as_str().unwrap_or("");
        line(buf, &mut y, format!("  {}: {}", tr("Approval"), mode), t.secondary.patch(t.panel));
        let rules: Vec<String> = trust["rules"]
            .as_array()
            .map(|a| {
                a.iter()
                    .take(8)
                    .map(|r| {
                        let kind = r["kind"].as_str().unwrap_or("");
                        if kind.is_empty() {
                            format!(
                                "  {} {}",
                                r["decision"].as_str().unwrap_or(""),
                                r["pattern"].as_str().unwrap_or("")
                            )
                        } else {
                            format!(
                                "  {} {} ({kind})",
                                r["decision"].as_str().unwrap_or(""),
                                r["pattern"].as_str().unwrap_or("")
                            )
                        }
                    })
                    .collect()
            })
            .unwrap_or_default();
        for rule in rules {
            line(buf, &mut y, rule, t.tertiary.patch(t.panel));
        }
        y += 1;
    }

    let library = &data["library"];
    if library.is_object() {
        line(buf, &mut y, tr("Skill library").into_owned(), t.bold.patch(t.panel));
        let headline = library["headline"].as_str().unwrap_or("");
        line(buf, &mut y, headline.to_owned(), t.text.patch(t.panel));
        let kinds: Vec<String> = library["kinds"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|k| {
                        format!(
                            "  {} {} {}",
                            k["kind"].as_str().unwrap_or(""),
                            k["bar"].as_str().unwrap_or(""),
                            k["count"].as_u64().unwrap_or(0)
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        for kind in kinds {
            line(buf, &mut y, kind, t.secondary.patch(t.panel));
        }
        let skills: Vec<String> = library["skills"]
            .as_array()
            .map(|a| a.iter().take(8).map(|s| format!("  Ã¢â‚¬Â¢ {}", s["name"].as_str().unwrap_or(""))).collect())
            .unwrap_or_default();
        for skill in skills {
            line(buf, &mut y, skill, t.tertiary.patch(t.panel));
        }
        y += 1;
    }

    let schedule = &data["routineSummary"];
    if schedule.is_object() {
        line(buf, &mut y, tr("Schedule").into_owned(), t.bold.patch(t.panel));
        let headline = schedule["headline"].as_str().unwrap_or("");
        let bar = schedule["bar"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{bar} {headline}"), t.text.patch(t.panel));
        let active = schedule["active"].as_u64().unwrap_or(0);
        let paused = schedule["paused"].as_u64().unwrap_or(0);
        let mix = schedule["mix"].as_str().unwrap_or("");
        line(
            buf,
            &mut y,
            format!("  {}: {active} Ã‚Â· {}: {paused} Ã‚Â· {mix}", tr("Active"), tr("Paused")),
            t.secondary.patch(t.panel),
        );
        let soonest: Vec<String> = schedule["soonest"]
            .as_array()
            .map(|a| {
                a.iter()
                    .take(6)
                    .map(|r| {
                        format!(
                            "  {} {} Ã‚Â· {}{}",
                            if r["enabled"] == true { "Ã¢â€”Â" } else { "Ã¢â€”â€¹" },
                            r["name"].as_str().unwrap_or(""),
                            r["trigger"].as_str().unwrap_or(""),
                            {
                                let n = r["nextIn"].as_str().unwrap_or("");
                                if n.is_empty() { String::new() } else { format!(" Ã‚Â· {n}") }
                            }
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        for item in soonest {
            line(buf, &mut y, item, t.tertiary.patch(t.panel));
        }
        y += 1;
    }

    let week = &data["week"];
    if week.is_object() {
        line(buf, &mut y, tr("This week").into_owned(), t.bold.patch(t.panel));
        let verdict = week["verdict"].as_str().unwrap_or("");
        let headline = week["headline"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{verdict} Ã‚Â· {headline}"), t.text.patch(t.panel));
        let steps = week["totalLabel"].as_str().unwrap_or("0");
        let trend = week["trend"]["label"].as_str().unwrap_or("");
        line(
            buf,
            &mut y,
            format!("  {}: {steps} Ã‚Â· {}: {trend}", tr("Steps"), tr("Trend")),
            t.secondary.patch(t.panel),
        );
        let top: Vec<String> = week["top"]
            .as_array()
            .map(|a| {
                a.iter()
                    .take(5)
                    .map(|d| {
                        format!(
                            "  {} {} {}",
                            d["label"].as_str().unwrap_or(""),
                            d["bar"].as_str().unwrap_or(""),
                            d["count"].as_u64().unwrap_or(0)
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        for day in top {
            line(buf, &mut y, day, t.tertiary.patch(t.panel));
        }
        y += 1;
    }

    let profile = &data["profile"];
    if profile.is_object() {
        line(buf, &mut y, tr("Capabilities").into_owned(), t.bold.patch(t.panel));
        let headline = profile["headline"].as_str().unwrap_or("");
        let bar = profile["bar"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{bar} {headline}"), t.accent.patch(t.panel));
        let caps: Vec<String> = profile["caps"]
            .as_array()
            .map(|a| {
                a.iter()
                    .take(15)
                    .map(|c| {
                        format!(
                            "  {} {}: {}",
                            if c["enabled"] == true { "Ã¢â€”Â" } else { "Ã¢â€”â€¹" },
                            c["title"].as_str().unwrap_or(""),
                            c["detail"].as_str().unwrap_or("")
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        for cap in caps {
            line(buf, &mut y, cap, t.secondary.patch(t.panel));
        }
        y += 1;
    }

    let health = &data["health"];
    if health.is_object() {
        line(buf, &mut y, tr("Health").into_owned(), t.bold.patch(t.panel));
        let label = health["label"].as_str().unwrap_or("");
        let headline = health["headline"].as_str().unwrap_or("");
        line(buf, &mut y, format!("{label} Ã‚Â· {headline}"), t.text.patch(t.panel));
        let checks: Vec<String> = health["checks"]
            .as_array()
            .map(|a| {
                a.iter()
                    .take(10)
                    .map(|c| {
                        format!(
                            "  {} {}: {}",
                            if c["severity"] == "error" { "!" } else { "Ã‚Â·" },
                            c["title"].as_str().unwrap_or(""),
                            c["detail"].as_str().unwrap_or("")
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        for check in checks {
            line(buf, &mut y, check, t.secondary.patch(t.panel));
        }
        y += 1;
    }

    let activity = &data["activity"];
    if activity.is_object() {
        line(buf, &mut y, tr("Activity").into_owned(), t.bold.patch(t.panel));
        let headline = activity["headline"].as_str().unwrap_or("");
        let steps = activity["steps"].as_u64().unwrap_or(0);
        let errors = activity["errors"].as_u64().unwrap_or(0);
        line(buf, &mut y, format!("{headline} Ã‚Â· {steps} {}", tr("steps")), t.secondary.patch(t.panel));
        if errors > 0 {
            line(buf, &mut y, format!("{errors} {}", tr("failed")), t.red.patch(t.panel));
        }
        let groups: Vec<String> = activity["groups"]
            .as_array()
            .map(|a| {
                a.iter()
                    .take(6)
                    .map(|g| format!("{} {}", g["count"].as_u64().unwrap_or(0), g["label"].as_str().unwrap_or("")))
                    .collect()
            })
            .unwrap_or_default();
        for group in groups {
            line(buf, &mut y, format!("  Ã¢â‚¬Â¢ {group}"), t.secondary.patch(t.panel));
        }
        let days: Vec<String> = activity["days"]
            .as_array()
            .map(|a| {
                a.iter()
                    .rev()
                    .take(5)
                    .map(|d| {
                        format!(
                            "  {} {} {}",
                            d["label"].as_str().unwrap_or(""),
                            "Ã¢â€“Â®".repeat(d["width"].as_u64().unwrap_or(0).max(1) as usize),
                            d["count"].as_u64().unwrap_or(0)
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        for day in days {
            line(buf, &mut y, day, t.dim.patch(t.panel));
        }
        let items: Vec<String> = activity["items"]
            .as_array()
            .map(|a| {
                a.iter()
                    .take(6)
                    .map(|i| {
                        let text = i["text"].as_str().unwrap_or("");
                        let detail = i["detail"].as_str().unwrap_or("");
                        if detail.is_empty() {
                            format!("  Ã¢â‚¬Â¢ {text}")
                        } else {
                            format!("  Ã¢â‚¬Â¢ {text} Ã¢â‚¬â€ {detail}")
                        }
                    })
                    .collect()
            })
            .unwrap_or_default();
        for item in items {
            line(buf, &mut y, item, t.secondary.patch(t.panel));
        }
        y += 1;
    }

    let recent: Vec<&str> =
        data["recentWork"].as_array().map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
    if !recent.is_empty() {
        line(buf, &mut y, tr("Recent work").into_owned(), t.bold.patch(t.panel));
        for item in recent {
            line(buf, &mut y, format!("Ã¢â‚¬Â¢ {item}"), t.secondary.patch(t.panel));
        }
        y += 1;
    }

    line(
        buf,
        &mut y,
        format!("{} ({})", tr("Routines"), data["routines"].as_array().map_or(0, Vec::len)),
        t.bold.patch(t.panel),
    );
    let routines: &[Value] = data["routines"].as_array().map_or(&[], Vec::as_slice);
    if routines.is_empty() {
        line(buf, &mut y, tr("No routines yet.").into_owned(), t.dim.patch(t.panel));
    }
    for routine in routines {
        let name = routine["name"].as_str().unwrap_or("?");
        let flag = if routine["enabled"] == true { "" } else { " (paused)" };
        line(buf, &mut y, format!("Ã¢â‚¬Â¢ {name}{flag}"), t.text.patch(t.panel));
        let schedules = routine["schedules"]
            .as_array()
            .map(|a| a.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(" Ã‚Â· "))
            .unwrap_or_default();
        if !schedules.is_empty() {
            line(buf, &mut y, format!("  {schedules}"), t.secondary.patch(t.panel));
        }
        if let Some(next) = routine["nextIn"].as_str() {
            line(buf, &mut y, format!("  {}: {next}", tr("Next in")), t.dim.patch(t.panel));
        }
    }
    footer(buf, inner, None, "esc Ã‚Â· shift+Ã¢â€ ÂÃ¢â€ â€™ pages");
}
