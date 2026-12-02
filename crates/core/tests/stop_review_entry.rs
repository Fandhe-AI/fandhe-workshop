//! 入り直した Step を止めたときの復習の試験（#2253、仕様 EVT-9・EVT-13）。
//!
//! `apply()` が実際に出すログで、一度達成した Step に `GoTo` で入り直し、受付の後の処理中に止めると、復習が
//! 入り直した直後（入口の時点）の復習に戻ることを確かめる。入口より前の変化と達成は残る。core の停止が世界状態を
//! 入口の写しへ戻すのと揃う。手で組んだイベント列の試験は `projection_derive.rs` の `evt13_stop_*`。
//!
//! 範囲外: 受付を持たない `wait` の Step（試験用の教材に無いため、`projection_derive.rs` の手組みの列で確かめる）。

mod common;

use common::contract_sample::{load, testdata_dir};
use common::tick::next_tick;
use fandhe_workshop_contract::ir::Ir;
use fandhe_workshop_core::addr::StepUid;
use fandhe_workshop_core::input::{Control, Input, Op};
use fandhe_workshop_core::projection::{Projection, ReviewItem};
use fandhe_workshop_core::session::SessionState;
use fandhe_workshop_core::{apply, load_ir};

fn ir() -> Ir {
    let s = load();
    let bytes = std::fs::read(testdata_dir().join(&s.ir)).expect("read ir");
    load_ir(&bytes).expect("load ir")
}

fn first_note() -> Op {
    Op::Input(Input::Command("/make-note first-note".into()))
}

fn tick(ir: &Ir, state: SessionState) -> SessionState {
    match next_tick(&state) {
        Some(addr) => apply(ir, state, Op::Tick(addr)).0,
        None => state,
    }
}

fn review_of(state: &SessionState) -> Vec<ReviewItem> {
    Projection::from_events(&state.log).review().to_vec()
}

#[test]
fn evt13_stop_in_reentered_step_keeps_review_before_entry() {
    let ir = ir();
    let st1 = StepUid("main/st-1".into());
    // st-1 を受け付け、処理を終えて確認し、達成させる。
    let mut state = apply(&ir, load().initial, first_note()).0;
    while state.run.busy.is_some() {
        state = tick(&ir, state);
    }
    let point = Op::Input(Input::Ui {
        view: "v-files".into(),
        path: "notes/draft".into(),
    });
    state = apply(&ir, state, point).0;
    // st-1 へ入り直す。入口の時点の復習は、前の回の変化と達成を持つ。
    let reentered = apply(&ir, state, Op::Control(Control::GoTo(st1.clone()))).0;
    assert_eq!(reentered.run.current.as_ref(), Some(&st1));
    let at_entry = review_of(&reentered);
    let item = at_entry.iter().find(|r| r.step == st1).expect("st-1 item");
    assert!(item.achieved && !item.changes.is_empty(), "{item:?}");
    // 入り直した Step で受け付け、処理中に止める。
    let busy = tick(&ir, apply(&ir, reentered, first_note()).0);
    assert!(busy.run.busy.is_some(), "scene must be busy before stop");
    let stopped = apply(&ir, busy, Op::Control(Control::Stop)).0;
    assert_eq!(stopped.run.current.as_ref(), Some(&st1));
    assert_eq!(review_of(&stopped), at_entry);
}
