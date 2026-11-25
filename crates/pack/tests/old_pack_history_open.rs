//! 旧い教材と旧い履歴が新しい版のエンジンで開くこと（04-behavior の EXT-9、TASK-190 の 1/2）。
//!
//! 受け口や拡張点を後から足した版のエンジンでも、公開済みの教材（IR）と受講者の履歴が開けることを、凍結した
//! 成果物で固定する。IR の項目の追加は加算だけで行い、受け口ごとの版は持たない（D-53）。版の違いの扱いは D-52
//! に従う。ここは EXT-9 の「開く」の側で、新しい項目を使わない教材の IR がバイト単位で同じになることは
//! #463（TASK-190 の 2/2）が受け持つ。
//!
//! 「新しい版のエンジン」とは、EP-13（語彙 1.4）を含む今のエンジンを指す。凍結物は今のエンジン（コミット
//! 6fc670a、EP-13 を含む）で作った旧形式の試料で、EP-13 の追加前のエンジンが書いた成果物ではない。履歴の語彙が
//! 1.0 なのは、版 1 の IR が語彙を宣言しない（既定 1.0）ためで、旧エンジンで作った証拠ではない。証明するのは
//! 「旧形式の履歴・IR を今のエンジンが開く」ことまでで、EP-13 の追加前のエンジンとの互換は示さない。次の受け口の追加は、
//! 既存の試験用の口（`OpeningCaps::with_vocab_max`・`record_versions_with`）で模す。模擬であり、過去の版の
//! エンジンの実物はこの repo に無い。
//!
//! 凍結物の置き場と作り方は `tests/data/old_histories_1/README.md`。履歴は読むだけで書き戻さない。
//! 他の試験との分担: 版 1 の golden の読みとバイト一致は `ir_compat.rs`、旧いエンジンの模型は
//! `ir_old_engine.rs`、判定の単体は `crates/core/tests/history_open.rs`。ここでは重ねない。
//!
//! 限界:
//! - 版 1 の履歴を、今 compile し直した版 2 の IR で開くと「表示だけ」になる（D-52 は変換の規則を持たない）。
//!   受け口の追加が原因ではないが、教材の配信が版 2 に替わると続きから再開できないため、境界として固定する
//! - 契約の試料 `two-rounds`・`draft-rejected` は、再読み込みの意味の実装前の写しで、受け口とは別の理由で開かない
//! - 試作の写しの形の `testdata/save-restore-versions/**/h-*.json` は今の型で読めず、対象外
//!
//! 失敗の文言には理由コード・欄の名前・ファイル名だけを出し、履歴の本文や入力値は出さない（SAFE-40）。
//! 試験では `unwrap` を使ってよい。

mod common;

use std::collections::BTreeMap;
use std::path::PathBuf;

use common::testdata;
use fandhe_workshop_contract::content_hash::content_hash;
use fandhe_workshop_contract::history::HistoryOp;
use fandhe_workshop_contract::history_version::{
    HistoryVersions, Verdict, Version3, VersionAxis, VocabVersion,
};
use fandhe_workshop_contract::ir::{Ir, SUPPORTED_IR_FORMATS};
use fandhe_workshop_contract::load_reason::LoadReason;
use fandhe_workshop_core::addr::StepUid;
use fandhe_workshop_core::event::Event;
use fandhe_workshop_core::history_boot::{boot_session, BootOutcome};
use fandhe_workshop_core::history_load::load_session;
use fandhe_workshop_core::history_open::{OpeningCaps, VOCAB_MAX};
use fandhe_workshop_core::load_ir;
use fandhe_workshop_core::ops_record::SessionOp;
use fandhe_workshop_core::recorded_session::RecordedSession;
use fandhe_workshop_core::session::{reload, RunState, Session, SessionState, Slice};
use fandhe_workshop_core::step_status::StepStatus;
use fandhe_workshop_core::version_record::{record_versions, record_versions_with};
use serde_json::Value;

const V1_GOLDENS: [&str; 4] = ["min-3step-pack", "ch1-pack", "ime-pack", "min-3step-pack-b"];
const FROZEN_HISTORY: &str = "tests/data/old_histories_1/min-3step-v1-progress.json";

