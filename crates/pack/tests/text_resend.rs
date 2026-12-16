//! 確認待ちの間の自然文の送り直し（#2553・D-157）の結合試験。
//!
//! 判定の範囲: 架空の教材（自然文の Step 3 つ）を `fandhe-pack test` とライブラリの `Session` に通し、次を確かめる。
//! - 受付の後、確認の前に同じ Step へ自然文を送り直すと、受付（`accepted:free_text_unjudged`）になる（#2553 の再現）
//! - 送り直しは受付の効果を適用し直さず、Step は受付済みのまま。確認の操作で初めて達成になる（R-22）
//! - 送り直しでも範囲の判定は効く（長すぎる文は `bad_arg_shape`）
//! - `on.text` の規則に `when` がある Step・`processing` を持つ Step は、送り直しを `not_in_this_step` で断る
//!
//! 範囲外: 画面の入力欄から送ること（画面は入力を core にそのまま渡し、判定は core だけが行う）。
//! 試験では `unwrap` を使ってよい。

mod common;

use std::path::Path;
use std::process::Command;

use common::Tmp;
use fandhe_workshop_contract::judgment::{Judgment, RejectCategory};
use fandhe_workshop_core::addr::{Generation, StepUid};
use fandhe_workshop_core::event::Event;
use fandhe_workshop_core::input::{Input, Op};
use fandhe_workshop_core::session::{RunState, SessionState, Slice};
use fandhe_workshop_core::step_status::StepStatus;
use fandhe_workshop_core::{load_ir, Session};
use fandhe_workshop_pack::compile::compile_dir;

const WORKSHOP: &str = "\
pack: {id: p, title: t, version: '0', ir_format: 1, guidance: A}
rejections:
    rj-nits: {category: not_in_this_step, message: m, next_action: n}
    rj-shape: {category: bad_arg_shape, message: m, next_action: n}
    rj-note: {category: free_text_unjudged, message: m, next_action: n}
    rj-wrong: {category: not_in_this_step, message: m, next_action: n}
defaults:
    not_in_this_step: rj-nits
    bad_arg_shape: rj-shape
    free_text_unjudged: rj-note
";

// st-w は #2553 の再現の Step（効果だけ足した）。st-when・st-proc は送り直しを断る Step。
const CHAPTER: &str = "\
id: main
title: C
starts: [{id: s1, node: st-w}, {id: s2, node: st-when}, {id: s3, node: st-proc}]
steps:
    -   id: st-w
        title: 書く
        body: a.md
        next: [{to: st-when}]
        input: { kind: text, min: 1, max: 200 }
        rules:
            - { id: r-w, on: { text: true }, outcome: { kind: accept, effects: [{set_flag: written}] } }
        confirm:
            kind: answer
            on_wrong: rj-wrong
            options:
                - { id: a-ok, label: 見比べた, correct: true }
                - { id: a-ng, label: まだ, correct: false }
    -   id: st-when
        title: 条件つき
        body: a.md
        next: [{to: st-proc}]
        input: { kind: text, min: 1, max: 200 }
        rules:
            - { id: r-c, when: {flag: never}, on: { text: true }, outcome: { kind: accept } }
            - { id: r-d, on: { text: true }, outcome: { kind: accept } }
        confirm: { kind: approve }
    -   id: st-proc
        title: 処理つき
        body: a.md
        final: true
        input: { kind: text, min: 1, max: 200 }
        processing: [{name: p1}]
        rules:
            - { id: r-p, on: { text: true }, outcome: { kind: accept } }
        confirm: { kind: approve }
";

