//! 左の成果物の、操作の前と後の切り替え（#2390。ART-2。docs/testing.md 5.583）。
//!
//! 判定の範囲: 切り替えが出る条件、「前」の中身（印が付く前の世界状態・印 0 件・指せる行 0 件）、「後」へ戻る操作と戻らない
//! 操作、表示だけの履歴、「後」で消した行の題（#2560）。動きを抑える設定で控えている間は `reduced_motion_left.rs` が見る。限界: HTML の文字列を見る。DOM が置き換わらないこと・
//! キーボード・幅 360px は `tools/browser/left-phase.test.mjs` が見る。
//! 試験では `unwrap` を使ってよい。

use std::path::Path;

use fandhe_frontend_interactive::DirtyTracked;
use fandhe_frontend_wasm_full::render_component_html;
use fandhe_workshop_core::input::{Input, Op};
use fandhe_workshop_core::{load_ir, Session};
use fandhe_workshop_pack::compile::compile_dir;
use fandhe_workshop_web::a11y::check_no_undefined;
use fandhe_workshop_web::artifact_view::{Phase, ViewKind};
use fandhe_workshop_web::engine_parts::standard_registry;
use fandhe_workshop_web::host::{EngineHost, HostAction, ImportOutcome};
use fandhe_workshop_web::parts::Component;

/// 承認のたびに行が増減する試験用の教材（`world_list` は既定の「出す」）。
fn host_with(edit: impl Fn(&mut serde_json::Value)) -> EngineHost {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/product_view_pack");
    let bytes = compile_dir(&dir).unwrap_or_else(|d| panic!("compile: {} 件の診断", d.len()));
    let mut json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    edit(&mut json);
    let ir = load_ir(&serde_json::to_vec(&json).unwrap()).unwrap();
    let node = ir.starts[0].node.clone();
    EngineHost::with_session(Session::entered_at(ir, &node), standard_registry()).unwrap()
}

fn approve(h: &mut EngineHost) {
    h.update(EngineHost::decode_action("decide", "approve").unwrap());
    loop {
        h.update(HostAction::NextStep);
        let Some(addr) = h.next_tick() else { break };
        h.update(HostAction::Engine(Op::Tick(addr)));
    }
}

/// 指せる行の操作の属性。
const POINT: &str = "data-action=\"ui\"";

/// 行に付いた変化の印（`data-mark` は印の無い行では空文字）。
fn has_mark(html: &str) -> bool {
    html.replace("data-mark=\"\"", "").contains("data-mark=")
}

/// 左の成果物の区画の HTML。
fn rows(h: &EngineHost) -> String {
    let html = render_component_html(h);
    let start = html.find("data-testid=\"part-artifact-view\"").unwrap();
    html[start..].split("</section>").next().unwrap().to_owned()
}

fn paths(h: &EngineHost) -> Vec<String> {
    rows(h)
        .split("data-path=\"")
        .skip(1)
        .map(|s| s.split('"').next().unwrap().to_owned())
        .collect()
}

#[test]
fn 変化の無い間は切り替えを出さず_操作も受けない() {
    let mut h = host_with(|_| {});
    assert_eq!(h.model().left_phase(), None);
    assert!(!render_component_html(&h).contains("left-phase-button"));
    h.update(HostAction::SelectPhase(Phase::Before));
    approve(&mut h);
    assert_eq!(h.model().left_phase(), Some(Phase::After));
}

#[test]
fn 前は印が付く前の行を印なしで出し_指せる行が無い() {
    for kind in ViewKind::ALL {
        let mut h = host_with(|_| {});
        approve(&mut h);
        let first = paths(&h);
        assert!(!first.is_empty());
        // 章の最後の Step には次に入る Step が無く、印も「前」も 1 つ前の承認の分からになる。入り直して基準点を作る。
        let here = h.model().session().unwrap().state().run.current.clone();
        let op = serde_json::json!({"control": {"go_to": here.unwrap().0}});
        h.update(HostAction::Engine(serde_json::from_value(op).unwrap()));
        assert_eq!(h.model().left_phase(), None);
        approve(&mut h);
        // Step の移動で選択は先頭のビューに戻るため、選び直す。
        h.update(HostAction::SelectView(kind));
        let after = rows(&h);
        assert!(has_mark(&after), "{}", kind.as_str());
        h.update(EngineHost::decode_action("select-phase", "before").unwrap());
        assert!(h.dirty_fields().contains(&kind.list_field()));
        assert!(h.dirty_fields().contains(&"left_phase"));
        let before = rows(&h);
        assert!(!has_mark(&before), "{}", kind.as_str());
        assert!(after.contains(POINT), "{}", kind.as_str());
        assert!(!before.contains(POINT), "{}", kind.as_str());
        let mut got = paths(&h);
        let mut want = first;
        got.sort();
        want.sort();
        assert_eq!(got, want, "{}", kind.as_str());
        check_no_undefined(&h.view()).unwrap();
        // 「後」に戻すと、印と指せる行を含めて元と同じになる。
        h.update(HostAction::SelectPhase(Phase::After));
        assert_eq!(rows(&h), after, "{}", kind.as_str());
    }
}