fn manifest(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel)
}

fn v1_golden_bytes(name: &str) -> Vec<u8> {
    std::fs::read(manifest(&format!("tests/data/ir_format_1/{name}.ir.json"))).unwrap()
}

fn v2_golden_bytes(name: &str) -> Vec<u8> {
    std::fs::read(manifest(&format!("tests/data/golden/{name}.ir.json"))).unwrap()
}

fn frozen_history() -> Vec<u8> {
    std::fs::read(manifest(FROZEN_HISTORY)).unwrap()
}

/// 開始点の Step を `Entered` にした初期状態（`Control::Begin` は未実装のため、開始点の効果は当てない）。
/// 凍結した履歴は、同じ作り方の初期状態から記録した。
fn initial_at_start(ir: &Ir) -> SessionState {
    let uid = StepUid(ir.starts[0].node.clone());
    let mut slice = Slice::default();
    slice.status.insert(uid.clone(), StepStatus::Entered);
    let mut slices = BTreeMap::new();
    slices.insert(uid.root(), slice);
    let run = RunState {
        current: Some(uid),
        slices,
        ..RunState::default()
    };
    SessionState {
        run,
        ..SessionState::default()
    }
}

fn opening(ir: &Ir) -> HistoryVersions {
    record_versions(ir, &content_hash(ir).unwrap()).unwrap()
}

/// `engine` だけを指定した開く側の版（教材・語彙・形式は `ir` のまま）。
fn opening_with_engine(ir: &Ir, engine: Version3) -> HistoryVersions {
    record_versions_with(ir, engine, &content_hash(ir).unwrap()).unwrap()
}

/// `bytes` の履歴が記録したエンジンの版。
fn recorded_engine(bytes: &[u8]) -> Version3 {
    let v: Value = serde_json::from_slice(bytes).unwrap();
    Version3::parse(v["versions"]["engine"].as_str().unwrap()).unwrap()
}

/// `bytes` の履歴のエンジンの版を `engine` に書き換える。
fn with_recorded_engine(bytes: &[u8], engine: &str) -> Vec<u8> {
    let mut v: Value = serde_json::from_slice(bytes).unwrap();
    v["versions"]["engine"] = Value::String(engine.to_owned());
    serde_json::to_vec(&v).unwrap()
}

/// 開く側の 5 通り: 記録と同じ版・修正版 +1・副版 +1・主版 +1・実際の現行版（`opening`）。作り物の 4 通りは作るときに
/// 期待する関係を明示し、現行版は [`relation_by_components`] で分類する。現行版も [`expected`] の表で引くため、
/// エンジンの版を上げても期待の手直しは要らない。
fn openings(ir: &Ir, bytes: &[u8]) -> Vec<(String, HistoryVersions, EngineRelation)> {
    let r = recorded_engine(bytes);
    let mut out: Vec<(String, HistoryVersions, EngineRelation)> = [
        (r, EngineRelation::Same),
        (
            Version3 {
                patch: r.patch + 1,
                ..r
            },
            EngineRelation::OpeningNewerSameMajor,
        ),
        (
            Version3 {
                minor: r.minor + 1,
                patch: 0,
                ..r
            },
            EngineRelation::OpeningNewerSameMajor,
        ),
        (
            Version3 {
                major: r.major + 1,
                minor: 0,
                patch: 0,
            },
            EngineRelation::OpeningNewerMajor,
        ),
    ]
    .into_iter()
    .map(|(v, rel)| (v.to_string(), opening_with_engine(ir, v), rel))
    .collect();
    let current = opening(ir);
    let rel = relation_by_components(&r, &Version3::parse(&current.engine).unwrap());
    out.push((format!("current {}", current.engine), current, rel));
    out
}