const SCRIPT: &str = "\
playthroughs:
    -   id: pt-resend
        end: main/st-when
        segments:
            -   start: s1
                steps:
                    - { text: 一度目, expect: \"accepted:free_text_unjudged\" }
                    - { text: 二度目, expect: \"accepted:free_text_unjudged\" }
                    - { choice: a-ok, expect: achieved }
error_inputs:
    -   id: e-resend-too-long
        start: s1
        pre:
            - { text: 一度目, expect: \"accepted:free_text_unjudged\" }
        input: { text: LONG, expect: \"rejected:bad_arg_shape\" }
    -   id: e-resend-when
        start: s2
        pre:
            - { text: 一度目, expect: \"accepted:free_text_unjudged\" }
        input: { text: 二度目, expect: \"rejected:not_in_this_step\" }
";

fn pack(tag: &str) -> Tmp {
    let t = Tmp::new(tag);
    t.put("workshop.yaml", WORKSHOP.as_bytes());
    t.put("chapters/main/chapter.yaml", CHAPTER.as_bytes());
    t.put("chapters/main/a.md", b"# a\n");
    t.put(
        "tests/playthrough.yaml",
        SCRIPT.replace("LONG", &"x".repeat(201)).as_bytes(),
    );
    t
}

fn cli_test(dir: &Path) -> (Option<i32>, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_fandhe-pack"))
        .arg("test")
        .arg(dir)
        .output()
        .unwrap();
    (
        o.status.code(),
        String::from_utf8_lossy(&o.stdout).into_owned(),
    )
}

/// `step` が `status` で、処理中でない状態のセッション。
fn session_at(dir: &Path, step: &str, status: StepStatus) -> Session {
    let ir = load_ir(&compile_dir(dir).unwrap()).unwrap();
    let uid = StepUid(step.to_string());
    let mut slice = Slice::default();
    slice.status.insert(uid.clone(), status);
    let mut run = RunState {
        generation: Generation(1),
        current: Some(uid.clone()),
        ..RunState::default()
    };
    run.slices.insert(uid.root(), slice);
    Session::from_state(
        ir,
        SessionState {
            run,
            ..SessionState::default()
        },
    )
}

fn text(s: &str) -> Input {
    Input::Text(s.to_string())
}

fn judgment(events: &[Event]) -> Option<&Judgment> {
    events.iter().find_map(|e| match e {
        Event::Judged { judgment, .. } => Some(judgment),
        _ => None,
    })
}

fn status(s: &Session, step: &str) -> StepStatus {
    s.step_status(&StepUid(step.to_string()))
}

#[test]
fn resend_while_awaiting_confirm_is_accepted_by_pack_test() {
    let t = pack("p2553-cli");
    let (code, out) = cli_test(&t.0);
    assert_eq!(code, Some(0), "{out}");
    assert_eq!(
        out.lines().next(),
        Some("PASS pt-resend（入力 3 件）"),
        "{out}"
    );
}

#[test]
fn resend_overwrites_acceptance_without_reapplying_effects() {
    let t = pack("p2553-session");
    let mut s = session_at(&t.0, "main/st-w", StepStatus::Entered);
    let first = s.apply(Op::Input(text("一度目"))).to_vec();
    assert!(first.iter().any(|e| matches!(e, Event::Flag { .. })));

    let again = s.apply(Op::Input(text("二度目"))).to_vec();
    assert!(matches!(
        judgment(&again),
        Some(Judgment::Accepted(Some(_)))
    ));
    // 送り直しは `InputReceived`・`Judged`・`Accepted` だけで、効果のイベント（`Flag`・`Changed`）を出さない。
    assert_eq!(again.len(), 3, "{again:?}");
    assert!(matches!(again[2], Event::Accepted { .. }));
    assert_eq!(status(&s, "main/st-w"), StepStatus::Accepted);

    let done = s.apply(Op::Input(Input::Choice("a-ok".into()))).to_vec();
    assert!(done.iter().any(|e| matches!(e, Event::Achieved { .. })));
}

#[test]
fn resend_is_refused_on_steps_with_when_or_processing() {
    let t = pack("p2553-refuse");
    for step in ["main/st-when", "main/st-proc"] {
        let mut s = session_at(&t.0, step, StepStatus::Accepted);
        let events = s.apply(Op::Input(text("二度目"))).to_vec();
        match judgment(&events) {
            Some(Judgment::Rejected(r)) => {
                assert_eq!(r.category, RejectCategory::NotInThisStep, "{step}");
            }
            other => panic!("{step}: {other:?}"),
        }
        assert_eq!(status(&s, step), StepStatus::Accepted, "{step}");
    }
}
