//! 確認 `answer` の確かめの問いの文 `confirm.question` の受け入れ試験（語彙 v1.11。PACK-54・D-150、#2514）。
//!
//! - 判定の範囲: validate・compile の受け入れ・拒否・語彙の版の照合と、IR に載る値
//! - 限界: `pack.vocab` を省いた教材と、モジュールの引数（`${}`）を通した `question` は見ない
//! - 範囲外: 画面に出すこと（web の試験）、旧いエンジンでの振る舞い（再現しない）
//!
//! 試験では `unwrap` を使ってよい。

mod common;

use common::{assert_no_secret, Tmp, SECRET};

use fandhe_workshop_contract::ir::Ir;
use fandhe_workshop_pack::compile::compile_dir;
use fandhe_workshop_pack::validate::validate_dir;
use fandhe_workshop_pack::{DiagCode, Diagnostic};

const OPTIONS: &str =
    "options: [{id: o1, label: X, correct: true}, {id: o2, label: Y, correct: false}]";

/// Step `a` の `confirm` に `extra`（先頭に `, ` を含む）を挿した教材。
fn pack(vocab: &str, kind: &str, extra: &str) -> Tmp {
    let t = Tmp::new("confirm-question");
    let workshop = format!(
        "pack: {{id: p, title: t, version: '0', ir_format: 1, guidance: A, vocab: \"{vocab}\"}}\nrejections: {{rj-a: {{category: not_in_this_step, message: m, next_action: n}}}}\n"
    );
    t.put("workshop.yaml", workshop.as_bytes());
    let confirm = match kind {
        "answer" => format!("{{kind: answer, on_wrong: rj-a, {OPTIONS}{extra}}}"),
        _ => format!("{{kind: approve{extra}}}"),
    };
    let chapter = format!(
        "id: c1\ntitle: C\nstarts: [{{id: s1, node: a}}]\nsteps:\n  - id: a\n    title: A\n    body: a.md\n    input: {{kind: choice, options: [{{id: o1, label: X}}, {{id: o2, label: Y}}]}}\n    confirm: {confirm}\n    next: [{{to: b}}]\n  - {{id: b, title: B, final: true}}\n"
    );
    t.put("chapters/c1/chapter.yaml", chapter.as_bytes());
    t.put("chapters/c1/a.md", b"# a\n");
    t
}

fn codes(d: &[Diagnostic]) -> Vec<DiagCode> {
    d.iter().map(Diagnostic::code).collect()
}

#[test]
fn question_passes_validate_and_reaches_the_ir() {
    let t = pack("1.11", "answer", ", question: どれが正しいか");
    let d = validate_dir(&t.0);
    assert!(d.is_empty(), "{d:?}");
    let ir: Ir = serde_json::from_slice(&compile_dir(&t.0).unwrap()).unwrap();
    let step = &ir
        .nodes
        .iter()
        .find(|n| n.uid.ends_with("/a"))
        .unwrap()
        .step;
    assert_eq!(step.confirm.as_ref().unwrap()["question"], "どれが正しいか");
}

#[test]
fn absent_question_keeps_the_ir_without_the_field() {
    let t = pack("1.10", "answer", "");
    assert!(validate_dir(&t.0).is_empty());
    let ir = String::from_utf8(compile_dir(&t.0).unwrap()).unwrap();
    assert!(!ir.contains("question"));
}

#[test]
fn blank_question_is_a_structure_error_without_the_value() {
    for q in ["''", "' '", "\"\\u3000\""] {
        let t = pack("1.11", "answer", &format!(", question: {q}"));
        let v = validate_dir(&t.0);
        assert_eq!(codes(&v), [DiagCode::Structure], "{q}");
        let c = compile_dir(&t.0).expect_err("compile must fail");
        assert_eq!(codes(&c), [DiagCode::Structure], "{q}");
    }
    let t = pack("1.11", "approve", &format!(", question: {SECRET}"));
    let v = validate_dir(&t.0);
    assert_eq!(
        codes(&v),
        [DiagCode::Parse],
        "answer 以外の確認には書けない"
    );
    assert_no_secret(&v);
}

#[test]
fn question_below_vocab_1_11_is_mismatch() {
    let v = validate_dir(&pack("1.10", "answer", ", question: どれか").0);
    assert_eq!(codes(&v), [DiagCode::VocabMismatch]);
}

#[test]
fn null_question_is_not_a_use_below_vocab_1_11() {
    let v = validate_dir(&pack("1.10", "answer", ", question: null").0);
    assert!(v.is_empty(), "{v:?}");
}
