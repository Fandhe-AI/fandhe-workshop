//! 教材の欄 `pack.round_starts`・`pack.lo_titles` の受け入れ試験（語彙 v1.10。REVIEW-11、#1102）。
//!
//! パック側の約束だけを見る。画面の結線と、欄を足した教材で前の履歴が開くこと
//! （`crates/core/tests/history_open.rs`）は別の試験が持つ。試験では `unwrap` を使ってよい。

mod common;

use common::Tmp;
use fandhe_workshop_contract::{content_hash::content_hash, ir::Ir};
use fandhe_workshop_pack::compile::compile_dir;
use fandhe_workshop_pack::validate::validate_dir;
use fandhe_workshop_pack::{DiagCode, Diagnostic};

const FIELDS: &str = ", round_starts: [c2], lo_titles: {LO-1: 変化を見つける}";

/// 章 `c1`・`c2` を持つ教材。`extra` は `pack:` の欄に挿す文字列（先頭に `, ` を含む）。
fn pack(vocab: &str, extra: &str) -> Tmp {
    let t = Tmp::new("rounds");
    let workshop = format!(
        "pack: {{id: p, title: t, version: '0', ir_format: 1, guidance: A, vocab: \"{vocab}\"{extra}}}\n"
    );
    t.put("workshop.yaml", workshop.as_bytes());
    for c in ["c1", "c2"] {
        let chapter = format!(
            "id: {c}\ntitle: C\nstarts: [{{id: s-{c}, node: {c}-a}}]\nsteps:\n  - id: {c}-a\n    title: A\n    body: a.md\n    final: true\n"
        );
        t.put(&format!("chapters/{c}/chapter.yaml"), chapter.as_bytes());
        t.put(&format!("chapters/{c}/a.md"), b"body\n");
    }
    t
}

fn ir_json(t: &Tmp) -> String {
    String::from_utf8(compile_dir(&t.0).unwrap_or_else(|d| panic!("{d:?}"))).unwrap()
}

fn codes(d: &[Diagnostic]) -> Vec<DiagCode> {
    d.iter().map(Diagnostic::code).collect()
}

#[test]
fn round_fields_are_in_ir() {
    let t = pack("1.10", FIELDS);
    assert!(validate_dir(&t.0).is_empty());
    let ir: Ir = serde_json::from_str(&ir_json(&t)).unwrap();
    assert!(ir.pack.round_starts.iter().eq(["c2"]));
    assert_eq!(ir.pack.lo_titles["LO-1"], "変化を見つける");
}

#[test]
fn absent_or_empty_round_fields_keep_the_same_bytes_and_hash() {
    let absent = ir_json(&pack("1.9", ""));
    assert!(!absent.contains("round_starts") && !absent.contains("lo_titles"));
    let empty = pack("1.9", ", round_starts: [], lo_titles: {}");
    assert!(validate_dir(&empty.0).is_empty());
    assert_eq!(ir_json(&empty), absent);
    // 欄を足す前（092a4a43）に同じ教材から得た値。章の題（D-151）はその後に足した欄のため除く。
    let mut ir: Ir = serde_json::from_str(&absent).unwrap();
    ir.chapter_titles.clear();
    assert_eq!(
        content_hash(&ir).unwrap().as_str(),
        "fbcc98d53fa91730782b056a7f5ead71b3e58655aa6dd0a6d3ec054aaf9c1496"
    );
}

#[test]
fn wrong_round_fields_are_structure_errors() {
    for extra in [
        ", round_starts: [c9]",
        ", round_starts: [c1]",
        ", round_starts: ['']",
        ", lo_titles: {LO-1: ' '}",
        ", lo_titles: {'': 名前}",
    ] {
        let t = pack("1.10", extra);
        assert_eq!(codes(&validate_dir(&t.0)), [DiagCode::Structure], "{extra}");
        let c = compile_dir(&t.0).expect_err("compile must fail");
        assert_eq!(codes(&c), [DiagCode::Structure], "{extra}");
    }
}

#[test]
fn wrong_types_are_parse_errors() {
    for extra in [
        ", round_starts: c2",
        ", round_starts: [[c2]]",
        ", lo_titles: [LO-1]",
        ", lo_titles: {LO-1: [x]}",
    ] {
        let c = compile_dir(&pack("1.10", extra).0).expect_err("compile must fail");
        assert_eq!(codes(&c), [DiagCode::Parse], "{extra}");
    }
}

#[test]
fn round_fields_below_vocab_1_10_are_mismatch() {
    for extra in [", round_starts: [c2]", ", lo_titles: {LO-1: 名前}"] {
        let v = validate_dir(&pack("1.9", extra).0);
        assert_eq!(codes(&v), [DiagCode::VocabMismatch], "{extra}");
    }
}
