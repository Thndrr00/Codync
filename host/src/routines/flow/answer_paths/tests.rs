use super::*;
use crate::store::StepStatus;
use serde_json::json;

fn node(id: &str, kind: NodeKind, answer: &str, check: &str, instruction: &str) -> GraphNode {
    GraphNode {
        id: id.to_owned(),
        kind,
        spec: NodeSpec { answer: answer.to_owned(), check: check.to_owned() },
        instruction: instruction.to_owned(),
    }
}

fn edge(from: &str, to: &str) -> GraphEdge {
    GraphEdge { from: from.to_owned(), to: to.to_owned(), branch: None, is_loop: false }
}

fn branch(from: &str, to: &str, outcome: &str) -> GraphEdge {
    GraphEdge { from: from.to_owned(), to: to.to_owned(), branch: Some(outcome.to_owned()), is_loop: false }
}

fn status(pairs: &[(&str, StepStatus)]) -> BTreeMap<String, StepStatus> {
    pairs.iter().map(|(id, status)| ((*id).to_owned(), *status)).collect()
}

fn loop_edge(from: &str, to: &str) -> GraphEdge {
    GraphEdge { from: from.to_owned(), to: to.to_owned(), branch: None, is_loop: true }
}

fn rounds(pairs: &[(&str, u32)]) -> BTreeMap<String, u32> {
    pairs.iter().map(|(id, round)| ((*id).to_owned(), *round)).collect()
}

#[test]
fn a_step_whose_only_supplier_failed_fails_clearly() {
    let mut graph = Graph::default();
    graph.nodes.insert("a".to_owned(), node("a", NodeKind::Agent, "count: int", "", ""));
    graph.nodes.insert("b".to_owned(), node("b", NodeKind::Agent, "", "", "Use {{count}}"));
    graph.edges.push(edge("a", "b"));

    assert!(step_answer_gap(&graph, "b", &status(&[("a", StepStatus::Succeeded)])).is_none());
    let gap = step_answer_gap(&graph, "b", &status(&[("a", StepStatus::Failed)])).expect("a gap");
    assert_eq!(gap, AnswerGap::Source { names: "count".to_owned() });
    assert!(gap.text().contains("Run those steps again first"));
    let gap = step_answer_gap(&graph, "b", &status(&[("a", StepStatus::Cancelled)])).expect("a stopped supplier");
    assert!(matches!(gap, AnswerGap::Source { .. }));
}

#[test]
fn an_unknown_name_with_typed_steps_before_it_fails_the_step() {
    let mut graph = Graph::default();
    graph.nodes.insert("a".to_owned(), node("a", NodeKind::Agent, "count: int", "", ""));
    graph.nodes.insert("b".to_owned(), node("b", NodeKind::Agent, "", "", "Use {{missing}}"));
    graph.edges.push(edge("a", "b"));
    let gap = step_answer_gap(&graph, "b", &status(&[("a", StepStatus::Succeeded)])).expect("a setup gap");
    assert!(matches!(gap, AnswerGap::Setup { .. }), "{gap:?}");

    // With no typed step before it, `{{...}}` stays literal for older flows.
    let mut old = Graph::default();
    old.nodes.insert("b".to_owned(), node("b", NodeKind::Agent, "", "", "Use {{missing}}"));
    assert!(step_answer_gap(&old, "b", &BTreeMap::new()).is_none());
}

#[test]
fn a_check_field_no_step_gives_fails_the_step() {
    let mut graph = Graph::default();
    graph.nodes.insert("a".to_owned(), node("a", NodeKind::Agent, "count: int", "", ""));
    graph.nodes.insert("c".to_owned(), node("c", NodeKind::Condition, "", "missing > 2", ""));
    graph.edges.push(edge("a", "c"));
    let problems = graph_problems(&graph);
    assert!(
        problems.iter().any(|p| matches!(p, GraphProblem::Field { name, .. } if name == "missing")),
        "{problems:?}"
    );
}

