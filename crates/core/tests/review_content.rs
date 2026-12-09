//! 履歴から復習の Step ごとの中身を導出する `review_content` の試験（REVIEW-13、#1096）。
//!
//! - 判定の範囲: 出す Step と並び、入力の順と表示名、左の変化の前と後、確認の結果とヒントの段、
//!   操作の適用で控えるログの受付ごとの表示名（`Session::input_label`）
//! - 限界: 教材は `min-3step.json` の st-2・st-3 に確認を差し込んだもの。停止・復帰の後の変化は `projection_derive.rs`、
//!   確認の数え方は `lo_observe.rs` が確かめる
//! - 範囲外: 画面・文言

use std::path::PathBuf;

use fandhe_workshop_contract::history::HistoryOp;
use fandhe_workshop_contract::ir::{Ir, Step};
use fandhe_workshop_core::addr::{Generation, StepUid};
use fandhe_workshop_core::event::Event;
use fandhe_workshop_core::history_replay::replay;
use fandhe_workshop_core::input::{CheckpointId, Control, Decision, Input, Op};
use fandhe_workshop_core::lo_first_answer::{classify, FirstAnswerOutcome};
use fandhe_workshop_core::ops_record::SessionOp;
use fandhe_workshop_core::review_content::{recorded_review, review_content, ReviewStep};
use fandhe_workshop_core::session::{RunState, SessionState, Slice};
use fandhe_workshop_core::step_status::StepStatus;
use fandhe_workshop_core::{load_ir, Session};
use serde_json::{json, Value};

/// st-1 は処理の段を外す。st-2 は受付と確認が同じ ID を別の表示名で使う。st-3 は確認なし。
fn ir() -> Ir {
    patched("engine-event-consistency/test-data/min-3step.json")
}

/// [`ir`] と同じ差し込みをした `testdata/` の IR。
fn patched(path: &str) -> Ir {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata")
        .join(path);
    let mut ir = load_ir(&std::fs::read(p).expect("read testdata")).expect("load ir");
    for n in &mut ir.nodes {
        let patch = match n.uid.as_str() {
            "main/st-1" => json!({ "processing": [] }),
            "main/st-2" => json!({ "hints": ["h-1-1", "h-1-2"], "confirm": {
                "kind": "answer", "on_wrong": "rj-decline", "options": [
                    { "id": "opt-memo", "label": "メモが増えた", "correct": true },
                    { "id": "opt-todo", "label": "何も変わらない", "correct": false }
                ]
            }}),
            "main/st-3" => json!({ "confirm": { "kind": "none", "reason": "試験用" } }),
            _ => continue,
        };
        let mut v = serde_json::to_value(&n.step).expect("to value");
        for (k, val) in patch.as_object().expect("object") {
            v[k] = Value::clone(val);
        }
        n.step = serde_json::from_value::<Step>(v).expect("from value");
    }
    ir
}

fn entered(uid: &str) -> SessionState {
    let u = StepUid(uid.to_string());
    let mut slice = Slice::default();
    slice.status.insert(u.clone(), StepStatus::Entered);
    let mut run = RunState {
        generation: Generation(1),
        current: Some(u.clone()),
        ..RunState::default()
    };
    run.slices.insert(u.root(), slice);
    SessionState {
        run,
        ..SessionState::default()
    }
}

fn choice(id: &str) -> Op {
    Op::Input(Input::Choice(id.into()))
}

fn approval(decision: Decision) -> Op {
    Op::Input(Input::Approval {
        decision,
        target: None,
    })
}

fn review(start: &str, ops: Vec<Op>) -> Vec<ReviewStep> {
    let ops: Vec<SessionOp> = ops.into_iter().map(HistoryOp::Engine).collect();
    review_content(&ir(), entered(start), &ops).expect("replay")
}

fn outcome(s: &ReviewStep) -> FirstAnswerOutcome {
    classify(s.check.as_ref().expect("check")).expect("classify")
}

#[test]
fn steps_have_inputs_changes_and_check_in_order() {
    let ops = vec![
        choice("opt-memo"),
        choice("opt-todo"),
        Op::Control(Control::OpenHint),
        choice("opt-memo"),
        approval(Decision::Reject),
        approval(Decision::Approve),
    ];
    let r = review("main/st-2", ops);
    let steps: Vec<&str> = r.iter().map(|s| s.step.0.as_str()).collect();
    assert_eq!(
        steps,
        ["main/st-2", "main/st-3"],
        "触れていない st-1 は出ない"
    );

    let labels: Vec<_> = r[0].inputs.iter().map(|i| i.label.as_deref()).collect();
    assert_eq!(
        labels,
        [Some("メモ"), Some("何も変わらない"), Some("メモが増えた")]
    );
    assert_eq!(
        outcome(&r[0]),
        FirstAnswerOutcome::Reselected {
            after_comparison: false
        }
    );
    assert_eq!(r[0].check.as_ref().expect("check").max_hint, 1);

    let decisions: Vec<_> = r[1].inputs.iter().map(|i| &i.input).collect();
    assert!(matches!(
        decisions[..],
        [
            Input::Approval {
                decision: Decision::Reject,
                ..
            },
            Input::Approval {
                decision: Decision::Approve,
                ..
            }
        ]
    ));
    assert!(r[1].check.is_none(), "確認の無い Step は無いと分かる");
}

