//! 動きを抑える設定で、処理中の左の成果物と `live-left` を処理の前のまま保ち、処理中でなくなった時点で 1 回だけ描く試験
//! （EVT-19・A11Y-29。#984 の決定。区間は `RunState.busy` が `Some` の間、結果は処理中でなくなった時点の世界状態）。
//!
//! CH-1 の試験用の教材の st-1-5（4 段。2 段目でカード `cards/sample` を `building` で置き、4 段目で `saved` にする）で
//! `/make-card sample` を送り、進行を 1 つずつ当てて、左が描く値（`left_world`・`left_marks`）と `live-left` を確かめる。
//! 対照: 動きを抑えない設定では、途中で `building` が見える。停止では処理の前の値に戻る（巻き戻し）。
//! 世界状態そのもの（`world`）は、どちらの設定でも同じに進む。試験では `unwrap` を使ってよい。

use std::collections::BTreeMap;
use std::path::Path;

use fandhe_frontend_interactive::DirtyTracked;
use fandhe_frontend_wasm_client::{BindingSource, BoundValue};
use fandhe_workshop_contract::ir::Ir;
use fandhe_workshop_core::addr::StepUid;
use fandhe_workshop_core::input::{Control, Input, Op};
use fandhe_workshop_core::load_ir;
use fandhe_workshop_core::session::{RunState, Session, SessionState, Slice};
use fandhe_workshop_core::step_status::StepStatus;
use fandhe_workshop_pack::compile::compile_dir;
use fandhe_workshop_web::engine_parts::standard_registry;
use fandhe_workshop_web::host::{EngineHost, HostAction};
use fandhe_workshop_web::live_region::LIVE_LEFT_FIELD;
use fandhe_workshop_web::parts::Component;

fn ir() -> Ir {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("testdata/input-field-ime/test-data/ch1-pack");
    let bytes = compile_dir(&dir).unwrap_or_else(|d| panic!("compile: {d:?}"));
    load_ir(&bytes).expect("load_ir")
}

/// st-1-5 に入った状態のホスト。
fn host(reduced: bool) -> EngineHost {
    let uid = StepUid("main/st-1-5".to_owned());
    let mut slice = Slice::default();
    slice.status.insert(uid.clone(), StepStatus::Entered);
    let mut slices = BTreeMap::new();
    slices.insert(uid.root(), slice);
    let state = SessionState {
        run: RunState {
            current: Some(uid),
            slices,
            ..RunState::default()
        },
        ..SessionState::default()
    };
    let mut h =
        EngineHost::with_session(Session::from_state(ir(), state), standard_registry()).unwrap();
    h.set_reduced_motion(reduced);
    h
}

fn make_card() -> HostAction {
    HostAction::Engine(Op::Input(Input::Command("/make-card sample".to_owned())))
}

/// 左が描くカードの状態（無ければ `None`）。
fn shown_card(h: &EngineHost) -> Option<String> {
    h.model()
        .left_world()
        .get("cards/sample")
        .map(|e| e.attrs["state"].clone())
}

fn real_card(h: &EngineHost) -> Option<String> {
    h.model()
        .world()
        .get("cards/sample")
        .map(|e| e.attrs["state"].clone())
}

fn busy(h: &EngineHost) -> bool {
    h.model().session().unwrap().state().run.busy.is_some()
}

fn tick(h: &mut EngineHost) {
    let addr = h.next_tick().expect("処理中");
    h.update(HostAction::Engine(Op::Tick(addr)));
}

fn live_left(h: &EngineHost) -> String {
    match h.bound_value(LIVE_LEFT_FIELD.name) {
        Some(BoundValue::Text(t)) => t,
        other => panic!("live_left は文字の束縛点: {other:?}"),
    }
}

#[test]
fn evt19_reduce_keeps_the_left_before_processing_and_draws_once_when_it_ends() {
    let mut h = host(true);
    let marks_before = h.model().left_marks().to_vec();
    h.update(make_card());
    assert!(busy(&h), "受付で処理中になる");
    let mut seen = vec![shown_card(&h)];
    let mut left_updates = usize::from(h.dirty_fields().contains(&LIVE_LEFT_FIELD.name));
    let mut real = vec![real_card(&h)];
    while busy(&h) {
        tick(&mut h);
        if busy(&h) {
            seen.push(shown_card(&h));
            assert_eq!(
                h.model().left_marks(),
                marks_before.as_slice(),
                "処理中は印も前のまま"
            );
        }
        left_updates += usize::from(h.dirty_fields().contains(&LIVE_LEFT_FIELD.name));
        real.push(real_card(&h));
    }
    assert!(
        seen.iter().all(Option::is_none),
        "処理中は処理の前（カード無し）のまま: {seen:?}"
    );
    assert!(
        real.contains(&Some("building".to_owned())),
        "世界状態そのものは途中の値を通る: {real:?}"
    );
    assert_eq!(
        shown_card(&h).as_deref(),
        Some("saved"),
        "処理中でなくなった時点の値を描く"
    );
    assert_eq!(h.model().left_marks(), h.model().projection().marks());
    assert_eq!(left_updates, 1, "左の変化の要約は終わりに 1 回だけ");
    assert!(
        live_left(&h).ends_with("左の画面が 1 件変わりました"),
        "{}",
        live_left(&h)
    );
}