/// 経路 `path` の行（`li` 1 つ）の HTML。
fn row_of(h: &EngineHost, path: &str) -> String {
    let html = rows(h);
    let at = html.find(&format!("data-path=\"{path}\"")).unwrap();
    html[at..].split("</li>").next().unwrap().to_owned()
}

/// A・B を承認し、B の承認で `work/gone` を消した直後の「後」にする（上の試験と同じ入り直し）。
fn removed_after(edit: impl Fn(&mut serde_json::Value)) -> EngineHost {
    let mut h = host_with(edit);
    approve(&mut h);
    let here = h.model().session().unwrap().state().run.current.clone();
    let op = serde_json::json!({"control": {"go_to": here.unwrap().0}});
    h.update(HostAction::Engine(serde_json::from_value(op).unwrap()));
    approve(&mut h);
    h
}

#[test]
fn 後で消した行は_前の要素の題で出る() {
    for kind in ViewKind::ALL {
        let mut h = removed_after(|_| {});
        h.update(HostAction::SelectView(kind));
        assert_eq!(h.model().left_phase(), Some(Phase::After));
        let row = row_of(&h, "work/gone");
        assert!(
            row.contains("data-mark=\"remove\""),
            "{}: {row}",
            kind.as_str()
        );
        assert!(row.contains(">消える要素<"), "{}: {row}", kind.as_str());
        assert!(!row.contains(">work/gone<"), "{}: {row}", kind.as_str());
    }
}