/// 履歴のエンジンの版と、開く側のエンジンの版の関係。ほかの軸（教材・語彙・形式・参照元）は同じ前提で使う。
#[derive(Debug, Clone, Copy)]
enum EngineRelation {
    /// 同じ版（VER-2 の V-0）。
    Same,
    /// 同じ主版で開く側が新しい（V-v-1 は副版。修正版だけ新しい場合も同じ扱い）。
    OpeningNewerSameMajor,
    /// 開く側の主版が新しい（V-v-3）。
    OpeningNewerMajor,
    /// 履歴が新しい（V-v-2。主→副→修の順に比べる）。
    RecordedNewer,
}

/// 主・副・修の成分の組から関係を求める。本番の判定（`Version3` の順序・`same_major`）の回帰が期待に写らないよう、
/// それらを使わない。
fn relation_by_components(recorded: &Version3, opening: &Version3) -> EngineRelation {
    let h = (recorded.major, recorded.minor, recorded.patch);
    let o = (opening.major, opening.minor, opening.patch);
    if h > o {
        EngineRelation::RecordedNewer
    } else if h.0 != o.0 {
        EngineRelation::OpeningNewerMajor
    } else if h == o {
        EngineRelation::Same
    } else {
        EngineRelation::OpeningNewerSameMajor
    }
}

/// 試料の種類。
#[derive(Debug, Clone, Copy)]
enum Sample {
    /// `ops` が 1 件以上で、適用し直すと写しと一致する。
    WithOps,
    /// `ops` が 0 件。開けても起動では新しく始める（`history_boot` の規則 2、SAVE-28）。
    NoOps,
    /// 再読み込みの意味の実装前の写しで、適用し直すと写しと一致しない（段 8）。
    Stale,
}

/// 版の関係と試料の種類から、読み込みの期待を引く表。`Ok(None)` は変換なしで開く、`Ok(Some(軸))` は変換して開く、
/// `Err` は開かない判定。起動の期待は、開くなら `WithOps` が `Restored`・`NoOps` が `Fresh`、開かないなら `NotOpened`。
///
/// | 版の関係 | 操作あり | 操作 0 件 | 古い写し |
/// | --- | --- | --- | --- |
/// | 同じ（V-0） | 変換なし | 変換なし | `Refused(replay_mismatch)`（段 8） |
/// | 同じ主版で開く側が新しい（V-v-1） | 変換（engine） | 変換（engine） | `ViewOnly(replay_diverged)`（段 8・VER-4） |
/// | 開く側の主版が新しい（V-v-3） | `ViewOnly(engine_major)` | 同左 | 同左（段 6 が先） |
/// | 履歴が新しい（V-v-2） | `Refused(engine_newer)` | 同左 | 同左（段 6 が先） |
fn expected(
    relation: EngineRelation,
    sample: Sample,
) -> Result<Option<Vec<VersionAxis>>, Verdict<LoadReason>> {
    use EngineRelation::{OpeningNewerMajor, OpeningNewerSameMajor, RecordedNewer, Same};
    match (relation, sample) {
        (RecordedNewer, _) => Err(Verdict::Refused {
            code: LoadReason::EngineNewer,
        }),
        (OpeningNewerMajor, _) => Err(Verdict::ViewOnly {
            code: LoadReason::EngineMajor,
        }),
        (Same, Sample::Stale) => Err(Verdict::Refused {
            code: LoadReason::ReplayMismatch,
        }),
        (OpeningNewerSameMajor, Sample::Stale) => Err(Verdict::ViewOnly {
            code: LoadReason::ReplayDiverged,
        }),
        (Same, Sample::WithOps | Sample::NoOps) => Ok(None),
        (OpeningNewerSameMajor, Sample::WithOps | Sample::NoOps) => {
            Ok(Some(vec![VersionAxis::Engine]))
        }
    }
}

