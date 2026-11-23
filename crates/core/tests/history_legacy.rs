//! 履歴の形式の版 1（進行の宛先と処理中に `started` が無い）の履歴を、変換して開く経路の試験（#2217、`docs/history-format.md` の 7 節）。
//!
//! 契約の試料（`two-rounds`。版 1）の `ops` を `replay_legacy` で適用し直し、`started` を埋めた `ops` と状態を基準にする。
//! その包みから `started` を全部消して版 1 にしたバイト列を `load_session` に渡し、基準と同じ状態・`ops` で開くこと、
//! 書き出し直した版 2 の包みが変換なしで開くこと、版 1 のまま版の欄だけを 2 にした包み（変換を通らない）は開かないこと、
//! 写しを書き換えた版 1 は今までどおり `replay_mismatch` になることを確かめる。呼び出し元は CI の `make test` のみである。

mod common;

use common::contract_sample::{load as load_sample, testdata_dir};
use common::history_sample::read_bytes;
use fandhe_workshop_contract::content_hash::content_hash;
use fandhe_workshop_contract::history::{HistoryOp, HISTORY_CONTRACT_VERSION};
use fandhe_workshop_contract::history_version::{HistoryVersions, Verdict};
use fandhe_workshop_contract::ir::Ir;
use fandhe_workshop_contract::load_reason::LoadReason;
use fandhe_workshop_core::history_envelope::build_envelope;
use fandhe_workshop_core::history_export::export_bytes;
use fandhe_workshop_core::history_load::{
    load_session, parse_history_envelope, parse_history_json, LoadedSession,
};
use fandhe_workshop_core::history_open::OpeningCaps;
use fandhe_workshop_core::history_replay::replay_legacy;
use fandhe_workshop_core::input::Op;
use fandhe_workshop_core::ops_record::SessionOp;
use fandhe_workshop_core::version_record::record_versions;
use fandhe_workshop_core::{load_ir, SessionState};
use serde_json::Value;

fn ir() -> Ir {
    let path = testdata_dir().join("engine-event-consistency/test-data/min-3step.json");
    load_ir(&std::fs::read(path).expect("read min-3step")).expect("load_ir")
}

fn opening(ir: &Ir) -> HistoryVersions {
    record_versions(ir, &content_hash(ir).expect("hash")).expect("versions")
}

/// 基準（`started` を埋めた `ops`・状態）と、その版 2 の包みの JSON の値。
fn upgraded() -> (Vec<SessionOp>, SessionState, Value) {
    let ir = ir();
    let env = parse_history_envelope(parse_history_json(&read_bytes("two-rounds")).expect("json"))
        .expect("envelope");
    let (state, ops) = replay_legacy(&ir, load_sample().initial, &env.ops).expect("replay");
    let built = build_envelope(&ir, &env.start, ops.clone(), state.clone()).expect("build");
    let value = serde_json::from_slice(&export_bytes(&built).expect("export")).expect("value");
    (ops, state, value)
}

/// 値の中の `started` の欄を全部消す（版 1 の形）。
fn strip_started(v: &mut Value) {
    match v {
        Value::Object(m) => {
            m.remove("started");
            m.values_mut().for_each(strip_started);
        }
        Value::Array(a) => a.iter_mut().for_each(strip_started),
        _ => {}
    }
}

fn legacy_bytes(mut v: Value, history_format: u32) -> Vec<u8> {
    strip_started(&mut v);
    v["history_format"] = history_format.into();
    serde_json::to_vec(&v).expect("bytes")
}

fn load(bytes: &[u8]) -> Result<LoadedSession, Verdict<LoadReason>> {
    let ir = ir();
    let op = opening(&ir);
    load_session(
        bytes,
        ir,
        &op,
        &OpeningCaps::current(),
        load_sample().initial,
    )
}

#[test]
fn legacy_history_opens_with_started_filled() {
    let (ops, state, value) = upgraded();
    // 試料の進行の宛先に 0 以外の `started` があること（無ければ変換を確かめたことにならない）。
    assert!(ops
        .iter()
        .any(|o| matches!(o, HistoryOp::Engine(Op::Tick(a)) if a.started != 0)));
    let loaded = load(&legacy_bytes(value, 1)).expect("legacy history opens");
    assert_eq!(loaded.session.state(), &state);
    assert_eq!(loaded.ops, ops, "the opened ops carry the filled started");
    assert!(
        loaded.notes.is_none(),
        "same versions open without conversion notes"
    );
}

#[test]
fn reexported_history_is_current_format_and_opens() {
    let (_, _, value) = upgraded();
    let loaded = load(&legacy_bytes(value, 1)).expect("legacy history opens");
    let ir = ir();
    let env = build_envelope(
        &ir,
        &loaded.start,
        loaded.ops,
        loaded.session.state().clone(),
    )
    .expect("build");
    assert_eq!(env.history_format, HISTORY_CONTRACT_VERSION);
    let again = load(&export_bytes(&env).expect("export")).expect("current format opens");
    assert_eq!(again.session.state(), loaded.session.state());
}

#[test]
fn current_format_without_started_does_not_open() {
    // 版の欄だけを 2 にした版 1 の形は変換を通らず、進行が `Stale` になって写しと合わない（変換の経路の負の対照）。
    let (_, _, value) = upgraded();
    let v = load(&legacy_bytes(value, HISTORY_CONTRACT_VERSION)).expect_err("does not open");
    assert_eq!(v.code(), Some(&LoadReason::ReplayMismatch));
}

#[test]
fn tampered_legacy_snapshot_is_replay_mismatch() {
    let (_, _, mut value) = upgraded();
    value["snapshot"]["run"]["generation"] = 99.into();
    let v = load(&legacy_bytes(value, 1)).expect_err("does not open");
    assert_eq!(v.code(), Some(&LoadReason::ReplayMismatch));
}