#[test]
fn starting_a_workflow_checks_its_input_against_the_triggers_fields() {
    let fields = answers::fields_of(&NodeSpec { answer: "count: int; name: text".to_owned(), check: String::new() });
    assert!(run_input_problems(&fields, None).iter().any(|p| p.problem == Problem::Json));
    assert!(
        run_input_problems(&fields, Some(&json!({"Count": 3, "name": "Ada"})))
            .iter()
            .any(|p| p.name == "Count" && p.problem == Problem::Unknown)
    );
    assert!(
        run_input_problems(&fields, Some(&json!({"count": 3})))
            .iter()
            .any(|p| p.name == "name" && p.problem == Problem::Missing)
    );
    assert!(run_input_problems(&fields, Some(&json!({"data": {"count": 3, "name": "Ada"}}))).is_empty());
    assert!(run_input_problems(&fields, Some(&json!({"count": 3, "name": "Ada", "source": "manual"}))).is_empty());
    assert!(run_input_problems(&[], Some(&json!({}))).is_empty(), "a start with no answer fields is unchanged");

    // A webhook body with a wrong-cased field is refused, but extra keys are kept.
    assert!(webhook_problems(&fields, &json!({"count": 3, "name": "Ada", "source": "svc"})).is_empty());
    let wrong = webhook_problems(&fields, &json!({"Count": 3, "name": "Ada"}));
    assert!(
        wrong.iter().any(|problem| problem.name == "Count" && problem.problem == answers::Problem::Unknown),
        "{wrong:?}"
    );
}

#[test]
fn a_retry_uses_the_answer_fields_of_the_run_not_the_edited_workflow() {
    let current = answers::fields_of(&NodeSpec { answer: "new: text".to_owned(), check: String::new() });
    let ran = answers::fields_of(&NodeSpec { answer: "old: int".to_owned(), check: String::new() });
    assert_eq!(with_run_spec(&current, Some(&ran))[0].name, "old");
    assert_eq!(with_run_spec(&current, None)[0].name, "new");
}

#[test]
fn a_looped_step_reads_a_later_supplier_only_once_it_has_run_this_round() {
    // a → b → c, with c reading both a (earlier in the round) and b (later), and c → a looping back.
    let mut graph = Graph::default();
    graph.nodes.insert("a".to_owned(), node("a", NodeKind::Agent, "a: text", "", ""));
    graph.nodes.insert("b".to_owned(), node("b", NodeKind::Agent, "b: text", "", ""));
    graph.nodes.insert("c".to_owned(), node("c", NodeKind::Agent, "", "", "Use {{a}} and {{b}}"));
    graph.edges.push(edge("a", "b"));
    graph.edges.push(edge("b", "c"));
    graph.edges.push(edge("a", "c"));
    graph.edges.push(loop_edge("c", "a"));

    let all = answer_sources(&graph, &forward_edges(&graph), "c");
    assert!(all.iter().any(|source| source.node_id == "a") && all.iter().any(|source| source.node_id == "b"));

    // Round 2: a has a fresh answer, b still only has round 1's, so b must not be read yet.
    let read = readable_sources_in_round(&graph, "c", 2, &rounds(&[("a", 2), ("b", 1)]));
    assert!(read.iter().any(|source| source.node_id == "a"), "the earlier supplier is read");
    assert!(!read.iter().any(|source| source.node_id == "b"), "the later supplier's stale answer is held back");
    // When b runs again, c may read both answers and run once for this round.
    let read = readable_sources_in_round(&graph, "c", 2, &rounds(&[("a", 2), ("b", 2)]));
    assert_eq!(read.len(), 2);
}

#[test]
fn a_step_outside_a_loop_keeps_stable_suppliers_and_waits_for_loop_ones() {
    let mut graph = Graph::default();
    graph.nodes.insert("a".to_owned(), node("a", NodeKind::Agent, "a: text", "", ""));
    graph.nodes.insert("b".to_owned(), node("b", NodeKind::Agent, "", "", ""));
    graph.nodes.insert("z".to_owned(), node("z", NodeKind::Agent, "z: text", "", ""));
    graph.nodes.insert("d".to_owned(), node("d", NodeKind::Agent, "", "", "Use {{a}} and {{z}}"));
    graph.edges.push(edge("a", "b"));
    graph.edges.push(loop_edge("b", "a"));
    graph.edges.push(edge("a", "d"));
    graph.edges.push(edge("z", "d"));

    let read = readable_sources_in_round(&graph, "d", 2, &rounds(&[("a", 1), ("z", 1)]));
    assert!(read.iter().any(|source| source.node_id == "z"), "a supplier outside the loop never changes");
    assert!(!read.iter().any(|source| source.node_id == "a"), "the loop's old answer is held back");
    let read = readable_sources_in_round(&graph, "d", 2, &rounds(&[("a", 2), ("z", 1)]));
    assert_eq!(read.len(), 2, "both are read once the loop has run again");
}

