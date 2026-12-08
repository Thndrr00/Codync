use super::*;
use crate::policy::{Decision, Request, evaluate, explain, trace, validate};
use crate::store::{Policy, PolicyEffect, PolicyLanguage};
use serde_json::json;

fn rule(name: &str, expression: &str, effect: PolicyEffect, language: PolicyLanguage) -> Policy {
    Policy {
        id: String::new(),
        name: name.into(),
        expression: expression.into(),
        effect,
        language,
        message: format!("{name} says no"),
        enabled: true,
        version: 0,
        updated_at: 0,
    }
}

fn cedar(name: &str, expression: &str, effect: PolicyEffect) -> Policy {
    rule(name, expression, effect, PolicyLanguage::Cedar)
}

fn cel(name: &str, expression: &str, effect: PolicyEffect) -> Policy {
    rule(name, expression, effect, PolicyLanguage::Cel)
}

#[test]
fn a_permit_rule_allows_exactly_what_it_names() {
    let policies =
        [cedar("Shells", r#"permit(principal, action, resource) when { tool.name == "shell" };"#, PolicyEffect::Allow)];
    assert!(evaluate(&policies, &Request::tool("shell")).allowed());
    let other = evaluate(&policies, &Request::tool("read_file"));
    assert!(other.denied(), "{other:?}");
    assert!(matches!(other, Decision::NoMatch { allowlist: true }), "an allow rule makes the list an allowlist");
    // A permit that doesn't match permits nothing.
    let unmatched =
        [cedar("Never", r#"permit(principal, action, resource) when { tool.name == "never" };"#, PolicyEffect::Allow)];
    assert!(evaluate(&unmatched, &Request::tool("shell")).denied());
}

#[test]
fn a_forbid_rule_beats_a_permit_rule() {
    let policies = [
        cedar("Everything", "permit(principal, action, resource);", PolicyEffect::Allow),
        cedar(
            "No shell",
            r#"forbid(principal, action, resource) when { tool.kind == "execute" };"#,
            PolicyEffect::Deny,
        ),
    ];
    let decision = evaluate(&policies, &Request::tool("shell"));
    assert!(decision.denied(), "{decision:?}");
    assert_eq!(decision.rule().map(|rule| rule.name.as_str()), Some("No shell"));
    // A call the forbid doesn't name is still permitted.
    assert!(evaluate(&policies, &Request::tool("read_file")).allowed());
}

#[test]
fn an_unsupported_construct_is_refused_with_its_line() {
    let set = validate(&cedar(
        "Set",
        "permit(principal, action, resource)\nwhen { tool.name in [\"shell\"] };",
        PolicyEffect::Allow,
    ))
    .expect_err("a set literal is outside the subset")
    .to_string();
    assert!(set.contains("line 2"), "{set}");
    assert!(set.contains("set literals"), "{set}");
    let unknown = validate(&cedar(
        "Unknown",
        r#"permit(principal, action, resource) when { element.text == "x" };"#,
        PolicyEffect::Allow,
    ))
    .expect_err("an unknown attribute is outside the subset")
    .to_string();
    assert!(unknown.contains("line 1"), "{unknown}");
    assert!(unknown.contains("unknown attribute `element.text`"), "{unknown}");
    let entity = validate(&cedar("Entity", "permit(principal is User, action, resource);", PolicyEffect::Allow))
        .expect_err("a specific entity is outside the subset")
        .to_string();
    assert!(entity.contains("line 1"), "{entity}");
    assert!(entity.contains("principal is"), "{entity}");
}

#[test]
fn a_mixed_effect_is_refused_at_its_statement() {
    let refusal = translate(
        "permit(principal, action, resource);\nforbid(principal, action, resource) when { true };",
        PolicyEffect::Allow,
    )
    .expect_err("one rule holds one effect")
    .to_string();
    assert!(refusal.contains("line 2"), "{refusal}");
    assert!(refusal.contains("forbid"), "{refusal}");
    assert!(refusal.contains("allow"), "{refusal}");
}

#[test]
fn when_unless_and_comments_translate() {
    let source = "// reads and writes\npermit(principal, action, resource)\n  when { tool.kind == \"edit\" || tool.kind == \"read\" }\n  unless { command == \"rm\" };";
    let translated = translate(source, PolicyEffect::Allow).expect("supported");
    assert!(translated.contains(r#"tool.kind == "edit""#), "{translated}");
    assert!(translated.contains("||"), "{translated}");
    assert!(translated.contains(r#"!(command == "rm")"#), "{translated}");
    // Two statements of the same effect are either.
    let either = translate(
        "permit(principal, action, resource) when { tool.name == \"a\" };\npermit(principal, action, resource) when { tool.name == \"b\" };",
        PolicyEffect::Allow,
    )
    .expect("supported");
    assert!(either.contains("||"), "{either}");
}

#[test]
fn a_cel_rule_still_evaluates() {
    let policies = [cel("No shell", r#"tool.kind == "execute""#, PolicyEffect::Deny)];
    assert!(evaluate(&policies, &Request::tool("shell")).denied());
    assert!(!evaluate(&policies, &Request::tool("read_file")).denied());
    // A rule saved before the language field existed reads as CEL.
    let older: Policy =
        serde_json::from_value(json!({"name": "Older", "expression": "true", "effect": "deny", "enabled": true}))
            .expect("a rule without a language");
    assert_eq!(older.language, PolicyLanguage::Cel);
}

#[test]
fn the_what_if_traces_a_cedar_rule() {
    let policies =
        [cedar("Reads", r#"permit(principal, action, resource) when { tool.kind == "read" };"#, PolicyEffect::Allow)];
    let request = Request { file_path: "notes.md".into(), ..Request::tool("read_file") };
    let traced = trace(&policies, &request);
    assert_eq!(traced.len(), 1);
    assert!(traced[0].matched);
    let decision = evaluate(&policies, &request);
    assert!(decision.allowed(), "{decision:?}");
    assert!(explain(&decision, &request).contains("Reads"));
}

#[test]
fn a_cedar_rule_agrees_with_its_cel_equivalent() {
    let cedar_rule = cedar(
        "Edits",
        r#"permit(principal, action, resource) when { tool.kind == "edit" && !(file.path == "") };"#,
        PolicyEffect::Allow,
    );
    let cel_rule = cel("Edits", r#"tool.kind == "edit" && !(file.path == "")"#, PolicyEffect::Allow);
    let requests = [
        Request::tool("edit_file"),
        Request { file_path: "src/main.rs".into(), ..Request::tool("edit_file") },
        Request::tool("shell"),
    ];
    for request in requests {
        assert_eq!(
            evaluate(std::slice::from_ref(&cedar_rule), &request),
            evaluate(std::slice::from_ref(&cel_rule), &request),
            "{request:?}"
        );
    }
}

#[test]
fn a_rule_keeps_its_language_in_the_store() {
    let store = crate::store::tests::temp_store();
    let saved = store
        .save_policy(cedar("Shells", "permit(principal, action, resource);", PolicyEffect::Allow))
        .expect("a Cedar rule is saved");
    assert_eq!(saved.language, PolicyLanguage::Cedar);
    let listed = store.policies().expect("the list reads");
    assert_eq!(listed[0].language, PolicyLanguage::Cedar);
}

#[test]
fn an_in_operator_is_refused_not_guessed() {
    let refusal =
        translate(r#"permit(principal, action, resource) when { tool.name in "shell" };"#, PolicyEffect::Allow)
            .expect_err("in compares entities")
            .to_string();
    assert!(refusal.contains("line 1"), "{refusal}");
    assert!(refusal.contains("`in`"), "{refusal}");
}