/// `opening` の版で `bytes` を読み込み・起動し、[`expected`] の表どおりかを確かめる。
fn assert_open_and_boot(
    bytes: &[u8],
    ir: &Ir,
    initial: &SessionState,
    (label, opening, relation): (&str, &HistoryVersions, EngineRelation),
    sample: Sample,
) {
    let ctx = format!("{label} ({relation:?}, {sample:?})");
    let caps = OpeningCaps::current();
    let got = open_with(bytes, ir, opening, &caps, initial.clone());
    let boot = boot_session(
        Some(bytes),
        ir.clone(),
        opening,
        &caps,
        initial.clone(),
        "s-1",
    );
    match expected(relation, sample) {
        Ok(axes) => {
            let (state, got_axes) = got.unwrap_or_else(|v| panic!("{ctx}: 開く: {:?}", v.code()));
            assert!(state == snapshot_of(bytes), "{ctx}: 状態が写しと等しい");
            assert_eq!(got_axes, axes, "{ctx}: 違いの軸");
            match (sample, boot) {
                (Sample::NoOps, BootOutcome::Fresh(session)) => {
                    assert_fresh(&session, initial, &ctx);
                }
                (Sample::WithOps, BootOutcome::Restored { session, notes }) => {
                    let boot_axes: Option<Vec<VersionAxis>> =
                        notes.map(|n| n.diffs().iter().map(|d| d.axis).collect());
                    assert_eq!(boot_axes, axes, "{ctx}: 起動の変換の注記の軸");
                    assert_resumed_with_one_reload(&session, bytes, &ctx);
                }
                (_, other) => panic!("{ctx}: 起動の結果が表と違う: {}", boot_kind(&other)),
            }
        }
        Err(want) => {
            match got {
                Err(v) => assert_eq!(v, want, "{ctx}: 読み込みの判定"),
                Ok(_) => panic!("{ctx}: 開かないことを期待した"),
            }
            match boot {
                BootOutcome::NotOpened { session, verdict } => {
                    assert_eq!(verdict, want, "{ctx}: 起動の判定");
                    assert_fresh(&session, initial, &ctx);
                }
                other => panic!("{ctx}: 起動では開かない: {}", boot_kind(&other)),
            }
        }
    }
}

/// 新しく始めた実行環境が初期状態のままで、記録が空であること（`boot_session` の規則 2・4）。
fn assert_fresh(session: &RecordedSession, initial: &SessionState, ctx: &str) {
    assert!(
        session.session().state() == initial,
        "{ctx}: 初期状態のまま（再読み込みしない・開けなかった履歴の状態を使わない）"
    );
    assert!(session.ops().is_empty(), "{ctx}: 記録が空");
}

/// 起動の結果の種類の名前（失敗の文言に状態や履歴の中身を出さないため。SAFE-40）。
fn boot_kind(o: &BootOutcome) -> &'static str {
    match o {
        BootOutcome::Fresh(_) => "Fresh",
        BootOutcome::Restored { .. } => "Restored",
        BootOutcome::NotOpened { .. } => "NotOpened",
    }
}

/// 復元したセッションが `boot_session` の規則 3（SAVE-4）どおりであること。記録の `ops` を順序ごと保ったまま末尾に
/// `Reload` を 1 件足し、状態は写しに再読み込みを 1 回かけたもの（進行を保ち、世代が 1 上がり、ログの末尾に
/// `Reloaded` が 1 件足される）。
fn assert_resumed_with_one_reload(session: &RecordedSession, bytes: &[u8], ctx: &str) {
    let recorded: Value = serde_json::from_slice(bytes).unwrap();
    let recorded_ops: Vec<SessionOp> = serde_json::from_value(recorded["ops"].clone()).unwrap();
    let ops = session.ops();
    assert_eq!(
        ops.len(),
        recorded_ops.len() + 1,
        "{ctx}: 記録の末尾に再読み込みが 1 件足される"
    );
    assert!(
        ops[..recorded_ops.len()] == recorded_ops[..],
        "{ctx}: 記録の ops が順序ごと残る"
    );
    assert!(
        matches!(ops.last(), Some(HistoryOp::Reload)),
        "{ctx}: 末尾の操作が Reload"
    );

    let snap = snapshot_of(bytes);
    let state = session.session().state();
    assert!(
        *state == reload(snap.clone()).0,
        "{ctx}: 状態は写しに再読み込みを 1 回かけたもの"
    );
    assert_eq!(
        state.run.generation.0,
        snap.run.generation.0 + 1,
        "{ctx}: 世代が 1 上がる"
    );
    assert!(
        state.run.current == snap.run.current && state.run.slices == snap.run.slices,
        "{ctx}: 記録した進行（現在の Step・Step の状態）を保つ"
    );
    assert_eq!(
        state.log.len(),
        snap.log.len() + 1,
        "{ctx}: ログは写しに 1 件足したもの"
    );
    assert!(
        state.log[..snap.log.len()] == snap.log[..],
        "{ctx}: 写しのログが順序ごと残る"
    );
    assert!(
        matches!(state.log.last(), Some(Event::Reloaded { .. })),
        "{ctx}: ログの末尾が Reloaded"
    );
}

