//! 履歴の形式の版 1（進行の宛先と処理中に `started` が無い）の履歴を、変換して開く経路の試験（#2217、`docs/history-format.md` の 7 節）。
//!
//! 版 1 の写し（`tests/data/history-v1/two-rounds.json`。契約の試料を版 2 にする前の `two-rounds`）の `ops` を `replay_legacy` で適用し直し、`started` を埋めた `ops` と状態を基準にする。
//! その包みから `started` を全部消して版 1 にしたバイト列を `load_session` に渡し、基準と同じ状態・`ops` で開くこと、
//! 書き出し直した版 2 の包みが変換なしで開くこと、版 1 のまま版の欄だけを 2 にした包み（変換を通らない）は開かないこと、
//! 写しを書き換えた版 1 は今までどおり `replay_mismatch` になることを確かめる。基準を変換自身で作らない期待として、
//! 固定の回を書き入れた `ops` を版 2 の規則で適用し直したものとの一致も確かめる（`fixed_legacy_ops_change_only_started`）。
//! 写しも今のエンジンで作り直さない期待として、変換前のエンジンが書き出した包み（`tests/data/history-v1/min-3step-two-rounds.json`）を
//! 元のバイト列のまま開き、同じ期待と一致することも確かめる（`base_engine_written_legacy_history_opens_as_is`）。
//! 版 1 の形の判定は `started` を持たない版を名指しし、書き出しの最新版に依存しない（#2239）。その負の側として、0 でない
//! `started` を持つ版 2 が版 1 の経路を通らず書いた値のまま開くことも確かめる（`current_format_with_nonzero_started_opens_as_is`）。
//! 書き出しの版を 3 に上げたときの読み方（変換の段）は範囲外で、述語が版 3 を版 1 の形としないことは core の単体の試験が見る。
//! 呼び出し元は CI の `make test` のみである。

mod common;

use common::contract_sample::{load as load_sample, testdata_dir};
use common::history_sample::read_legacy_bytes;
use fandhe_workshop_contract::content_hash::content_hash;
use fandhe_workshop_contract::history::{HistoryOp, HISTORY_CONTRACT_VERSION};
use fandhe_workshop_contract::history_version::{HistoryVersions, Verdict};
use fandhe_workshop_contract::ir::Ir;
use fandhe_workshop_contract::limits::MAX_HISTORY_BYTES;
use fandhe_workshop_contract::load_reason::LoadReason;
use fandhe_workshop_core::event::{Event, IgnoreReason};
use fandhe_workshop_core::history_boot::{boot_session, BootOutcome};
use fandhe_workshop_core::history_envelope::{build_envelope, SessionEnvelope};
use fandhe_workshop_core::history_export::export_bytes;
use fandhe_workshop_core::history_load::{
    load_history, load_session, parse_history_envelope, parse_history_json, LoadedSession,
};
use fandhe_workshop_core::history_open::{open_history_upgrading, Opened, OpeningCaps};
use fandhe_workshop_core::history_replay::{
    replay, replay_legacy, verify_envelope_upgrading, SnapshotField, VerifyError,
};
use fandhe_workshop_core::input::{Control, Op};
use fandhe_workshop_core::ops_record::SessionOp;
use fandhe_workshop_core::session::RunState;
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

/// 試料の `ops`（版 1）と開始点。
fn sample_ops() -> (Vec<SessionOp>, String) {
    let env =
        parse_history_envelope(parse_history_json(&read_legacy_bytes("two-rounds")).expect("json"))
            .expect("envelope");
    (env.ops, env.start)
}

/// 基準（`started` を埋めた `ops`・状態）と、その版 2 の包みの JSON の値。
fn upgraded() -> (Vec<SessionOp>, SessionState, Value) {
    let (ops, start) = sample_ops();
    upgraded_from(&ops, &start)
}

