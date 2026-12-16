//! Step の表示の値（`step_body::StepTextKey`）の各欄が、セッションの状態を写すことの試験（#2539）。
//!
//! host は前後の値の等値の比較で dirty を積む。試験では `unwrap` を使ってよい。

use std::path::{Path, PathBuf};

use fandhe_workshop_contract::guidance::GuidanceLevel;
use fandhe_workshop_core::addr::StepUid;
use fandhe_workshop_core::input::{Input, Op};
use fandhe_workshop_core::session::SessionState;
use fandhe_workshop_core::{load_ir, Session};
use fandhe_workshop_web::engine_parts::standard_registry;
use fandhe_workshop_web::host::{EngineHost, HostAction};
use fandhe_workshop_web::parts::Component;
use fandhe_workshop_web::{offers, step_body};

/// 判定の範囲: `step_text_key` の各欄が、現在の節点・案内レベル・達成の知らせ・`answer` の確認待ちを写すこと、
/// 同じ状態からは等しい値が出ること（呼び出し側は等値の比較で dirty を積む）。
/// 範囲外: dirty を実際に積むかは host の試験（`ch0_3_run_host`・変異 SHELL7-2）が見る。
#[test]
fn step_text_key_follows_each_field() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/input-field-ime/test-data/ch1-pack");
    let bytes = fandhe_workshop_pack::compile::compile_dir(&dir).unwrap();
    let ir = load_ir(&bytes).unwrap();
    let s = Session::entered_at(ir, "main/st-1-5");
    let key = step_body::step_text_key(&s).expect("current");
    assert_eq!(step_body::step_text_key(&s), Some(key.clone()));
    assert_eq!(Some(&key.uid), s.state().run.current.as_ref().map(|u| &u.0));
    assert_eq!(key.level, s.state().run.guidance_level);
    assert_eq!(key.achieved, step_body::achieved_notice(&s));
    assert_eq!(key.answering, !offers::answer_offers(&s).is_empty());

    let mut state = s.state().clone();
    state.run.guidance_level = GuidanceLevel::C;
    let leveled =
        step_body::step_text_key(&Session::from_state(s.ir().clone(), state)).expect("current");
    assert_ne!(leveled, key);
    assert_eq!(leveled.level, GuidanceLevel::C);

    let mut state = s.state().clone();
    let other = s
        .ir()
        .nodes
        .iter()
        .map(|n| n.uid.clone())
        .find(|u| *u != key.uid)
        .expect("other node");
    state.run.current = Some(StepUid(other.clone()));
    let moved =
        step_body::step_text_key(&Session::from_state(s.ir().clone(), state)).expect("current");
    assert_ne!(moved, key);
    assert_eq!(moved.uid, other);

    let mut state = s.state().clone();
    state.run.current = None;
    assert_eq!(
        step_body::step_text_key(&Session::from_state(s.ir().clone(), state)),
        None
    );
}

/// 判定の範囲: `answer` の確認待ちに入ると `answering` が真に、読むだけの Step（1 択の選択肢と確認の回答）を
/// 達成して次の Step に入ると `achieved` が `Some` になり、どちらも元の値と違うこと。
/// 教材は `min-3step` の写しで、st-2 を読むだけの Step にする（完了の表示を出す Step では知らせを出さないため）。
#[test]
fn step_text_key_follows_answering_and_achieved() {
    let td = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata");
    let mut v: serde_json::Value = serde_json::from_slice(
        &std::fs::read(td.join("engine-event-consistency/test-data/min-3step.json")).unwrap(),
    )
    .unwrap();
    // st-1 の確認を none にし、処理が終われば達成にする。
    v["nodes"][0]["step"]["confirm"] = serde_json::json!({ "kind": "none", "reason": "試験" });
    let st2 = &mut v["nodes"][1]["step"];
    st2["input"]["options"] = serde_json::json!([{ "id": "opt-memo", "label": "メモ" }]);
    let rules = st2["rules"].as_array_mut().unwrap();
    rules.retain(|r| r["on"]["option"] != "opt-todo");
    st2["confirm"] = serde_json::json!({
        "kind": "answer",
        "options": [{ "id": "opt-read", "correct": true, "label": "読んだ" }],
        "on_wrong": "rj-decline"
    });
    let ir = load_ir(&serde_json::to_vec(&v).unwrap()).unwrap();
    let init: serde_json::Value =
        serde_json::from_slice(&std::fs::read(td.join("contract/event-sequence.json")).unwrap())
            .unwrap();
    let init: SessionState = serde_json::from_value(init["initial"].clone()).unwrap();
    let mut h =
        EngineHost::with_session(Session::from_state(ir, init), standard_registry()).unwrap();
    let key_of = |h: &EngineHost| step_body::step_text_key(h.model().session().unwrap()).unwrap();
    let input = |h: &mut EngineHost, i: Input| h.update(HostAction::Engine(Op::Input(i)));

    input(&mut h, Input::Command("/make-note first-note".to_owned()));
    let mut guard = 0;
    loop {
        h.update(HostAction::NextStep);
        let Some(addr) = h.next_tick() else { break };
        h.update(HostAction::Engine(Op::Tick(addr)));
        guard += 1;
        assert!(guard < 50, "進行が終わらない");
    }
    let start = key_of(&h);
    assert_eq!(start.uid, "main/st-2");
    assert!(!start.answering);
    assert_eq!(start.achieved, None);

    input(&mut h, Input::Choice("opt-memo".to_owned()));
    let answering = key_of(&h);
    assert!(answering.answering, "{answering:?}");
    assert_eq!(answering.uid, start.uid);
    assert_ne!(answering, start);

    input(&mut h, Input::Choice("opt-read".to_owned()));
    let achieved = key_of(&h);
    assert_eq!(achieved.uid, "main/st-3");
    assert!(achieved.achieved.is_some(), "{achieved:?}");
    assert!(!achieved.answering);
    assert_ne!(achieved, answering);
}