/// 現行のエンジンの上限で `bytes` を開き、状態か判定を返す。
fn open_with(
    bytes: &[u8],
    ir: &Ir,
    opening: &HistoryVersions,
    caps: &OpeningCaps,
    initial: SessionState,
) -> Result<(SessionState, Option<Vec<VersionAxis>>), Verdict<LoadReason>> {
    load_session(bytes, ir.clone(), opening, caps, initial).map(|l| {
        let axes = l
            .notes
            .map(|n| n.diffs().iter().map(|d| d.axis).collect::<Vec<_>>());
        (l.session.state().clone(), axes)
    })
}

fn snapshot_of(bytes: &[u8]) -> SessionState {
    let v: Value = serde_json::from_slice(bytes).unwrap();
    serde_json::from_value(v["snapshot"].clone()).unwrap()
}

fn expect_view_only(
    r: Result<(SessionState, Option<Vec<VersionAxis>>), Verdict<LoadReason>>,
) -> LoadReason {
    match r {
        Err(Verdict::ViewOnly { code }) => code,
        Err(other) => panic!("表示だけを期待した: {:?}", other.code()),
        Ok(_) => panic!("開かないことを期待した"),
    }
}

#[test]
fn ext9_premise_engine_is_newer_than_frozen_artifacts() {
    // 前提が崩れたら（凍結物の語彙が今の上限に並んだら）、この試験群の意味を見直す。
    let frozen: Value = serde_json::from_slice(&frozen_history()).unwrap();
    let recorded = VocabVersion::parse(frozen["versions"]["vocab"].as_str().unwrap()).unwrap();
    assert!(recorded < VOCAB_MAX, "凍結した履歴の語彙は今の上限より古い");
    for name in V1_GOLDENS {
        let v: Value = serde_json::from_slice(&v1_golden_bytes(name)).unwrap();
        assert_eq!(v["format_version"], 1, "{name}: 版 1");
        assert!(
            v["pack"].get("vocab").is_none(),
            "{name}: 語彙の宣言なし（既定 1.0）"
        );
    }
    assert!(
        SUPPORTED_IR_FORMATS.contains(&1),
        "今のエンジンは版 1 の IR を読む"
    );
}

#[test]
fn ext9_frozen_v1_irs_open_as_sessions() {
    for name in V1_GOLDENS {
        let ir = load_ir(&v1_golden_bytes(name)).unwrap_or_else(|e| panic!("{name}: load_ir {e}"));
        assert_eq!(ir.format_version, 1, "{name}: 版 1 のまま読む");
        for s in &ir.starts {
            assert!(
                ir.nodes.iter().any(|n| n.uid == s.node),
                "{name}: 開始点 {} の node が nodes にある",
                s.id
            );
        }
        let initial = initial_at_start(&ir);
        let session = Session::from_state(ir, initial.clone());
        assert_eq!(
            session.state(),
            &initial,
            "{name}: 開始点から実行環境を作れる"
        );
    }
}

