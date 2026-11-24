//! 同じ世代で同じ Step の処理を始め直したときの、前の回の進行の試験（#2217、EVT-8）。
//!
//! 入力の操作は世代を変えない（`GenerationRule::Keep`）ため、世代・Step・番号の 3 要素では前の回と新しい回の宛先が
//! 同じになる。処理の回（`started`）を足した 4 要素の照合で、前の回の進行が `Stale` になり、ログに `Ignored` を 1 件足す以外は状態全体を変えないことを確かめる。
//! 3 Step の教材（`min-3step.json`）の st-2 の次を st-1 に戻し、st-1（進行 5 つ）に同じ世代で入り直す。変異 `EVT8-3` がこの試験で検出される。
//! 呼び出し元は CI の `make test` のみである。

mod common;

use common::contract_sample::{load, testdata_dir};
use common::tick::next_tick;
use fandhe_workshop_contract::ir::Ir;
use fandhe_workshop_core::event::{Event, IgnoreReason};
use fandhe_workshop_core::input::{Input, Op};
use fandhe_workshop_core::{load_ir, Session};

/// st-2 の次を st-1 に戻した 3 Step の教材。通常の遷移は世代を変えないため、同じ世代で st-1 に入り直せる。
fn ir() -> Ir {
    let p = testdata_dir().join("engine-event-consistency/test-data/min-3step.json");
    let mut v: serde_json::Value =
        serde_json::from_slice(&std::fs::read(p).expect("read min-3step")).expect("json");
    v["nodes"][1]["step"]["next"] = serde_json::json!([{"to": "main/st-1", "when": null}]);
    load_ir(&serde_json::to_vec(&v).expect("bytes")).expect("load ir")
}

fn first_note() -> Op {
    Op::Input(Input::Command("/make-note first-note".into()))
}

/// 処理中が解けるまで、次の宛先の進行を送る。st-1 の進行は 5 つなので 5 回を上限にし、各回で進んだことと、
/// 最後に処理中が解けたことを確かめる（正しい宛先まで `Stale` になる回帰で無限に送り続けない）。
fn finish(s: &mut Session) {
    for _ in 0..5 {
        let Some(addr) = next_tick(s.state()) else {
            return;
        };
        let done = s.state().run.busy.as_ref().map(|b| b.done);
        s.apply(Op::Tick(addr));
        assert_ne!(
            s.state().run.busy.as_ref().map(|b| b.done),
            done,
            "進行が受け付けられる"
        );
    }
    assert!(s.state().run.busy.is_none(), "5 回で処理中が解ける");
}

#[test]
fn tick_of_previous_run_in_same_generation_is_stale() {
    let mut s = Session::from_state(ir(), load().initial);
    s.apply(first_note());
    let old = next_tick(s.state()).expect("busy after first input");
    finish(&mut s);
    // st-1 を確認して st-2 へ、選んで st-1 へ戻る（どちらも世代を変えない）。
    s.apply(Op::Input(Input::Ui {
        view: "v-files".into(),
        path: "notes/draft".into(),
    }));
    s.apply(Op::Input(Input::Choice("opt-memo".into())));

    // 同じ世代のまま、同じ Step で処理を始め直す。
    s.apply(first_note());
    let busy = s
        .state()
        .run
        .busy
        .clone()
        .expect("busy again in the same step");
    assert_eq!(
        s.state().run.generation,
        old.generation,
        "input keeps generation"
    );
    assert_eq!(s.state().run.current.as_ref(), Some(&old.step));
    // 3 要素では前の回の宛先が新しい回の次の進行と一致する（#2217 の場面）。
    assert_eq!(busy.done, old.index);
    assert_ne!(busy.started, old.started, "each run has its own started");

    let mut expected = s.state().clone();
    let events = s.apply(Op::Tick(old)).to_vec();
    assert!(
        matches!(
            events.as_slice(),
            [Event::Ignored {
                reason: IgnoreReason::Stale,
                ..
            }]
        ),
        "the old run's tick is stale: {events:?}"
    );
    // EVT-8: 古い進行はログに `Ignored` を 1 件足すだけで、ほかの状態（実行・下書き・チェックポイントなど）を変えない。
    expected.log.extend(events);
    assert_eq!(s.state(), &expected, "only the Ignored is logged");

    // 新しい回の宛先は進む。
    let new = next_tick(s.state()).expect("still busy");
    let events = s.apply(Op::Tick(new)).to_vec();
    assert!(events.iter().any(|e| matches!(e, Event::Progress { .. })));
}
