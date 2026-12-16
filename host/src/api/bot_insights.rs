//! `botInsights`: a read-only screen of one bot's routines, model and daily usage. It reuses the
//! pure helpers ported from bdots (`bdots_cron`, `bdots_desk`, `bdots_text`) and the host's own
//! budget tally. No client computes these values: they only render what the host returns.

use crate::hub::Hub;
use crate::routines::Trigger;
use anyhow::{Context, Result};
use serde_json::{Value, json};
use std::sync::Arc;

/// One routine's schedule as the insights screen shows it.
fn routine_view(r: &crate::routines::Routine, now: i64) -> Value {
    let schedules: Vec<String> = r
        .triggers
        .iter()
        .map(|trigger| match trigger {
            Trigger::Cron { expression, time_zone } => {
                crate::bdots_cron::parse_cron(expression)
                    .and_then(|cron| crate::bdots_cron::describe_cron(&cron))
                    .unwrap_or_else(|| trigger.description())
                    + &format!(" Ã‚Â· {time_zone}")
            }
            other => other.description(),
        })
        .collect();
    let next = r.next_runs.iter().flatten().min().copied();
    let until = next.map(|at| (at - now).max(0));
    json!({
        "id": r.id,
        "name": r.name,
        "enabled": r.enabled,
        "schedules": schedules,
        "nextIn": until.map(crate::bdots_text::format_span),
        "nextInMs": until,
    })
}

/// The activity timeline: recent steps folded into labelled runs, with a summary and daily strip.
/// Uses only pure helpers, so every client renders the same host-computed values.
fn activity_view(hub: &Arc<Hub>, bot: &str, now: i64) -> Value {
    use crate::bdots_activity as a;

    let calls: Vec<a::Call> = hub
        .store
        .history(bot, i64::MAX, 48)
        .unwrap_or_default()
        .into_iter()
        .filter(|e| e.kind == crate::store::EntryKind::Tool.as_str())
        .filter(|e| now - e.created_at <= 86_400_000)
        .rev()
        .map(|e| {
            let name = e.data["title"].as_str().unwrap_or("tool").to_owned();
            let error = e.data["error"].as_str().map(a::strip_ansi);
            let exit = e.data["exitCode"].as_i64();
            a::Call {
                kind: crate::bdots_more::step_kind(&name),
                name,
                input: e.data["rawInput"].clone(),
                error,
                exit,
                at_ms: e.created_at,
            }
        })
        .collect();

    let groups: Vec<Value> = a::merge_adjacent(&a::group_calls(&calls))
        .into_iter()
        .map(|g| {
            json!({
                "kind": g.kind,
                "label": g.label,
                "icon": g.icon,
                "tone": g.tone,
                "count": g.count,
            })
        })
        .collect();

    let items: Vec<Value> = calls
        .iter()
        .take(12)
        .map(|c| {
            json!({
                "text": crate::bdots_more::describe_call(&c.name, &c.input),
                "detail": a::call_detail(&c.input),
                "status": a::call_status(c.error.as_deref(), c.exit),
                "icon": a::kind_icon(c.kind),
                "tone": a::kind_tone(c.kind),
            })
        })
        .collect();

    let days: Vec<Value> = a::daily_counts(&calls)
        .into_iter()
        .map(|(day, count)| {
            json!({
                "day": day,
                "label": a::day_label(&day, &a::bucket_day(now)),
                "count": count,
                "width": a::bar_width(count, calls.len(), 12),
            })
        })
        .collect();

    let counts = a::count_by_kind(&calls);
    json!({
        "headline": a::activity_headline(&calls),
        "steps": calls.len(),
        "errors": a::error_count(&calls),
        "dominant": a::dominant_kind(&calls),
        "span": a::window_span(&calls, now),
        "total": calls.len(),
        "counts": counts.iter().map(|(kind, n)| json!({"kind": kind, "count": n, "percent": a::percent(*n, calls.len())})).collect::<Vec<_>>(),
        "groups": groups,
        "items": items,
        "days": days,
    })
}

/// Configuration health: the same checks every client shows, computed here from host state.
fn health_view(row: &crate::store::BotRow, used: u64, limit: Option<u64>, routines: usize) -> Value {
    use crate::bdots_health as h;

    let config = &row.config;
    let secret = format!("bot_{}", bot_key(&config.id));
    let checks = h::build_checks(
        &config.name,
        &config.description,
        config.model.as_deref().unwrap_or(""),
        &config.cwd,
        &config.skills,
        routines,
        used,
        limit,
        &config.connectors,
        &secret,
        &bot_key(&config.id),
    );
    let score = h::health_score(&checks);
    json!({
        "score": score,
        "label": h::health_label(score),
        "tone": h::health_tone(score),
        "headline": h::health_headline(&checks),
        "blocking": h::has_blocking(&checks),
        "errors": h::error_count(&checks),
        "warnings": h::warn_count(&checks),
        "counts": h::count_by_severity(&checks).iter().map(|(s, n)| json!({"severity": s, "count": n})).collect::<Vec<_>>(),
        "checks": h::limit_checks(&checks, 10).iter().map(|c| json!({
            "id": c.id,
            "title": c.title,
            "detail": c.detail,
            "severity": c.severity,
            "tone": h::severity_tone(c.severity),
            "icon": h::severity_icon(c.severity),
        })).collect::<Vec<_>>(),
    })
}

/// Capability profile: what this bot can do with the configuration and tools it has.
fn profile_view(row: &crate::store::BotRow, routines: usize) -> Value {
    use crate::bdots_profile as p;

    let config = &row.config;
    let caps = p::build_caps(
        config.computer,
        &config.connectors,
        &config.skills,
        routines,
        &config.backend,
        config.model.as_deref(),
        config.fallbacks.len(),
        config.self_fallbacks,
        config.verify_command.as_deref(),
        config.background_model.as_deref(),
        config.saver,
        config.browser_profile.as_deref(),
        config.approval_rules.len(),
    );
    let coverage = p::coverage(&caps);
    json!({
        "headline": p::profile_headline(&caps),
        "enabled": p::enabled_count(&caps),
        "total": caps.len(),
        "missing": p::missing_count(&caps),
        "coverage": coverage,
        "bar": p::coverage_bar(&caps, 12),
        "nextUp": p::next_up(&p::sort_caps(&caps), 3).iter().map(|c| json!({"title": c.title, "icon": c.icon})).collect::<Vec<_>>(),
        "caps": p::sort_caps(&caps).iter().map(|c| json!({
            "id": c.id,
            "title": c.title,
            "detail": c.detail,
            "icon": c.icon,
            "tone": c.tone,
            "enabled": c.enabled,
            "stateIcon": p::state_icon(c.enabled),
            "stateTone": p::state_tone(c.enabled),
        })).collect::<Vec<_>>(),
    })
}

/// Weekly summary: seven day-buckets plus trends, built from the same history as `activity`.
fn week_view(hub: &Arc<Hub>, bot: &str, now: i64) -> Value {
    use crate::bdots_week as w;

    let entries = hub.store.history(bot, i64::MAX, 400).unwrap_or_default();
    let mut counts: Vec<(String, usize)> = Vec::new();
    for entry in entries {
        if entry.kind != crate::store::EntryKind::Tool.as_str() {
            continue;
        }
        if now - entry.created_at > 7 * 86_400_000 {
            continue;
        }
        let key = crate::bdots_activity::bucket_day(entry.created_at);
        if let Some(slot) = counts.iter_mut().find(|(k, _)| *k == key) {
            slot.1 += 1;
        } else {
            counts.push((key, 1));
        }
    }
    let refs: Vec<(&str, usize)> = counts.iter().map(|(k, n)| (k.as_str(), *n)).collect();
    let today = crate::bdots_activity::bucket_day(now);
    let days = w::build_days(&refs, &today, now);
    let trend = w::trend(&days);
    let verdict = w::week_verdict(&days);
    json!({
        "headline": w::week_headline(&days),
        "tone": w::week_tone(&days),
        "verdict": verdict,
        "total": w::total(&days),
        "totalLabel": w::total_label(&days),
        "average": w::daily_average(&days),
        "peak": w::peak_day(&days).map(|d| json!({"label": d.label, "count": d.count})).unwrap_or(Value::Null),
        "quietDays": w::quiet_days(&days),
        "activeStreak": w::active_streak(&days),
        "quietStreak": w::quiet_streak(&days),
        "aboveAverage": w::above_average_days(&days),
        "change": w::change_percent(&days),
        "perfectAttendance": w::perfect_attendance(&days),
        "grew": w::grew(&days),
        "trend": {
            "kind": format!("{trend:?}").to_ascii_lowercase(),
            "label": w::trend_label(trend),
            "icon": w::trend_icon(trend),
            "tone": w::trend_tone(trend),
        },
        "top": w::top_days(&days, 12).into_iter().map(|(label, count, bar)| json!({"label": label, "count": count, "bar": bar})).collect::<Vec<_>>(),
        "quiet": w::bottom_days(&days, 12).into_iter().map(|(label, count, bar)| json!({"label": label, "count": count, "bar": bar})).collect::<Vec<_>>(),
        "days": days.iter().map(|d| json!({"key": d.key, "label": d.label, "count": d.count})).collect::<Vec<_>>(),
    })
}

/// Routine summary: reuse the already-computed `routines` array, no second calculation.
fn routine_summary_view(routines: &[Value], now: i64) -> Value {
    use crate::bdots_routines as r;

    let lines: Vec<r::RoutineLine> = routines
        .iter()
        .map(|v| {
            let schedules: Vec<String> = v["schedules"]
                .as_array()
                .map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect())
                .unwrap_or_default();
            r::line(
                v["id"].as_str().unwrap_or(""),
                v["name"].as_str().unwrap_or(""),
                v["enabled"] == true,
                &schedules,
                v["nextInMs"].as_i64(),
                now,
            )
        })
        .collect();

    let soonest: Vec<Value> = r::soonest_first(&lines, 6)
        .into_iter()
        .map(|l| {
            json!({
                "id": l.id,
                "name": l.name,
                "enabled": l.enabled,
                "trigger": l.trigger,
                "triggerIcon": r::trigger_icon(&l.trigger),
                "nextIn": l.next_in,
                "stateIcon": r::state_icon(l.enabled),
                "stateTone": r::state_tone(l.enabled),
            })
        })
        .collect();
    let paused: Vec<Value> = r::paused(&lines).iter().map(|l| json!({"id": l.id, "name": l.name})).collect();

    json!({
        "count": r::count_label(&lines),
        "active": r::active_count(&lines),
        "paused": r::paused_count(&lines),
        "scheduled": r::scheduled_count(&lines),
        "activePercent": r::active_percent(&lines),
        "bar": r::active_bar(&lines, 12),
        "next": r::next_label(&lines),
        "mix": r::trigger_mix(&lines),
        "clock": r::has_clock(&lines),
        "event": r::has_event(&lines),
        "allScheduled": r::all_scheduled(&lines),
        "headline": r::schedule_headline(&lines),
        "tone": r::schedule_tone(&lines),
        "summary": r::summary(&lines).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
        "soonest": soonest,
        "pausedList": paused,
    })
}

/// Skill library summary: reuse the bot's configured skills, no second source of truth.
fn library_view(row: &crate::store::BotRow) -> Value {
    use crate::bdots_library as l;

    let skills = &row.config.skills;
    let lines: Vec<Value> = l::sorted(skills)
        .into_iter()
        .map(|s| {
            let line = l::skill_line(s);
            json!({
                "name": line.name,
                "kind": line.kind,
                "icon": line.icon,
                "tone": line.tone,
                "detail": line.detail,
            })
        })
        .collect();
    let kinds: Vec<Value> = l::count_kinds(skills)
        .into_iter()
        .map(|(kind, count)| {
            json!({
                "kind": kind,
                "count": count,
                "icon": l::kind_icon(kind),
                "tone": l::kind_tone(kind),
                "percent": l::kind_percent(count, skills.len()),
                "bar": l::kind_bar(count, skills.len(), 8),
            })
        })
        .collect();

    json!({
        "headline": l::library_headline(skills),
        "tone": l::library_tone(skills),
        "count": l::count_label(skills),
        "total": l::total_skills(skills),
        "distinct": l::distinct_skills(skills),
        "duplicates": l::duplicates(skills),
        "hasScript": l::has_script(skills),
        "hasReference": l::has_reference(skills),
        "hasAsset": l::has_asset(skills),
        "summary": l::summary(skills).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
        "kinds": kinds,
        "skills": lines,
    })
}

/// Trust posture: the bot's permission mode and approval rules, read-only.
fn trust_view(row: &crate::store::BotRow) -> Value {
    use crate::agent::approval_rules::Decision;
    use crate::bdots_trust as t;
    use crate::store::Permission;

    let mode = match row.config.permission {
        Permission::Ask => "ask",
        Permission::Auto => "auto",
    };
    let lines: Vec<t::RuleLine> = row
        .config
        .approval_rules
        .iter()
        .map(|r| {
            let decision = match r.decision {
                Decision::Allow => "allow",
                Decision::Ask => "ask",
                Decision::Deny => "deny",
            };
            t::rule_line(&r.pattern, r.kind.as_deref().unwrap_or(""), decision)
        })
        .collect();
    let score = t::trust_score(mode, &lines);
    let decisions = lines.iter().map(|r| r.decision).collect::<Vec<_>>();
    let patterns = lines.iter().map(|r| r.pattern.as_str()).collect::<Vec<_>>();

    json!({
        "mode": mode,
        "modeLabel": t::permission_label(mode),
        "modeIcon": t::permission_icon(mode),
        "modeTone": t::permission_tone(mode),
        "modeDetail": t::permission_detail(mode),
        "score": score,
        "tone": t::trust_tone(score),
        "label": t::trust_label(score),
        "headline": t::trust_headline(mode, &lines),
        "total": t::total_rules(&lines),
        "countLabel": t::rule_count_label(&lines),
        "broad": t::broad_count(&patterns),
        "command": t::command_count(&patterns),
        "hasDeny": t::has_deny(&lines),
        "hasBroadAllow": t::has_broad_allow(&lines),
        "asksForEverything": t::asks_for_everything(mode, &lines),
        "decisions": t::count_decisions(&decisions).into_iter().map(|(d, n)| json!({"decision": d, "count": n})).collect::<Vec<_>>(),
        "summary": t::summary(mode, &lines).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
        "rules": t::strictest(&lines, 8).into_iter().map(|r| json!({
            "pattern": r.pattern,
            "kind": r.kind,
            "decision": r.decision,
            "icon": r.icon,
            "tone": r.tone,
            "broad": r.broad,
        })).collect::<Vec<_>>(),
    })
}

/// Resilience: the fallback chain and the switches that keep the bot working.
fn resilience_view(row: &crate::store::BotRow) -> Value {
    use crate::bdots_fallbacks as f;

    let config = &row.config;
    let lines: Vec<f::FallbackLine> = config
        .fallbacks
        .iter()
        .enumerate()
        .map(|(i, fb)| f::fallback_line(i, &fb.backend, fb.model.as_deref(), fb.command.as_deref()))
        .collect();
    let score = f::resilience_score(
        &lines,
        config.self_fallbacks,
        config.fast_mode,
        config.saver,
        config.background_model.as_deref(),
    );

    json!({
        "headline": f::resilience_headline(&lines, config.self_fallbacks),
        "label": f::resilience_label(score),
        "tone": f::resilience_tone(score),
        "score": score,
        "bar": f::resilience_bar(score, 12),
        "chain": f::count_label(&lines),
        "total": f::total_options(&lines, config.self_fallbacks),
        "hasChain": f::has_chain(&lines),
        "hasOverride": f::has_override(&lines),
        "customCommands": f::custom_command_count(&lines),
        "selfFallbacks": config.self_fallbacks,
        "switches": f::switches(config.fast_mode, config.saver, config.background_model.as_deref())
            .into_iter().map(|(label, on)| json!({"label": label, "on": on})).collect::<Vec<_>>(),
        "summary": f::summary(&lines, config.self_fallbacks).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
        "fallbacks": f::ordered(&lines).iter().map(|l| json!({
            "backend": l.backend,
            "model": l.model,
            "command": l.command,
            "label": l.label,
            "icon": l.icon,
            "tone": l.tone,
        })).collect::<Vec<_>>(),
    })
}

/// Roster identity: how this bot appears to the person, read-only.
fn identity_view(row: &crate::store::BotRow) -> Value {
    use crate::bdots_identity as i;

    let c = &row.config;
    let traits = i::build_traits(
        &c.avatar_color,
        &c.avatar_shape,
        c.avatar_look.as_deref(),
        c.avatar_photo.as_deref(),
        c.pinned,
        c.lead,
        c.hidden,
        c.notify,
        c.section.as_deref(),
        c.mode.as_deref(),
        c.catalog.as_deref(),
    );
    let band_name = i::band(c.lead, c.pinned);
    let section = i::section_label(c.section.as_deref());
    let score_traits = i::enabled_count(&traits) as u32;
    let total_traits = traits.len() as u32;
    let score = crate::bdots_activity::percent(score_traits as usize, total_traits as usize);

    json!({
        "name": c.name,
        "headline": i::identity_headline(&c.name, band_name, &section),
        "tone": i::identity_tone(&c.name, c.hidden),
        "band": band_name,
        "bandIcon": i::band_icon(band_name),
        "bandTone": i::band_tone(band_name),
        "section": section,
        "mode": i::mode_label(c.mode.as_deref()),
        "rank": i::rank(c.position),
        "color": i::color_label(&c.avatar_color),
        "colorIcon": i::color_icon(&c.avatar_color),
        "shape": i::shape_label(&c.avatar_shape),
        "look": i::look_label(c.avatar_look.as_deref()),
        "visible": i::is_visible(c.hidden),
        "score": score,
        "count": i::count_label(&traits),
        "summary": i::summary(&traits).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
        "traits": traits.iter().map(|t| json!({
            "id": t.id,
            "label": t.label,
            "detail": t.detail,
            "icon": t.icon,
            "tone": t.tone,
            "on": t.on,
            "stateIcon": i::state_icon(t.on),
            "stateTone": i::state_tone(t.on),
        })).collect::<Vec<_>>(),
    })
}

/// Connected accounts: classify the bot's connectors into a readable mix.
fn connectors_view(row: &crate::store::BotRow) -> Value {
    use crate::bdots_connectors as c;

    let names = &row.config.connectors;
    let cats: Vec<Value> = c::count_categories(names)
        .into_iter()
        .map(|(cat, count)| {
            json!({
                "kind": cat,
                "count": count,
                "icon": c::category_icon(cat),
                "tone": c::category_tone(cat),
                "percent": c::category_percent(count, names.len()),
                "bar": c::category_bar(count, names.len(), 8),
            })
        })
        .collect();

    json!({
        "headline": c::connector_headline(names),
        "tone": c::connector_tone(names),
        "total": names.len(),
        "distinct": c::distinct(names),
        "duplicates": c::duplicates(names),
        "chat": c::can_chat(names),
        "mail": c::can_mail(names),
        "code": c::can_code(names),
        "money": c::can_money(names),
        "summary": c::summary(names).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
        "categories": cats,
        "connectors": c::sorted(names).iter().map(|x| json!({
            "name": x.name,
            "category": x.category,
            "icon": x.icon,
            "tone": x.tone,
            "detail": x.detail,
        })).collect::<Vec<_>>(),
    })
}

/// Model tuning: the ACP config options and the fast-mode switch.
fn tuning_view(row: &crate::store::BotRow) -> Value {
    use crate::bdots_tuning as t;

    let lines: Vec<t::OptionLine> = row.config.model_options.iter().map(|(k, v)| t::option_line(k, v)).collect();
    let fast = row.config.fast_mode;

    json!({
        "headline": t::tuning_headline(&lines, fast),
        "tone": t::tuning_tone(&lines, fast),
        "count": t::count_label(&lines),
        "total": lines.len(),
        "on": t::on_count(&lines),
        "off": t::off_count(&lines),
        "fast": fast,
        "effort": t::effort_label(&lines),
        "effortIcon": t::effort_icon(&lines),
        "reasoning": t::reasoning_on(&lines),
        "summary": t::summary(&lines, fast).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
        "options": t::sorted(&lines).iter().map(|l| json!({
            "key": l.key,
            "title": l.title,
            "value": l.value,
            "icon": l.icon,
            "tone": l.tone,
        })).collect::<Vec<_>>(),
        "enabled": t::enabled_first(&lines, 6).iter().map(|l| json!({"title": l.title, "value": l.value, "icon": l.icon})).collect::<Vec<_>>(),
    })
}

/// Memory posture: the shared/harness switches and any memory skills.
fn memory_view(row: &crate::store::BotRow) -> Value {
    use crate::bdots_memory as m;

    let c = &row.config;
    let shared = c.shared_memory;
    let harness = c.harness_memory;
    let skills = &c.skills;
    let lines = m::build_lines(shared, harness, skills);
    let score = m::memory_score(shared, harness, skills);

    json!({
        "headline": m::memory_headline(shared, harness, skills),
        "label": m::memory_label(score),
        "tone": m::memory_tone(score),
        "score": score,
        "shared": m::shared_label(shared),
        "sharedIcon": m::shared_icon(shared),
        "sharedTone": m::shared_tone(shared),
        "sharedDetail": m::shared_detail(shared),
        "harness": harness,
        "harnessIcon": m::harness_icon(harness),
        "harnessTone": m::harness_tone(harness),
        "skills": m::memory_skill_count(skills),
        "on": m::on_count(shared, harness, skills),
        "hasAny": m::has_any(shared, harness, skills),
        "summary": m::summary(shared, harness, skills).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
        "lines": lines.iter().map(|l| json!({
            "id": l.id,
            "title": l.title,
            "detail": l.detail,
            "icon": l.icon,
            "tone": l.tone,
            "on": l.on,
            "stateIcon": m::state_icon(l.on),
            "stateTone": m::state_tone(l.on),
        })).collect::<Vec<_>>(),
    })
}

/// Workspace: the folder, agent command, verification command and browser profile.
fn workspace_view(row: &crate::store::BotRow) -> Value {
    use crate::bdots_workspace as w;

    let c = &row.config;
    let cwd = c.cwd.as_str();
    let command = c.command.as_deref();
    let verify = c.verify_command.as_deref();
    let profile = c.browser_profile.as_deref();
    let lines = w::build_lines(cwd, command, verify, profile);
    let score = w::workspace_score(cwd, command, verify, profile);

    json!({
        "headline": w::workspace_headline(cwd, command, verify, profile),
        "label": w::workspace_label(score),
        "tone": w::workspace_tone(score),
        "score": score,
        "folder": w::folder_name(cwd),
        "folderIcon": w::folder_icon(cwd),
        "folderTone": w::folder_tone(cwd),
        "set": w::set_count(cwd, command, verify, profile),
        "summary": w::summary(cwd, command, verify, profile).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
        "lines": lines.iter().map(|l| json!({
            "id": l.id,
            "label": l.label,
            "detail": l.detail,
            "icon": l.icon,
            "tone": l.tone,
            "set": l.set,
            "stateIcon": w::state_icon(l.set),
            "stateTone": w::state_tone(l.set),
        })).collect::<Vec<_>>(),
    })
}

/// Session and sync state: the live session, revision and read mark.
fn session_view(row: &crate::store::BotRow) -> Value {
    use crate::bdots_session as s;

    let session = row.session_id.as_deref();
    let rev = row.rev;
    let read = row.read_rev;
    let deleted = row.deleted;
    let lines = s::build_lines(session, rev, read, deleted);
    let score = s::sync_score(rev, read, deleted);

    json!({
        "headline": s::session_headline(rev, read, deleted),
        "label": s::sync_label(score),
        "tone": s::sync_tone(score),
        "score": score,
        "session": s::session_label(session),
        "sessionIcon": s::session_icon(session),
        "sessionTone": s::session_tone(session),
        "revision": s::revision_label(rev),
        "unread": s::unread_label(rev, read),
        "bar": s::read_bar(rev, read, 12),
        "deleted": deleted,
        "summary": s::summary(session, rev, read, deleted).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
        "lines": lines.iter().map(|l| json!({
            "id": l.id,
            "label": l.label,
            "detail": l.detail,
            "icon": l.icon,
            "tone": l.tone,
            "ok": l.ok,
            "stateIcon": s::state_icon(l.ok),
            "stateTone": s::state_tone(l.ok),
        })).collect::<Vec<_>>(),
    })
}

/// Advice: a prioritised list built from findings the host already has, no new I/O.
fn advice_view(row: &crate::store::BotRow, routines: usize, used: u64, limit: Option<u64>) -> Value {
    use crate::agent::approval_rules::Decision;
    use crate::bdots_advice as a;

    let c = &row.config;
    let mode = match c.permission {
        crate::store::Permission::Ask => "ask",
        crate::store::Permission::Auto => "auto",
    };
    let memory_skills: Vec<String> =
        c.skills.iter().filter(|s| crate::bdots_memory::is_memory_skill(s)).cloned().collect();
    let items = a::build_all(
        &c.name,
        &c.description,
        &c.cwd,
        c.model.as_deref(),
        routines,
        c.connectors.len(),
        c.skills.len(),
        c.fallbacks.len(),
        c.self_fallbacks,
        c.shared_memory,
        c.harness_memory,
        &memory_skills,
        mode,
        used,
        limit,
        row.rev,
        row.read_rev,
    );
    let score = a::readiness_score(&items);
    let _ = Decision::Allow; // keep the enum in scope for documentation of the mode mapping

    json!({
        "headline": a::advice_headline(&items),
        "label": a::readiness_label(score),
        "tone": a::readiness_tone(score),
        "score": score,
        "total": a::count_label(&items),
        "urgent": a::urgent_count(&items),
        "summary": a::summary(&items).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
        "items": a::top_advice(&items, 8).iter().map(|x| json!({
            "id": x.id,
            "title": x.title,
            "detail": x.detail,
            "icon": x.icon,
            "tone": x.tone,
            "priority": x.priority,
            "priorityLabel": a::priority_label(x.priority),
            "priorityIcon": a::priority_icon(x.priority),
            "priorityTone": a::priority_tone(x.priority),
        })).collect::<Vec<_>>(),
    })
}

/// Executive digest: a few lines built from values already computed above, no new I/O.
fn digest_view(
    health_score: u32,
    steps: usize,
    week_total: usize,
    week_trend: &str,
    routines_active: usize,
    routines_total: usize,
    memory_score: u32,
    sync_score: u32,
    advice_count: usize,
) -> Value {
    use crate::bdots_digest as d;

    let stats = d::build_stats(
        health_score,
        steps,
        week_total,
        week_trend,
        routines_active,
        routines_total,
        memory_score,
        sync_score,
        advice_count,
    );
    let score = d::overall_score(&stats);
    json!({
        "headline": d::digest_headline(&stats),
        "oneLine": d::one_line(&stats),
        "label": d::overall_label(score),
        "tone": d::overall_tone(score),
        "score": score,
        "areas": d::count_label(&stats),
        "onTrack": d::good_count(&stats),
        "attention": d::attention_count(&stats),
        "summary": d::summary(&stats).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
        "highlights": d::highlights(&stats, 3).iter().map(|s| json!({"id": s.id, "label": s.label, "value": s.value, "icon": s.icon, "tone": s.tone})).collect::<Vec<_>>(),
        "stats": d::sorted(&stats).iter().map(|s| json!({
            "id": s.id,
            "label": s.label,
            "value": s.value,
            "icon": s.icon,
            "tone": s.tone,
        })).collect::<Vec<_>>(),
    })
}

/// Time zones: the zones the bot's cron routines run in, relative to this computer.
fn timezone_view(routines: &[Value]) -> Value {
    use crate::bdots_timezone as z;

    let local_zone = crate::routines::local_zone();
    let zones: Vec<String> = routines
        .iter()
        .flat_map(|r| {
            r["schedules"]
                .as_array()
                .map_or(Vec::new(), |a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>())
        })
        .filter(|s| s.contains(" Ã‚Â· "))
        .map(|s| s.split(" Ã‚Â· ").nth(1).unwrap_or("").trim().to_owned())
        .collect();

    json!({
        "headline": z::zone_headline(&zones, &local_zone),
        "tone": z::zone_tone_headline(&zones),
        "local": z::local_label(&zones, &local_zone),
        "primary": z::zone_label(&z::primary_zone(&zones)),
        "zones": z::distinct_count(&zones),
        "schedules": z::count_label(&zones),
        "multi": z::is_multi_zone(&zones),
        "remote": z::has_remote(&zones, &local_zone),
        "summary": z::summary(&zones, &local_zone).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
        "all": z::sorted_lines(&zones, &local_zone).iter().map(|l| json!({
            "name": l.name,
            "label": l.label,
            "icon": l.icon,
            "tone": l.tone,
            "count": l.count,
            "local": l.local,
            "percent": z::zone_percent(&zones, &l.name),
            "bar": z::zone_bar(&zones, &l.name, 8),
        })).collect::<Vec<_>>(),
        "remoteList": z::remote_zones(&zones, &local_zone).iter().map(|l| json!({"label": l.label, "count": l.count})).collect::<Vec<_>>(),
    })
}

/// Pending approvals: cards waiting on this bot's user, shaped from host data.
fn approvals_view(hub: &Arc<Hub>, bot: &str, now: i64) -> Value {
    use crate::bdots_approvals as a;

    let entries = hub.store.pending_approvals(bot).unwrap_or_default();
    let lines: Vec<a::ApprovalLine> = entries
        .iter()
        .map(|e| a::approval_line(&e.id, &crate::store::message_text(&e.data), &e.data, now - e.created_at))
        .collect();
    let ages: Vec<i64> = entries.iter().map(|e| now - e.created_at).collect();

    json!({
        "headline": a::approval_headline(&lines),
        "tone": a::approval_tone(&lines),
        "total": a::count_label(&lines),
        "waiting": a::waiting_count(&lines),
        "urgent": a::urgent_count(&lines),
        "oldest": a::age_label(a::oldest_age(&lines, &ages)),
        "bar": a::urgency_bar(&lines, 12),
        "summary": a::summary(&lines).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
        "items": a::top_lines(&lines, 8).iter().map(|l| json!({
            "id": l.id,
            "title": l.title,
            "detail": l.detail,
            "age": l.age,
            "icon": l.icon,
            "tone": l.tone,
            "urgent": l.urgent,
        })).collect::<Vec<_>>(),
    })
}

/// Recent failures: tool errors grouped into plain categories, from the same history as activity.
fn failures_view(hub: &Arc<Hub>, bot: &str, now: i64) -> Value {
    use crate::bdots_failures as f;

    let list: Vec<f::Failure> = hub
        .store
        .history(bot, i64::MAX, 60)
        .unwrap_or_default()
        .into_iter()
        .filter(|e| e.kind == crate::store::EntryKind::Tool.as_str())
        .filter(|_| f::total(&[f::failure("x", None, 0)]) >= 0) // keep the shape uniform
        .rev()
        .filter_map(|e| {
            let name = e.data["title"].as_str().unwrap_or("tool").to_owned();
            let err = e.data.get("error");
            if err.is_none() && e.data["exitCode"].as_i64().unwrap_or(0) == 0 {
                return None;
            }
            Some(f::failure(&name, err, now - e.created_at))
        })
        .take(10)
        .collect();

    json!({
        "headline": f::failure_headline(&list),
        "tone": f::failure_tone_headline(&list),
        "total": f::count_label(&list),
        "refusals": f::refusal_count(&list),
        "rate": f::rate_limit_count(&list),
        "network": f::network_count(&list),
        "summary": f::summary(&list).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
        "categories": f::count_categories(&list).into_iter().map(|(cat, n)| json!({
            "kind": cat,
            "count": n,
            "icon": f::category_icon(cat),
            "tone": f::category_tone(cat),
            "percent": f::category_percent(&list, cat),
            "bar": f::category_bar(&list, cat, 8),
        })).collect::<Vec<_>>(),
        "items": f::sorted(&list).iter().take(8).map(|x| json!({
            "name": x.name,
            "kind": x.kind,
            "reason": x.reason,
            "age": x.age,
            "icon": x.icon,
            "tone": x.tone,
        })).collect::<Vec<_>>(),
    })
}

/// Conversation rhythm: the mix of entry kinds in the recent window.
fn conversation_view(hub: &Arc<Hub>, bot: &str) -> Value {
    use crate::bdots_conversation as c;

    let entries = hub.store.history(bot, i64::MAX, 80).unwrap_or_default();
    let kinds: Vec<&str> = entries.iter().map(|e| e.kind.as_str()).collect();

    json!({
        "headline": c::rhythm_headline(&kinds),
        "tone": c::rhythm_tone(&kinds),
        "line": c::rhythm_line(&kinds),
        "total": c::count_label(&kinds),
        "entries": kinds.len(),
        "dominant": c::dominant_kind(&kinds),
        "workHeavy": c::work_heavy(&kinds),
        "userLed": c::user_led(&kinds),
        "repliesPerMessage": c::reply_ratio(&kinds),
        "stepsPerMessage": c::work_ratio(&kinds),
        "summary": c::summary(&kinds).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
        "kinds": c::all_lines(&kinds).iter().map(|l| json!({
            "kind": l.kind,
            "label": l.label,
            "count": l.count,
            "icon": l.icon,
            "tone": l.tone,
            "percent": l.percent,
            "bar": l.bar,
        })).collect::<Vec<_>>(),
    })
}

/// Agent profile: the backend account, mode and fast switch.
fn agent_view(row: &crate::store::BotRow) -> Value {
    use crate::bdots_agent as a;

    let c = &row.config;
    let account = c.account.as_deref();
    let mode = c.mode.as_deref();
    let fast = c.fast_mode;
    let catalog = c.catalog.as_deref();
    let lines = a::build_lines(account, mode, fast, catalog);
    let score = a::agent_score(account, mode, fast, catalog);

    json!({
        "headline": a::agent_headline(account, mode, fast, catalog),
        "label": a::agent_label(score),
        "tone": a::agent_tone(score),
        "score": score,
        "account": a::account_label(account),
        "accountIcon": a::account_icon(account),
        "accountTone": a::account_tone(account),
        "mode": a::mode_label(mode),
        "modeIcon": a::mode_icon(mode),
        "modeTone": a::mode_tone(mode),
        "fast": fast,
        "fastIcon": a::fast_icon(fast),
        "fastTone": a::fast_tone(fast),
        "catalog": a::catalog_label(catalog),
        "summary": a::summary(account, mode, fast, catalog).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
        "lines": lines.iter().map(|l| json!({
            "id": l.id,
            "label": l.label,
            "detail": l.detail,
            "icon": l.icon,
            "tone": l.tone,
            "set": l.set,
            "stateIcon": a::state_icon(l.set),
            "stateTone": a::state_tone(l.set),
        })).collect::<Vec<_>>(),
    })
}

/// Fresh batch: use the latest bdots helpers to describe the bot's agent and tools in plain words.
fn fresh_view(row: &crate::store::BotRow, routines: usize) -> Value {
    use crate::bdots_fresh as f;

    let c = &row.config;
    let model = c.model.as_deref().unwrap_or("");
    let kinds: Vec<(&str, String)> = vec![
        ("agent", f::model_with_provider(model)),
        ("model", f::deployment_label(c.model.as_deref())),
        ("language", f::language_model(c.model.as_deref())),
        ("routines", f::turn_context_len(routines)),
    ];
    let resources = ["scripts/", "references/", "assets/"]
        .iter()
        .map(|p| {
            json!({
                "path": p,
                "kind": f::resource_kind(p),
                "script": f::is_script_path(p),
                "reference": f::is_reference_path(p),
                "asset": f::is_asset_path(p),
            })
        })
        .collect::<Vec<_>>();
    json!({
        "agent": f::model_with_provider(model),
        "deployment": f::deployment_label(c.model.as_deref()),
        "language": f::language_model(c.model.as_deref()),
        "receipt": f::receipt_id("r", &c.id),
        "profile": f::demo_profile_of(c.account.as_deref()),
        "summary": f::summary(&kinds).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
        "titles": serde_json::json!({
            "exec": f::ask_title("exec", &serde_json::json!({"command":"npm test"})),
            "write": f::ask_title("write", &serde_json::json!({"path":"/workspace/a.rs"})),
        }),
        "resources": resources,
    })
}

/// Prompt style: model naming and routine prompt composition from bdots' prompt source.
fn prompts_view(row: &crate::store::BotRow, routines: usize) -> Value {
    use crate::bdots_prompts as p;

    let model = row.config.model.as_deref().unwrap_or("");
    let zone = crate::routines::local_zone();
    let lines = p::routine_lines(&row.config.name, &row.config.id, true, routines, &zone);
    json!({
        "model": p::model_display(model),
        "context": p::context_label(1_000_000),
        "price": p::price_line(2.0, 10.0),
        "valid": p::is_valid_model(model),
        "checkIn": p::check_in_line(None),
        "zone": p::zone_text(&zone),
        "clock": p::schedule_icon(true),
        "watch": p::schedule_icon(false),
        "length": p::length_hint(lines.len()),
        "instruction": p::instruction_prefix(),
        "summary": p::summary(model, routines, &zone).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
        "lines": lines.iter().map(|l| serde_json::json!(l)).collect::<Vec<_>>(),
    })
}

/// Directory: the local bot summaries and email/integration helpers from latest bdots.
fn directory_view(row: &crate::store::BotRow) -> Value {
    use crate::bdots_directory as d;

    let summaries: Vec<Value> = Vec::new(); // the host knows this bot; roster-wide summaries stay in the client
    let email = d::email_label(&row.config.description);
    json!({
        "headline": d::directory_headline(&summaries),
        "tone": d::directory_tone(&summaries),
        "total": d::count_label(d::total(&summaries)),
        "ready": d::ready_count(&summaries),
        "unread": d::unread_count(&summaries),
        "busy": d::busy_count(&summaries),
        "percent": d::ready_percent(&summaries),
        "bar": d::ready_bar(&summaries, 12),
        "directory": d::directory_name(&row.config.id),
        "email": email,
        "routable": d::is_routable(&email),
        "routeIcon": d::route_icon(d::is_routable(&email)),
        "routeTone": d::route_tone(d::is_routable(&email)),
        "reason": d::directory_reason(true, d::is_routable(&email)),
        "summary": d::build_lines(&summaries).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
        "integrations": row.config.connectors.iter().map(|c| json!({
            "id": c,
            "name": d::integration_name(c),
            "endpoint": d::is_endpoint(c),
            "header": d::integration_header(c),
        })).collect::<Vec<_>>(),
    })
}

/// Transcript blocks: the last message's parts, shaped into display blocks.
fn blocks_view(hub: &Arc<Hub>, bot: &str) -> Value {
    use crate::bdots_blocks as b;

    let entry = hub.store.history(bot, i64::MAX, 1).ok().and_then(|v| v.into_iter().next());
    let value = entry.as_ref().map_or_else(|| serde_json::json!({"parts":[]}), |e| e.data.clone());
    let blocks = b::message_blocks(&value);
    let origin = b::origin_of(&value);

    json!({
        "headline": b::transcript_line(&blocks),
        "count": b::count_label(&blocks),
        "said": b::said_count(&blocks),
        "work": b::work_count(&blocks),
        "workOnly": b::work_only(&blocks),
        "quiet": b::is_quiet_message(&value),
        "origin": b::origin_label(&origin),
        "originIcon": b::origin_icon(&origin),
        "summary": b::summary(&blocks, &origin).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
        "blocks": blocks.iter().map(|x| json!({
            "kind": x.kind,
            "text": x.text,
            "icon": x.icon,
            "tone": x.tone,
            "says": x.says,
        })).collect::<Vec<_>>(),
    })
}

/// Public link access: modes, collections and routing, from the latest bdots source.
fn access_view(row: &crate::store::BotRow) -> Value {
    use crate::bdots_access as a;

    let mode = a::LinkMode::View; // this host exposes read-only insights; no write surface here
    let collections: Vec<String> = row.config.skills.clone();
    let visible = a::visible_collections(mode, &[], &collections);
    let managed = false; // email routing is owned by the host, not the bot's config

    json!({
        "mode": a::mode_label(mode),
        "modeIcon": a::mode_icon(mode),
        "modeTone": a::mode_tone(mode),
        "canWrite": a::can_write(mode),
        "form": a::is_form(mode),
        "count": a::count_label(visible.len()),
        "collections": visible.iter().map(|c| json!({"name": c, "valid": a::valid_collection(c)})).collect::<Vec<_>>(),
        "invalid": a::invalid_collections(&collections),
        "routing": a::routing_label(managed),
        "routingIcon": a::routing_icon(managed),
        "routingTone": a::routing_tone(managed),
        "liveName": a::live_name("user", &row.config.id, "insights"),
        "summary": a::summary(mode, visible.len(), 0, &[]).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
    })
}

/// Dictation: voice-to-text settings shaped with helpers from mercury-agent 1.5.4.
fn dictation_view(_row: &crate::store::BotRow) -> Value {
    use crate::bdots_dictation as d;

    let engine = "openai"; // the host's default speech engine; config exposes no override yet
    let language = None;
    let model = None;
    json!({
        "headline": d::dictation_headline(engine, language, model),
        "tone": d::dictation_tone(engine),
        "engine": d::engine_label(engine),
        "engineIcon": d::engine_icon(engine),
        "engineTone": d::engine_tone(engine),
        "model": d::model_label(model, engine),
        "language": d::language_label(language),
        "supported": d::is_supported(engine),
        "needsCommit": d::needs_commit(engine),
        "commitMs": d::commit_after_quiet_ms(),
        "count": d::count_label(0),
        "summary": d::summary(engine, language, model, 0).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
    })
}

/// Liveness: turn activity and cron delivery outcome from hermes-agent's pure helpers.
fn liveness_view(row: &crate::store::BotRow, hub: &Arc<Hub>, bot: &str, now: i64) -> Value {
    use crate::bdots_liveness as l;

    let entry = hub.store.history(bot, i64::MAX, 1).ok().and_then(|v| v.into_iter().next());
    let stamp = entry.as_ref().map_or(0, |e| e.created_at);
    let active = l::is_fresh(stamp, now, 180_000);
    let age = l::age_label(stamp, now);
    let generation = row.rev.max(0);
    let queued = json!({"status":"delivered"});
    let outcome = l::settled(&queued).unwrap_or("queued");

    json!({
        "headline": l::liveness_headline(active, &age),
        "tone": l::liveness_tone(active),
        "state": l::liveness_label(active),
        "icon": l::liveness_icon(active),
        "active": active,
        "age": age,
        "generation": generation,
        "heartbeat": l::HEARTBEAT_SECONDS,
        "due": l::persist_due(stamp, now),
        "outcome": l::outcome_label(outcome),
        "outcomeIcon": l::outcome_icon(outcome),
        "outcomeTone": l::outcome_tone(outcome),
        "summary": l::summary(active, &age, generation).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
    })
}

/// Context pruning policy from rakazo: page-state results and screenshot budgets.
fn context_view(hub: &Arc<Hub>, bot: &str) -> Value {
    use crate::bdots_context as c;

    let entries = hub.store.history(bot, i64::MAX, 40).unwrap_or_default();
    let mut page = 0;
    let mut screenshots = 0;
    for e in &entries {
        let tool = e.data["title"].as_str().unwrap_or("");
        let parts: Vec<Value> = e.data["parts"].as_array().map_or(Vec::new(), |a| a.clone());
        if c::is_page_state_tool(tool)
            && !c::is_error_result(&e.data)
            && c::is_large_page(&e.data["text"].as_str().unwrap_or(""))
        {
            page += 1;
        }
        if c::is_screenshot(tool, &parts) {
            screenshots += 1;
        }
    }
    let keep = c::default_screenshot_keep();
    json!({
        "headline": format!("{} page states Ã‚Â· {} screenshots", c::count_label(page), c::count_label(screenshots)),
        "page": c::count_label(page),
        "screenshots": c::count_label(screenshots),
        "pageKeep": c::default_page_keep(),
        "screenshotKeep": keep,
        "staleMin": c::stale_min_chars(),
        "pageNote": c::page_note(),
        "screenshotNote": c::screenshot_note(),
        "pruned": c::prune_icon(screenshots > keep),
        "tone": c::prune_tone(screenshots > keep),
        "summary": c::summary(page, screenshots, keep).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
    })
}

/// OpenDots-style shaping: Learning settings and internal message prefixes.
fn opendots_view(hub: &Arc<Hub>, bot: &str) -> Value {
    use crate::bdots_opendots as o;

    let container = None; // Learning containers are a client-only capability in this host
    let delivery = false;
    let entries = hub.store.history(bot, i64::MAX, 40).unwrap_or_default();
    let internal = entries.iter().filter(|e| o::is_internal(&crate::store::message_text(&e.data))).count();

    json!({
        "headline": format!("Learning {} Ã‚Â· {} internal", if o::valid_container(container) { "ready" } else { "not set" }, internal),
        "container": container.unwrap_or("none"),
        "valid": o::valid_container(container),
        "delivery": delivery,
        "deliveryError": o::delivery_error(container, delivery),
        "learningIcon": o::learning_icon(o::valid_container(container)),
        "learningTone": o::learning_tone(o::valid_container(container)),
        "internal": internal,
        "scheduledLabel": o::scheduled_label(""),
        "voiceLabel": o::voice_label(""),
        "summary": o::summary(container, delivery, internal).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
    })
}

/// OpenBot-style run model: efforts, gateway routes and plan threads.
fn openbot_view(row: &crate::store::BotRow) -> Value {
    use crate::bdots_openbot as o;

    let model = row.config.model.as_deref();
    let effort = row.config.model_options.get("effort").map(String::as_str);
    let route = "deployment";
    json!({
        "headline": o::run_headline(model, effort, route),
        "tone": o::run_tone(route),
        "engine": o::bot_id(),
        "model": o::model_choice(model, effort),
        "effort": effort.map_or("Default", o::effort_label),
        "effortIcon": effort.map_or_else(|| "brain", o::effort_icon),
        "effortTone": effort.map_or_else(|| "secondary", o::effort_tone),
        "route": o::route_label(route),
        "routeIcon": o::route_icon(route),
        "plan": o::uses_plan(route),
        "thread": o::claude_thread_id(&row.config.id, "main"),
        "responsesApi": model.is_some_and(o::requires_responses_api),
        "summary": o::summary(model, effort, route).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
    })
}

/// Agentes-chat-style context summary: window, auto mode and timeline limits.
fn agenteschat_view(row: &crate::store::BotRow, used: u64) -> Value {
    use crate::bdots_agenteschat as a;

    let window = a::effective_window(None, row.config.model.as_deref());
    let auto = row.config.mode.as_deref().is_some_and(|m| m.eq_ignore_ascii_case("auto"));
    let pct = crate::bdots_activity::percent(used as usize, window as usize);
    json!({
        "headline": a::context_headline(used, window),
        "window": a::limit_label(window),
        "windowIcon": a::limit_icon(window),
        "windowTone": a::limit_tone(window),
        "used": a::context_size(used),
        "percent": pct,
        "auto": a::auto_label(auto),
        "autoTone": a::auto_tone(auto),
        "autoEfforts": a::auto_efforts(),
        "timeout": a::AUTO_MODEL_TIMEOUT_MS,
        "placeKept": a::PLACE_KEPT_MS,
        "groupWindow": a::GROUP_WINDOW_MS,
        "summary": a::summary(used, window, auto).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
    })
}

/// Text hygiene from agentes-chat's plain text helpers: addresses, hidden marks and naming.
fn textfmt_view(row: &crate::store::BotRow, hub: &Arc<Hub>, bot: &str) -> Value {
    use crate::bdots_textfmt as t;

    let entries = hub.store.history(bot, i64::MAX, 40).unwrap_or_default();
    let mut valid = 0;
    let mut invalid = 0;
    let mut hidden = 0;
    let mut password_like = 0;
    for e in &entries {
        let text = crate::store::message_text(&e.data);
        let (found_valid, found_invalid) = t::emails_from(&text, &[]);
        valid += found_valid.len();
        invalid += found_invalid.len();
        if t::has_invisible(&text) {
            hidden += 1;
        }
        if t::looks_like_password(&text) {
            password_like += 1;
        }
    }
    let name = &row.config.name;
    let slug = t::slugify(name);
    json!({
        "headline": format!("{} Ã‚Â· {} emails Ã‚Â· {} hidden", slug, t::count_label(valid + invalid), hidden),
        "tone": t::hygiene_tone(valid, invalid, hidden),
        "slug": slug,
        "handle": t::handle_from(name),
        "excerpt": t::excerpt(name, 48),
        "validEmails": valid,
        "invalidEmails": invalid,
        "hidden": hidden,
        "passwordLike": password_like,
        "typoFix": t::email_typo_fix("ana@gmial.com").unwrap_or_default(),
        "summary": t::summary(&slug, valid, invalid, hidden).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
    })
}

/// Locale-aware clock, calendar and number formatting from agentes-chat's format helpers.
fn localfmt_view(now: i64, used: u64) -> Value {
    use crate::bdots_localfmt as f;

    let locale = "en-US";
    let today = f::ms_to_iso(now);
    let earlier = f::ms_to_iso(now - 3_600_000);
    let percent = crate::bdots_activity::percent(used as usize, 200_000);
    json!({
        "headline": f::when_at(locale, &today, &today),
        "tone": if percent > 80 { "attention" } else { "good" },
        "locale": locale,
        "clock": f::format_time(locale, &today),
        "day": f::day_label(locale, &today, &today),
        "weekday": f::format_weekday(locale, &today),
        "shortDate": f::format_short_date(locale, &today, true),
        "month": f::format_month_year(locale, &today),
        "relative": f::relative_time(locale, &earlier, &today),
        "timeAgo": f::time_ago(&earlier, &today),
        "count": f::format_int(locale, used as f64),
        "tokens": f::format_tokens_short(locale, used as f64),
        "spend": f::format_usd(locale, 0.42),
        "budget": f::format_percent(locale, f64::from(percent)),
        "ordinal": f::ordinal_form(locale, 3),
        "summary": f::summary(locale, &today, &today).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
    })
}

/// Markdown prose shaping from agentes-chat's safe renderer, over the bot's recent messages.
fn markdown_view(hub: &Arc<Hub>, bot: &str) -> Value {
    use crate::bdots_markdown as m;

    let entries = hub.store.history(bot, i64::MAX, 40).unwrap_or_default();
    let mut blocks = 0;
    let mut links = 0;
    let mut mentions = 0;
    let mut wide = false;
    let mut preview = String::new();
    for e in &entries {
        let text = crate::store::message_text(&e.data);
        blocks += m::plain_lines(&text).len();
        links += m::wiki_links_in(&text).len();
        mentions += m::mention_count(&text);
        wide |= m::has_wide_block(&text);
        if preview.is_empty() {
            preview = m::plain_line(&text, 80);
        }
    }
    json!({
        "headline": format!("{} Ã‚Â· {} links Ã‚Â· {} mentions", m::count_label(blocks), links, mentions),
        "tone": if wide { "accent" } else { "good" },
        "preview": preview,
        "blocks": blocks,
        "links": links,
        "mentions": mentions,
        "wide": wide,
        "heading": m::heading_id("Insights"),
        "summary": m::summary(blocks, links, mentions, wide).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
    })
}

/// Notification presentation and delivery policy from hermes-agent's gateway helpers.
fn notify_view(hub: &Arc<Hub>, bot: &str) -> Value {
    use crate::bdots_notify as n;

    let entries = hub.store.history(bot, i64::MAX, 40).unwrap_or_default();
    let diagnostic = entries.iter().filter(|e| n::classify_event(&e.data)).count();
    let freeform = entries.iter().filter(|e| n::is_freeform_event(e.data["type"].as_str().unwrap_or(""))).count();
    let failed = entries.iter().filter(|e| e.data["error"].is_string()).count();
    let delivered = entries.len().saturating_sub(failed);
    let muted = entries.iter().any(|e| e.data["suppress_warning_notifications"] == true);
    let state = if failed > 0 { "failed" } else { "delivered" };
    json!({
        "headline": n::delivery_headline(delivered, failed, muted),
        "tone": n::state_tone(state),
        "state": n::state_label(state),
        "stateIcon": n::state_icon(state),
        "marker": n::marker_for(state),
        "diagnostic": diagnostic,
        "freeform": freeform,
        "delivered": delivered,
        "failed": failed,
        "muted": muted,
        "maxOutput": n::MAX_PLATFORM_OUTPUT,
        "maxAttempts": n::MAX_ATTEMPTS,
        "floodDefault": n::FLOOD_RETRY_DEFAULT,
        "floodCap": n::FLOOD_RETRY_CAP,
        "retryDelay": n::flood_retry_delay(30.0),
        "obligation": n::obligation_id(bot, "insights", &format!("{delivered}:{failed}")),
        "summary": n::summary(delivered, failed, 0, muted).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
    })
}

/// Untrusted mail/database text shaping and API-key detection from agentes-chat.
fn mailtext_view(row: &crate::store::BotRow, hub: &Arc<Hub>, bot: &str) -> Value {
    use crate::bdots_mailtext as t;

    let entries = hub.store.history(bot, i64::MAX, 40).unwrap_or_default();
    let mut keys = 0;
    let mut addresses = 0;
    for e in &entries {
        let text = crate::store::message_text(&e.data);
        if t::looks_like_api_key(&text).is_some() {
            keys += 1;
        }
        addresses += crate::bdots_textfmt::addresses_in(&text).len();
    }
    let columns = vec!["id".to_owned(), "title".to_owned()];
    let rows: Vec<Vec<Value>> = entries
        .iter()
        .take(3)
        .map(|e| vec![json!(e.id), json!(t::one_line(&crate::store::message_text(&e.data), 40))])
        .collect();
    let (table, shown, cut) = t::format_rows(&columns, &rows);
    let inbox = "insights@codync.local";
    json!({
        "headline": format!("{} rows Ã‚Â· {} addresses Ã‚Â· {} keys", shown, addresses, keys),
        "tone": if keys > 0 { "attention" } else { "good" },
        "address": t::format_address(Some(&row.config.name), inbox),
        "mailbox": t::mailbox_of(inbox),
        "domain": t::address_domain(inbox),
        "valid": t::is_email_address(inbox),
        "keys": keys,
        "addresses": addresses,
        "rows": shown,
        "columns": columns.len(),
        "cut": cut,
        "maxBody": t::MAX_BODY_CHARS,
        "maxRows": t::MAX_ROWS,
        "maxValue": t::MAX_VALUE,
        "preview": t::one_line(&table, 100),
        "summary": t::summary(columns.len(), shown, keys, cut).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
    })
}

/// Connection selection and state from rakazo's connection context.
fn connstate_view(hub: &Arc<Hub>, bot: &str, now: i64) -> Value {
    use crate::bdots_connstate as c;

    let entries = hub.store.history(bot, i64::MAX, 40).unwrap_or_default();
    let mut rows: Vec<Value> = entries.iter().filter_map(|e| e.data.get("connection").cloned()).collect();
    if rows.is_empty() {
        rows.push(json!({"bot": bot, "state": "connected", "updatedAt": now, "enabled": true}));
    }
    let mine = c::select_connections(&rows, bot);
    let connected = c::connected_count(&rows);
    let stale = c::stale_count(&rows, now, 180_000);
    let conn_state = mine.first().map_or("unknown", |r| r["state"].as_str().unwrap_or("unknown"));
    let selected = mine.first().map_or("default", |r| c::channel_label(r["channel"].as_str().unwrap_or("")));
    json!({
        "headline": format!("{} Ã‚Â· {} connected Ã‚Â· {} stale", selected, connected, stale),
        "tone": c::state_tone(conn_state),
        "selected": selected,
        "state": c::state_label(conn_state).to_owned(),
        "connected": connected,
        "channels": mine.len(),
        "stale": stale,
        "backoff": c::backoff_ms(stale as u32),
        "icon": c::state_icon(conn_state),
        "summary": c::summary(connected, mine.len(), stale, c::backoff_ms(stale as u32)).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
    })
}

/// Evaluation scores and verdicts from hermes-agent's eval metrics.
fn eval_view(hub: &Arc<Hub>, bot: &str) -> Value {
    use crate::bdots_eval as e;

    let entries = hub.store.history(bot, i64::MAX, 40).unwrap_or_default();
    let scores: Vec<u32> =
        entries.iter().filter_map(|entry| entry.data["score"].as_u64().map(|v| e::clamp_score(v as i64))).collect();
    let score = e::average(&scores);
    let threshold = e::threshold_for("normal");
    let verdict = if scores.is_empty() { "pending" } else { e::verdict(score, threshold) };
    let grade = if scores.is_empty() { "Ã¢â‚¬â€" } else { e::grade(score) };
    json!({
        "headline": if scores.is_empty() { "No eval samples".to_owned() } else { format!("{} Ã‚Â· {} Ã‚Â· {}", verdict, grade, score) },
        "tone": e::verdict_tone(verdict),
        "score": score,
        "verdict": verdict.to_owned(),
        "threshold": threshold,
        "samples": scores.len(),
        "grade": grade.to_owned(),
        "icon": e::grade_icon(grade),
        "summary": e::summary(score, threshold, scores.len()).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
    })
}

/// Search shaping from agentes-chat's query and filter helpers.
fn search_view(hub: &Arc<Hub>, bot: &str) -> Value {
    use crate::bdots_search as s;

    let entries = hub.store.history(bot, i64::MAX, 40).unwrap_or_default();
    let rows: Vec<Value> =
        entries.iter().map(|e| json!({"title": crate::store::message_text(&e.data), "kind": "chat"})).collect();
    let query = bot.to_owned();
    let terms = s::query_terms(&query);
    let hits = s::filter_rows(&rows, &terms, "title").len();
    let filtered = s::apply_kind_filter(&rows, &[]).len();
    let score = rows.first().map_or(0, |r| s::relevance_score(r["title"].as_str().unwrap_or(""), &terms));
    let empty = s::is_empty_query(&query) || hits == 0;
    json!({
        "headline": format!("{} Ã‚Â· {} hits", s::hit_label(hits), query),
        "tone": s::search_tone(empty),
        "query": query,
        "hits": hits,
        "filtered": filtered,
        "score": score,
        "empty": empty,
        "icon": s::search_icon(empty),
        "summary": s::summary(hits, filtered, score).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
    })
}

/// Appearance and colour tokens from rakazo's ui-tokens package.
fn appearance_view() -> Value {
    use crate::bdots_appearance as a;

    let preference = "system";
    let appearance = a::resolve_appearance(preference, "light");
    let (background, text, accent) = a::tokens_for_appearance(appearance);
    json!({
        "headline": format!("{} Ã‚Â· {} Ã‚Â· {} pt body", a::appearance_label(preference), crate::bdots_textfmt::upper_first(appearance), a::type_size("body")),
        "tone": if a::is_dark(appearance) { "accent" } else { "good" },
        "preference": a::appearance_label(preference),
        "appearance": crate::bdots_textfmt::upper_first(appearance),
        "icon": a::appearance_icon(preference),
        "background": background,
        "text": text,
        "foreground": a::contrast_foreground(background),
        "accent": accent,
        "radius": a::RADIUS,
        "bodySize": a::type_size("body"),
        "bodyLine": a::type_line_height("body"),
        "fontScale": a::clamp_font_scale(1.0),
        "maxScale": a::max_font_scale(),
        "botColor": a::bot_color(0),
        "summary": a::summary(preference, appearance, 1.0).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
    })
}

/// Account quota windows and reset labels from hermes-agent's account usage module.
fn quota_view(used: u64) -> Value {
    use crate::bdots_quota as q;

    let used_pct = crate::bdots_activity::percent(used as usize, 200_000) as f64;
    let remaining = q::remaining_percent(used_pct);
    let reset = q::reset_label(Some(7_200));
    let scope = "account";
    let windows = vec![("session".to_owned(), used_pct), ("week".to_owned(), used_pct / 2.0)];
    json!({
        "headline": q::window_headline("session", used_pct, &reset),
        "tone": q::usage_tone(used_pct),
        "icon": q::usage_icon(used_pct),
        "usedPct": used_pct.round() as i64,
        "remaining": remaining.round() as i64,
        "reset": reset,
        "resetPhrase": q::reset_phrase(Some(7_200)),
        "depleted": q::is_depleted(used_pct),
        "low": q::is_low(used_pct, 80.0),
        "scope": q::scope_label(scope),
        "scopeIcon": q::scope_icon(scope),
        "status": q::status_line(q::is_depleted(used_pct), false),
        "windows": windows.len(),
        "bpFull": q::BP_FULL,
        "summary": q::summary(used_pct, remaining, windows.len(), &reset).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
    })
}

/// Locale registry and plural rules from agentes-chat's i18n package.
fn i18n_view() -> Value {
    use crate::bdots_i18n as i;

    let code = i::DEFAULT_LOCALE;
    let tag = "en-US";
    let script = i::script_of(code);
    json!({
        "headline": i::locale_label(code),
        "tone": if i::is_rtl(code) { "attention" } else { "good" },
        "code": code,
        "native": i::locale_native(code),
        "english": i::locale_english(code),
        "intl": i::intl_locale(code, &[tag]),
        "week": i::week_start(code),
        "weekLabel": i::week_start_label(code),
        "script": i::script_label(script),
        "direction": i::script_direction(script),
        "rtl": i::is_rtl(code),
        "plural": i::plural_key(code, 2),
        "pluralFrom": i::plural_form(code, "many", "other"),
        "categories": i::plural_categories(code),
        "locales": i::LOCALE_CODES.len(),
        "summary": i::summary(code, tag, i::plural_key(code, 2)).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
    })
}

/// Stream delivery policy from hermes-agent's stream mixin.
fn stream_view(hub: &Arc<Hub>, bot: &str) -> Value {
    use crate::bdots_stream as s;

    let entries = hub.store.history(bot, i64::MAX, 40).unwrap_or_default();
    let mut held = 0;
    let mut consumers = 0;
    let mut chunks = 0;
    for e in &entries {
        let text = crate::store::message_text(&e.data);
        if e.data["display_kind"] == "hidden" {
            held += 1;
        }
        if e.data["stream_delta_callback"] == true {
            consumers += 1;
        }
        chunks += s::chunk_count(&text, 200);
    }
    let last = entries.first().map(|e| crate::store::message_text(&e.data)).unwrap_or_default();
    let interim = s::normalize_interim_text(&last);
    let streamed = s::chunk_text(&interim, 40).into_iter().next().unwrap_or_default();
    let remaining = s::visible_text(&streamed, &interim);
    json!({
        "headline": format!("{} Ã‚Â· {} held Ã‚Â· {} live", s::count_label(chunks), held, consumers),
        "tone": if held > 0 { "attention" } else { "good" },
        "held": held,
        "consumers": consumers,
        "chunks": chunks,
        "remaining": remaining,
        "writer": bot,
        "summary": s::summary(chunks, held > 0, consumers > 0).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
    })
}

/// Automation blueprints from hermes-agent's cron catalog.
fn blueprint_view() -> Value {
    use crate::bdots_blueprint as b;

    let template = "{minute} {hour} * * {dow}";
    let mut values = std::collections::BTreeMap::new();
    values.insert("minute".to_owned(), "0".to_owned());
    values.insert("hour".to_owned(), "8".to_owned());
    let missing = b::unfilled_placeholders(template, &values);
    json!({
        "headline": b::humanize_schedule(template),
        "tone": if missing.is_empty() { "good" } else { "attention" },
        "template": template,
        "cron": b::fill_template(template, &values),
        "missing": missing,
        "slots": b::placeholders(template).len(),
        "schedule": b::weekday_label("weekdays"),
        "slash": b::blueprint_slash_command("daily", &values),
        "deeplink": b::blueprint_deeplink("daily"),
        "time": b::format_time_parts(8, 0),
        "valid": b::valid_key("daily"),
        "summary": b::summary(b::placeholders(template).len(), b::cron_fields(template), missing.len(), missing.is_empty()).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
    })
}

/// Idle deferral and review queue from hermes-agent's review idle queue.
fn review_view() -> Value {
    use crate::bdots_review as r;

    let mode = r::defer_mode(Some("auto"));
    let max_age = r::defer_max_age_s(None);
    let now = 1_000.0;
    let quiet_since = Some(980.0);
    let live = 0;
    let settled = r::is_settled(live, quiet_since, now, r::IDLE_SETTLE_S);
    let mut pending = std::collections::BTreeMap::new();
    pending.insert("session-a".to_owned(), 970.0);
    let dispatchable = r::dispatchable_sessions(&pending, now, max_age, settled, r::is_deferred(mode, true));
    json!({
        "headline": format!("{} Ã‚Â· {} queued Ã‚Â· {}", r::review_mode_label(mode), pending.len(), r::idle_label(settled)),
        "tone": r::idle_tone(settled),
        "mode": r::review_mode_label(mode),
        "modeIcon": r::review_mode_icon(mode),
        "maxAge": max_age,
        "settled": settled,
        "live": live,
        "queued": pending.len(),
        "dispatchable": dispatchable,
        "pollMs": r::next_poll_ms(),
        "idle": r::idle_label(settled),
        "summary": r::summary(pending.len(), live, settled, mode).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
    })
}

/// Display-only history commentary projection from hermes-agent.
fn history_view(hub: &Arc<Hub>, bot: &str) -> Value {
    use crate::bdots_history as h;

    let entries = hub.store.history(bot, i64::MAX, 40).unwrap_or_default();
    let messages: Vec<Value> = entries.iter().map(|e| e.data.clone()).collect();
    let projected = h::project_history(&messages, true);
    let commentary: usize = messages.iter().map(h::commentary_count).sum();
    let finals: usize = messages.iter().map(h::final_count).sum();
    let withheld = projected.iter().filter(|row| row["withheld"] == true).count();
    let preview = messages
        .first()
        .map(|row| h::visible_commentary(&h::flatten_message_text(&row["content"])))
        .unwrap_or_default();
    json!({
        "headline": format!("{} Ã‚Â· {} commentary Ã‚Â· {} final", h::count_label(messages.len()), commentary, finals),
        "tone": if withheld > 0 { "attention" } else { "good" },
        "messages": messages.len(),
        "commentary": commentary,
        "finals": finals,
        "withheld": withheld,
        "preview": crate::bdots_more::shorten(&preview, 80),
        "visible": h::visible_length(&preview),
        "summary": h::summary(messages.len(), commentary, finals, withheld).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
    })
}

/// Provider API error classification from hermes-agent's error summary mixin.
fn apierror_view(hub: &Arc<Hub>, bot: &str) -> Value {
    use crate::bdots_apierror as a;

    let entries = hub.store.history(bot, i64::MAX, 40).unwrap_or_default();
    let mut samples = 0;
    let mut status = None;
    let mut text = String::new();
    for e in &entries {
        let error = &e.data["error"];
        let message = error["message"].as_str().unwrap_or("");
        if !message.is_empty() {
            samples += 1;
            status = error["status"].as_u64().and_then(|code| u16::try_from(code).ok()).or(status);
            if text.is_empty() {
                text = message.to_owned();
            }
        }
    }
    let class = a::error_class(status, &text);
    json!({
        "headline": format!("{} Ã‚Â· {}", a::class_label(class), a::status_label(status)),
        "tone": a::class_tone(class),
        "icon": a::class_icon(class),
        "class": class,
        "classLabel": a::class_label(class),
        "status": a::status_label(status),
        "retryable": a::is_retryable(status, &text),
        "streamParse": a::is_stream_parse_error(&text),
        "network": a::is_network_error(&text),
        "samples": samples,
        "preview": a::redact_error(&text),
        "summary": a::summary(status, class, a::is_retryable(status, &text), samples).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
    })
}

/// Memory-context fencing and output sanitisation from hermes-agent.
fn memoryctx_view(hub: &Arc<Hub>, bot: &str) -> Value {
    use crate::bdots_memoryctx as m;

    let entries = hub.store.history(bot, i64::MAX, 40).unwrap_or_default();
    let mut fenced = 0;
    let mut notes = 0;
    let mut hidden = 0;
    let mut sample = String::new();
    for e in &entries {
        let text = crate::store::message_text(&e.data);
        if m::has_fence(&text) {
            fenced += 1;
        }
        if m::has_system_note(&text) {
            notes += 1;
        }
        let clean = m::sanitize_context(&text);
        if clean.chars().count() < text.chars().count() {
            hidden += 1;
        }
        if sample.is_empty() {
            sample = clean;
        }
    }
    json!({
        "headline": format!("{} fenced Ã‚Â· {} hidden", fenced, hidden),
        "tone": m::context_tone(fenced > 0, hidden),
        "icon": m::context_icon(fenced > 0),
        "fenced": fenced,
        "notes": notes,
        "hidden": hidden,
        "preview": m::bound_context(&sample, 80),
        "block": m::bound_context(&m::build_memory_context_block(&sample), 120),
        "summary": m::summary(fenced > 0, notes, hidden, sample.chars().count()).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
    })
}

/// Search ranking helpers from T-85's agentes-chat port (RRF, operators, recency).
fn searchextra_view(hub: &Arc<Hub>, bot: &str) -> Value {
    use crate::bdots_search_extra as s;

    let entries = hub.store.history(bot, i64::MAX, 40).unwrap_or_default();
    let query = bot.to_owned();
    let total = entries.len();
    let returned = total.min(8);
    let score = s::recency_boost(s::reciprocal_rank(0), 0.0);
    let summary = s::search_summary(&query, total, returned, score);
    let matched = entries.iter().filter(|e| s::matches_words(&crate::store::message_text(&e.data), &query)).count();
    json!({
        "headline": format!("{} Ã‚Â· {} matched Ã‚Â· {:.3}", summary["totalLabel"].as_str().unwrap_or("0"), matched, score),
        "tone": if summary["empty"] == true { "secondary" } else { "good" },
        "query": summary["query"],
        "terms": summary["terms"],
        "total": total,
        "returned": returned,
        "hasMore": summary["hasMore"],
        "empty": summary["empty"],
        "score": format!("{score:.3}"),
        "totalLabel": summary["totalLabel"],
        "ops": s::SEARCH_OPS.len(),
        "sort": s::search_sort_for(None, &query),
        "matched": matched,
        "summary": vec![
            json!({"key": "total", "value": summary["totalLabel"]}),
            json!({"key": "matched", "value": matched.to_string()}),
            json!({"key": "ops", "value": s::SEARCH_OPS.len().to_string()}),
            json!({"key": "sort", "value": s::search_sort_for(None, &query)}),
        ],
    })
}

/// Static metrics and judge parsing from T-86's hermes-agent eval port.
fn evalextra_view(hub: &Arc<Hub>, bot: &str) -> Value {
    use crate::bdots_eval_extra as e;

    let entries = hub.store.history(bot, i64::MAX, 40).unwrap_or_default();
    let source = entries.first().map(|e| crate::store::message_text(&e.data)).unwrap_or_default();
    let lines = [100_u64, 1_500, 2_500];
    json!({
        "headline": format!("{} lines Ã‚Â· {} median Ã‚Â· {} over 1k", e::source_line_count(&source), e::median_file_lines(&lines), e::count_gt(&lines, 1_000)),
        "tone": if e::count_gt(&lines, 2_000) > 0 { "attention" } else { "good" },
        "lines": e::source_line_count(&source),
        "code": e::code_line_count(&source),
        "median": e::median_file_lines(&lines),
        "p90": e::percentile_pick(&lines, 0.9),
        "over1k": e::count_gt(&lines, 1_000),
        "over2k": e::count_ge(&lines, 2_000),
        "skip": e::skip_top_dir("tests"),
        "module": e::module_name_for_path("agent/foo.py"),
        "verdicts": e::JUDGE_VERDICTS.len(),
        "summary": vec![
            json!({"key": "lines", "value": e::source_line_count(&source).to_string()}),
            json!({"key": "median", "value": e::median_file_lines(&lines).to_string()}),
            json!({"key": "over1k", "value": e::count_gt(&lines, 1_000).to_string()}),
            json!({"key": "verdicts", "value": e::JUDGE_VERDICTS.len().to_string()}),
        ],
    })
}

/// Connection selection from T-87's rakazo port.
fn connextra_view(hub: &Arc<Hub>, bot: &str) -> Value {
    use crate::bdots_connstate_extra as c;

    let entries = hub.store.history(bot, i64::MAX, 40).unwrap_or_default();
    let mut rows: Vec<Value> = entries.iter().filter_map(|e| e.data.get("connection").cloned()).collect();
    if rows.is_empty() {
        rows.push(json!({"connectorId":"desktop","provider":"local","status":"connected"}));
    }
    let channels = c::connected_channels(&rows);
    let providers = c::connected_providers(&rows);
    json!({
        "headline": format!("{} channels Ã‚Â· {} providers", channels.len(), providers.len()),
        "tone": if channels.is_empty() { "attention" } else { "good" },
        "channels": channels,
        "providers": providers,
        "selected": c::select_run_connections(&rows, &[]).len(),
        "rows": rows.len(),
        "context": c::connected_context(&rows),
        "summary": vec![
            json!({"key": "channels", "value": channels.len().to_string()}),
            json!({"key": "providers", "value": providers.len().to_string()}),
            json!({"key": "rows", "value": rows.len().to_string()}),
            json!({"key": "state", "value": c::STATUS_CONNECTED}),
        ],
    })
}

/// Keyboard shortcut resolution from rakazo's shell shortcuts.
fn shortcuts_view() -> Value {
    use crate::bdots_shortcuts as k;

    let host = k::ShortcutHost { desktop: true, apple: false };
    let mut keys = k::KeyMods::default();
    keys.ctrl = true;
    let commands = ["command-menu", "new", "toggle-sidebar", "focus-composer", "find", "shortcuts"];
    let resolved: Vec<Value> = commands
        .iter()
        .map(|command| {
            serde_json::json!({
                "command": command,
                "label": k::command_label(command),
                "icon": k::command_icon(command),
                "tone": k::command_tone(command, host),
            })
        })
        .collect();
    json!({
        "headline": format!("{} shortcuts Â· {}", k::count_label(commands.len()), k::quote_shortcut_label(host)),
        "tone": "good",
        "modifier": if host.apple { "âŒ˜" } else { "Ctrl" },
        "quote": k::quote_shortcut_label(host),
        "commandMenu": k::shell_shortcut("k", keys, host),
        "primary": k::primary_modifier(keys, host.apple),
        "browserShift": k::browser_needs_shift("find", k::ShortcutHost::default()),
        "resolved": resolved,
        "summary": k::summary(commands.len(), 3, host.apple),
    })
}

/// Owner commands and command-palette shaping from rakazo.
fn palette_view(hub: &Arc<Hub>, bot: &str) -> Value {
    use crate::bdots_palette as p;

    let entries = hub.store.history(bot, i64::MAX, 40).unwrap_or_default();
    let mut command = "message";
    let mut bots: Vec<Value> = Vec::new();
    for e in &entries {
        let text = crate::store::message_text(&e.data);
        if let Some(found) = p::parse_messaging_command(&text) {
            command = found;
        }
        let name = e.data["title"].as_str().unwrap_or("");
        bots.push(json!({"name": name, "description": "", "preview": crate::bdots_more::shorten(&text, 80)}));
    }
    let needle = bot;
    let filtered: Vec<Value> = p::filter_bots(&bots, needle).into_iter().cloned().collect();
    let ranked = p::rank_rows(&filtered, needle, "name");
    json!({
        "headline": format!("{} Â· {} results Â· {}", p::command_class_label(command), ranked.len(), p::palette_modifier(false)),
        "tone": p::command_class_tone(command),
        "icon": p::command_class_icon(command),
        "command": p::command_class_label(command),
        "needle": p::needle_of(needle),
        "results": ranked.len(),
        "recentPages": p::RECENT_PAGES,
        "commands": p::MESSAGING_COMMANDS.len(),
        "bots": bots.len(),
        "summary": p::summary(p::MESSAGING_COMMANDS.len(), bots.len(), ranked.len(), ranked.len()),
    })
}

/// Model-picker usage gauges from hermes-agent's picker chrome.
fn picker_view() -> Value {
    use crate::bdots_picker as p;

    let left = 0.65;
    let used = p::used_fraction(left);
    let models = vec!["writer".to_owned(), "reviewer".to_owned(), "planner".to_owned()];
    let featured = vec!["planner".to_owned()];
    json!({
        "headline": format!("{} Â· {} Â· {}", p::gauge_label("week"), p::format_percent_used(used), p::gauge_style(left)),
        "tone": p::gauge_style(left),
        "bar": p::render_bar(used, p::BAR_WIDTH),
        "used": p::format_percent_used(used),
        "left": format!("{}%", (left * 100.0).round() as i64),
        "style": p::gauge_style(left),
        "resets": p::format_resets_in(Some(7_200_000), 0),
        "featured": p::featured_first(&models, &featured),
        "gauges": p::GAUGE_LABELS.len(),
        "levels": p::SHOWN_LEVELS.len(),
        "width": p::BAR_WIDTH,
        "summary": p::summary(left, used, p::GAUGE_LABELS.len(), featured.len()),
    })
}

/// Context token budgeting from rakazo's selection layer.
fn contextselect_view(hub: &Arc<Hub>, bot: &str) -> Value {
    use crate::bdots_context_select as x;

    let entries = hub.store.history(bot, i64::MAX, 40).unwrap_or_default();
    let source = entries.iter().map(|e| crate::store::message_text(&e.data)).collect::<Vec<_>>().join(" ");
    let estimate = x::estimate_text_tokens(&source);
    let fixed = x::fixed_tokens("system", &json!({}), None);
    let window = 200_000;
    let output = 4_000;
    let available = x::available_tokens(window, output, fixed).unwrap_or(0);
    let scores: Vec<u32> =
        entries.iter().map(|e| x::estimate_text_tokens(&crate::store::message_text(&e.data))).collect();
    let kept = x::fit_history(&scores, available);
    json!({
        "headline": format!("{} / {} Â· {} kept", x::count_label(estimate as usize), x::count_label(available as usize), kept),
        "tone": if x::fits_budget(estimate, available) { "good" } else { "attention" },
        "estimate": estimate,
        "available": available,
        "fixed": fixed,
        "window": window,
        "output": output,
        "fits": x::fits_budget(estimate, available),
        "tooSmall": x::model_too_small(window, output, fixed),
        "strategy": x::strategy_label("balanced"),
        "cache": x::cache_label("likely-warm"),
        "cacheIcon": x::cache_icon("likely-warm"),
        "kept": kept,
        "omitted": x::omitted_marker(entries.len().saturating_sub(kept)),
        "summary": x::summary(estimate, available, fixed, kept),
    })
}

/// Markdown table detection and alignment from hermes-agent's table module.
fn md_tables_view(hub: &Arc<Hub>, bot: &str) -> Value {
    use crate::bdots_md_tables as m;

    let entries = hub.store.history(bot, i64::MAX, 40).unwrap_or_default();
    let lines: Vec<String> = entries
        .iter()
        .flat_map(|e| crate::store::message_text(&e.data).lines().map(str::to_owned).collect::<Vec<_>>())
        .collect();
    let rows: Vec<Vec<String>> = lines
        .iter()
        .filter(|line| m::looks_like_table_row(line) && !m::is_table_divider(line))
        .map(|line| m::split_table_row(line))
        .collect();
    let cols = rows.first().map_or(0, Vec::len);
    let wide = rows.iter().map(|row| row.iter().map(|cell| m::display_width(cell)).sum::<usize>()).max().unwrap_or(0);
    let narrow = m::too_wide(&rows, 40);
    json!({
        "headline": format!("{} rows Â· {} cols Â· {} cells", m::count_label(rows.len()), cols, m::count_label(wide)),
        "tone": if rows.is_empty() { "secondary" } else { "good" },
        "rows": rows.len(),
        "cols": cols,
        "wide": wide,
        "narrow": narrow,
        "layout": if narrow { "vertical" } else { "horizontal" },
        "divider": m::divider_for(cols, "left"),
        "aligned": m::render_block(&rows).len(),
        "summary": m::summary(rows.len(), cols, wide, narrow),
    })
}

/// Context window pin and marker helpers from hermes-agent.
fn contextpin_view() -> Value {
    use crate::bdots_context_pin as p;

    let window = 200_000;
    let pin = Some(200_000);
    let model = "claude-sonnet";
    let marker = p::context_marker(window, pin, model, None);
    json!({
        "headline": format!("{} Â· {}{}", p::window_label(window), p::marker_label(marker), p::context_suffix(marker)),
        "tone": p::marker_tone(marker),
        "icon": p::marker_icon(marker),
        "window": window,
        "marker": p::marker_label(marker),
        "suffix": p::context_suffix(marker),
        "pinned": p::is_context_pinned(window, pin),
        "fallback": p::is_fallback_window(window, model, None),
        "pinnedSuffix": p::pin_suffix(window, pin),
        "advertised": p::advertised_window(model),
        "disagrees": p::pin_disagrees(model, window),
        "known": p::is_known_window(window, pin),
        "ratio": p::window_ratio(window),
        "summary": p::summary(window, marker, p::is_known_window(window, pin), p::window_ratio(window)),
    })
}

/// Verification-on-stop policy from hermes-agent's turn-end guard.
fn verify_view(hub: &Arc<Hub>, bot: &str) -> Value {
    use crate::bdots_verify as v;

    let entries = hub.store.history(bot, i64::MAX, 40).unwrap_or_default();
    let paths: Vec<String> = entries.iter().filter_map(|e| e.data["path"].as_str().map(str::to_owned)).collect();
    let dirs = v::candidate_dirs(&paths);
    let prose_only = v::all_non_code(&paths);
    let enabled = v::token_enabled(Some("auto"), false);
    let status = if entries.iter().any(|e| e.data["failed"] == true) { "failed" } else { "passed" };
    let state = v::evidence_state(status);
    let nudge = v::should_nudge(enabled, prose_only, state);
    json!({
        "headline": format!("{} Â· {} Â· {}", v::nudge_label(nudge), v::count_label(paths.len()), v::evidence_icon(state)),
        "tone": v::evidence_tone(state),
        "icon": v::evidence_icon(state),
        "paths": paths.len(),
        "dirs": dirs.len(),
        "proseOnly": prose_only,
        "enabled": enabled,
        "evidence": state,
        "nudge": nudge,
        "nudgeLabel": v::nudge_label(nudge),
        "maxPaths": v::MAX_CHANGED_PATHS,
        "summary": v::summary(paths.len(), dirs.len(), state, nudge),
    })
}

/// Login/checkout autofill classification from hermes-agent's vault classifier.
fn autofill_view(hub: &Arc<Hub>, bot: &str) -> Value {
    use crate::bdots_autofill as a;

    let entries = hub.store.history(bot, i64::MAX, 40).unwrap_or_default();
    let mut controls: Vec<(u32, &'static str, usize)> = Vec::new();
    let mut otp = 0;
    let mut checkout = 0;
    for (index, e) in entries.iter().enumerate() {
        let name = e.data["name"].as_str().unwrap_or("");
        let label = e.data["label"].as_str().unwrap_or("");
        let kind = e.data["type"].as_str().unwrap_or("text");
        let autocomplete = e.data["autocomplete"].as_str().unwrap_or("");
        if let Some((score, token)) = a::classify_login(autocomplete, kind, name, label) {
            controls.push((score, token, index));
        }
        if a::classify_otp(autocomplete, kind, name, label).is_some() {
            otp += 1;
        }
        if a::checkout_token(autocomplete).is_some() || a::checkout_heuristic(name, label).is_some() {
            checkout += 1;
        }
    }
    let best = a::best_password(&controls).map_or("", |(_, token, _)| *token);
    json!({
        "headline": format!("{} controls Â· {} otp Â· {}", a::count_label(controls.len()), otp, a::token_label(best)),
        "tone": if best.is_empty() { "secondary" } else { "good" },
        "icon": a::token_icon(best),
        "controls": controls.len(),
        "otp": otp,
        "checkout": checkout,
        "best": a::token_label(best),
        "tokens": a::LOGIN_TOKENS.len(),
        "paymentTokens": a::PAYMENT_TOKENS.len(),
        "addressTokens": a::ADDRESS_TOKENS.len(),
        "password": !best.is_empty(),
        "summary": a::summary(controls.len(), otp, checkout, !best.is_empty()),
    })
}

/// Recurrence rule helpers from agentes-chat's RRULE module.
fn rrule_view() -> Value {
    use crate::bdots_rrule as r;

    let rule = serde_json::json!({"freq":"weekly","byWeekday":["MO","FR"],"time":"09:00","timezone":"UTC"});
    let error = r::validation_error(&rule);
    let cron = r::rule_to_cron(&rule);
    json!({
        "headline": format!("{} Â· {}", r::describe_rule(&rule), r::freq_label("weekly")),
        "tone": if error.is_empty() { "good" } else { "attention" },
        "freq": r::freq_label("weekly"),
        "interval": r::interval_of(&rule),
        "times": r::times_of(&rule),
        "weekdays": r::weekday_names(&rule),
        "cron": cron,
        "cronCompatible": r::is_cron_compatible(&rule),
        "workdays": r::is_workdays(&rule),
        "error": error,
        "timezone": r::timezone_name("UTC"),
        "summary": r::summary("weekly", r::interval_of(&rule), r::times_of(&rule).len(), cron.is_some()),
    })
}

/// Iteration bookkeeping from hermes-agent's turn preparation.
fn iteration_view(hub: &Arc<Hub>, bot: &str) -> Value {
    use crate::bdots_iteration as i;

    let entries = hub.store.history(bot, i64::MAX, 40).unwrap_or_default();
    let rows: Vec<Value> = entries.iter().map(|e| e.data.clone()).collect();
    let (clean, ghosts) = i::neutralise_ghosts(&rows);
    let tools = i::previous_tool_round(&clean).len();
    let used = 8;
    let max = 10;
    let warn = i::should_warn(used, max, None, false);
    json!({
        "headline": format!("{} / {} Â· {} ghosts Â· {} tools", used, max, ghosts, tools),
        "tone": if ghosts > 0 { "attention" } else { "good" },
        "used": used,
        "max": max,
        "warning": warn,
        "warningText": if warn { i::warning_text(used, max) } else { String::new() },
        "ghosts": ghosts,
        "tools": tools,
        "toolTail": i::is_tool_tail(&clean),
        "steerAfter": i::steer_after_tool(&clean),
        "restartLabel": i::restart_label("restart_with_redirected_messages"),
        "restartIcon": i::restart_icon("restart_with_redirected_messages"),
        "refunded": i::refund_iteration(used, 1, 3),
        "summary": i::summary(warn, ghosts, tools, 0),
    })
}

/// Approval rule kinds from agentes-chat's approval rules module.
fn approvalrules_view() -> Value {
    use crate::bdots_approval_rules as a;

    let tool = a::COMMAND_RULE_TOOL;
    let target = a::sql_read_action("project=abc Â· schema=public");
    let sql_read = a::is_sql_read(&target);
    let command = a::is_command_rule(None, tool);
    let rules = 3;
    json!({
        "headline": format!("{} actions Â· {} rules Â· {}", rules, rules, if command { "command" } else { "tool" }),
        "tone": if rules > 0 { "good" } else { "secondary" },
        "icon": a::rule_icon(rules > 0),
        "tool": tool,
        "sqlRead": sql_read,
        "target": target,
        "command": command,
        "maxActions": a::MAX_OWN_ACTIONS,
        "actions": rules,
        "rules": rules,
        "summary": a::summary(rules, rules, sql_read, command),
    })
}

/// Brain picker shaping from agentes-chat's picker helpers.
fn brainpicker_view() -> Value {
    use crate::bdots_brain_picker as b;

    let options = vec![
        serde_json::json!({"label":"Writer","value":"sonnet","group":"anthropic","available":true,"free":false}),
        serde_json::json!({"label":"Fallback","value":"auto","group":"auto","available":true,"free":true}),
    ];
    let groups = b::pick_groups(&options);
    let free = options.iter().filter(|row| b::free_keywords(row["free"] == true) == "free").count();
    let description = b::model_description("claude-sonnet-4", "anthropic", 3.0, 15.0, "en");
    json!({
        "headline": format!("{} options Â· {} groups Â· {}", b::count_label(options.len()), groups.len(), description),
        "tone": "good",
        "description": description,
        "groups": groups,
        "free": free,
        "keywords": b::pick_keywords(true, true),
        "auto": b::is_auto("auto"),
        "connect": b::is_connect_pick("connect"),
        "label": b::provider_label("anthropic"),
        "summary": b::summary(options.len(), groups.len(), free, true),
    })
}

/// Brain engine and "what thinks" shaping from agentes-chat.
fn engine_view() -> Value {
    use crate::bdots_engine as e;

    let brain = "codex";
    let kind = e::engine_of_brain(Some(brain));
    let state = e::engine_state(Some(brain), true, None);
    let computers = e::distinct_computers(&["mac".to_owned(), "mac".to_owned(), "pc".to_owned()]);
    json!({
        "headline": format!("{} Â· {} Â· {}", e::engine_label(kind), e::state_label(state), e::count_label(computers.len())),
        "tone": e::state_tone(state),
        "icon": e::engine_icon(kind),
        "engine": e::engine_label(kind),
        "state": e::state_label(state),
        "off": e::is_off(state),
        "executor": e::engine_label(e::engine_of_executor(Some("claude"))),
        "line": e::thinks_with("claude", Some("sonnet"), None),
        "modelBrain": e::is_model_brain(Some(brain)),
        "auto": e::is_auto(Some("auto")),
        "computers": computers,
        "summary": e::summary(brain, state, computers.len(), false),
    })
}

/// AI account grouping and sign-in state from agentes-chat.
fn accounts_view() -> Value {
    use crate::bdots_accounts as a;

    let rows = vec![
        serde_json::json!({"id":"1","status":"active","statusKnown":true,"kind":"codex","email":"a@x.com","usedBy":["bot"]}),
        serde_json::json!({"id":"2","status":"signed_out","statusKnown":true,"kind":"codex","email":"a@x.com","usedBy":[]}),
    ];
    let groups = a::group_plans(&rows);
    let state = a::sign_in_of("signed_out", true);
    json!({
        "headline": format!("{} accounts Â· {} plans Â· {}", a::count_label(rows.len()), groups.len(), a::sign_in_label(state)),
        "tone": a::sign_in_tone(state),
        "icon": a::sign_in_icon(state),
        "accounts": rows.len(),
        "plans": groups.len(),
        "state": a::sign_in_label(state),
        "offersAgain": a::offers_sign_in_again("signed_out"),
        "title": a::account_title("Codex", Some("pro")),
        "action": a::existing_action(false, false, true),
        "actionIcon": a::action_icon("again"),
        "lendable": a::lendable("active", false, 0, "bot"),
        "summary": a::summary(rows.len(), groups.len(), 1, 0),
    })
}

/// Coding plan shaping from agentes-chat's plans module.
fn plans_view() -> Value {
    use crate::bdots_plans as p;

    let plan = "claude";
    let models = p::brain_model_choices(Some(plan), &[], None);
    json!({
        "headline": format!("{} Â· {} models Â· {}", p::plan_label(plan), p::count_label(models.len()), p::plan_icon(plan)),
        "tone": p::plan_tone(plan),
        "icon": p::plan_icon(plan),
        "plan": p::plan_label(plan),
        "providerPlan": p::plan_of(Some("claude_code")),
        "models": models.len(),
        "choice": p::brain_model_choice("claude_code", Some(plan), "sonnet"),
        "freeHint": p::has_free_hint(Some(plan)),
        "keyPlan": p::is_key_plan(plan),
        "placeholder": p::key_placeholder("cursor"),
        "geminiPersonal": p::gemini_personal(Some(&serde_json::json!({"provider":"gemini"}))),
        "summary": p::summary(plan, models.len(), false, false),
    })
}

/// Model provider catalog and key detection from agentes-chat.
fn providers_view() -> Value {
    use crate::bdots_providers as p;

    let models =
        vec![serde_json::json!({"id":"m1","provider":"openai"}), serde_json::json!({"id":"m2","provider":"gemini"})];
    let credentials = vec![serde_json::json!({"provider":"openai"})];
    let choices = p::model_choices(&models, &credentials);
    json!({
        "headline": format!("{} providers Â· {} keys Â· {}", p::PROVIDER_IDS.len(), credentials.len(), p::count_label(choices.len())),
        "tone": "good",
        "icon": p::key_icon(!credentials.is_empty()),
        "providers": p::PROVIDER_IDS.len(),
        "keys": credentials.len(),
        "models": choices.len(),
        "usable": p::usable_model_count(&choices),
        "guess": p::provider_guess(Some("sk-ant-1234567890123456"), None),
        "label": p::provider_label("openai"),
        "site": p::provider_site("anthropic"),
        "hasPlans": p::has_plans("zai"),
        "billing": p::needs_billing("gemini"),
        "privacy": p::has_privacy_notice("openrouter"),
        "summary": p::summary(p::PROVIDER_IDS.len(), credentials.len(), choices.len(), true),
    })
}

/// Avatar color and contrast shaping from rakazo's avatar helpers.
fn avatar_view() -> Value {
    use crate::bdots_avatar as a;

    let identity = "insights";
    let (name, color) = a::resolve_persona_color(identity, None);
    let tone = a::eye_tone(color);
    let ratio = a::contrast_ratio(color, a::LIGHT_TEXT);
    json!({
        "headline": format!("{} Â· {} Â· {:.1}:1", a::initials(name), crate::bdots_textfmt::upper_first(name), ratio),
        "tone": if ratio >= a::BUBBLE_CONTRAST { "good" } else { "attention" },
        "color": crate::bdots_textfmt::upper_first(name),
        "hex": color,
        "rgb": a::rgb_string(color),
        "eye": tone,
        "ink": a::eye_ink(color, "#FFFFFF"),
        "bucket": a::brightness_bucket(color),
        "contrast": format!("{ratio:.1}"),
        "invites": a::INVITE_COLOR_IDS.len(),
        "initials": a::initials("Codync Insights"),
        "background": a::bubble_background(color),
        "summary": a::summary(name, tone, ratio, a::INVITE_COLOR_IDS.len()),
    })
}

/// Secret cleanup references and timing from rakazo.
fn secretcleanup_view() -> Value {
    use crate::bdots_secret_cleanup as s;

    let reference = s::purchase_token_record_id("insights");
    let kind = s::cleanup_kind(&reference);
    json!({
        "headline": format!("{} · {} · {}", s::reference_id(&reference), s::cleanup_job_key(&reference), kind),
        "tone": s::cleanup_tone(kind),
        "icon": s::cleanup_icon(kind),
        "reference": reference,
        "kind": kind,
        "prefix": s::reference_prefix(&reference),
        "known": s::is_known_reference(&reference),
        "attemptMs": s::ATTEMPT_MS,
        "backupMs": s::BACKUP_MS,
        "storeMs": s::STORE_WRITE_MS,
        "providerMs": s::PROVIDER_BEFORE_SAVE_MS,
        "retryDue": s::retry_due(1000),
        "backupDue": s::backup_due(1000),
        "expired": s::write_expired(31_000),
        "summary": s::summary(1, s::PREFIXES.len(), 4, false),
    })
}

/// Tool result bounding and replay permission from rakazo.
fn toolreplay_view() -> Value {
    use crate::bdots_tool_replay as t;

    let calls = 3_usize;
    let kept = t::result_limit(0, t::TOOL_REPLY_RESULTS_MAX_CHARS);
    let outcome = t::completion_outcome(None, Some(0));
    json!({
        "headline": format!("{} calls · {} kept · {}", t::count_label(calls), t::count_label(kept), t::outcome_icon(outcome)),
        "tone": if outcome == "failed" { "attention" } else { "good" },
        "icon": t::outcome_icon(outcome),
        "calls": calls,
        "kept": kept,
        "budget": t::TOOL_REPLY_RESULTS_MAX_CHARS,
        "left": t::result_budget_left(kept, t::TOOL_REPLY_RESULTS_MAX_CHARS),
        "replay": t::run_replays_tool_history("user", false, false),
        "followUp": t::run_replays_tool_history("follow_up", true, false),
        "credentialField": t::is_credential_field("api_key"),
        "secretTool": t::is_secret_tool("read_secret"),
        "outcome": outcome,
        "sample": t::kept_tool_arguments(&serde_json::json!({"api_key":"abc123","message":"hello"}), &[]),
        "summary": t::summary(calls, kept, true, false),
    })
}

/// Bot secret vault shaping from rakazo.
fn vault_view() -> Value {
    use crate::bdots_vault as v;

    let card = v::card_summary("4242424242424242", 8, 2028, None);
    json!({
        "headline": format!("{} · {} · {}", v::card_brand("4242424242424242"), v::card_expiry(8, 2028), v::AUTH_TYPES.len()),
        "tone": if v::luhn_valid("4242424242424242") { "good" } else { "attention" },
        "icon": "key.fill",
        "authTypes": v::AUTH_TYPES.len(),
        "siteless": v::is_siteless_auth("command"),
        "variable": v::command_variable_name("netbird-setup-key"),
        "problem": v::command_variable_problem("PATH"),
        "code": v::normalize_one_time_code("123 456"),
        "identifier": v::is_identifier_label("Phone number"),
        "otp": v::authenticator_key("JBSWY3DPEHPK3PXP").is_some(),
        "card": card,
        "title": v::card_title("Visa", "4242"),
        "expiry": v::parse_card_expiry("08/28"),
        "policy": v::VAULT_POLICIES[2],
        "summary": v::summary("card", 2, 1, false),
    })
}

/// Device status and list shaping from agentes-chat.
fn devices_view() -> Value {
    use crate::bdots_devices as d;

    let hosts = vec![
        serde_json::json!({"id":"1","name":"Mac","os":"darwin","status":{"kind":"ready"},
            "phones":[{"id":"p1","name":"iPhone","model":"15","platform":"ios","phoneKind":"device","transport":"usb"}]}),
        serde_json::json!({"id":"2","name":"Cloud","machineKind":"managed","os":"linux","status":{"kind":"offline"},"phones":[]}),
    ];
    let counts = d::device_counts(&hosts);
    let look = d::status_look("needs_you");
    json!({
        "headline": format!("{} · {} · {}", d::count_label(counts["all"].as_u64().unwrap_or(0) as usize), d::os_name("darwin"), d::status_icon(look)),
        "tone": d::status_tone(look),
        "icon": d::status_icon(look),
        "devices": counts["computers"],
        "phones": counts["phones"],
        "all": counts["all"],
        "look": look,
        "portrait": d::portrait_of(&hosts[0]),
        "line": d::computer_line(&hosts[0]),
        "rows": d::device_rows(&hosts, "all", "").len(),
        "link": d::link_phase(Some("waiting"), 100, 200),
        "stage": d::android_stage(&hosts[0], &[]),
        "steps": d::android_steps("looking", &[], None),
        "summary": d::summary(hosts.len(), counts["phones"].as_u64().unwrap_or(0) as usize, 1, false),
    })
}

/// No-AI cards and plan choices from agentes-chat.
fn no_ai_view() -> Value {
    use crate::bdots_no_ai as n;

    let meta = serde_json::json!({"noAi":{"agentId":"a1","intent":"api_key","reason":"plan_hold","autoOpen":true}});
    let card = n::no_ai_card_of(Some(&meta));
    let line = n::no_ai_line_key(None, true, None);
    json!({
        "headline": format!("{} · {} · {}", n::NO_AI, n::plan_choice_label("chatgpt"), n::count_label(n::PLAN_CHOICES.len())),
        "tone": if card["held"] == true { "attention" } else { "good" },
        "icon": "brain",
        "card": card,
        "line": line,
        "state": n::kept_card_state(true, false, true),
        "passes": n::plan_line_passes(Some("computer_away")),
        "opens": n::opens_by_itself(Some("api_key"), true),
        "brain": n::brain_of_plan("chatgpt"),
        "kind": n::kind_of_choice("zen"),
        "choices": n::PLAN_CHOICES.len(),
        "firstChoice": n::plan_choice_label(n::PLAN_CHOICES[0]),
        "autoOpen": card["autoOpen"],
        "summary": n::summary(n::RIGHT_HAND_PLAN_LINES.len(), n::PLAN_CHOICES.len(), true, true),
    })
}

/// Mission plan strips and task shaping from agentes-chat.
fn missions_view() -> Value {
    use crate::bdots_missions as m;

    let items = vec![
        serde_json::json!({"status":"done","title":"one"}),
        serde_json::json!({"status":"doing","title":"two"}),
        serde_json::json!({"status":"waiting_you","title":"three"}),
    ];
    let cells = m::plan_cells(&items, false);
    json!({
        "headline": format!("{} · {} · {}", m::count_label(cells.len()), m::format_span(5_100), m::PLAN_CELLS.len()),
        "tone": "good",
        "icon": "checklist",
        "cells": cells,
        "counts": m::plan_counts(&items),
        "open": m::is_open_mission("active"),
        "waiting": m::waiting_parts(&serde_json::json!({"canAct":true,"pending":{"decisions":2,"reviews":1}})),
        "tick": m::tick_for(120),
        "command": m::parse_mission_command("/mission build it"),
        "pr": m::pr_of(Some("PR #431")),
        "span": m::format_span(5_100),
        "commands": m::MISSION_COMMANDS.len(),
        "summary": m::summary(cells.len(), 1, true, 2),
    })
}

/// Deterministic command policy from agentes-chat.
fn cmdpolicy_view() -> Value {
    use crate::bdots_cmd_policy as c;

    let command = "git status && echo hi | cat";
    let words = c::shell_words(command).map_or(0, |v| v.len());
    let commands = c::simple_commands(command).map_or(0, |v| v.len());
    json!({
        "headline": format!("{} words · {} commands · {}", c::count_label(words), c::count_label(commands), c::local_verdict(command)),
        "tone": if c::denied_in_missions("Bash", command) { "attention" } else { "good" },
        "icon": "shield.fill",
        "words": words,
        "commands": commands,
        "verdict": c::local_verdict(command),
        "denied": c::denied_in_missions("Bash", "git merge feature"),
        "secretPath": c::is_secret_read("/home/ana/.ssh/id_rsa"),
        "readOnly": c::read_only_call("Read", "/work/mission/a.txt"),
        "repo": c::github_repo("https://github.com/o/r.git"),
        "pushes": c::git_pushes("git push origin main").map_or(0, |v| v.len()),
        "inline": c::inline_code_call("Bash", "python3 -c 'x'"),
        "denyKinds": c::DENY_KINDS.len(),
        "summary": c::summary(words, commands, 1, false),
    })
}

/// Router thresholds, addressee shaping and strategy from agentes-chat.
fn router_view() -> Value {
    use crate::bdots_router as r;

    let candidates =
        vec![serde_json::json!({"agentId":"a","handle":"Ada"}), serde_json::json!({"agentId":"b","handle":"Theo"})];
    let result = serde_json::json!({
        "agents": [{"agentId":"a","score":0.9},{"agentId":"b","score":0.6}],
        "needsAgent": 0.8,
        "forEveryone": 0.0,
    });
    let policy = serde_json::json!({
        "minScore": 0.5, "maxAgents": 4, "clearPickScore": 0.8,
        "continuityMinScore": 0.3, "singleAgentMinScore": 0.35,
    });
    let selected = r::select_agents(&candidates, &result, &policy, None);
    let thresholds = vec![
        serde_json::json!({"name":"alreadyAnswered","value":r::ALREADY_ANSWERED_THRESHOLD}),
        serde_json::json!({"name":"forEveryone","value":r::FOR_EVERYONE_THRESHOLD}),
        serde_json::json!({"name":"spokenTo","value":r::SPOKEN_TO_THRESHOLD}),
    ];
    let scores: Vec<String> = result["agents"]
        .as_array()
        .map(|agents| agents.iter().filter_map(|entry| entry["agentId"].as_str().map(str::to_owned)).collect())
        .unwrap_or_default();
    json!({
        "headline": format!("{} · {} · {}", r::count_label(candidates.len()), r::count_label(selected.len()), r::strategy_name(Some(r::DEFAULT_STRATEGY))),
        "tone": if selected.is_empty() { "secondary" } else { "good" },
        "icon": "arrow.triangle.branch",
        "thresholds": thresholds,
        "quietMs": 2500,
        "addressee": r::asks_addressee(candidates.len(), true),
        "selected": selected,
        "everyone": r::is_for_everyone(result["forEveryone"].as_f64()),
        "answered": r::is_answered_enough(Some(0.2)),
        "scores": scores,
        "social": r::social_choice("👋"),
        "strategy": r::strategy_name(Some(r::DEFAULT_STRATEGY)),
        "summary": r::summary(candidates.len(), selected.len(), false, false),
    })
}

/// Model preferences and reasoning levels from mercury-agent.
fn modelprefs_view() -> Value {
    use crate::bdots_model_prefs as m;

    let prefs = serde_json::json!({"openai::gpt-5":{"label":"My GPT","reasoning":"high"}});
    let model = "gpt-5";
    let levels = m::reasoning_levels_for("openai", Some(model));
    let effort = m::effort_for("openai", model, &prefs, Some("medium"));
    json!({
        "headline": format!("{} · {} · {}", m::reasoning_label("xhigh"), m::count_label(levels.len()), m::model_group_label("openai", model)),
        "tone": if effort["chatUnsupported"] == true { "attention" } else { "good" },
        "icon": "brain",
        "levels": levels,
        "openaiLevels": m::reasoning_levels_for("openai", Some("gpt-5")),
        "anthropicLevels": m::reasoning_levels_for("anthropic", Some("claude-opus-5")),
        "modelDefault": effort["modelDefault"],
        "chat": effort["chat"],
        "adaptive": m::claude_thinking("claude-opus-5")["adaptive"],
        "label": m::model_pref_of(&prefs, "openai", model)["label"],
        "humanized": m::humanize_model_name("gpt-oss-120b"),
        "openrouter": m::is_openrouter_url(Some("https://openrouter.ai/api/v1")),
        "prefs": m::sanitize_prefs(&prefs).as_object().map_or(0, |map| map.len()),
        "summary": m::summary(levels.len(), m::PROVIDER_LABELS.len(), true, false),
    })
}

/// Bot store ids, deliverables and manifest validation from mercury-agent.
fn botstore_view() -> Value {
    use crate::bdots_bot_store as b;

    let manifest = serde_json::json!({
        "id": "research-bot", "name": "Research",
        "schedules": [{"name":"daily","prompt":"run","cron":"0 9 * * *"}],
    });
    let summary = b::manifest_summary(&manifest);
    json!({
        "headline": format!("{} · {} · {}", summary["name"], summary["id"], b::count_label(summary["schedules"].as_u64().unwrap_or(0) as usize)),
        "tone": if summary["ok"] == true { "good" } else { "attention" },
        "icon": "shippingbox.fill",
        "id": summary["id"],
        "name": summary["name"],
        "folder": b::deliverables_folder_name("Research", "research-bot"),
        "deliverable": b::deliverable_file_name("Oxide Series D", ".md", "2026-11-27"),
        "valid": summary["ok"],
        "errors": summary["errors"],
        "schedules": summary["schedules"],
        "fleet": b::fleet_depth_ok(2),
        "dangerous": b::is_dangerous_tool("git_push"),
        "dangerousTools": b::BOT_DANGEROUS_TOOLS.len(),
        "summary": b::summary(1, summary["schedules"].as_u64().unwrap_or(0) as usize, summary["errors"].as_array().map_or(0, Vec::len), true),
    })
}

/// Prompt action guards and gateway errors from hermes-agent.
fn promptactions_view() -> Value {
    use crate::bdots_prompt_actions as p;

    let refusal = serde_json::json!({"data":{"reason":"SESSION_NOT_OWNED"}});
    let surface = p::ownership_error_surface(&refusal);
    json!({
        "headline": format!("{} · {} · {}", p::count_label(p::SUBMIT_IN_FLIGHT_TTL_MS as usize / 1000), p::SESSION_BUSY_RETRY_TIMEOUT_MS, p::GATEWAY_DEEP_TRUNCATE_REFUSED_CODE),
        "tone": if surface.is_null() { "good" } else { "attention" },
        "icon": "paperplane.fill",
        "idCandidate": p::is_session_id_candidate("20261010_143012_a1b2c3"),
        "busyRetryMs": p::SESSION_BUSY_RETRY_TIMEOUT_MS,
        "retryIntervalMs": p::SESSION_BUSY_RETRY_INTERVAL_MS,
        "ttlMs": p::SUBMIT_IN_FLIGHT_TTL_MS,
        "timeout": p::is_gateway_timeout_error(&serde_json::json!({"message":"request timed out: prompt.submit"})),
        "notOwned": p::is_session_not_owned_error(&refusal),
        "surface": surface["code"],
        "forwarded": p::is_forwarded_receipt(true, &serde_json::json!({"forwarded":true,"status":"queued"})),
        "inFlight": p::is_submit_in_flight(Some(1000), 2000),
        "summary": p::summary(3, 1, false, true),
    })
}

/// CSI terminal control sequences from hermes-agent's TUI.
fn csi_view() -> Value {
    use crate::bdots_csi as c;

    json!({
        "headline": format!("{} CSI · {} · {}", c::count_label(6), c::cursor_style("block", true), c::erase_lines(2).len()),
        "tone": "good",
        "icon": "terminal.fill",
        "prefix": c::CSI_PREFIX,
        "cursorHome": c::CURSOR_HOME,
        "eraseLine": c::ERASE_LINE,
        "eraseScreen": c::ERASE_SCREEN,
        "cursorStyle": c::cursor_style("bar", false),
        "paramByte": c::is_csi_param(b'0'),
        "intermediateByte": c::is_csi_intermediate(b' '),
        "finalByte": c::is_csi_final(b'A'),
        "move": c::cursor_move(-2, 3),
        "eraseLines": c::erase_lines(2),
        "scroll": c::set_scroll_region(1, 24),
        "summary": c::summary(6, 24, true, false),
    })
}

/// Plugin store layout, compatibility and settings from mercury-agent.
fn plugins_view() -> Value {
    use crate::bdots_plugins as p;

    let manifest = serde_json::json!({
        "engines": {"mercury": "^2.0.0", "pluginApi": "^1.0.0"},
        "platforms": ["darwin-arm64", "linux-x64", "win32-x64"],
    });
    let problem = p::incompatibility(&manifest, "2.45.1", "darwin-arm64");
    json!({
        "headline": format!("{} · {} · {}", p::count_label(p::PLATFORM_KEYS.len()), p::PLUGIN_API_VERSION, p::MANIFEST_VERSION),
        "tone": if problem.is_none() { "good" } else { "attention" },
        "icon": "puzzlepiece.extension.fill",
        "root": p::plugins_root("/home/me"),
        "staging": p::staging_root("/home/me"),
        "settings": p::plugin_settings_path("/home/me", "voice-notes"),
        "validId": p::is_valid_plugin_id("voice-notes"),
        "reserved": p::is_reserved_plugin_id("mcp"),
        "toolName": p::is_valid_tool_name("search_web"),
        "relativePath": p::is_valid_relative_path("data/notes.txt"),
        "manifestVersion": p::MANIFEST_VERSION,
        "apiVersion": p::PLUGIN_API_VERSION,
        "compatible": problem.is_none(),
        "problem": problem,
        "staleLock": p::is_lock_stale(p::LOCK_STALE_MS + 1, true, 123),
        "summary": p::summary(3, 2, 1, 1),
    })
}

/// Service launch parsing and building from mercury-agent.
fn service_view() -> Value {
    use crate::bdots_service as s;

    let args = vec!["/usr/bin/node".to_owned(), "/opt/app/index.js".to_owned(), "--up".to_owned()];
    let unit = s::systemd_unit(&args, "/home/me");
    let parsed = s::parse_systemd_exec_start(&unit);
    let drift = s::service_drift(&parsed, &args);
    json!({
        "headline": format!("{} · {} · {}", s::count_label(parsed.len()), s::LAUNCH_AGENT_LABEL, s::SERVICE_UNIT),
        "tone": if drift.is_null() { "good" } else { "attention" },
        "icon": "gearshape.fill",
        "taskName": s::WIN_TASK_NAME,
        "runKey": s::WIN_RUN_KEY,
        "unit": s::SERVICE_UNIT,
        "modes": 2,
        "platforms": s::count_label(4),
        "parsed": parsed,
        "pathMac": s::service_file_path("darwin", "/home/me"),
        "pathLinux": s::service_file_path("linux", "/home/me"),
        "drift": !drift.is_null(),
        "quote": s::quote_windows_arg("C:\\Program Files\\node.exe"),
        "running": s::service_line("linux", Some("task"), true),
        "summary": s::summary(4, 2, false, true),
    })
}

/// Composer draft stash from hermes-agent.
fn draftstash_view() -> Value {
    use crate::bdots_draft_stash as d;

    let local = serde_json::json!({"s1":{"at":100,"text":"new"},"s2":{"at":60,"text":null}});
    let remote = serde_json::json!({"s1":{"at":90,"text":"old"},"s3":{"at":110,"text":"fresh"}});
    let merged = d::merge_stashes(&local, &remote);
    let entries = merged.as_object().map_or(0, |map| map.len());
    let drafts = merged.as_object().map_or(0, |map| map.values().filter(|entry| entry["text"].is_string()).count());
    json!({
        "headline": format!("{} · {} · {}", d::count_label(entries), d::count_label(drafts), d::NEW_SESSION_DRAFT_KEY),
        "tone": if drafts > 0 { "good" } else { "secondary" },
        "icon": "doc.text.fill",
        "key": d::DRAFT_STASH_STORAGE_KEY,
        "newKey": d::NEW_SESSION_DRAFT_KEY,
        "stamp": d::next_stash_stamp(&merged, 50),
        "entries": entries,
        "drafts": drafts,
        "cleared": d::count_label(entries.saturating_sub(drafts)),
        "merged": d::newer_entry(Some(&remote["s3"]), Some(&local["s1"])),
        "title": d::derive_draft_title("\n  Review the launch plan \nsoon"),
        "compacted": d::compact_draft_stash(&merged, 2, 200).as_object().map_or(0, |map| map.len()),
        "legacy": d::parse_legacy_drafts(Some("{\"s1\":\"old\"}")).is_some(),
        "summary": d::summary(entries, drafts, entries.saturating_sub(drafts), false),
    })
}

/// Pane layout tree from hermes-agent's TUI.
fn layout_view() -> Value {
    use crate::bdots_layout_tree as l;

    let chat = l::make_group(&["chat".to_owned(), "files".to_owned()], "g1", Some("files"), false);
    let tree = l::make_group(&["tree".to_owned()], "g2", None, true);
    let root = l::make_split(&[chat, tree], "row", "s1");
    let normalized = l::normalize(&root);
    json!({
        "headline": format!("{} · {} · {}", l::count_label(l::pane_count(&root)), l::count_label(l::group_leaf_ids(&root).len()), l::tree_depth(&root)),
        "tone": "good",
        "icon": "rectangle.split.3x1.fill",
        "panes": l::pane_count(&root),
        "groups": l::group_leaf_ids(&root).len(),
        "depth": l::tree_depth(&root),
        "orientation": l::ORIENTATIONS[0],
        "drop": l::drop_position_from_edge("left"),
        "normalized": l::is_layout_node(&normalized),
        "active": l::find_group(&root, "g1")["active"],
        "ids": l::all_pane_ids(&root),
        "weights": l::normalize_weights(&[], 2),
        "summary": l::summary(l::pane_count(&root), l::group_leaf_ids(&root).len(), l::tree_depth(&root), true),
    })
}

/// Channel access lists and pairing from mercury-agent.
fn channelaccess_view() -> Value {
    use crate::bdots_channel_access as c;

    let config = serde_json::json!({
        "channels": {"telegram": {
            "admins": [{"userId": "1"}],
            "members": [{"userId": "2"}, {"userId": "3"}],
            "pending": [{"userId": "4", "pairingCode": "A1B2C3"}],
        }},
        "providers": {"openai": {"name": "openai", "enabled": true, "apiKey": "k"}},
        "identity": {"owner": "Ana"},
        "cloud": {"apiUrl": c::LEGACY_SEED_API_URL, "wsUrl": "", "accessKey": "k"},
    });
    let approved = c::approve_pending(&config, "telegram", "userId", "4", "admin", "2026-11-27T00:00:00Z");
    json!({
        "headline": format!("{} · {} · {}", c::count_label(c::CHANNELS.len()), c::access_summary(&config, "telegram"), c::active_providers(&config).len()),
        "tone": if c::has_admins(&config, "telegram") { "good" } else { "attention" },
        "icon": "person.3.fill",
        "channels": c::CHANNELS.len(),
        "summaryLine": c::access_summary(&config, "telegram"),
        "hasAdmins": c::has_admins(&config, "telegram"),
        "pairing": !c::find_pending_by_code(&config, "telegram", "A1B2C3").is_null(),
        "approved": c::admins(&approved, "telegram").len(),
        "provider": c::active_providers(&config).first().cloned().unwrap_or_default(),
        "creator": c::ensure_creator(&config)["identity"]["creator"],
        "api": c::normalize_cloud_config(&config)["cloud"]["apiUrl"],
        "complete": c::is_setup_complete(&config),
        "summary": c::summary(c::CHANNELS.len(), 1, 1, true),
    })
}

/// Work and tool-call folding from agentes-chat.
fn work_view() -> Value {
    use crate::bdots_work as w;

    let meta = serde_json::json!({"work":{"steps":8,"calls":[{"name":"read","n":2},{"name":"lookup","n":3}],"durationMs":42000}});
    let work = w::work_meta(Some(&meta)).unwrap_or_else(|| json!({}));
    let steps = vec![
        json!({"text":"read","kind":"call"}),
        json!({"text":"read","kind":"call"}),
        json!({"text":"write","kind":"call"}),
    ];
    let folded = w::fold_steps(&steps);
    let items = vec![json!({"count":1,"tool":"read","output":[]}), json!({"count":2,"tool":"write","output":[]})];
    json!({
        "headline": format!("{} · {} · {}", w::count_label(folded.len()), w::work_line(8, 3, 2, Some(42_000)), w::format_duration(42_000)),
        "tone": if w::shows_activity(Some(&json!({"showActivity":true}))) { "good" } else { "secondary" },
        "icon": "hammer.fill",
        "steps": w::work_steps(&work, &[]),
        "calls": w::tool_calls(&items),
        "folded": folded.len(),
        "duration": w::format_duration(42_000),
        "state": w::step_state(false, false, false),
        "apps": w::tool_apps(&[json!({"activity":{"kind":"consulting","app":"Drive"}})]).len(),
        "quiet": w::quiet_work(&items),
        "header": w::work_header(&json!({"steps":8,"connectors":["Drive"],"durationMs":42000})),
        "summary": w::summary(8, 3, 2, true),
    })
}

/// Context block shaping from agentes-chat.
fn contextblocks_view() -> Value {
    use crate::bdots_context_blocks as c;

    let blocks = vec![
        serde_json::json!({"text":"# Stable","conversation":true}),
        serde_json::json!({"text":"# Turn","turn":true}),
        serde_json::json!({"text":"# Found","found":true}),
    ];
    let turns = blocks.iter().filter(|block| c::is_turn_block(block)).count();
    let found = blocks.iter().filter(|block| block["found"] == true).count();
    let repeats =
        vec![serde_json::json!({"key":"read","line":"read"}), serde_json::json!({"key":"read","line":"read"})];
    json!({
        "headline": format!("{} · {} · {}", c::count_label(blocks.len()), c::count_label(turns), c::ROUTINE_NO_REPLY),
        "tone": if turns > 0 { "good" } else { "secondary" },
        "icon": "text.book.closed.fill",
        "blocks": blocks.len(),
        "turns": turns,
        "found": found,
        "noReply": c::is_no_reply("`NO_REPLY.`"),
        "reaction": c::restates_reaction("Reagi com 👍"),
        "folded": c::collapse_repeats(&repeats, 2),
        "conversation": c::conversation_text(&blocks),
        "stable": c::stable_first(&blocks)[0]["text"] == blocks[0]["text"],
        "summary": c::summary(blocks.len(), turns, found, false),
    })
}

/// Tool names and catalog labels from agentes-chat.
fn toollabels_view() -> Value {
    use crate::bdots_tool_labels as t;

    let key = t::tool_key("github.merge_pull_request");
    let match_result = t::match_tool("Read file", "get_file_contents", "get file");
    json!({
        "headline": format!("{} · {} · {}", t::count_label(t::catalog_size("en")), t::count_label(t::app_keys().len()), key["app"]),
        "tone": if match_result["ok"] == true { "good" } else { "secondary" },
        "icon": "hammer",
        "key": key["key"],
        "app": key["app"],
        "label": t::catalog_label("get_file_contents", "en"),
        "labelPt": t::catalog_label("get_file_contents", "pt-BR"),
        "humanized": t::humanize("get_file_contents"),
        "matched": match_result["ok"],
        "technical": match_result["tech"],
        "subject": t::subject_label("other"),
        "phrases": t::tool_phrase("delete_file", "en", "fail"),
        "line": t::tool_line("github.get_me", "en"),
        "summary": t::summary(t::catalog_size("en"), t::app_keys().len(), 1, true),
    })
}

/// Mailboxes, addresses and policies from agentes-chat.
fn mail_view() -> Value {
    use crate::bdots_mail as m;

    let account = json!({"provider":"gmail","address":"ana@x.com","aliases":["ana@work.com"],"ownerUserId":"u1"});
    json!({
        "headline": format!("{} · {} · {}", m::brand_name("gmail"), m::count_label(m::MAIL_CHOICES.len()), m::DEFAULT_DAILY_CAP),
        "tone": if m::is_address("ana@x.com") { "good" } else { "attention" },
        "icon": "envelope.fill",
        "choice": m::choice_of(&account),
        "addresses": m::mailbox_addresses(&account),
        "valid": m::split_addresses("ana@x.com @y.com bad")["valid"],
        "level": m::to_mail_level("write"),
        "cap": m::DEFAULT_DAILY_CAP,
        "auto": m::can_send_without_asking(&json!({"allowedRecipients":["a@x.com"],"sendWithoutAsking":true})),
        "errors": m::MAIL_ERRORS.len(),
        "summary": m::summary(1, 1, 1, true),
    })
}

/// Media tools and settings from agentes-chat.
fn media_view() -> Value {
    use crate::bdots_media as m;

    let settings = m::media_settings_from(Some(&json!({"stickers":"often"})));
    json!({
        "headline": format!("{} · {} · {}", m::count_label(m::STICKER_MOODS.len()), m::count_label(m::gif_category_ids().len()), m::SEND_GIF_TOOL),
        "tone": "good",
        "icon": "sparkles",
        "moods": m::STICKER_MOODS.len(),
        "agentMoods": m::AGENT_STICKER_MOODS.len(),
        "categories": m::gif_category_ids(),
        "tool": m::is_media_tool("send_sticker"),
        "rating": settings["rating"],
        "stickers": settings["stickers"],
        "after": m::is_media_after_reply(Some(&json!({"mediaAfter":true}))),
        "line": m::media_line("image", "m1", true),
        "summary": m::summary(m::STICKER_MOODS.len(), m::gif_category_ids().len(), true, true),
    })
}

/// Reply sentinel and verdict helpers from agentes-chat.
fn replypolicy_view() -> Value {
    use crate::bdots_reply_policy as r;

    let verdict = r::reply_verdict("NO_REPLY", false, false);
    json!({
        "headline": format!("{} · {} · {}", r::count_label(r::VERDICTS.len()), r::NO_REPLY, verdict),
        "tone": if r::is_silent(verdict) { "secondary" } else { "good" },
        "icon": "arrowshape.turn.up.left.fill",
        "verdict": verdict,
        "silent": r::is_silent(verdict),
        "mustAnswer": r::must_answer(r::reply_verdict("hi", true, false)),
        "sentinel": r::is_sentinel_only("__NO_REPLY__"),
        "visible": r::visible_text("hi\nNO_REPLY\nthere", true),
        "reason": r::why_you_were_called(false, false, true),
        "lead": r::PAUSE_LEAD_MIN_CHARS,
        "summary": r::summary(3, r::VERDICTS.len(), true, false),
    })
}

/// Notice kinds and guidance from agentes-chat.
fn notices_view() -> Value {
    use crate::bdots_notices as n;

    let kind = "result";
    json!({
        "headline": format!("{} · {} · {}", n::count_label(n::NOTICE_KINDS.len()), n::notice_text(kind, true), n::notice_priority(kind)),
        "tone": if n::should_publish_notice(Some(&json!({"kind":"result"}))) { "good" } else { "secondary" },
        "icon": "bell.fill",
        "kinds": n::NOTICE_KINDS.len(),
        "quiet": n::QUIET_NOTICES.len(),
        "agentOnly": n::AGENT_ONLY_NOTICES.len(),
        "text": n::notice_text(kind, false),
        "publish": n::should_publish_notice(Some(&json!({"kind":"result"}))),
        "priority": n::notice_priority(kind),
        "handoff": n::handoff_guidance(Some("done"), true),
        "summary": n::summary(n::NOTICE_KINDS.len(), 3, 5, 3),
    })
}

/// GitHub pulse card from coucou.
fn github_view() -> Value {
    use crate::bdots_github as g;

    let pulse = serde_json::json!({"pulse":{"myPRs":[{"ci":"failure"}],"toReview":[],"mainCI":[{"ci":"success"}]}});
    json!({
        "headline": format!("{} · {} · {}", g::section_title("myPRs"), g::my_prs_value(&pulse["pulse"]["myPRs"].as_array().cloned().unwrap_or_default()), g::format_count(1200)),
        "tone": if g::worst_ci(&["success".to_owned()]) == "success" { "good" } else { "attention" },
        "icon": "chevron.left.forwardslash.chevron.right",
        "sections": g::GH_SECTIONS.len(),
        "prs": g::my_prs_value(&pulse["pulse"]["myPRs"].as_array().cloned().unwrap_or_default()),
        "ci": g::main_ci_summary(&pulse["pulse"]["mainCI"].as_array().cloned().unwrap_or_default()),
        "label": g::contributions_label(1200),
        "repo": g::short_repo("owner/repo"),
        "url": g::safe_github_url("https://github.com/o/r"),
        "day": g::day_label("2026-01-05"),
        "alert": g::github_alert(&[serde_json::json!({"kind":"ciFailed","prId":"p1"})]),
        "summary": g::summary(1, 1, 1, false),
    })
}

/// Dynamic aurora background from OpenMausBot.
fn aurora_view() -> Value {
    use crate::bdots_aurora_field as a;

    let (row, light) = a::brightest_row(900.0, 1874.0, 1162.0);
    let mut random = a::seeded(a::FIELD_SEED);
    let sample = random();
    json!({
        "headline": format!("{} · {} · {}", a::count_label(a::BAYER.len()), a::GROUND, a::PALETTE.len()),
        "tone": if light > 1.5 { "good" } else { "secondary" },
        "icon": "wand.and.stars",
        "ground": a::GROUND,
        "palette": a::PALETTE.len(),
        "pitch": a::PITCH,
        "rows": row,
        "brightness": format!("{light:.2}"),
        "fallsRight": a::falls_right(),
        "bayer": a::BAYER.len(),
        "sample": format!("{sample:.2}"),
        "var": a::field_var(),
        "summary": a::summary(a::BAYER.len(), a::LEVELS as usize, true, true),
    })
}

/// WhatsApp link and message words from coucou.
fn whatsapp_view() -> Value {
    use crate::bdots_whatsapp as w;

    let message = json!({"text":"hi","media":{"kind":"none"},"fromMe":false,"senderName":""});
    json!({
        "headline": format!("{} · {} · {}", w::WHATSAPP_GREEN, w::link_label("connected", None), w::count_label(w::LINK_STATES.len())),
        "tone": if w::link_color("connected") == "#22C55E" { "good" } else { "attention" },
        "icon": "message.fill",
        "green": w::WHATSAPP_GREEN,
        "states": w::LINK_STATES.len(),
        "errors": w::SEND_ERRORS.len(),
        "steps": w::INSTALL_STEPS.len(),
        "initials": w::initials("Ada Lovelace"),
        "duration": w::duration(75),
        "preview": w::preview(&message, false),
        "ago": w::time_ago(0, 300_000),
        "line": w::whatsapp_line("Connected", 2, false),
        "summary": w::summary(2, 3, true, false),
    })
}

/// Mail pill helpers from coucou.
fn coucoumail_view() -> Value {
    use crate::bdots_coucou_mail as m;

    let message =
        json!({"storeId":"inbox","entryId":"1","senderName":"","address":"ana@x.com","subject":"Hi","unread":true});
    let rule = json!({"kind":"junk"});
    json!({
        "headline": format!("{} · {} · {}", m::MAIL_BLUE, m::sender_name(&message), m::filter_title("unread")),
        "tone": if message["unread"] == true { "good" } else { "secondary" },
        "icon": "envelope.fill",
        "id": m::MAIL_ID,
        "filters": m::MAIL_FILTERS.len(),
        "fields": m::MAIL_FIELDS.len(),
        "name": m::sender_name(&message),
        "messageId": m::message_id(&message),
        "rule": m::rule_line(&rule),
        "reason": m::reason_line(&json!({"kind":"vip","value":"Ana"})),
        "line": m::mail_line(&message),
        "plans": m::split_plan("hi\n```coucou-mail\nplan\n```")["plan"],
        "summary": m::summary(4, 2, 3, true),
    })
}

/// Pill catalog and declared integrations from coucou.
fn pills_view() -> Value {
    use crate::bdots_pills as p;

    let declared = json!({"mainPill":p::DEFAULT_MAIN_PILL,"activeIntegrations":["agent_codex","integration_github"]});
    let clean = p::sanitize_declared(&declared, "windows");
    let pills = vec![json!({"id":"agent_codex"}), json!({"id":p::DEFAULT_MAIN_PILL})];
    json!({
        "headline": format!("{} · {} · {}", p::count_label(p::PILL_CATALOG.len()), p::count_label(p::available_pills("windows").len()), p::DEFAULT_MAIN_PILL),
        "tone": if clean["mainPill"].as_str() == Some(p::DEFAULT_MAIN_PILL) { "good" } else { "secondary" },
        "icon": "circle.grid.3x3.fill",
        "catalog": p::PILL_CATALOG.len(),
        "available": p::available_pills("windows").len(),
        "main": p::DEFAULT_MAIN_PILL,
        "declared": clean["activeIntegrations"].as_array().map_or(0, Vec::len),
        "subtitle": p::session_subtitle("agent_cursor"),
        "soon": p::is_coming_soon("integration_notion"),
        "first": p::order_pills(&pills, p::DEFAULT_MAIN_PILL)[0]["id"],
        "line": p::pill_line("x", "yes", false),
        "summary": p::summary(p::PILL_CATALOG.len(), p::available_pills("windows").len(), 2, true),
    })
}

/// Keyboard shortcuts from coucou.
fn coucoushortcuts_view() -> Value {
    use crate::bdots_shortcuts_coucou as s;

    let ids = vec!["a".to_owned(), "b".to_owned(), "c".to_owned()];
    json!({
        "headline": format!("{} · {} · {}", s::count_label(s::MODIFIERS.len()), s::format_keys(&s::parse_keys("Ctrl+Shift+K")), s::ISLAND_SHORTCUT_COUNT),
        "tone": if s::normalize_keys("Ctrl+K").is_some() { "good" } else { "attention" },
        "icon": "keyboard.fill",
        "modifiers": s::MODIFIERS.len(),
        "keys": s::display_keys("Ctrl+Up"),
        "normalized": s::normalize_keys("ctrl+alt+k"),
        "recorded": s::record_press(&json!({"key":"k","ctrlKey":true}))["kind"],
        "clashes": s::alt_gr_clashes("Ctrl+Alt+K").len(),
        "next": s::navigate(None, 1, 5),
        "pill": s::cycle_pill(&ids, Some("c"), 1),
        "action": s::island_key_action("o", true, false, false, false, false)["kind"],
        "summary": s::summary(6, 4, 1, true),
    })
}

/// Island layout from coucou.
fn islandlayout_view() -> Value {
    use crate::bdots_island_layout as i;

    let size = i::island_size("expanded", "chat", 1);
    json!({
        "headline": format!("{} · {}×{} · {}", i::ISLAND_MODES.len(), size["w"], size["h"], i::EXPANDED_W),
        "tone": if i::island_corner("expanded") == i::EXPANDED_CORNER { "good" } else { "secondary" },
        "icon": "rectangle.topthird.inset.fill",
        "modes": i::ISLAND_MODES.len(),
        "states": i::BOT_STATES.len(),
        "emotes": i::BOT_EMOTES.len(),
        "panel": format!("{}×{}", i::PANEL_W, i::PANEL_H),
        "notch": format!("{}×{}", i::NOTCH_W, i::NOTCH_H),
        "corner": i::island_corner("expanded"),
        "glow": i::bot_glow_color("working"),
        "opacity": i::bot_glow_opacity("working"),
        "project": i::color_for_project("Codync"),
        "wash": i::wash_rgba("cyan"),
        "line": i::island_line("compact", "chat", "idle"),
        "summary": i::summary(i::ISLAND_MODES.len(), i::BOT_STATES.len(), i::BOT_EMOTES.len(), true),
    })
}

/// Weekly recap from coucou.
fn recap_view() -> Value {
    use crate::bdots_recap as r;

    let monday = r::monday_of("2026-11-27");
    let turns = vec![
        json!({"start":0,"end":60,"day":monday,"agent":"integration_claude","project":"coucou"}),
        json!({"start":30,"end":120,"day":monday,"agent":"agent_codex","project":"codync"}),
    ];
    let week = r::summarize(&turns, &monday);
    json!({
        "headline": format!("{} · {} · {}", r::week_range_label(&monday, &r::add_days(&monday, 6)), r::count_label(week["turns"].as_u64().unwrap_or(0) as usize), r::RECAP_HOUR),
        "tone": if r::should_auto_show("2026-11-23", 9, "2026-11-09") { "good" } else { "secondary" },
        "icon": "calendar.badge.clock",
        "hour": r::RECAP_HOUR,
        "monday": monday,
        "previous": r::previous_week_start("2026-11-27"),
        "name": r::agent_name("integration_claude"),
        "seconds": r::merged_seconds(&turns),
        "duration": r::format_duration(135),
        "range": r::week_range_label("2026-09-28", "2026-10-04"),
        "line": r::recap_line(&monday, 2, 135),
        "summary": r::summary(1, 2, 2, true),
    })
}

/// What's new rules from coucou.
fn whatsnew_view() -> Value {
    use crate::bdots_whats_new as w;

    let file =
        json!({"releases":[{"version":"2.46.0","items":[{"title":{"en":"Aurora background","es":"Fondo aurora"}}]}]});
    let release = w::release_for(Some(&file), "2.46.0");
    json!({
        "headline": format!("{} · {} · {}", w::count_label(w::ICON_NAMES.len()), w::compare_versions("2.46.0", "2.45.1"), w::STAT_KINDS.len()),
        "tone": if w::compare_versions("2.46.0", "2.45.1") > 0 { "good" } else { "secondary" },
        "icon": "bell.badge.fill",
        "icons": w::ICON_NAMES.len(),
        "stats": w::STAT_KINDS.len(),
        "version": "2.46.0",
        "title": w::release_title(&release, "es"),
        "items": w::release_count(&release),
        "iconName": w::icon_name("sparkles"),
        "laterMs": w::LATER_MS,
        "page": w::release_page("windows", "2.46.0"),
        "hint": w::shows_update_hint(true, "working", false),
        "summary": w::summary(w::ICON_NAMES.len(), w::STAT_KINDS.len(), 1, false),
    })
}

/// Desktop Mochi geometry from coucou.
fn mochidesktop_view() -> Value {
    use crate::bdots_mochi_desktop as m;

    let gaze = m::gaze(60.0, 60.0, 320.0, 60.0);
    json!({
        "headline": format!("{} · {} · {}", m::count_label(m::DESKTOP_PHASES.len()), m::PANEL_SIZE as u64, m::RETURN_DELAY_MS),
        "tone": if m::agent_active("working") { "good" } else { "secondary" },
        "icon": "face.smiling.fill",
        "phases": m::DESKTOP_PHASES.len(),
        "panel": m::PANEL_SIZE as u64,
        "sleep": m::SLEEP_TIMEOUT as u64,
        "distance": m::SLEEP_MOUSE_DISTANCE as u64,
        "gaze": format!("{:.2}", gaze["lookX"].as_f64().unwrap_or(0.0)),
        "alert": m::alert_active(false, &["question".to_owned()]),
        "pointerMs": m::POINTER_MEMORY_MS,
        "line": m::desktop_line("landed", false, true),
        "summary": m::summary(m::PANEL_SIZE as u64, m::SLEEP_MOUSE_DISTANCE as u64, m::POINTER_MEMORY_MS, true),
    })
}

/// Spotify player from coucou.
fn spotify_view() -> Value {
    use crate::bdots_spotify as s;

    let state = json!({
        "playing": true,
        "position": 10.0,
        "positionAt": 1_000,
        "volume": 50,
        "shuffle": false,
        "repeat": false,
        "track": {"id":"spotify:track:1","title":"Song","artist":"Band","duration":200.0,"artUrl":"cover"},
    });
    let active = vec![s::SPOTIFY_ID.to_owned()];
    json!({
        "headline": format!("{} · {} · {}", s::format_time(s::spotify_position(&state, 11_000)), s::track_kind(Some(&state["track"])), s::SPOTIFY_GREEN),
        "tone": if s::music_playing(&state, &active) { "good" } else { "secondary" },
        "icon": "music.note.fill",
        "playing": s::music_playing(&state, &active),
        "position": s::format_time(s::spotify_position(&state, 11_000)),
        "remaining": s::format_time(s::remaining_seconds(&state, 11_000)),
        "progress": format!("{:.2}", s::progress_fraction(&state, 11_000)),
        "volume": s::volume_icon(50.0),
        "track": s::track_line(Some(&state["track"])),
        "dance": s::island_dances(true, "working", "compact", "chat", None),
        "line": s::state_line(&state),
        "summary": s::summary(1, s::DANCE_STATES.len(), s::volume_level(50.0), true),
    })
}

/// Animation easing from coucou.
fn anim_view() -> Value {
    use crate::bdots_anim as a;

    let (value, velocity) =
        a::spring_step(0.0, 1.0, 0.0, a::spring_omega(a::DEFAULT_RESPONSE), a::DEFAULT_DAMPING, 1.0 / 60.0);
    json!({
        "headline": format!("{} · {} · {}", a::EASE_NAMES.len(), a::duration_label(a::CLOSE_DURATION_MS), a::TRACKED_MODES.len()),
        "tone": if a::spring_settled(value, 1.0, velocity) { "secondary" } else { "good" },
        "icon": "waveform.path",
        "eases": a::EASE_NAMES.len(),
        "modes": a::TRACKED_MODES.len(),
        "closeMs": a::CLOSE_DURATION_MS,
        "curve": format!("{:.2}", a::close_curve(0.5)),
        "spring": format!("{:.2}", value),
        "response": a::DEFAULT_RESPONSE,
        "damping": a::DEFAULT_DAMPING,
        "line": a::anim_line("out", a::CLOSE_DURATION_MS, false),
        "summary": a::summary(a::EASE_NAMES.len(), a::TRACKED_MODES.len(), 12, true),
    })
}

/// Closed island from coucou.
fn closed_view() -> Value {
    use crate::bdots_closed as c;

    let claude = c::closed_content("claude", "10:42", "Fri, 27 Nov", Some(43.4), None, None);
    let music = c::closed_content("music", "10:42", "Fri, 27 Nov", None, Some("Song"), Some("Band"));
    json!({
        "headline": format!("{} · {}px · {}", c::CLOSED_ISLANDS.len(), c::CLOSED_H, c::closed_island(Some("music"))),
        "tone": if c::is_blank("music") { "secondary" } else { "good" },
        "icon": "rectangle.topthird.inset.fill",
        "styles": c::CLOSED_ISLANDS.len(),
        "height": c::CLOSED_H,
        "minWidth": c::CLOSED_MIN_W,
        "maxWidth": c::CLOSED_MAX_W,
        "dot": c::content_dot(&claude),
        "claude": c::content_text(&claude),
        "music": c::content_text(&music),
        "note": c::has_note(&music),
        "width": c::closed_width(200, 20),
        "line": c::closed_line("music", c::closed_width(200, 20)),
        "summary": c::summary(c::CLOSED_ISLANDS.len(), c::closed_width(200, 20), c::CLOSED_H, false),
    })
}

/// Plan usage from coucou.
fn plan_view() -> Value {
    use crate::bdots_plan as p;

    let claude = p::parse_claude_plan(
        Some(&json!({
            "five_hour": {"usedPct": 73, "resetsAt": 9_000},
        })),
        1_000,
    );
    let now = 1_000;
    let codex = p::parse_codex_plan(
        Some(&json!({
            "rateLimits": {"planType": "plus", "primary": {"usedPct": 42, "resetsAt": 9_000}},
        })),
        now,
    );
    json!({
        "headline": format!("{} · {} · {}", p::pill_label("Claude", Some(&claude), now), p::pill_label("Codex", Some(&codex), now), p::PLAN_COLORS.len()),
        "tone": if p::codex_is_stale(Some(&codex), now) { "secondary" } else { "good" },
        "icon": "chart.bar.fill",
        "titles": p::PLAN_TITLES.len(),
        "windows": p::PLAN_WINDOWS.len(),
        "claude": p::pill_label("Claude", Some(&claude), now),
        "codex": p::pill_label("Codex", Some(&codex), now),
        "color": p::plan_color(p::dominant_pct(Some(&claude), now)),
        "age": p::age_label(1_000, 61_000),
        "reset": p::reset_label(&json!({"usedPct":50,"resetsAt":3_600_000}), false, 0),
        "line": p::plan_line("Claude", Some(&claude), now),
        "summary": p::summary(p::PLAN_TITLES.len(), p::PLAN_WINDOWS.len(), p::PLAN_COLORS.len(), false),
    })
}

/// File diffs from coucou.
fn diff_view() -> Value {
    use crate::bdots_diff as d;

    let change = d::from_edit("a\nb", "a\nc", "src/main.rs");
    let step = d::make_diff_step("main.rs", 1, 1, 7);
    json!({
        "headline": format!("{} · {} · {}", d::DIFF_KINDS.len(), d::DIFF_TOOLS.len(), d::file_name("a/b/main.rs")),
        "tone": if change["tooLarge"] == true { "secondary" } else { "good" },
        "icon": "doc.text.fill",
        "kinds": d::DIFF_KINDS.len(),
        "tools": d::DIFF_TOOLS.len(),
        "path": d::file_name("a/b/main.rs"),
        "added": change["added"],
        "removed": change["removed"],
        "step": step,
        "parsed": d::parse_diff_step(&step)["diffId"],
        "preview": d::to_one_line("one\ntwo", 200),
        "line": d::diff_line("a/main.rs", 1, 1),
        "summary": d::summary(d::DIFF_KINDS.len(), d::DIFF_TOOLS.len(), d::DIFF_MAX_LINES, false),
    })
}

/// Launch projects and drop targets from coucou.
fn launch_view() -> Value {
    use crate::bdots_launch as l;

    let list = vec!["/home/me/alpha".to_owned(), "/home/me/beta".to_owned()];
    let projects = l::remember_project("/home/me/gamma", &list, false, l::MAX_PROJECTS);
    let layout = l::drop_targets_layout(2);
    json!({
        "headline": format!("{} · {} · {}", l::project_name("/home/me/gamma"), projects.len(), l::MAX_PROJECTS),
        "tone": if l::is_root_or_home("/home/me") { "secondary" } else { "good" },
        "icon": "folder.fill",
        "projects": projects.len(),
        "targets": l::MAX_DROP_TARGETS,
        "name": l::project_name("/home/me/gamma"),
        "path": l::normalize_folder("/home/me/gamma/"),
        "absolute": l::is_absolute("/home/me/gamma"),
        "rows": layout["rows"].as_array().map_or(0, Vec::len),
        "height": l::drop_list_height(2),
        "line": l::project_line("/home/me/gamma", projects.len()),
        "summary": l::summary(projects.len(), 2, l::MAX_PROJECTS, false),
    })
}

/// App state rules from coucou.
fn state_view() -> Value {
    use crate::bdots_state as s;

    let task = s::task_for("codex", "Codex", "agent", "#7C5CFC");
    let active = vec!["spotify".to_owned()];
    json!({
        "headline": format!("{} · {} · {}", s::PILL_BADGES.len(), s::AGENT_SOURCES.len(), s::MESSAGE_ROLES.len()),
        "tone": if s::is_badge(Some("error")) { "good" } else { "secondary" },
        "icon": "square.stack.3d.up.fill",
        "badges": s::PILL_BADGES.len(),
        "sources": s::AGENT_SOURCES.len(),
        "roles": s::MESSAGE_ROLES.len(),
        "maxDiffs": s::MAX_DIFFS_PER_PILL,
        "ttl": s::DIFF_TTL_MS,
        "task": s::state_line(&task),
        "kept": s::is_kept("spotify", "codex", &active),
        "line": s::state_line(&s::set_pill_badge(&task, Some("approval"))),
        "summary": s::summary(s::PILL_BADGES.len(), s::AGENT_SOURCES.len(), s::MESSAGE_ROLES.len(), true),
    })
}

/// Phone chat model catalog from coucou.
fn phonechat_view() -> Value {
    use crate::bdots_phone_chat_coucou as p;

    let allowed = p::default_allowed();
    let has_key = json!({"openai": true, "gemini": false});
    let urls = json!({"custom": "http://localhost", "openrouter": ""});
    json!({
        "headline": format!("{} · {} · {}", p::MAX_ALLOWED, p::CHAT_PROVIDERS.len(), allowed.len()),
        "tone": if p::has_catalog("openai") { "good" } else { "secondary" },
        "icon": "iphone.fill",
        "allowed": allowed.len(),
        "providers": p::CHAT_PROVIDERS.len(),
        "max": p::MAX_ALLOWED,
        "id": p::model_id("openai", "gpt-5"),
        "provider": p::provider_of("openai/gpt-5"),
        "model": p::first_model(&allowed, "openai"),
        "usable": p::usable_providers(&has_key, &urls).len(),
        "line": p::chat_line(allowed.len(), p::CHAT_PROVIDERS.len()),
        "summary": p::summary(allowed.len(), p::CHAT_PROVIDERS.len(), p::MAX_ALLOWED, false),
    })
}

/// Update state from coucou.
fn updatestate_view() -> Value {
    use crate::bdots_update_state as u;

    let status = json!({
        "current": "2.44.1",
        "latest": {"version": "2.45.0"},
        "phase": {"kind": "downloading"},
        "consent": true,
    });
    json!({
        "headline": format!("{} · {} · {}", u::UPDATE_PHASES.len(), u::UPDATE_CHECKS.len(), u::UPDATE_OFFERS.len()),
        "tone": if u::is_busy(u::phase_kind(&status)) { "good" } else { "secondary" },
        "icon": "arrow.down.circle.fill",
        "phases": u::UPDATE_PHASES.len(),
        "checks": u::UPDATE_CHECKS.len(),
        "offers": u::UPDATE_OFFERS.len(),
        "phase": u::phase_kind(&status),
        "version": u::display_version(&status),
        "progress": u::progress_line(0.42),
        "header": u::header_line(Some("Faster islands"), "2.44.1"),
        "line": u::update_line(&status),
        "summary": u::summary(u::UPDATE_PHASES.len(), u::UPDATE_CHECKS.len(), u::UPDATE_OFFERS.len(), true),
    })
}

/// Settings search from coucou.
fn settings_search_view() -> Value {
    use crate::bdots_settings_search as s;

    let entries = s::default_entries();
    let hits = s::search("sound", &entries);
    json!({
        "headline": format!("{} · {} · {}", s::SETTINGS_PAGES.len(), s::MATCH_KINDS.len(), s::MAX_HITS),
        "tone": if s::has_words(&s::words("sound")) { "good" } else { "secondary" },
        "icon": "magnifyingglass",
        "pages": s::SETTINGS_PAGES.len(),
        "kinds": s::MATCH_KINDS.len(),
        "hits": hits.len(),
        "words": s::word_count("Sound  Volume"),
        "first": s::first_word("Sound Volume"),
        "hit": s::hit_line(&hits[0]),
        "label": s::hit_label(&hits[0]),
        "line": s::normalize("  Café  "),
        "summary": s::summary(s::SETTINGS_PAGES.len(), s::MATCH_KINDS.len(), hits.len(), hits.is_empty()),
    })
}

/// Island state machine from coucou.
fn fsm_view() -> Value {
    use crate::bdots_fsm as f;

    let due = f::collapse_due(1_000.0, f::HOME_DELAY);
    json!({
        "headline": format!("{} · {} · {}", f::FSM_STATES.len(), f::HOME_DELAY as i64, f::PETIT_DELAY as i64),
        "tone": if f::can_collapse("home", false) { "good" } else { "secondary" },
        "icon": "switch.2",
        "states": f::FSM_STATES.len(),
        "homeDelay": f::HOME_DELAY,
        "petitDelay": f::PETIT_DELAY,
        "state": f::transition("hidden", "petit"),
        "entered": f::mouse_entered("hidden", false, false),
        "left": f::mouse_left("coucou", false),
        "due": format!("{:.0}", due),
        "line": f::fsm_line("home", true),
        "summary": f::summary(f::FSM_STATES.len(), 6, 3, true),
    })
}

/// Approval hooks from coucou.
fn hooks_view() -> Value {
    use crate::bdots_hooks as h;

    let pending = json!({"pillId":"codex","sessionId":"s1","tool":"Bash","requestId":"r1"});
    json!({
        "headline": format!("{} · {} · {}", h::TURN_OVER.len(), h::POST_TOOLS.len(), h::APPROVAL_VIEWS.len()),
        "tone": if h::turn_over("Stop") { "good" } else { "secondary" },
        "icon": "bolt.fill",
        "hooks": h::TURN_OVER.len(),
        "tools": h::POST_TOOLS.len(),
        "views": h::APPROVAL_VIEWS.len(),
        "settled": h::settled_elsewhere(&pending, "PostToolUse", "codex", "s1", Some("Bash")),
        "view": h::approval_view(&pending),
        "step": h::step_label(h::prompt_step("<command-name>npm test</command-name>").as_deref()),
        "line": h::hook_line("Stop", true),
        "summary": h::summary(h::TURN_OVER.len(), h::POST_TOOLS.len(), h::APPROVAL_VIEWS.len(), true),
    })
}

/// Island agents from coucou.
fn islandagents_view() -> Value {
    use crate::bdots_agents as a;

    json!({
        "headline": format!("{} · {} · {}", a::KNOWN_AGENTS.len(), a::APPROVAL_AGENTS.len(), a::FALLBACK_COLORS.len()),
        "tone": if a::takes_card(Some("codex"), None) { "good" } else { "secondary" },
        "icon": "person.2.fill",
        "known": a::KNOWN_AGENTS.len(),
        "approvals": a::APPROVAL_AGENTS.len(),
        "fallbacks": a::FALLBACK_COLORS.len(),
        "name": a::agent_name("codex"),
        "color": a::agent_color("codex"),
        "pill": a::pill_id("codex"),
        "valid": a::validate_agent(Some("custom-agent")),
        "line": a::agent_line("codex"),
        "summary": a::summary(a::KNOWN_AGENTS.len(), a::APPROVAL_AGENTS.len(), a::FALLBACK_COLORS.len(), true),
    })
}

/// Mochi wardrobe from coucou.
fn wardrobe_view() -> Value {
    use crate::bdots_wardrobe as w;

    json!({
        "headline": format!("{} · {} · {}", w::OUTFIT_SELECTIONS.len(), w::outfit_count(), w::DEFAULT_OUTFIT),
        "tone": if w::is_default("auto") { "good" } else { "secondary" },
        "icon": "tshirt.fill",
        "selections": w::OUTFIT_SELECTIONS.len(),
        "outfits": w::outfit_count(),
        "selection": w::parse_outfit(Some("crown")),
        "season": w::seasonal_outfit(2026, 12, 25),
        "resolved": w::resolve_outfit("auto", 2026, 12, 25),
        "label": w::outfit_label("crown"),
        "header": w::wardrobe_header(None, "auto", 2026, 12, 25),
        "line": w::outfit_line("crown"),
        "summary": w::summary(w::OUTFIT_SELECTIONS.len(), w::outfit_count(), 5, true),
    })
}

/// Mochi greeting from coucou.
fn greeting_view() -> Value {
    use crate::bdots_greeting as g;

    let pose = json!({"x":320.0,"y":90.0,"sx":1.0,"sy":1.0,"hb":58.0});
    json!({
        "headline": format!("{} · {}×{} · {}", g::TIMELINE.len(), g::GREETING_W as i64, g::GREETING_H as i64, g::ASP),
        "tone": if g::in_greeting(g::greeting_end()) { "good" } else { "secondary" },
        "icon": "hand.wave.fill",
        "markers": g::TIMELINE.len(),
        "end": g::greeting_end(),
        "leave": g::auto_leave(),
        "diameter": g::compact_diameter(),
        "bounds": g::mochi_bounds(&pose)["left"],
        "collapse": g::collapse_progress(2.6, 2.5),
        "line": g::pose_line(&pose),
        "summary": g::summary(g::TIMELINE.len(), g::GREETING_W as u64, g::GREETING_H as u64, true),
    })
}

/// Per-pill colours from coucou.
fn pill_colors_view() -> Value {
    use crate::bdots_pill_colors as p;

    let colors = json!({"mochi": "#f4505e"});
    json!({
        "headline": format!("{} · {} · {}", p::palette_count(), p::color_count(&colors), p::DEFAULT_PILL_COLOR),
        "tone": if p::readable_on_dark(p::DEFAULT_PILL_COLOR) { "good" } else { "secondary" },
        "icon": "paintbrush.fill",
        "palette": p::palette_count(),
        "colored": p::color_count(&colors),
        "color": p::pill_color("mochi", "#FFFFFF", &colors),
        "nearest": p::nearest_palette_color("#000001"),
        "line": p::line("mochi", "#FFFFFF", &json!({})),
        "summary": p::summary(&colors, 12),
    })
}

/// Local calendar bookings from coucou.
fn calendar_view() -> Value {
    use crate::bdots_calendar as c;

    let raw = json!([
        {"id":"standup","title":"Standup","start":"2026-11-29T09:00:00Z","end":"2026-11-29T09:15:00Z"}
    ]);
    let bookings = c::bookings_or_empty(&raw);
    json!({
        "headline": format!("{} · {} · {}", c::booking_count(&raw), c::GRID_DAYS, c::month_label(2026, 11)),
        "tone": if c::next_booking(&bookings).is_some() { "good" } else { "secondary" },
        "icon": "calendar.badge.clock",
        "bookings": c::booking_count(&raw),
        "grid": c::GRID_DAYS,
        "day": c::booking_day_key("2026-11-29T09:00:00Z"),
        "next": c::next_booking(&bookings).map_or_else(String::new, |b| c::booking_line(&b)),
        "summary": c::summary(&bookings, 2026, 11),
    })
}

/// Shortcut key combos from coucou.
fn key_combos_view() -> Value {
    use crate::bdots_key_combos as k;

    let held: Vec<String> = ["KeyS", "ControlLeft", "KeyS", "AltLeft"].iter().map(|code| (*code).to_owned()).collect();
    let combo = k::combo_from_keys(&held);
    json!({
        "headline": format!("{} · {} · {}", k::MAX_COMBO, k::MODIFIER_CODES.len(), k::combo_label(&combo)),
        "tone": if k::is_combo_full(&combo) { "good" } else { "secondary" },
        "icon": "keyboard.fill",
        "max": k::MAX_COMBO,
        "codes": k::MODIFIER_CODES.len() + k::OTHER_CODES.len(),
        "combo": k::combo_label(&combo),
        "mask": k::modifier_mask(&combo),
        "summary": k::summary(k::MODIFIER_CODES.len(), k::OTHER_CODES.len(), 0),
    })
}

/// Upload drop choreography from coucou.
fn upload_seq_view() -> Value {
    use crate::bdots_upload_sequence as u;

    let t = 3.5;
    json!({
        "headline": format!("{} · {}×{} · {}", u::phase_count(), u::UPLOAD_W as i64, u::ISLAND_H as i64, u::phase_at(t)),
        "tone": if u::bar_progress(t) > 0.0 { "good" } else { "secondary" },
        "icon": "arrow.up.to.line",
        "markers": u::phase_count(),
        "drop": u::T_DROP,
        "progress": u::bar_progress(t),
        "phase": u::phase_at(t),
        "follow": u::follow_x(u::FOLLOW_MIN),
        "summary": u::summary(t),
    })
}

/// Subscription rows and model chips from coucou.
fn subscriptions_view() -> Value {
    use crate::bdots_subscriptions as s;

    let rows = s::read_subscriptions(&json!([
        {"provider":"anthropic","tool":"claude_code","installed":true,"on":true}
    ]));
    json!({
        "headline": format!("{} · {} · {}", s::on_count(&rows), s::installed_count(&rows), s::ready_count(&rows)),
        "tone": if s::ready_count(&rows) > 0 { "good" } else { "secondary" },
        "icon": "checkmark.seal.fill",
        "providers": rows.len(),
        "on": s::on_count(&rows),
        "ready": s::ready_count(&rows),
        "chip": s::chip_label(&rows, "anthropic", "Opus"),
        "first": s::first_ready_provider(&rows).unwrap_or_default(),
        "summary": s::summary(&rows),
    })
}

/// Built-in sounds from coucou.
fn sounds_view() -> Value {
    use crate::bdots_sound as s;

    json!({
        "headline": format!("{} · {} · {}%", s::sound_count(), s::sounds_in_category("mochi").len(), s::volume_percent(s::DEFAULT_VOLUME)),
        "tone": if s::is_sound_name("greet") { "good" } else { "secondary" },
        "icon": "speaker.wave.2.fill",
        "sounds": s::sound_count(),
        "mochi": s::sounds_in_category("mochi").len(),
        "volume": s::volume_percent(s::DEFAULT_VOLUME),
        "file": s::sound_file("greet"),
        "line": s::sound_line("greet", &[]),
        "summary": s::summary(&[], s::DEFAULT_VOLUME, true),
    })
}

/// Hub frame gate from coucou.
fn frame_gate_view() -> Value {
    use crate::bdots_frame_gate as f;

    let box_value = f::read_box(&json!({"top":10,"left":20,"bottom":110,"right":220,"width":200,"height":100}))
        .unwrap_or(json!({}));
    json!({
        "headline": format!("{} · {} · {}", f::BOX_FIELDS.len(), f::VIEWPORT.0, f::gate_reason(1, "visible", true)),
        "tone": if f::should_animate(1, "visible", true) { "good" } else { "secondary" },
        "icon": "rectangle.on.rectangle",
        "viewport": format!("{}×{}", f::VIEWPORT.0, f::VIEWPORT.1),
        "onscreen": f::on_screen(&box_value, f::VIEWPORT.0 as f64, f::VIEWPORT.1 as f64),
        "pixels": f::visible_pixels(&box_value, f::VIEWPORT.0 as f64, f::VIEWPORT.1 as f64),
        "gate": f::gate_reason(1, "visible", true),
        "summary": f::summary(1, 1, "visible", true),
    })
}

/// Weekly recap share card from coucou.
fn share_card_view() -> Value {
    use crate::bdots_share_card as s;

    json!({
        "headline": format!("{}×{} · {} · {}", s::SHARE_W, s::SHARE_H, s::BADGE_H as i64, s::INK),
        "tone": if s::SHARE_W > s::SHARE_H { "secondary" } else { "good" },
        "icon": "square.and.arrow.up",
        "width": s::SHARE_W,
        "height": s::SHARE_H,
        "badges": s::badge_tops(40.0, 4).len(),
        "line": s::share_line("2026-11-23", "2026-11-29", 12, 90),
        "summary": s::summary(4, false, s::SHARE_W, s::SHARE_H),
    })
}

/// Weekly recap sent to the phone from coucou.
fn recap_phone_view() -> Value {
    use crate::bdots_recap_phone as p;

    let history = json!({
        "prefs": {"hideProjects": false},
        "turns": [
            {"start":0,"end":60,"day":"2026-11-23","agent":"integration_claude","project":"coucou","allowed":3,"denied":1},
            {"start":120,"end":180,"day":"2026-11-24","agent":"agent_codex","project":"codync"}
        ]
    });
    let recap = p::recap_for_phone(Some(&history), "2026-11-30").unwrap_or(json!({}));
    json!({
        "headline": format!("{} · {} · {}", p::recap_week_key("2026-11-30"), p::sessions_label(&recap), p::minutes_label(&recap)),
        "tone": if p::is_approval_healthy(&recap) { "good" } else { "secondary" },
        "icon": "iphone.and.arrow.forward",
        "week": p::recap_week_key("2026-11-30"),
        "sessions": p::sessions_label(&recap),
        "agent": recap["topAgent"].as_str().unwrap_or(""),
        "line": p::recap_line(&recap),
        "summary": p::summary(&recap),
    })
}

/// Overview task ticker from coucou.
fn ticker_view() -> Value {
    use crate::bdots_ticker as t;

    let steps: Vec<String> = ["a", "b", "c"].iter().map(|step| (*step).to_owned()).collect();
    let queue = t::enqueue(&[], &steps, 7, 5);
    json!({
        "headline": format!("3 · {} · {}ms", t::MAX_QUEUE, t::DURATION as i64),
        "tone": if t::is_animating(None, queue.len()) { "good" } else { "secondary" },
        "icon": "text.lines.bullet",
        "rows": t::rest_positions().as_array().map_or(0, Vec::len),
        "queue": queue.len(),
        "height": t::ROW_H,
        "progress": t::transition_progress(t::DURATION / 2.0, 0.0),
        "summary": t::summary(queue.len(), false, true),
    })
}

/// Mini Mochis from coucou.
fn mini_bots_view() -> Value {
    use crate::bdots_mini_bots as m;

    let entries = [json!({"taskId":"a","state":"idle","color":"#000000"})];
    let dims = m::canvas_dimensions(22.0, 2.0);
    json!({
        "headline": format!("{} · {} · {}", m::mini_bot_count(&entries), m::css_label(m::engine_size(22.0)), m::effective_dpr(3.0)),
        "tone": if m::mini_bot_count(&entries) > 0 { "good" } else { "secondary" },
        "icon": "figure.wave",
        "minis": m::mini_bot_count(&entries),
        "body": m::slot_size(22.0),
        "canvas": dims["px"],
        "state": m::state_for(&entries[0]),
        "summary": m::summary(&entries, 2.0, 22.0),
    })
}

/// Plan pills from coucou.
fn plan_pills_view() -> Value {
    use crate::bdots_plan_pills as p;

    let settings = json!({
        "showPlanInNotch": true,
        "planRelayInstalled": true,
        "showPlanInCompactIsland": true,
        "showCodexPlanInNotch": true
    });
    let pills = p::enabled_pills("overview", "compact", &settings);
    json!({
        "headline": format!("{} · {} · {}", pills.len(), p::PILL_KINDS.len(), p::STORE_KEY),
        "tone": if p::plan_card_open(true, false, "overview", "compact", &settings) { "good" } else { "secondary" },
        "icon": "chart.bar.fill",
        "pills": pills.len(),
        "view": p::OVERVIEW_VIEW,
        "mode": p::COMPACT_MODE,
        "color": p::open_plan_color(false, None, None, 1000),
        "summary": p::summary("overview", "compact", &settings, true),
    })
}

/// Upload canvas from coucou.
fn upload_canvas_view() -> Value {
    use crate::bdots_upload_canvas as c;

    json!({
        "headline": format!("{} · {} · {}", c::TEXT_RIGHT as i64, c::chip_count(), c::BODY_STEPS),
        "tone": if c::button_at(120.0, 110.0) == Some("ask") { "good" } else { "secondary" },
        "icon": "square.on.square",
        "chips": c::chip_count(),
        "button": c::button_at(120.0, 110.0).unwrap_or(""),
        "font": c::font_shorthand(600, 24.0),
        "right": c::text_right(false),
        "summary": c::summary(c::TEXT_RIGHT, 0.5, false),
    })
}

/// Script font stacks from coucou.
fn fonts_view() -> Value {
    use crate::bdots_fonts as f;

    json!({
        "headline": format!("{} · {} · {}", f::family_count(), f::WINDOWS_FAMILIES.len(), f::LINUX_FAMILIES.len()),
        "tone": if f::has_family("Noto Sans Arabic") { "good" } else { "secondary" },
        "icon": "textformat.size",
        "families": f::family_count(),
        "windows": f::WINDOWS_FAMILIES.len(),
        "linux": f::LINUX_FAMILIES.len(),
        "script": f::font_for_locale("zh-Hans"),
        "font": f::font_shorthand(600, 24, &f::system_font_stack()),
        "summary": f::summary("zh-Hans", "你好"),
    })
}

/// Hub hero themes from coucou.
fn hub_themes_view() -> Value {
    use crate::bdots_hub_themes as h;

    let page = "insights";
    json!({
        "headline": format!("{} · {} · {}", h::theme_count(), h::theme_color(page), h::cast_count(page)),
        "tone": if h::has_theme(page) { "good" } else { "secondary" },
        "icon": "sparkles",
        "themes": h::theme_count(),
        "cast": h::cast_count(page),
        "color": h::theme_color(page),
        "line": h::theme_line(page),
        "summary": h::summary(page, 2),
    })
}

/// Desktop Mochi frame pacing from coucou.
fn desktop_frames_view() -> Value {
    use crate::bdots_desktop_frames as d;

    json!({
        "headline": format!("{} · {} · {}", d::draw_width(120.0) as i64, d::side_margin(120.0) as i64, d::schedule_kind(false)),
        "tone": if d::should_schedule(true, false) { "good" } else { "secondary" },
        "icon": "desktopcomputer",
        "draw": d::draw_width(120.0),
        "margin": d::side_margin(120.0),
        "awake": d::frame_interval(false),
        "asleep": d::frame_interval(true),
        "summary": d::summary(120.0, false, 2.0),
    })
}

/// View and ticker rules from coucou.
fn view_rules_view() -> Value {
    use crate::bdots_view_rules as v;

    let task = json!({"id":"agent_codex","state":"working","steps":[],"agent":"agent_codex"});
    json!({
        "headline": format!("{} · {} · {}ms", v::VIEW_NAMES.len(), v::WASHES.len(), v::CLICK_GUARD_MS),
        "tone": if v::has_session_ticker(&task) { "good" } else { "secondary" },
        "icon": "rectangle.split.3x1",
        "views": v::VIEW_NAMES.len(),
        "ticker": v::has_session_ticker(&task),
        "tone_color": v::wash_color("amber"),
        "line": v::ticker_line(&task),
        "summary": v::summary(&task, "overview", 700),
    })
}

/// Flow dictation keys from coucou.
fn flow_view() -> Value {
    use crate::bdots_flow as f;

    let id = f::flow_key_id("custom", &["ControlLeft".to_owned(), "KeyF".to_owned()]);
    json!({
        "headline": format!("{} · {} · {}", f::FLOW_KEYS.len(), f::EDGES.len(), f::STYLES.len()),
        "tone": if f::is_custom_key(&id) { "good" } else { "secondary" },
        "icon": "waveform.path.ecg",
        "keys": f::FLOW_KEYS.len(),
        "id": id,
        "clock": f::clock(3725.0),
        "speaker": f::speaker_color(0),
        "summary": f::summary("right_ctrl", 3, "natural", true),
    })
}

/// Integration cards from coucou.
fn integration_cards_view() -> Value {
    use crate::bdots_integration_cards as i;

    let id = "integration_notion";
    let info = json!({"configured":true,"data":{"pages":[{}]}});
    let status = i::idle_status(id, &info, "");
    json!({
        "headline": format!("{} · {} · {}", i::INTEGRATION_IDS.len(), i::OPEN_URLS.len(), i::DATA_KEYS.len()),
        "tone": if i::has_integration_data(id, &info) { "good" } else { "secondary" },
        "icon": "square.grid.2x2",
        "integrations": i::INTEGRATION_IDS.len(),
        "label": status["label"],
        "color": status["color"],
        "key": i::data_key(id),
        "summary": i::summary(id, &info, ""),
    })
}

/// Forge card rows from coucou.
fn forge_card_view() -> Value {
    use crate::bdots_forge_card as f;

    let sections = json!({"github":"myPRs"});
    let section = f::open_section(&sections, "github");
    json!({
        "headline": format!("{} · {} · {}", f::FORGE_PROVIDERS.len(), f::FORGE_SECTIONS.len(), f::mini_row_days()),
        "tone": if f::is_forge_provider("github") { "good" } else { "secondary" },
        "icon": "chevron.left.forwardslash.chevron.right",
        "providers": f::FORGE_PROVIDERS.len(),
        "section": section,
        "refresh": f::refresh_kind(section),
        "title": f::card_title(&json!({})).to_owned(),
        "summary": f::summary("github", 4, section),
    })
}

/// What's-new card from coucou.
fn whats_new_view() -> Value {
    use crate::bdots_whats_new_view as w;

    let release = json!({"items":[
        {"title":{"en":"Fast"},"detail":{"en":"Quicker"},"icon":"sparkles"}
    ]});
    let items = w::visible_items(&release, "en");
    json!({
        "headline": format!("{} · {} · {}", w::MAX_ITEMS, w::BUTTON_KINDS.len(), items.len()),
        "tone": if w::should_rebuild("2.45.1:1:en", "") { "good" } else { "secondary" },
        "icon": "gift.fill",
        "items": items.len(),
        "stat": w::stat_line("calls", 2),
        "button": w::button("Buy", "primary")["class"],
        "summary": w::summary("2.45.1", items.len(), 1, "en"),
    })
}

/// Calendar detail card from coucou.
fn calendar_detail_view() -> Value {
    use crate::bdots_calendar_detail as c;

    let from = crate::bdots_calendar::days_from_civil(2026, 11, 1) * 86_400_000;
    let until = crate::bdots_calendar::days_from_civil(2026, 11, 30) * 86_400_000;
    let data = json!({
        "rangeStart": from,
        "rangeEnd": until,
        "bookings": [{"id":"a","title":"Standup","start":"2026-11-23T09:00:00Z","end":"2026-11-23T09:30:00Z"}]
    });
    let state = c::read_detail(&data).unwrap_or(json!({}));
    let bookings = state["bookings"].as_array().cloned().unwrap_or_default();
    json!({
        "headline": format!("{} · {} · {}", c::DETAIL_LEVELS.len(), bookings.len(), state["firstDay"].as_str().unwrap_or("")),
        "tone": if bookings.is_empty() { "secondary" } else { "good" },
        "icon": "calendar.day.timeline.leading",
        "levels": c::DETAIL_LEVELS.len(),
        "bookings": bookings.len(),
        "day": state["firstDay"].as_str().unwrap_or(""),
        "range": c::time_range_line(&bookings.first().cloned().unwrap_or(json!({})), true),
        "summary": c::summary(&bookings, 30, "month"),
    })
}

/// Live-view frame quality from AppuBot.
fn live_frames_view() -> Value {
    use crate::bdots_live_frames as f;

    let link = f::new_link(false);
    json!({
        "headline": format!("{} · {}px · {}", f::FRAME_TIERS.len(), f::tier_max_dim(2), f::is_auto("auto")),
        "tone": if f::is_skipped(f::SKIP_BACKLOG + 1) { "good" } else { "secondary" },
        "icon": "rectangle.on.rectangle.angled",
        "tiers": f::FRAME_TIERS.len(),
        "start": link["tier"],
        "skip": f::SKIP_BACKLOG,
        "slow": f::SLOW_BACKLOG,
        "line": f::link_line(&link),
        "summary": f::summary(&link),
    })
}

/// Connected app accounts from AppuBot.
fn app_accounts_view() -> Value {
    use crate::bdots_app_accounts as a;

    let accounts = json!([
        {"connectedAccountId":"a1","status":"ACTIVE","isDefault":true,"label":"Gmail"},
        {"connectedAccountId":"a2","status":"ACTIVE","label":"Gmail","alias":"work"}
    ]);
    let all = accounts.as_array().cloned().unwrap_or_default();
    let default_id =
        a::default_account(&all, None).map(|account| a::account_id(&account).to_owned()).unwrap_or_default();
    json!({
        "headline": format!("{} · {} · {}", a::working_count(Some(&all)), a::count_label(a::LABEL_KEYS.len()), default_id),
        "tone": if a::working_count(Some(&all)) > 0 { "good" } else { "secondary" },
        "icon": "person.crop.circle.badge.checkmark",
        "accounts": a::working_count(Some(&all)),
        "default": default_id,
        "text": a::accounts_text("Gmail", &all, None),
        "summary": a::summary(Some(&all), None),
    })
}

/// MCP bridge environment from AppuBot.
fn mcp_bridge_view() -> Value {
    use crate::bdots_mcp_bridge as b;

    let options = json!({
        "bridgePath": "/opt/appubot/bridge.mjs",
        "port": 4317,
        "token": "secret",
        "threadId": "t1",
        "botId": "b1",
        "botName": "Mochi",
        "computerUse": true,
        "apps": true
    });
    json!({
        "headline": format!("{} · {} · {}", b::ENV_KEYS.len(), b::gateway_url(4317), b::flag(true)),
        "tone": if b::is_valid_token("secret") { "good" } else { "secondary" },
        "icon": "point.3.connected.trianglepath.dotted",
        "keys": b::ENV_KEYS.len(),
        "port": options["port"].as_u64().unwrap_or(0),
        "apps": b::flag(b::offers_apps(&options)),
        "line": b::bridge_line(&options),
        "summary": b::summary(&options),
    })
}

/// PCM and WAV helpers from AppuBot.
fn pcm_audio_view() -> Value {
    use crate::bdots_pcm_audio as p;

    let header = p::wav_header(320, p::DEFAULT_RATE);
    json!({
        "headline": format!("{} · {} Hz · {} bit", header.len(), p::DEFAULT_RATE, p::BITS),
        "tone": if p::is_wav(&header) { "good" } else { "secondary" },
        "icon": "waveform",
        "header": header.len(),
        "rate": p::DEFAULT_RATE,
        "duration": p::duration_ms(16_000, p::DEFAULT_RATE),
        "downmix": p::downmix(&[100, 200, 300, 400], 2).len(),
        "summary": p::summary(320, p::DEFAULT_RATE, p::CHANNELS),
    })
}

/// OAuth loopback returns from AppuBot.
fn auth_return_view() -> Value {
    use crate::bdots_auth_return as a;

    let auth = "https://auth.example/authorize?redirect_uri=http%3A%2F%2Flocalhost%3A4317%2Fcallback&state=abc123";
    let expected = a::loopback_return(auth).unwrap_or(json!({}));
    let valid = a::check_return("http://localhost:4317/callback?code=xyz&state=abc123", &expected).is_none();
    json!({
        "headline": format!("{} · {} · {}", a::LOOPBACK_HOSTS.len(), expected["port"].as_u64().unwrap_or(0), expected["path"].as_str().unwrap_or("/")),
        "tone": if valid { "good" } else { "secondary" },
        "icon": "arrow.uturn.backward.circle",
        "port": expected["port"].as_u64().unwrap_or(0),
        "path": expected["path"].as_str().unwrap_or("/"),
        "hosts": a::DELIVER_HOSTS.len(),
        "state": expected["state"].as_str().unwrap_or(""),
        "summary": a::summary(&expected),
    })
}

/// Diff card from coucou.
fn diff_card_view() -> Value {
    use crate::bdots_diff_card as d;

    let diff = crate::bdots_diff::build_file_diff(
        "Edit",
        Some(&json!({"file_path":"host/src/main.rs","old_string":"old();","new_string":"println!();"})),
    );
    let (added, removed) = d::counts_pair(&diff);
    json!({
        "headline": format!("{} · +{} · -{}", d::card_title(&diff), added, removed),
        "tone": if d::has_lines(&diff) { "good" } else { "secondary" },
        "icon": "plus.forwardslash.minus",
        "file": d::card_title(&diff),
        "added": added,
        "removed": removed,
        "lines": d::line_count(&diff),
        "note": d::card_note(&diff).unwrap_or(""),
        "summary": d::summary(&diff),
    })
}

/// Cloud-computer cache from AppuBot.
fn cloud_cache_view() -> Value {
    use crate::bdots_cloud_cache as c;

    let keys = vec![c::cache_key(None), c::cache_key(Some("a")), c::cache_key(Some("b"))];
    let view = json!({
        "signedIn": true, "read": true, "accountStatus": "active", "ownState": "ready",
        "teams": [{"id":"a","state":"ready"},{"id":"b","state":"lost"}]
    });
    let pruned = c::pruned_keys(&view, &keys);
    json!({
        "headline": format!("{} · {} · {}", c::CACHE_DIR, keys.len(), pruned.len()),
        "tone": if pruned.is_empty() { "good" } else { "secondary" },
        "icon": "externaldrive.badge.icloud",
        "keys": keys.len(),
        "pruned": pruned.len(),
        "file": c::file_name(&c::cache_key(Some("a"))),
        "summary": c::summary(&view, &keys),
    })
}

/// Ogg/Opus framing from AppuBot.
fn ogg_view() -> Value {
    use crate::bdots_ogg as o;

    let head = o::opus_head(1, o::PRE_SKIP, o::SAMPLE_RATE);
    json!({
        "headline": format!("{} · {} · {}", o::PACKETS_PER_PAGE, o::PRE_SKIP, o::duration_ms(48_000)),
        "tone": if o::parse_opus_head(&head).is_some() { "good" } else { "secondary" },
        "icon": "waveform.path",
        "packets": o::trimmed_end(50, 960, u64::from(o::PRE_SKIP), None),
        "pages": o::page_count(50),
        "samples": o::total_samples(50, 960, u64::from(o::PRE_SKIP)),
        "ms": o::duration_ms(o::total_samples(50, 960, u64::from(o::PRE_SKIP))),
        "summary": o::summary(50, 960),
    })
}

/// Mail plan card from coucou.
fn mail_plan_view() -> Value {
    use crate::bdots_mail_plan as m;

    let phase = json!({"kind":"countdown","seconds":5});
    json!({
        "headline": format!("{} · {} · {}", m::PLAN_TITLE, m::NOTE_KINDS.len(), m::COUNTDOWN_SECONDS),
        "tone": if m::is_idle_phase("ready") { "good" } else { "secondary" },
        "icon": "envelope.badge",
        "phase": "countdown",
        "status": m::status_text(&phase, false, None),
        "run": m::run_label(3),
        "file": m::file_name("C:\\mail\\plan.pdf"),
        "summary": m::summary("countdown", 3, 2),
    })
}

/// Launch credit from AppuBot.
fn credit_view() -> Value {
    use crate::bdots_credit as c;

    let state = c::credit_state(true, Some("token"), Some("https://gateway"), None);
    json!({
        "headline": format!("{} · {} · {}", c::APPUBOT_AI_ID, state, c::PROMO_AGENT_NAME),
        "tone": if c::is_active(true, Some("token"), Some("https://gateway")) { "good" } else { "secondary" },
        "icon": "creditcard.fill",
        "state": state,
        "line": c::status_line(state, 25, 100),
        "models": c::ENV_KEYS.len(),
        "summary": c::summary(state, 25, 100),
    })
}

/// Anonymous analytics queue from AppuBot.
fn analytics_view() -> Value {
    use crate::bdots_analytics_queue as a;

    let queue = a::capture(&[], a::event("app_opened", a::base_properties("id", "1.0", "windows", "x64")));
    json!({
        "headline": format!("{} · {} · {}", queue.len(), a::FLUSH_AT, a::MAX_QUEUE),
        "tone": if a::should_flush(queue.len(), false) { "good" } else { "secondary" },
        "icon": "chart.bar.xaxis",
        "queued": queue.len(),
        "flush": a::FLUSH_AT,
        "line": a::event_line(&queue[0]),
        "summary": a::summary(queue.len(), false),
    })
}

/// Cloud file copies from AppuBot.
fn cloud_files_view() -> Value {
    use crate::bdots_cloud_files as c;

    let entries = json!([
        {"computer":"own","dir":"/r/own/a","size":1048576,"at":10},
        {"computer":"team-x","dir":"/r/team-x/b","size":2097152,"at":20}
    ]);
    let all = entries.as_array().cloned().unwrap_or_default();
    let total = c::total_bytes(&all);
    json!({
        "headline": format!("{} · {} · {}", all.len(), c::size_label(total), c::CLOUD_FILES_DIR),
        "tone": if c::over_budget(total, c::copy_bytes(None)) { "secondary" } else { "good" },
        "icon": "folder.badge.gearshape",
        "copies": all.len(),
        "size": c::size_label(total),
        "budget": c::size_label(c::copy_bytes(None)),
        "summary": c::summary(&all, c::copy_bytes(None)),
    })
}

/// Kept cloud pages from AppuBot.
fn cloud_pages_view() -> Value {
    use crate::bdots_cloud_pages as p;

    let hash = p::page_hash("<h1>Hello</h1>");
    json!({
        "headline": format!("{} · {} · {}", p::PAGE_FILE, hash, p::MAX_ID),
        "tone": if p::is_valid_id("page-1") { "good" } else { "secondary" },
        "icon": "doc.richtext",
        "pages": 1,
        "hash": hash,
        "sealed": p::is_sealed(&json!({"sealed":true})),
        "summary": p::summary(1, true, &hash),
    })
}

/// Apps directory from AppuBot.
fn apps_directory_view() -> Value {
    use crate::bdots_apps_directory as d;

    let toolkits = json!([
        {"slug":"gmail","name":"Gmail","categories":[{"id":"email"}],"authSchemes":["oauth2"],"managedSchemes":["oauth2"]},
        {"slug":"retired","name":"Retired","categories":[{"id":"email"}],"authSchemes":[]}
    ]);
    let unavailable = json!({"retired":"retired"});
    let all = toolkits.as_array().cloned().unwrap_or_default();
    let split = d::listed_split(&all, &unavailable);
    let listed = split["toolkits"].as_array().map_or(0, Vec::len);
    let unlisted = split["unlisted"].as_array().map_or(0, Vec::len);
    json!({
        "headline": format!("{} · {} · {}", d::HIDDEN_TOOLKITS.len(), listed, d::category_name("developer tools & devops")),
        "tone": if unlisted == 0 { "good" } else { "secondary" },
        "icon": "square.grid.3x3.fill",
        "listed": listed,
        "unlisted": unlisted,
        "reason": d::unavailable_reason("The app is retired").unwrap_or(""),
        "summary": d::summary(&all, &unavailable),
    })
}

/// Device login output from AppuBot.
fn device_login_view() -> Value {
    use crate::bdots_device_login as d;

    let output = d::read_login_output("open https://x/device code: ABCD-EFGHI\nexpires in 10 minutes", 1_000);
    json!({
        "headline": format!("{} · {} · {}", d::STATES.len(), d::LOGIN_TIMEOUT_MS / 60_000, d::URLS_POLL_MS),
        "tone": if d::can_finish("waiting", true) { "good" } else { "secondary" },
        "icon": "iphone.gen3.badge.key",
        "state": "waiting",
        "url": output["url"].as_str().unwrap_or(""),
        "code": output["code"].as_str().unwrap_or(""),
        "expires": output["expiresAt"].as_u64().unwrap_or(0),
        "summary": d::summary("waiting", true),
    })
}

/// Mochi head geometry from coucou.
fn mochi_geometry_view() -> Value {
    use crate::bdots_mochi_geometry as g;

    let head = g::make_head(58.0, 0.0, 0.0, 0.0, 0.0);
    let frames = g::eye_frames(&head);
    json!({
        "headline": format!("{} · {} · {:.2}", g::EXP, g::EYE_W, g::ring_r(0.5)),
        "tone": if frames.iter().all(|frame| frame["visible"].as_bool() == Some(true)) { "good" } else { "secondary" },
        "icon": "face.smiling",
        "eyes": frames.len(),
        "radius": head["R"],
        "points": g::body_outline(10.0, 8.0, 96).len(),
        "summary": g::summary(&head, 96),
    })
}

/// Cloud export from AppuBot.
fn cloud_export_view() -> Value {
    use crate::bdots_cloud_export as e;

    let name = e::export_name("2026-12-05");
    json!({
        "headline": format!("{} · {} · {}", name, e::EXPORT_PREFIX, e::STORE_UNDER),
        "tone": if e::is_export_name(&name) { "good" } else { "secondary" },
        "icon": "archivebox.fill",
        "entries": e::EXCLUDED_DATA_FILES.len(),
        "method": e::zip_method(1024),
        "crc": e::crc32(b"123456789", 0),
        "summary": e::summary(3, 1, 1_000_000),
    })
}

/// App updater from AppuBot.
fn app_update_view() -> Value {
    use crate::bdots_app_update as u;

    let idle = json!({"state":"idle"});
    let downloading = u::next_state(&idle, &json!({"type":"available","version":"2.45.1"}), 10);
    let progress = u::next_state(&downloading, &json!({"type":"progress","percent":42.7}), 10);
    json!({
        "headline": format!("{} · {} · {}", u::status_label("ready"), u::CHECK_EVERY_MS / 3_600_000, u::RESTART_CHECK_MS / 1000),
        "tone": if u::is_ready("ready") { "good" } else { "secondary" },
        "icon": "arrow.triangle.2.circlepath",
        "state": u::status_label(progress["state"].as_str().unwrap_or("")),
        "percent": progress["percent"].as_u64().unwrap_or(0),
        "version": progress["version"].as_str().unwrap_or(""),
        "summary": u::summary(&progress),
    })
}

/// Update restart and resume from AppuBot.
fn update_resume_view() -> Value {
    use crate::bdots_update_resume as u;

    let file = json!({"at": 1_000, "from": "1.0.0", "to": "1.1.0", "hidden": true, "threads": [{"threadId":"t1","queued":["a"]}]});
    json!({
        "headline": format!("{} · {} · {}", u::RESUME_PROMPT.len(), u::USER_QUIET_MS / 60_000, u::ACTIVITY_METHODS.len()),
        "tone": if u::relaunch_hidden(Some(&file), "1.1.0", 2_000) { "good" } else { "secondary" },
        "icon": "arrow.clockwise.circle",
        "verdict": u::resume_verdict(Some(&file), "1.1.0", 2_000),
        "queued": u::queued_count(&file),
        "threads": file["threads"].as_array().map_or(0, Vec::len),
        "summary": u::summary(Some(&file), "1.1.0", 2_000),
    })
}

/// Custom characters from AppuBot.
fn characters_view() -> Value {
    use crate::bdots_characters as c;

    let providers =
        [json!({"id":"codex","installed":true,"enabled":true,"authStatus":"ok","auth":{"state":"logged_in"}})];
    let agent = c::pick_agent(&providers, &[Some("claude-code")]);
    json!({
        "headline": format!("{} · {} · {}", c::CHARACTERS_MAX, c::PHOTO_MAX, c::GENERATE_TIMEOUT_MS / 1000),
        "tone": if c::can_start(&[], 1_000, 0) { "good" } else { "secondary" },
        "icon": "person.crop.circle",
        "count": 1,
        "room": c::CHARACTERS_MAX.saturating_sub(1),
        "agent": agent.unwrap_or_else(|| "none".to_owned()),
        "file": c::characters_file("data"),
        "summary": c::summary(1, &[0, 30_000], 60_000),
    })
}

/// Agent elicitation card from AppuBot.
fn agent_input_view() -> Value {
    use crate::bdots_agent_input as a;

    let ask = json!({
        "message": "Questions",
        "fields": [
            {"id":"q0","kind":"choice","title":"Pick a colour","options":[{"title":"Red","value":"r"},{"title":"Blue","value":"b"}]},
            {"id":"q0_custom","kind":"text","description":"Type another"}
        ]
    });
    let card = a::input_card(&ask);
    json!({
        "headline": format!("{} · {} · {}", card["kind"].as_str().unwrap_or("none"), a::FORM_MAX, a::CLIP_OPTION),
        "tone": if card["kind"].as_str() == Some("question") { "good" } else { "secondary" },
        "icon": "list.bullet.rectangle",
        "kind": card["kind"].as_str().unwrap_or("none"),
        "fields": ask["fields"].as_array().map_or(0, Vec::len),
        "options": card["options"].as_array().map_or(0, Vec::len),
        "summary": a::summary(&card),
    })
}

/// Cloud agent setup from AppuBot.
fn agent_setup_view() -> Value {
    use crate::bdots_agent_setup as s;

    let state = s::retrying(1, 1_000, 16_000, Some("boom"));
    let label = s::status_label(state["state"].as_str().unwrap_or(""));
    json!({
        "headline": format!("{} · {} · {}", s::SETUP_NAME, s::ATTEMPTS, s::LATER_MS / 60_000),
        "tone": if s::is_failed(state["state"].as_str().unwrap_or("")) { "secondary" } else { "good" },
        "icon": "wrench.and.screwdriver",
        "state": label,
        "attempt": state["attempt"].as_u64().unwrap_or(0),
        "progress": s::progress(state["attempt"].as_u64().unwrap_or(0)),
        "summary": s::summary(&state),
    })
}

/// Bot screens from AppuBot.
fn bot_screens_view() -> Value {
    use crate::bdots_bot_screens as s;

    let status = json!({"busy": false, "activeThreadId": "t1", "control": {"key": "k"}, "waits": ["w"]});
    let row = s::screen_row("bot1", s::STATE_ON, &status);
    let quiet = s::screen_row("bot2", s::STATE_ON, &json!({"busy": false}));
    json!({
        "headline": format!("{} · {} · {}", s::SLEEP_MS / 60_000, s::SWEEP_MS / 1_000, s::turn_mode(false)),
        "tone": if s::enabled(true) { "good" } else { "secondary" },
        "icon": "display",
        "screens": 2,
        "awake": 2,
        "watchers": s::watcher_count(&[1, 2]),
        "summary": s::summary(&[row, quiet]),
    })
}

/// Backup models from AppuBot.
fn backups_view() -> Value {
    use crate::bdots_backups as b;

    let own = json!({"providerId": "codex", "modelId": "gpt"});
    let backups =
        vec![json!({"providerId": "codex", "modelId": "gpt"}), json!({"providerId": "claude-code", "modelId": "opus"})];
    let all = b::candidates(&backups, &own);
    let picked = b::pick(&all, &[], &[]);
    let blocked = b::blocked(Some(&json!({"enabled": true, "auth": {"state": "logged_in"}})), false, None, None, 1_000);
    json!({
        "headline": format!("{} · {} · {}", b::reason_label(b::KIND_LIMIT), all.len(), b::strike_ms(b::KIND_DOWN) / 60_000),
        "tone": if picked.is_some() { "good" } else { "secondary" },
        "icon": "arrow.triangle.branch",
        "candidates": all.len(),
        "picked": picked.as_ref().and_then(|model| model["providerId"].as_str()).unwrap_or("").to_owned(),
        "blocked": blocked.is_some(),
        "summary": b::summary(backups.len(), 1, 5_000),
    })
}

/// Sealed backup file from AppuBot.
fn backup_file_view() -> Value {
    use crate::bdots_backup_file as b;

    let path = b::safe_relative("bots/a.txt").unwrap_or_default();
    json!({
        "headline": format!("APPUBAK1 · {} · {}", b::CHUNK / 1024, b::KDF_N),
        "tone": if b::kdf_supported(b::KDF_N, b::KDF_R, b::KDF_P) { "good" } else { "secondary" },
        "icon": "lock.doc",
        "frames": b::frame_count(2 * b::CHUNK + 1, b::CHUNK),
        "paths": b::PATH_MAX,
        "safe": path,
        "summary": b::summary(3, 2),
    })
}

/// Bot transfer bundle from AppuBot.
fn bot_bundle_view() -> Value {
    use crate::bdots_bot_bundle as b;

    let name = b::bundle_name("mochi");
    let ids = b::file_ids_in(r#"["/files/file_a","/files/file_b"]"#);
    json!({
        "headline": format!("{} · {} · {}", b::BUNDLE_SUFFIX, b::ENTRY_MAX / (1024 * 1024), b::SHARED_SKILL_MAX / (1024 * 1024)),
        "tone": if b::is_bundle(&name) { "good" } else { "secondary" },
        "icon": "shippingbox",
        "threads": 2,
        "files": ids.len(),
        "words": b::list_words(&["memory".to_owned(), "chats".to_owned()]),
        "summary": b::summary(1, 2, ids.len()),
    })
}

/// Telegram shared helpers from AppuBot.
fn telegram_shared_view() -> Value {
    use crate::bdots_telegram as t;

    let token = "123456:abcdefghijklmnopqrstuvwxyz012345";
    json!({
        "headline": format!("{} · {} · {}", t::FIRST_TELEGRAM, t::ABOUT_MAX, t::START_RETRY_DELAYS_MS[0] / 1_000),
        "tone": if t::token_ok(token) && t::should_listen(true, true, false) { "good" } else { "secondary" },
        "icon": "paperplane",
        "channels": 1,
        "allowed": t::allow_user(&[], "42").len(),
        "updates": t::WEBHOOK_UPDATES.len(),
        "summary": t::summary(1, 1, 1),
    })
}

/// Agent cursor from AppuBot.
fn agent_cursor_view() -> Value {
    use crate::bdots_agent_cursor as c;

    let support = c::cursor_support("darwin", None, None, false, false, None);
    let reaction = c::reaction("scroll", Some("{\"direction\":\"up\"}"));
    json!({
        "headline": format!("{} · {} · {}", c::AGENT_CURSOR_TITLE, c::THINK_MS / 1_000, c::QUICK_GLIDE_MS),
        "tone": if support.is_ok() { "good" } else { "secondary" },
        "icon": "cursorarrow.motionlines",
        "support": if support.is_ok() { "yes" } else { "no" },
        "glide": c::glide_time(false, true, 300.0, 400.0),
        "reaction": reaction.unwrap_or_default(),
        "summary": c::summary(1, false, true),
    })
}

/// ACP registry from AppuBot.
fn acp_registry_view() -> Value {
    use crate::bdots_acp_registry as r;

    let distribution = json!({
        "binary": {"darwin-aarch64": {"archive": "https://x/a.tar.gz", "cmd": "bin/agent"}},
        "npx": {"package": "@scope/agent@1.2.3"}
    });
    let how = r::choose_install(&distribution, "darwin-aarch64");
    json!({
        "headline": format!("{} · {} · {}", r::REGISTRY_URL, r::FRESH_MS / 3_600_000, r::ID_MAX),
        "tone": if how.is_some() { "good" } else { "secondary" },
        "icon": "square.grid.2x2",
        "kind": how.as_ref().and_then(|how| how["kind"].as_str()).unwrap_or("none"),
        "agents": 2,
        "builtins": r::BUILTINS.len(),
        "packagename": r::package_name("@scope/agent@1.2.3"),
        "summary": r::summary(2, 1),
    })
}

/// Skills from AppuBot.
fn skills_view() -> Value {
    use crate::bdots_skills as s;

    let slug = s::skill_slug("PDF Tools").unwrap_or_default();
    let raw = "---\nname: pdf-tools\ndescription: \"Fill PDF forms\"\n---\n\nBody here\n";
    let parsed = s::parse_skill_md(raw);
    json!({
        "headline": format!("{} · {} · {}", s::SKILLS_DIR, slug, s::SLUG_MAX),
        "tone": if parsed.name.is_some() { "good" } else { "secondary" },
        "icon": "book.closed",
        "skills": 1,
        "taught": 0,
        "slug": slug,
        "summary": s::summary(1, 0, &s::skill_slug("PDF Tools").unwrap_or_default()),
    })
}

/// File attachments from AppuBot.
fn files_view() -> Value {
    use crate::bdots_files as f;

    let name = f::safe_name("What?.mp3");
    json!({
        "headline": format!("{} · {} · {}", name, f::NAME_MAX, f::DELIVER_MAX / (1024 * 1024 * 1024)),
        "tone": if f::name_is_safe(&name) { "good" } else { "secondary" },
        "icon": "paperclip",
        "files": 1,
        "pages": 0,
        "name": name,
        "summary": f::summary(1, 0, &f::safe_name("What?.mp3")),
    })
}

/// Plan limits from AppuBot.
fn plan_limits_view() -> Value {
    use crate::bdots_plan_limits as l;

    let rows = vec![l::window_row("session", 42, Some(9_000)), l::window_row("week", 0, None)];
    let antigravity = l::antigravity_ok(Some("1.4.1"));
    json!({
        "headline": format!("{} · {} · {}", l::AGENTS.len(), l::STALE_MS / 60_000, l::POLL_MS / 60_000),
        "tone": if antigravity.as_ref().is_some_and(|check| check.is_ok()) { "good" } else { "secondary" },
        "icon": "gauge.with.dots.needle.50percent",
        "windows": rows.len(),
        "agents": l::AGENTS.len(),
        "state": l::read_reason(1_000_000, None, None, None, "none", false, false).unwrap_or("idle"),
        "summary": l::summary(rows.len(), l::AGENTS.len(), false),
    })
}

/// Login scopes from AppuBot.
fn login_scopes_view() -> Value {
    use crate::bdots_logins as l;

    let scope = l::scope_of_bot(Some(l::MODE_OWN), Some("m1"));
    let line = l::bot_logins_line(Some(l::MODE_OWN), Some("ada@acme.com"), Some("m1"));
    json!({
        "headline": format!("{} · {} · {}", l::MODE_OWN, l::MEMBER_PREFIX, l::MEMBERS_DIR),
        "tone": if l::own(Some(l::MODE_OWN)) { "good" } else { "secondary" },
        "icon": "person.badge.key",
        "members": 1,
        "mode": l::MODE_OWN,
        "line": line.unwrap_or_default(),
        "scope": scope,
        "summary": l::summary(1, Some(l::MODE_OWN), "member:m1"),
    })
}

/// OS notices from AppuBot.
fn os_notices_view() -> Value {
    use crate::bdots_os_notices as n;

    let payload =
        n::notice_payload("ntf_1", "Ada finished", "All done", Some("th1"), None, "success", Some("finished"), 10);
    json!({
        "headline": format!("{} · {} · {}", n::BUNDLE_ID, n::AT_COMPUTER_MS / 1_000, n::CLOUD_NOTICES_KEPT),
        "tone": if payload["level"].as_str() == Some("success") { "good" } else { "secondary" },
        "icon": "bell.badge",
        "access": n::access_label("granted"),
        "channel": n::notice_channel(false, true, true, false),
        "seq": n::next_seq(3),
        "summary": n::summary("granted", 4, 4),
    })
}

/// Phone push from AppuBot.
fn phone_push_view() -> Value {
    use crate::bdots_phone_push as p;

    let notice = json!({"nid": "ntf_1", "kind": "finished", "botName": "Mochi", "title": "Report", "text": "Ready"});
    let message = p::push_message("tok", "ios", "dev1", &notice, true, Some("th1"));
    json!({
        "headline": format!("{} · {} · {}", p::RETRY_MS.len(), p::QUEUE_MAX, p::TITLE_MAX),
        "tone": if p::should_push(true, true, false, &["finished".to_owned()], "finished") { "good" } else { "secondary" },
        "icon": "iphone.radiowaves.left.and.right",
        "devices": 1,
        "queue": 0,
        "collapse": message["collapse"].as_str().unwrap_or(""),
        "summary": p::summary(1, 0, false),
    })
}

/// Usage logs from AppuBot.
fn usage_logs_view() -> Value {
    use crate::bdots_usage_logs as u;

    let rows = vec![u::model_row("claude-opus-4-5", 1_500, 0.1234), u::model_row("gpt-5.1", 2_000, 0.05)];
    let tokens: u64 = rows.iter().map(|row| row["tokens"].as_u64().unwrap_or(0)).sum();
    let cost: f64 = rows.iter().map(|row| row["costUsd"].as_f64().unwrap_or(0.0)).sum();
    json!({
        "headline": format!("{} · {} · {}", u::PRICES_AS_OF, rows.len(), u::bucket_count("7d")),
        "tone": if u::price_of("claude-opus-4-5").is_some() { "good" } else { "secondary" },
        "icon": "chart.bar.doc.horizontal",
        "models": rows.len(),
        "tokens": tokens,
        "cost": (cost * 100.0).round() / 100.0,
        "summary": u::summary(rows.len(), tokens, cost),
    })
}

/// Usage databases from AppuBot.
fn usage_db_view() -> Value {
    use crate::bdots_usage_db as d;

    let databases = d::order_databases(&["opencode-beta.db".to_owned(), "opencode.db".to_owned()]);
    json!({
        "headline": format!("{} · {} · {}", d::OPENCODE_DB, d::PAGE, d::BUSY_MS),
        "tone": if databases.first().is_some_and(|name| name == d::OPENCODE_DB) { "good" } else { "secondary" },
        "icon": "cylinder.split.1x2",
        "rows": 3,
        "databases": databases.len(),
        "skipped": 0,
        "database": databases.first().cloned().unwrap_or_default(),
        "summary": d::summary(3, databases.len(), 0),
    })
}

/// Usage sources from AppuBot.
fn usage_sources_view() -> Value {
    use crate::bdots_usage_sources as s;

    let dir = s::source_dir("claude-code", "/home/a", None, None, None, None).unwrap_or_default();
    let row = s::source_row("claude-code", "Claude Code", "claude", &dir);
    json!({
        "headline": format!("{} · {} · {}", s::LOG_KINDS.len(), s::DB_KINDS.len(), s::CHUNK / 1024),
        "tone": if s::is_log("claude") && s::is_db("opencode") { "good" } else { "secondary" },
        "icon": "folder.badge.gearshape",
        "sources": 1,
        "logs": s::LOG_KINDS.len(),
        "databases": s::DB_KINDS.len(),
        "dir": row["dir"],
        "summary": s::summary(1, s::LOG_KINDS.len(), s::DB_KINDS.len()),
    })
}

/// Chat goals from AppuBot.
fn chat_goals_view() -> Value {
    use crate::bdots_chat_goals as g;

    let goal = g::new_goal("Ship the release notes", 10, 1_000, Some(2));
    let row = g::goal_row(&goal);
    json!({
        "headline": format!("{} · {} · {}", row["label"].as_str().unwrap_or(""), row["percent"], g::GOAL_GAP_MS),
        "tone": if g::is_running(row["status"].as_str().unwrap_or("")) { "good" } else { "secondary" },
        "icon": "target",
        "goals": 1,
        "active": 1,
        "percent": row["percent"],
        "status": row["status"],
        "summary": g::summary(1, 1, 5_000),
    })
}

/// Bot hand-offs from AppuBot.
fn handoffs_view() -> Value {
    use crate::bdots_handoffs as h;

    let bots = vec![("b1".to_owned(), "Ledger".to_owned()), ("b0".to_owned(), "Mochi".to_owned())];
    let step = h::next_step("@Ledger check this invoice", "user", "b0", &bots, 0, false);
    let row = h::handoff_row("Mochi", "Ledger", 1, false);
    json!({
        "headline": format!("{} · {} · {}", row["label"].as_str().unwrap_or(""), h::HOPS_MAX, h::HANDOFF_RECENT),
        "tone": if step["paused"].as_bool() == Some(false) { "good" } else { "secondary" },
        "icon": "arrow.left.arrow.right",
        "hops": 1,
        "bots": bots.len(),
        "paused": step["paused"],
        "summary": h::summary(1, bots.len(), false),
    })
}

/// Morning digest from AppuBot.
fn today_digest_view() -> Value {
    use crate::bdots_today_digest as d;

    let day = d::day_key(2026, 12, 6);
    let payload = d::digest_payload(&day, 1, 2, 50);
    json!({
        "headline": format!("{} · {} · {}", payload["title"].as_str().unwrap_or(""), d::DIGEST_HOUR, day),
        "tone": if d::should_send(true, d::DIGEST_HOUR, None, &day, 1, 2) { "good" } else { "secondary" },
        "icon": "sun.horizon",
        "needs": 1,
        "done": 2,
        "day": day,
        "summary": d::summary(1, 2, &d::day_key(2026, 12, 6)),
    })
}

/// Bot documents from AppuBot.
fn documents_view() -> Value {
    use crate::bdots_documents as d;

    let name = d::document_name(None, "Q4 Report", "pdf");
    let rows = vec![d::format_row("pdf", 1), d::format_row("xlsx", 1)];
    json!({
        "headline": format!("{} · {} · {}", name, d::FORMATS.len(), d::IMAGE_MAX / (1024 * 1024)),
        "tone": if d::format_ok("pdf") && d::format_ok("xlsx") { "good" } else { "secondary" },
        "icon": "doc.richtext",
        "made": rows.len(),
        "images": 0,
        "name": name,
        "summary": d::summary(rows.len(), 0, 0),
    })
}

/// Work notes from AppuBot.
fn work_notes_view() -> Value {
    use crate::bdots_work_notes as n;

    let state = n::new_state();
    let taken = n::take_note(&state, "Reading the invoice now");
    json!({
        "headline": format!("{} · {} · {}", n::NOTE_MAX_CHARS, n::TURN_MAX, taken["state"]["sent"]),
        "tone": if taken["ok"].as_bool() == Some(true) { "good" } else { "secondary" },
        "icon": "text.bubble",
        "sent": taken["state"]["sent"].as_u64().unwrap_or(0),
        "left": n::remaining(&taken["state"]),
        "note": n::note_key("Reading the invoice now"),
        "summary": n::summary(taken["state"]["sent"].as_u64().unwrap_or(0), false),
    })
}

/// Document sheets and previews from AppuBot.
fn doc_sheets_view() -> Value {
    use crate::bdots_doc_sheets as d;

    let row = d::sheet_row("Costs", 5, 400);
    json!({
        "headline": format!("{} · {} · {}", d::page_width(true), d::PREVIEW_ROWS, d::column_letters(26)),
        "tone": if d::is_safe_link("https://x") { "good" } else { "secondary" },
        "icon": "tablecells",
        "sheets": 1,
        "rows": row["rows"].as_u64().unwrap_or(0),
        "name": row["name"],
        "summary": d::summary(1, 400, true),
    })
}

/// Side threads from AppuBot.
fn side_threads_view() -> Value {
    use crate::bdots_side_threads as s;

    let threads = [
        json!({"id": "chat", "title": "Main chat"}),
        json!({"id": "a", "title": "Research", "task": {"parentId": "chat", "state": "working"}}),
        json!({"id": "b", "title": "Draft", "task": {"parentId": "a", "state": "waiting"}}),
    ];
    let row = s::thread_row(&threads[1], &threads);
    json!({
        "headline": format!("{} · {} · {}", row["state"].as_str().unwrap_or(""), s::STATE_ORDER.len(), s::STEP_GAP_MS),
        "tone": if s::is_live(row["state"].as_str().unwrap_or("")) { "good" } else { "secondary" },
        "icon": "arrow.triangle.branch",
        "threads": 2,
        "live": s::live_under(&threads, "chat"),
        "rollUp": row["rollUp"],
        "summary": s::summary(2, s::live_under(&threads, "chat"), 2),
    })
}

/// Slide layout from AppuBot.
fn slide_layout_view() -> Value {
    use crate::bdots_slide_layout as s;

    let slide = s::layout(Some("Quarterly"), &[json!({"kind": "paragraph", "runs": [{"text": "Short body"}]})], None);
    let row = s::slide_row(0, &slide);
    json!({
        "headline": format!("{} · {:.2} · {}", row["kind"].as_str().unwrap_or(""), s::aspect(), s::SLIDE_W),
        "tone": if slide["kind"].as_str() == Some("title") { "good" } else { "secondary" },
        "icon": "rectangle.on.rectangle",
        "slides": 1,
        "visuals": row["visuals"].as_u64().unwrap_or(0),
        "kind": row["kind"],
        "summary": s::summary(1, 1, 0),
    })
}

/// Document blocks from AppuBot.
fn doc_blocks_view() -> Value {
    use crate::bdots_doc_blocks as d;

    let blocks = vec![
        json!({"kind": "heading", "level": 1, "runs": [{"text": "Quarterly"}]}),
        json!({"kind": "paragraph", "runs": [{"text": "Body"}]}),
    ];
    let fix = d::fix_windows_image("![a](C:\\Pics\\logo.png)");
    json!({
        "headline": format!("{} · {} · {}", d::KINDS.len(), d::HEADING_MAX, d::CHART_LANG),
        "tone": if d::kind_ok("heading") { "good" } else { "secondary" },
        "icon": "doc.plaintext",
        "blocks": blocks.len(),
        "charts": d::chart_count(&blocks),
        "images": d::image_sources(&blocks).len(),
        "fixed": fix,
        "summary": d::summary(blocks.len(), 0, 0),
    })
}

/// Voice text from AppuBot.
fn voice_text_view() -> Value {
    use crate::bdots_voice_text as v;

    let spoken = v::spell_numbers("Call at 3:30 pm, it costs $45 and 12% more");
    json!({
        "headline": format!("{} · {} · {}", v::LETTERS_MAX, v::SCALES.len(), v::CURRENCY.len()),
        "tone": if !v::has_digits(&spoken) { "good" } else { "secondary" },
        "icon": "waveform",
        "words": v::word_count(&spoken),
        "seconds": v::seconds(&spoken),
        "spoken": v::voice_row("Call at 3:30 pm", &spoken)["spoken"],
        "summary": v::summary(v::word_count(&spoken), 0, v::seconds(&spoken)),
    })
}

/// Message search from AppuBot.
fn message_search_view() -> Value {
    use crate::bdots_message_search as s;

    let query = s::fts_query("pay the invoice");
    let parsed = s::parse_snippet(&format!("before {}invoice{} after", s::MARK_ON, s::MARK_OFF));
    json!({
        "headline": format!("{} · {} · {}", query.clone().unwrap_or_default(), s::WORDS_MAX, s::DEFAULT_LIMIT),
        "tone": if query.is_some() { "good" } else { "secondary" },
        "icon": "magnifyingglass",
        "hits": 1,
        "words": query.as_deref().map(|q| q.matches('*').count()).unwrap_or(0),
        "snippet": parsed["snippet"],
        "summary": s::summary(1, 3, false),
    })
}

/// Agent profiles from AppuBot.
fn agent_profiles_view() -> Value {
    use crate::bdots_provider_profiles as p;

    let rows = vec![
        p::profile_row("claude-code", "work", "/home/ada/.claude-work", "folder"),
        p::profile_row("codex", "work", "/home/ada/.claude-work", "folder"),
    ];
    let kept = p::dedupe(&rows);
    json!({
        "headline": format!("{} · {} · {}", p::VARS.len(), p::SHELL_FILES.len(), p::SLUG_MAX),
        "tone": if !kept.is_empty() { "good" } else { "secondary" },
        "icon": "person.2.badge.gearshape",
        "profiles": kept.len(),
        "claude": 1,
        "codex": 0,
        "slug": p::profile_slug("Work account"),
        "summary": p::summary(kept.len(), 1, 0),
    })
}

/// Teach mode from AppuBot.
fn teach_view() -> Value {
    use crate::bdots_teach as t;

    let events = vec![
        json!({"kind": "click", "x": 10.0, "y": 20.0, "count": 1, "ax": {"title": "Send", "role": "button"}}),
        json!({"kind": "typed", "text": "hello"}),
        json!({"kind": "key", "key": "s", "modifiers": ["cmd"]}),
    ];
    let steps = t::steps_of(&events);
    json!({
        "headline": format!("{} · {} · {}", steps.len(), t::MAX_EVENTS, t::MAX_SHOTS),
        "tone": if !steps.is_empty() { "good" } else { "secondary" },
        "icon": "hand.point.up.left",
        "steps": steps.len(),
        "shots": t::shots_of(&events, t::MAX_SHOTS).len(),
        "place": t::taught_on(false, false, "Mac"),
        "summary": t::summary(steps.len(), 0, events.len()),
    })
}

/// The free day from AppuBot.
fn free_day_view() -> Value {
    use crate::bdots_promo as p;

    let stored = json!({"open": true, "model": "opus", "endsAt": 5_000_000});
    let row = p::promo_row(&stored, 1_000);
    json!({
        "headline": format!("{} · {} · {}", row["label"].as_str().unwrap_or(""), p::CHECK_OPEN_MS / 60_000, p::REFRESH_MS / 60_000),
        "tone": if p::state_of(&stored, 1_000) == "offer" { "good" } else { "secondary" },
        "icon": "gift",
        "state": row["state"],
        "bots": p::gift_bots(&[json!({"providerId": "appubot-ai"})], "appubot-ai"),
        "left": p::end_timer_ms(stored["endsAt"].as_u64(), 1_000).map(|ms| ms / 60_000).unwrap_or(0),
        "summary": p::summary("offer", 0, 66),
    })
}

/// Tailscale from AppuBot.
fn tailnet_view() -> Value {
    use crate::bdots_tailscale as t;

    let raw = json!({"BackendState": "Running", "Self": {"TailscaleIPs": ["100.1.1.1"], "DNSName": "mac.ts.net."}});
    let status = t::status_of(&raw, true);
    let hosts = t::host_candidates(&status, &["192.168.1.20".to_owned()]);
    json!({
        "headline": format!("{} · {} · {}", t::status_label(&status), hosts.len(), t::CACHE_MS / 1_000),
        "tone": if status["running"].as_bool() == Some(true) { "good" } else { "secondary" },
        "icon": "network",
        "hosts": hosts.len(),
        "tailnet": hosts.iter().filter(|(_, kind)| *kind != "lan").count(),
        "lan": hosts.iter().filter(|(_, kind)| *kind == "lan").count(),
        "dns": status["dnsName"].as_str().unwrap_or(""),
        "summary": t::summary(hosts.len(), 1, 1),
    })
}

/// Power (keeping the Mac awake) from AppuBot.
fn power_lid_view() -> Value {
    use crate::bdots_power as p;

    let row = p::lid_row("on", Some(64));
    let status = p::status(true, "on", true, Some(64), true, None);
    json!({
        "headline": format!("{} · {} · {}", row["label"].as_str().unwrap_or(""), p::LOW_BATTERY_PCT, p::RESUME_BATTERY_PCT),
        "tone": if p::wants_lid(true, true) && status["lidRule"].as_bool() == Some(true) { "good" } else { "secondary" },
        "icon": "bolt.fill",
        "state": row["state"],
        "battery": status["batteryPct"],
        "rule": status["lidRule"],
        "summary": p::summary("on", Some(64), true),
    })
}

/// Input recorder from AppuBot.
fn input_recorder_view() -> Value {
    use crate::bdots_input_recorder as r;

    let previous = json!({"button": 1, "x": 10.0, "y": 20.0, "ts": 1_000, "count": 1});
    let count = r::next_click_count(Some(&previous), 1, 10.0, 20.0, 1_400);
    json!({
        "headline": format!("{} · {} · {}", count, r::TYPED_PAUSE_MS, r::DRAG_MIN),
        "tone": if r::linux_session_problem(Some("x11"), false, Some(":0")).is_none() { "good" } else { "secondary" },
        "icon": "cursorarrow.click",
        "steps": 2,
        "typed": r::char_for(0x001e, true, false).unwrap_or_default(),
        "count": count,
        "summary": r::summary(2, 1, 0),
    })
}

/// Remote MCP connectors from AppuBot.
fn mcp_remote_view() -> Value {
    use crate::bdots_mcp_remote as r;

    let page = json!({"tools": [{"name": "search", "description": "Find things", "inputSchema": {"type": "object"}}], "nextCursor": "page-2"});
    let tools = r::tools_of(&page);
    let row = r::server_row("https://api.example.com/mcp", tools.len(), true);
    json!({
        "headline": format!("{} · {} · {}", r::PROTOCOL_VERSION, r::CALL_TIMEOUT_MS, r::TOOL_TIMEOUT_MS),
        "tone": if r::safe_url("https://api.example.com/mcp", false).is_ok() { "good" } else { "secondary" },
        "icon": "point.3.connected.trianglepath.dotted",
        "servers": 1,
        "tools": tools.len(),
        "signedIn": 1,
        "secure": row["https"],
        "summary": r::summary(1, tools.len(), 1),
    })
}

/// Composio connectors from AppuBot.
fn composio_view() -> Value {
    use crate::bdots_composio as c;

    let params = c::authorize_query("client-1", "codync://auth", "chal", "state-1");
    let url = c::authorize_url(&params);
    let result = c::tool_result(&json!({"content": [{"type": "text", "text": "ok"}]}));
    let tokens = c::tokens_of(&json!({"access_token": "token"}), 1_000).ok().unwrap_or(Value::Null);
    json!({
        "headline": format!("{} · {} · {}", c::SCOPES, c::TOOL_TIMEOUT_MS, url.len()),
        "tone": if c::is_verifier(&"a".repeat(c::verifier_len())) { "good" } else { "secondary" },
        "icon": "app.connected.to.app.below.fill",
        "signedIn": tokens["accessToken"].as_str().is_some(),
        "tools": 1,
        "text": result["text"],
        "failed": result["isError"],
        "expiresAt": tokens["expiresAt"].clone(),
        "summary": c::summary(tokens["accessToken"].as_str().is_some(), 1, 0),
    })
}

/// Computer-use rules from AppuBot.
fn computer_rules_view() -> Value {
    use crate::bdots_computer_rules as c;

    let click = json!({"type": "click", "x": 10.0, "y": 20.0, "app": "Safari"});
    let secret = json!({"type": "type", "secret": true, "text": "hunter2"});
    let apps = vec![
        json!({"name": "Safari", "running": true, "bundle_id": "com.apple.Safari"}),
        json!({"name": "Notes", "running": false}),
    ];
    let found = c::find_running_app(&apps, "safari", "darwin").unwrap_or(Value::Null);
    let browsers = c::BROWSERS.iter().filter(|name| c::is_browser_app(name, "darwin")).count();
    json!({
        "headline": format!("{} · {} · {}", c::AGENT_DIM, c::WAIT_FOR_MAX_MS, c::SETTLE.len()),
        "tone": if c::is_pressable("darwin", "AXButton") { "good" } else { "secondary" },
        "icon": "hand.point.up.left",
        "actions": c::NEEDS_WINDOW.len(),
        "browsers": browsers,
        "app": found["name"].clone(),
        "masked": c::masked(&secret)["text"],
        "line": c::summarize_action(&click),
        "wait": c::wait_ms(None),
        "summary": c::summary(c::NEEDS_WINDOW.len(), browsers, c::wait_ms(None)),
    })
}

/// Storage use from AppuBot.
fn storage_view() -> Value {
    use crate::bdots_storage as s;

    let now = 12 * s::DAY_MS;
    let records =
        vec![json!({"id": "f1", "createdAt": 11 * s::DAY_MS}), json!({"id": "f2", "createdAt": 2 * s::DAY_MS})];
    let stale = s::stale_ids(&records, 7, now);
    let kept = s::kept_records(&records, &stale);
    let freed = 4 * 1_000_000;
    let files = s::space_row("files", "/data/files", freed, kept.len() as u64, 8 * 1_000_000);
    let logs = s::space_row("logs", "/data/logs", 4 * 1_000_000, 3, 8 * 1_000_000);
    json!({
        "headline": format!("{} · {}", files["size"], logs["size"]),
        "tone": if stale.is_empty() { "good" } else { "attention" },
        "icon": "internaldrive",
        "spaces": 4,
        "stale": stale.len(),
        "kept": kept.len(),
        "freed": s::human_bytes(freed),
        "share": files["share"],
        "sweep": s::sweep_line(freed, 3),
        "cleaned": s::cleaned_line(Some(now - 3_600_000), now),
        "summary": s::summary(kept.len() as u64, freed, Some(now - 3_600_000), now),
    })
}

/// Group rooms from AppuBot.
fn groups_view() -> Value {
    use crate::bdots_groups as g;

    let members = vec![
        json!({"id": "b1", "name": "Ada", "chief": true}),
        json!({"id": "b2", "name": "Bo", "chief": false}),
        json!({"id": "b3", "name": "Lead Scout", "chief": false}),
    ];
    let lead = g::group_lead(&members, None);
    let text = "@Bo take the logs, @everyone else stands by";
    let named = g::mentioned(&members, text);
    let answering = g::recipients("user", None, &named, &members, lead.as_ref());
    let tile = g::tile_layout(members.len(), 100.0);
    let reply = g::reply_text(&[json!({"type": "text", "text": "On it."})], None);
    json!({
        "headline": format!("{} · {} · {}", members.len(), g::HOPS_MAX, g::strip_no_reply("On it.\nNO_REPLY")),
        "tone": if g::is_paused(g::HOPS_MAX) { "attention" } else { "good" },
        "icon": "person.3",
        "members": members.len(),
        "mentions": named.len(),
        "answering": answering.len(),
        "lead": lead.clone().map(|lead| lead["name"].clone()).unwrap_or_default(),
        "paused": g::is_paused(2),
        "tile": tile["avatar"].clone(),
        "preview": g::preview("bot", Some("Ada"), "On  it."),
        "reply": reply,
        "summary": g::summary(members.len(), named.len(), 2),
    })
}

/// The window in front, from AppuBot's teach-mode reader.
fn foreground_view() -> Value {
    use crate::bdots_foreground as f;

    let xprop = "WM_CLASS(STRING) = \"navigator\", \"firefox\"\n\
                 _NET_WM_NAME(UTF8_STRING) = \"Docs\"\n\
                 _NET_WM_PID(CARDINAL) = 4321\n";
    let info = f::parse_xprop_window(xprop);
    let active = f::parse_active_window_id("_NET_ACTIVE_WINDOW: window id # 0x3a00007");
    let answer = f::parse_ps_line("42\t4321\tZmlyZWZveA==\tRG9jcw==").unwrap_or(Value::Null);
    let own = f::is_own_window(&info, Some(4321));
    json!({
        "headline": format!("{} · {}", f::describe(&info, None), active.unwrap_or_default()),
        "tone": if own { "secondary" } else { "good" },
        "icon": "macwindow.on.rectangle",
        "app": info["app"],
        "title": info["title"],
        "own": own,
        "answer": answer["id"],
        "apps": f::summary("linux", 1, own).len(),
        "line": f::describe(&info, None),
        "summary": f::summary("linux", 1, own),
    })
}

/// Agent CLI updates from AppuBot.
fn provider_updates_view() -> Value {
    use crate::bdots_provider_updates as u;

    let bin = "/opt/homebrew/bin/claude";
    let kind = u::install_kind(bin, &[]);
    let command = u::update_command("claude", kind, bin).unwrap_or(Value::Null);
    let source = u::latest_source("claude", kind).unwrap_or(Value::Null);
    let latest = "2.0.15";
    let current = "2.0.14";
    let available = u::is_newer(Some(latest), Some(current));
    let agents = u::CLI_UPDATES.len();
    json!({
        "headline": format!("{} · {} · {}", u::check_line(available, Some(current), Some(latest)), kind, u::CLI_UPDATES.len()),
        "tone": if available { "attention" } else { "good" },
        "icon": "arrow.triangle.2.circlepath",
        "agents": agents,
        "available": usize::from(available),
        "current": current,
        "latest": latest,
        "kind": kind,
        "via": command["label"],
        "source": source["url"],
        "line": u::check_line(available, Some(current), Some(latest)),
        "summary": u::summary(agents, usize::from(available), command["label"].as_str().unwrap_or("")),
    })
}

/// Apps on their own servers, from AppuBot.
fn direct_apps_view() -> Value {
    use crate::bdots_direct_apps as d;

    let slugs: Vec<String> = d::DIRECT_APPS.iter().map(|(id, _, _, _)| d::direct_slug(id)).collect();
    let tools: Vec<(String, String, String)> = vec![
        ("paypal_direct".to_owned(), "create_invoice".to_owned(), "makes an invoice for a customer".to_owned()),
        ("paypal_direct".to_owned(), "list_orders".to_owned(), "orders and their state".to_owned()),
        ("wordpress_direct".to_owned(), "create_post".to_owned(), "writes a post".to_owned()),
    ];
    let words = d::task_words("create an invoice for Acme");
    let ranked = d::rank_tools(&tools, &words, &d::task_words("PayPal"), d::SEARCH_TOOLS);
    let best = ranked
        .first()
        .map(|index| d::described(&tools[*index].0, &tools[*index].1, &tools[*index].2))
        .unwrap_or(Value::Null);
    let open = d::DIRECT_APPS.iter().filter(|(id, _, _, _)| d::OPEN_APPS.contains(id)).count();
    let paypal = d::app_row("paypal", "PayPal", "https://mcp.paypal.com/mcp", "paypal");
    json!({
        "headline": format!("{} · {} · {}", d::DIRECT_APPS.len(), open, d::SEARCH_TOOLS),
        "tone": if d::is_usable(true, false, false, 0, None) { "good" } else { "secondary" },
        "icon": "square.stack.3d.up",
        "apps": d::DIRECT_APPS.len(),
        "open": open,
        "tools": tools.len(),
        "ranked": ranked.len(),
        "best": best["tool_slug"],
        "owned": d::app_of_tool("PAYPAL_DIRECT__create_invoice", &slugs).unwrap_or(""),
        "slug": paypal["slug"],
        "summary": d::summary(d::DIRECT_APPS.len(), open, tools.len()),
    })
}

/// Pairing grants from AppuBot.
fn pair_grants_view() -> Value {
    use crate::bdots_pair_grants as g;

    let now = 1_000_000;
    let rows = vec![("abcdefgh".to_owned(), now + 300_000), ("ijklmnop".to_owned(), now + 7_200_000)];
    let refused = g::refusal(&rows, "abcdefgh", now + 400_000, now);
    let fresh = g::take(&rows, "qrstuvwx", now + 600_000, now);
    let kept = fresh.as_ref().map_or(0, Vec::len);
    json!({
        "headline": format!("{} · {} · {}", kept, g::GRANTS_FILE, g::time_left(rows[0].1, now)),
        "tone": if refused.is_some() { "attention" } else { "good" },
        "icon": "checkmark.shield",
        "kept": kept,
        "cap": g::GRANTS_SEEN_MAX,
        "full": g::fullness(&rows, now),
        "left": g::time_left(rows[0].1, now),
        "refused": refused.is_some(),
        "soonest": g::soonest(&rows, now).map(|(nonce, _)| nonce).unwrap_or_default(),
        "summary": g::summary(kept, usize::from(refused.is_some()), &rows, now),
    })
}

/// The bots reached from outside the app, from AppuBot.
fn outside_api_view() -> Value {
    use crate::bdots_outside_api as a;

    let key = a::new_bot_key(&[7_u8; a::KEY_BYTES]);
    let hint = a::key_hint(&key);
    let keys = vec![json!({"botId": "b1", "hint": hint, "createdAt": 1_000, "lastUsedAt": 301_000})];
    let rows = a::key_rows(&keys, &["b1".to_owned()]);
    let access = a::mcp_access(4317, &a::new_mcp_key(&[3_u8; a::KEY_BYTES]));
    let on = a::mcp_on(Some(&access));
    let refusal = a::route_refusal("public", true);
    json!({
        "headline": format!("{} · {} · {}", rows.len(), a::api_url(4317), a::ROUTES.len()),
        "tone": if refusal.is_some() { "good" } else { "secondary" },
        "icon": "key.horizontal",
        "keys": rows.len(),
        "mcp": on,
        "tailscale": a::route_allowed("tailscale", true),
        "isPublic": refusal.is_none(),
        "url": a::api_url(4317),
        "hint": rows.first().and_then(|row| row["hint"].as_str()).unwrap_or(""),
        "hash": a::key_hash(&key).chars().take(12).collect::<String>(),
        "idle": rows.first().and_then(|row| row["idle"].as_str()).unwrap_or(""),
        "summary": a::summary(rows.len(), on, true),
    })
}

/// The other computer's files, from AppuBot.
fn linked_computer_view() -> Value {
    use crate::bdots_linked_computer as l;

    let link = json!({"linkId": "l1", "name": "Ana's iMac", "connectId": "c1", "connectKey": "k1", "token": "t1", "since": 1_000});
    let status = l::link_status(Some(&link));
    let allowed = l::remember_allow(&[], "run", "chat");
    let kind = l::control_kind("run");
    let folder = "/Users/ana/Docs";
    let inside = l::in_folder("/Users/ana/Docs/report.pdf", folder);
    let refusal = l::size_refusal(l::MAC_FILE_MAX_BYTES + 1);
    json!({
        "headline": format!("{} · {} · {}", status["name"], l::CONTROL_KINDS.len(), l::ALLOW_OPTIONS.len()),
        "tone": if l::is_linked(Some(&link)) { "good" } else { "secondary" },
        "icon": "laptopcomputer.and.arrow.down",
        "linked": l::is_linked(Some(&link)),
        "name": status["name"],
        "since": status["since"],
        "allowed": allowed.len(),
        "kind": kind,
        "inside": inside,
        "max": l::MAC_FILE_MAX_BYTES,
        "refused": refusal.is_some(),
        "inbox": l::inbox_dir("/bot"),
        "file": l::link_file("/data"),
        "summary": l::summary(l::is_linked(Some(&link)), allowed.len(), inside),
    })
}

/// The live view's Watching / Take control, from AppuBot.
fn screen_control_view() -> Value {
    use crate::bdots_screen_control as s;

    let key = s::holder_key("gateway", 3);
    let mine = s::view_state(Some(&key), &key, 1_000, Some(61_000));
    let other = s::view_state(Some("conn:9"), &key, 1_000, Some(61_000));
    let held = json!({
        "id": s::hold_id(1),
        "name": "Ana",
        "via": "gateway",
        "since": 1_000,
        "expiresAt": 61_000,
    });
    let shown = s::control(
        s::hold_id(1).as_str(),
        held["name"].as_str().unwrap_or(""),
        held["via"].as_str().unwrap_or(""),
        1_000,
        61_000,
        2_000,
    );
    let refusal = s::take_key(Some("conn:9"), &key, "Bo");
    json!({
        "headline": format!("{} · {}", s::control_line(Some(&key), Some("Ana")), s::CONTROL_IDLE_MS),
        "tone": s::control_tone(true, mine["mine"].as_bool().unwrap_or(false)),
        "icon": s::control_icon(true, mine["mine"].as_bool().unwrap_or(false)),
        "held": true,
        "mine": mine["mine"],
        "canTake": other["canTake"],
        "via": shown["via"],
        "left": shown["left"],
        "idle": s::CONTROL_IDLE_MS,
        "refused": refusal.is_err(),
        "text": refusal.err().unwrap_or_default(),
        "summary": s::summary(true, shown["via"].as_str().unwrap_or(""), shown["left"].as_u64().unwrap_or(0)),
    })
}

/// What a bot has read of a window, from AppuBot.
fn computer_view() -> Value {
    use crate::bdots_computer_view as v;

    let known = vec![
        json!({"index": 0, "role": "AXButton", "label": "Save", "value": "", "token": "a"}),
        json!({"index": 1, "role": "AXStaticText", "label": "", "value": "old", "token": "b"}),
    ];
    let (ids, next) = v::whole_ids(&known);
    let list = vec![
        json!({"index": 0, "role": "AXButton", "label": "Save", "value": "", "token": "a"}),
        json!({"index": 1, "role": "AXStaticText", "label": "", "value": "new", "token": "b"}),
        json!({"index": 2, "role": "AXButton", "label": "Cancel", "value": "", "token": "c"}),
    ];
    let changes = v::read_changes(&known, &ids, next, "", &list, "").unwrap_or(Value::Null);
    let lines: Vec<String> = changes["lines"]
        .as_array()
        .map_or_else(Vec::new, |lines| lines.iter().filter_map(|line| line.as_str().map(str::to_owned)).collect());
    json!({
        "headline": format!("{} · {} · {}", known.len(), list.len(), v::MAX_ELEMENTS),
        "tone": if v::change_count(&lines) == 0 { "secondary" } else { "good" },
        "icon": "rectangle.on.rectangle",
        "rows": list.len(),
        "known": known.len(),
        "changes": v::change_count(&lines),
        "max": v::MAX_ELEMENTS,
        "text": v::list_text(&list),
        "line": lines.first().cloned().unwrap_or_default(),
        "shown": v::shows_text("", &list, "cancel"),
        "summary": v::summary(list.len(), known.len(), v::change_count(&lines)),
    })
}

/// Memory vectors, from AppuBot.
fn memory_embed_view() -> Value {
    use crate::bdots_memory_embed as e;

    let ids: Vec<u64> = (0..e::MAX_TOKENS as u64 + 40).collect();
    let cut = e::feed_ids(&ids);
    let hidden: Vec<f64> = (0..(e::DIMS * 3)).map(|value| (value % 7) as f64).collect();
    let vector = e::normalized(&e::mean_pool(&hidden, 3));
    let other = e::normalized(&e::mean_pool(&hidden[..e::DIMS * 3], 3));
    let similarity = e::similarity(&vector, &other);
    json!({
        "headline": format!("{} · {} · {}", e::DIMS, e::MAX_TOKENS, e::prefixed("notes", "passage").len()),
        "tone": if similarity > 90 { "good" } else { "secondary" },
        "icon": "circle.hexagongrid",
        "dims": e::DIMS,
        "tokens": cut.len(),
        "mask": e::feed_mask(&ids).len(),
        "similarity": similarity,
        "ranked": e::ranked(&vector, &[other.clone(), vector.clone()]).len(),
        "preview": e::preview(&vector, 3),
        "kind": e::KINDS[0],
        "summary": e::summary(2, e::DIMS, "query"),
    })
}

/// An agent's model catalog, from AppuBot.
fn model_catalog_view() -> Value {
    use crate::bdots_model_catalog as c;

    let routes = vec![json!({"model": "opus-5.5", "route": "opus"})];
    let efforts = vec!["low".to_owned(), "high".to_owned()];
    let row = c::model_row("opus-5.5", "Opus 5.5", &efforts, Some("high"));
    let models = vec![row.clone(), c::model_row("gpt-5", "GPT-5", &[], None)];
    let state = c::catalog_state(models.len(), Some("1.2"), None, 0);
    let now = 10 * c::CATALOG_STALE_MS;
    let stale = c::needs_read(0, Some("1.2"), Some("1.2"), now, false);
    json!({
        "headline": format!("{} · {}", models.len(), c::batches_for(models.len())),
        "tone": if stale { "attention" } else { "good" },
        "icon": "square.stack.3d.up.fill",
        "models": models.len(),
        "batches": c::batches_for(models.len()),
        "stale": stale,
        "defaultModel": c::default_model(&models, Some("gpt-5")),
        "route": c::route_for(&routes, "opus-5.5"),
        "line": c::catalog_line(models.len(), now - 30_000, now),
        "version": state["version"],
        "own": c::has_own_catalog("claude-code/team"),
        "summary": c::summary(2, models.len(), stale),
    })
}

/// What a bot takes from the settings, from AppuBot.
fn global_defaults_view() -> Value {
    use crate::bdots_global_defaults as g;

    let settings = json!({
        "defaultProviderId": "claude-code",
        "defaultModelId": "opus",
        "defaultEffort": "high",
        "defaultFast": false,
        "defaultModeId": "ask",
    });
    let bot = json!({
        "providerId": "claude-code",
        "modelId": "opus",
        "effort": "high",
        "fast": false,
        "modelOptions": [],
        "modeId": "ask",
    });
    let follows = g::follows_of(&bot, &settings);
    let kept: Vec<String> = follows.iter().map(|key| (*key).to_owned()).collect();
    let patch = g::global_patch(&["model", "mode"], &settings, "claude-code");
    let mut own = bot.clone();
    own["modelId"] = json!("sonnet");
    let after = g::own_after(&kept, &[], &json!({"modelId": "sonnet"}), &own, &settings);
    json!({
        "headline": format!("{} · {}", follows.len(), g::followed_fields(&kept)),
        "tone": if follows.len() == g::FOLLOWS.len() { "good" } else { "secondary" },
        "icon": "slider.horizontal.2.square",
        "follows": follows.len(),
        "fields": g::followed_fields(&kept),
        "sameModel": g::same_model(&bot, &settings),
        "mode": patch["modeId"],
        "provider": patch["providerId"],
        "kept": after.len(),
        "dropped": kept.len().saturating_sub(after.len()),
        "line": g::follows_line(&kept),
        "summary": g::summary(follows.len(), g::followed_fields(&kept), g::MODEL_FIELDS.len() + g::MODE_FIELDS.len()),
    })
}

/// What a dictation does to its words, from Coucou's FlowText.
fn flow_text_view() -> Value {
    use crate::bdots_flow_text as f;

    let words = vec!["supabase".to_owned()];
    let replacements = [("cloud code".to_owned(), "Claude Code".to_owned())];
    let snippets = [("ma signature".to_owned(), "Belle journée,\nLouis".to_owned())];
    let heard = "ma signature et cloud code avec supabase";
    let out = f::apply(heard, &words, &replacements, &snippets);
    let words_count = f::word_count(&out);
    let seconds = 60.0;
    let rate = f::words_per_minute(words_count, seconds);
    let saved = f::minutes_saved(words_count, seconds);
    let days: Vec<String> = ["2026-12-07", "2026-12-06", "2026-12-05"].iter().map(|day| (*day).to_owned()).collect();
    json!({
        "headline": format!("{} · {} · {} wpm", words_count, f::short_count(45_000), rate),
        "tone": if saved >= 1.0 { "good" } else { "secondary" },
        "icon": "waveform.and.mic",
        "words": words_count,
        "rate": rate,
        "saved": saved,
        "streak": f::streak(&days, "2026-12-07", Some("2026-12-06")),
        "snippets": snippets.len(),
        "short": f::short_count(45_000),
        "line": f::stats_line(words_count, seconds),
        "text": out,
        "summary": f::summary(words_count, 3, saved),
    })
}

/// Relative voice follow-ups, from Coucou's ConversationContext.
fn voice_followup_view() -> Value {
    use crate::bdots_voice_followup as v;

    let targets = ["Vercel".to_owned(), "Stripe".to_owned(), "Linear".to_owned()];
    let last = Some("pill_add:stripe");
    let repeat = v::resolve_relative(last, "et Vercel aussi", &targets);
    let undo = v::resolve_relative(last, "undo", &targets);
    let card = v::card(last, &targets);
    let remembered = v::REMEMBERED.iter().filter(|verb| v::is_remembered(verb)).count();
    json!({
        "headline": format!("{} · {}", v::last_line(last), v::SAME_LEADS.len()),
        "tone": if v::inverse_of("pill_add:stripe").is_some() { "good" } else { "secondary" },
        "icon": "waveform.badge.mic",
        "last": card["last"],
        "reversible": card["reversible"],
        "repeat": repeat,
        "undo": undo,
        "leads": v::SAME_LEADS.len(),
        "remembered": remembered,
        "targets": targets.len(),
        "line": card["line"],
        "summary": v::summary(remembered, v::REVERSIBLE.len(), v::SAME_LEADS.len()),
    })
}

/// The Mac release to offer, from Coucou's MacUpdate.
fn release_pick_view() -> Value {
    use crate::bdots_release_pick as r;

    let releases = vec![
        json!({
            "tag_name": "v0.5.0", "draft": false, "prerelease": false,
            "html_url": "https://github.com/Louis-CFM/coucou/releases/tag/v0.5.0",
            "body": "## What's new\n\n- **Faster sync** and other things",
            "assets": [{ "name": r::MAC_ASSET, "size": 1_048_576, "browser_download_url": "https://github.com/Louis-CFM/coucou/releases/download/v0.5.0/Coucou.zip" }],
        }),
        json!({
            "tag_name": "v0.5.1", "draft": false, "prerelease": false,
            "html_url": "https://github.com/Louis-CFM/coucou/releases/tag/v0.5.1",
            "body": "## What's new\n\n- **Quieter sync** and a fix",
            "assets": [{ "name": r::MAC_ASSET, "size": 1_100_000, "browser_download_url": "https://github.com/Louis-CFM/coucou/releases/download/v0.5.1/Coucou.zip" }],
        }),
        json!({
            "tag_name": "windows-v0.9.0", "draft": false, "prerelease": false,
            "html_url": "https://github.com/Louis-CFM/coucou/releases/tag/windows-v0.9.0", "body": "",
            "assets": [{ "name": "Coucou.msi", "size": 1, "browser_download_url": "https://github.com/x/y.msi" }],
        }),
    ];
    let best = r::latest(&releases).unwrap_or(Value::Null);
    let current = "0.5.0";
    let newer = r::should_announce(Some(&best), current, None, 0);
    let snoozed = json!({"version": "0.5.1", "at": 1_000});
    json!({
        "headline": r::update_line(Some(&best), current),
        "tone": if newer { "attention" } else { "good" },
        "icon": "arrow.down.circle",
        "version": best["version"],
        "current": current,
        "newer": newer,
        "headlineText": best["headline"],
        "size": best["size"],
        "canReplace": r::can_replace("/Applications/Coucou.app", "/Users/ana"),
        "announced": newer && !r::should_announce(Some(&best), current, Some(&snoozed), 2_000),
        "host": r::allowed_host(Some("objects.githubusercontent.com")),
        "line": r::update_line(Some(&best), current),
        "summary": r::summary(current, releases.len(), newer),
    })
}

/// A work/rest countdown, from Coucou's CoucoudoroEngine.
fn focus_clock_view() -> Value {
    use crate::bdots_focus_clock as f;

    let (work, rest) = f::config(None, None);
    let (started, _) = f::start(work, rest, 0);
    // a tick that lands a few minutes into the rest, as a late one would
    let (rested, _) = f::tick(&started, work, rest, work + 60_000);
    let paused = f::pause(&rested, work + 120_000);
    let late = f::tick(&started, work, rest, work + rest + 10 * 60_000);
    let now = work + 120_000;
    json!({
        "headline": format!("{} · {}", f::timer_line(&rested, now), f::phase_label(started.phase, false)),
        "tone": f::phase_tone(rested.phase, rested.paused),
        "icon": "timer",
        "phase": rested.phase,
        "paused": rested.paused,
        "clock": f::clock(f::left_ms(&rested, now).unwrap_or(0)),
        "left": f::left_ms(&rested, now),
        "work": work / 60_000,
        "rest": rest / 60_000,
        "stretched": late.deadline == Some(2 * (work + rest)),
        "pausedClock": f::clock(f::left_ms(&paused, now).unwrap_or(0)),
        "line": f::timer_line(&rested, now),
        "summary": f::summary(work / 60_000, rest / 60_000, f::left_ms(&rested, now)),
    })
}

/// The push-to-talk key, from Coucou's FlowKeyLogic.
fn dictation_keys_view() -> Value {
    use crate::bdots_dictation_keys as k;

    let idle = k::KeyState::idle();
    let (holding, _) = k::key_down(&idle, 0.0);
    let (waiting, _) = k::key_up(&holding, 0.1);
    let (locked, _) = k::key_down(&waiting, 0.3);
    let mut chord = k::Chord::new(&[55, 56, 40]);
    chord.press(55);
    chord.press(56);
    let down = chord.press(40);
    let problem = k::shortcut_problem(&[40]);
    let ranges = k::bin_ranges(2048, 48_000.0, k::BANDS.0);
    json!({
        "headline": format!("{} · {} · {}", k::key_line(&holding), k::HOLD_S, k::DOUBLE_TAP_S),
        "tone": if locked.is_active() { "accent" } else { "secondary" },
        "icon": "mic.circle",
        "phase": holding.phase,
        "active": locked.is_active(),
        "hold": k::HOLD_S,
        "doubleTap": k::DOUBLE_TAP_S,
        "locked": locked.phase,
        "down": down,
        "problem": problem.unwrap_or("none"),
        "bands": k::BANDS.0,
        "bins": ranges.len(),
        "modifier": k::modifier_bit(55),
        "line": k::key_line(&locked),
        "summary": k::summary(1, k::BANDS.0, locked.is_active()),
    })
}

/// The sessions behind one card, from Coucou's PillSessionRegistry.
fn pill_sessions_view() -> Value {
    use crate::bdots_pill_sessions as p;

    let mut registry = p::Registry::new();
    let session = |id: &str, project: &str, at: u64, working: bool| p::Session {
        id: id.to_owned(),
        project_name: project.to_owned(),
        cwd: format!("/work/{project}"),
        host_app: "com.apple.Terminal".to_owned(),
        bundle_id: "com.microsoft.VSCode".to_owned(),
        working,
        last_seen: at,
        last_worked: at,
    };
    registry.note("integration_claude", &session("a", "alpha", 10, true));
    registry.note("integration_claude", &session("b", "beta", 11, true));
    let scope = registry.end_turn("integration_claude", "a", 20);
    let state = p::state(&registry, "integration_claude");
    json!({
        "headline": format!("{} · {}", state["line"], p::MAX_SILENCE_S),
        "tone": if registry.working_count("integration_claude") > 0 { "accent" } else { "secondary" },
        "icon": "rectangle.stack",
        "live": registry.live_count("integration_claude"),
        "working": registry.working_count("integration_claude"),
        "scope": scope,
        "card": p::card_for("com.microsoft.VSCode", "", "claude"),
        "owner": state["owner"],
        "silence": p::MAX_SILENCE_S,
        "turnSilence": p::MAX_TURN_SILENCE_S,
        "line": state["line"],
        "summary": p::summary(registry.live_count("integration_claude"), registry.working_count("integration_claude"), "integration_claude"),
    })
}

/// Dictation statistics by period, from Coucou's FlowHubInsights.
fn dictation_stats_view() -> Value {
    use crate::bdots_dictation_stats as s;

    let rows = vec![
        json!({"words": 900, "seconds": 60.0}),
        json!({"words": 420, "seconds": 45.0}),
        json!({"words": 180, "seconds": 20.0}),
    ];
    let apps = [("Notes".to_owned(), 900), ("Mail".to_owned(), 420), ("Slack".to_owned(), 180)];
    let state = s::state("week", &rows, &apps);
    let bars = s::app_bars(&apps);
    let totals = s::totals(&rows);
    json!({
        "headline": format!("{} · {} wpm", state["line"], crate::bdots_flow_text::words_per_minute(
            state["words"].as_u64().unwrap_or(0) as usize,
            totals["seconds"].as_f64().unwrap_or(0.0),
        )),
        "tone": if state["dictations"].as_u64().unwrap_or(0) > 0 { "good" } else { "secondary" },
        "icon": "chart.bar.xaxis",
        "period": state["period"],
        "label": state["label"],
        "days": state["days"],
        "words": state["words"],
        "wordsText": state["wordsText"],
        "dictations": state["dictations"],
        "saved": state["saved"],
        "apps": state["apps"],
        "topApp": state["topApp"],
        "topShare": bars.first().and_then(|bar| bar["share"].clone()).unwrap_or(Value::Null),
        "next": s::next_period("week"),
        "line": state["line"],
        "summary": s::summary("week", state["words"].as_u64().unwrap_or(0), apps.len()),
    })
}

/// Multi-language dictation, from Coucou's AnalyzerDictation.
fn dictation_lanes_view() -> Value {
    use crate::bdots_dictation_lanes as l;

    let lanes = vec![
        l::Heard { locale: "en-US".to_owned(), text: "hello there".to_owned(), confidence: 0.70 },
        l::Heard { locale: "fr-FR".to_owned(), text: "bonjour".to_owned(), confidence: 0.91 },
    ];
    let finished = l::finish(&lanes);
    let automatic = l::wanted_locales(None);
    let installed = vec!["en-US".to_owned(), "fr-FR".to_owned()];
    let supported = vec!["en-US".to_owned(), "fr-FR".to_owned(), "es-ES".to_owned()];
    json!({
        "headline": format!("{} · {}", l::heard_line(&lanes), l::FINISH_TIMEOUT_S),
        "tone": if finished["chosen"].as_bool().unwrap_or(false) { "good" } else { "secondary" },
        "icon": "waveform.badge.mic",
        "lanes": lanes.len(),
        "automatic": automatic.len(),
        "best": finished["locale"],
        "confidence": finished["confidence"],
        "chosen": finished["chosen"],
        "text": finished["text"],
        "listen": l::can_listen(&automatic, &supported, &installed),
        "joined": l::join("hello", "there"),
        "summary": l::summary(lanes.len(), finished["chosen"].as_bool().unwrap_or(false), true),
    })
}

/// Echo filtering, from Coucou's NoteEcho.
fn echo_filter_view() -> Value {
    use crate::bdots_echo_filter as e;

    // 120 frames of system tone, and a microphone that only holds its echo
    let sys = vec![1.0; 120];
    let mic = vec![0.1; 120];
    let words = vec![
        e::TimedWord { text: "hola".to_owned(), start: 0.2, end: 0.6 },
        e::TimedWord { text: "mundo".to_owned(), start: 1.0, end: 1.4 },
    ];
    let analysis = e::analyze(&mic, &sys);
    let (kept, removed) = e::removing(&words, &mic, &sys);
    let state = e::state(analysis.as_ref(), kept.len(), removed);
    json!({
        "headline": format!("{} · {}", state["line"], e::MARGIN),
        "tone": if removed > 0 { "attention" } else { "good" },
        "icon": "waveform",
        "kept": kept.len(),
        "removed": removed,
        "lag": state["lag"],
        "gain": state["gain"],
        "frames": mic.len(),
        "margin": e::MARGIN,
        "line": state["line"],
        "summary": e::summary(kept.len(), removed, analysis.as_ref().map_or(0.0, |found| found.gain)),
    })
}

/// Mail triage, from Coucou's MailTriage.
fn mail_triage_view() -> Value {
    use crate::bdots_mail_triage as m;

    let facts = m::Facts {
        sender: "Ana Réunion <ana@client.fr>".to_owned(),
        subject: "Devis mai".to_owned(),
        account: "work".to_owned(),
        text: Some("our sale starts now".to_owned()),
    };
    let settings = m::Settings {
        banned: vec!["sale".to_owned()],
        vip: vec!["@client.fr".to_owned()],
        rules: vec![m::Rule {
            name: "Receipts".to_owned(),
            enabled: true,
            conditions: vec![("subject".to_owned(), "devis".to_owned())],
            action: "move".to_owned(),
            mailbox: Some("Clients".to_owned()),
        }],
    };
    let decided = m::decide(&facts, &settings);
    let query = m::parse_query(r#"de:ana objet:"devis mai" facture"#);
    let matches = m::search_matches(&facts.sender, &facts.subject, false, true, true, &query, "unread");
    let banned_only = m::Settings { vip: Vec::new(), ..settings.clone() };
    let junk = m::decide(&facts, &banned_only);
    json!({
        "headline": format!("{} · {}", m::triage_line(decided.as_ref(), &query), m::FIELDS.len()),
        "tone": if decided.as_ref().and_then(|value| value["reason"].as_str()) == Some("vip") { "good" } else { "attention" },
        "icon": "tray.full",
        "action": decided.as_ref().and_then(|value| value["action"].as_str()),
        "reason": decided.as_ref().and_then(|value| value["reason"].as_str()),
        "junk": junk.as_ref().and_then(|value| value["reason"].as_str()),
        "banned": m::banned_hit(&facts, &settings.banned),
        "vip": m::vip_hit(&facts, &settings.vip),
        "needsText": m::needs_text(&settings),
        "query": [query.from.len(), query.subject.len(), query.words.len()],
        "matched": matches,
        "line": m::triage_line(decided.as_ref(), &query),
        "summary": m::summary(settings.banned.len(), settings.vip.len(), settings.rules.len()),
    })
}

/// Where the island lives, from Coucou's IslandPlacement.
fn island_placement_view() -> Value {
    use crate::bdots_island_placement as p;

    let screen = (0.0, 0.0, 1512.0, 982.0);
    let visible = (0.0, 0.0, 1512.0, 950.0);
    let panel = (720.0, 320.0);
    let placement = "topLeft";
    let origin = p::panel_origin(placement, screen, visible, panel);
    let island = p::island_rect(placement, panel, (288.0, 64.0));
    let arc = p::arc_points(placement, 3, 640.0, 260.0);
    let state = p::state(placement, 3, 640.0, 260.0);
    json!({
        "headline": format!("{} · {}", p::placement_line(placement, 3), p::PLACEMENTS.len()),
        "tone": if p::is_corner(placement) { "accent" } else { "secondary" },
        "icon": "rectangle.inset.topright.filled",
        "placement": placement,
        "corner": p::is_corner(placement),
        "pills": arc.len(),
        "origin": origin,
        "originX": origin["x"],
        "originY": origin["y"],
        "island": island,
        "arc": state["arc"],
        "snap": p::snap(20.0, 960.0, screen),
        "tile": p::TILE,
        "line": p::placement_line(placement, 3),
        "summary": p::summary(placement, arc.len(), p::TILE),
    })
}

/// What the focus timer says, from Coucou's CoucoudoroController.
fn focus_display_view() -> Value {
    use crate::bdots_focus_display as d;

    let (work, _) = crate::bdots_focus_clock::config(None, None);
    let notice_until = d::notice_until(1_000);
    let display = d::Display {
        phase: "work",
        paused: false,
        deadline: Some(1_000 + work),
        paused_remaining: None,
        notice: Some("workStarts"),
        notice_until: Some(notice_until),
    };
    let paused = d::Display {
        paused: true,
        paused_remaining: Some(90_000),
        deadline: None,
        notice: None,
        notice_until: None,
        ..display.clone()
    };
    let state = d::state(&display, 2_000);
    json!({
        "headline": format!("{} · {}", state["pill"], d::NOTICE_S),
        "tone": if paused.paused { "attention" } else { "accent" },
        "icon": "timer.circle",
        "phase": display.phase,
        "paused": display.paused,
        "pill": state["pill"],
        "banner": d::banner(&display, 2_000),
        "stale": d::banner(&display, 9_000),
        "percent": d::elapsed_percent(&display, 2_000, work),
        "pausedLine": d::paused_line(&paused),
        "polling": d::should_poll(&display),
        "line": d::display_line(&display, 2_000),
        "summary": d::summary(true, false, d::banner(&display, 2_000).is_some()),
    })
}

/// Which system voice speaks, from Coucou's VoiceSpeaker.
fn voice_pick_view() -> Value {
    use crate::bdots_voice_pick as v;

    let voice = |name: &str, id: &str, lang: &str, quality: &str| v::Voice {
        name: name.to_owned(),
        identifier: id.to_owned(),
        language: lang.to_owned(),
        quality: quality.to_owned(),
        gender: String::new(),
        novelty: false,
        personal: false,
    };
    let voices = vec![
        voice("Samantha", "com.apple.speech.voice.Samantha", "en-US", "default"),
        voice("Ava", "com.apple.speech.voice.Ava", "en-US", "premium"),
        voice("Thomas", "com.apple.speech.voice.Thomas", "fr-FR", "default"),
    ];
    let picked = v::best_voice(&voices, "en-US", Some("US"), "female");
    let state = v::state(&voices, "en-US", "female");
    json!({
        "headline": format!("{} · {}", state["line"], v::GENDERS.len()),
        "tone": if picked.is_some() { "good" } else { "attention" },
        "icon": "speaker.wave.2",
        "voice": state["picked"],
        "gender": v::gender_of(&voices[1]),
        "quality": picked.as_ref().map_or("none", |voice| voice.quality.as_str()),
        "count": state["count"],
        "available": state["available"],
        "label": v::quality_label("premium"),
        "usable": v::usable(&voices).len(),
        "line": state["line"],
        "summary": v::summary(picked.as_ref(), "female"),
    })
}

/// Who may open a link, from Coucou's AndroidLinkAdmission.
fn link_admission_view() -> Value {
    use crate::bdots_link_admission as a;

    let mut admission = a::Admission::new();
    let first = admission.admit("10.0.0.5");
    admission.authenticated("10.0.0.5", true);
    let second = admission.admit("10.0.0.6");
    let third = admission.admit("10.0.0.6");
    let refused = admission.admit("10.0.0.6").is_none();
    let (total, strangers) = admission.counts();
    let line = a::admission_line(total, strangers);
    json!({
        "headline": format!("{line} · {}", a::MAX_CONNECTIONS),
        "tone": if refused { "attention" } else { "good" },
        "icon": "link.badge.plus",
        "slots": total,
        "free": a::slots_free(total),
        "strangers": strangers,
        "strangersFree": a::strangers_free(strangers),
        "known": a::known_label(admission.known.len()),
        "pressure": a::pressure(total),
        "hurried": a::would_be_hurried(total, strangers),
        "firstWait": first.as_ref().map(|ticket| a::wait_label(ticket.wait_ms)),
        "perAddress": a::per_address_free(&admission, "10.0.0.6"),
        "refused": refused,
        "full": a::is_full(total),
        "admitLine": a::admit_label(&admission, "10.0.0.9"),
        "ticket": second.as_ref().map(a::ticket_state),
        "line": line,
        "summary": a::summary(total, strangers, admission.known.len()),
    })
}

/// The phone link's pairing side, from Coucou's AndroidLinkProtocol.
fn link_protocol_view() -> Value {
    use crate::bdots_link_protocol as p;

    let port = 47_821;
    let fingerprint = "AB12CD34EF56AB78CD90EF12AB34CD56EF78AB9012CD34EF56AB78CD90EF12";
    let random: Vec<u8> = (0..p::TOKEN_LENGTH).map(|index| (index * 7 + 11) as u8).collect();
    let token = p::token_from(&random);
    let state = p::state(port, fingerprint, "  Mac Mini  ", &token);
    json!({
        "headline": format!("{} · {}", state["service"], p::protocol_line(port, true)),
        "tone": if state["tokenOk"] == true { "good" } else { "attention" },
        "icon": "qrcode",
        "version": p::VERSION,
        "port": port,
        "service": p::SERVICE_TYPE,
        "fingerprint": p::fingerprint_id(fingerprint),
        "txt": p::txt_record(fingerprint),
        "instance": p::instance_name("  Mac Mini  "),
        "tokenOk": p::is_token(&token),
        "tokenLength": token.chars().count(),
        "link": p::pairing_link("192.168.1.7", port, p::fingerprint_id(fingerprint).unwrap_or_default().as_str(), &token, "Mac Mini"),
        "local": p::is_local_ipv4(&[192, 168, 1, 7]),
        "localV6": {
            let mut loopback = [0u8; 16];
            loopback[15] = 1;
            p::is_local_ipv6(&loopback)
        },
        "color": p::is_rgb_hex("#1A2B3C"),
        "project": p::project_segment("/Users/edwin/Codync/"),
        "steps": p::clip_steps(&["read".to_owned(), "  ".to_owned(), "write".to_owned()]),
        "maxLine": p::MAX_LINE,
        "sessionsMax": p::SESSIONS_MAX,
        "line": state["line"],
        "summary": p::summary(port, 3, 2),
    })
}

/// What several sessions behind one pill show, from Coucou's SessionBoard.
fn session_board_view() -> Value {
    use crate::bdots_session_board as b;

    let now = 30_000;
    let sessions = vec![
        b::BoardSession { state: "approval".to_owned(), ..b::BoardSession::new("docs", "approval", 28_000) },
        b::BoardSession { ended_at: Some(26_000), ..b::BoardSession::new("web", "finished", 26_000) },
        b::BoardSession {
            steps: vec!["read".to_owned(), "edit".to_owned()],
            ..b::BoardSession::new("api", "working", 20_000)
        },
    ];
    let waiting = ["docs"];
    let state = b::state(&sessions, &waiting, now);
    let ids: Vec<String> = sessions.iter().map(|session| session.title.clone()).collect();
    let cells = vec![
        b::Cell { id: "docs".to_owned(), state: "approval".to_owned(), popped_out: true },
        b::Cell { id: "web".to_owned(), state: "idle".to_owned(), popped_out: false },
        b::Cell { id: "api".to_owned(), state: "working".to_owned(), popped_out: false },
    ];
    let places = b::slots(&cells, b::PLACES);
    json!({
        "headline": format!("{} · {}", state["shown"], state["rankLabel"]),
        "tone": if state["waiting"].as_u64().unwrap_or(0) > 0 { "attention" } else { "accent" },
        "icon": "rectangle.stack",
        "sessions": state["count"],
        "waiting": state["waiting"],
        "shown": state["shown"],
        "rank": state["rankLabel"],
        "lists": state["lists"],
        "best": b::best_of(&ids.iter().map(String::as_str).collect::<Vec<_>>(), &sessions, &waiting, now),
        "hold": b::keeps_pill(2, 3, 1_000, true),
        "popOut": b::should_pop_out(false, true, b::sibling_active(&[20_000, 28_000], 28_000, now)),
        "foldsAt": b::fold_recheck(20_000, false),
        "places": places.iter().map(b::Slot::id).collect::<Vec<_>>(),
        "steps": b::appended(&sessions[2].steps, "test").len(),
        "maxSteps": b::MAX_STEPS,
        "line": state["line"],
        "summary": b::summary(3, 1, 1),
    })
}

/// When a spoken command is taken as finished, from Coucou's TurnEndPolicy.
fn turn_end_view() -> Value {
    use crate::bdots_turn_end as t;

    let elapsed = 2_000;
    let transcript = "add that to";
    let state = t::state(transcript, false, elapsed);
    json!({
        "headline": format!("{} · {}", t::silence_label(state["silence"].as_u64().unwrap_or(0)), t::last_word(transcript)),
        "tone": if state["extending"] == true { "attention" } else { "accent" },
        "icon": "waveform",
        "silence": state["silence"],
        "label": state["label"],
        "extending": state["extending"],
        "words": t::word_count(transcript),
        "needsRoom": t::needs_room(transcript),
        "answer": t::silence_ms("", true),
        "ceiling": t::MAX_TURN_MS,
        "left": state["left"],
        "over": state["over"],
        "ends": t::ends_conversation("That's all."),
        "closer": t::closer_at(5),
        "endLine": t::end_line("merci"),
        "line": format!("{} · {}", t::end_line("play"), t::silence_label(t::wait_for(transcript, false, elapsed))),
        "summary": t::summary(false, state["extending"] == true),
    })
}

/// Finding the wake phrase in a transcript, from Coucou's WakePhrase.
fn wake_phrase_view() -> Value {
    use crate::bdots_wake_phrase as w;

    let raw = "Okay, Cuckoo! Add milk.";
    let state = w::state(raw);
    json!({
        "headline": format!("{} · {}", w::WAKE_WORD, state["command"]),
        "tone": if state["matched"] == true { "good" } else { "attention" },
        "icon": "waveform.badge.mic",
        "matched": state["matched"],
        "command": state["command"],
        "end": state["end"],
        "normalised": state["normalised"],
        "aliases": w::WAKE_ALIASES.len(),
        "patterns": w::PATTERNS.len(),
        "heads": w::HEADS,
        "wakeWord": w::is_wake_word("kuku"),
        "head": w::is_head("Okay"),
        "repeats": w::phrase_count("ok coucou add ok coucou remove"),
        "start": w::command_start(raw),
        "bare": w::wake_line("ok coucou"),
        "missing": w::wake_line("add milk"),
        "line": state["line"],
        "summary": w::summary(state["matched"] == true, state["end"].as_u64().unwrap_or(0) as usize, state["command"].as_str().unwrap_or("")),
    })
}

/// When speech starts and ends on the microphone, from Coucou's EnergyVAD.
fn energy_vad_view() -> Value {
    use crate::bdots_energy_vad as v;

    let mut vad = v::Vad::new();
    for _ in 0..v::CALIB_FRAMES {
        vad.feed(1e-5);
    }
    let quiet = v::state(&vad, 1e-5);
    while vad.feed(1e-4) != v::Event::Start {}
    let listening = v::state(&vad, 1e-4);
    json!({
        "headline": format!("{} · {}", v::REFERENCE_RATE, vad.is_active),
        "tone": if vad.is_active { "accent" } else { "secondary" },
        "icon": "mic",
        "rate": vad.frame_rate,
        "active": vad.is_active,
        "calibrating": vad.is_calibrating(),
        "noise": vad.noise_power,
        "power": listening["power"],
        "ratio": listening["ratio"],
        "calibLimit": vad.calib_limit(),
        "silenceLimit": vad.silence_limit(),
        "activeLimit": vad.active_limit(),
        "silenceMs": v::duration_ms(vad.silence_limit(), vad.frame_rate),
        "calibMs": v::duration_ms(vad.calib_limit(), vad.frame_rate),
        "slowerCalib": v::calib_limit(v::REFERENCE_RATE / 2.0),
        "rise": v::RISE_RATIO,
        "fall": v::FALL_RATIO,
        "quietLine": quiet["line"],
        "line": listening["line"],
        "summary": v::summary(&vad),
    })
}

/// The last things the microphone heard, from Coucou's VoiceTranscriptHistory.
fn transcript_log_view() -> Value {
    use crate::bdots_transcript_log as t;

    let mut history = t::History::new();
    history.note(1_700_000_000_000, "ok coucou add Vercel", "pill_add(agent_vercel)", "parser");
    history.note(1_700_000_060_000, "et Stripe aussi", "pill_add(agent_stripe)", "context");
    history.note(1_700_000_120_000, "merci", "", "end");
    let state = t::state(&history);
    json!({
        "headline": format!("{} · {}", state["count"], t::MAX_ENTRIES),
        "tone": if history.is_empty() { "secondary" } else { "accent" },
        "icon": "text.bubble",
        "count": state["count"],
        "kept": state["kept"],
        "newest": state["newest"],
        "origin": state["origin"],
        "label": state["label"],
        "common": state["common"],
        "origins": t::ORIGINS,
        "labels": t::ORIGIN_LABELS.iter().map(|(origin, label)| json!({ "origin": origin, "label": label })).collect::<Vec<_>>(),
        "parserCount": t::counts(&history).iter().find(|(origin, _)| *origin == "parser").map(|(_, count)| *count),
        "lastParser": t::last_of(&history, "parser").map(t::entry_line),
        "age": t::age_label(&history, 1_700_000_180_000),
        "short": t::shorten("ok coucou add a very long sentence that goes on and on", 20),
        "worth": t::is_worth_keeping("...!"),
        "text": t::plain_text(&history),
        "line": state["line"],
        "summary": t::summary(&history),
    })
}

/// Turning what a person said into one of their pills, from Coucou's EntityResolver.
fn entity_resolve_view() -> Value {
    use crate::bdots_entity_resolve as e;

    let pill = |id: &str, name: &str| e::Target { id: id.to_owned(), name: name.to_owned(), category: String::new() };
    let pills = vec![
        pill("agent_gemini", "Gemini CLI"),
        pill("agent_copilot", "Copilot CLI"),
        pill("integration_github", "GitHub"),
        pill("integration_claude", "Claude Code"),
    ];
    let alias = e::resolve("vscode", &pills, "");
    let fuzzy = e::resolve("gemni", &pills, "");
    let ambiguous = e::resolve("geminu", &[pill("a", "Gemini"), pill("b", "Gemino")], "");
    let state = e::state("vscode", &pills);
    json!({
        "headline": format!("{} · {}", e::resolution_line(&alias, &pills), e::ALIASES.len()),
        "tone": if alias.id.is_some() { "good" } else { "attention" },
        "icon": "text.magnifyingglass",
        "query": "vscode",
        "normalised": state["normalised"],
        "id": state["id"],
        "by": state["by"],
        "aliasWord": e::by_label(&alias),
        "fuzzy": fuzzy.id,
        "fuzzyDistance": fuzzy.distance,
        "ambiguous": ambiguous.by,
        "aliasCount": e::aliases_for("integration_claude").len(),
        "isAlias": e::is_alias("VS Code"),
        "near": e::is_near("gemini", "Gemni"),
        "exact": e::resolve_exact("GitHub", &pills),
        "nearMatches": state["near"],
        "distance": e::levenshtein("kitten", "sitting"),
        "tolerance": e::tolerance("gemini"),
        "line": state["line"],
        "summary": e::summary(&alias, pills.len()),
    })
}

/// What a spoken command becomes, from Coucou's VoiceIntent.
fn voice_intents_view() -> Value {
    use crate::bdots_voice_intents as v;

    let add = v::Intent::with("pill_add", &["gemini"]);
    let replace = v::Intent::with("pill_replace", &["n8n", "github"]);
    let list = v::Intent::with("pill_only", &["github", "vercel"]);
    let state = v::state(&add);
    json!({
        "headline": format!("{} · {}", v::intent_label(&add), v::INTENTS.len()),
        "tone": if v::is_complete(&add) { "good" } else { "attention" },
        "icon": "mic.badge.plus",
        "kind": state["kind"],
        "label": state["label"],
        "intentCount": v::INTENTS.len(),
        "complete": state["complete"],
        "reversible": state["reversible"],
        "inverse": state["inverse"],
        "missing": state["missing"],
        "musicTargets": v::MUSIC_TARGETS,
        "replace": v::intent_label(&replace),
        "replaceComplete": v::is_complete(&replace),
        "list": v::intent_label(&list),
        "listCount": list.args.len(),
        "pauseComplete": v::is_complete(&v::Intent::bare("music_pause")),
        "playBare": v::is_complete(&v::Intent::bare("music_play")),
        "question": v::missing_question("pill_add"),
        "result": v::result_line("success", "Gemini CLI added"),
        "mail": v::mail_label("body"),
        "nextMail": v::next_mail_field("subject"),
        "askAgain": v::may_ask_again(false),
        "line": state["label"],
        "summary": v::summary(&add),
    })
}

/// The caption capsule under the island, from Coucou's VoiceCaptionManager.
fn caption_box_view() -> Value {
    use crate::bdots_caption_box as c;

    let answer = "Je vais ajouter Vercel et Stripe à ton espace de travail, et retirer Notion en même temps.";
    let state = c::state("ajoute Vercel", answer, c::PANEL_WIDTH, true);
    json!({
        "headline": format!("{} · {}", c::size_label(c::PANEL_WIDTH, c::PANEL_HEIGHT), state["line"]),
        "tone": if state["expanded"] == true { "accent" } else { "secondary" },
        "icon": "text.bubble",
        "width": c::PANEL_WIDTH,
        "height": c::PANEL_HEIGHT,
        "textWidth": c::text_width(c::PANEL_WIDTH),
        "full": state["full"],
        "twoLine": state["twoLine"],
        "body": state["body"],
        "more": state["more"],
        "expanded": state["expanded"],
        "scrolls": state["scrolls"],
        "chevron": state["chevron"],
        "heard": c::heard_line(false, String::new(), "ajoute Vercel", "Listening…"),
        "listening": c::heard_line(true, String::new(), "", "Listening…"),
        "hidesIn": c::AUTO_HIDE_MS,
        "hangsAt": c::top_offset(36.0, true, 240.0),
        "maxBody": c::MAX_BODY,
        "line": state["line"],
        "summary": c::summary(state["more"] == true, state["more"] == true, state["expanded"] == true),
    })
}

/// Questions waiting for an answer, from Coucou's QuestionQueue.
fn question_queue_view() -> Value {
    use crate::bdots_question_queue as q;

    let mut queue = q::Queue::new();
    queue.enqueue(q::Queued::new("q1", "s1", "integration_claude", "Codync", "Which pill?", 1_000));
    queue.enqueue(q::Queued::new("q2", "s2", "integration_claude", "Codync", "Which playlist?", 2_000));
    queue.enqueue(q::Queued::new("q3", "s3", "agent_cursor", "web", "Send it?", 3_000));
    let state = q::state(&queue);
    json!({
        "headline": format!("{} · {}", state["count"], state["pill"]),
        "tone": if queue.len() >= q::MAX_PENDING { "attention" } else { "accent" },
        "icon": "questionmark.bubble",
        "count": state["count"],
        "head": state["head"],
        "pill": state["pill"],
        "record": state["record"],
        "slot": state["slot"],
        "full": state["full"],
        "free": q::MAX_PENDING.saturating_sub(queue.len()),
        "max": q::MAX_PENDING,
        "claudeCount": queue.for_pill("integration_claude").len(),
        "secondSlot": queue.entry("q2").map(|entry| entry.slot),
        "secondRecord": queue.entry("q2").map(q::Queued::phone_record_id),
        "cursorRecord": queue.entry("q3").map(q::Queued::phone_record_id),
        "timeout": q::TIMEOUT_MS,
        "left": queue.head().map(|entry| q::time_left(entry, 4_000)),
        "timedOut": q::timed_out(&queue, 130_000).len(),
        "line": state["line"],
        "summary": q::summary(&queue),
    })
}

/// Permission requests waiting for a decision, from Coucou's ApprovalQueue.
fn approval_queue_view() -> Value {
    use crate::bdots_approval_queue as a;

    let mut queue = a::Approvals::new();
    queue.enqueue(a::Pending::new("a1", "s1", "integration_claude", "Bash", "npm test", 1_000));
    queue.enqueue(a::Pending {
        input_key: "in2".to_owned(),
        ..a::Pending::new("a2", "s1", "integration_claude", "Read", "", 2_000)
    });
    queue.enqueue(a::Pending::new("b1", "s2", "agent_cursor", "Write", "notes.md", 3_000));
    let state = a::state(&queue);
    let mut resolved = a::Pending::new("a1", "s1", "integration_claude", "Bash", "npm test", 1_000);
    resolved.input_key = "in1".to_owned();
    let mut one = a::Approvals::new();
    one.enqueue(resolved);
    json!({
        "headline": format!("{} · {}", state["count"], state["tool"]),
        "tone": if queue.len() >= a::MAX_PENDING { "attention" } else { "accent" },
        "icon": "checkmark.shield",
        "count": state["count"],
        "head": state["head"],
        "pill": state["pill"],
        "tool": state["tool"],
        "position": state["position"],
        "mixed": state["mixed"],
        "full": state["full"],
        "free": a::MAX_PENDING.saturating_sub(queue.len()),
        "max": a::MAX_PENDING,
        "timeout": a::TIMEOUT_MS,
        "left": queue.head().map(|entry| a::time_left(entry, 4_000)),
        "expired": a::expired(&queue, 130_000).len(),
        "toolResolved": one.resolved_by("PostToolUse", "s1", "integration_claude", "Bash", "in1").len(),
        "sessionResolved": queue.resolved_by("Stop", "s1", "integration_claude", "", "").len(),
        "line": state["line"],
        "summary": a::summary(&queue),
    })
}

/// A macOS keyboard shortcut and its default table, from Coucou's ShortcutLogic.
fn shortcut_specs_view() -> Value {
    use crate::bdots_shortcut_specs as s;

    let open_chat = s::default_spec("openChat");
    let island = s::default_spec("toggleIsland");
    let disabled = vec!["dummy".to_owned()];
    let specs: Vec<(String, s::Spec)> = s::ACTIONS
        .iter()
        .filter_map(|action| s::default_spec(action).map(|spec| ((*action).to_owned(), spec)))
        .collect();
    let clashes = s::conflicts(&specs);
    json!({
        "headline": format!("{} · {}", s::ACTIONS.len(), open_chat.map(|spec| spec.display()).unwrap_or_default()),
        "tone": if clashes.is_empty() { "good" } else { "attention" },
        "icon": "keyboard",
        "actionCount": s::ACTIONS.len(),
        "display": open_chat.map(|spec| spec.display()),
        "carbon": open_chat.map(|spec| spec.carbon()),
        "keyCode": open_chat.map(|spec| spec.key_code),
        "flags": open_chat.map(|spec| spec.flags),
        "island": island.map(|spec| spec.display()),
        "islandEnabled": s::enabled_by_default("toggleIsland"),
        "clashes": clashes,
        "nonAppStore": s::NON_APPSTORE,
        "enabled": s::enabled_count(&disabled),
        "islandKey": s::storage_key("toggleIsland", "keyCode"),
        "chatKey": s::storage_key("openChat", "flags"),
        "keyName": s::key_name(17),
        "hasModifier": open_chat.map(|spec| spec.has_modifier()),
        "line": s::shortcut_line("openChat", open_chat),
        "summary": open_chat.map(|spec| s::summary(spec, s::enabled_count(&disabled))),
    })
}

/// How long a work stretch runs and when to ask for a review, from Coucou's WorkStreak and ReviewPolicy.
fn work_streak_view() -> Value {
    use crate::bdots_work_streak as w;

    const MIN: u64 = 60_000;
    let now = 100 * MIN;
    let mut streak = w::Streak::new();
    streak.activity(10 * MIN, 0);
    let mut review = w::Review::new();
    for moment in 0..w::MAC_MOMENTS {
        review.note(w::MAC_MOMENTS, moment as u64 * 1_000, "2.4.0");
    }
    let state = w::state(&streak, &review, now, 0);
    json!({
        "headline": format!("{} · {}", state["mood"], state["worked"].as_u64().unwrap_or(0) / MIN),
        "tone": if state["tiredness"].as_f64().unwrap_or(0.0) >= w::SLEEPY { "attention" } else { "good" },
        "icon": "zzz",
        "going": state["going"],
        "worked": state["worked"],
        "tiredness": state["tiredness"],
        "mood": state["mood"],
        "untilSleepy": state["untilSleepy"],
        "breakGap": w::BREAK_GAP_MS,
        "sleepyAfter": w::SLEEPY_AFTER_MS,
        "verySleepyAfter": w::VERY_SLEEPY_AFTER_MS,
        "moments": review.moments,
        "needed": w::MAC_MOMENTS,
        "phoneNeeded": w::PHONE_MOMENTS,
        "shouldAsk": review.should_ask(w::MAC_MOMENTS, w::MIN_DAYS_MS, "2.4.0"),
        "asked": review.asked_version,
        "line": state["line"],
        "summary": w::summary(&streak, now, 0, w::MAC_MOMENTS),
    })
}

/// Where a Claude session runs and whether its hooks route here, from Coucou's ClaudeHost.
fn claude_host_view() -> Value {
    use crate::bdots_claude_host as h;

    let settings = json!({
        "hooks": { "SessionStart": [ { "hooks": [
            { "type": "command", "command": "~/.claude/coucou/nb-hook start" },
            { "type": "command", "command": "/usr/local/bin/other" }
        ] } ] }
    });
    let terminal = h::terminal("WarpTerminal", "");
    let state = h::state(Some("com.apple.Terminal"), false, &settings);
    json!({
        "headline": format!("{} · {}", h::host_line(Some("com.apple.Terminal")), h::TERMINALS.len()),
        "tone": if state["hooksPresent"] == true { "good" } else { "attention" },
        "icon": "terminal",
        "host": state["host"],
        "name": state["name"],
        "pill": state["pill"],
        "terminal": state["terminal"],
        "cards": state["cards"],
        "hooks": state["hooks"],
        "hooksPresent": state["hooksPresent"],
        "fromProgram": terminal.as_ref().map(|host| host.name.clone()),
        "programBundle": terminal.as_ref().map(|host| host.bundle_id.clone()),
        "editorName": h::host_name(None),
        "editorPill": h::pill_name(None),
        "terminalNames": h::terminal_names().len(),
        "warpId": h::bundle_for_name("Warp"),
        "hookLine": h::hooks_line(&settings),
        "line": state["line"],
        "summary": h::summary(Some("com.apple.Terminal"), false, h::hook_count(&settings)),
    })
}

/// How a new Claude Code session is started, from Coucou's LaunchScript.
fn launch_script_view() -> Value {
    use crate::bdots_launch_script as l;

    let known: Vec<String> = l::ARG_TERMINALS
        .iter()
        .map(|(id, _)| (*id).to_owned())
        .chain(l::OPEN_TERMINALS.iter().map(|id| (*id).to_owned()))
        .collect();
    let running = vec!["net.kovidgoyal.kitty".to_owned()];
    let chosen = l::terminal(Some("dev.warp.Warp-Stable"), &running, &known);
    let state = l::state("add the tests", "/Users/edwin/Codync", &chosen, &["/tmp/my file.png".to_owned()]);
    json!({
        "headline": format!("{} · {}", l::START, state["way"]),
        "tone": if l::can_launch(&chosen) { "good" } else { "attention" },
        "icon": "terminal.badge.plus",
        "terminal": chosen,
        "canLaunch": state["canLaunch"],
        "way": state["way"],
        "opensFile": l::opens_file("com.apple.Terminal"),
        "warpOpens": l::opens_file("dev.warp.Warp-Stable"),
        "kittyArgv": l::argv("net.kovidgoyal.kitty", "/tmp/x.command"),
        "ghosttyArgv": l::argv("com.mitchellh.ghostty", "/tmp/x.command"),
        "prompt": state["prompt"],
        "hasPrompt": l::has_prompt("add the tests"),
        "dropped": l::dropped_count(&["/a".to_owned(), "/b c".to_owned()]),
        "drop": state["drop"],
        "script": state["script"],
        "quoted": l::quote("it's"),
        "line": l::launch_line(&chosen),
        "summary": l::summary("add the tests", "/Users/edwin/Codync", &chosen),
    })
}

/// Rewriting a settings file the app does not own, from Coucou's ClaudeSettingsFile.
fn settings_file_view() -> Value {
    use crate::bdots_settings_file as s;

    let settings = json!({
        "hooks": { "SessionStart": [ { "hooks": [ { "command": "~/.claude/coucou/nb-hook" } ] } ] }
    });
    let read = s::Read::Parsed(settings);
    let state = s::state(&read, "SessionStart");
    json!({
        "headline": format!("{} · {}", state["file"], state["hooks"]),
        "tone": if state["safe"] == true { "good" } else { "attention" },
        "icon": "doc.badge.gearshape",
        "file": state["file"],
        "safe": state["safe"],
        "hooks": state["hooks"],
        "event": state["event"],
        "backup": state["backup"],
        "temp": state["temp"],
        "mode": state["mode"],
        "absent": s::read(None) == s::Read::Absent,
        "blank": matches!(s::read(Some("  \n")), s::Read::Blank(_)),
        "badHooks": s::hooks(&json!({ "hooks": [] })).is_err(),
        "shownWins": s::may_write(Some("{}"), Some("{}")),
        "staleWins": s::may_write(Some("{} "), Some("{}")),
        "backupTaken": s::backup_name("settings.json", "20261208-101500", &["settings.json.bak-20261208-101500".to_owned()]),
        "keptMode": s::mode_for(Some(0o644)),
        "line": state["line"],
        "summary": s::summary(&read, "SessionStart"),
    })
}

/// The contribution calendar of a GitHub profile, from Coucou's GitHubActivity.
fn contributions_view() -> Value {
    use crate::bdots_contributions as c;

    let payload = json!({
        "data": { "viewer": { "contributionsCollection": { "contributionCalendar": {
            "totalContributions": 412,
            "weeks": [
                { "contributionDays": [
                    { "date": "2026-11-30", "contributionCount": 0, "contributionLevel": "NONE", "weekday": 0 },
                    { "date": "2026-12-01", "contributionCount": 3, "contributionLevel": "SECOND_QUARTILE", "weekday": 1 }
                ] },
                { "contributionDays": [
                    { "date": "2026-12-07", "contributionCount": 9, "contributionLevel": "FOURTH_QUARTILE", "weekday": 0 },
                    { "date": "2026-12-08", "contributionCount": 1, "contributionLevel": "FIRST_QUARTILE", "weekday": 1 }
                ] }
            ]
        } } } }
    });
    let calendar = c::parse(&payload).unwrap_or_default();
    let state = c::state(&calendar, c::MONTH_DAYS);
    json!({
        "headline": format!("{} · {}", state["total"], state["streak"]),
        "tone": if state["active"].as_u64().unwrap_or(0) > 0 { "good" } else { "secondary" },
        "icon": "calendar",
        "total": state["total"],
        "weeks": state["weeks"],
        "days": state["days"],
        "active": state["active"],
        "quiet": state["quiet"],
        "longestRun": state["longestRun"],
        "counted": state["counted"],
        "busiest": state["busiest"],
        "levels": state["levels"],
        "monthDays": c::MONTH_DAYS,
        "yearWeeks": c::YEAR_WEEKS,
        "firstLevel": c::level_label(1),
        "topLevel": c::level_label(4),
        "line": state["line"],
        "summary": c::summary(&calendar, &c::last_days(&calendar, c::MONTH_DAYS)),
    })
}

/// What changed between two GitHub polls, from Coucou's GitHubPulse.
fn pulse_events_view() -> Value {
    use crate::bdots_pulse_events as p;

    let pr = |id: &str, ci: &str, sha: &str| p::Pulse {
        id: id.to_owned(),
        repo: id.split('#').next().unwrap_or("").to_owned(),
        ci: ci.to_owned(),
        review: "unknown".to_owned(),
        head_sha: Some(sha.to_owned()),
    };
    let old = p::Snapshot {
        mine: vec![pr("edwin/codync#412", "pending", "a1")],
        to_review: Vec::new(),
        main: vec![p::RepoCi {
            repo: "edwin/codync".to_owned(),
            ci: "success".to_owned(),
            head_sha: Some("a1".to_owned()),
        }],
    };
    let new = p::Snapshot {
        mine: vec![pr("edwin/codync#412", "failure", "a1")],
        to_review: vec![p::Pulse {
            id: "edwin/web#77".to_owned(),
            repo: "edwin/web".to_owned(),
            ci: "unknown".to_owned(),
            review: "pending".to_owned(),
            head_sha: None,
        }],
        main: vec![p::RepoCi {
            repo: "edwin/codync".to_owned(),
            ci: "failure".to_owned(),
            head_sha: Some("a2".to_owned()),
        }],
    };
    let raised = p::events(Some(&old), &new);
    let state = p::state(&new, Some(&old), Some(0), 30_000);
    json!({
        "headline": format!("{} · {}", raised.len(), state["alert"]["kind"]),
        "tone": if state["alert"]["kind"] == "ciFailed" || state["alert"]["kind"] == "mainFailed" { "attention" } else { "accent" },
        "icon": "arrow.triangle.branch",
        "mine": state["mine"],
        "review": state["review"],
        "branches": state["branches"],
        "pending": state["pending"],
        "stale": state["stale"],
        "events": state["events"],
        "alert": state["alert"],
        "kinds": p::EVENT_KINDS,
        "ciFailure": p::ci_state(Some("ERROR")),
        "ciPending": p::ci_state(Some("EXPECTED")),
        "reviewApproved": p::review_state(Some("APPROVED")),
        "failureWord": p::ci_label("failure"),
        "pendingWord": p::ci_label("pending"),
        "pollSeconds": p::STALE_AFTER_MS / 1_000,
        "firstPoll": p::events(None, &new).len(),
        "line": state["line"],
        "summary": p::summary(&new, raised.len()),
    })
}

/// Running a phone-written instruction on the Mac, from Coucou's InstructionRunner.
fn phone_instructions_view() -> Value {
    use crate::bdots_phone_instructions as p;

    let home = "/Users/edwin";
    let exists = vec!["/opt/homebrew/bin/claude".to_owned()];
    let state = p::state("add the tests", "abc123", home, &exists, 60_000, 0, Some(30_000));
    json!({
        "headline": format!("{} · {}", p::CLAUDE_PATHS.len(), state["poll"]),
        "tone": if state["refusal"].is_null() { "good" } else { "attention" },
        "icon": "iphone.and.arrow.forward",
        "executable": state["executable"],
        "expired": state["expired"],
        "refusal": state["refusal"],
        "poll": state["poll"],
        "arguments": state["arguments"],
        "pushes": p::pushes_working(Some(30_000), 60_000),
        "fastPoll": p::poll_interval(false) / 1_000,
        "slowPoll": p::poll_interval(true) / 1_000,
        "maxAge": p::MAX_AGE_MS / 60_000,
        "canRun": p::can_run(false, true, true, true),
        "noClaude": p::refusal(false, true, true, false),
        "tooOld": p::refusal(true, true, true, true),
        "popped": p::session_for_pill("integration_claude#2", Some("behind")),
        "plain": p::session_for_pill("integration_claude", Some("s1")),
        "folder": p::folder_for(Some("/Users/edwin/Codync"), Some("/etc")),
        "resume": p::RESUME_FLAG,
        "line": state["line"],
        "summary": p::summary(state["executable"].as_str(), true),
    })
}

/// The transcript of a noted call, from Coucou's NoteModels.
fn note_builder_view() -> Value {
    use crate::bdots_note_builder as n;

    let word = |text: &str, start: f64, end: f64| n::TimedWord { text: text.to_owned(), start, end };
    let mine = vec![word("hello", 0.0, 0.4), word("team", 0.5, 0.9)];
    let others = vec![
        word("hello", 0.0, 0.4),
        word("team", 0.5, 0.9),
        word("thanks", 2.0, 2.4),
        word("for", 2.5, 2.7),
        word("joining", 2.8, 3.4),
    ];
    let turns = vec![
        n::Turn { speaker: "a".to_owned(), start: 0.0, end: 4.0 },
        n::Turn { speaker: "frag".to_owned(), start: 4.2, end: 4.4 },
        n::Turn { speaker: "b".to_owned(), start: 10.0, end: 15.0 },
    ];
    let merged = n::merging_fragments(&turns);
    let (speakers, lines) = n::build(&mine, &others, &turns);
    let state = n::state(&speakers, &lines);
    let echo = n::removing_echo(
        &[n::NoteLine { speaker: "me".to_owned(), start: 0.0, end: 0.9, text: "hello team".to_owned() }],
        &[n::NoteLine { speaker: "a".to_owned(), start: 0.0, end: 0.9, text: "hello team".to_owned() }],
    );
    json!({
        "headline": format!("{} · {}", state["speakers"], state["lines"]),
        "tone": if lines.is_empty() { "secondary" } else { "accent" },
        "icon": "waveform.circle",
        "speakers": state["speakers"],
        "lines": state["lines"],
        "mine": state["mine"],
        "others": state["others"],
        "shares": state["shares"],
        "solid": n::solid_speakers(&turns),
        "merged": merged.iter().map(|turn| turn.speaker.clone()).collect::<Vec<String>>(),
        "echoRemoved": echo.is_empty(),
        "pauseSeconds": n::PAUSE_S,
        "maxLineSeconds": n::MAX_LINE_S,
        "meId": n::ME_ID,
        "speakersNamed": speakers.iter().map(|speaker| speaker.name.clone()).collect::<Vec<String>>(),
        "line": state["line"],
        "summary": n::summary(speakers.len(), &lines),
    })
}

/// A payment account's balance and charges, from Coucou's StripePoller.
fn stripe_balance_view() -> Value {
    use crate::bdots_stripe_balance as s;

    let buckets = json!({
        "available": [ { "currency": "usd", "amount": 128_450 }, { "currency": "eur", "amount": 2_500 } ],
        "pending": [ { "currency": "usd", "amount": 4_999 } ]
    });
    let charges = json!({ "data": [
        { "id": "ch_1", "amount": 4_999, "currency": "usd", "status": "succeeded", "created": 1_700_000_000u64, "description": "Pro plan" },
        { "id": "ch_2", "amount": 2_500, "currency": "eur", "status": "succeeded", "billing_details": { "name": "Ana" } },
        { "id": "ch_3", "amount": 900, "currency": "usd", "status": "pending" }
    ] });
    let state = s::state(&buckets, &charges);
    json!({
        "headline": format!("{} · {}", state["primary"], state["balances"].as_array().map_or(0, Vec::len)),
        "tone": if state["balances"].as_array().map_or(0, Vec::len) > 0 { "good" } else { "secondary" },
        "icon": "creditcard",
        "primary": state["primary"],
        "currencies": state["balances"].as_array().map_or(0, Vec::len),
        "charges": state["charges"].as_array().map_or(0, Vec::len),
        "firstCharge": state["charges"][0]["line"],
        "firstStatus": state["charges"][0]["status"],
        "secretKey": s::key_kind("sk_live_abc"),
        "publishableKey": s::key_kind("pk_live_abc"),
        "usable": s::is_usable_key("sk_live_abc"),
        "error401": s::error_text(401, ""),
        "error403": s::error_text(403, ""),
        "symbol": s::format_amount(1_500, "usd"),
        "noSymbol": s::format_amount(1_000, "chf"),
        "keep": s::KEEP_CHARGES,
        "poll": s::POLL_S,
        "line": state["line"],
        "summary": s::summary(&s::balances(&buckets), 3),
    })
}

/// The now-playing bar and its drag, from Coucou's NowPlayingViews.
fn now_playing_bar_view() -> Value {
    use crate::bdots_now_playing_bar as b;

    let playing = b::Bar::new(30.0, 120.0, true);
    let dragging = b::Bar { drag: Some(0.5), ..playing.clone() };
    let state = b::state(&playing, 50.0, false);
    json!({
        "headline": format!("{} · {}", state["elapsed"], state["left"]),
        "tone": if state["canSeek"] == true { "accent" } else { "secondary" },
        "icon": "play.slider",
        "fraction": state["fraction"],
        "elapsed": state["elapsed"],
        "left": state["left"],
        "dragging": state["dragging"],
        "canSeek": state["canSeek"],
        "height": state["height"],
        "knob": state["knob"],
        "volume": state["volume"],
        "glyph": state["glyph"],
        "dragFraction": b::fraction(&dragging),
        "dragElapsed": b::elapsed_label(&dragging),
        "seekHalf": b::seek_seconds(&playing, 0.5),
        "atHalf": b::fraction_at(50.0, 100.0),
        "idleHeight": b::BAR_IDLE_H,
        "activeHeight": b::BAR_ACTIVE_H,
        "volumeAt": b::volume_at(0.334),
        "long": crate::bdots_spotify::format_time(4_000.0),
        "line": state["line"],
        "summary": b::summary(&playing, 50.0),
    })
}

/// Dropping a file on a session and typing its path, from Coucou's SessionDrop.
fn clipboard_paste_view() -> Value {
    use crate::bdots_clipboard_paste as p;

    let files = vec!["/tmp/shot one.png".to_owned(), "/tmp/notes.pdf".to_owned()];
    let state = p::state(&files, Some("Claude Code"), true, true);
    let refused = p::state(&files, Some("Claude Code"), false, false);
    json!({
        "headline": format!("{} · {}", state["files"], state["outcome"]),
        "tone": if state["outcome"] == "typed" { "good" } else { "attention" },
        "icon": "doc.on.clipboard",
        "files": state["files"],
        "target": state["target"],
        "outcome": state["outcome"],
        "playsSound": state["playsSound"],
        "refusal": state["refusal"],
        "text": state["text"],
        "refusedOutcome": refused["outcome"],
        "refusedWhy": refused["refusal"],
        "noFiles": p::refusal(0, Some("x"), true),
        "noTarget": p::refusal(1, None, true),
        "restores": p::may_restore(7, 7),
        "keepsTheirs": p::may_restore(8, 7),
        "restoreMs": p::RESTORE_AFTER_MS,
        "waitMs": p::activate_wait(),
        "maxFiles": p::MAX_FILES,
        "truncated": p::is_truncated(&(0..12).map(|index| format!("/t/{index}")).collect::<Vec<_>>()),
        "closes": p::closes_after_drop(&p::Outcome::Typed),
        "line": state["line"],
        "summary": p::summary(&p::Outcome::Typed, files.len()),
    })
}

/// The inbox sweep for dropped files, from Coucou's FileDropView.
fn inbox_sweep_view() -> Value {
    use crate::bdots_inbox_sweep as s;

    const DAY: u64 = 24 * 60 * 60 * 1_000;
    let entries = vec![
        s::Entry::new("shot.png", 0),
        s::Entry::new(".env", 2 * DAY),
        s::Entry::new("notes.txt", 6 * DAY),
        s::Entry::new("fresh.pdf", 9 * DAY),
    ];
    let now = 9 * DAY;
    let state = s::state(&entries, now);
    json!({
        "headline": format!("{} · {}", state["entries"], s::KEEP_DAYS),
        "tone": if state["removing"].as_u64().unwrap_or(0) > 0 { "attention" } else { "good" },
        "icon": "tray.full",
        "entries": state["entries"],
        "kept": state["kept"],
        "removing": state["removing"],
        "hidden": state["hidden"],
        "keepDays": s::KEEP_DAYS,
        "keepMs": s::KEEP_MS,
        "hiddenSwept": s::is_hidden(".env"),
        "staleAfter": s::is_stale(&s::Entry::new("x", 0), s::KEEP_MS + 1),
        "freshStamp": !s::is_stale(&s::Entry::new("old", s::landed_stamp(now)), now),
        "animationMs": s::DROP_ANIMATION_MS,
        "progressAt": s::progress_start(0),
        "growAt": s::grow_back_at(0),
        "line": state["line"],
        "summary": s::summary(&entries, now),
    })
}

/// Coin prices and their 24 h change, from Coucou's CryptoController.
fn crypto_quotes_view() -> Value {
    use crate::bdots_crypto_quotes as c;

    let quotes = vec![
        c::Quote { symbol: "BTC".to_owned(), price: 42_100.0, open_24h: 41_130.0, spark: vec![1.0, 2.0, 3.0] },
        c::Quote { symbol: "ETH".to_owned(), price: 2_240.5, open_24h: 2_310.0, spark: Vec::new() },
        c::Quote { symbol: "SOL".to_owned(), price: 98.2, open_24h: 98.2, spark: Vec::new() },
    ];
    let state = c::state(&quotes, "Coinbase", "EUR", Some("ETH"));
    let ticker = json!({ "last": "102.5", "open": 100.0 });
    let candles = json!([[3, 0, 0, 0, 30.0], [2, 0, 0, 0, 20.0], [1, 0, 0, 0, 10.0]]);
    json!({
        "headline": format!("{} · {}", state["coins"], state["exchange"]),
        "tone": if state["up"].as_u64().unwrap_or(0) > 0 { "good" } else { "secondary" },
        "icon": "chart.line.uptrend.xyaxis",
        "coins": state["coins"],
        "up": state["up"],
        "rows": state["rows"],
        "pairUsd": c::pair("OKX", "BTC", "USD"),
        "pairEur": c::pair("Coinbase", "BTC", "EUR"),
        "ticker": c::parse_ticker("Coinbase", &ticker),
        "candles": c::parse_candles("Coinbase", &candles),
        "parsed": c::parse_coins("btc, Eth;sol"),
        "alert": c::alert_percent(0.0),
        "big": c::price_label(1_234_567.0),
        "small": c::price_label(0.1234),
        "change": c::change_label(2.345),
        "exchange": c::EXCHANGES,
        "line": state["line"],
        "summary": c::summary(&quotes, "Coinbase", "EUR"),
    })
}

/// Balances from exchange accounts and wallets, from Coucou's PortfolioController.
fn portfolio_view() -> Value {
    use crate::bdots_portfolio as p;

    let holding = |symbol: &str, amount: f64, price: f64| p::Holding {
        symbol: symbol.to_owned(),
        amount,
        price,
        change_24h: Some(2.5),
    };
    let book = vec![holding("BTC", 0.5, 40_000.0), holding("ETH", 4.0, 2_000.0), holding("USDT", 8_000.0, 1.0)];
    let state = p::state(&book, 2);
    json!({
        "headline": format!("{} · {}", state["total"], state["holdings"]),
        "tone": if state["holdings"].as_u64().unwrap_or(0) > 0 { "good" } else { "secondary" },
        "icon": "chart.pie",
        "total": state["total"],
        "holdings": state["holdings"],
        "exchanges": state["exchanges"],
        "allocations": state["allocations"],
        "largest": state["largest"],
        "formatBig": p::format_value(36_000.0),
        "formatDust": p::format_value(0.1234),
        "amountSmall": p::format_amount(0.5),
        "coinbaseKey": p::key_label("Coinbase"),
        "coinbaseSecret": p::secret_label("Coinbase"),
        "okxPassphrase": p::needs_passphrase("OKX"),
        "prefix": p::keychain_prefix("Binance"),
        "ethChains": p::chains_for("ETH").len(),
        "btcChains": p::chains_for("BTC").len(),
        "change": p::change_label(Some(-0.4)),
        "exchangesList": p::EXCHANGES,
        "line": state["line"],
        "summary": p::summary(&book, 2),
    })
}

/// Searching turns and indexing them for Spotlight, from Coucou's SearchAndSpotlight.
fn spotlight_index_view() -> Value {
    use crate::bdots_spotlight_index as s;

    let turn = s::Turn {
        pill_id: "agent_claude".to_owned(),
        started_at: 1_700_000_000,
        agent: "Claude Code".to_owned(),
        project: "Codync".to_owned(),
        headline: "Fixed the build".to_owned(),
        answer: "Ran the tests and they pass.".to_owned(),
        files: vec!["main.rs".to_owned()],
        finished: true,
    };
    let turns = vec![turn.clone(), s::Turn { finished: false, ..turn.clone() }];
    let state = s::state(&turns, 1_700_000_001, true);
    let text = format!("{}needle{}", "a".repeat(60), "b".repeat(120));
    json!({
        "headline": format!("{} · {}", state["records"], s::EXPIRY_DAYS),
        "tone": if state["records"].as_u64().unwrap_or(0) > 0 { "good" } else { "secondary" },
        "icon": "magnifyingglass.circle",
        "records": state["records"],
        "expired": state["expired"],
        "enabled": state["enabled"],
        "domain": s::DOMAIN,
        "id": s::record_id("agent_claude", 1_700_000_000),
        "pill": s::pill_of("agent_claude|1700000000"),
        "title": s::title("Codync", "Claude Code"),
        "keywords": s::keywords("Claude Code", "Codync", &["main.rs".to_owned()]),
        "snippet": s::snippet(&text, "needle"),
        "short": s::snippet("the quick brown fox", "brown"),
        "description": s::description("Fixed the build", "Tests pass"),
        "expiryDays": s::EXPIRY_DAYS,
        "line": state["line"],
        "summary": s::summary(state["records"].as_u64().unwrap_or(0) as usize, 0, true),
    })
}

/// The turns a phone saw before the latest and today's tally, from Coucou's TurnArchive.
fn turn_archive_view() -> Value {
    use crate::bdots_turn_archive as a;

    const DAY: u64 = 86_400_000;
    let now = DAY + 3_600_000;
    let file = |path: &str, added: u64, removed: u64| a::FileChange { path: path.to_owned(), added, removed };
    let turn = |started: u64, ended: u64, files: Vec<a::FileChange>| a::Turn {
        pill_id: "agent_claude".to_owned(),
        started_at: started,
        ended_at: Some(ended),
        prompt: "do it".to_owned(),
        actions: Vec::new(),
        files,
    };
    let mut archive = a::Archive::new();
    let first = turn(DAY / 1_000 + 100, DAY / 1_000 + 200, vec![file("a.rs", 10, 2), file("a.rs", 3, 0)]);
    archive.update(None, &first, now);
    let second = turn(DAY / 1_000 + 300, DAY / 1_000 + 400, vec![file("b.rs", 5, 1)]);
    archive.update(Some(&first), &second, now);
    let state = a::state(&archive, now);
    json!({
        "headline": format!("{} · {}", state["turns"], state["kept"]),
        "tone": if state["turns"].as_u64().unwrap_or(0) > 0 { "good" } else { "secondary" },
        "icon": "archivebox",
        "turns": state["turns"],
        "files": state["files"],
        "added": state["added"],
        "removed": state["removed"],
        "sessions": state["sessions"],
        "kept": state["kept"],
        "pastFirst": archive.of("agent_claude").first().map(|turn| turn.started_at),
        "lines": a::lines_label(state["added"].as_u64().unwrap_or(0), state["removed"].as_u64().unwrap_or(0)),
        "todayMidnight": a::midnights(now),
        "hasContent": first.has_content(),
        "emptyTurn": a::Turn::new("p", 1).has_content(),
        "line": state["line"],
        "summary": a::summary(&archive, now),
    })
}

/// The glow behind a session, from Coucou's AppleStyle.
fn agent_backdrop_view() -> Value {
    use crate::bdots_agent_backdrop as b;

    let state = b::state("#8B5CF6", 12.0);
    let dull = b::state("#FFFFFF", 0.0);
    json!({
        "headline": format!("{} · {}", state["glow"], state["drifting"]),
        "tone": if state["dull"] == true { "secondary" } else { "accent" },
        "icon": "circle.hexagongrid",
        "glow": state["glow"],
        "dull": state["dull"],
        "points": state["points"],
        "drifting": state["drifting"],
        "frameMs": state["frameMs"],
        "whiteGlow": dull["glow"],
        "redGlow": b::glow_hex("#FF0000"),
        "badGlow": b::glow_hex("nothex"),
        "center": b::center(0.0),
        "drift": (b::drift(0.0) * 1_000.0).round() / 1_000.0,
        "wrapped": b::wrapped(3_601.0),
        "alphas": b::ALPHAS,
        "grid": b::GRID,
        "line": state["line"],
        "summary": b::summary("#8B5CF6"),
    })
}

/// A service seen up close on the phone, from Coucou's ServiceDetail.
fn service_detail_view() -> Value {
    use crate::bdots_service_detail as s;

    let merge = s::Action {
        kind: "github.merge".to_owned(),
        title: "Merge".to_owned(),
        symbol: "arrow.triangle.merge".to_owned(),
        target: "edwin/codync#412".to_owned(),
        destructive: true,
        confirm: Some("This merges the pull request.".to_owned()),
    };
    let redeploy = s::Action::plain("vercel.redeploy", "dep_1");
    let offered = vec![merge.clone(), redeploy.clone()];
    let sections = vec![s::Section {
        title: "Deployments".to_owned(),
        items: vec![s::Item {
            title: "main".to_owned(),
            subtitle: "2 minutes ago".to_owned(),
            tone: "ok".to_owned(),
            badge: Some("Production".to_owned()),
            actions: offered.clone(),
        }],
        footer: Some("Read a minute ago".to_owned()),
    }];
    let state = s::state(&sections, "ok", None, Some(0), 1_000);
    json!({
        "headline": format!("{} · {}", state["label"], state["sections"]),
        "tone": if state["tone"] == "error" { "attention" } else { "good" },
        "icon": "square.stack.3d.up",
        "toneName": state["tone"],
        "label": state["label"],
        "colour": state["colour"],
        "face": state["face"],
        "known": state["known"],
        "sections": state["sections"],
        "confirmFirst": state["confirmFirst"],
        "result": state["result"],
        "record": s::record_name("integration_vercel"),
        "pill": s::pill_of("detail-integration_vercel"),
        "offered": s::is_offered(&offered, &redeploy),
        "wrongTarget": s::is_offered(&offered, &s::Action::plain("vercel.redeploy", "dep_2")),
        "confirm": s::confirm_text(&merge),
        "plainRuns": s::confirm_text(&redeploy),
        "resultLine": s::result_line(true, "Merged"),
        "bannerFor": s::RESULT_BANNER_MS / 60_000,
        "line": state["line"],
        "summary": s::summary(&sections, "ok"),
    })
}

/// What the phone shows for one service, from Coucou's ServiceSnapshot.
fn service_snapshot_view() -> Value {
    use crate::bdots_service_snapshot as s;

    let previous = vec![
        s::Snapshot::new("integration_github", "ok", "2 pull requests", "CI passing", 1_000),
        s::Snapshot::new("integration_notion", "ok", "5 pages", "just edited", 1_000),
    ];
    let fresh = vec![
        s::Snapshot::new("integration_github", "error", "2 pull requests", "CI failing on main", 9_000),
        s::Snapshot::new("integration_stripe", "ok", "Balance 1 240 EUR", "read a minute ago", 9_000),
    ];
    let writes = s::changed(&previous, &fresh);
    let gone = s::deletions(&previous, &fresh);
    let state = s::state(&fresh);
    json!({
        "headline": format!("{} · {}", state["connected"], state["services"]),
        "tone": if state["warnings"].as_u64().unwrap_or(0) > 0 { "attention" } else { "good" },
        "icon": "square.stack.3d.up.fill",
        "connected": state["connected"],
        "services": state["services"],
        "warnings": state["warnings"],
        "rows": state["rows"],
        "writes": writes.len(),
        "deleted": gone,
        "record": s::record_name("integration_github"),
        "pill": s::pill_of("service-integration_github"),
        "phone": s::is_phone_service("integration_github"),
        "session": s::is_session("agent_codex"),
        "notConnected": s::NOT_CONNECTED,
        "line": state["line"],
        "summary": s::summary(&fresh),
    })
}

/// The phone's notifications for what happens on the Mac, from Coucou's AgentNotifier.
fn phone_notify_view() -> Value {
    use crate::bdots_phone_notify as n;

    let events = [("finished", false), ("question", true), ("failed", false)];
    let quiet = n::is_quiet(true, n::QUIET_FROM, n::QUIET_TO, 23 * 60);
    let state = n::state(&events, quiet, true);
    json!({
        "headline": format!("{} · {}", state["announced"], state["silenced"]),
        "tone": if quiet { "secondary" } else { "accent" },
        "icon": "bell.badge",
        "quiet": quiet,
        "announced": state["announced"],
        "silenced": state["silenced"],
        "waiting": state["waiting"],
        "notifyDone": n::notify_done(None),
        "mochiSounds": n::mochi_sounds(None),
        "fresh": n::FRESH_MS / 60_000,
        "quietFrom": n::QUIET_FROM / 60,
        "quietTo": n::QUIET_TO / 60,
        "question": n::question_category("abcdef1234567890xyz", 1, false, 3),
        "answeredInApp": n::question_category("abc", 2, false, 2),
        "pick": n::pick_id(2),
        "picked": n::pick_of("COUCOU_PICK_2"),
        "event": n::event_of(Some("working"), "finished", "", 0, 1_000),
        "repeat": n::event_of(Some("finished"), "finished", "", 0, 1_000),
        "kept": n::kept_categories(&["a".to_owned(), "b".to_owned(), "c".to_owned()], "d"),
        "approval": n::APPROVAL_CATEGORY,
        "line": state["line"],
        "summary": n::summary(state["announced"].as_u64().unwrap_or(0) as usize, state["silenced"].as_u64().unwrap_or(0) as usize, quiet),
    })
}

/// The Live Activity on the Lock Screen, from Coucou's MochiLiveActivity.
fn live_activity_view() -> Value {
    use crate::bdots_live_activity as a;

    let mut state = a::State::working("Claude Code", 4);
    state.step_index = 1;
    state.status = "Running the tests".to_owned();
    state.since = Some(1_700_000_000_000);
    state.others = 2;
    let view = a::state_view(&state);
    let mut waiting = a::State::working("Claude Code", 0);
    waiting.tone = "waiting".to_owned();
    waiting.approval = Some("fp_1".to_owned());
    let waiting_view = a::state_view(&waiting);
    json!({
        "headline": format!("{} · {}", view["compact"], view["colour"]),
        "tone": if view["active"] == true { "accent" } else { "secondary" },
        "icon": "dynamic.island",
        "toneName": view["tone"],
        "colour": view["colour"],
        "compact": view["compact"],
        "active": view["active"],
        "bar": view["bar"],
        "approval": view["approval"],
        "timer": view["timer"],
        "others": view["others"],
        "waitingCompact": waiting_view["compact"],
        "approvalWaiting": waiting_view["approval"],
        "maxSteps": a::MAX_STEPS,
        "steps": a::bar_steps(40),
        "doneText": a::compact_text("done", 0, 3),
        "questionText": a::compact_text("question", 0, 3),
        "quietText": a::QUIET_TEXT,
        "line": view["line"],
        "summary": a::summary(&state),
    })
}

/// Who writes the summary of a call, from Coucou's NoteTaker.
fn note_summary_view() -> Value {
    use crate::bdots_note_summary as s;

    let long = "word ".repeat(s::APPLE_SPLIT_ABOVE + 1);
    let state = s::state("apple", &long);
    json!({
        "headline": format!("{} · {}", state["label"], state["parts"]),
        "tone": if state["writes"] == true { "good" } else { "secondary" },
        "icon": "text.bubble",
        "engine": state["engine"],
        "label": state["label"],
        "known": state["known"],
        "writes": state["writes"],
        "words": state["words"],
        "parts": state["parts"],
        "split": state["split"],
        "engines": s::ENGINES,
        "labels": s::ENGINE_LABELS.iter().map(|(engine, label)| json!({ "engine": engine, "label": label })).collect::<Vec<Value>>(),
        "fallback": s::engine_of(Some("gpt")),
        "person": s::person_name(3),
        "limit": s::TRANSCRIPT_MAX,
        "tokens": s::CLAUDE_TOKENS,
        "partSize": s::APPLE_PART,
        "shape": s::summary_shape(),
        "line": state["line"],
        "summary": s::summary("apple", &long),
    })
}

/// Fixing the speech recognition in a transcript, from Coucou's NoteModels.
fn note_correct_view() -> Value {
    use crate::bdots_note_correct as c;

    let lines = vec![
        c::Line { speaker: "Person 2".to_owned(), text: "UG charging is slow".to_owned(), raw: None },
        c::Line { speaker: "me".to_owned(), text: "noted".to_owned(), raw: None },
    ];
    let correction = c::Correction {
        lines: vec![(0, "EV charging is slow".to_owned())],
        speakers: vec![("Person 2".to_owned(), "Pratap".to_owned())],
    };
    let (out, fixed) = c::applying(&lines, &correction, |n| format!("Person {n}"));
    let reply = "{\"lines\": {\"12\": \"EV charging\"}, \"speakers\": {\"Person 2\": \"Pratap\"}}";
    let state = c::state(&lines, fixed, &correction);
    json!({
        "headline": format!("{} · {}", state["fixed"], state["lines"]),
        "tone": if fixed > 0 { "good" } else { "secondary" },
        "icon": "text.badge.checkmark",
        "lines": state["lines"],
        "fixed": state["fixed"],
        "batches": state["batches"],
        "names": state["names"],
        "fixable": state["fixable"],
        "parsed": c::parse_correction(reply),
        "plausible": c::plausible_fix("UG charging is slow", "EV charging is slow"),
        "rewrite": c::plausible_fix("UG charging is slow", "We should call the client tomorrow"),
        "distance": c::edit_distance("kitten", "sitting"),
        "terms": c::new_terms("UG charging", "EV charging in Elementor"),
        "raw": out[0].raw,
        "named": c::may_rename("Person 2", |n| format!("Person {n}")),
        "given": c::may_rename("Pratap", |n| format!("Person {n}")),
        "batch": c::BATCH_WORDS,
        "tokens": c::MAX_TOKENS,
        "line": state["line"],
        "summary": c::summary(fixed, lines.len(), correction.speakers.len()),
    })
}

/// The dictation history, grouped by day, from Coucou's FlowHubHome.
fn flow_history_view() -> Value {
    use crate::bdots_flow_history as h;

    const DAY: u64 = 86_400_000;
    let now = 20_000 * DAY;
    let entries = vec![
        h::Entry { at: now - 3_600_000, text: "Send the report to Ana".to_owned(), app: Some("Mail".to_owned()) },
        h::Entry { at: now - 7_200_000, text: "Buy milk".to_owned(), app: None },
        h::Entry { at: now - DAY, text: "Call the plumber".to_owned(), app: Some("Notes".to_owned()) },
    ];
    let state = h::state(&entries, now);
    let days = h::grouped(&entries);
    json!({
        "headline": format!("{} · {}", state["days"], state["entries"]),
        "tone": if state["entries"].as_u64().unwrap_or(0) > 0 { "accent" } else { "secondary" },
        "icon": "clock.arrow.circlepath",
        "days": state["days"],
        "entries": state["entries"],
        "today": state["today"],
        "titles": state["titles"],
        "todayTitle": h::day_title(now - 1_000, now),
        "yesterdayTitle": h::day_title(now - DAY, now),
        "olderTitle": h::day_title(now - 2 * DAY, now),
        "found": h::matching(&entries, "milk").len(),
        "firstLine": h::entry_line(&entries[0]),
        "words": h::total_words(&days),
        "dayKey": h::day_key(now),
        "apart": h::days_apart(now - DAY, now),
        "line": state["line"],
        "summary": h::summary(&days, now),
    })
}

/// When a dictation's clean-up is believable, from Coucou's FlowCleanup.
fn dictation_cleanup_view() -> Value {
    use crate::bdots_dictation_cleanup as c;

    let said = "um so I think we should maybe call the client tomorrow";
    let cleaned = "So I think we should call the client tomorrow.";
    let state = c::state(said, cleaned, false);
    let words = ["Codync".to_owned(), "Fernet".to_owned()];
    json!({
        "headline": format!("{} words → {}", state["said"], state["cleaned"]),
        "tone": if state["believed"] == true { "good" } else { "warning" },
        "icon": "wand.and.stars",
        "said": state["said"],
        "cleaned": state["cleaned"],
        "growth": state["growth"],
        "believed": state["believed"],
        "transform": state["transform"],
        "sections": state["sections"],
        "model": c::MODEL,
        "timeout": c::TIMEOUT,
        "toolStart": c::TOOL_START,
        "unwrapped": c::unwrap_reply("<dictation>\nHello there\n</dictation>"),
        "tagged": c::tagged("Hello there"),
        "tone2": c::tone_line("polished"),
        "app": c::app_line(Some("Mail")),
        "wordLine": c::words_line(&words),
        "fillerOnly": c::removed_only_by_fillers("um the report", "the report"),
        "cleanSystem": c::clean_system("natural", Some("Notes"), &words),
        "promptSystem": c::transform_system("natural", None, &words),
        "line": state["line"],
        "summary": c::summary(said, cleaned, true),
    })
}

/// The words-per-day bars of the statistics page, from Coucou's FlowHubInsights.
fn insight_bars_view() -> Value {
    use crate::bdots_insight_bars as b;

    const DAY: u64 = 86_400_000;
    let today = 20_000 * DAY;
    let series: Vec<(u64, usize)> =
        (0..30).map(|index| (today - (29 - index as u64) * DAY, ((index * 37) % 120) as usize)).collect();
    let apps = vec![
        ("Mail".to_owned(), 1_200u64),
        ("Notes".to_owned(), 640),
        ("Cursor".to_owned(), 300),
        ("Slack".to_owned(), 120),
        ("Terminal".to_owned(), 80),
        ("Safari".to_owned(), 40),
        ("Other".to_owned(), 20),
    ];
    let week: Vec<(u64, usize)> = series[23..].to_vec();
    let state = b::state(&series, &apps);
    json!({
        "headline": format!("{} · {}", state["days"], state["line"]),
        "tone": if state["quiet"].as_u64().unwrap_or(0) == 0 { "good" } else { "accent" },
        "icon": "chart.bar",
        "days": state["days"],
        "wide": state["wide"],
        "spacing": state["spacing"],
        "labelEvery": state["labelEvery"],
        "labels": state["labels"],
        "heights": state["heights"],
        "peak": state["peak"],
        "quiet": state["quiet"],
        "apps": state["apps"],
        "hasApps": state["hasApps"],
        "weekWide": b::is_wide(week.len()),
        "weekTone": b::bar_tone(6, 7),
        "weekLabel": b::day_label(week[0].0, false),
        "dayNumber": b::day_label(week[0].0, true),
        "firstHeight": b::bar_height(week[0].1, b::bar_top(&week), 200.0),
        "appsLine": b::apps_line(&apps),
        "top": b::bar_top(&series),
        "line": state["line"],
        "summary": b::summary(&series),
    })
}

/// The dictation settings and per-app styles, from Coucou's FlowStore.
fn flow_settings_view() -> Value {
    use crate::bdots_flow_settings as s;

    let styles = s::default_app_styles();
    let state = s::state("parakeet", "natural", s::HISTORY_DEFAULT, &styles);
    let now = 20_000 * s::DAY_MS;
    json!({
        "headline": format!("{} · {}", state["engine"], state["history"]),
        "tone": if state["kept"] == true { "good" } else { "warning" },
        "icon": "gearshape.2",
        "engine": state["engine"],
        "known": state["known"],
        "style": state["style"],
        "days": state["days"],
        "kept": state["kept"],
        "forever": state["forever"],
        "history": state["history"],
        "apps": state["apps"],
        "styles": state["styles"],
        "engines": s::ENGINES,
        "keys": {
            "engine": s::ENGINE_KEY,
            "history": s::HISTORY_KEY,
            "cleanup": s::CLEANUP_KEY,
            "prompt": s::PROMPT_KEY,
            "translate": s::TRANSLATE_KEY,
            "style": s::STYLE_KEY,
        },
        "fallbackEngine": s::engine_of(Some("whisper")),
        "fallbackStyle": s::stored_style(Some("fancy")),
        "mail": s::style_for(Some("com.apple.mail"), &styles, "natural"),
        "unknownApp": s::style_for(Some("com.example.app"), &styles, "natural"),
        "mailLine": s::app_style_line(&styles[0]),
        "neverLabel": s::history_label(s::HISTORY_NEVER),
        "foreverLabel": s::history_label(s::HISTORY_FOREVER),
        "cutoff": s::cutoff(1, now),
        "keptToday": s::kept(now, 1, now),
        "translate": s::translate_line("es"),
        "line": state["line"],
        "summary": s::summary("parakeet", "natural", s::HISTORY_DEFAULT, styles.len()),
    })
}

/// The words, replacements and snippets of the dictionary, from Coucou's FlowStore.
fn flow_dictionary_view() -> Value {
    use crate::bdots_flow_dictionary as d;

    let words = vec!["Codync".to_owned(), "Fernet".to_owned()];
    let replacements = vec![
        d::Replacement { from: "cloud code".to_owned(), to: "Claude Code".to_owned() },
        d::Replacement { from: "vs code".to_owned(), to: "Visual Studio Code".to_owned() },
    ];
    let snippets = vec![d::Snippet { trigger: "ma signature".to_owned(), text: "Belle journée,\nLouis".to_owned() }];
    let state = d::state(&words, &replacements, &snippets);
    json!({
        "headline": format!("{} · {}", state["words"], state["snippets"]),
        "tone": state["tone"],
        "icon": "character.book.closed",
        "words": state["words"],
        "replacements": state["replacements"],
        "snippets": state["snippets"],
        "useful": state["useful"],
        "latestWord": state["latestWord"],
        "lastReplacement": state["lastReplacement"],
        "lastSnippet": state["lastSnippet"],
        "files": {
            "folder": d::FOLDER,
            "words": d::WORDS_FILE,
            "history": d::HISTORY_FILE,
            "stats": d::STATS_FILE,
            "snippets": d::SNIPPETS_FILE,
            "styles": d::STYLES_FILE,
        },
        "duplicate": d::add_word(&words, "CODYNC"),
        "added": d::add_word(&words, "Supabase"),
        "replaced": d::add_replacement(&replacements, "CLOUD CODE", "Claude Code CLI"),
        "found": d::replacement_for(&replacements, "VS Code").map(d::replacement_line),
        "preview": d::snippet_preview(&snippets[0].text),
        "snippetLine": d::snippet_line(&snippets[0]),
        "usefulAtZero": d::is_useful(0, 0, 0),
        "line": state["line"],
        "summary": d::summary(&words, &replacements, &snippets),
    })
}

/// The walkers of the Mochi troupe, from Coucou's FlowHubMochis.
fn mochi_troupe_view() -> Value {
    use crate::bdots_mochi_troupe as m;

    let walkers = vec![
        m::Walker { size: 40.0, start: 0.2, roams: true },
        m::Walker { size: 28.0, start: 0.5, roams: true },
        m::Walker { size: 52.0, start: 0.8, roams: false },
    ];
    let state = m::state(&walkers, 20.0);
    json!({
        "headline": format!("{} · {}", state["walkers"], state["roaming"]),
        "tone": if state["roaming"].as_u64().unwrap_or(0) > 0 { "accent" } else { "secondary" },
        "icon": "figure.walk",
        "walkers": state["walkers"],
        "roaming": state["roaming"],
        "line": state["line"],
        "order": state["order"],
        "smallest": state["smallest"],
        "largest": state["largest"],
        "hello": state["hello"],
        "range": [m::RANGE.0, m::RANGE.1],
        "speed": [m::SPEED.0, m::SPEED.1],
        "rest": [m::REST.0, m::REST.1],
        "stepMax": m::STEP_MAX_S,
        "meet": m::MEET_DISTANCE,
        "helloEvery": m::HELLO_EVERY_S,
        "pokeShare": m::POKE_SHARE,
        "liftShare": m::LIFT_SHARE,
        "drawX": m::x_position(0.5, 40.0, 400.0),
        "shadow": m::shadow_opacity(0.0, 40.0),
        "moved": m::moved(0.5, 0.9, 0.08, 0.25),
        "poked": m::poked(10.0, 40.0),
        "summary": m::summary(&walkers),
    })
}

/// The pill's shape and its dots, from Coucou's FlowPill.
fn pill_frame_view() -> Value {
    use crate::bdots_pill_frame as p;

    let announcement = p::Announcement {
        symbol: "checkmark.circle.fill".to_owned(),
        tint: "#34D399".to_owned(),
        text: "The notes are ready".to_owned(),
        action: Some("Open".to_owned()),
        quote: None,
    };
    let state = p::state("listening", "bottom", Some(&announcement));
    let count = crate::bdots_dictation_keys::BANDS.0;
    let values = vec![0.0; count];
    let frame = p::smooth_frame(&values, Some(&vec![0.8; count]), false, 2.0, 1.0 / 60.0);
    json!({
        "headline": format!("{} · {}", state["phase"], state["edge"]),
        "tone": if state["active"] == true { "accent" } else { "secondary" },
        "icon": "capsule.portrait",
        "phase": state["phase"],
        "active": state["active"],
        "edge": state["edge"],
        "vertical": state["vertical"],
        "width": state["width"],
        "height": state["height"],
        "panelWidth": state["panelWidth"],
        "panelHeight": state["panelHeight"],
        "bars": state["bars"],
        "announcement": state["announcement"],
        "phases": p::PHASES,
        "edges": p::EDGES,
        "resting": [p::RESTING.0, p::RESTING.1],
        "open": [p::OPEN.0, p::OPEN.1],
        "barsLength": p::bars_length(),
        "barTop": p::bar_height(1.0),
        "messageWidth": p::message_width(120.0),
        "quoteWidth": p::quote_width(10.0),
        "thinking": p::think_goal(0.4, 2),
        "frame": frame,
        "line": p::announcement_line(&announcement),
        "summary": p::summary("listening", "bottom", count),
    })
}

/// The speech model's download row, from Coucou's Parakeet and HubRecognitionSettings.
fn model_download_view() -> Value {
    use crate::bdots_model_download as m;

    let downloading = m::Download { state: "downloading".to_owned(), fraction: Some(0.426), error: None };
    let failed = m::Download { state: "failed".to_owned(), fraction: None, error: Some("no network".to_owned()) };
    let view = m::view(&downloading);
    json!({
        "headline": format!("{} · {}", view["label"], view["percent"]),
        "tone": view["tone"],
        "icon": view["icon"],
        "state": view["state"],
        "known": view["known"],
        "label": view["label"],
        "action": view["action"],
        "ready": view["ready"],
        "needs": view["needs"],
        "percent": view["percent"],
        "error": view["error"],
        "languages": view["languages"],
        "model": m::MODEL,
        "states": m::MODEL_STATES,
        "labels": m::LABELS.iter().map(|(state, label)| json!({ "state": state, "label": label })).collect::<Vec<Value>>(),
        "actions": m::ACTIONS.iter().map(|(state, action)| json!({ "state": state, "action": action })).collect::<Vec<Value>>(),
        "failedLine": m::failure_line("no network"),
        "unknownState": m::download_state(&json!({"state": "paused"})),
        "readyLabel": m::download_line("ready", None),
        "fallback": m::model_fallback_line("missing", "parakeet"),
        "fallbackApple": m::model_fallback_line("missing", "apple"),
        "line": view["line"],
        "summary": m::summary(&downloading),
        "failedSummary": m::summary(&failed),
    })
}

/// The languages a dictation can be pasted in, from Coucou's FlowLanguages.
fn flow_languages_view() -> Value {
    use crate::bdots_flow_languages as l;

    let state = l::state(Some("fr-CA"));
    json!({
        "headline": format!("{} · {}", state["chosen"], state["languages"]),
        "tone": if state["known"] == true { "good" } else { "secondary" },
        "icon": "globe",
        "chosen": state["chosen"],
        "known": state["known"],
        "languages": state["languages"],
        "variants": state["variants"],
        "hints": state["hints"],
        "chosenHint": state["chosenHint"],
        "family": state["family"],
        "asSpoken": l::AS_SPOKEN,
        "englishName": l::english_name("en-GB"),
        "base": l::base("pt-BR"),
        "subtag": l::subtag("zh-Hans"),
        "variant": l::is_variant("nl-BE"),
        "same": l::same_language("en-GB", "en-US"),
        "englishFamily": l::family("en-GB").len(),
        "sortedFirst": l::sorted_codes().first(),
        "unknown": l::select(Some("en-XX")),
        "none": l::selection_line(None),
        "hintTr": l::hint_line("tr"),
        "line": state["line"],
        "summary": l::summary(Some("fr-CA"), state["hints"].as_u64().unwrap_or(0) as usize),
    })
}

/// A spoken mail request, from Coucou's VoiceQuery.
fn voice_mail_view() -> Value {
    use crate::bdots_voice_mail as m;

    let request =
        m::mail("envoie le fichier goku point png a tana en objet voila en description regarde").unwrap_or_default();
    let view = m::view(&request);
    let addressed = m::mail("send an email to tana@gmail.com").unwrap_or_default();
    json!({
        "headline": format!("{} · {}", view["recipient"], if view["attach"] == true { "file" } else { "mail" }),
        "tone": if view["guided"] == true { "warning" } else { "good" },
        "icon": "envelope",
        "recipient": view["recipient"],
        "file": view["file"],
        "folder": view["folder"],
        "subject": view["subject"],
        "body": view["body"],
        "instruction": view["instruction"],
        "guided": view["guided"],
        "attach": view["attach"],
        "addressed": addressed.recipient,
        "email": m::spoken_email("tana arobase gmail point com"),
        "spelled": m::is_spelled_email(&["tana", "at", "gmail", "dot", "com"]),
        "folderOf": m::folder_of("telechargements"),
        "subjectAnswer": m::subject_answer("l'objet c'est Voila"),
        "recipientAnswer": m::recipient_answer("c'est Tana"),
        "repeated": m::collapse_repeat("Paul Dupont Paul Dupont"),
        "candidates": m::contact_candidates("le pote Enzo"),
        "french": m::looks_french("l'image est prete"),
        "simple": m::simple_mail("l'image est prete"),
        "attachment": m::attachment_answer("oui, Goku.png"),
        "summary": m::summary(&request),
    })
}

/// The topic of a spoken question, from Coucou's VoiceQuery.
fn voice_topics_view() -> Value {
    use crate::bdots_voice_topics as t;

    let github = t::view("combien d etoiles sur GitHub ?");
    let weather = t::view("meteo demain ?");
    let command = t::view("ajoute GitHub");
    json!({
        "headline": format!("{} · {}", github["label"], t::TOPICS.len()),
        "tone": if github["known"] == true { "good" } else { "secondary" },
        "icon": "questionmark.bubble",
        "question": github["question"],
        "action": github["action"],
        "topic": github["topic"],
        "label": github["label"],
        "known": github["known"],
        "weather": github["weather"],
        "when": github["when"],
        "plan": github["plan"],
        "planKind": github["planKind"],
        "service": github["service"],
        "topics": t::TOPICS,
        "labels": t::TOPIC_LABELS.iter().map(|(topic, label)| json!({ "topic": topic, "label": label })).collect::<Vec<Value>>(),
        "weatherTopic": weather["topic"],
        "weatherWhen": weather["when"],
        "commandTopic": command["topic"],
        "commandLine": command["line"],
        "codexPlan": t::topic_of("combien me reste t il de quota Codex ?"),
        "sentMail": t::topic_of("combien de mails envoyes ?"),
        "music": t::topic_of("quelle chanson passe ?"),
        "pills": t::topic_of("combien de pilules ?"),
        "namedOnly": t::named_topic("mon deploiement Vercel est pret"),
        "isService": t::is_service("vercel"),
        "planKindOf": t::plan_kind("claudePlan"),
        "line": github["line"],
        "summary": t::summary(github["topic"].as_str()),
    })
}

/// The spoken answer to a question, from Coucou's VoiceAnswer.
fn voice_answer_view() -> Value {
    use crate::bdots_voice_answer as a;

    let mut snapshot = a::Snapshot::default();
    snapshot.stripe_balance = Some("1 240,00 €".to_owned());
    snapshot.stripe_today = Some("98,00 €".to_owned());
    snapshot.stripe_today_count = 2;
    snapshot.stars = Some(12);
    snapshot.repos = Some(4);
    snapshot.open_prs = 2;
    snapshot.failing_prs = 1;
    snapshot.weather =
        Some(a::Weather { city: "Annecy".to_owned(), now_temp: Some(12), code: 61, min: 8, max: 15, rain: Some(70) });
    snapshot.sessions = vec![
        ("alpha".to_owned(), "working".to_owned(), Some("running the tests".to_owned())),
        ("beta".to_owned(), "idle".to_owned(), None),
    ];
    let state = a::view("stripe", &snapshot, false);
    json!({
        "headline": format!("{} · {}", state["service"], state["sessions"]),
        "tone": if snapshot.configured { "good" } else { "warning" },
        "icon": "waveform.and.mic",
        "topic": state["topic"],
        "service": state["service"],
        "configured": state["configured"],
        "french": state["french"],
        "sessions": state["sessions"],
        "services": a::SERVICE_NAMES.iter().map(|(topic, name)| json!({ "topic": topic, "name": name })).collect::<Vec<Value>>(),
        "stripe": a::stripe_answer(&snapshot, false),
        "github": a::github_answer(&snapshot, false),
        "agents": a::agents_answer(&snapshot, false),
        "weather": a::weather_answer("weatherToday", &snapshot, true),
        "notConnected": a::not_connected("vercel", false),
        "stateText": a::session_text("ratelimit", true),
        "weatherText": a::weather_text(95, false),
        "plural": a::plural(2, "payment", "payments"),
        "line": state["line"],
        "summary": a::summary("stripe", &snapshot, false),
    })
}

/// The voice preferences and permissions, from Coucou's VoiceSettings.
fn voice_settings_view() -> Value {
    use crate::bdots_voice_settings as v;

    let state = v::view("fr", "auto", "system", "female", 1.2, "granted", "granted");
    json!({
        "headline": format!("{} · {}", state["language"], state["engine"]),
        "tone": if state["allowed"] == true { "good" } else { "warning" },
        "icon": "speaker.wave.2",
        "language": state["language"],
        "locale": state["locale"],
        "french": state["french"],
        "listen": state["listen"],
        "engine": state["engine"],
        "gender": state["gender"],
        "rate": state["rate"],
        "pitch": state["pitch"],
        "mic": state["mic"],
        "speech": state["speech"],
        "allowed": state["allowed"],
        "keys": v::KEYS.iter().map(|(name, stored)| json!({ "name": name, "key": stored })).collect::<Vec<Value>>(),
        "engines": v::ENGINES,
        "answers": v::ANSWERS,
        "listens": v::LISTENS,
        "frenchLocale": v::answer_locale("fr"),
        "unknownLanguage": v::answer_language_of(Some("de")),
        "unknownListen": v::listen_language_of(Some("de")),
        "malePitch": v::clamp_pitch(0.0, "male"),
        "clampedRate": v::clamp_rate(9.0),
        "speakDefault": v::default_on(None),
        "weatherReady": v::weather_ready(true, "Annecy"),
        "pitchKey": v::pitch_key("male"),
        "micLabel": v::permission_label("undetermined"),
        "line": state["line"],
        "summary": v::summary("fr", "female", 1.2, "granted"),
    })
}

/// What a finished turn records, from Coucou's TurnSnapshot.
fn turn_snapshot_view() -> Value {
    use crate::bdots_turn_snapshot as t;

    let files = vec![
        t::TurnFile {
            path: "src/main.rs".to_owned(),
            added: 12,
            removed: 3,
            is_new: false,
            lines: t::diff_lines(
                &[vec![
                    ("context".to_owned(), "fn main() {".to_owned()),
                    ("added".to_owned(), "    run();".to_owned()),
                ]],
                100,
            )
            .0,
            truncated: false,
        },
        t::TurnFile {
            path: "src/new.rs".to_owned(),
            added: 20,
            removed: 0,
            is_new: true,
            lines: Vec::new(),
            truncated: false,
        },
    ];
    let actions = vec![
        t::Action { tool: "Bash".to_owned(), summary: "npm test".to_owned(), failed: false },
        t::Action { tool: "Edit".to_owned(), summary: "src/main.rs".to_owned(), failed: true },
    ];
    let state = t::view("add a test for the parser", "alpha", &files, &actions);
    json!({
        "headline": format!("{} · {}", state["files"], state["added"]),
        "tone": if state["failed"].as_u64().unwrap_or(0) == 0 { "good" } else { "warning" },
        "icon": "doc.text.magnifyingglass",
        "record": state["record"],
        "prompt": state["prompt"],
        "files": state["files"],
        "new": state["new"],
        "added": state["added"],
        "removed": state["removed"],
        "lines": state["lines"],
        "largest": state["largest"],
        "failed": state["failed"],
        "records": t::RECORDS,
        "kinds": t::LINE_KINDS,
        "turnPill": t::pill_from_record("turn", "turn-alpha"),
        "servicePill": t::pill_from_record("service", "service-github"),
        "name": t::file_name("src/main.rs"),
        "share": t::file_share(&files[0], &files),
        "actionLine": t::action_line(&actions[1]),
        "filesLine": t::files_line(&files),
        "line": state["line"],
        "summary": t::summary(&files, &actions),
    })
}

/// What a spoken command loses before it is understood, from Coucou's IntentParser.
fn voice_parse_view() -> Value {
    use crate::bdots_voice_parse as p;

    let raw = "merci tu peux ajouter Stripe dans les pilules";
    let state = p::view(raw);
    json!({
        "headline": format!("{} · {}", state["words"], state["cleaned"].as_array().map_or(0, Vec::len)),
        "tone": if state["cleaned"].as_array().is_some_and(|words| !words.is_empty()) { "good" } else { "secondary" },
        "icon": "text.magnifyingglass",
        "words": state["words"],
        "cleaned": state["cleaned"],
        "line": state["line"],
        "volume": state["volume"],
        "parts": state["parts"],
        "interjections": p::INTERJECTIONS,
        "infinitives": p::INFINITIVES.iter().map(|(infinitive, imperative)| json!({ "infinitive": infinitive, "imperative": imperative })).collect::<Vec<Value>>(),
        "imperative": p::to_imperative("mettre"),
        "articles": p::strip_articles("le truc Gemini"),
        "conjunctions": p::split_by_conjunction("Daft Punk et Simon"),
        "volumeOf": p::extract_volume(&p::words("mets le volume a 30")),
        "overVolume": p::extract_volume(&p::words("volume 500")),
        "split": p::split_on_action_verbs("mets Gemini et enleve GitHub"),
        "instead": p::strip_trailing_instead(&p::words("mets Stripe a la place")),
        "cleanedAgain": p::clean("bon alors mets GitHub a la place"),
        "summary": p::summary(raw),
    })
}

/// Web searches, questions and spoken text, from Coucou's VoiceQuery.
fn voice_web_view() -> Value {
    use crate::bdots_voice_web as w;

    let raw = "cherche sur internet la meteo a Annecy";
    let state = w::view(raw);
    json!({
        "headline": format!("{} · {}", state["web"], state["line"]),
        "tone": if state["web"] == true { "good" } else { "secondary" },
        "icon": "globe.badge.chevron.backward",
        "web": state["web"],
        "query": state["query"],
        "question": state["question"],
        "request": state["request"],
        "app": state["app"],
        "webWords": w::WEB_WORDS.len(),
        "verbs": w::SEARCH_VERBS.len(),
        "questionRaw": w::looks_like_question("qui a gagne hier ?"),
        "requestRaw": w::is_request("tu peux ajouter Stripe"),
        "appRaw": w::app_to_open("ouvre l'application Visual Studio Code"),
        "spoken": w::spoken_text("## Result\n\n- See [the docs](https://example.com)\n- Price: **42 €** [1]"),
        "line": state["line"],
        "summary": w::summary(raw),
    })
}

/// What the WhatsApp gateways send, from Coucou's WhatsAppGateway.
fn whatsapp_gateway_view() -> Value {
    use crate::bdots_whatsapp_gateway as g;

    let delivery = json!({
        "event": "message",
        "device_id": "33612345678@s.whatsapp.net",
        "payload": {
            "id": "ABC",
            "chat_id": "1203630@g.us",
            "from": "33612345678@s.whatsapp.net",
            "sender_display_name": "Tana",
            "body": "hello",
            "image": { "caption": "look" }
        }
    });
    let openwa = json!({
        "event": "message.received",
        "data": { "id": "XYZ", "chatId": "1203630@g.us", "author": "33612345678@s.whatsapp.net", "body": "hi", "type": "document", "contact": { "name": "Tana" }, "media": { "filename": "report.pdf" } }
    });
    let state = g::view("gowa", &delivery, None);
    let body = br#"{"event":"message"}"#;
    let signed = g::delivery_signature(body, "s3cret");
    let headers = vec![("x-hub-signature-256".to_owned(), signed.clone())];
    json!({
        "headline": format!("{} · {}", state["name"], state["line"]),
        "tone": if state["received"] == true { "good" } else { "secondary" },
        "icon": "message.badge",
        "kind": state["kind"],
        "name": state["name"],
        "url": state["url"],
        "header": state["header"],
        "received": state["received"],
        "chat": state["chat"],
        "sender": state["sender"],
        "media": state["media"],
        "fromMe": state["fromMe"],
        "mentions": state["mentions"],
        "kinds": g::KINDS,
        "signature": signed,
        "verified": g::verify_delivery("gowa", &headers, body, "s3cret"),
        "wrongSecret": g::verify_delivery("gowa", &headers, body, "other"),
        "openwaMedia": g::parse("openwa", &openwa, None).map(|message| message.media.filename),
        "document": g::parse("gowa", &json!({"event":"message","payload":{"id":"A","chat_id":"B","document":{"filename":"invoice.pdf"}}}), None).and_then(|message| message.media.filename),
        "group": g::is_group("1203630@g.us"),
        "same": g::same_user("33612345678:12@s.whatsapp.net", "33612345678@s.whatsapp.net"),
        "line": state["line"],
        "summary": g::parse("gowa", &delivery, None).map(|message| g::summary(&message)).unwrap_or_default(),
    })
}

/// What the WhatsApp gateways answer to their calls, from Coucou's WhatsAppGateway.
fn whatsapp_rest_view() -> Value {
    use crate::bdots_whatsapp_rest as r;

    let devices = json!({
        "results": [
            {"id": "first", "state": "connecting", "jid": "111@s.whatsapp.net"},
            {"id": "second", "state": "logged_in", "jid": "222@s.whatsapp.net"}
        ]
    });
    let release = json!({
        "tag_name": "v8.5.0",
        "assets": [
            {"name": "whatsapp_8.5.0_darwin_arm64.zip", "browser_download_url": "https://github.com/a/b.zip", "size": 1234, "digest": "sha256:aaaa"},
            {"name": "checksums-macos.txt", "browser_download_url": "https://github.com/a/d.txt", "size": 90}
        ]
    });
    let messages = json!({"results": {"chat_info": {"name": "Team"}, "data": [
        {"id": "m1", "chat_jid": "1@g.us", "sender_display_name": "Tana", "content": "hi", "media_type": "document", "filename": "a.pdf"}
    ]}});
    let state = r::view(&devices, &release);
    let assets = r::release(&release).map(|(_, assets)| assets).unwrap_or_default();
    let picked = r::pick(&assets, "arm64");
    json!({
        "headline": format!("{} · {}", state["link"], state["version"]),
        "tone": if state["link"] == "connected" { "good" } else { "warning" },
        "icon": "server.rack",
        "device": state["device"],
        "link": state["link"],
        "me": state["me"],
        "chats": state["chats"],
        "version": state["version"],
        "assets": state["assets"],
        "links": r::LINKS,
        "qrPath": r::qr_path(&json!({"results": {"qr_link": "http://127.0.0.1:3000/qr/abc.png", "qr_duration": 45}})).map(|(path, seconds)| json!({"path": path, "seconds": seconds})),
        "launch": r::launch_arguments(r::DEFAULT_PORT),
        "errorCode": r::error_code(&json!({"code": "ALREADY_LOGGED_IN"})),
        "zip": picked.map(|(zip, _)| zip.name.clone()),
        "checksum": picked.and_then(|(zip, checksums)| r::expected_sha256(zip, Some(&format!("{}  {}", "b".repeat(64), zip.name)))),
        "binary": r::binary_name("arm64"),
        "allowed": r::allowed_host(Some("objects.githubusercontent.com")),
        "stored": r::messages(&messages, None).into_iter().map(|stored| stored.message.media.kind).collect::<Vec<String>>(),
        "openwa": { "link": r::openwa_status("qr_ready", None).0 },
        "line": state["line"],
        "summary": r::summary("connected", 2, 2),
    })
}

/// The pages of the hub, from Coucou's FlowHub.
fn hub_pages_view() -> Value {
    use crate::bdots_hub_pages as h;

    let state = h::view("pills");
    json!({
        "headline": format!("{} · {}", state["group"], state["title"]),
        "tone": if state["known"] == true { "accent" } else { "secondary" },
        "icon": state["icon"],
        "page": state["page"],
        "title": state["title"],
        "group": state["group"],
        "known": state["known"],
        "settings": state["settings"],
        "index": state["index"],
        "next": state["next"],
        "previous": state["previous"],
        "pages": h::PAGES,
        "flow": h::FLOW_PAGES,
        "notch": h::NOTCH_PAGES,
        "mail": h::MAIL_PAGES,
        "settingsPages": h::SETTINGS.iter().map(|(page, key)| json!({ "page": page, "key": key })).collect::<Vec<Value>>(),
        "icons": h::ICONS.iter().map(|(page, icon)| json!({ "page": page, "icon": icon })).collect::<Vec<Value>>(),
        "unknownSection": h::page_for_settings("nowhere"),
        "flowLine": h::pages_line("flow"),
        "dictationNext": h::next_page("dictation"),
        "mailPrevious": h::previous_page("mailOverview"),
        "line": state["line"],
        "summary": h::summary("pills"),
    })
}

/// What a tap on a phone banner decides, from Coucou's CoucouPhoneApp.
fn phone_actions_view() -> Value {
    use crate::bdots_phone_actions as a;
    use crate::bdots_phone_notify::{ALLOW, DENY, PICK_PREFIX, REPLY, REVIEW};

    let approval = json!({"fingerprint": "abc", "pillId": "claude"});
    let question = json!({"kind": "question", "fingerprint": "q", "pillId": "github"});
    let state = a::view(&approval, ALLOW, "");
    let options = vec!["Yes".to_owned(), "No".to_owned()];
    let local = a::approval_id("abc");
    json!({
        "headline": format!("{} · {}", state["decision"], state["pill"]),
        "tone": if state["approval"] == true { "warning" } else { "accent" },
        "icon": "hand.tap",
        "kind": state["kind"],
        "fingerprint": state["fingerprint"],
        "pill": state["pill"],
        "approval": state["approval"],
        "decision": state["decision"],
        "unlock": state["unlock"],
        "reply": state["reply"],
        "kinds": a::KINDS,
        "denyDecision": a::decision_for(DENY),
        "reviewDecision": a::decision_for(REVIEW),
        "answered": a::answered_here(DENY),
        "approvalAction": a::is_approval_action(ALLOW),
        "pickAction": a::is_approval_action(&format!("{PICK_PREFIX}1")),
        "picked": a::picked_option(&format!("{PICK_PREFIX}1"), &options),
        "typed": a::reply_instruction("  run the tests  "),
        "questionLine": a::tap_line(&a::tap_of(&question), &format!("{PICK_PREFIX}0")),
        "present": a::should_present(&local, &approval, &[]),
        "alreadyShown": a::should_present(&local, &approval, std::slice::from_ref(&local)),
        "denial": a::denial_summary(None),
        "replyAction": a::decision_for(REPLY),
        "line": state["line"],
        "summary": a::summary(&a::tap_of(&approval), ALLOW),
    })
}

/// The pull that shows a conversation's times, from agentes-chat.
fn chat_pull_view() -> Value {
    use crate::bdots_chat_pull as p;

    let pull = p::pull_of(100.0);
    let state = p::view(pull, false);
    json!({
        "headline": format!("{:.0}px · {:.0}%", pull, state["reveal"].as_f64().unwrap_or(0.0) * 100.0),
        "tone": if state["reached"] == true { "good" } else { "accent" },
        "icon": "hand.draw",
        "pull": state["pull"],
        "reveal": state["reveal"],
        "reached": state["reached"],
        "opacity": state["opacity"],
        "shift": state["shift"],
        "settle": state["settle"],
        "ms": state["ms"],
        "revealAt": p::TIME_REVEAL,
        "rubber": p::rubberband(10.0, p::TIME_REVEAL),
        "finger20": p::pull_of(20.0),
        "finger100": p::pull_of(100.0),
        "half": { "opacity": p::time_shown(p::TIME_REVEAL / 2.0).opacity, "shift": p::time_shown(p::TIME_REVEAL / 2.0).shift },
        "giveWay": p::give_way(60.0, 300.0, 260.0, 0.0),
        "rowMine": p::row_shift(true, 40.0, 300.0, 200.0, 0.0),
        "rowOther": p::row_shift(false, 60.0, 300.0, 260.0, 0.0),
        "pan": p::should_pan(-25.0, 0.0),
        "noPan": p::should_pan(10.0, 0.0),
        "reducedMs": p::settle_duration(true),
        "line": state["line"],
        "summary": p::summary(pull, false),
    })
}

/// Where a web address opens in the app, from agentes-chat's app-links.
fn app_links_view() -> Value {
    use crate::bdots_app_links as a;

    let url = "https://agentes.chat/org/o1/c/chan?m=msg";
    let state = a::view(url, Some("o1"));
    let other = a::app_link("https://agentes.chat/org/o2/c/chan", Some("o1"));
    let link = a::app_link("https://agentes.chat/org/o1/c/chan?m=msg", Some("o1"));
    json!({
        "headline": format!("{} · {}", state["app"], state["href"]),
        "tone": if state["app"] == true { "good" } else { "secondary" },
        "icon": "link",
        "url": state["url"],
        "href": state["href"],
        "web": state["web"],
        "app": state["app"],
        "sections": a::SETTINGS_SCREENS.len(),
        "webOnly": a::WEB_ONLY_QUERIES,
        "general": a::settings_screen("general"),
        "devices": a::settings_screen("devices"),
        "thread": a::workspace_screen(&["c".to_owned(), "chan".to_owned()], &[("thread".to_owned(), "t1".to_owned())]).and_then(|screen| screen.thread),
        "drive": a::workspace_screen(&["drive".to_owned()], &[("artifact".to_owned(), "a1".to_owned())]).and_then(|screen| screen.to),
        "other": other.as_ref().and_then(|link| link.href.clone()),
        "own": a::own_link("https://agentes.chat/org/o1/c/chan", "https://agentes.chat", Some("o1")),
        "chat": a::chat_href("c1", Some("t1"), Some("m1")),
        "safe": a::safe_web(Some("//evil")),
        "summary": link.as_ref().map(a::summary).unwrap_or_default(),
        "line": state["line"],
    })
}

/// The phone's native type scale, from agentes-chat.
fn type_scale_view() -> Value {
    use crate::bdots_type_scale as t;

    let state = t::view("ios", "body", "label");
    let android = t::view("android", "headline", "label");
    json!({
        "headline": format!("{} · {}", state["size"], state["lineHeight"]),
        "tone": if state["size"].is_number() { "accent" } else { "secondary" },
        "icon": "textformat.size",
        "os": state["os"],
        "style": state["style"],
        "size": state["size"],
        "lineHeight": state["lineHeight"],
        "weight": state["weight"],
        "tracking": state["tracking"],
        "variant": state["variant"],
        "variantSize": state["variantSize"],
        "variantWeight": state["variantWeight"],
        "styles": t::STYLES,
        "variants": t::TEXT_VARIANTS,
        "oses": t::OSES,
        "chromeMax": t::CHROME_MAX_SCALE,
        "androidWeight": android["weight"],
        "androidTracking": android["tracking"],
        "labelAndroid": t::variant_metrics("android", "label", None).map(|metrics| json!({ "size": metrics.size, "weight": metrics.weight })),
        "scaleLarge": t::app_text_scale("lg"),
        "scaled": t::scale_metrics(17.0, 22.0, 2.0),
        "count": { "size": t::count_style(13.0, "600", "android").size, "line": t::count_style(13.0, "600", "android").line, "weight": t::count_style(13.0, "600", "android").weight },
        "badge": t::count_badge_height(13.0),
        "readingMiddle": t::reading_middle(17.0, 22.0),
        "capsMiddle": t::caps_middle(22.0),
        "lead": t::lead_box(22.0, t::reading_middle(17.0, 22.0), 10.0),
        "line": state["line"],
        "summary": t::summary("ios", "body"),
    })
}

/// The picture viewer's zoom and pull, from agentes-chat.
fn picture_zoom_view() -> Value {
    use crate::bdots_picture_zoom as z;

    let screen = z::Size { width: 390.0, height: 844.0 };
    let picture = z::Size { width: 1200.0, height: 800.0 };
    let state = z::view(screen, picture);
    let middle = z::Point { x: 0.0, y: 0.0 };
    let rect = z::zoom_in_rect(picture, screen, z::Point { x: 195.0, y: 422.0 }, z::ZOOM.2);
    let placed = z::zoom_in_at(picture, screen, z::Point { x: 100.0, y: -50.0 }, z::ZOOM.2);
    json!({
        "headline": format!("{:.2}× · {:.0}px", state["doubleTap"].as_f64().unwrap_or(0.0), z::DISMISS.0),
        "tone": if state["doubleTap"].as_f64().unwrap_or(0.0) >= z::ZOOM.0 { "accent" } else { "secondary" },
        "icon": "photo",
        "scale": state["scale"],
        "doubleTap": state["doubleTap"],
        "max": state["max"],
        "roomX": state["roomX"],
        "roomY": state["roomY"],
        "fitted": { "width": z::fitted(Some(2.0), screen).width, "height": z::fitted(Some(2.0), screen).height },
        "rect": { "x": rect.0, "y": rect.1, "width": rect.2, "height": rect.3 },
        "placed": { "x": placed.x, "y": placed.y, "scale": placed.scale },
        "zoomAtMiddle": z::zoom_in_at(picture, screen, middle, z::ZOOM.2).scale,
        "tap": { "x": z::tap_on_zoomed(z::Point { x: 195.0, y: 200.0 }, picture, screen, 1.0, middle).0, "y": z::tap_on_zoomed(z::Point { x: 195.0, y: 200.0 }, picture, screen, 1.0, middle).1 },
        "rubber": z::rubber_band(50.0, 100.0, 0.55),
        "clamped": z::rubber_clamp(150.0, 0.0, 100.0, 20.0),
        "resisted": z::resisted_zoom(5.0, 1.0, 4.0),
        "closes": z::pull_closes(50.0, 3000.0, screen.height),
        "slowClose": z::pull_closes(50.0, 0.0, screen.height),
        "direction": z::pull_direction(-10.0, 0.0),
        "progress": z::pull_progress(422.0, screen.height),
        "pulled": { "x": z::pulled_placement(100.0, 0.0, screen, middle).x, "y": z::pulled_placement(100.0, 0.0, screen, middle).y, "scale": z::pulled_placement(100.0, 0.0, screen, middle).scale },
        "line": state["line"],
    })
}

/// The bot check before public forms, from agentes-chat.
fn human_check_view() -> Value {
    use crate::bdots_human_check as h;

    let server = "https://app.agentes.chat";
    let state = h::view(server, "https://app.agentes.chat/human-check.html", r#"{"type":"token","token":"abcdef123"}"#);
    let broken = h::check_event(&h::Page::default(), &h::Event { kind: "error".to_owned(), ..h::Event::default() });
    let token = h::Event { kind: "token".to_owned(), token: Some("abcdef123".to_owned()), ..h::Event::default() };
    json!({
        "headline": format!("{} · {}", h::page_line(&broken), state["event"].as_str().unwrap_or("")),
        "tone": if broken.broken { "warning" } else { "good" },
        "icon": "checkmark.shield",
        "event": state["event"],
        "token": state["token"],
        "code": state["code"],
        "asking": state["asking"],
        "broken": state["broken"],
        "stays": state["stays"],
        "actions": h::ACTIONS,
        "themes": h::THEMES,
        "events": h::EVENT_TYPES,
        "origins": h::origins(server),
        "refusal": h::is_check_refusal(h::REFUSED),
        "header": h::header(Some("abc")),
        "pageUrl": h::check_url(server, "site-key", "sign-in", "dark", "pt-BR"),
        "box": { "narrow": h::widget_box(390.0).narrow, "width": h::widget_box(390.0).width, "height": h::widget_box(390.0).height },
        "narrowBox": h::widget_box(320.0).width,
        "lookalike": h::stays(server, "https://app.agentes.chat.evil.example/human-check.html"),
        "userPart": h::stays(server, "https://app.agentes.chat@evil.example/human-check.html"),
        "brokenLine": h::page_line(&broken),
        "tokenLine": h::event_line(&token),
        "line": state["line"],
        "summary": h::summary(&broken, server),
    })
}

/// The agents' receipt of a message, from agentes-chat.
fn message_receipts_view() -> Value {
    use crate::bdots_message_receipts as r;

    let receipt = r::Receipt {
        routed: true,
        agents: vec![
            r::AgentPhase { agent: "alpha".to_owned(), phase: "handled".to_owned() },
            r::AgentPhase { agent: "beta".to_owned(), phase: "claimed".to_owned() },
        ],
        ..r::Receipt::default()
    };
    let waiting = r::Receipt {
        routed: true,
        agents: vec![r::AgentPhase { agent: "beta".to_owned(), phase: "queued".to_owned() }],
        ..r::Receipt::default()
    };
    let state = r::view(Some(&receipt));
    json!({
        "headline": format!("{} · {}", state["status"], state["ticks"]),
        "tone": if state["done"] == true { "good" } else { "accent" },
        "icon": "checkmark.bubble",
        "seen": state["seen"],
        "status": state["status"],
        "agents": state["agents"],
        "done": state["done"],
        "referenced": state["referenced"],
        "mentionNeeded": state["mentionNeeded"],
        "picking": state["picking"],
        "ticks": state["ticks"],
        "phases": r::PHASES,
        "phaseLabels": r::PHASES.iter().map(|phase| json!({ "phase": phase, "label": r::phase_label(phase) })).collect::<Vec<Value>>(),
        "picked": r::phase_of("queued", false, None, false, None),
        "outage": r::phase_of("waiting_input", true, None, false, None),
        "handled": r::advance(&receipt, "beta", "handled", false).agents.iter().map(|agent| agent.phase.clone()).collect::<Vec<String>>(),
        "lateSeen": r::advance(&receipt, "alpha", "seen", false).agents.iter().map(|agent| agent.phase.clone()).collect::<Vec<String>>(),
        "steer": r::steer_words("waiting", Some(&waiting), "beta"),
        "expected": r::expected_agents(&receipt),
        "nobody": r::status_line(&r::View { status: Some("nobody".to_owned()), ..r::View::default() }),
        "line": state["line"],
        "summary": r::summary(&r::receipt_view(Some(&receipt)), r::receipt_ticks(Some(&receipt))),
    })
}

/// How a conversation looks, from agentes-chat's chat-look.
fn chat_look_view() -> Value {
    use crate::bdots_chat_look as c;

    let prefs = c::Prefs::default();
    let state = c::view(&prefs, false);
    let dm = c::view(&prefs, true);
    let chosen =
        c::Prefs { dm_style: Some("compact".to_owned()), text_size: Some("xl".to_owned()), ..c::Prefs::default() };
    json!({
        "headline": format!("{} · {}", state["style"], state["text"]),
        "tone": if state["right"] == true { "accent" } else { "secondary" },
        "icon": "bubble.left.and.text.bubble.right",
        "style": state["style"],
        "chatTone": state["tone"],
        "dm": state["dm"],
        "right": state["right"],
        "faces": state["faces"],
        "text": state["text"],
        "words": state["words"],
        "lineHeight": state["lineHeight"],
        "styles": c::STYLES,
        "tones": c::TONES,
        "sizes": c::TEXT_SIZES,
        "defaults": c::DEFAULTS.iter().map(|(key, value)| json!({ "key": key, "value": value })).collect::<Vec<Value>>(),
        "personal": c::default_channel_style(true, "web"),
        "phone": c::default_channel_style(false, "phone"),
        "dmDefault": { "style": dm["style"], "faces": dm["faces"] },
        "chosenLook": c::chat_look(&chosen, true, false, "web"),
        "chosenText": c::text_metrics(c::text_size_of(&chosen)),
        "rhythm": c::rhythm("compact"),
        "summary": c::summary(&prefs, false),
        "line": state["line"],
    })
}

/// A conversation's background, from agentes-chat's wallpaper.
fn wallpaper_view() -> Value {
    use crate::bdots_wallpaper as w;

    let prefs = w::Prefs {
        wallpaper: Some(w::Wallpaper {
            kind: "sky".to_owned(),
            color: Some("auto".to_owned()),
            ..w::Wallpaper::default()
        }),
        wallpapers: vec![(
            "c1".to_owned(),
            w::Wallpaper { kind: "color".to_owned(), color: Some("sand".to_owned()), ..w::Wallpaper::default() },
        )],
    };
    let state = w::view(Some(&prefs), Some("c1"));
    let photo = w::wallpaper_of(
        &json!({"kind": "photo", "url": "/api/app/wallpapers/a/0123456789abcdef.jpg", "dim": 0.5, "x": 0.25, "y": 0.75}),
    );
    json!({
        "headline": format!("{} · {}", state["label"], state["color"]),
        "tone": if state["kind"] == "none" { "secondary" } else { "accent" },
        "icon": "photo.on.rectangle.angled",
        "kind": state["kind"],
        "color": state["color"],
        "label": state["label"],
        "resolved": state["resolved"],
        "photo": state["photo"],
        "dim": state["dim"],
        "own": state["own"],
        "kinds": w::KINDS,
        "hues": w::HUES,
        "neutrals": w::NEUTRALS,
        "sky": w::choices_of("sky"),
        "drawings": w::choices_of("drawings"),
        "autoSky": w::resolve_auto(&w::Wallpaper { kind: "sky".to_owned(), color: Some("auto".to_owned()), ..w::Wallpaper::default() }, Some("rose")).color,
        "fallbackAuto": w::resolve_auto(&w::Wallpaper { kind: "sky".to_owned(), color: Some("auto".to_owned()), ..w::Wallpaper::default() }, None).color,
        "photoPath": photo.as_ref().map(|wallpaper| wallpaper.url.clone()).unwrap_or_default(),
        "photoDim": photo.as_ref().map(|wallpaper| wallpaper.dim),
        "badPath": w::photo_path_ok("https://evil.example/x.jpg"),
        "same": w::same_wallpaper(photo.as_ref(), photo.as_ref()),
        "summary": w::summary(Some(&prefs), Some("c1")).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
        "line": state["line"],
    })
}

/// The camera over a canvas, from agentes-chat.
fn canvas_camera_view() -> Value {
    use crate::bdots_canvas_camera as c;

    let cam = c::Cam { x: 100.0, y: 50.0, s: 2.0 };
    let frame = c::Frame { width: 390.0, height: 844.0 };
    let state = c::view(cam, frame);
    let focal = c::Pt { x: 195.0, y: 422.0 };
    let zoomed = c::zoom_at(cam, 3.0, focal);
    let fitted = c::fit_cam(c::WBox { x: 0.0, y: 0.0, w: 195.0, h: 422.0 }, frame, None, 1.0);
    json!({
        "headline": format!("{:.2}× · {:.0}×{:.0}", state["zoom"], frame.width, frame.height),
        "tone": if cam.s >= 1.0 { "accent" } else { "secondary" },
        "icon": "arrow.up.left.and.arrow.down.right",
        "x": state["x"],
        "y": state["y"],
        "zoom": state["zoom"],
        "view": state["view"],
        "center": state["center"],
        "dots": state["dots"],
        "minZoom": c::MIN_ZOOM,
        "maxZoom": c::MAX_ZOOM,
        "fitPad": c::FIT_PAD,
        "dotStep": c::DOT_STEP,
        "world": { "x": c::to_world(focal, cam).x, "y": c::to_world(focal, cam).y },
        "zoomed": { "x": zoomed.x, "y": zoomed.y, "s": zoomed.s },
        "panned": { "x": c::pan_by(cam, 20.0, 10.0).x, "y": c::pan_by(cam, 20.0, 10.0).y },
        "fitted": { "x": fitted.x, "y": fitted.y, "s": fitted.s },
        "peer": { "x": c::peer_view_of(cam, frame).x, "y": c::peer_view_of(cam, frame).y, "w": c::peer_view_of(cam, frame).w, "h": c::peer_view_of(cam, frame).h, "zoom": c::peer_view_of(cam, frame).zoom },
        "alpha": c::dot_alpha(0.2),
        "same": c::same_cam(cam, cam),
        "line": state["line"],
        "summary": c::summary(cam, frame).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
    })
}

/// The camera over a spreadsheet, from agentes-chat's grid-view.
fn sheet_camera_view() -> Value {
    use crate::bdots_sheet_camera as g;

    let axes = g::GridAxes {
        row_starts: g::axis_starts(&vec![20.0; 100]),
        col_starts: g::axis_starts(&vec![60.0; 26]),
        frozen_rows: 1,
        frozen_cols: 1,
        header_w: 44.0,
    };
    let camera = g::Camera { x: 60.0, y: 20.0, s: 1.0 };
    let frame = g::Frame { width: 390.0, height: 844.0 };
    let state = g::view(camera, frame, &axes);
    let visible = g::visible_box(camera, frame, &axes);
    let cell = g::hit_cell(g::Point { x: 204.0, y: 100.0 }, camera, &axes);
    let revealed = g::reveal_camera(camera, g::GridBox { r1: 50, c1: 10, r2: 50, c2: 10 }, frame, &axes);
    json!({
        "headline": format!("{:.2}× · rows {}", camera.s, state["rows"]),
        "tone": if axes.frozen_rows + axes.frozen_cols > 0 { "accent" } else { "secondary" },
        "icon": "tablecells",
        "x": state["x"],
        "y": state["y"],
        "zoom": state["zoom"],
        "visible": state["visible"],
        "pane": state["pane"],
        "rows": state["rows"],
        "cols": state["cols"],
        "minZoom": g::MIN_ZOOM,
        "maxZoom": g::MAX_ZOOM,
        "headerH": g::HEADER_H,
        "rowHeader": g::row_header_width(1000.0),
        "frozen": { "x": g::frozen_size(&axes).x, "y": g::frozen_size(&axes).y },
        "drawn": { "r1": g::drawn_box(visible, 100, 26, 1, 1).r1, "c1": g::drawn_box(visible, 100, 26, 1, 1).c1, "r2": g::drawn_box(visible, 100, 26, 1, 1).r2, "c2": g::drawn_box(visible, 100, 26, 1, 1).c2 },
        "cell": { "row": cell.0, "col": cell.1 },
        "revealed": { "x": revealed.x, "y": revealed.y },
        "clamped": { "x": g::clamp_camera(-50.0, -50.0, 1.0, frame, &axes).x, "y": g::clamp_camera(-50.0, -50.0, 1.0, frame, &axes).y },
        "zoomed": { "x": g::zoom_camera(camera, 2.0, g::Point { x: 200.0, y: 300.0 }, frame, &axes).x, "y": g::zoom_camera(camera, 2.0, g::Point { x: 200.0, y: 300.0 }, frame, &axes).y, "s": g::zoom_camera(camera, 2.0, g::Point { x: 200.0, y: 300.0 }, frame, &axes).s },
        "edge": g::edge_x(120.0, false, camera, &axes),
        "line": state["line"],
        "summary": g::summary(&axes, camera).into_iter().map(|(k, v)| json!({"key": k, "value": v})).collect::<Vec<_>>(),
    })
}

/// The servers this phone is signed in to, from agentes-chat's server-choice.
fn server_places_view() -> Value {
    use std::collections::BTreeMap;

    use crate::bdots_server_places as p;

    let saved = p::Saved {
        place: "https://alpha.example#a1".to_owned(),
        signed_in: vec![
            "https://alpha.example".to_owned(),
            "https://alpha.example#a1".to_owned(),
            "https://beta.example".to_owned(),
        ],
        prefixes: BTreeMap::from([
            ("https://alpha.example".to_owned(), "codync".to_owned()),
            ("https://alpha.example#a1".to_owned(), "codync_r1".to_owned()),
        ]),
        accounts: BTreeMap::from([
            (
                "https://alpha.example".to_owned(),
                p::PlaceAccount { id: "a1".to_owned(), name: "Ada".to_owned(), email: String::new() },
            ),
            (
                "https://alpha.example#a1".to_owned(),
                p::PlaceAccount { id: "a2".to_owned(), name: "Bea".to_owned(), email: String::new() },
            ),
        ]),
    };
    p::view(&saved, "https://alpha.example#a1")
}

/// Conversas' one list and what waits on the person, from agentes-chat.
fn conversations_view() -> Value {
    use crate::bdots_conversations as c;

    let row = |kind: &str, name: &str, id: &str| c::Row {
        kind: kind.to_owned(),
        key: format!("{kind}:{id}"),
        channel_id: id.to_owned(),
        name: name.to_owned(),
        channel_kind: if kind == "dm" { "dm" } else { "channel" }.to_owned(),
        channel_name: name.to_owned(),
        ..c::Row::default()
    };
    let mut rows = vec![
        row("channel", "general", "general"),
        c::Row { unread: 4, mentions: 2, ..row("channel", "vendas", "vendas") },
        c::Row {
            with_type: "agent".to_owned(),
            with_id: "ada".to_owned(),
            dm_with_name: Some("Ada".to_owned()),
            unread: 1,
            working: true,
            ..row("dm", "Ada", "ada")
        },
        c::Row {
            mission: Some(c::Mission {
                id: "m1".to_owned(),
                agent_id: "ada".to_owned(),
                status: "active".to_owned(),
                plan_done: 1,
                plan_total: 3,
                waiting_you: 1,
            }),
            working: true,
            unread: 1,
            ..row("mission", "Plan", "m1")
        },
    ];
    for (index, at) in ["09", "10", "11", "12"].iter().enumerate() {
        rows[index].at = Some(format!("2026-12-11T{at}:00:00Z"));
    }
    let sections = c::thread_sections(&rows);
    let pinned = c::favorites_first(&rows, &["channel:vendas".to_owned()]);
    let (right_hand, rest) = c::right_hand_pin(&rows, Some("ada"));
    let collapsed = c::parse_collapsed(Some(r#"["recent"]"#), c::HOME_SECTIONS);
    let toggled = c::toggle_collapsed(&collapsed, "continue", c::HOME_SECTIONS);
    let mission = c::mission_state(rows[3].mission.as_ref(), true, false);
    let trouble = c::server_trouble(false, Some(false), "unreachable", false);
    let badge = c::row_badge(&rows[1]);
    json!({
        "headline": format!("{} rows · {} unread", rows.len(), c::unread_conversations(&rows)),
        "tone": if c::unread_conversations(&rows) > 0 { "accent" } else { "secondary" },
        "icon": "bubble.left.and.bubble.right",
        "rows": rows.len(),
        "unread": c::unread_conversations(&rows),
        "badge": { "count": badge.0, "mention": badge.1 },
        "count": c::unread_conversation_count(&[(true, false, 2), (true, true, 9)], &[1, 0]),
        "recent": c::recent_rows(&rows).len(),
        "threads": c::unread_thread_count(&rows),
        "favorite": c::favorite_key_of(&rows[2]),
        "favoritesFirst": pinned.first().map(|row| row.name.clone()),
        "quietGeneral": c::is_quiet_general(&rows[0]),
        "quietRemoved": c::without_quiet_general(&rows, true).len(),
        "rightHand": right_hand.map(|row| row.name),
        "rest": rest.len(),
        "collapsed": collapsed,
        "toggled": toggled,
        "sections": sections.iter().map(|(key, rows)| json!({ "key": key, "rows": rows.len() })).collect::<Vec<_>>(),
        "mission": mission.map(|state| state.as_str()),
        "lines": c::thread_row_lines(&rows[3]),
        "listed": c::is_listed_thread("open", true, "", false, 0),
        "title": c::thread_title("", "**Fix** the *bug*"),
        "latest": c::latest_first("b", "a"),
        "questions": c::open_question_count(&[("agent_question".to_owned(), false), ("approval".to_owned(), false)]),
        "waiting": c::waiting_total(2, &[(1, 2)], 1),
        "trouble": { "kind": trouble.kind, "problem": trouble.problem },
        "closed": c::closed_unread(&rows),
        "line": format!("{} rows · {} sections", rows.len(), sections.len()),
        "summary": [
            { "key": "rows", "value": rows.len().to_string() },
            { "key": "unread", "value": c::unread_conversations(&rows).to_string() },
            { "key": "waiting", "value": c::waiting_total(2, &[(1, 2)], 1).to_string() },
        ],
    })
}

/// The pixel drawings of the app (sky, fuse, bar, plan, sprites), from agentes-chat's sky math.
fn sky_field_view() -> Value {
    use crate::bdots_sky_field as s;

    let items = [s::PlanState::Done, s::PlanState::Run, s::PlanState::Todo];
    let sprite = s::COMPUTER_SPRITES[1];
    let at = s::computer_sprite_at(&sprite, 1.2, 24.0, 14.0);
    let grid = s::grid_of(390.0, 844.0, 4.0);
    let cell = s::shader_cell(10.0, 6.0, 390.0, 844.0, 4.0);
    let palette = s::palette_uniform(&["#0b1020", "#3b5bdb", "#ffffff"]);
    let sky = s::sky_field(0.5, 0.4, 1.2, 4.0, 6.0);
    let tone = s::web_tone_index(0.37, 8, 3.0, 5.0);
    json!({
        "headline": format!("{:.0}×{:.0} grid · {:.2}", grid.0, grid.1, sky),
        "tone": if sky > 0.5 { "accent" } else { "secondary" },
        "icon": "sparkles",
        "bayer": s::shader_bayer(1.0, 1.0),
        "sky": sky,
        "fuse": s::fuse_field(0.6, 0.4, 1.2),
        "bar": s::bar_field(0.5, 0.3),
        "track": s::track_field(&items, 0.45, 0.5, 1.2, 2.0, 3.0),
        "sweep": s::sweep_field(0.4, 1.2),
        "pill": s::pill_field(0.8, 0.5, 1.2),
        "pillWork": s::pill_work_field(0.8, 0.5, 1.2),
        "horizon": s::horizon_field(0.6, 0.5, 0.5, 1.2),
        "sprite": { "x": at.0, "y": at.1, "ghost": sprite.ghost },
        "blink": s::computer_sprite_blinks(&sprite, 1.2),
        "grid": { "w": grid.0, "h": grid.1 },
        "cell": { "x": cell.x, "y": cell.y, "u": cell.u, "v": cell.v },
        "webTone": tone,
        "shaderTone": s::shader_tone_index(0.37, 8, 3.0, 5.0),
        "rgba": s::rgba_units("#ff8000"),
        "palette": { "pal": palette.pal, "last": palette.last },
        "states": s::states_uniform(&items),
        "maxPlanItems": s::MAX_PLAN_ITEMS,
        "sprites": s::COMPUTER_SPRITES.len(),
        "line": format!("{} sprites · {} tones", s::COMPUTER_SPRITES.len(), palette.last + 1),
        "summary": [
            { "key": "grid", "value": format!("{:.0}×{:.0}", grid.0, grid.1) },
            { "key": "tone", "value": tone.to_string() },
            { "key": "sprites", "value": s::COMPUTER_SPRITES.len().to_string() },
        ],
    })
}

/// The canvas board's finger targets, strokes and crops, from agentes-chat.
fn canvas_board_view() -> Value {
    use crate::bdots_canvas_board as b;

    let stroke = b::stroke_shape(&[10.0, 20.0, 30.0, 40.0]).unwrap();
    let part = b::CropRect { x: 0.5, y: 0.5, w: 0.5, h: 0.5 };
    let cropped = b::cropped_picture(100.0, 50.0, 200.0, 100.0, None, &part);
    let head = b::arrow_head((0.0, 0.0, 10.0, 0.0), 4.0);
    let pen = b::PenStyle { tool: "pen", color: "#151514", size: "m" };
    let (color, width, marker) = b::stroke_of(&pen);
    json!({
        "headline": format!("{} points · {:.0} pen", stroke.points.len() / 2, width),
        "tone": if marker { "accent" } else { "secondary" },
        "icon": "scribble",
        "distance": b::segment_distance((5.0, 5.0), (0.0, 0.0, 10.0, 0.0)),
        "target": b::MIN_TARGET,
        "frameName": b::FRAME_NAME_H,
        "note": { "text": b::NOTE_TEXT, "pad": b::NOTE_PAD, "colors": b::NOTE_ORDER },
        "newNote": { "w": b::new_size("note").0, "h": b::new_size("note").1 },
        "newText": { "w": b::new_size("text").0, "h": b::new_size("text").1 },
        "picture": { "w": b::picture_size(Some(1280.0), Some(640.0)).0, "h": b::picture_size(Some(1280.0), Some(640.0)).1 },
        "pen": { "color": color, "width": width, "marker": marker },
        "inks": b::PEN_INKS.len(),
        "pending": b::pending_words("failed", Some("no_key")),
        "failure": b::failure_key(Some("too_many")),
        "retryable": b::retryable("pending", "failed", true),
        "stretchable": { "note": b::stretchable("note", false), "locked": b::stretchable("note", true), "arrow": b::stretchable("arrow", false) },
        "ratio": { "image": b::keeps_ratio("image"), "note": b::keeps_ratio("note") },
        "ink": { "black": b::is_ink("#151514"), "white": b::is_ink("#ffffff") },
        "stroke": { "x": stroke.x, "y": stroke.y, "w": stroke.w, "h": stroke.h, "points": stroke.points },
        "cropped": { "crop": { "x": cropped.crop.x, "y": cropped.crop.y, "w": cropped.crop.w, "h": cropped.crop.h }, "x": cropped.x, "y": cropped.y, "w": cropped.w, "h": cropped.h },
        "head": head,
        "minCrop": b::MIN_CROP,
        "line": format!("{} points · {:.0} ink", stroke.points.len() / 2, b::PEN_INKS.len() as f64),
        "summary": [
            { "key": "points", "value": (stroke.points.len() / 2).to_string() },
            { "key": "pen", "value": format!("{width:.0}") },
            { "key": "colors", "value": b::NOTE_ORDER.len().to_string() },
        ],
    })
}

/// A live file's own conversation, from agentes-chat's talk logic.
fn live_talk_view() -> Value {
    use crate::bdots_live_talk as t;

    let file = "f1";
    let message = |id: &str, mark: t::Mark, time: Option<f64>, page: Option<u32>, version: u32| t::TalkMessage {
        id: id.to_owned(),
        author_type: "person".to_owned(),
        author_id: "u1".to_owned(),
        artifact_id: Some(file.to_owned()),
        point: Some((mark.x, mark.y)),
        selection: Some(t::Selection {
            label: id.trim_start_matches('m').to_owned(),
            mark: Some(mark),
            time,
            page,
            version: Some(version),
            ..t::Selection::default()
        }),
        resolved: false,
    };
    let messages = vec![
        message("m1", t::Mark { x: 0.25, y: 0.5, w: None, h: None }, None, None, 2),
        message("m2", t::Mark { x: 0.1, y: 0.2, w: Some(0.3), h: Some(0.2) }, Some(42.4), Some(3), 1),
    ];
    let pins = t::media_pins(file, &messages, 2);
    let open = t::picture_pins(&pins);
    let sheet = t::sheet_parts("Custos!C2:D6");
    let line = t::talk_line(2, Some(("atlas", "Summing by status")), Some(("Atlas", "**Done**, summed")));
    let mark = t::point_mark((0.25, 0.5)).unwrap_or_default();
    let draft = t::draft_pin(Some(&pins[0].selection), Some(file), file, Some(("person", "u1")));
    let quote = t::comment_selection(pins.len(), Some(mark), Some(42.47), Some(3), 2);
    json!({
        "headline": format!("{} pins · {}", pins.len(), sheet.as_ref().map_or("", |(_, range)| range.as_str())),
        "tone": if open.is_empty() { "secondary" } else { "accent" },
        "icon": "text.bubble",
        "kind": t::talk_kind("spreadsheet", None),
        "sheet": sheet.as_ref().map(|(sheet, range)| json!({ "sheet": sheet, "range": range })).unwrap_or(Value::Null),
        "line": match &line {
            t::TalkLine::Working { agent_id, text, count } => json!({ "state": "working", "agent": agent_id, "text": text, "count": count }),
            t::TalkLine::Last { text, count } => json!({ "state": "last", "text": text, "count": count }),
            t::TalkLine::Start => json!({ "state": "start", "agent": null, "text": null, "count": 0 }),
        },
        "last": t::last_words("Atlas", "**Done**, summed"),
        "ask": t::ask_text("atlas", "sum it"),
        "agent": t::file_agent_id(("person", "u1"), &[("agent", "atlas")], &[], Some("atlas"), &[], &["atlas".to_owned()]),
        "canvasPins": t::talk_pins(file, &messages).len(),
        "pins": pins.len(),
        "open": open.len(),
        "old": pins.iter().filter(|pin| pin.old).count(),
        "anchor": { "x": t::pin_anchor(&mark).0, "y": t::pin_anchor(&mark).1 },
        "under": t::pin_under(&pins, (0.25, 0.5, 1_000.0, 800.0)),
        "point": { "x": mark.x, "y": mark.y },
        "draft": draft.as_ref().map(|pin| json!({ "id": pin.message_id, "n": pin.n })),
        "page": t::page_pins(&pins, 3).len(),
        "sending": t::with_sending(&[("m1".to_owned(), Some("c1".to_owned()))], &[("m9".to_owned(), Some("c1".to_owned()))]).len(),
        "quote": { "label": quote.label, "mark": quote.mark.map(|mark| json!({ "x": mark.x, "y": mark.y, "w": mark.w, "h": mark.h })), "time": quote.time, "page": quote.page, "version": quote.version },
        "key": t::selection_key(Some(&pins[0].selection)),
        "draftPin": t::DRAFT_PIN,
        "pinSize": { "w": t::MEDIA_PIN_W, "h": t::MEDIA_PIN_H },
        "lineKey": format!("{} pins · {} open", pins.len(), open.len()),
        "summary": [
            { "key": "pins", "value": pins.len().to_string() },
            { "key": "open", "value": open.len().to_string() },
            { "key": "canvas", "value": t::talk_pins(file, &messages).len().to_string() },
        ],
    })
}

/// A file's card, viewer link and PDF preview, from agentes-chat's files logic.
fn file_view() -> Value {
    use crate::bdots_file_view as f;

    let picture = f::Artifact {
        kind: "file".to_owned(),
        title: "print.png".to_owned(),
        name: "print.png".to_owned(),
        content_type: Some("image/png".to_owned()),
        size: Some(48_000),
        markdown: None,
    };
    let pdf = f::Artifact {
        kind: "file".to_owned(),
        title: "manual.pdf".to_owned(),
        name: "manual.pdf".to_owned(),
        content_type: Some("application/pdf".to_owned()),
        size: Some(2_000_000),
        markdown: None,
    };
    let mut document = f::Artifact { kind: "document".to_owned(), title: "Plan".to_owned(), ..f::Artifact::default() };
    document.markdown = Some("# Plan\n\nShip it".to_owned());
    let doc = f::file_info(&document);
    let shot = f::file_info(&picture);
    let manual = f::file_info(&pdf);
    let list = f::encode_file_list(&[("a".to_owned(), Some(2), Some("image")), ("b".to_owned(), None, Some("video"))]);
    let download = f::resolve_download_url("https://box.example", "/api/files/1");
    let outside = f::resolve_download_url("https://box.example", "https://cdn.example/x");
    let (video_w, video_h) = f::video_box(320.0, None);
    let (image_w, image_h) = f::single_image_box(320.0, Some(1.5));
    json!({
        "headline": format!("{} · {} · {}", doc.name, shot.view, manual.view),
        "tone": if shot.view == "image" { "accent" } else { "secondary" },
        "icon": "doc",
        "document": { "name": doc.name, "view": doc.view, "type": doc.type_key, "ext": doc.ext, "size": doc.size },
        "picture": { "name": shot.name, "view": shot.view, "type": shot.type_key, "ext": shot.ext, "mime": shot.mime },
        "pdf": { "name": manual.name, "view": manual.view, "type": manual.type_key, "previewable": f::pdf_previewable(&pdf) },
        "clock": f::video_clock(3729.0),
        "still": f::still_at(60.0),
        "video": { "w": video_w, "h": video_h },
        "image": { "w": image_w, "h": image_h },
        "maxPicture": f::MAX_PICTURE_HEIGHT,
        "tile": { "width": f::tile_width_for(390.0, 3.0), "key": f::tile_key("a", 2, 960) },
        "safe": f::safe_file_name("../My: report?.md", "file"),
        "download": { "uri": download.uri, "needsSession": download.needs_session },
        "outside": { "uri": outside.uri, "needsSession": outside.needs_session },
        "list": list.clone(),
        "decoded": f::decode_file_list(&list).iter().map(|(id, version, view)| json!({ "id": id, "version": version, "view": view })).collect::<Vec<_>>(),
        "media": f::media_view("clip.mov", None),
        "chunks": f::text_chunks(&"line\n".repeat(300), 120, 1_000).len(),
        "pdfMax": f::PDF_PREVIEW_MAX_BYTES,
        "localPdf": f::is_local_pdf("application/pdf", "a.bin"),
        "path": f::local_pdf_path("file:///tmp/a%20b.pdf"),
        "step": f::page_step(1, -1, 3),
        "line": format!("{} · {} · {:.0}×{:.0}", doc.name, shot.view, video_w, video_h),
        "summary": [
            { "key": "type", "value": shot.type_key },
            { "key": "ext", "value": shot.ext },
            { "key": "tile", "value": f::tile_width_for(390.0, 3.0).to_string() },
        ],
    })
}

/// A presentation's slide on the phone, from agentes-chat's slides logic.
fn slide_deck_view() -> Value {
    crate::bdots_slide_deck::view()
}

/// The phone's calendar paging, from agentes-chat's calendar logic.
fn calendar_pager_view() -> Value {
    crate::bdots_calendar_pager::view()
}

/// The connectors gallery on the phone, from agentes-chat's connectors logic.
fn connector_gallery_view() -> Value {
    crate::bdots_connector_gallery::view()
}

/// The Vault's tabs, rows and access on the phone, from agentes-chat's vault logic.
fn vault_shelf_view() -> Value {
    crate::bdots_vault_shelf::view()
}

/// The routines board on the phone, from agentes-chat's routines logic.
fn routine_board_view() -> Value {
    crate::bdots_routine_board::view()
}

/// The workspace's settings list on the phone, from agentes-chat's settings logic.
fn settings_board_view() -> Value {
    crate::bdots_settings_board::view()
}

/// A conversation's rows, sizes, reactions and pins, from agentes-chat's chat logic.
fn chat_rows_view() -> Value {
    crate::bdots_chat_rows::view()
}

/// The swipe to You through the workspace's sky, from agentes-chat's you-sky logic.
fn you_sky_view() -> Value {
    crate::bdots_you_sky::view()
}

/// Dashboards and widgets on the phone, from agentes-chat's dashboards logic.
fn dashboard_board_view() -> Value {
    crate::bdots_dashboard_board::view()
}

/// The video player's rules on the phone, from agentes-chat's video controls.
fn video_controls_view() -> Value {
    crate::bdots_video_controls::view()
}

/// Tasks (issues) on the phone, from agentes-chat's issues logic.
fn issue_board_view() -> Value {
    crate::bdots_issue_board::view()
}

/// Voice messages' gestures and wave, from agentes-chat's voice logic.
fn voice_gesture_view() -> Value {
    crate::bdots_voice_gesture::view()
}

/// Code sessions on the phone, from agentes-chat's coding logic.
fn code_sessions_view() -> Value {
    crate::bdots_code_sessions::view()
}

/// The camera over the agent's screen, from agentes-chat's screen view.
fn screen_viewport_view() -> Value {
    crate::bdots_screen_viewport::view()
}

/// Members and their invitations on the phone, from agentes-chat's members logic.
fn member_invites_view() -> Value {
    crate::bdots_member_invites::view()
}

/// Where the app's links go from the bottom toolbar, from agentes-chat's dock logic.
fn dock_places_view() -> Value {
    crate::bdots_dock_places::view()
}

/// The quick reminder times and the ISO time the server expects, from agentes-chat's reminders logic.
fn reminders_view() -> Value {
    crate::bdots_reminders::view()
}

/// The wiki home, search and page runs, from agentes-chat's wiki logic.
fn wiki_view() -> Value {
    crate::bdots_wiki::view()
}

/// The team's memory and wiki skies, from agentes-chat's constellation logic.
fn constellation_view() -> Value {
    crate::bdots_constellation::view()
}

/// The account form, photo type and start place, from agentes-chat's me logic.
fn account_form_view() -> Value {
    crate::bdots_me::view()
}

/// The custom color sheet's math and tiles, from agentes-chat's color pick.
fn color_pick_view() -> Value {
    crate::bdots_color_pick::view()
}

/// An agent's look, fields and save, from agentes-chat's agent edit.
fn agent_edit_view() -> Value {
    crate::bdots_agent_edit::view()
}

/// The newer widget kinds' mosaic, funnels and day grids, from agentes-chat's dashboard kinds.
fn dashboard_kinds_view() -> Value {
    crate::bdots_dashboard_kinds::view()
}

/// The team's sections, org chart and map, from agentes-chat's team logic.
fn team_board_view() -> Value {
    crate::bdots_team_board::view()
}

/// The spreadsheet's problems, references and grid lines, from agentes-chat's sheet edit.
fn sheet_edit_view() -> Value {
    crate::bdots_sheet_edit::view()
}

/// Device notices, waits and setup steps, from agentes-chat's devices logic.
fn device_notices_view() -> Value {
    crate::bdots_device_notices::view()
}

/// Availability, written lines and agent faces, from agentes-chat's presence.
fn presence_board_view() -> Value {
    crate::bdots_presence_board::view()
}

/// A live document's text changes, marks and block styles, from agentes-chat's document edit.
fn doc_edit_view() -> Value {
    crate::bdots_doc_edit::view()
}

/// A live file's status, people and dotted plane, from agentes-chat's live-files logic.
fn live_room_view() -> Value {
    crate::bdots_live_room::view()
}

/// Where live files and slides open, from agentes-chat's live routes.
fn live_routes_view() -> Value {
    crate::bdots_live_routes::view()
}

/// The connector tool review's steps and choices, from agentes-chat's review.
fn tool_review_view() -> Value {
    crate::bdots_tool_review::view()
}

/// The agent and team peeking past a conversation's end, from agentes-chat's peek.
fn chat_peek_view() -> Value {
    crate::bdots_chat_peek::view()
}

/// What waits on you and what just finished, from agentes-chat's chats.
fn waiting_now_view() -> Value {
    crate::bdots_waiting_now::view()
}

/// Invitation tokens, remembered invites and the join ask, from agentes-chat's auth links.
fn auth_invites_view() -> Value {
    crate::bdots_auth_invites::view()
}

/// Conversas' arranged parts and split handoff, from agentes-chat's chats.
fn chats_arrange_view() -> Value {
    crate::bdots_chats_arrange::view()
}

/// Agentes' waiting, working and free lines, from agentes-chat's agents logic.
fn team_lines_view() -> Value {
    crate::bdots_team_lines::view()
}

/// Sign-in steps, arrival and thread work, from agentes-chat's auth and chats.
fn sign_in_steps_view() -> Value {
    crate::bdots_sign_in_steps::view()
}

/// The app's picker options, levels and Connectors links, from agentes-chat's shared pickers.
fn picker_sections_view() -> Value {
    crate::bdots_picker_sections::view()
}

/// A mission's plan track, waits and sessions, from agentes-chat's missions logic.
fn mission_track_view() -> Value {
    crate::bdots_mission_track::view()
}

/// An agent's trail and month in pixels, from agentes-chat's run and month pixels.
fn pixel_strips_view() -> Value {
    crate::bdots_pixel_strips::view()
}

/// The phone's agent import: the picks, the plan and where the person lands, from agentes-chat's import flow.
fn import_phone_view() -> Value {
    crate::bdots_import_phone::view()
}

/// The phone's task manager: rows, sections, an agent's tasks and their badge, from agentes-chat's task logic.
fn task_manager_view() -> Value {
    crate::bdots_task_manager::view()
}

/// One approval card: its requests, what "Approve all" covers, the line, the runs and the phases.
fn approval_card_view() -> Value {
    crate::bdots_approval_card::view()
}

/// Artifact kinds, patches, tables and file names, from agentes-chat's artifacts library.
fn artifacts_view() -> Value {
    crate::bdots_artifacts::view()
}

/// Live blocks: what a page may say, a poll's options, the shared state and the reconnect waits.
fn live_blocks_view() -> Value {
    crate::bdots_live_blocks::view()
}

/// Fenced blocks in a message: a chart's data and a code block's language and tokens.
fn fenced_blocks_view() -> Value {
    crate::bdots_fenced_blocks::view()
}

/// A workspace's standing and plan: holds, the paid return, the offer and its discount, from billing.
fn billing_plans_view() -> Value {
    crate::bdots_billing_plans::view()
}

/// The app as a person sees it: its icon choices and the screens a card opens.
fn app_shell_view() -> Value {
    crate::bdots_app_shell::view()
}

/// The events an agent's conversation got: notice cards, joins, routine reports and stopped runs.
fn chat_notices_view() -> Value {
    crate::bdots_chat_notices::view()
}

/// The workspace's storage services and the scope grants agents may be given, from agentes-chat.
fn storage_scopes_view() -> Value {
    crate::bdots_storage_scopes::view()
}

/// The chat timeline's small decisions and why a message didn't wake an agent it named.
fn chat_reach_view() -> Value {
    crate::bdots_chat_reach::view()
}

/// The composer: channel references, drafts kept on the device, and long messages between agents folded.
fn chat_composer_view() -> Value {
    crate::bdots_chat_composer::view()
}

/// Usage pauses near a plan or budget limit, and a workspace's own limits.
fn usage_limits_view() -> Value {
    crate::bdots_usage_limits::view()
}

/// An approval's own details: reads, a letter, its values, who decides and how it ended.
fn approval_words_view() -> Value {
    crate::bdots_approval_words::view()
}

/// A failure read by what the apps can do about it: the proxy, reviews, sends and failed runs.
fn error_facts_view() -> Value {
    crate::bdots_error_facts::view()
}

/// Connected computers: device codes, commands, folders, disks and pauses, from agentes-chat's machines.
fn machine_setup_view() -> Value {
    crate::bdots_machine_setup::view()
}

/// Context and field limits, lists split by owner, and retries of a busy read.
fn lists_limits_view() -> Value {
    crate::bdots_lists_limits::view()
}

/// An audit row read as the apps draw it: queries, hints, outcomes and its details.
fn audit_rows_view() -> Value {
    crate::bdots_audit_rows::view()
}

/// Skills brought from a link: picks, hidden repositories, updates and their views.
fn skill_links_view() -> Value {
    crate::bdots_skill_links::view()
}

/// An agent's computer as one entry and one dialog: states, causes and stages.
fn computer_entry_view() -> Value {
    crate::bdots_computer_entry::view()
}

/// How fast an app runs where people use it: lag, heap, first rows and a launch's phases.
fn client_vitals_view() -> Value {
    crate::bdots_client_vitals::view()
}

/// One access model for everything an agent can use: resources, levels and the PUT body.
fn access_levels_view() -> Value {
    crate::bdots_access_levels::view()
}

/// The apps that can connect to this server: their cards, commands, links and configs.
fn app_clients_view() -> Value {
    crate::bdots_app_clients::view()
}

/// An agent's work in the lists and a thread's chip: states, lines and returns.
fn agent_work_view() -> Value {
    crate::bdots_agent_work::view()
}

/// Who answers for an agent, and many agents changed at once.
fn agent_owners_view() -> Value {
    crate::bdots_agents_owner::view()
}

/// What an approval would do, and a request as its review reads it.
fn approval_review_view() -> Value {
    crate::bdots_approval_review::view()
}

/// Waiting for a computer that went offline: counts, notices, targets and cards.
fn machine_outages_view() -> Value {
    crate::bdots_machine_outages::view()
}

/// How a routine is drawn: runs, outcomes, pauses, the week and how often it runs.
fn routineport_view() -> Value {
    crate::bdots_routine_view::view()
}

/// Deleting a workspace or an account: dates, sections, proofs and notes.
fn deletion_view() -> Value {
    crate::bdots_deletion::view()
}

/// A shared computer's line: estimates, rows, purposes, waits and the fan-out strip.
fn computer_queue_view() -> Value {
    crate::bdots_computer_queue::view()
}

/// An agent's "who thinks" and autonomy, its setup results, and a private agent's facts.
fn agent_brain_view() -> Value {
    crate::bdots_agent_brain::view()
}

/// Long work as every app draws it: lines, handed lines, statuses and ends.
fn long_work_view() -> Value {
    crate::bdots_long_work::view()
}

/// The workspace's right hand: memory groups, your AI, the scene and its greeting's cards.
fn right_hand_view() -> Value {
    crate::bdots_right_hand::view()
}

/// A new workspace's onboarding: presets, steps, the rail and the phone's.
fn onboarding_view() -> Value {
    crate::bdots_onboarding::view()
}

/// A workspace's roles: grants, computer levels, rows, holders and channels.
fn roles_matrix_view() -> Value {
    crate::bdots_roles::view()
}

/// Who an agent answers: its audience, who it admits, its DM and its consulting.
fn audience_view() -> Value {
    crate::bdots_audience::view()
}

/// A channel's timeline: order, day dividers, grouping and quoted replies.
fn timeline_view() -> Value {
    crate::bdots_timeline::view()
}

/// A thread made from a range: the suggestion, the selection, and what the channel hides.
fn thread_ranges_view() -> Value {
    crate::bdots_threads::view()
}

/// Voice messages: the recording, its halves, its clock, its store and the microphone's asks.
fn voice_notes_view() -> Value {
    crate::bdots_voice_notes::view()
}

/// Quoted passages in a draft: normalization, quote lines, insertion and their sources.
fn quote_passages_view() -> Value {
    crate::bdots_quotes::view()
}

/// `#channel` references: where they are, which channel each means, and the picker's rules.
fn channel_refs_view() -> Value {
    crate::bdots_channel_refs::view()
}

/// Link pills: a bare address of a known service read as its logo and a few words.
fn link_pills_view() -> Value {
    crate::bdots_link_pills::view()
}

/// The marks over channels, DMs and messages: unread, seen, pins and reactions.
fn message_marks_view() -> Value {
    crate::bdots_message_marks::view()
}

/// Consultations between agents: the subject, the answer, the relay line and the times.
fn consultations_view() -> Value {
    crate::bdots_consultations::view()
}

/// Charts in messages: the spec, its segments, its values and its table.
fn chart_spec_view() -> Value {
    crate::bdots_charts::view()
}

/// Choice cards: letters, the draft, picks, Back and Next, the summary and the reply's rows.
fn choice_cards_view() -> Value {
    crate::bdots_choices::view()
}

/// Where I was lately: the places, their visits, and the DMs the sidebar lists.
fn recents_view() -> Value {
    crate::bdots_recents::view()
}

/// How long a message may be, and how a long one shows.
fn message_length_view() -> Value {
    crate::bdots_message_length::view()
}

/// An agent's permissions: the scope groups, their rows and the profile's summary.
fn scope_groups_view() -> Value {
    crate::bdots_scopes::view()
}

/// Safe redirects and links, invitations, and where a sign-in leads.
fn guards_view() -> Value {
    crate::bdots_guards::view()
}

/// A Markdown table's columns, its cells, its link sites and its clipboard text.
fn table_cells_view() -> Value {
    crate::bdots_table_cells::view()
}

/// How one message points at another: permalinks, quotes and replies.
fn message_refs_view() -> Value {
    crate::bdots_message_refs::view()
}

/// How long to wait before trying again: reconnect steps, busy retries and the pacer.
fn retries_view() -> Value {
    crate::bdots_retries::view()
}

fn bot_key(id: &str) -> String {
    id.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' }).collect()
}

pub(super) fn read(hub: &Arc<Hub>, bot: &str) -> Result<Value> {
    let row = hub.store.bot(bot)?.filter(|r| !r.deleted).context("Unknown bot")?;
    let now = crate::store::now_ms();
    let description = crate::bdots_extra::plain_text(&row.config.description);

    let model = row.config.model.as_deref().unwrap_or_default();
    let provider = crate::bdots_desk::provider_of(model).map(str::to_owned);

    let routines: Vec<Value> =
        hub.routines.canvas_routines(&hub.store, bot)?.iter().map(|r| routine_view(r, now)).collect();

    let usage = hub.budget.bot_usage(bot, now);
    let used = usage.get("used").and_then(Value::as_u64).unwrap_or(0);
    let limit = usage.get("limit").and_then(Value::as_u64);

    let skills: Vec<String> = row.config.skills.clone();
    let mut resources = serde_json::Map::new();
    for key in ["script", "reference", "asset", "file"] {
        resources.insert(key.into(), json!(0));
    }
    for skill in &skills {
        let kind = crate::bdots_desk::resource_kind(skill);
        let entry = resources.entry(kind).or_insert(json!(0));
        let n = entry.as_u64().unwrap_or(0) + 1;
        *entry = json!(n);
    }

    // What the bot actually did lately, as one plain line per step (bdots' `describeCall`).
    let recent: Vec<String> = hub
        .store
        .history(bot, i64::MAX, 12)
        .unwrap_or_default()
        .into_iter()
        .filter(|e| e.kind == crate::store::EntryKind::Tool.as_str())
        .rev()
        .take(5)
        .map(|e| {
            let name = e.data["title"].as_str().unwrap_or("tool");
            crate::bdots_more::describe_call(name, &e.data["rawInput"])
        })
        .collect();

    let digest = digest_view(
        crate::bdots_health::health_score(&crate::bdots_health::build_checks(
            &row.config.name,
            &row.config.description,
            row.config.model.as_deref().unwrap_or(""),
            &row.config.cwd,
            &row.config.skills,
            routines.len(),
            used,
            limit,
            &row.config.connectors,
            &format!("bot_{}", bot_key(&row.config.id)),
            &bot_key(&row.config.id),
        )),
        used as usize,
        activity_view(hub, bot, now)["steps"].as_u64().unwrap_or(0) as usize,
        "steady",
        routines.iter().filter(|r| r["enabled"] == true).count(),
        routines.len(),
        crate::bdots_memory::memory_score(row.config.shared_memory, row.config.harness_memory, &row.config.skills),
        crate::bdots_session::sync_score(row.rev, row.read_rev, row.deleted),
        advice_view(&row, routines.len(), used, limit)["total"]
            .as_str()
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(0),
    );

    Ok(json!({
        "botId": bot,
        "digest": digest,
        "timezone": timezone_view(&routines),
        "approvals": approvals_view(hub, bot, now),
        "failures": failures_view(hub, bot, now),
        "conversation": conversation_view(hub, bot),
        "agent": agent_view(&row),
        "fresh": fresh_view(&row, routines.len()),
        "prompts": prompts_view(&row, routines.len()),
        "directory": directory_view(&row),
        "blocks": blocks_view(hub, bot),
        "access": access_view(&row),
        "dictation": dictation_view(&row),
        "liveness": liveness_view(&row, hub, bot, now),
        "context": context_view(hub, bot),
        "opendots": opendots_view(hub, bot),
        "openbot": openbot_view(&row),
        "agenteschat": agenteschat_view(&row, used),
        "textfmt": textfmt_view(&row, hub, bot),
        "localfmt": localfmt_view(now, used),
        "markdown": markdown_view(hub, bot),
        "notify": notify_view(hub, bot),
        "mailtext": mailtext_view(&row, hub, bot),
        "connstate": connstate_view(hub, bot, now),
        "eval": eval_view(hub, bot),
        "search": search_view(hub, bot),
        "appearance": appearance_view(),
        "quota": quota_view(used),
        "i18n": i18n_view(),
        "stream": stream_view(hub, bot),
        "blueprint": blueprint_view(),
        "review": review_view(),
        "history": history_view(hub, bot),
        "apierror": apierror_view(hub, bot),
        "memoryctx": memoryctx_view(hub, bot),
        "searchextra": searchextra_view(hub, bot),
        "evalextra": evalextra_view(hub, bot),
        "connextra": connextra_view(hub, bot),
        "shortcuts": shortcuts_view(),
        "palette": palette_view(hub, bot),
        "picker": picker_view(),
        "contextselect": contextselect_view(hub, bot),
        "mdtables": md_tables_view(hub, bot),
        "contextpin": contextpin_view(),
        "verify": verify_view(hub, bot),
        "autofill": autofill_view(hub, bot),
        "rrule": rrule_view(),
        "iteration": iteration_view(hub, bot),
        "approvalrules": approvalrules_view(),
        "brainpicker": brainpicker_view(),
        "engine": engine_view(),
        "accounts": accounts_view(),
        "plans": plans_view(),
        "providers": providers_view(),
        "avatar": avatar_view(),
        "secretcleanup": secretcleanup_view(),
        "toolreplay": toolreplay_view(),
        "vault": vault_view(),
        "devices": devices_view(),
        "noai": no_ai_view(),
        "missions": missions_view(),
        "cmdpolicy": cmdpolicy_view(),
        "router": router_view(),
        "modelprefs": modelprefs_view(),
        "botstore": botstore_view(),
        "promptactions": promptactions_view(),
        "csiterm": csi_view(),
        "plugins": plugins_view(),
        "service": service_view(),
        "draftstash": draftstash_view(),
        "layout": layout_view(),
        "channelaccess": channelaccess_view(),
        "work": work_view(),
        "contextblocks": contextblocks_view(),
        "toollabels": toollabels_view(),
        "mail": mail_view(),
        "media": media_view(),
        "replypolicy": replypolicy_view(),
        "notices": notices_view(),
        "github": github_view(),
        "aurora": aurora_view(),
        "whatsapp": whatsapp_view(),
        "coucoumail": coucoumail_view(),
        "pills": pills_view(),
        "coucoushortcuts": coucoushortcuts_view(),
        "islandlayout": islandlayout_view(),
        "recap": recap_view(),
        "whatsnew": whatsnew_view(),
        "mochidesktop": mochidesktop_view(),
        "spotify": spotify_view(),
        "anim": anim_view(),
        "closed": closed_view(),
        "plan": plan_view(),
        "diff": diff_view(),
        "launch": launch_view(),
        "state": state_view(),
        "phonechat": phonechat_view(),
        "updatestate": updatestate_view(),
        "settingssearch": settings_search_view(),
        "fsm": fsm_view(),
        "hooks": hooks_view(),
        "islandagents": islandagents_view(),
        "wardrobe": wardrobe_view(),
        "greeting": greeting_view(),
        "pillcolors": pill_colors_view(),
        "calendar": calendar_view(),
        "keycombos": key_combos_view(),
        "uploadseq": upload_seq_view(),
        "subscriptions": subscriptions_view(),
        "sounds": sounds_view(),
        "frames": frame_gate_view(),
        "sharecard": share_card_view(),
        "recapphone": recap_phone_view(),
        "ticker": ticker_view(),
        "minibots": mini_bots_view(),
        "planpills": plan_pills_view(),
        "uploadcanvas": upload_canvas_view(),
        "fonts": fonts_view(),
        "hubthemes": hub_themes_view(),
        "desktopframes": desktop_frames_view(),
        "viewrules": view_rules_view(),
        "flow": flow_view(),
        "integrationcards": integration_cards_view(),
        "forgecard": forge_card_view(),
        "whatsnewview": whats_new_view(),
        "calendardetail": calendar_detail_view(),
        "liveframes": live_frames_view(),
        "appaccounts": app_accounts_view(),
        "mcpbridge": mcp_bridge_view(),
        "pcmaudio": pcm_audio_view(),
        "authreturn": auth_return_view(),
        "diffcard": diff_card_view(),
        "cloudcache": cloud_cache_view(),
        "ogg": ogg_view(),
        "mailplan": mail_plan_view(),
        "credit": credit_view(),
        "analytics": analytics_view(),
        "cloudfiles": cloud_files_view(),
        "cloudpages": cloud_pages_view(),
        "appsdir": apps_directory_view(),
        "devicelogin": device_login_view(),
        "mochigeometry": mochi_geometry_view(),
        "cloudexport": cloud_export_view(),
        "appupdate": app_update_view(),
        "updateresume": update_resume_view(),
        "characters": characters_view(),
        "agentinput": agent_input_view(),
        "agentsetup": agent_setup_view(),
        "botscreens": bot_screens_view(),
        "backups": backups_view(),
        "backupfile": backup_file_view(),
        "botbundle": bot_bundle_view(),
        "telegramshared": telegram_shared_view(),
        "agentcursor": agent_cursor_view(),
        "acpregistry": acp_registry_view(),
        "skilllibrary": skills_view(),
        "filestore": files_view(),
        "planlimits": plan_limits_view(),
        "loginscopes": login_scopes_view(),
        "osnotices": os_notices_view(),
        "phonepush": phone_push_view(),
        "usagelogs": usage_logs_view(),
        "usagedb": usage_db_view(),
        "usagesources": usage_sources_view(),
        "chatgoals": chat_goals_view(),
        "handoffs": handoffs_view(),
        "todaydigest": today_digest_view(),
        "docmake": documents_view(),
        "worknotes": work_notes_view(),
        "docsheets": doc_sheets_view(),
        "sidethreads": side_threads_view(),
        "slidelayout": slide_layout_view(),
        "docblocks": doc_blocks_view(),
        "voicetext": voice_text_view(),
        "msgsearch": message_search_view(),
        "agentprofiles": agent_profiles_view(),
        "teachsteps": teach_view(),
        "freeday": free_day_view(),
        "tailnet": tailnet_view(),
        "powerlid": power_lid_view(),
        "inputsteps": input_recorder_view(),
        "mcpremote": mcp_remote_view(),
        "composio": composio_view(),
        "computerrules": computer_rules_view(),
        "storage": storage_view(),
        "groups": groups_view(),
        "focusedwindow": foreground_view(),
        "agentupdates": provider_updates_view(),
        "directapps": direct_apps_view(),
        "pairgrants": pair_grants_view(),
        "outsideapi": outside_api_view(),
        "linkedcomputer": linked_computer_view(),
        "screencontrol": screen_control_view(),
        "windowrows": computer_view(),
        "memoryembed": memory_embed_view(),
        "modelcatalog": model_catalog_view(),
        "globaldefaults": global_defaults_view(),
        "dictationflow": flow_text_view(),
        "voicefollow": voice_followup_view(),
        "releasepick": release_pick_view(),
        "focusclock": focus_clock_view(),
        "dictationkeys": dictation_keys_view(),
        "pillsessions": pill_sessions_view(),
        "dictationstats": dictation_stats_view(),
        "dictationlanes": dictation_lanes_view(),
        "echofilter": echo_filter_view(),
        "mailtriage": mail_triage_view(),
        "islandplacement": island_placement_view(),
        "focusdisplay": focus_display_view(),
        "voicepick": voice_pick_view(),
        "linkadmission": link_admission_view(),
        "linkprotocol": link_protocol_view(),
        "sessionboard": session_board_view(),
        "turnend": turn_end_view(),
        "wakephrase": wake_phrase_view(),
        "energyvad": energy_vad_view(),
        "transcriptlog": transcript_log_view(),
        "entityresolve": entity_resolve_view(),
        "voiceintents": voice_intents_view(),
        "captionbox": caption_box_view(),
        "questionqueue": question_queue_view(),
        "approvalqueue": approval_queue_view(),
        "shortcutspecs": shortcut_specs_view(),
        "workstreak": work_streak_view(),
        "claudehost": claude_host_view(),
        "launchscript": launch_script_view(),
        "settingsfile": settings_file_view(),
        "contributions": contributions_view(),
        "pulseevents": pulse_events_view(),
        "phoneinstructions": phone_instructions_view(),
        "notebuilder": note_builder_view(),
        "stripebalance": stripe_balance_view(),
        "nowplayingbar": now_playing_bar_view(),
        "clipboardpaste": clipboard_paste_view(),
        "inboxsweep": inbox_sweep_view(),
        "cryptoquotes": crypto_quotes_view(),
        "portfolio": portfolio_view(),
        "spotlightindex": spotlight_index_view(),
        "turnarchive": turn_archive_view(),
        "agentbackdrop": agent_backdrop_view(),
        "servicedetail": service_detail_view(),
        "servicesnapshot": service_snapshot_view(),
        "phonenotify": phone_notify_view(),
        "liveactivity": live_activity_view(),
        "notesummary": note_summary_view(),
        "notecorrect": note_correct_view(),
        "flowhistory": flow_history_view(),
        "cleanup": dictation_cleanup_view(),
        "insightbars": insight_bars_view(),
        "flowsettings": flow_settings_view(),
        "dictionary": flow_dictionary_view(),
        "mochitroupe": mochi_troupe_view(),
        "pillframe": pill_frame_view(),
        "modeldownload": model_download_view(),
        "flowlanguages": flow_languages_view(),
        "voicemail": voice_mail_view(),
        "voicetopics": voice_topics_view(),
        "voiceanswer": voice_answer_view(),
        "voicesettings": voice_settings_view(),
        "turnsnapshot": turn_snapshot_view(),
        "voiceparse": voice_parse_view(),
        "voiceweb": voice_web_view(),
        "whatsappgateway": whatsapp_gateway_view(),
        "whatsapprest": whatsapp_rest_view(),
        "hubpages": hub_pages_view(),
        "phoneactions": phone_actions_view(),
        "chatpull": chat_pull_view(),
        "applinks": app_links_view(),
        "typescale": type_scale_view(),
        "picturezoom": picture_zoom_view(),
        "humancheck": human_check_view(),
        "messagereceipts": message_receipts_view(),
        "chatlook": chat_look_view(),
        "wallpaper": wallpaper_view(),
        "canvascamera": canvas_camera_view(),
        "sheetcamera": sheet_camera_view(),
        "serverplaces": server_places_view(),
        "conversations": conversations_view(),
        "skyfield": sky_field_view(),
        "canvasboard": canvas_board_view(),
        "livetalk": live_talk_view(),
        "fileview": file_view(),
        "slidedeck": slide_deck_view(),
        "calendarpager": calendar_pager_view(),
        "connectorgallery": connector_gallery_view(),
        "vaultshelf": vault_shelf_view(),
        "routineboard": routine_board_view(),
        "settingsboard": settings_board_view(),
        "chatrows": chat_rows_view(),
        "yousky": you_sky_view(),
        "dashboardboard": dashboard_board_view(),
        "videocontrols": video_controls_view(),
        "issueboard": issue_board_view(),
        "voicegesture": voice_gesture_view(),
        "codesessions": code_sessions_view(),
        "screenviewport": screen_viewport_view(),
        "memberinvites": member_invites_view(),
        "dockplaces": dock_places_view(),
        "reminders": reminders_view(),
        "wiki": wiki_view(),
        "constellation": constellation_view(),
        "accountform": account_form_view(),
        "colorpick": color_pick_view(),
        "agentedit": agent_edit_view(),
        "dashboardkinds": dashboard_kinds_view(),
        "teamboard": team_board_view(),
        "sheetedit": sheet_edit_view(),
        "devicenotices": device_notices_view(),
        "presence": presence_board_view(),
        "docedit": doc_edit_view(),
        "liveroom": live_room_view(),
        "liveroutes": live_routes_view(),
        "toolreview": tool_review_view(),
        "chatpeek": chat_peek_view(),
        "waitingnow": waiting_now_view(),
        "authinvites": auth_invites_view(),
        "chatsarrange": chats_arrange_view(),
        "teamlines": team_lines_view(),
        "signinsteps": sign_in_steps_view(),
        "pickersections": picker_sections_view(),
        "missiontrack": mission_track_view(),
        "pixelstrips": pixel_strips_view(),
        "importphone": import_phone_view(),
        "taskmanager": task_manager_view(),
        "approvalcard": approval_card_view(),
        "artifacts": artifacts_view(),
        "liveblocks": live_blocks_view(),
        "fencedblocks": fenced_blocks_view(),
        "billingplans": billing_plans_view(),
        "appshell": app_shell_view(),
        "chatnotices": chat_notices_view(),
        "storagescopes": storage_scopes_view(),
        "chatreach": chat_reach_view(),
        "chatcomposer": chat_composer_view(),
        "usagelimits": usage_limits_view(),
        "approvalwords": approval_words_view(),
        "errorfacts": error_facts_view(),
        "machinesetup": machine_setup_view(),
        "listslimits": lists_limits_view(),
        "auditrows": audit_rows_view(),
        "skilllinks": skill_links_view(),
        "computerentry": computer_entry_view(),
        "clientvitals": client_vitals_view(),
        "accesslevels": access_levels_view(),
        "appclients": app_clients_view(),
        "agentwork": agent_work_view(),
        "agentowners": agent_owners_view(),
        "approvalreview": approval_review_view(),
        "machineoutages": machine_outages_view(),
        "routineview": routineport_view(),
        "deletion": deletion_view(),
        "computerqueue": computer_queue_view(),
        "agentbrain": agent_brain_view(),
        "longwork": long_work_view(),
        "righthand": right_hand_view(),
        "onboarding": onboarding_view(),
        "rolesmatrix": roles_matrix_view(),
        "audience": audience_view(),
        "timeline": timeline_view(),
        "threadranges": thread_ranges_view(),
        "voicenotes": voice_notes_view(),
        "quotepassages": quote_passages_view(),
        "channelrefs": channel_refs_view(),
        "linkpills": link_pills_view(),
        "msgmarks": message_marks_view(),
        "consultations": consultations_view(),
        "chartspec": chart_spec_view(),
        "choicecards": choice_cards_view(),
        "recents": recents_view(),
        "msglength": message_length_view(),
        "scopegroups": scope_groups_view(),
        "guards": guards_view(),
        "tablecells": table_cells_view(),
        "msrefs": message_refs_view(),
        "retries": retries_view(),
        "description": description,
        "model": model,
        "provider": provider,
        "recentWork": recent,
        "activity": activity_view(hub, bot, now),
        "health": health_view(&row, used, limit, routines.len()),
        "profile": profile_view(&row, routines.len()),
        "week": week_view(hub, bot, now),
        "routineSummary": routine_summary_view(&routines, now),
        "library": library_view(&row),
        "trust": trust_view(&row),
        "resilience": resilience_view(&row),
        "identity": identity_view(&row),
        "connectors": connectors_view(&row),
        "tuning": tuning_view(&row),
        "memory": memory_view(&row),
        "workspace": workspace_view(&row),
        "session": session_view(&row),
        "advice": advice_view(&row, routines.len(), used, limit),
        "routines": routines,
        "usage": {
            "used": used,
            "usedText": crate::bdots_desk::compact_count(used),
            "limit": limit,
            "resetsAt": usage.get("resetsAt").cloned(),
        },
        "skills": {
            "total": skills.len(),
            "resources": Value::Object(resources),
        },
    }))
}