#[test]
fn 後で消した題の無い行は_経路で出る() {
    // `work/gone` の `put` から題を外す。消す前後とも経路で出る。
    let mut h = removed_after(|v| {
        let s = serde_json::to_string(v).unwrap();
        assert_eq!(s.matches(r#"{"title":"消える要素"}"#).count(), 1);
        let s = s.replace(r#"{"title":"消える要素"}"#, "{}");
        *v = serde_json::from_str(&s).unwrap();
    });
    for kind in ViewKind::ALL {
        h.update(HostAction::SelectView(kind));
        let row = row_of(&h, "work/gone");
        assert!(
            row.contains("data-mark=\"remove\""),
            "{}: {row}",
            kind.as_str()
        );
        assert!(row.contains(">work/gone<"), "{}: {row}", kind.as_str());
        assert!(!row.contains("消える要素"), "{}: {row}", kind.as_str());
    }
}

#[test]
fn 左が変わらない操作では見ている側を保ち_変わる操作で後に戻る() {
    let mut h = host_with(|_| {});
    approve(&mut h);
    h.update(HostAction::SelectPhase(Phase::Before));
    // 拒否される入力では「前」のまま。「後」のときに拒否されても「前」へは移らない。
    let wrong = || HostAction::Engine(Op::Input(Input::Choice("none".to_owned())));
    h.update(wrong());
    assert_eq!(h.model().left_phase(), Some(Phase::Before));
    h.update(HostAction::SelectPhase(Phase::After));
    h.update(wrong());
    assert_eq!(h.model().left_phase(), Some(Phase::After));
    h.update(HostAction::SelectPhase(Phase::Before));
    approve(&mut h);
    assert_eq!(h.model().left_phase(), Some(Phase::After));
    assert!(has_mark(&rows(&h)));
}

/// 印が今のビューの `root` の外にだけある間は、切り替えを出さず操作も受けない（押しても見た目が変わらないため。#2595）。
/// 対照: 印のある `notes/draft` を含む `root` では出る。
#[test]
fn 印がビューの_root_の外にだけある間は切り替えを出さない() {
    for (root, shown) in [("board/", false), ("notes/", true)] {
        let mut h = host_with(|v| {
            v["views"]["v-files"] = serde_json::json!({"kind": "file_tree", "root": root});
        });
        h.update(HostAction::SelectView(ViewKind::FileTree));
        h.update(EngineHost::decode_action("decide", "approve").unwrap());
        assert!(!h.model().left_marks().is_empty());
        let want = shown.then_some(Phase::After);
        assert_eq!(h.model().left_phase(), want, "{root}");
        assert_eq!(
            render_component_html(&h).contains("left-phase-button"),
            shown,
            "{root}"
        );
        h.update(HostAction::SelectPhase(Phase::Before));
        assert_eq!(
            h.model().left_phase(),
            shown.then_some(Phase::Before),
            "{root}"
        );
    }
}

/// ビューを選び直して `root` が変わると、切り替えの有無も変わり、その list を描き直す（#2595）。
#[test]
fn ビューを選び直して_root_の下の印の有無が変わると切り替えを描き直す() {
    let mut h = host_with(|v| {
        v["views"]["v-files"] = serde_json::json!({"kind": "file_tree", "root": "board/"});
    });
    h.update(HostAction::SelectView(ViewKind::FileTree));
    h.update(EngineHost::decode_action("decide", "approve").unwrap());
    assert_eq!(h.model().left_phase(), None);
    h.update(HostAction::SelectView(ViewKind::Document));
    assert_eq!(h.model().left_phase(), Some(Phase::After));
    assert!(h.dirty_fields().contains(&"left_phase"));
    assert!(render_component_html(&h).contains("left-phase-button"));
}

#[test]
fn 世界状態の行を出さない教材では切り替えを出さない() {
    let mut h = host_with(|v| {
        v["pack"]["left_pane"] = serde_json::json!({"world_list": "hidden"});
    });
    approve(&mut h);
    assert!(!h.model().left_marks().is_empty());
    assert_eq!(h.model().left_phase(), None);
    h.update(HostAction::SelectPhase(Phase::Before));
    assert!(!h.dirty_fields().contains(&"left_phase"));
}

#[test]
fn 表示だけの履歴でも切り替えられる() {
    let mut h = host_with(|_| {});
    approve(&mut h);
    let mut saved: serde_json::Value = serde_json::from_str(&h.history_to_save().unwrap()).unwrap();
    saved["versions"]["content"] = serde_json::json!("99.0.0");
    let opened = h.open_history(&serde_json::to_vec(&saved).unwrap());
    assert!(matches!(opened, ImportOutcome::ViewOnly(_)), "{opened:?}");
    h.update(HostAction::SelectPhase(Phase::Before));
    assert_eq!(h.model().left_phase(), Some(Phase::Before));
    assert!(!has_mark(&rows(&h)));
}

#[test]
fn payload_は綴りの完全一致だけを受ける() {
    for bad in ["", "Before", "before ", "x"] {
        assert!(
            EngineHost::decode_action("select-phase", bad).is_none(),
            "{bad}"
        );
    }
}

/// 切り替えのボタンの `(payload, data-selected, 「（表示中）」の有無)` を並びの順に返す。
fn phase_buttons(h: &EngineHost) -> Vec<(String, String, bool)> {
    render_component_html(h)
        .split("data-testid=\"left-phase-button\"")
        .skip(1)
        .map(|s| {
            let s = s.split("</button>").next().unwrap();
            let attr = |n: &str| {
                s.split(&format!("{n}=\""))
                    .nth(1)
                    .unwrap()
                    .split('"')
                    .next()
                    .unwrap()
                    .to_owned()
            };
            (
                attr("data-payload"),
                attr("data-selected"),
                s.contains("（表示中）"),
            )
        })
        .collect()
}

#[test]
fn 切り替えは前と後の2つで_見せている側だけに印が付く() {
    let mut h = host_with(|_| {});
    approve(&mut h);
    let on = |side: &str| -> Vec<(String, String, bool)> {
        ["before", "after"]
            .iter()
            .map(|p| ((*p).to_owned(), (*p == side).to_string(), *p == side))
            .collect()
    };
    assert_eq!(phase_buttons(&h), on("after"));
    h.update(HostAction::SelectPhase(Phase::Before));
    assert_eq!(phase_buttons(&h), on("before"));
    // 見せている側を押しても変わらない。
    h.update(HostAction::SelectPhase(Phase::Before));
    assert_eq!(phase_buttons(&h), on("before"));
    h.update(HostAction::SelectPhase(Phase::After));
    assert_eq!(phase_buttons(&h), on("after"));
}
