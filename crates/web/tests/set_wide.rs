//! 画面の幅が 960px 以上かの配送（`set-wide`。#2214）の試験。
//!
//! `static/app.js` が `matchMedia("(min-width: 960px)")` を読み、wasm の `set_wide` が `set-wide` で届ける。
//! ここでは復号が 2 値の完全一致だけを受けること、届いた値がホストに残り画面を変えないこと、届く前の既定が狭い側であること、
//! 表示だけで開いた履歴の間も通ることを固定する。ブラウザからの配送は `tools/browser/set-wide.test.mjs` が確かめる。
//! 試験では `unwrap` を使ってよい。

use std::path::PathBuf;

use fandhe_workshop_core::history_envelope::build_envelope;
use fandhe_workshop_core::history_export::export_bytes;
use fandhe_workshop_core::history_load::{parse_history_envelope, parse_history_json};
use fandhe_workshop_core::history_replay::replay_legacy;
use fandhe_workshop_core::{load_ir, Session, SessionState};
use fandhe_workshop_web::engine_parts::standard_registry;
use fandhe_workshop_web::host::{EngineHost, ImportOutcome};
use fandhe_workshop_web::parts::Component;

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
    // 値を持つだけで、今は画面を変えない（使うのは #1038・#1039）。
    assert_eq!(format!("{:?}", h.view()), before);
    set(&mut h, "narrow");
    assert!(!h.wide());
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