#[test]
fn changes_hold_before_and_after_and_wrong_input_stays() {
    let ops = vec![
        Op::Input(Input::Command("/no-such".into())),
        Op::Input(Input::Command("/make-note my-note".into())),
        Op::Input(Input::Ui {
            view: "v-files".into(),
            path: "notes/draft".into(),
        }),
        choice("opt-todo"),
    ];
    let r = review("main/st-1", ops);
    assert_eq!(r[0].inputs.len(), 3, "受け付けられなかった入力も残る");
    let made = &r[0].changes[0];
    assert_eq!(made.path, "notes/draft");
    assert!(made.before.is_none() && made.after.is_some());
    let kind = &r[1].changes[0];
    assert!(kind.before.is_some() && kind.before != kind.after);
    assert_eq!(outcome(&r[0]), FirstAnswerOutcome::SelfReliant);
    assert_eq!(outcome(&r[1]), FirstAnswerOutcome::Unanswered);
}

#[test]
fn step_without_changes_is_returned_with_none() {
    let r = review(
        "main/st-1",
        vec![Op::Input(Input::Command("/no-such".into()))],
    );
    assert_eq!(r.len(), 1);
    assert!(r[0].changes.is_empty());
}

#[test]
fn wrong_answer_only_is_not_correct_yet() {
    let r = review("main/st-2", vec![choice("opt-memo"), choice("opt-todo")]);
    assert_eq!(outcome(&r[0]), FirstAnswerOutcome::NotCorrect);
}

#[test]
fn save_only_and_empty_history_touch_nothing() {
    assert!(review("main/st-1", vec![]).is_empty());
    assert!(review("main/st-1", vec![Op::Control(Control::Save)]).is_empty());
}

#[test]
fn event_points_to_the_input_in_the_log() {
    let ops: Vec<SessionOp> = [choice("opt-memo"), choice("opt-todo")]
        .map(HistoryOp::Engine)
        .into();
    let end = replay(&ir(), entered("main/st-2"), &ops).expect("replay");
    let r = review_content(&ir(), entered("main/st-2"), &ops).expect("replay");
    for i in &r[0].inputs {
        assert!(matches!(
            &end.log[i.event as usize],
            Event::InputReceived { input, .. } if *input == i.input
        ));
    }
}

/// 記録のログだけから組む中身（#2406）は、たどり直した中身から表示名と確認の結果を除いたものと同じ。
#[test]
fn recorded_review_matches_replay_without_labels_and_checks() {
    let ops: Vec<SessionOp> = [
        Op::Input(Input::Command("/no-such".into())),
        Op::Input(Input::Command("/make-note my-note".into())),
        Op::Input(Input::Ui {
            view: "v-files".into(),
            path: "notes/draft".into(),
        }),
        choice("opt-memo"),
        choice("opt-todo"),
        Op::Control(Control::OpenHint),
        choice("opt-memo"),
        approval(Decision::Reject),
        approval(Decision::Approve),
    ]
    .map(HistoryOp::Engine)
    .into();
    let end = replay(&ir(), entered("main/st-1"), &ops).expect("replay");
    let mut expected = review_content(&ir(), entered("main/st-1"), &ops).expect("replay");
    assert!(
        expected.iter().any(|s| !s.changes.is_empty()),
        "変化のある Step を含む"
    );
    for s in &mut expected {
        s.check = None;
        for i in &mut s.inputs {
            i.label = None;
        }
    }
    assert_eq!(recorded_review(&end.log), expected);
    assert!(recorded_review(&[]).is_empty());
}

/// `start` から `ops` を 1 件ずつ適用した実行環境の、ログの受付ごとの表示名（`Session::input_label`）。
fn applied_labels(ir: Ir, start: &str, ops: Vec<Op>) -> (Vec<Event>, Vec<Option<String>>) {
    let mut s = Session::from_state(ir, entered(start));
    for op in ops {
        s.apply(op);
    }
    let got = s
        .log()
        .iter()
        .enumerate()
        .filter(|(_, e)| matches!(e, Event::InputReceived { .. }))
        .map(|(i, _)| {
            s.input_label(u32::try_from(i).expect("u32"))
                .map(str::to_owned)
        })
        .collect();
    (s.log().to_vec(), got)
}

/// 受付の表示名（#2515）: st-2 の `opt-memo` は受付で「メモ」、確認待ちで「メモが増えた」。復帰は保存の時点の
/// 段階（受付の前）に戻し、宣言に無い ID は表示名を持たない（呼び出し側が ID に倒す）。
#[test]
fn applied_input_labels_follow_confirming_state_and_restore() {
    let ops = vec![
        Op::Control(Control::Save),
        choice("opt-memo"),
        choice("opt-memo"),
        Op::Control(Control::Restore(CheckpointId(1))),
        choice("opt-memo"),
        choice("opt-none"),
    ];
    let (_, got) = applied_labels(ir(), "main/st-2", ops);
    assert_eq!(
        got,
        [
            Some("メモ".to_owned()),
            Some("メモが増えた".to_owned()),
            Some("メモ".to_owned()),
            None
        ]
    );
}

/// 確認への正答の後の遷移が上限で止まり、操作の前（確認待ち）へ戻った後の再回答は、確認の表示名で引く（#2515）。
/// st-2 の次を自分へ入り続ける `main/u-self` にした IR で、正答が上限に達する。
#[test]
fn applied_input_labels_after_limit_rewind_keep_confirming() {
    let mut ir =
        patched("untrusted-input-safety/test-data-addendum-3/cycle-ir/cycle-enter-self.json");
    for n in &mut ir.nodes {
        if n.uid == "main/st-2" {
            n.step.next[0].to = "main/u-self".into();
        }
    }
    let ops = vec![choice("opt-memo"), choice("opt-memo"), choice("opt-memo")];
    let (log, got) = applied_labels(ir, "main/st-2", ops);
    assert!(
        log.iter()
            .any(|e| matches!(e, Event::TransitionLimitReached { .. })),
        "上限に達していない: {log:?}"
    );
    let got: Vec<_> = got.into_iter().flatten().collect();
    assert_eq!(got, ["メモ", "メモが増えた", "メモが増えた"]);
}