#[test]
fn a_step_runs_at_most_once_in_one_round() {
    let ran = rounds(&[("c", 2)]);
    assert!(!may_run_in_round("c", 2, &ran), "a loop-back in the same round does not run it twice");
    assert!(may_run_in_round("c", 3, &ran), "the next round runs it again");
    assert!(may_run_in_round("d", 2, &ran), "a step that has not run still may");
}

#[test]
fn run_one_step_refuses_a_source_that_failed_last_time() {
    let sources = vec!["a".to_owned(), "b".to_owned()];
    let good = status(&[("a", StepStatus::Succeeded), ("b", StepStatus::Succeeded)]);
    assert!(stale_seed_problem(&sources, &good).is_none());
    let bad = status(&[("a", StepStatus::Succeeded), ("b", StepStatus::Failed)]);
    assert!(stale_seed_problem(&sources, &bad).is_some_and(|text| text.contains("b")));
    let stopped = status(&[("a", StepStatus::Cancelled), ("b", StepStatus::Succeeded)]);
    assert!(stale_seed_problem(&sources, &stopped).is_some_and(|text| text.contains("a")));
}

#[test]
fn a_field_missing_on_one_path_into_a_step_is_reported() {
    let mut graph = Graph::default();
    graph.nodes.insert("t1".to_owned(), node("t1", NodeKind::Trigger, "", "", ""));
    graph.nodes.insert("t2".to_owned(), node("t2", NodeKind::Trigger, "", "", ""));
    graph.nodes.insert("a".to_owned(), node("a", NodeKind::Agent, "name: text", "", ""));
    graph.nodes.insert("b".to_owned(), node("b", NodeKind::Agent, "", "", "Use {{name}}"));
    graph.edges.push(edge("t1", "a"));
    graph.edges.push(edge("a", "b"));
    graph.edges.push(edge("t2", "b"));

    let problems = graph_problems(&graph);
    assert!(problems.iter().any(|p| matches!(p, GraphProblem::Path { name, .. } if name == "name")), "{problems:?}");

    // Marking the field optional means a path without it is fine.
    graph.nodes.insert("a".to_owned(), node("a", NodeKind::Agent, "name?: text", "", ""));
    let problems = graph_problems(&graph);
    assert!(!problems.iter().any(|p| matches!(p, GraphProblem::Path { .. })), "{problems:?}");
}

#[test]
fn one_field_from_two_steps_in_the_same_run_is_reported() {
    let mut graph = Graph::default();
    graph.nodes.insert("t".to_owned(), node("t", NodeKind::Trigger, "", "", ""));
    graph.nodes.insert("a".to_owned(), node("a", NodeKind::Agent, "name: text", "", ""));
    graph.nodes.insert("b".to_owned(), node("b", NodeKind::Agent, "name: text", "", ""));
    graph.nodes.insert("c".to_owned(), node("c", NodeKind::Agent, "", "", "Use {{name}}"));
    graph.edges.push(edge("t", "a"));
    graph.edges.push(edge("t", "b"));
    graph.edges.push(edge("a", "c"));
    graph.edges.push(edge("b", "c"));

    let problems = graph_problems(&graph);
    assert!(
        problems.iter().any(|p| matches!(p, GraphProblem::Repeated { name, .. } if name == "name")),
        "{problems:?}"
    );

    // A condition that takes one of the two branches gives only one supplier per path.
    graph.nodes.insert("cond".to_owned(), node("cond", NodeKind::Condition, "", "urgent", ""));
    graph.edges.retain(|e| !(e.from == "t" && (e.to == "a" || e.to == "b")));
    graph.edges.push(edge("t", "cond"));
    graph.edges.push(branch("cond", "a", "no"));
    graph.edges.push(branch("cond", "b", "yes"));
    let problems = graph_problems(&graph);
    assert!(!problems.iter().any(|p| matches!(p, GraphProblem::Repeated { .. })), "{problems:?}");
}