#[test]
fn ext9_frozen_history_opens_with_its_v1_ir() {
    // 開く側を 5 通り（記録と同じ版・修正版 +1・副版 +1・主版 +1・現行版）回し、読み込みと起動の結果を表（`expected`）
    // から引いて確かめる。記録と同じ版では変換なしで開き、起動では `Restored` で再読み込みが 1 件足される。
    let ir = load_ir(&v1_golden_bytes("min-3step-pack")).unwrap();
    let bytes = frozen_history();
    let initial = initial_at_start(&ir);
    for (label, op, rel) in &openings(&ir, &bytes) {
        assert_open_and_boot(&bytes, &ir, &initial, (label, op, *rel), Sample::WithOps);
    }

    // 現行より新しいエンジンで記録した履歴（版の欄だけを書き換える）は、現行の版では断る（V-v-2）。
    let current = Version3::parse(&opening(&ir).engine).unwrap();
    for newer in [
        Version3 {
            patch: current.patch + 1,
            ..current
        },
        Version3 {
            minor: current.minor + 1,
            patch: 0,
            ..current
        },
        Version3 {
            major: current.major + 1,
            minor: 0,
            patch: 0,
        },
    ] {
        let label = format!("history {newer}");
        let op = opening(&ir);
        assert_open_and_boot(
            &with_recorded_engine(&bytes, &newer.to_string()),
            &ir,
            &initial,
            (&label, &op, EngineRelation::RecordedNewer),
            Sample::WithOps,
        );
    }
}

#[test]
fn ext9_frozen_history_against_recompiled_v2_ir_is_view_only() {
    // 今 compile し直した同じ教材は版 2 になる。版 1 の履歴は、D-52 のとおり変換の規則を持たないため表示だけになる。
    // 受け口の追加が原因ではない既知の境界で、続きからの再開は版 2 の履歴を新しく記録する場合に限られる。
    let v2 = load_ir(&v2_golden_bytes("min-3step-pack")).unwrap();
    assert_eq!(v2.format_version, 2, "今の compile の出力は版 2");
    let v1 = load_ir(&v1_golden_bytes("min-3step-pack")).unwrap();
    assert_eq!(v1.pack.id, v2.pack.id, "同じ教材");
    let code = expect_view_only(open_with(
        &frozen_history(),
        &v2,
        &opening(&v2),
        &OpeningCaps::current(),
        initial_at_start(&v2),
    ));
    assert_eq!(code, LoadReason::FormatOlder);
}

#[test]
fn ext9_frozen_history_opens_when_pack_redeclares_newer_vocab() {
    // 教材が新しい語彙の版を宣言し直しても（新しい語は使わない）、旧い履歴は変換して開く。
    let mut v: Value = serde_json::from_slice(&v1_golden_bytes("min-3step-pack")).unwrap();
    v["pack"]["vocab"] = Value::String(VOCAB_MAX.to_string());
    let ir = load_ir(&serde_json::to_vec(&v).unwrap()).unwrap();
    let bytes = frozen_history();
    let (state, axes) = open_with(
        &bytes,
        &ir,
        &opening_with_engine(&ir, recorded_engine(&bytes)),
        &OpeningCaps::current(),
        initial_at_start(&ir),
    )
    .unwrap_or_else(|v| panic!("開く: {:?}", v.code()));
    assert_eq!(state, snapshot_of(&bytes), "状態が写しと等しい");
    let axes = axes.expect("変換して開く（Converted）");
    assert!(
        axes.contains(&VersionAxis::Vocab),
        "違いの軸に vocab を含む"
    );
    assert!(
        !axes.contains(&VersionAxis::IrFormat) && !axes.contains(&VersionAxis::Engine),
        "版 1 のまま・同じエンジン: {axes:?}"
    );
}

#[test]
fn ext9_frozen_history_opens_in_a_next_engine_with_one_more_extension_point() {
    // 次の受け口の追加を、既存の試験用の口で模す（語彙の上限を 1 つ、履歴が記録したエンジンの副版を 1 つ上げる）。
    // 実物の別版ではない。記録から相対で作るため、現行のエンジンの版に依らない。
    let ir = load_ir(&v1_golden_bytes("min-3step-pack")).unwrap();
    let next_vocab = VocabVersion {
        major: VOCAB_MAX.major,
        minor: VOCAB_MAX.minor + 1,
    };
    let bytes = frozen_history();
    let recorded = recorded_engine(&bytes);
    let next = opening_with_engine(
        &ir,
        Version3 {
            minor: recorded.minor + 1,
            patch: 0,
            ..recorded
        },
    );
    let (state, axes) = open_with(
        &bytes,
        &ir,
        &next,
        &OpeningCaps::with_vocab_max(next_vocab),
        initial_at_start(&ir),
    )
    .unwrap_or_else(|v| panic!("開く: {:?}", v.code()));
    assert_eq!(state, snapshot_of(&bytes), "状態が写しと等しい");
    assert_eq!(
        axes,
        Some(vec![VersionAxis::Engine]),
        "違いは engine の軸だけ"
    );
}

