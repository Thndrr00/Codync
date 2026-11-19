//! The sample content a render template starts from (`designTemplates`): a small JSON object naming
//! the fields the page needs (a product, a headline, three metrics) with placeholder values. A bot
//! fills it with the user's real facts instead of inventing a shape, and the client's template
//! prompt carries the sample so the user sees what will be replaced.
//!
//! This lives beside `design::templates` rather than inside it so the catalog stays the one list of
//! template ids: a sample names an id it already offers, and an id this host doesn't have is never
//! sent. Samples are plain JSON, never HTML.

use serde_json::{Map, Value, json};

/// One template's sample, by template id, built on each call (a JSON object is not `const`).
pub fn samples() -> Vec<(&'static str, Value)> {
    vec![
        (
            "landing",
            json!({
                "product": "Northwind",
                "headline": "Ship the plan, not the spreadsheet",
                "supporting": "One place for the work your team already agreed on.",
                "action": "Start free",
                "proof": {"metric": "12,400 teams", "quote": "We stopped rewriting the same doc."},
                "pricing": {"price": "$12", "period": "a month", "offer": "Everything, for a small team"},
            }),
        ),
        (
            "dashboard",
            json!({
                "title": "This week",
                "metrics": [{"label": "Active", "value": "1,284", "change": "+12%"}, {"label": "Churn", "value": "0.8%", "change": "-0.2%"}],
                "rows": [{"name": "Web", "value": "820"}, {"name": "Phone", "value": "464"}],
            }),
        ),
        (
            "deck",
            json!({
                "title": "The next quarter",
                "subtitle": "A plan in six slides",
                "slides": [{"title": "Where we are", "points": ["Two products", "One team"]}],
            }),
        ),
        (
            "email",
            json!({
                "subject": "Your order is on its way",
                "preheader": "Tracking inside",
                "heading": "Thanks, Ana",
                "body": "It leaves today and arrives Thursday.",
                "action": {"label": "Track the order", "url": "https://example.com/orders/1234"},
            }),
        ),
        (
            "runbook",
            json!({
                "service": "checkout",
                "owner": "Payments",
                "steps": [{"action": "Check the queue depth", "expected": "under 1,000"}],
                "rollback": "Deploy the previous tag.",
            }),
        ),
        (
            "report",
            json!({
                "title": "Monthly report",
                "period": "October 2026",
                "summary": "Revenue grew while support load fell.",
                "findings": [{"title": "Retention", "detail": "Up 4 points"}],
            }),
        ),
        (
            "okr",
            json!({
                "objective": "Make onboarding effortless",
                "keyResults": [{"result": "First artifact in under 5 minutes", "progress": 0.7}],
            }),
        ),
        (
            "social",
            json!({
                "brand": "Northwind",
                "caption": "One place for the plan.",
                "hashtags": ["#build", "#design"],
                "size": "1080x1350",
            }),
        ),
        (
            "video-promo",
            json!({
                "product": "Northwind",
                "tagline": "The plan, in one place.",
                "beats": [{"at": 0, "text": "A messy folder"}, {"at": 4, "text": "One clear board"}],
                "seconds": 15,
            }),
        ),
    ]
}

/// `designTemplates`'s answer, with each template's `sample` added when it has one.
pub fn apply(answer: &mut Value) {
    let samples = samples();
    let Some(templates) = answer["templates"].as_array_mut() else { return };
    for template in templates {
        let Some(id) = template["id"].as_str().map(str::to_owned) else { continue };
        if let Some((_, sample)) = samples.iter().find(|(known, _)| *known == id)
            && let Some(object) = template.as_object_mut()
        {
            let mut fields = Map::new();
            fields.insert("sample".into(), sample.clone());
            object.append(&mut fields);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sample_names_a_template_this_host_offers() {
        for (id, _) in samples() {
            assert!(
                crate::design::TEMPLATES.iter().any(|template| template.id == id),
                "sample for unknown template {id}"
            );
        }
        let mut answer = json!({"templates": [{"id": "landing"}, {"id": "none"}]});
        apply(&mut answer);
        assert!(answer["templates"][0]["sample"]["product"].is_string());
        assert!(answer["templates"][1].get("sample").is_none(), "a template without a sample gets none");
    }

    #[test]
    fn a_sample_is_small_json_and_never_html() {
        for (id, sample) in samples() {
            let text = sample.to_string();
            assert!(text.len() < 2048, "{id}'s sample is {} bytes", text.len());
            assert!(!text.to_ascii_lowercase().contains("<script"), "{id} carries markup");
        }
    }
}