#[test]
fn the_other_branch_of_a_condition_does_not_give_the_field() {
    let mut graph = Graph::default();
    graph.nodes.insert("t".to_owned(), node("t", NodeKind::Trigger, "", "", ""));
    graph.nodes.insert("cond".to_owned(), node("cond", NodeKind::Condition, "", "urgent", ""));
    graph.nodes.insert("a".to_owned(), node("a", NodeKind::Agent, "name: text", "", ""));
    graph.nodes.insert("b".to_owned(), node("b", NodeKind::Agent, "", "", "Use {{name}}"));
    graph.edges.push(edge("t", "cond"));
    graph.edges.push(branch("cond", "a", "yes"));
    graph.edges.push(branch("cond", "b", "no"));
    graph.edges.push(edge("a", "b"));

    let problems = graph_problems(&graph);
    assert!(problems.iter().any(|p| matches!(p, GraphProblem::Path { name, .. } if name == "name")), "{problems:?}");
}

#[test]
fn answers_from_finished_suppliers_are_merged_for_templates() {
    let source = AnswerSource {
        node_id: "a".to_owned(),
        fields: answers::fields_of(&NodeSpec { answer: "name: text; count: int".to_owned(), check: String::new() }),
    };
    let outputs = BTreeMap::from([("a".to_owned(), "{\"name\":\"Ada\",\"count\":3}".to_owned())]);
    let values = answers_from(&[source], &outputs);
    assert_eq!(values["name"].1, answers::AnswerValue::Text("Ada".to_owned()));
    assert_eq!(values["count"].1, answers::AnswerValue::Integer(3));
    let model = template_values(&values, false);
    assert_eq!(model["name"], "\"Ada\"", "text is JSON inside a model prompt");
    assert_eq!(model["count"], "3");
    let person = template_values(&values, true);
    assert_eq!(person["name"], "Ada", "a person sees plain text");
}

#[test]
fn a_qualified_field_name_resolves_to_its_supplier_instead_of_staying_literal() {
    // OpenBot inventory A.23: two steps give `count`, so the editor writes `{{B.count}}`. The host
    // must resolve that chip to B's value, both in the editor check and in the run's instruction.
    assert_eq!(answers::template_names("Use {{B.count}} now"), vec!["B.count".to_owned()]);
    assert!(answers::valid_reference("B.count"));
    assert!(!answers::valid_reference("A.B.count"), "only one qualifier is allowed");
    let check = answers::parse_check("B.count > 2").expect("a qualified check");
    assert_eq!(check[0][0].name, "B.count");

    let sources = [
        AnswerSource {
            node_id: "a".to_owned(),
            fields: answers::fields_of(&NodeSpec { answer: "count: int".to_owned(), check: String::new() }),
        },
        AnswerSource {
            node_id: "b".to_owned(),
            fields: answers::fields_of(&NodeSpec { answer: "count: int".to_owned(), check: String::new() }),
        },
    ];
    let outputs =
        BTreeMap::from([("a".to_owned(), "{\"count\":1}".to_owned()), ("b".to_owned(), "{\"count\":9}".to_owned())]);
    let by_name = answers_from(&sources, &outputs);
    assert_eq!(by_name["a.count"].1, answers::AnswerValue::Integer(1));
    assert_eq!(by_name["b.count"].1, answers::AnswerValue::Integer(9));
    assert_eq!(by_name["B.count"].1, answers::AnswerValue::Integer(9), "the editor's label resolves too");
    let model = template_values(&by_name, false);
    assert_eq!(answers::fill_template("Use {{B.count}}", &model), "Use 9");
    assert_eq!(answers::fill_template("Use {{b.count}}", &model), "Use 9");

    let mut graph = Graph::default();
    graph.nodes.insert("a".to_owned(), node("a", NodeKind::Agent, "count: int", "", ""));
    graph.nodes.insert("b".to_owned(), node("b", NodeKind::Agent, "count: int", "", ""));
    graph.nodes.insert("c".to_owned(), node("c", NodeKind::Agent, "", "", "Use {{B.count}}"));
    graph.edges.push(edge("a", "c"));
    graph.edges.push(edge("b", "c"));
    let problems = graph_problems(&graph);
    assert!(
        !problems.iter().any(|p| matches!(p, GraphProblem::Template { .. } | GraphProblem::Repeated { .. })),
        "{problems:?}"
    );
    assert!(
        step_answer_gap(&graph, "c", &status(&[("a", StepStatus::Succeeded), ("b", StepStatus::Succeeded)])).is_none()
    );
}