/// 契約の試料の教材（min-3step の JSON）と、試料が使う初期状態。
fn contract_ir_and_initial() -> (Ir, SessionState) {
    let ir = load_ir(
        &std::fs::read(testdata(
            "engine-event-consistency/test-data/min-3step.json",
        ))
        .unwrap(),
    )
    .unwrap();
    let v: Value =
        serde_json::from_slice(&std::fs::read(testdata("contract/event-sequence.json")).unwrap())
            .unwrap();
    (ir, serde_json::from_value(v["initial"].clone()).unwrap())
}

fn contract_history(name: &str) -> Vec<u8> {
    std::fs::read(testdata(&format!("contract/history/{name}.json"))).unwrap()
}

#[test]
fn ext9_contract_empty_history_sample_opens_in_current_engine() {
    // `ops` が 0 件の試料。開く側を 5 通り回し、開けるときも起動では新しく始める（`Fresh`）。
    let (ir, initial) = contract_ir_and_initial();
    let bytes = contract_history("empty");
    for (label, op, rel) in &openings(&ir, &bytes) {
        assert_open_and_boot(&bytes, &ir, &initial, (label, op, *rel), Sample::NoOps);
    }
}

#[test]
fn ext9_stale_contract_samples_are_closed_for_a_non_version_reason() {
    // `two-rounds`・`draft-rejected` の写しは、再読み込みの意味を実装する前に作られた（`history_load_session.rs` の注）。
    // 受け口の追加ではなく、適用し直した結果が写しと一致しないこと（段 8）で開かない。記録と同じ版では
    // `replay_mismatch` で、段 8 に届くのは段 6 の版の検査をすべて通った後なので、版の違いが原因でないことも同時に言える。
    // 同じ主版で開く側が新しいと版の違いで説明できる不一致（`replay_diverged`）になり、主版が違えば段 6 で止まる。
    // 限界として固定し、ここで写しを直さない。
    let (ir, initial) = contract_ir_and_initial();
    for name in ["two-rounds", "draft-rejected"] {
        let bytes = contract_history(name);
        for (label, op, rel) in &openings(&ir, &bytes) {
            let label = format!("{name} {label}");
            assert_open_and_boot(&bytes, &ir, &initial, (&label, op, *rel), Sample::Stale);
        }
    }
}

#[test]
fn ext9_history_versions_have_no_per_extension_point_version() {
    // 受け口ごとの版は持たない（D-53）。`versions` の欄は 4 軸と `content_hash`・`refs` だけである。
    let bytes = frozen_history();
    let mut v: Value = serde_json::from_slice(&bytes).unwrap();
    let keys: Vec<&str> = v["versions"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    let mut keys = keys;
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "content",
            "content_hash",
            "engine",
            "ir_format",
            "refs",
            "vocab"
        ],
        "versions の欄の集合"
    );

    // 受け口ごとの版の欄を足した包みは、開かずに断られる。理由は欄の値を含まない固定のコードだけ。
    v["versions"]["ep_sentinel_zz"] = Value::String("1.0".to_owned());
    let ir = load_ir(&v1_golden_bytes("min-3step-pack")).unwrap();
    let verdict = load_session(
        &serde_json::to_vec(&v).unwrap(),
        ir.clone(),
        &opening(&ir),
        &OpeningCaps::current(),
        initial_at_start(&ir),
    )
    .map(|_| ())
    .expect_err("受け口ごとの版の欄は開かない");
    assert_eq!(
        verdict,
        Verdict::Refused {
            code: LoadReason::Malformed
        }
    );
    assert!(
        !format!("{verdict:?}").contains("sentinel"),
        "理由に欄の名前の値を含めない"
    );
}
