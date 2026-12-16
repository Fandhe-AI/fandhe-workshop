//! 案内レベルの切り替えが入力の列に残り、書き出し・読み込みの後も同じ水準で続くことの試験（TASK-308 1/2、GUIDE-16・D-158）。
//!
//! 判定の範囲: 記録の経路で `Control::SetGuidance` を挟んだ列を、包み → 書き出し → 読み込みの段 1〜8 に通し、
//! 開いた状態の水準が切り替えた値であること・その後の再読み込みと操作でも水準が変わらないこと・書き出したバイト列に
//! `set_guidance` が入ることを確かめる。D-158 の理由 (1)（列に残さないと照合が食い違う）は、写しを保ったまま列から
//! 切り替えを抜くと `replay_mismatch` で開かないことで固定する。
//! 限界: 教材は試験データの 1 本だけで、水準は A→B→C の順に限る。水準ごとの表示の違いは `set_guidance.rs` が持つ。
//! 範囲外: web の復元とブラウザでの再読み込み（TASK-308 2/2）、画面の切り替えの部品（SHELL-37・D-135）、
//! 再読み込みの後の拒否行の再充填の水準（PACK-50）。記録・再読み込み・適用し直しだけの経路は `set_guidance.rs` の
//! `level_survives_reload_and_replay` が持つ。試験では `unwrap` を使ってよい。

mod common;

use common::contract_sample::{load, testdata_dir};
use common::record_path::RecordPath;
use fandhe_workshop_contract::content_hash::content_hash;
use fandhe_workshop_contract::guidance::GuidanceLevel::{self, B, C};
use fandhe_workshop_contract::history::HistoryOp;
use fandhe_workshop_contract::ir::Ir;
use fandhe_workshop_contract::load_reason::LoadReason;
use fandhe_workshop_core::history_envelope::build_envelope;
use fandhe_workshop_core::history_export::export_bytes;
use fandhe_workshop_core::history_load::load_history;
use fandhe_workshop_core::history_open::{Opened, OpeningCaps};
use fandhe_workshop_core::input::{Control, Input, Op};
use fandhe_workshop_core::load_ir;
use fandhe_workshop_core::ops_record::SessionOp;
use fandhe_workshop_core::session::SessionState;
use fandhe_workshop_core::version_record::record_versions;

fn ir() -> Ir {
    load_ir(&std::fs::read(testdata_dir().join(load().ir)).unwrap()).unwrap()
}

fn set(l: GuidanceLevel) -> Op {
    Op::Control(Control::SetGuidance(l))
}

fn note() -> Op {
    Op::Input(Input::Command("/make-note first-note".into()))
}

fn is_set_guidance(op: &SessionOp) -> bool {
    matches!(op, HistoryOp::Engine(Op::Control(Control::SetGuidance(_))))
}

/// 包みを作って書き出したバイト列。
fn export(ir: &Ir, ops: Vec<SessionOp>, state: SessionState) -> Vec<u8> {
    let env = build_envelope(ir, "s-1", ops, state).unwrap();
    export_bytes(&env).unwrap()
}

/// 読み込みの段 1〜8 を通した結果。
fn open(ir: &Ir, bytes: &[u8]) -> Opened {
    let opening = record_versions(ir, &content_hash(ir).unwrap()).unwrap();
    load_history(bytes, ir, &opening, &OpeningCaps::current(), load().initial).0
}

/// 先頭で B、受け付けの後で C に切り替えた記録の経路。
fn switched_path(ir: &Ir) -> RecordPath<'_> {
    let mut path = RecordPath::new(ir, &load().initial);
    path.op(set(B));
    path.op(note());
    path.op(set(C));
    assert_eq!(path.state.run.guidance_level, C);
    path
}

#[test]
fn guide16_set_guidance_survives_export_and_load() {
    let ir = ir();
    let RecordPath { state, rec, .. } = switched_path(&ir);
    assert_eq!(rec.ops().iter().filter(|o| is_set_guidance(o)).count(), 2);
    let bytes = export(&ir, rec.ops().to_vec(), state.clone());
    assert!(String::from_utf8_lossy(&bytes).contains("\"set_guidance\""));

    let Opened::Open { state: restored } = open(&ir, &bytes) else {
        panic!("history must open");
    };
    assert_eq!(restored, state);
    assert_eq!(restored.run.guidance_level, C);

    // 開いた後の再読み込みと次の操作でも水準は続き、もう一度書き出して読み込んでも同じ。
    let mut path = RecordPath::resume(&ir, restored, rec.into_ops());
    path.reload();
    assert_eq!(path.state.run.guidance_level, C);
    path.op(Op::Input(Input::Command("/unknown".into())));
    assert_eq!(path.state.run.guidance_level, C);
    let RecordPath { state, rec, .. } = path;
    let Opened::Open { state: again } = open(&ir, &export(&ir, rec.into_ops(), state.clone()))
    else {
        panic!("history must open after reload");
    };
    assert_eq!(again, state);
    assert_eq!(again.run.guidance_level, C);
}

#[test]
fn guide16_history_without_set_guidance_does_not_open() {
    let ir = ir();
    let RecordPath { state, rec, .. } = switched_path(&ir);
    let ops: Vec<SessionOp> = rec
        .into_ops()
        .into_iter()
        .filter(|o| !is_set_guidance(o))
        .collect();
    let opened = open(&ir, &export(&ir, ops, state));
    assert!(
        matches!(
            opened,
            Opened::Refused {
                code: LoadReason::ReplayMismatch
            }
        ),
        "dropping the switch must break the replay check: {:?}",
        opened.verdict()
    );
}
