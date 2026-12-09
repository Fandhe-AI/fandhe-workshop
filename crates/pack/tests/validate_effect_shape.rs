//! 状態変化の項目の誤った形を、`validate` が `compile` と同じ判定（`effect_check`）で `E-PARSE` にする試験（#2552）。
//!
//! 判定の範囲: 開始点の `effects`・Step の `on_enter`・`on_achieved`・`processing[].effects`・
//! `rules[].outcome.effects` の各要素の形。誤りの例は `remove: { path: … }`（正しくは経路の文字列）。
//! 範囲外: 語の意味（存在しない要素への `remove` は `E-REF-ELEMENT`。`missing_elements.rs`）。

mod common;

use common::{Tmp, WORKSHOP};

use fandhe_workshop_pack::compile::compile_dir;
use fandhe_workshop_pack::validate::validate_dir;
use fandhe_workshop_pack::{DiagCode, Diagnostic};

const BAD: &str = "{remove: {path: x}}";

/// 章の Step `a` の欄（`step_extra`）・開始点の `effects`・規則の `outcome` を差し込んだパック。
fn pack(step_extra: &str, start_effects: &str, outcome: &str) -> Tmp {
    let t = Tmp::new("validate-effect-shape");
    t.put("workshop.yaml", WORKSHOP.as_bytes());
    t.put(
        "chapters/c1/chapter.yaml",
        format!(
            "id: c1\ntitle: C\nstarts: [{{id: s1, node: a, effects: {start_effects}}}]\nsteps:\n  - {{id: a, title: A, next: [{{to: b}}], input: {{kind: choice, options: [{{id: ok, label: OK}}]}}, rules: [{{id: r-a, on: {{option: ok}}, outcome: {outcome}}}], confirm: {{kind: none, reason: r}}{step_extra}}}\n  - {{id: b, title: B, final: true}}\n"
        )
        .as_bytes(),
    );
    t
}

fn ok_outcome() -> &'static str {
    "{kind: accept}"
}

/// `validate` と `compile` の両方が、ちょうど 1 件の `E-PARSE` を同じ項目・同じ文面で出す。
fn assert_one_parse(t: &Tmp, item: &str, prefix: &str) {
    let v = validate_dir(&t.0);
    let c = compile_dir(&t.0).err().unwrap_or_default();
    for (name, d) in [("validate", &v), ("compile", &c)] {
        assert_eq!(d.len(), 1, "{name}: {d:?}");
        assert_eq!(d[0].code(), DiagCode::Parse, "{name}: {d:?}");
        assert_eq!(d[0].item(), item, "{name}: {d:?}");
        assert!(d[0].message().starts_with(prefix), "{name}: {d:?}");
    }
    assert_eq!(msgs(&v), msgs(&c));
}

fn msgs(d: &[Diagnostic]) -> Vec<String> {
    d.iter().map(|x| x.message().to_string()).collect()
}

#[test]
fn issue2552_on_enter_and_on_achieved() {
    let t = pack(&format!(", on_enter: [{BAD}]"), "[]", ok_outcome());
    assert_one_parse(&t, "step:a", "on_enter[0]: ");
    let t = pack(
        &format!(", on_achieved: [{{set_flag: f}}, {BAD}]"),
        "[]",
        ok_outcome(),
    );
    assert_one_parse(&t, "step:a", "on_achieved[1]: ");
}

#[test]
fn issue2552_processing_and_start() {
    let t = pack(
        &format!(", processing: [{{name: p, effects: [{BAD}]}}]"),
        "[]",
        ok_outcome(),
    );
    assert_one_parse(&t, "step:a", "processing[0].effects[0]: ");
    let t = pack("", &format!("[{BAD}]"), ok_outcome());
    assert_one_parse(&t, "start:s1", "effects[0]: ");
}

#[test]
fn issue2552_rule_outcome_effects() {
    let t = pack(
        "",
        "[]",
        &format!("{{kind: accept, effects: [{{put: {{path: y}}}}, {BAD}]}}"),
    );
    assert_one_parse(&t, "step:a", "rules[0].outcome.effects[1]: ");
}

#[test]
fn issue2552_put_with_a_string_is_e_parse_too() {
    let t = pack(", on_enter: [{put: y}]", "[]", ok_outcome());
    assert_one_parse(&t, "step:a", "on_enter[0]: ");
}

#[test]
fn issue2552_correct_shapes_pass_both() {
    let t = pack(
        ", on_enter: [{put: {path: x}}], on_achieved: [{remove: x}], processing: [{name: p, effects: [{set_flag: f}]}]",
        "[{put: {path: z}}]",
        "{kind: accept, effects: [{remove: z}]}",
    );
    assert_eq!(validate_dir(&t.0), Vec::<Diagnostic>::new());
    assert!(compile_dir(&t.0).is_ok());
}

#[test]
fn issue2552_rule_outcome_effects_must_be_a_list() {
    let t = pack("", "[]", "{kind: accept, effects: {remove: x}}");
    assert_one_parse(&t, "step:a", "rules[0].outcome.effects: must be a list");
}