#[test]
fn evt19_without_reduce_the_intermediate_value_is_shown() {
    // 対照: 動きを抑えない設定では、左は進行のたびに描き、途中の値 `building` が見える。
    let mut h = host(false);
    h.update(make_card());
    let mut seen = vec![shown_card(&h)];
    while busy(&h) {
        tick(&mut h);
        seen.push(shown_card(&h));
    }
    assert!(seen.contains(&Some("building".to_owned())), "{seen:?}");
}

#[test]
fn evt19_a_stop_during_processing_shows_the_value_before_processing() {
    // 停止は処理の前へ巻き戻すので、処理中でなくなった時点の値も処理の前と同じ（左は変わらない）。
    let mut h = host(true);
    h.update(make_card());
    tick(&mut h);
    tick(&mut h);
    assert_eq!(real_card(&h).as_deref(), Some("building"));
    assert_eq!(shown_card(&h), None);
    h.update(HostAction::Engine(Op::Control(Control::Stop)));
    assert!(!busy(&h));
    assert_eq!(shown_card(&h), None);
    assert_eq!(real_card(&h), None);
}

#[test]
fn evt19_a_reload_during_processing_keeps_the_left_before_processing() {
    // 処理の途中（世界状態が building）で保存した履歴を開き直すと、処理中のまま始まる。動きを抑える設定では、
    // 開き直した時点から左は処理の前（カード無し）のままで、処理中でなくなった時点で saved を描く。
    let mut h = host(true);
    h.update(make_card());
    tick(&mut h);
    tick(&mut h);
    assert_eq!(real_card(&h).as_deref(), Some("building"));
    let saved = h.history_to_save().expect("保存の値");
    let mut r = host(true);
    r.boot(Some(saved.as_bytes()));
    assert!(busy(&r), "処理中のまま開き直す");
    assert_eq!(real_card(&r).as_deref(), Some("building"));
    assert_eq!(shown_card(&r), None, "開き直した直後も処理の前のまま");
    while busy(&r) {
        tick(&mut r);
        if busy(&r) {
            assert_eq!(shown_card(&r), None);
        }
    }
    assert_eq!(shown_card(&r).as_deref(), Some("saved"));
}

#[test]
fn evt19_a_reload_after_restoring_into_processing_keeps_the_value_shown_before_the_restore() {
    // 処理の途中で保存し、処理が終わって saved を描いた後にその時点へ復帰すると、処理中に戻る。左は復帰の前の saved を
    // 保ち、再読み込みしても同じ時点（復帰の前）から控える。
    let mut h = host(true);
    h.update(make_card());
    tick(&mut h);
    tick(&mut h);
    h.update(HostAction::Engine(Op::Control(Control::Save)));
    let id = *h
        .model()
        .session()
        .unwrap()
        .state()
        .checkpoints
        .keys()
        .next_back()
        .expect("保存したチェックポイント");
    while busy(&h) {
        tick(&mut h);
    }
    assert_eq!(shown_card(&h).as_deref(), Some("saved"));
    h.update(HostAction::Engine(Op::Control(Control::Restore(id))));
    assert!(busy(&h), "処理中の時点へ戻る");
    assert_eq!(real_card(&h).as_deref(), Some("building"));
    assert_eq!(
        shown_card(&h).as_deref(),
        Some("saved"),
        "復帰の前の値を保つ"
    );
    let saved = h.history_to_save().expect("保存の値");
    let mut r = host(true);
    r.boot(Some(saved.as_bytes()));
    assert!(busy(&r));
    assert_eq!(
        shown_card(&r).as_deref(),
        Some("saved"),
        "再読み込みでも同じ"
    );
    assert_eq!(r.model().left_log_len(), h.model().left_log_len());
}

#[test]
fn evt19_the_fold_of_the_left_uses_the_log_up_to_the_held_point() {
    // 左の行を畳むときのログも、控えた世界状態と同じ時点まで（途中の `Changed` で行の組が動かない）。
    let mut h = host(true);
    let before = h.model().world_consumed();
    h.update(make_card());
    while busy(&h) {
        assert!(h.model().left_log_len() <= before, "処理中は控えた時点まで");
        tick(&mut h);
    }
    assert_eq!(h.model().left_log_len(), h.model().world_consumed());
}

#[test]
fn evt19_the_count_on_release_is_the_difference_from_the_held_world() {
    // 外すときの件数は、呼び出し側が控えた世界状態との差で渡す（途中で足して消した経路は 0 件で、何も言わない）。
    use fandhe_workshop_core::addr::{Generation, Stamp};
    use fandhe_workshop_core::event::{Cause, Event};
    use fandhe_workshop_web::live_region::left_summary_counted;
    let ir = ir();
    let events = [Event::Changed {
        at: Stamp {
            generation: Generation(0),
            step: StepUid("main/st-1-5".to_owned()),
        },
        path: "cards/sample".to_owned(),
        before: None,
        after: None,
        cause: Cause::Input,
    }];
    assert_eq!(left_summary_counted(&events, 0, &ir).unwrap().text, "");
    assert!(left_summary_counted(&events, 2, &ir)
        .unwrap()
        .text
        .ends_with("左の画面が 2 件変わりました"));
}
