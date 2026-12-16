//! 動きを抑える設定で、処理中の左の成果物と `live-left` を処理の前のまま保ち、処理中でなくなった時点で 1 回だけ描く試験
//! （EVT-19・A11Y-29。#984 の決定。区間は `RunState.busy` が `Some` の間、結果は処理中でなくなった時点の世界状態）。
//!
//! CH-1 の試験用の教材の st-1-5（4 段。2 段目でカード `cards/sample` を `building` で置き、4 段目で `saved` にする）で
//! `/make-card sample` を送り、進行を 1 つずつ当てて、左が描く値（`left_world`・`left_marks`）と `live-left` を確かめる。
//! 対照: 動きを抑えない設定では、途中で `building` が見える。停止では処理の前の値に戻る（巻き戻し）。
//! 世界状態そのもの（`world`）は、どちらの設定でも同じに進む。
//! 動きを抑えない設定の `live-left` は、処理中に件数が増えるたびに更新し、件数が同じ進行では更新しないことも固定する
//! （A11Y-10。D-123 の仮の決定で今の形のまま）。試験では `unwrap` を使ってよい。

use std::collections::BTreeMap;
use std::path::Path;

use fandhe_frontend_interactive::DirtyTracked;
use fandhe_frontend_wasm_client::{BindingSource, BoundValue};
use fandhe_workshop_contract::ir::Ir;
use fandhe_workshop_core::addr::StepUid;
use fandhe_workshop_core::event::Event;
use fandhe_workshop_core::input::{CheckpointId, Control, Input, Op};
use fandhe_workshop_core::load_ir;
use fandhe_workshop_core::session::{RunState, Session, SessionState, Slice};
use fandhe_workshop_core::step_status::StepStatus;
use fandhe_workshop_pack::compile::compile_dir;
use fandhe_workshop_web::artifact_view::Phase;
use fandhe_workshop_web::engine_parts::standard_registry;
use fandhe_workshop_web::host::{EngineHost, HostAction};
use fandhe_workshop_web::live_region::{left_text, LIVE_LEFT_FIELD};
use fandhe_workshop_web::parts::Component;

fn ir() -> Ir {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("testdata/input-field-ime/test-data/ch1-pack");
    let bytes = compile_dir(&dir).unwrap_or_else(|d| panic!("compile: {d:?}"));
    load_ir(&bytes).expect("load_ir")
}

/// st-1-5 の 1 段目と 3 段目にも別のカード（`cards/extra`・`cards/other`）を置く写し。入力の変化が途中の段にもあり、
/// 差分と復習の件数が違う場面を作る。
fn ir_more_paths() -> Ir {
    let mut ir = ir();
    let node = ir
        .nodes
        .iter_mut()
        .find(|n| n.uid == "main/st-1-5")
        .expect("st-1-5");
    let put =
        |path: &str| serde_json::json!([{ "put": { "path": path, "attrs": { "state": "x" } } }]);
    node.step.processing[0]["effects"] = put("cards/extra");
    node.step.processing[2]["effects"] = put("cards/other");
    ir
}

/// st-1-5 に入った状態のホスト。
fn host(reduced: bool) -> EngineHost {
    host_with(ir(), reduced)
}

