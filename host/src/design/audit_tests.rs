//! The merged audit, the metrics deltas and the batch's summary: the host half of the desktop's
//! Audit sheet. Rendering needs a real headless Chromium, so the batch's loop is covered by its
//! own summary and a bot with nothing to compare.

use super::fixtures::{hub, published_artifact, temp_dir};
use super::{audit, visual};
use serde_json::{Value, json};

#[tokio::test]
async fn the_audit_merges_reported_violations_with_the_lint() {
    let dir = temp_dir("audit");
    let hub = hub(&dir, Some("neutral"));
    let artifact = published_artifact(&hub, "<html><body><img src=\"x\"></body></html>", 1_000);
    let body = json!({
        "botId": "bot",
        "artifactId": artifact.id,
        "violations": [
            {"id": "image-alt", "impact": "critical", "help": "Images must have alternate text",
             "nodes": [{"target": ["img"]}, {"target": ["main > img"]}]},
            {"id": "color-contrast", "impact": "minor", "help": "Elements must meet minimum color contrast ratio thresholds",
             "nodes": [{"target": ["body > p"]}]},
        ],
    });
    let answer = audit::call(&hub, "artifactAudit", &body).unwrap();
    assert_eq!(answer["source"], "axe");
    let issues = answer["issues"].as_array().unwrap();

    let image = issues.iter().find(|issue| issue["rule"] == "image-alt").expect("the reported violation");
    assert_eq!(image["source"], "axe");
    assert_eq!(image["level"], "error");
    assert_eq!(image["selector"], "img", "axe's first target names the element");
    assert_eq!(image["message"], "Images must have alternate text");
    assert_eq!(issues.iter().find(|issue| issue["rule"] == "color-contrast").unwrap()["level"], "warning");

    // The lint's own findings are merged in, marked as its own, with no selector to point at.
    let linted = issues.iter().find(|issue| issue["rule"] == "img-alt").expect("the lint's finding");
    assert_eq!(linted["source"], "lint");
    assert!(linted["selector"].is_null());

    // Without a report (axe-core isn't vendored) the lint answers alone and the answer says so.
    let alone = audit::call(&hub, "artifactAudit", &json!({"botId": "bot", "artifactId": artifact.id})).unwrap();
    assert_eq!(alone["source"], "lint");
    assert!(alone["issues"].as_array().unwrap().iter().all(|issue| issue["source"] == "lint"));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[tokio::test]
async fn the_second_metric_run_reports_the_deltas_from_the_first() {
    let dir = temp_dir("metrics");
    let hub = hub(&dir, None);
    let artifact = published_artifact(&hub, "<html><body>hi</body></html>", 1_000);
    let first = json!({"botId": "bot", "artifactId": artifact.id,
        "metrics": {"bytes": 1000, "nodes": 40, "images": 2, "imageBytes": 500, "fonts": 1, "lcp": 120.5}});
    let answer = audit::call(&hub, "artifactMetrics", &first).unwrap();
    assert_eq!(answer["metrics"]["bytes"], 1_000);
    assert_eq!(answer["previous"], Value::Null, "the first run has nothing to compare");
    assert_eq!(answer["deltas"], Value::Null);

    let second = json!({"botId": "bot", "artifactId": artifact.id,
        "metrics": {"bytes": 1500, "nodes": 30, "images": 3, "imageBytes": 300, "fonts": 2, "lcp": 200}});
    let answer = audit::call(&hub, "artifactMetrics", &second).unwrap();
    assert_eq!(answer["deltas"]["bytes"], 500);
    assert_eq!(answer["deltas"]["nodes"], -10, "a number that shrank is negative");
    assert_eq!(answer["deltas"]["images"], 1);
    assert_eq!(answer["deltas"]["imageBytes"], -200);
    assert_eq!(answer["deltas"]["fonts"], 1);
    assert!((answer["deltas"]["lcp"].as_f64().unwrap() - 79.5).abs() < 0.01);
    assert_eq!(answer["previous"]["metrics"]["bytes"], 1_000);

    // Reading without a run answers the last one with the same comparison.
    let read = audit::call(&hub, "artifactMetrics", &json!({"botId": "bot", "artifactId": artifact.id})).unwrap();
    assert_eq!(read["metrics"]["bytes"], 1_500);
    assert_eq!(read["deltas"]["nodes"], -10);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_batch_lists_the_changed_artifacts_most_changed_first() {
    let changed = vec![json!({"artifactId": "a", "percent": 1.25}), json!({"artifactId": "b", "percent": 40.0})];
    let answer = visual::summary(changed, 3, 1, Vec::new());
    assert_eq!(answer["total"], 3);
    assert_eq!(answer["stored"], 1);
    let listed = answer["changed"].as_array().unwrap();
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[0]["artifactId"], "b");
    assert_eq!(listed[1]["percent"], 1.25);
}

#[tokio::test]
async fn a_batch_with_no_artifacts_compares_nothing() {
    let dir = temp_dir("batch-empty");
    let hub = hub(&dir, None);
    let answer = visual::all(&hub, &json!({"botId": "bot"})).await.unwrap();
    assert_eq!(answer["total"], 0);
    assert!(answer["changed"].as_array().unwrap().is_empty());
    assert!(answer["failed"].as_array().unwrap().is_empty());
    std::fs::remove_dir_all(&dir).unwrap();
}
