//! 画面の幅が 960px 以上かの配送（`set-wide`。#2214）の試験。
//!
//! `static/app.js` が `matchMedia("(min-width: 960px)")` を読み、wasm の `set_wide` が `set-wide` で届ける。
//! ここでは復号が 2 値の完全一致だけを受けること、届いた値がホストに残ること、届く前の既定が狭い側であること、
//! 表示だけで開いた履歴の間も通ること、幅で tabpanel の `role`・`aria-labelledby` の組が決まること（a11y 版 3。D-118。#1039）
//! を固定する。ブラウザからの配送は `tools/browser/set-wide.test.mjs` が確かめる。
//! 試験では `unwrap` を使ってよい。

use std::path::PathBuf;

use fandhe_frontend_core::Node;
use fandhe_frontend_interactive::DirtyTracked;
use fandhe_frontend_wasm_client::{BindingSource, BoundValue};

use fandhe_workshop_core::history_envelope::build_envelope;
use fandhe_workshop_core::history_export::export_bytes;
use fandhe_workshop_core::history_load::{parse_history_envelope, parse_history_json};
use fandhe_workshop_core::history_replay::replay_legacy;
use fandhe_workshop_core::{load_ir, Session, SessionState};
use fandhe_workshop_web::a11y::{self, PaneTab};
use fandhe_workshop_web::engine_parts::standard_registry;
use fandhe_workshop_web::host::{EngineHost, ImportOutcome};
use fandhe_workshop_web::parts::Component;
use fandhe_workshop_web::shell_frame::{pane_labelledby_field, PANE_ROLE_FIELD};

fn testdata() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata")
}

/// `min-3step` の IR の JSON。`version` が空でなければ `pack.version` を書き換える（表示だけの履歴を作るため）。
fn ir_json(version: &str) -> Vec<u8> {
    let bytes = std::fs::read(testdata().join("engine-event-consistency/test-data/min-3step.json"))
        .unwrap();
    if version.is_empty() {
        return bytes;
    }
    let mut v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    v["pack"]["version"] = serde_json::json!(version);
    v["pack"]["vocab"] = serde_json::json!("1.2");
    serde_json::to_vec(&v).unwrap()
}

fn initial() -> SessionState {
    let v: serde_json::Value = serde_json::from_slice(
        &std::fs::read(testdata().join("contract/event-sequence.json")).unwrap(),
    )
    .unwrap();
    serde_json::from_value(v["initial"].clone()).unwrap()
}

fn host_at(version: &str) -> EngineHost {
    let ir = load_ir(&ir_json(version)).unwrap();
    let mut h =
        EngineHost::with_session(Session::from_state(ir, initial()), standard_registry()).unwrap();
    h.boot(None);
    h
}

/// `version` の教材で書いた履歴のバイト列。
fn history(version: &str) -> Vec<u8> {
    let ir = load_ir(&ir_json(version)).unwrap();
    let sample = std::fs::read(testdata().join("contract/history/two-rounds.json")).unwrap();
    let env = parse_history_envelope(parse_history_json(&sample).unwrap()).unwrap();
    let (state, ops) = replay_legacy(&ir, initial(), &env.ops).unwrap();
    let built = build_envelope(&ir, &env.start, ops, state).unwrap();
    export_bytes(&built).unwrap()
}

fn set(h: &mut EngineHost, payload: &str) {
    h.update(EngineHost::decode_action("set-wide", payload).unwrap());
}

#[test]
fn set_wide_は2値の完全一致だけを受ける() {
    assert!(EngineHost::decode_action("set-wide", "wide").is_some());
    assert!(EngineHost::decode_action("set-wide", "narrow").is_some());
    for bad in ["", "Wide", "true", "1", "wide ", " narrow", "wide\0"] {
        assert!(
            EngineHost::decode_action("set-wide", bad).is_none(),
            "{bad:?}"
        );
    }
}

#[test]
fn 届いた幅がホストに残り既定は狭い側() {
    let mut h = host_at("");
    assert!(!h.wide(), "届く前は狭い側");
    let before = format!("{:?}", h.view());
    set(&mut h, "wide");
    assert!(h.wide());
    set(&mut h, "narrow");
    assert!(!h.wide());
    // 狭い側へ戻すと、画面は届く前と同じになる（広い間の差は tabpanel の 2 属性だけ。下の試験）。
    assert_eq!(format!("{:?}", h.view()), before);
}

/// `id` の要素の `role` と `aria-labelledby`。
fn panel_attrs<'a>(n: &'a Node, id: &str) -> Option<(&'a str, &'a str)> {
    let Node::Element {
        attrs, children, ..
    } = n
    else {
        return None;
    };
    let get = |k: &str| attrs.iter().find(|(a, _)| a == k).map(|(_, v)| v.as_str());
    if get("id") == Some(id) {
        return Some((get("role")?, get("aria-labelledby")?));
    }
    children.iter().find_map(|c| panel_attrs(c, id))
}

/// 画面の tabpanel 2 つと束縛点の値が、幅 `wide` の組（`PaneTab::panel_attrs`）と一致し、定義外の検査を通ること。
fn assert_panels(h: &EngineHost, wide: bool) {
    let v = h.view();
    a11y::check_no_undefined(&v).unwrap();
    for t in PaneTab::ALL {
        let (role, by) = t.panel_attrs(wide);
        assert_eq!(
            panel_attrs(&v, t.panel_id()),
            Some((role, by)),
            "{t:?} wide={wide}"
        );
        let text = |f: &str| match h.bound_value(f) {
            Some(BoundValue::Text(s)) => s,
            other => panic!("{f}: {other:?}"),
        };
        assert_eq!(text(PANE_ROLE_FIELD.name), role);
        assert_eq!(text(pane_labelledby_field(t).name), by);
    }
}

#[test]
fn 幅で_tabpanel_の役割の組が決まる() {
    assert_eq!(
        PaneTab::Ops.panel_attrs(false),
        ("tabpanel", "pane-tab-ops")
    );
    assert_eq!(
        PaneTab::Artifacts.panel_attrs(false),
        ("tabpanel", "pane-tab-artifacts")
    );
    for t in PaneTab::ALL {
        assert_eq!(t.panel_attrs(true), ("", ""));
    }
    let mut h = host_at("");
    // 届く前は 960px 未満として扱う。
    assert_panels(&h, false);
    let fields = [
        PANE_ROLE_FIELD.name,
        pane_labelledby_field(PaneTab::Ops).name,
        pane_labelledby_field(PaneTab::Artifacts).name,
    ];
    for (payload, wide) in [("wide", true), ("narrow", false), ("wide", true)] {
        set(&mut h, payload);
        assert!(
            fields.iter().all(|f| h.dirty_fields().contains(f)),
            "{payload}"
        );
        assert_panels(&h, wide);
        // 同じ幅が届き直しても積まない。
        set(&mut h, payload);
        assert!(
            !fields.iter().any(|f| h.dirty_fields().contains(f)),
            "{payload} again"
        );
    }
}

#[test]
fn 表示だけで開いた履歴の間も幅は届く() {
    let mut h = host_at("1.0.0");
    assert!(matches!(
        h.open_history(&history("2.0.0")),
        ImportOutcome::ViewOnly(_)
    ));
    set(&mut h, "wide");
    assert!(h.wide(), "表示だけの間も捨てない");
    set(&mut h, "narrow");
    assert!(!h.wide());
}