fn host_with(ir: Ir, reduced: bool) -> EngineHost {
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
        EngineHost::with_session(Session::from_state(ir, state), standard_registry()).unwrap();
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

/// 処理中の進行ごとに、今のビューの list が dirty に積まれたか（最後の進行＝処理中でなくなった操作は除く）と、
/// 処理中でなくなった操作で積まれたか。
fn view_list_dirty_while_busy(reduced: bool) -> (Vec<bool>, bool) {
    let mut h = host(reduced);
    h.update(make_card());
    let field = h.model().selected_view().list_field();
    let mut during = Vec::new();
    loop {
        tick(&mut h);
        let dirty = h.dirty_fields().contains(&field);
        if !busy(&h) {
            return (during, dirty);
        }
        during.push(dirty);
    }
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

/// 寄せ先の行（#2556）は `live-left` と同じく控えの間は変えず、外した更新で控えた位置からの変化で作る。
#[test]
fn evt19_reduce_sets_the_left_focus_once_when_processing_ends() {
    let mut h = host_with(ir_more_paths(), true);
    h.update(make_card());
    while busy(&h) {
        assert!(h.model().left_focus().is_empty(), "控えの間は変えない");
        tick(&mut h);
    }
    let got: Vec<&str> = h.model().left_focus().iter().map(String::as_str).collect();
    assert_eq!(got, ["cards/extra", "cards/other", "cards/sample"]);
    assert!(!live_left(&h).is_empty());
}

/// 保存したチェックポイントのうち最後のもの。
fn last_checkpoint(h: &EngineHost) -> CheckpointId {
    *h.model()
        .session()
        .unwrap()
        .state()
        .checkpoints
        .keys()
        .next_back()
        .expect("保存したチェックポイント")
}

fn restore(h: &mut EngineHost, id: CheckpointId) {
    h.update(HostAction::Engine(Op::Control(Control::Restore(id))));
}

fn save(h: &mut EngineHost) -> CheckpointId {
    h.update(HostAction::Engine(Op::Control(Control::Save)));
    last_checkpoint(h)
}

fn reopened(h: &EngineHost) -> EngineHost {
    let saved = h.history_to_save().expect("保存の値");
    let mut r = host(true);
    r.boot(Some(saved.as_bytes()));
    r
}

#[test]
fn evt19_a_restore_into_processing_draws_the_restored_world_once_and_holds_from_there() {
    // 復帰は区間の区切り（#2218 の判断）。処理が終わった後に処理の途中の時点へ復帰すると、復帰先の値（building）を
    // 1 回だけ描き、そこから処理中でなくなるまで保つ。再読み込みしても同じ時点から控える。
    let mut h = host(true);
    h.update(make_card());
    tick(&mut h);
    tick(&mut h);
    let id = save(&mut h);
    while busy(&h) {
        tick(&mut h);
    }
    assert_eq!(shown_card(&h).as_deref(), Some("saved"));
    restore(&mut h, id);
    assert!(busy(&h), "処理中の時点へ戻る");
    assert_eq!(shown_card(&h).as_deref(), Some("building"), "復帰先を描く");
    let r = reopened(&h);
    assert!(busy(&r));
    assert_eq!(
        shown_card(&r).as_deref(),
        Some("building"),
        "再読み込みでも同じ"
    );
    assert_eq!(r.model().left_log_len(), h.model().left_log_len());
    let mut r = r;
    while busy(&r) {
        tick(&mut r);
        if busy(&r) {
            assert_eq!(
                shown_card(&r).as_deref(),
                Some("building"),
                "復帰の後も途中は描かない"
            );
        }
    }
    assert_eq!(shown_card(&r).as_deref(), Some("saved"));
}

#[test]
fn evt19_a_restore_during_processing_into_processing_is_also_a_boundary() {
    // 処理中に処理中の時点へ復帰しても区切りで、操作の中と再読み込みで同じ値（復帰先）を描く。
    let mut h = host(true);
    h.update(make_card());
    tick(&mut h);
    tick(&mut h);
    let id = save(&mut h);
    tick(&mut h);
    assert!(busy(&h));
    assert_eq!(shown_card(&h), None, "復帰の前は処理の前のまま");
    restore(&mut h, id);
    assert!(busy(&h));
    assert_eq!(shown_card(&h).as_deref(), Some("building"));
    let r = reopened(&h);
    assert_eq!(shown_card(&r), shown_card(&h));
    assert_eq!(r.model().left_log_len(), h.model().left_log_len());
}

#[test]
fn evt19_a_restore_out_of_processing_says_nothing_about_the_cancelled_input() {
    // 処理中でない時点へ復帰して控えを外すとき、取り消された途中の入力の Step の題で件数を読み上げない
    // （復帰の操作の分だけで作り、A11Y-8 の基準点の規則で空になる）。控えた世界状態（カード無し）と復帰先（saved）は違う。
    let mut h = host(true);
    let before = save(&mut h);
    h.update(make_card());
    while busy(&h) {
        tick(&mut h);
    }
    let done = save(&mut h);
    restore(&mut h, before);
    h.update(make_card());
    tick(&mut h);
    tick(&mut h);
    assert!(busy(&h));
    assert_eq!(shown_card(&h), None);
    restore(&mut h, done);
    assert!(!busy(&h));
    assert_eq!(shown_card(&h).as_deref(), Some("saved"));
    assert_eq!(live_left(&h), "", "復帰では左の変化を言わない");
}

#[test]
fn evt19_a_move_out_of_processing_says_nothing_about_the_held_input() {
    // 処理中に移動（`GoTo`）して控えを外すとき、控えていた途中の入力の変化を処理元の Step の題で読み上げない
    // （その操作の分だけで作り、A11Y-8 の基準点の規則で空になる）。
    let mut h = host(true);
    h.update(make_card());
    tick(&mut h);
    tick(&mut h);
    assert!(busy(&h));
    h.update(HostAction::Engine(Op::Control(Control::GoTo(StepUid(
        "main/st-1-4".to_owned(),
    )))));
    assert!(!busy(&h));
    assert_eq!(live_left(&h), "", "移動では処理元の変化を言わない");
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

/// 処理の途中で経路を足して終わる前に消すと、ホストは控えた世界状態と最後の世界状態の差で数え、その経路を数えない
/// （EVT-19・A11Y-8）。1 段目で `cards/temp` を足し 3 段目で消し、2 段目の `cards/sample` だけが最後まで残る。
/// 対照: 3 段目で消さない写しでは 2 件。
#[test]
fn evt19_a_path_added_and_removed_during_processing_is_not_counted() {
    let with = |remove: bool| {
        let mut ir = ir();
        let node = ir
            .nodes
            .iter_mut()
            .find(|n| n.uid == "main/st-1-5")
            .expect("st-1-5");
        node.step.processing[0]["effects"] =
            serde_json::json!([{ "put": { "path": "cards/temp", "attrs": { "state": "x" } } }]);
        if remove {
            node.step.processing[2]["effects"] = serde_json::json!([{ "remove": "cards/temp" }]);
        }
        let mut h = host_with(ir, true);
        h.update(make_card());
        let mut seen_temp = false;
        for _ in 0..16 {
            if !busy(&h) {
                break;
            }
            tick(&mut h);
            seen_temp |= h.model().world().contains_key("cards/temp");
        }
        assert!(!busy(&h), "処理が終わる");
        (seen_temp, live_left(&h))
    };
    let (seen_temp, text) = with(true);
    assert!(seen_temp, "世界状態は途中で cards/temp を通る");
    assert!(
        text.ends_with("左の画面が 1 件変わりました"),
        "残った経路だけ: {text}"
    );
    let (_, text) = with(false);
    assert!(
        text.ends_with("左の画面が 2 件変わりました"),
        "対照: {text}"
    );
}

/// 外すときの件数（控えた世界状態との差）も、左のビューの `root` の下だけを数える（#2595）。
/// 1 段目で `root` の外の `notes/temp` を足す写しで、`root` ありは `cards/sample` の 1 件・対照の `root` なしは 2 件。
#[test]
fn evt19_the_count_on_release_is_only_under_the_view_root() {
    let with = |root: bool| {
        let mut ir = ir();
        let node = ir
            .nodes
            .iter_mut()
            .find(|n| n.uid == "main/st-1-5")
            .expect("st-1-5");
        node.step.processing[0]["effects"] =
            serde_json::json!([{ "put": { "path": "notes/temp", "attrs": { "state": "x" } } }]);
        if root {
            ir.views.insert(
                "v-cards".to_owned(),
                serde_json::json!({ "kind": "card_list", "root": "cards/" }),
            );
        }
        let mut h = host_with(ir, true);
        h.update(make_card());
        for _ in 0..16 {
            if !busy(&h) {
                break;
            }
            tick(&mut h);
        }
        assert!(!busy(&h), "処理が終わる");
        live_left(&h)
    };
    let text = with(true);
    assert!(text.ends_with("左の画面が 1 件変わりました"), "{text}");
    let text = with(false);
    assert!(
        text.ends_with("左の画面が 2 件変わりました"),
        "対照: {text}"
    );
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

fn cards(h: &EngineHost) -> usize {
    h.model()
        .left_world()
        .keys()
        .filter(|k| k.starts_with("cards/"))
        .count()
}

#[test]
fn evt19_row_keep_saving_hints_and_input_while_processing_do_not_draw() {
    // 表の「処理中→処理中」の行: 保存・ヒント・処理中の入力では控えを保ち、左は処理の前のまま（ページの再読み込みは
    // `evt19_a_reload_during_processing_keeps_the_left_before_processing`）。
    let mut h = host(true);
    h.update(make_card());
    tick(&mut h);
    tick(&mut h);
    assert_eq!(real_card(&h).as_deref(), Some("building"));
    for action in [
        HostAction::Engine(Op::Control(Control::Save)),
        HostAction::OpenHint,
        make_card(),
    ] {
        h.update(action);
        assert!(busy(&h));
        assert_eq!(shown_card(&h), None, "処理の前のまま");
    }
    while busy(&h) {
        tick(&mut h);
    }
    assert_eq!(shown_card(&h).as_deref(), Some("saved"));
}

#[test]
fn evt19_row_fast_forward_on_still_draws_once_with_the_difference() {
    // 表の「早送りが入の完了」の行: `reduce` では入でも早送りが効かず（SHELL-29。`docs/testing.md` 5.564）、1 件ずつ進んで
    // 処理中の間は処理の前のまま、最後の進行で控えとの差分を 1 回だけ描く。
    let mut h = host(true);
    h.update(make_card());
    h.update(HostAction::ToggleFastForward);
    tick(&mut h);
    assert!(busy(&h), "reduce では入でも 1 件ずつ進む");
    assert_eq!(shown_card(&h), None, "処理の前のまま");
    while busy(&h) {
        tick(&mut h);
    }
    assert_eq!(shown_card(&h).as_deref(), Some("saved"));
    assert!(
        live_left(&h).ends_with("左の画面が 1 件変わりました"),
        "{}",
        live_left(&h)
    );
}

#[test]
fn evt19_row_turning_the_setting_on_and_off_while_processing() {
    // 表の「設定を入れる・切る（処理中）」の行: 入れるとログから控えを作り（処理の前）、切ると今の値を描く。
    let mut h = host(false);
    h.update(make_card());
    tick(&mut h);
    tick(&mut h);
    assert_eq!(shown_card(&h).as_deref(), Some("building"));
    h.set_reduced_motion(true);
    assert_eq!(shown_card(&h), None, "入れると処理の前");
    h.set_reduced_motion(false);
    assert_eq!(shown_card(&h).as_deref(), Some("building"), "切ると今の値");
}

#[test]
fn evt19_row_stop_after_a_restore_says_nothing() {
    // 表の「停止」の行（kHZE）: 処理中の時点へ復帰した後、途中の段で別のカードが置かれてから停止すると、処理の前へ
    // 巻き戻す。控えとの差分は 0 でないが、停止は基準点なので、入力の成果として読み上げない。
    let mut h = host_with(ir_more_paths(), true);
    h.update(make_card());
    tick(&mut h);
    tick(&mut h);
    let id = save(&mut h);
    while busy(&h) {
        tick(&mut h);
    }
    restore(&mut h, id);
    assert!(busy(&h));
    assert_eq!(cards(&h), 2, "復帰先（extra と building の sample）を描く");
    tick(&mut h);
    assert_eq!(cards(&h), 2, "途中の段の other は描かない");
    h.update(HostAction::Engine(Op::Control(Control::Stop)));
    assert!(!busy(&h));
    assert_eq!(cards(&h), 0, "処理の前へ巻き戻す");
    assert_eq!(live_left(&h), "", "停止では左の変化を言わない");
}

#[test]
fn evt19_row_a_restore_just_before_the_end_counts_from_the_restored_world() {
    // 表の「復帰（→処理中）」の行（kHZH）: 最後の段の直前へ復帰し、次の進行で処理が終わると、件数は復帰先との差分
    // （sample が saved になった 1 件）で数える。復習の件数（extra・other・sample の 3 件）ではない。
    let mut h = host_with(ir_more_paths(), true);
    h.update(make_card());
    tick(&mut h);
    tick(&mut h);
    tick(&mut h);
    let id = save(&mut h);
    tick(&mut h);
    assert!(!busy(&h));
    restore(&mut h, id);
    assert!(busy(&h));
    assert_eq!(shown_card(&h).as_deref(), Some("building"));
    tick(&mut h);
    assert!(!busy(&h));
    assert_eq!(shown_card(&h).as_deref(), Some("saved"));
    assert!(
        live_left(&h).ends_with("左の画面が 1 件変わりました"),
        "{}",
        live_left(&h)
    );
}

/// [`ir_more_paths`] で、st-1-5 を確認を省く Step（st-1-3 の `confirm`）にし、達成の後の遷移を、自分を呼び出し先にする
/// 節点（`enter` が自分）へ向けた写し。最後の進行で遷移の上限に達し、core は受付の時点へ巻き戻して処理中を外す
/// （SAFE-34・SAFE-35）。
fn ir_limit_at_end() -> Ir {
    let mut v = serde_json::to_value(ir_more_paths()).unwrap();
    let nodes = v["nodes"].as_array_mut().unwrap();
    let confirm = nodes
        .iter()
        .find(|n| n["uid"] == "main/st-1-3")
        .expect("st-1-3")["step"]["confirm"]
        .clone();
    let st = nodes
        .iter_mut()
        .find(|n| n["uid"] == "main/st-1-5")
        .expect("st-1-5");
    st["step"]["next"] = serde_json::json!([{ "to": "main/u-self", "when": null }]);
    st["step"]["on_achieved"] = serde_json::json!([]);
    st["step"]["confirm"] = confirm;
    let scope = st["scope"].clone();
    let unit = st["unit"].clone();
    nodes.push(serde_json::json!({
        "uid": "main/u-self", "scope": scope, "unit": unit,
        "step": {
            "id": "u-self", "title": "u-self", "final": true,
            "use": { "module": "loop", "instance": "self", "args": {} }
        },
        "enter": "main/u-self", "exit_to": null
    }));
    load_ir(&serde_json::to_vec(&v).unwrap()).expect("load_ir")
}

#[test]
fn evt19_row_a_transition_limit_after_a_restore_says_nothing() {
    // 表の「遷移の上限」の行（k6z2）: 処理中の時点へ復帰した後、途中の段で別のカードが置かれ、最後の進行で遷移の上限に
    // 達すると、core は受付の時点へ巻き戻す。控えとの差分は 0 でないが、上限は区切りなので、入力の成果として読み上げない。
    let mut h = host_with(ir_limit_at_end(), true);
    h.update(make_card());
    tick(&mut h);
    tick(&mut h);
    let id = save(&mut h);
    while busy(&h) {
        tick(&mut h);
    }
    restore(&mut h, id);
    assert!(busy(&h));
    assert_eq!(cards(&h), 2, "復帰先（extra と building の sample）を描く");
    tick(&mut h);
    assert_eq!(cards(&h), 2, "途中の段の other は描かない");
    tick(&mut h);
    let log = h.model().session().unwrap().log();
    assert_eq!(
        log.iter()
            .filter(|e| matches!(e, Event::TransitionLimitReached { .. }))
            .count(),
        2,
        "1 周目と復帰後の最後の進行で上限に達する"
    );
    assert!(!busy(&h));
    assert_eq!(
        h.model().left_world(),
        h.model().world(),
        "巻き戻した今の値を描く"
    );
    assert_eq!(live_left(&h), "", "上限では左の変化を言わない");
}

/// 控えている間は左が描く値が変わらないので、ビューの list を積まない。処理中でなくなった操作で積む（EVT-19）。
/// 対照: 動きを抑えない設定では、進行ごとに積む。
#[test]
fn evt19_reduce_skips_the_view_list_while_holding() {
    let (during, end) = view_list_dirty_while_busy(true);
    assert!(!during.is_empty(), "処理中の進行がある");
    assert!(
        during.iter().all(|d| !d),
        "控えている間は積まない: {during:?}"
    );
    assert!(end, "処理中でなくなった操作で積む");
    let (during, end) = view_list_dirty_while_busy(false);
    assert!(
        during.iter().all(|d| *d),
        "対照: 進行ごとに積む: {during:?}"
    );
    assert!(end);
}

#[test]
fn evt19_a_fast_forward_ending_at_the_limit_counts_only_from_the_boundary() {
    // 区切りの範囲（#2218）: 早送りは複数の進行を 1 回の操作にまとめる。最後の進行が遷移の上限で受付の時点へ巻き戻すと、
    // 左の変化の要約は最後の区切り（`TransitionLimitReached`）からの分だけで作り、取り消された途中の進行の入力の変化で
    // 作らない。上限に達した操作の前の通知（早送りでは受付で置いた `cards/accepted` の 1 件）を、上限を単発の進行で
    // 迎えたとき（対照。動きを抑えない設定なので、途中の進行ごとに通知が進む）と同じく保つ。
    let ir = {
        let mut v = serde_json::to_value(ir_limit_at_end()).unwrap();
        let st = v["nodes"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|n| n["uid"] == "main/st-1-5")
            .expect("st-1-5");
        st["step"]["rules"][0]["outcome"]["effects"] =
            serde_json::json!([{ "put": { "path": "cards/accepted", "attrs": { "state": "x" } } }]);
        load_ir(&serde_json::to_vec(&v).unwrap()).expect("load_ir")
    };
    let end = |fast: bool| {
        let mut h = host_with(ir.clone(), false);
        h.update(make_card());
        let accepted = live_left(&h);
        assert!(
            accepted.ends_with("左の画面が 1 件変わりました"),
            "{accepted}"
        );
        if fast {
            h.update(HostAction::ToggleFastForward);
        }
        let n0 = h.model().session().unwrap().log().len();
        let mut last = live_left(&h);
        for _ in 0..8 {
            if !busy(&h) {
                break;
            }
            last = live_left(&h);
            tick(&mut h);
        }
        let log = h.model().session().unwrap().log();
        assert!(
            log[n0..]
                .iter()
                .any(|e| matches!(e, Event::TransitionLimitReached { .. })),
            "最後の進行で上限に達する"
        );
        assert!(!busy(&h));
        (accepted, last, live_left(&h))
    };
    let (accepted, before, fast) = end(true);
    assert_eq!(before, accepted, "早送りは 1 回の操作");
    assert_eq!(fast, accepted, "早送り: 途中の進行の変化で作り直さない");
    let (_, before, single) = end(false);
    assert_ne!(before, "", "{before}");
    assert_eq!(single, before, "対照: 単発の進行で上限に達しても保つ");
}

/// st-1-5 と st-1-6 を、確認を省く処理つきの `wait` の Step にした写し（#2207。EP-1）。st-1-5 は最後の進行で達成して
/// 続けて st-1-6 に入る。st-1-6 は 1 段目で `cards/second` を
/// `building` で置き、2 段目で `saved` にする。
fn ir_waits() -> Ir {
    let mut ir = ir();
    for n in &mut ir.nodes {
        let wait = |n: &mut fandhe_workshop_contract::ir::Node| {
            n.step.input = Some(serde_json::json!({ "kind": "wait" }));
            n.step.rules = vec![];
            n.step.confirm =
                Some(serde_json::json!({ "kind": "none", "reason": "待つだけの場面" }));
        };
        if n.uid == "main/st-1-5" {
            wait(n);
        } else if n.uid == "main/st-1-6" {
            wait(n);
            n.step.processing = vec![
                serde_json::json!({ "name": "q1", "effects": [{ "put": { "path": "cards/second", "attrs": { "state": "building" } } }] }),
                serde_json::json!({ "name": "q2", "effects": [{ "set_attr": { "path": "cards/second", "attr": "state", "value": "saved" } }] }),
            ];
        }
    }
    ir
}

fn shown(h: &EngineHost, path: &str) -> Option<String> {
    h.model()
        .left_world()
        .get(path)
        .map(|e| e.attrs["state"].clone())
}

#[test]
fn 動きを抑える間は前後の切り替えも処理の前のままで_終わると出る() {
    let mut h = host(true);
    h.update(make_card());
    while busy(&h) {
        assert_eq!(h.model().left_phase(), None, "処理の前は比べるものが無い");
        tick(&mut h);
    }
    assert_eq!(h.model().left_phase(), Some(Phase::After));
    assert!(!h.model().left_world_before().contains_key("cards/sample"));
    h.update(HostAction::SelectPhase(Phase::Before));
    let before = h.model().left_world_before();
    let saved = h.history_to_save().expect("保存の値");
    let mut r = host(true);
    r.boot(Some(saved.as_bytes()));
    assert_eq!(r.model().left_phase(), Some(Phase::After), "開き直すと後");
    assert_eq!(r.model().left_world_before(), before);
}

/// 開き直したホストの左が、操作を続けてきたホストの左と同じか。
fn assert_same_left_after_reopen(h: &EngineHost, ir: &Ir) {
    let saved = h.history_to_save().expect("保存の値");
    let mut r = host_with(ir.clone(), true);
    r.boot(Some(saved.as_bytes()));
    assert!(busy(&r), "処理中のまま開き直す");
    assert_eq!(
        r.model().left_world(),
        h.model().left_world(),
        "操作の中と再読み込みで左が同じ"
    );
    assert_eq!(
        r.model().left_marks(),
        h.model().left_marks(),
        "操作の中と再読み込みで左の印が同じ"
    );
    assert_eq!(
        r.model().left_log_len(),
        h.model().left_log_len(),
        "操作の中と再読み込みで左の折り畳みの位置が同じ"
    );
}

/// `ir` の題（`live-left` の文の期待値を作る）。
fn title(ir: &Ir, uid: &str) -> String {
    ir.nodes
        .iter()
        .find(|n| n.uid == uid)
        .expect("節点")
        .step
        .title
        .clone()
}

/// 1 回の更新で `live-left` が書かれたか。
fn left_written(h: &EngineHost) -> bool {
    h.dirty_fields().contains(&LIVE_LEFT_FIELD.name)
}

/// 1 回の更新で、今のビューの成果物一覧が dirty に積まれたか（一覧の描き直しの通知）。
fn list_written(h: &EngineHost) -> bool {
    h.dirty_fields()
        .contains(&h.model().selected_view().list_field())
}

#[test]
fn evt19_row_x1_landing_on_a_wait_step_by_a_move_draws_the_landing_once_and_holds_from_there() {
    // X1（#2221 の決定）: 移動・開始で処理を持つ `wait` の Step に着くと区間の区切りで、着いた操作の後を 1 回だけ描いて
    // 基準に置く。再読み込みでも同じ時点から控える。
    let ir = ir_waits();
    let mut h = host_with(ir.clone(), true);
    h.update(HostAction::Engine(Op::Control(Control::GoTo(StepUid(
        "main/st-1-5".to_owned(),
    )))));
    assert!(busy(&h), "着地で処理中");
    assert!(list_written(&h), "着いた操作で一覧を描く");
    assert_eq!(
        h.model().left_world(),
        h.model().world(),
        "着いた時点を描く"
    );
    assert_same_left_after_reopen(&h, &ir);
    tick(&mut h);
    assert!(!list_written(&h), "途中の進行では一覧を描き直さない");
    tick(&mut h);
    assert!(!list_written(&h), "途中の進行では一覧を描き直さない");
    assert_eq!(real_card(&h).as_deref(), Some("building"));
    assert_eq!(shown_card(&h), None, "処理中は着いた時点のまま");
    assert_ne!(
        h.model().left_marks(),
        h.model().projection().marks(),
        "途中の進行の印は左に出ない"
    );
    assert_same_left_after_reopen(&h, &ir);
}

#[test]
fn evt19_row_x1_landing_on_a_wait_step_by_a_begin_holds_the_start_effects() {
    // X1 を開始で: 開始点の効果は着いた操作の分なので、着いた時点に描き、最初の進行の後も再読み込みの後もその値で控える
    // （`Entered` より前の世界状態で控える実装では、効果のカードが消える）。
    let mut ir = ir_waits();
    ir.starts.push(fandhe_workshop_contract::ir::Start {
        id: "x1-begin".to_owned(),
        node: "main/st-1-5".to_owned(),
        effects: vec![
            serde_json::json!({ "put": { "path": "cards/begun", "attrs": { "state": "ready" } } }),
        ],
        guidance: None,
        requires: None,
        unmet: None,
    });
    let mut h = host_with(ir.clone(), true);
    h.update(HostAction::Engine(Op::Control(Control::Begin(
        "x1-begin".into(),
    ))));
    assert!(busy(&h), "着地で処理中");
    assert!(list_written(&h), "着いた操作で一覧を描く");
    assert_eq!(
        shown(&h, "cards/begun").as_deref(),
        Some("ready"),
        "開始点の効果を描く"
    );
    assert_same_left_after_reopen(&h, &ir);
    tick(&mut h);
    assert!(!list_written(&h), "途中の進行では一覧を描き直さない");
    assert_eq!(
        shown(&h, "cards/begun").as_deref(),
        Some("ready"),
        "最初の進行の後も控える"
    );
    tick(&mut h);
    assert!(!list_written(&h), "途中の進行では一覧を描き直さない");
    assert_eq!(real_card(&h).as_deref(), Some("building"));
    assert_eq!(shown_card(&h), None, "処理中は着いた時点のまま");
    assert_same_left_after_reopen(&h, &ir);
}

#[test]
fn evt19_row_x2_entering_the_next_wait_step_after_the_last_tick_ends_the_interval_and_holds_again()
{
    // X2（#2221 の決定）: 最後の進行の達成から続けて次の `wait` の Step に入ると、前の区間はそこで終わって 1 回だけ描き、
    // 入った操作の後を次の区間の基準に置く。再読み込みでも同じ時点から控える。
    let ir = ir_waits();
    let mut h = host_with(ir.clone(), true);
    h.update(HostAction::Engine(Op::Control(Control::GoTo(StepUid(
        "main/st-1-5".to_owned(),
    )))));
    // 区間の途中では書かず、着地（前の区間の終わり）でだけ書く。
    let mut written = Vec::new();
    let mut listed = Vec::new();
    for _ in 0..4 {
        tick(&mut h);
        written.push(left_written(&h));
        listed.push(list_written(&h));
    }
    assert_eq!(
        written,
        [false, false, false, true],
        "前の区間の終わりで 1 回だけ"
    );
    assert_eq!(
        listed,
        [false, false, false, true],
        "一覧も前の区間の終わり（次の Step への着地）でだけ描く"
    );
    let current = h.model().session().unwrap().state().run.current.clone();
    assert_eq!(current, Some(StepUid("main/st-1-6".to_owned())));
    assert!(busy(&h), "st-1-6 の処理中");
    assert_eq!(
        shown_card(&h).as_deref(),
        Some("saved"),
        "前の区間の結果を描く"
    );
    let first = live_left(&h);
    assert!(
        first.ends_with(&left_text(&title(&ir, "main/st-1-5"), 1)),
        "前の区間の Step と件数: {first}"
    );
    // 次の区間の進行は「次へ」の後に始まる。
    h.update(HostAction::NextStep);
    assert_same_left_after_reopen(&h, &ir);
    tick(&mut h);
    assert!(!left_written(&h), "次の区間の途中では書かない");
    assert!(!list_written(&h), "次の区間の途中では一覧を描き直さない");
    assert_eq!(
        shown(&h, "cards/second"),
        None,
        "次の区間は入った時点のまま"
    );
    assert_ne!(
        h.model().left_marks(),
        h.model().projection().marks(),
        "途中の進行の印は左に出ない"
    );
    assert_same_left_after_reopen(&h, &ir);
    tick(&mut h);
    assert!(!busy(&h));
    assert!(left_written(&h), "次の区間の終わりで書く");
    assert!(list_written(&h), "次の区間の終わりで一覧を描く");
    let second = live_left(&h);
    assert_ne!(second, first, "別の通知");
    assert!(
        second.ends_with(&left_text(&title(&ir, "main/st-1-6"), 1)),
        "次の区間の Step と件数: {second}"
    );
    assert_eq!(shown(&h, "cards/second").as_deref(), Some("saved"));
}

#[test]
fn evt19_row_x2_the_chapter_end_auto_save_keeps_the_reopened_base() {
    // X2 で前の Step が章の終わり（`final`）なら、着いた操作の `Changed` の後ろに章末の自動保存が足される。
    // 操作の中の基準と再読み込みの基準（折り畳みの位置を含む）が同じになる。
    let mut ir = ir_waits();
    for n in &mut ir.nodes {
        if n.uid == "main/st-1-5" {
            n.step.is_final = true;
        }
    }
    let mut h = host_with(ir.clone(), true);
    h.update(HostAction::Engine(Op::Control(Control::GoTo(StepUid(
        "main/st-1-5".to_owned(),
    )))));
    for _ in 0..4 {
        tick(&mut h);
    }
    let log = h.model().session().unwrap().log();
    assert!(
        matches!(log.last(), Some(Event::CheckpointSaved { .. })),
        "章末の自動保存が着いた操作の末尾にある: {:?}",
        log.last()
    );
    assert_eq!(
        h.model().session().unwrap().state().run.current,
        Some(StepUid("main/st-1-6".to_owned()))
    );
    assert!(busy(&h), "st-1-6 の処理中");
    assert_same_left_after_reopen(&h, &ir);
    h.update(HostAction::NextStep);
    tick(&mut h);
    assert_same_left_after_reopen(&h, &ir);
}

/// 処理中の `live-left` の更新を、受付から処理中でなくなるまで集める（束縛点が dirty に積まれた操作の後の文だけ）。
fn left_updates_through_processing(ir: Ir, reduced: bool) -> Vec<String> {
    let mut h = host_with(ir, reduced);
    h.update(make_card());
    let mut out = Vec::new();
    loop {
        if h.dirty_fields().contains(&LIVE_LEFT_FIELD.name) {
            out.push(live_left(&h));
        }
        if !busy(&h) {
            return out;
        }
        tick(&mut h);
    }
}

#[test]
fn a11y10_without_reduce_the_left_summary_is_updated_each_time_the_count_grows() {
    // A11Y-10 の D-123 の仮の決定（今の形のまま）: 動きを抑えない設定では、処理中に左の変化の件数が増えるたびに
    // 要約を更新し、1 回にまとめない。件数が同じ進行（同じカードの状態だけが変わる）では更新しない。
    let grows = left_updates_through_processing(ir_more_paths(), false);
    assert_eq!(grows.len(), 3, "{grows:?}");
    for (i, t) in grows.iter().enumerate() {
        let n = i + 1;
        assert!(
            t.starts_with(&format!("左 {n}: "))
                && t.ends_with(&format!("左の画面が {n} 件変わりました")),
            "{t}"
        );
    }
    let same = left_updates_through_processing(ir(), false);
    assert_eq!(same.len(), 1, "件数が同じ進行では更新しない: {same:?}");
    // 対照: 動きを抑える設定では、終わりに 1 回だけ（EVT-19・A11Y-29）。
    let reduced = left_updates_through_processing(ir_more_paths(), true);
    assert_eq!(reduced.len(), 1, "{reduced:?}");
    assert!(reduced[0].ends_with("左の画面が 3 件変わりました"));
}

/// st-1-5 の 1 段目で `cards/a` を置き、2 段目で `cards/a` を消して `cards/sample` を置く写し。
/// 2 つの段で、同じ Step の変化の件数が同じ（1 件）まま、変わった経路だけが入れ替わる。
fn ir_swap_paths() -> Ir {
    let mut ir = ir();
    let node = ir
        .nodes
        .iter_mut()
        .find(|n| n.uid == "main/st-1-5")
        .expect("st-1-5");
    node.step.processing[0]["effects"] =
        serde_json::json!([{ "put": { "path": "cards/a", "attrs": { "state": "x" } } }]);
    node.step.processing[1]["effects"] = serde_json::json!([
        { "remove": "cards/a" },
        { "put": { "path": "cards/sample", "attrs": { "state": "building" } } }
    ]);
    ir
}

/// 同じ Step・同じ件数で `live-left` の文を書かない更新でも、寄せ先はその更新で変わった経路に決め直す（#2556）。
/// 動きを抑えない設定で、段ごとの寄せ先が印の部分集合で、最後の段（`cards/sample` だけを変える）で `cards/a` が残らない。
#[test]
fn left_focus_follows_each_update_even_when_the_text_stays_the_same() {
    let mut h = host_with(ir_swap_paths(), false);
    h.update(make_card());
    let mut seen = Vec::new();
    while busy(&h) {
        tick(&mut h);
        let marks: Vec<&str> = h
            .model()
            .left_marks()
            .iter()
            .map(|m| m.path.as_str())
            .collect();
        let focus: Vec<&str> = h.model().left_focus().iter().map(String::as_str).collect();
        assert!(
            focus.iter().all(|p| marks.contains(p)),
            "印の部分集合: {focus:?} {marks:?}"
        );
        seen.push((live_left(&h), focus.join(",")));
    }
    let n = seen.len();
    assert!(n >= 2);
    assert_eq!(
        seen[n - 1].0,
        seen[n - 2].0,
        "最後の 2 段は同じ文（文を書き直さない）"
    );
    assert_eq!(seen[0].1, "cards/a");
    assert_eq!(
        seen[n - 1].1,
        "cards/sample",
        "最後の段で変わったのは cards/sample だけ"
    );
}
