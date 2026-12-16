//! 案内レベルの切り替えが、保存の値からの起動（再読み込み）の後も続くことの試験。host の層（TASK-308 2/2、GUIDE-16・D-158）。
//!
//! 判定の範囲: 入力の列に `Control::SetGuidance` を含む履歴でホストを起動すると水準が切り替えた値で、続けて入力した後の
//! `history_to_save`（離れる直前に書く値と同じ）→ 別のホストの `boot` を 2 回重ねても水準が変わらず、切り替えが列に残る。
//! 限界: 画面に切り替えの部品は無い（D-135）ので、切り替えは core で組んだ履歴から入れる。水準による表示の違いは
//! `step_body_host.rs` が持ち、ここでは状態の水準だけを見る。画面の再読み込みは `tools/browser/guidance-reload.test.mjs`。
//! 試験では `unwrap` を使ってよい。

use std::path::PathBuf;

use fandhe_frontend_interactive::Component;
use fandhe_workshop_contract::guidance::GuidanceLevel::{self, B, C};
use fandhe_workshop_contract::ir::Ir;
use fandhe_workshop_core::history_envelope::build_envelope;
use fandhe_workshop_core::history_export::export_bytes;
use fandhe_workshop_core::input::{Control, Op};
use fandhe_workshop_core::ops_record::{apply_recorded, OpsRecorder};
use fandhe_workshop_core::{load_ir, Session, SessionState};
use fandhe_workshop_web::engine_parts::standard_registry;
use fandhe_workshop_web::host::{BootKind, EngineHost};

fn testdata() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata")
}

fn ir() -> Ir {
    load_ir(
        &std::fs::read(testdata().join("engine-event-consistency/test-data/min-3step.json"))
            .unwrap(),
    )
    .unwrap()
}

fn initial() -> SessionState {
    let v: serde_json::Value = serde_json::from_slice(
        &std::fs::read(testdata().join("contract/event-sequence.json")).unwrap(),
    )
    .unwrap();
    serde_json::from_value(v["initial"].clone()).unwrap()
}

fn host() -> EngineHost {
    EngineHost::with_session(Session::from_state(ir(), initial()), standard_registry()).unwrap()
}

fn set(l: GuidanceLevel) -> Op {
    Op::Control(Control::SetGuidance(l))
}

fn level(h: &EngineHost) -> GuidanceLevel {
    h.model().session().unwrap().state().run.guidance_level
}

/// 保存の値で新しいホストを起動する（画面の再読み込みに当たる）。
fn reloaded(h: &EngineHost) -> (EngineHost, String) {
    let saved = h.history_to_save().expect("保存する値がある");
    let mut h2 = host();
    assert_eq!(h2.boot(Some(saved.as_bytes())), BootKind::Restored);
    (h2, saved)
}

#[test]
fn guide16_level_survives_reload_in_host() {
    let ir = ir();
    let mut rec = OpsRecorder::new();
    let (s, _) = apply_recorded(&ir, initial(), &mut rec, set(B));
    let (s, _) = apply_recorded(&ir, s, &mut rec, set(C));
    let env = build_envelope(&ir, "s-1", rec.into_ops(), s).unwrap();
    let bytes = export_bytes(&env).unwrap();

    let mut h = host();
    assert_eq!(h.boot(Some(&bytes)), BootKind::Restored);
    assert_eq!(level(&h), C);

    // 再読み込みの後に入力しても水準は C のまま。もう一度再読み込みしても同じで、切り替えは列に残る。
    let (mut h, _) = reloaded(&h);
    assert_eq!(level(&h), C);
    let n = h.model().session().unwrap().state().log.len();
    h.update(EngineHost::decode_action("draft", "/unknown").unwrap());
    h.update(EngineHost::decode_action("submit", "").unwrap());
    assert!(
        h.model().session().unwrap().state().log.len() > n,
        "送信が届いた"
    );
    assert_eq!(level(&h), C);
    let (h, saved) = reloaded(&h);
    assert_eq!(level(&h), C);
    assert_eq!(saved.matches("\"set_guidance\"").count(), 2);
}
