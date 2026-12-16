//! 選択の誤答の分類（JUDGE-9・D-162）の試験。
//!
//! D-162 は、選択の誤答に専用の分類を足さず「この Step では使わない」に寄せて返すと決めた。誤答ごとの文面は、
//! 教材作成者が選択の規則（または答えの確認の `on_wrong`）に拒否を書いて出す。ここではその現状を `Session` の
//! 経路で固定する。
//!
//! - 判定の範囲: `ch1-pack.json` の `st-1-6`（選択肢 2 つ・答えの確認あり）での、宣言に無い選択肢・誤った答え・
//!   規則の拒否の 3 経路の分類・文面の ID・次の行動・状態の不変
//! - 範囲外: 拒否の文面の表示（web 側）、分類の語彙の閉じ（`contract_conformance.rs`）、規則の照合の細部
//!   （`select_judge.rs`）

use fandhe_workshop_contract::ir::Ir;
use fandhe_workshop_contract::judgment::{Judgment, RejectCategory, Rejection};
use fandhe_workshop_core::addr::{Generation, Root, StepUid};
use fandhe_workshop_core::event::Event;
use fandhe_workshop_core::input::{Input, Op};
use fandhe_workshop_core::session::{RunState, SessionState, Slice};
use fandhe_workshop_core::step_status::StepStatus;
use fandhe_workshop_core::{load_ir, Session};
use serde_json::{json, Value};

const STEP: &str = "st-1-6";

fn ch1_json() -> Value {
    let p = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/input-field-ime/test-data/ch1-pack.json"
    );
    serde_json::from_str(&std::fs::read_to_string(p).expect("read testdata")).expect("json")
}

fn ir_of(v: &Value) -> Ir {
    load_ir(&serde_json::to_vec(v).expect("to vec")).expect("load ir")
}

/// `st-1-6` が `Entered` で、処理中でない `Session`。
fn session_at_step(ir: Ir) -> Session {
    let u = StepUid(format!("main/{STEP}"));
    let mut slice = Slice::default();
    slice.status.insert(u.clone(), StepStatus::Entered);
    let state = SessionState {
        run: RunState {
            generation: Generation(1),
            current: Some(u),
            slices: [(Root("main".to_string()), slice)].into_iter().collect(),
            ..RunState::default()
        },
        ..SessionState::default()
    };
    Session::from_state(ir, state)
}

fn choice(id: &str) -> Op {
    Op::Input(Input::Choice(id.to_string()))
}

/// 入力を 1 つ送り、拒否だけが返ったことと、実行の状態が変わらないことを確かめて、その拒否を返す。
fn rejected(session: &mut Session, op: Op) -> Rejection {
    let before = session.state().run.clone();
    let events = session.apply(op).to_vec();
    let r = match events.as_slice() {
        [Event::InputReceived { .. }, Event::Judged {
            judgment: Judgment::Rejected(r),
            ..
        }] => r.clone(),
        other => panic!("expected a plain rejection, got {other:?}"),
    };
    assert_eq!(
        session.state().run,
        before,
        "rejection must not change state"
    );
    assert!(
        !r.next_action.as_str().trim().is_empty(),
        "next action must not be empty: {r:?}"
    );
    r
}

#[test]
fn undeclared_option_is_not_in_this_step_with_default_text() {
    let mut s = session_at_step(ir_of(&ch1_json()));
    let r = rejected(&mut s, choice("opt-ghost"));
    assert_eq!(r.category, RejectCategory::NotInThisStep);
    assert_eq!(r.text, "rj-default-not-in-this-step");
}

#[test]
fn wrong_answer_is_not_in_this_step_with_on_wrong_text() {
    let mut s = session_at_step(ir_of(&ch1_json()));
    let events = s.apply(choice("opt-right")).to_vec();
    assert!(
        events.iter().any(|e| matches!(
            e,
            Event::Judged {
                judgment: Judgment::Accepted(_),
                ..
            }
        )),
        "{events:?}"
    );
    // 答えの確認の誤答も専用の分類を持たず、`on_wrong` の文面（分類は `not_in_this_step`）で返る。
    let r = rejected(&mut s, choice("ans-reset"));
    assert_eq!(r.category, RejectCategory::NotInThisStep);
    assert_eq!(r.text, "rj-wrong-answer");
}

#[test]
fn rule_rejection_returns_the_authors_text() {
    // 誤った選択肢の規則を拒否に書き換える。教材作成者が誤答ごとの文面を出す書き方（D-162）。
    let mut v = ch1_json();
    // `on_wrong` の `rj-wrong-answer` と区別できる ID にし、規則でなく答えの確認で拒否された場合を落とす。
    v["rejections"]["rj-rule-wrong"] = json!({
        "category": "not_in_this_step",
        "message": "その選択肢は、この場面に合いません。",
        "next_action": "画面をもう一度見て、選び直します。"
    });
    let mut patched = 0;
    for node in v["nodes"].as_array_mut().expect("nodes") {
        if node["step"]["id"] != STEP {
            continue;
        }
        for rule in node["step"]["rules"].as_array_mut().expect("rules") {
            if rule["id"] == "r-wrong" {
                rule["outcome"] = json!({"kind": "reject", "rejection": "rj-rule-wrong"});
                patched += 1;
            }
        }
    }
    assert_eq!(patched, 1, "fixture shape changed");
    let mut s = session_at_step(ir_of(&v));
    let r = rejected(&mut s, choice("opt-wrong"));
    assert_eq!(r.category, RejectCategory::NotInThisStep);
    assert_eq!(r.text, "rj-rule-wrong");
}
