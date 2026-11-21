//! 画面の幅が 960px 以上かの配送（`set-wide`。#2214）の試験。
//!
//! `static/app.js` が `matchMedia("(min-width: 960px)")` を読み、wasm の `set_wide` が `set-wide` で届ける。
//! ここでは復号が 2 値の完全一致だけを受けること、届いた値がホストに残り表示だけの間も通ること、
//! 届く前の既定が狭い側であることを固定する。試験では `unwrap` を使ってよい。

use std::path::PathBuf;

use fandhe_workshop_core::{load_ir, Session, SessionState};
use fandhe_workshop_web::engine_parts::standard_registry;
use fandhe_workshop_web::host::EngineHost;
use fandhe_workshop_web::parts::Component;

fn host() -> EngineHost {
    let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata");
    let ir = load_ir(
        &std::fs::read(data.join("engine-event-consistency/test-data/min-3step.json")).unwrap(),
    )
    .unwrap();
    let v: serde_json::Value =
        serde_json::from_slice(&std::fs::read(data.join("contract/event-sequence.json")).unwrap())
            .unwrap();
    let initial: SessionState = serde_json::from_value(v["initial"].clone()).unwrap();
    let mut h =
        EngineHost::with_session(Session::from_state(ir, initial), standard_registry()).unwrap();
    h.boot(None);
    h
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
    let mut h = host();
    assert!(!h.wide(), "届く前は狭い側");
    let before = format!("{:?}", h.view());
    h.update(EngineHost::decode_action("set-wide", "wide").unwrap());
    assert!(h.wide());
    // 値を持つだけで、今は画面を変えない（使うのは #1038・#1039）。
    assert_eq!(format!("{:?}", h.view()), before);
    h.update(EngineHost::decode_action("set-wide", "narrow").unwrap());
    assert!(!h.wide());
}
