//! Step の表示の値（`step_body::StepTextKey`）の各欄が、セッションの状態を写すことの試験（#2539）。
//!
//! host は前後の値の等値の比較で dirty を積む。試験では `unwrap` を使ってよい。

use std::path::Path;

use fandhe_workshop_contract::guidance::GuidanceLevel;
use fandhe_workshop_core::addr::StepUid;
use fandhe_workshop_core::{load_ir, Session};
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
