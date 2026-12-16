//! 左で今回の操作で変わった行の印 `data-left-focus`（#2556・#2575。docs/testing.md 5.608）。
//!
//! 判定の範囲: 属性が付く行（今回の入力で変わり、印がある行）・値が空・「前」では付かない・`live-left` が空なら 0 件・
//! 切り替えで `live-left` も属性の集合も変わらない・履歴の差し替えで空になり次の操作で作り直す・ビューの `root` の外の行には
//! 付かない。動きを抑える設定の控えは `reduced_motion_left.rs` が見る。
//! 限界: HTML の文字列を見る。寄せる動き・DOM の要素が置き換わらないことはブラウザの試験が見る。
//! 試験では `unwrap` を使ってよい。

use std::path::Path;

use fandhe_frontend_wasm_client::{BindingSource, BoundValue};
use fandhe_frontend_wasm_full::render_component_html;
use fandhe_workshop_core::input::Op;
use fandhe_workshop_core::{load_ir, Session};
use fandhe_workshop_pack::compile::compile_dir;
use fandhe_workshop_web::artifact_view::{Phase, ViewKind};
use fandhe_workshop_web::engine_parts::standard_registry;
use fandhe_workshop_web::host::{EngineHost, HostAction, ImportOutcome};
use fandhe_workshop_web::live_region::LIVE_LEFT_FIELD;
use fandhe_workshop_web::parts::Component;

fn host_with(edit: impl Fn(&mut serde_json::Value)) -> EngineHost {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/product_view_pack");
    let bytes = compile_dir(&dir).unwrap_or_else(|d| panic!("compile: {} 件の診断", d.len()));
    let mut json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    edit(&mut json);
    let ir = load_ir(&serde_json::to_vec(&json).unwrap()).unwrap();
    let node = ir.starts[0].node.clone();
    EngineHost::with_session(Session::entered_at(ir, &node), standard_registry()).unwrap()
}

fn decide(h: &mut EngineHost) {
    h.update(EngineHost::decode_action("decide", "approve").unwrap());
}

/// 次の Step へ進み、処理を終える。
fn next(h: &mut EngineHost) {
    loop {
        h.update(HostAction::NextStep);
        let Some(addr) = h.next_tick() else { break };
        h.update(HostAction::Engine(Op::Tick(addr)));
    }
}

fn live_left(h: &EngineHost) -> String {
    match h.bound_value(LIVE_LEFT_FIELD.name) {
        Some(BoundValue::Text(t)) => t,
        other => panic!("live_left は文字の束縛点: {other:?}"),
    }
}

/// 左の成果物の区画で `data-left-focus` が付いた `li` の経路。属性の値が空で、`data-mark` が有り非空の行であることも確かめる。
fn focused(h: &EngineHost) -> Vec<String> {
    let html = render_component_html(h);
    let start = html.find("data-testid=\"part-artifact-view\"").unwrap();
    let section = html[start..].split("</section>").next().unwrap();
    let mut out = Vec::new();
    for li in section.split("<li").skip(1) {
        let open = li.split('>').next().unwrap();
        if !open.contains("data-left-focus") {
            continue;
        }
        assert!(open.contains("data-left-focus=\"\""), "値は空: {open}");
        assert!(
            open.contains("data-mark=\"") && !open.contains("data-mark=\"\""),
            "印のある行だけ: {open}"
        );
        let path = open.split("data-path=\"").nth(1).unwrap();
        out.push(path.split('"').next().unwrap().to_owned());
    }
    out.sort();
    out
}

/// 不変条件: 「後」を見せている間、属性がある ⇔ `live-left` が非空（打ち消し・`root` の外が無いこの教材の場面）。「前」では 0 件。
fn check_invariant(h: &EngineHost) {
    let shown = !focused(h).is_empty();
    if h.model().left_phase() == Some(Phase::Before) {
        assert!(!shown, "「前」には付けない");
    } else {
        assert_eq!(shown, !live_left(h).is_empty(), "{}", live_left(h));
    }
}

#[test]
fn 今回の入力で変わった行にだけ付き_通知が空になると消える() {
    for kind in ViewKind::ALL {
        let mut h = host_with(|_| {});
        h.update(HostAction::SelectView(kind));
        check_invariant(&h);
        decide(&mut h);
        assert_eq!(
            focused(&h),
            [
                "notes/draft",
                "work/deep/leaf/item",
                "work/gone",
                "work/plain"
            ],
            "{}",
            kind.as_str()
        );
        check_invariant(&h);
        next(&mut h);
        h.update(HostAction::SelectView(kind));
        check_invariant(&h);
        decide(&mut h);
        // 先の Step の印（notes/draft など）は今回の変化でないので外れる。消した行にも付く。
        assert_eq!(
            focused(&h),
            ["work/deep/leaf/item", "work/gone", "work/new"],
            "{}",
            kind.as_str()
        );
        check_invariant(&h);
    }
}

#[test]
fn 前後の切り替えは通知も寄せ先も変えない() {
    let mut h = host_with(|_| {});
    decide(&mut h);
    let text = live_left(&h);
    let after = focused(&h);
    h.update(HostAction::SelectPhase(Phase::Before));
    assert_eq!(live_left(&h), text);
    assert!(focused(&h).is_empty());
    check_invariant(&h);
    h.update(HostAction::SelectPhase(Phase::After));
    assert_eq!(live_left(&h), text);
    assert_eq!(focused(&h), after);
}

#[test]
fn 履歴を開き直すと空になり_次の操作で作り直す() {
    let mut h = host_with(|_| {});
    decide(&mut h);
    next(&mut h);
    let saved = h.history_to_save().unwrap();
    // b を承認した後に、a の時点の履歴を開き直す。
    decide(&mut h);
    assert!(!focused(&h).is_empty());
    let opened = h.open_history(saved.as_bytes());
    assert!(matches!(opened, ImportOutcome::Open), "{opened:?}");
    assert_eq!(live_left(&h), "");
    assert!(focused(&h).is_empty());
    decide(&mut h);
    assert_eq!(
        focused(&h),
        ["work/deep/leaf/item", "work/gone", "work/new"]
    );
    check_invariant(&h);
}

#[test]
fn ビューの_root_の外の行には付かない() {
    let mut h = host_with(|v| {
        v["views"]["v-files"] = serde_json::json!({"kind": "file_tree", "root": "notes/"});
    });
    h.update(HostAction::SelectView(ViewKind::FileTree));
    decide(&mut h);
    assert_eq!(focused(&h), ["notes/draft"]);
    // 件数も root の下だけを数える（4 件の変化のうち notes/draft の 1 件。#2595）。
    assert!(
        live_left(&h).ends_with("左の画面が 1 件変わりました"),
        "{}",
        live_left(&h)
    );
    next(&mut h);
    h.update(HostAction::SelectView(ViewKind::FileTree));
    decide(&mut h);
    // 変わった行が全部 root の外なら、通知も寄せ先も 0 件（見えない行の変化を言わない・誤った行へは寄らない）。
    assert_eq!(live_left(&h), "");
    assert!(focused(&h).is_empty());
}