/// `ops`（版 1）を `replay_legacy` で適用し直した基準と、その版 2 の包みの JSON の値。
fn upgraded_from(ops: &[SessionOp], start: &str) -> (Vec<SessionOp>, SessionState, Value) {
    let ir = ir();
    let (state, ops) = replay_legacy(&ir, load_sample().initial, ops).expect("replay");
    let built = build_envelope(&ir, start, ops.clone(), state.clone()).expect("build");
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

fn legacy_value(mut v: Value, history_format: u32) -> Value {
    strip_started(&mut v);
    v["history_format"] = history_format.into();
    v
}

fn legacy_bytes(v: Value, history_format: u32) -> Vec<u8> {
    serde_json::to_vec(&legacy_value(v, history_format)).expect("bytes")
}

fn limit() -> usize {
    usize::try_from(MAX_HISTORY_BYTES).expect("limit")
}

/// 試料の `ops` に 10,000 字の下書きを `fill` 件、`tune` 字の下書き、短い下書きを足した版 1 のバイト列と、変換した版 2 の長さ。
/// 最後の短い下書きが写しに残るので、`tune` を 1 増やすと版 1・版 2 とも 1 バイト長くなる。
fn padded(fill: usize, tune: usize) -> (Vec<u8>, usize) {
    let (mut ops, start) = sample_ops();
    ops.extend((0..fill).map(|_| HistoryOp::Draft("b".repeat(10_000))));
    ops.push(HistoryOp::Draft("a".repeat(tune)));
    ops.push(HistoryOp::Draft("x".to_owned()));
    let (_, _, value) = upgraded_from(&ops, &start);
    let v2 = serde_json::to_vec(&value).expect("v2").len();
    (legacy_bytes(value, 1), v2)
}

/// 版 2 が `limit` を超えない最大の `fill`（残りは 10,000 字の下書き 1 件分より短い）。
fn fill_below(limit: usize) -> usize {
    let (_, empty) = padded(0, 0);
    let (_, one) = padded(1, 0);
    (limit - empty) / (one - empty)
}

fn boot(bytes: &[u8]) -> BootOutcome {
    let ir = ir();
    let op = opening(&ir);
    boot_session(
        Some(bytes),
        ir,
        &op,
        &OpeningCaps::current(),
        load_sample().initial,
        "unused",
    )
}

/// 起動で復元した実行環境の、保存用の包みの長さ。
fn saved_len(outcome: &BootOutcome) -> usize {
    let BootOutcome::Restored { session, .. } = outcome else {
        panic!("must restore: {outcome:?}");
    };
    export_bytes(&session.envelope_for_save().expect("envelope"))
        .expect("export")
        .len()
}

/// 処理の途中で保存した版 1 の履歴の `ops`（写しとチェックポイントの `busy` が非 0 の `started` になる）。
fn busy_saved_ops() -> (Vec<SessionOp>, String) {
    let (mut ops, start) = sample_ops();
    ops.truncate(9);
    ops.push(HistoryOp::Engine(Op::Control(Control::Save)));
    (ops, start)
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
    // `replay_legacy` に依らない期待（版 1 の照合と同じ判定）: 試料の進行 12 件のうち、1 周目の停止までの 2 件と 2 周目の 5 件の
    // 計 7 件が進み、再読み込みで世代が上がった後に前の世代へ宛てた 5 件だけが `Stale` で無視される。
    let ticks = ops
        .iter()
        .filter(|o| matches!(o, HistoryOp::Engine(Op::Tick(_))))
        .count();
    assert_eq!(ticks, 12);
    let count = |f: fn(&Event) -> bool| state.log.iter().filter(|e| f(e)).count();
    assert_eq!(count(|e| matches!(e, Event::Progress { .. })), 7);
    assert_eq!(
        count(|e| matches!(
            e,
            Event::Ignored {
                reason: IgnoreReason::Stale,
                ..
            }
        )),
        5
    );
    let loaded = load(&legacy_bytes(value, 1)).expect("legacy history opens");
    assert_eq!(loaded.session.state(), &state);
    assert_eq!(loaded.ops, ops, "the opened ops carry the filled started");
    assert!(
        loaded.notes.is_none(),
        "same versions open without conversion notes"
    );
}

/// 変換から作らない期待（固定の回を書き入れた `ops`・それを版 2 の規則で適用し直した状態）と開始点。
///
/// 固定の版 1 の `ops`（試料のファイル）の各 `tick` に、固定の回を書き入れた列を期待の `ops` とし、期待の状態はそれを
/// 版 2 の規則（`replay`）で適用し直して作る。変換が `started` 以外（世代・番号・Step など）を書き換えれば、開いた
/// `ops` が期待と食い違う（#2217。`docs/history-format.md` の 7 節）。
/// 回は、処理を始めた操作の前のログの長さ（1 周目の処理は始め直しの前の 2 件が 0、ログ 8 件の後に始めた回が 5 件、
/// 2 周目の 35 件の後に始めた回が 5 件）。
fn fixed_expected() -> (Vec<SessionOp>, SessionState, String) {
    const STARTED: [u32; 12] = [0, 0, 8, 8, 8, 8, 8, 35, 35, 35, 35, 35];
    let (original, start) = sample_ops();
    let mut fixed = STARTED.iter();
    let expected_ops: Vec<SessionOp> = original
        .iter()
        .map(|o| match o {
            HistoryOp::Engine(Op::Tick(a)) => {
                let mut a = a.clone();
                assert_eq!(a.started, 0, "前提: 版 1 の試料に回は無い");
                a.started = *fixed.next().expect("tick の数が固定の回と同じ");
                HistoryOp::Engine(Op::Tick(a))
            }
            other => other.clone(),
        })
        .collect();
    assert!(fixed.next().is_none(), "tick の数が固定の回と同じ");
    let expected_state = replay(&ir(), load_sample().initial, &expected_ops).expect("replay");
    (expected_ops, expected_state, start)
}

#[test]
fn fixed_legacy_ops_change_only_started() {
    let ir = ir();
    let (expected_ops, expected_state, start) = fixed_expected();
    let built =
        build_envelope(&ir, &start, expected_ops.clone(), expected_state.clone()).expect("build");
    let value = serde_json::from_slice(&export_bytes(&built).expect("export")).expect("value");
    let loaded = load(&legacy_bytes(value, 1)).expect("legacy history opens");
    assert_eq!(loaded.ops, expected_ops, "only started is filled");
    assert_eq!(loaded.session.state(), &expected_state);
}

#[test]
fn base_engine_written_legacy_history_opens_as_is() {
    // 変換前のエンジン（7e8bf680。`HISTORY_CONTRACT_VERSION` 1）が試料の `ops` を適用し直して書き出した包み
    // （`tests/data/history-v1/min-3step-two-rounds.json`）を、写しも `ops` も今のエンジンで作り直さず、元のバイト列のまま開く。
    // 今の適用し直しのログが変換前のエンジンの書き出しと食い違えば、写しとの照合で開かない（#2217。`docs/history-format.md` の 7 節）。
    let bytes = read_legacy_bytes("min-3step-two-rounds");
    let raw: Value = serde_json::from_slice(&bytes).expect("json");
    assert_eq!(raw["history_format"], 1, "前提: 版 1 の書き出し");
    let (expected_ops, expected_state, start) = fixed_expected();
    let loaded = load(&bytes).expect("the history written by the base engine opens");
    assert_eq!(loaded.start, start);
    assert_eq!(loaded.ops, expected_ops, "only started is filled");
    assert_eq!(loaded.session.state(), &expected_state);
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

#[test]
fn legacy_history_saved_while_busy_opens() {
    // 処理の途中で保存した版 1 の履歴（処理中の写し・処理中に取ったチェックポイント）も変換して開く。
    // 写しの `run.busy`・チェックポイントの `busy` の `started` は版 1 では無いため、比べるときに 0 にそろえる分が要る。
    let (ops, start) = busy_saved_ops();
    let (_, state, value) = upgraded_from(&ops, &start);
    let busy_started = |r: &RunState| r.busy.as_ref().map(|b| b.started);
    assert!(
        matches!(busy_started(&state.run), Some(n) if n != 0),
        "前提: 処理中で終わる"
    );
    assert!(
        state
            .checkpoints
            .values()
            .any(|c| matches!(busy_started(&c.run), Some(n) if n != 0)),
        "前提: 処理中に取ったチェックポイントがある"
    );
    let loaded = load(&legacy_bytes(value, 1)).expect("legacy history saved while busy opens");
    assert_eq!(loaded.session.state(), &state);
}

#[test]
fn current_format_with_nonzero_started_opens_as_is() {
    // 版 2 の `started` は版 1 の経路（欄の拒否・0 へのそろえ・埋め直し）を通らず、書いた値のまま読む（#2239 の前後で同じ）。
    // 処理の途中で保存した版 2 は、`ops` の進行の宛先・写し・チェックポイントに 0 でない `started` を持つ。
    let (ops, start) = busy_saved_ops();
    let (filled, state, value) = upgraded_from(&ops, &start);
    let env = parse_history_envelope(value.clone()).expect("v2 envelope");
    assert_eq!(env.history_format, 2);
    assert_eq!(env.ops, filled, "`started` は書いた値のまま読む");
    assert!(
        env.ops
            .iter()
            .any(|o| matches!(o, HistoryOp::Engine(Op::Tick(a)) if a.started != 0)),
        "前提: 0 でない `started` の進行の宛先がある"
    );
    assert_eq!(env.snapshot, state);
    let ir = ir();
    let (verified, refilled) =
        verify_envelope_upgrading(&ir, load_sample().initial, &env).expect("verifies");
    assert_eq!(verified, state);
    assert_eq!(refilled, None, "版 2 は埋め直さない");
    let loaded = load(&serde_json::to_vec(&value).expect("bytes")).expect("v2 opens");
    assert_eq!(loaded.session.state(), &state);
    assert_eq!(loaded.ops, filled);
    assert!(loaded.notes.is_none(), "版 2 は変換しない");
}

#[test]
fn legacy_history_with_started_field_is_malformed() {
    // 版 1 の形に `started` は無い。進行の宛先・処理中のどこかに欄があれば、値が 0 でも `malformed`（版 1 のエンジンと同じ）。
    let (ops, start) = busy_saved_ops();
    let (_, _, value) = upgraded_from(&ops, &start);
    let base = legacy_value(value, 1);
    assert!(
        load(&serde_json::to_vec(&base).expect("bytes")).is_ok(),
        "前提: 欄が無ければ開く"
    );
    let tick_at = base["ops"]
        .as_array()
        .expect("ops")
        .iter()
        .position(|o| o.get("tick").is_some())
        .expect("tick");
    let checkpoint = base["snapshot"]["checkpoints"]
        .as_object()
        .expect("checkpoints")
        .iter()
        .find(|(_, c)| c["run"]["busy"].is_object())
        .map(|(k, _)| k.clone())
        .expect("busy checkpoint");
    // 場所ごとの、型の欄の並び（配列の形の要素の順）。
    let tick_fields: &[&str] = &["generation", "step", "index"];
    let busy_fields: &[&str] = &["done", "total"];
    let orders = [tick_fields, busy_fields, busy_fields];
    let places: [&dyn Fn(&mut Value) -> &mut Value; 3] = [
        &|v| &mut v["ops"][tick_at]["tick"],
        &|v| &mut v["snapshot"]["run"]["busy"],
        &|v| &mut v["snapshot"]["checkpoints"][checkpoint.as_str()]["run"]["busy"],
    ];
    let refused = |v: &Value| {
        load(&serde_json::to_vec(v).expect("bytes")).err()
            == Some(Verdict::Refused {
                code: LoadReason::Malformed,
            })
    };
    for (i, place) in places.iter().enumerate() {
        let mut v = base.clone();
        place(&mut v)["started"] = 0.into();
        assert!(refused(&v), "place {i}");
        // 版 1 のエンジンの型は欄の並びの配列も読んだ。版 1 で欄の数どおりの配列は表へ直して開き（`started` を
        // 足した配列は名前で見分けられないので要素の数で断る）、版 2 の配列の形は断る（エンジンは配列の形で書かない）。
        let object = place(&mut base.clone()).clone();
        assert_eq!(
            object.as_object().map(serde_json::Map::len),
            Some(orders[i].len())
        );
        let fields: Vec<Value> = orders[i].iter().map(|k| object[*k].clone()).collect();
        for (extra, format) in [(false, 1), (true, 1), (false, 2)] {
            let mut array = if format == 1 {
                base.clone()
            } else {
                let mut v2 = base.clone();
                v2["history_format"] = 2.into();
                v2
            };
            let mut items = fields.clone();
            if extra {
                items.push(0.into());
            }
            *place(&mut array) = Value::Array(items);
            let bytes = serde_json::to_vec(&array).expect("bytes");
            if !extra && format == 1 {
                let opened = load(&bytes).expect("legacy array form opens");
                let expected = load(&serde_json::to_vec(&base).expect("bytes")).expect("base");
                assert_eq!(
                    opened.session.state(),
                    expected.session.state(),
                    "array place {i}"
                );
            } else {
                assert!(
                    refused(&array),
                    "array place {i} started {extra} format {format}"
                );
            }
        }
    }
}

#[test]
fn legacy_names_matching_the_started_fields_are_not_malformed() {
    // `started` の検査は型の位置（進行の宛先・処理中）だけで行う。参照元名・属性名が `done`・`started`・`total`
    // （や `generation`・`step`・`index`・`started`）と重なる版 1 の履歴を `malformed` にしない（#2217）。
    let (ops, start) = busy_saved_ops();
    let (_, _, value) = upgraded_from(&ops, &start);
    let base = legacy_value(value, 1);
    let malformed = |v: &Value| {
        load(&serde_json::to_vec(v).expect("bytes")).err()
            == Some(Verdict::Refused {
                code: LoadReason::Malformed,
            })
    };
    fn first_attrs(v: &mut Value) -> Option<&mut serde_json::Map<String, Value>> {
        match v {
            Value::Object(o) => {
                if o.get("attrs").is_some_and(Value::is_object) {
                    return o.get_mut("attrs").and_then(Value::as_object_mut);
                }
                o.values_mut().find_map(first_attrs)
            }
            Value::Array(a) => a.iter_mut().find_map(first_attrs),
            _ => None,
        }
    }
    for names in [
        &["done", "started", "total"][..],
        &["generation", "index", "started", "step"][..],
    ] {
        let mut refs = base.clone();
        refs["versions"]["refs"] = names
            .iter()
            .map(|k| ((*k).to_owned(), Value::from("0")))
            .collect();
        assert!(!malformed(&refs), "refs {names:?}");
        let mut attrs = base.clone();
        let map = first_attrs(&mut attrs["snapshot"]).expect("前提: 写しに属性がある");
        map.clear();
        map.extend(names.iter().map(|k| ((*k).to_owned(), Value::from("v"))));
        assert!(!malformed(&attrs), "attrs {names:?}");
    }
}

#[test]
fn legacy_history_growing_past_the_size_limit_is_too_large() {
    // 変換で `started` の分だけ長くなる。版 1 のファイルが上限の内でも、版 2 が上限を超えるなら `too_large` で断る。
    // 長い下書きで大きさを上限の手前まで寄せ、最後から 2 番目の下書きの長さで 1 バイトずつ合わせる（最後の下書きが写しに残る）。
    let limit = limit();
    let build = padded;
    let fill = fill_below(limit);
    let (_, near) = build(fill, 0);
    let tune = limit - near;
    let (at_limit, v2) = build(fill, tune);
    assert_eq!(v2, limit, "前提: 版 2 がちょうど上限");
    assert!(load(&at_limit).is_ok(), "版 2 がちょうど上限なら開く");
    let (over, v2) = build(fill, tune + 1);
    assert_eq!(v2, limit + 1);
    assert!(over.len() <= limit, "前提: 版 1 のファイルは上限の内");
    assert_eq!(
        load(&over).err(),
        Some(Verdict::Refused {
            code: LoadReason::TooLarge
        })
    );
    // 型つきの包みを開く口も、同じ変換後の上限で判定する（バイト列の口と判定を共有する）。
    let typed = |bytes: &[u8]| {
        let ir = ir();
        let env = parse_history_envelope(parse_history_json(bytes).expect("json")).expect("env");
        open_history_upgrading(
            &ir,
            &opening(&ir),
            &OpeningCaps::current(),
            load_sample().initial,
            &env,
        )
    };
    assert!(typed(&at_limit).1.is_some(), "版 2 がちょうど上限なら開く");
    assert_eq!(
        typed(&over),
        (
            Opened::Refused {
                code: LoadReason::TooLarge
            },
            None
        )
    );
}

#[test]
fn legacy_history_whose_save_envelope_cannot_be_built_is_not_too_large() {
    // 開く側の IR から保存の包みの版の欄を書けない（参照元の名前の重複）なら、小さな履歴でも `too_large` にせず
    // 段 6 で開く側の版を読めないときと同じ `bad_version` で断る。`too_large` は大きさの判定だけが返す。
    let (small, _) = padded(0, 0);
    let mut dup = ir();
    for _ in 0..2 {
        dup.refs
            .push(serde_json::json!({ "name": "r", "commit": "c".repeat(40) }));
    }
    let op = opening(&ir());
    let refused = Verdict::Refused {
        code: LoadReason::BadVersion,
    };
    assert_eq!(
        load_session(
            &small,
            dup.clone(),
            &op,
            &OpeningCaps::current(),
            load_sample().initial,
        )
        .err(),
        Some(refused.clone())
    );
    let env = parse_history_envelope(parse_history_json(&small).expect("json")).expect("env");
    let (opened, filled) = open_history_upgrading(
        &dup,
        &op,
        &OpeningCaps::current(),
        load_sample().initial,
        &env,
    );
    assert_eq!(opened.verdict(), refused);
    assert_eq!(filled, None);
}

#[test]
fn legacy_history_is_measured_with_the_versions_it_will_be_saved_with() {
    // 開いた後の保存の包みの版の欄は、履歴の版の欄ではなく今の IR のもの（`envelope_for_save`）。参照元の commit が
    // 増えた教材で開くと、履歴の版の欄のままの版 2 が上限ちょうどでも保存の包みは上限を超えるので `too_large` で断る。
    let limit = limit();
    let fill = fill_below(limit);
    let (_, near) = padded(fill, 0);
    let (at_limit, v2) = padded(fill, limit - near);
    assert_eq!(v2, limit, "前提: 履歴の版の欄のままの版 2 がちょうど上限");
    assert!(load(&at_limit).is_ok(), "前提: 同じ IR なら開く");
    let mut longer = ir();
    longer
        .refs
        .push(serde_json::json!({ "name": "r", "commit": "c".repeat(40) }));
    let open = |bytes: &[u8]| {
        let op = opening(&longer);
        load_session(
            bytes,
            longer.clone(),
            &op,
            &OpeningCaps::current(),
            load_sample().initial,
        )
    };
    let (small, _) = padded(0, 0);
    assert!(
        open(&small).is_ok_and(|l| l.notes.is_some()),
        "前提: 参照元の違いは変換して開く"
    );
    assert_eq!(
        open(&at_limit).err(),
        Some(Verdict::Refused {
            code: LoadReason::TooLarge
        })
    );
}

#[test]
fn legacy_history_verifies_through_the_public_apis() {
    // 型つきの包みを受ける公開の照合（`verify_envelope_upgrading`・`open_history_upgrading`）も、版 1 を `load_session` と
    // 同じく開き、埋めた `ops` を返す。
    let (ops, state, value) = upgraded();
    let ir = ir();
    let envelope = |v: &Value| {
        parse_history_envelope(parse_history_json(&legacy_bytes(v.clone(), 1)).expect("json"))
            .expect("envelope")
    };
    let env = envelope(&value);
    let (verified, filled) =
        verify_envelope_upgrading(&ir, load_sample().initial, &env).expect("verifies");
    assert_eq!(verified, state);
    assert_eq!(
        filled.as_ref(),
        Some(&ops),
        "the filled ops come back with the state"
    );
    let (opened, filled) = open_history_upgrading(
        &ir,
        &opening(&ir),
        &OpeningCaps::current(),
        load_sample().initial,
        &env,
    );
    assert_eq!(opened.state(), Some(&state));
    assert_eq!(
        filled.as_ref(),
        Some(&ops),
        "the filled ops come back with the state"
    );
    // 版 2 の包みは埋めた `ops` を返さない（包みの `ops` のまま続きを書ける）。
    let current = parse_history_envelope(value.clone()).expect("v2 envelope");
    let (opened, filled) = open_history_upgrading(
        &ir,
        &opening(&ir),
        &OpeningCaps::current(),
        load_sample().initial,
        &current,
    );
    assert_eq!(opened.state(), Some(&state));
    assert_eq!(filled, None);
    // バイト列を判定する公開の `load_history` も、版 1 では埋めた `ops` を、版 2 では `None` を返す。
    let by_bytes = |bytes: &[u8]| {
        load_history(
            bytes,
            &ir,
            &opening(&ir),
            &OpeningCaps::current(),
            load_sample().initial,
        )
    };
    let (opened, filled) = by_bytes(&legacy_bytes(value.clone(), 1));
    assert_eq!(opened.state(), Some(&state));
    assert_eq!(filled.as_ref(), Some(&ops));
    let (opened, filled) = by_bytes(&serde_json::to_vec(&value).expect("v2 bytes"));
    assert_eq!(opened.state(), Some(&state));
    assert_eq!(filled, None);
    // 写しを書き換えた版 1 は、今までどおり食い違いの欄つきで断る。
    let mut tampered = value;
    tampered["snapshot"]["run"]["generation"] = 99.into();
    assert!(matches!(
        verify_envelope_upgrading(&ir, load_sample().initial, &envelope(&tampered)),
        Err(VerifyError::Mismatch {
            field: SnapshotField::Run
        })
    ));
}

#[test]
fn booted_legacy_history_stays_savable_after_the_reload() {
    // 起動は復元の後に再読み込み（`Reload`・`Reloaded`）を足す。変換した版 2 に足した保存用の包みが上限を超えるなら、
    // 開いた後に 1 度も保存されないので、読み込みの上限の内でも起動では `too_large` で断る（保存先の版 1 は上書きしない）。
    let limit = limit();
    // 再読み込みの分の余地を残す（下書き 1 件分 = 10,000 字以上）。
    let fill = fill_below(limit) - 1;
    let base = saved_len(&boot(&padded(fill, 0).0));
    let tune = limit - base;
    let (at_limit, _) = padded(fill, tune);
    assert_eq!(
        saved_len(&boot(&at_limit)),
        limit,
        "保存用の包みがちょうど上限なら復元する"
    );
    let (over, v2) = padded(fill, tune + 1);
    assert!(v2 <= limit, "前提: 変換した版 2 は読み込みの上限の内");
    assert!(load(&over).is_ok(), "前提: 読み込みの経路では開く");
    let outcome = boot(&over);
    assert!(
        matches!(
            outcome,
            BootOutcome::NotOpened {
                verdict: Verdict::Refused {
                    code: LoadReason::TooLarge
                },
                ..
            }
        ),
        "{outcome:?}"
    );
}

#[test]
fn typed_legacy_envelope_with_nonzero_started_is_refused() {
    // 型つきの包みを直接受ける公開の照合では、JSON の入口の欄の検査を通らない。版 1 の照合は写しの `started` を 0 にそろえ、
    // `ops` の `started` を埋め直すので、書き足した 0 でない値はその前に断る（どの場所でも。`malformed`）。
    let (ops, start) = busy_saved_ops();
    let (_, _, value) = upgraded_from(&ops, &start);
    let ir = ir();
    let base = parse_history_envelope(parse_history_json(&legacy_bytes(value, 1)).expect("json"))
        .expect("envelope");
    assert!(
        verify_envelope_upgrading(&ir, load_sample().initial, &base).is_ok(),
        "前提: 書き足さなければ開く"
    );
    let tick_at = base
        .ops
        .iter()
        .position(|o| matches!(o, HistoryOp::Engine(Op::Tick(_))))
        .expect("tick");
    let places: [&dyn Fn(&mut SessionEnvelope); 3] = [
        &|e| {
            if let HistoryOp::Engine(Op::Tick(a)) = &mut e.ops[tick_at] {
                a.started = 1;
            }
        },
        &|e| e.snapshot.run.busy.as_mut().expect("busy").started = 1,
        &|e| {
            e.snapshot
                .checkpoints
                .values_mut()
                .find_map(|c| c.run.busy.as_mut())
                .expect("busy checkpoint")
                .started = 1;
        },
    ];
    // 開く口では、版・開始点の判定（表示だけ・`replay_diverged`）より前に `malformed` で断る。
    let variants: [&dyn Fn(&mut SessionEnvelope); 3] =
        [&|_| {}, &|e| e.start = "no-such-start".to_owned(), &|e| {
            e.versions.refs.insert("other".to_owned(), "1".to_owned());
        }];
    for (i, place) in places.iter().enumerate() {
        for (j, variant) in variants.iter().enumerate() {
            let mut env = base.clone();
            place(&mut env);
            variant(&mut env);
            let (opened, ops) = open_history_upgrading(
                &ir,
                &opening(&ir),
                &OpeningCaps::current(),
                load_sample().initial,
                &env,
            );
            assert!(
                matches!(
                    opened,
                    Opened::Refused {
                        code: LoadReason::Malformed
                    }
                ),
                "place {i} variant {j}: {opened:?}"
            );
            assert!(ops.is_none(), "place {i} variant {j}");
        }
        let mut env = base.clone();
        place(&mut env);
        let err = verify_envelope_upgrading(&ir, load_sample().initial, &env).expect_err("refused");
        assert!(
            matches!(err, VerifyError::LegacyStarted),
            "place {i}: {err}"
        );
        assert_eq!(err.load_reason(), Some(LoadReason::Malformed), "place {i}");
    }
}

/// 受付の表示名の控え（#2515・#2537）: 版 1 を変換して開いても、読み込み・起動の適用し直しが控え、
/// 版 2 で開いたときと同じになる。
#[test]
fn opened_history_keeps_input_labels() {
    let (_, _, value) = upgraded();
    let labels = |s: &fandhe_workshop_core::Session| -> Vec<Option<String>> {
        s.log()
            .iter()
            .enumerate()
            .filter(|(_, e)| matches!(e, Event::InputReceived { .. }))
            .map(|(i, _)| {
                s.input_label(u32::try_from(i).expect("u32"))
                    .map(str::to_owned)
            })
            .collect()
    };
    let v1 = load(&legacy_bytes(value.clone(), 1)).expect("legacy history opens");
    // 試料の受付 7 件のうち、選択肢の宣言がある Step の `opt-memo` だけが表示名を持つ。
    assert_eq!(
        labels(&v1.session).iter().flatten().collect::<Vec<_>>(),
        ["メモ"]
    );
    let v2 = load(&serde_json::to_vec(&value).expect("v2")).expect("current format opens");
    assert_eq!(labels(&v1.session), labels(&v2.session));
    let BootOutcome::Restored { session, .. } = boot(&legacy_bytes(value, 1)) else {
        panic!("must restore");
    };
    assert_eq!(labels(session.session()), labels(&v1.session));
}
