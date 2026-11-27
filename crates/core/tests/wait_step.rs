//! `wait` の Step の試験（EP-1・EVT-20。#2205、#985 の前提）。
//!
//! `min-3step` の st-2 を `input: { kind: wait }` と 2 段の `processing`・`confirm: none` にした IR で確かめる。
//! - 入ると受講者の入力なしに処理中になり（`Entered` のまま）、進行を 2 つ適用すると `Accepted` が出て受付になり、
//!   `confirm: none` なので続けて達成になって st-3 へ移る
//! - 処理中に停止すると、世代が +1 され、Step は `entered`、処理中は最初の進行から始め直し、進行の効果は入った時点の値に戻る。
//!   続けて進行を 2 つ適用すると受付・達成になる（EVT-20 の今の動き。#981 の決定）
//! - `wait` でない Step は、入った時点では処理中にならない（従来どおり）
//!
//! 試験では `unwrap`・`expect` を使ってよい。

mod common;

use std::path::PathBuf;

use common::tick::next_tick;
use fandhe_workshop_contract::ir::Ir;
use fandhe_workshop_core::addr::StepUid;
use fandhe_workshop_core::event::Event;
use fandhe_workshop_core::input::{Control, Input, Op};
use fandhe_workshop_core::step_status::StepStatus;
use fandhe_workshop_core::{load_ir, Session};
use serde_json::json;

fn base_ir() -> Ir {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/engine-event-consistency/test-data/min-3step.json");
    load_ir(&std::fs::read(p).expect("read testdata")).expect("load ir")
}

/// st-2 を 2 段の `wait`・`confirm: none` にした IR。
fn wait_ir() -> Ir {
    let mut ir = base_ir();
    for n in &mut ir.nodes {
        if n.uid == "main/st-2" {
            n.step.input = Some(json!({ "kind": "wait" }));
            n.step.rules = vec![];
            n.step.confirm = Some(json!({ "kind": "none", "reason": "待つだけの場面" }));
            n.step.processing = vec![
                json!({ "name": "w1-run", "effects": [{ "put": { "path": "checks/w", "attrs": { "state": "running" } } }] }),
                json!({ "name": "w2-done", "effects": [{ "set_attr": { "path": "checks/w", "attr": "state", "value": "done" } }] }),
            ];
        }
    }
    ir
}

fn uid(s: &str) -> StepUid {
    StepUid(s.to_string())
}

/// st-1 を受付・確認で達成にして、st-2 に入ったセッション。
fn at_wait(ir: Ir) -> Session {
    let mut s = Session::new(ir);
    s.apply(Op::Control(Control::Begin("s-1".into())));
    s.apply(Op::Input(Input::Command("/make-note first-note".into())));
    while let Some(addr) = next_tick(s.state()) {
        s.apply(Op::Tick(addr));
    }
    s.apply(Op::Input(Input::Ui {
        view: "v-files".into(),
        path: "notes/draft".into(),
    }));
    assert_eq!(
        s.state().run.current,
        Some(uid("main/st-2")),
        "st-2 に入った"
    );
    s
}

/// 処理中の（次の進行の番号, 総数）。処理の回（`started`）は入った操作で決まるので、ここでは比べない。
fn progress(s: &Session) -> Option<(u32, u32)> {
    s.state().run.busy.as_ref().map(|b| (b.done, b.total))
}

/// 処理中の `wait` の Step で受付と判定された入力の固定文（`accept` の `BusyEntered`）。
const WAIT_BUSY: &str = "the step accepts when processing finishes; input ignored";
/// 処理中でない `wait` の Step（遷移の上限で戻った・宣言が壊れている）で受付と判定された入力の固定文（#2251）。
const WAIT_IDLE: &str = "the wait step is not processing; input ignored";

fn warning_messages(events: &[Event]) -> Vec<&str> {
    events
        .iter()
        .filter_map(|e| match e {
            Event::Warning { message, .. } => Some(message.as_str()),
            _ => None,
        })
        .collect()
}

fn tick(s: &mut Session) -> Vec<Event> {
    let addr = next_tick(s.state()).expect("処理中");
    s.apply(Op::Tick(addr)).to_vec()
}

#[test]
fn ep1_wait_step_starts_processing_on_entry_and_accepts_after_the_last_tick() {
    let mut s = at_wait(wait_ir());
    // st-2 宛ての受付の数（着地した操作を含むログの全体）。
    let accepted = |s: &Session| {
        s.log()
            .iter()
            .filter(|e| matches!(e, Event::Accepted { at } if at.step == uid("main/st-2")))
            .count()
    };
    assert_eq!(accepted(&s), 0, "着地では受付にならない");
    assert_eq!(progress(&s), Some((0, 2)), "入った時点で処理中");
    assert_eq!(s.step_status(&uid("main/st-2")), StepStatus::Entered);
    let first = tick(&mut s);
    assert!(
        !first.iter().any(|e| matches!(e, Event::Accepted { .. })),
        "途中の進行では受付にならない"
    );
    assert_eq!(s.step_status(&uid("main/st-2")), StepStatus::Entered);
    assert_eq!(accepted(&s), 0, "途中の進行でも受付にならない");
    let last = tick(&mut s);
    assert_eq!(accepted(&s), 1, "最後の進行で初めて、1 回だけ受付になる");
    // 最後の進行の後に、受付と達成がちょうど 1 件ずつこの順に出る（受付は世代と Step の組につき 1 回。EVT-7）。
    let progress = last
        .iter()
        .rposition(|e| matches!(e, Event::Progress { .. }))
        .expect("最後の進行");
    let kinds: Vec<&str> = last[progress + 1..]
        .iter()
        .filter_map(|e| match e {
            Event::Accepted { .. } => Some("accepted"),
            Event::Achieved { .. } => Some("achieved"),
            _ => None,
        })
        .collect();
    assert_eq!(kinds, ["accepted", "achieved"], "{last:?}");
    let count = |f: fn(&Event) -> bool| last.iter().filter(|e| f(e)).count();
    assert_eq!(
        count(|e| matches!(e, Event::Accepted { .. })),
        1,
        "{last:?}"
    );
    assert_eq!(
        count(|e| matches!(e, Event::Achieved { .. })),
        1,
        "{last:?}"
    );
    assert_eq!(s.step_status(&uid("main/st-2")), StepStatus::Achieved);
    assert_eq!(s.state().run.busy, None);
    assert_eq!(
        s.state().run.current,
        Some(uid("main/st-3")),
        "confirm: none なので次へ移る"
    );
    assert_eq!(s.state().run.world["checks/w"].attrs["state"], "done");
}

#[test]
fn evt20_stop_during_wait_restarts_processing_from_the_entry() {
    let mut s = at_wait(wait_ir());
    let generation = s.state().run.generation;
    tick(&mut s);
    assert!(
        s.state().run.world.contains_key("checks/w"),
        "1 段目の効果が出ている"
    );
    let ev = s.apply(Op::Control(Control::Stop)).to_vec();
    assert!(
        ev.iter().any(|e| matches!(e, Event::Stopped { .. })),
        "{ev:?}"
    );
    let run = &s.state().run;
    assert_eq!(run.generation.0, generation.0 + 1, "世代 +1");
    assert_eq!(run.current, Some(uid("main/st-2")));
    assert_eq!(s.step_status(&uid("main/st-2")), StepStatus::Entered);
    assert_eq!(
        run.busy.as_ref().map(|b| (b.done, b.total)),
        Some((0, 2)),
        "最初の進行から始め直す"
    );
    assert!(
        !run.world.contains_key("checks/w"),
        "進行の効果は入った時点の値に戻る"
    );
    tick(&mut s);
    tick(&mut s);
    assert_eq!(
        s.step_status(&uid("main/st-2")),
        StepStatus::Achieved,
        "最初から 2 回の進行で受付・達成"
    );
    assert_eq!(s.state().run.current, Some(uid("main/st-3")));
}

#[test]
fn ep1_other_steps_are_not_busy_on_entry() {
    let s = at_wait(base_ir());
    assert_eq!(
        s.state().run.busy,
        None,
        "choice の st-2 は入った時点で処理中でない"
    );
}

#[test]
fn evt20_a_second_stop_on_the_same_wait_step_rewinds_again() {
    let mut s = at_wait(wait_ir());
    tick(&mut s);
    s.apply(Op::Control(Control::Stop));
    let generation = s.state().run.generation;
    tick(&mut s);
    assert!(s.state().run.world.contains_key("checks/w"));
    let ev = s.apply(Op::Control(Control::Stop)).to_vec();
    assert!(
        ev.iter().any(|e| matches!(e, Event::Stopped { .. })),
        "2 回目の停止も効く: {ev:?}"
    );
    assert_eq!(s.state().run.generation.0, generation.0 + 1);
    assert_eq!(progress(&s), Some((0, 2)));
    assert!(!s.state().run.world.contains_key("checks/w"));
}

#[test]
fn evt20_stop_works_after_restoring_a_save_made_during_the_wait() {
    // 処理中に保存し、最後の進行で受付になった後にその保存へ復帰する。復帰で消えた受付は停止を妨げない。
    // 受付の後に止まるよう、確認は承認にする（confirm: none だと達成して次の Step へ移る）。
    let mut ir = wait_ir();
    for n in &mut ir.nodes {
        if n.uid == "main/st-2" {
            n.step.confirm = Some(json!({ "kind": "approve" }));
        }
    }
    let mut s = at_wait(ir);
    tick(&mut s);
    let saved = s.apply(Op::Control(Control::Save)).to_vec();
    let id = saved
        .iter()
        .find_map(|e| match e {
            Event::CheckpointSaved { id, .. } => Some(*id),
            _ => None,
        })
        .expect("保存した");
    tick(&mut s);
    assert_eq!(s.step_status(&uid("main/st-2")), StepStatus::Accepted);
    s.apply(Op::Control(Control::Restore(id)));
    assert_eq!(progress(&s), Some((1, 2)));
    assert_eq!(s.step_status(&uid("main/st-2")), StepStatus::Entered);
    assert_eq!(
        s.state().run.world["checks/w"].attrs["state"],
        "running",
        "復帰で保存の時点の値に戻る"
    );
    let ev = s.apply(Op::Control(Control::Stop)).to_vec();
    assert!(
        ev.iter().any(|e| matches!(e, Event::Stopped { .. })),
        "{ev:?}"
    );
    assert_eq!(progress(&s), Some((0, 2)));
    // 停止は保存の位置でなく入った時点（`checks/w` なし）へ戻す。
    assert!(
        !s.state().run.world.contains_key("checks/w"),
        "{:?}",
        s.state().run.world
    );
}

#[test]
fn evt20_stop_keeps_the_effects_of_the_operation_that_entered_the_wait_step() {
    // 開始点の効果は、wait の Step に入った操作（Begin）の効果で、入口より前のもの。停止で戻さない。
    let mut ir = wait_ir();
    ir.starts.push(fandhe_workshop_contract::ir::Start {
        id: "s-w".into(),
        node: "main/st-2".into(),
        effects: vec![json!({ "put": { "path": "start/x", "attrs": { "from": "start" } } })],
        guidance: None,
        requires: None,
        unmet: None,
    });
    let mut s = Session::new(ir);
    s.apply(Op::Control(Control::Begin("s-w".into())));
    assert_eq!(progress(&s), Some((0, 2)), "開始点から wait の Step に入る");
    assert!(s.state().run.world.contains_key("start/x"));
    tick(&mut s);
    let ev = s.apply(Op::Control(Control::Stop)).to_vec();
    assert!(
        ev.iter().any(|e| matches!(e, Event::Stopped { .. })),
        "{ev:?}"
    );
    assert!(
        s.state().run.world.contains_key("start/x"),
        "入った操作の効果は残る"
    );
    assert!(
        !s.state().run.world.contains_key("checks/w"),
        "入った後の進行の効果は戻る"
    );
}

#[test]
fn evt20_stop_works_after_opening_a_hint_during_the_wait() {
    // 処理中にヒントを開いても処理は続き、停止は入口へ戻す。
    let mut s = at_wait(wait_ir());
    tick(&mut s);
    let opened = s.apply(Op::Control(Control::OpenHint)).to_vec();
    assert!(
        opened.iter().any(|e| matches!(e, Event::HintOpened { .. })),
        "st-2 のヒント h-2-1 が開く: {opened:?}"
    );
    assert_eq!(progress(&s), Some((1, 2)), "ヒントで処理は止まらない");
    let ev = s.apply(Op::Control(Control::Stop)).to_vec();
    assert!(
        ev.iter().any(|e| matches!(e, Event::Stopped { .. })),
        "{ev:?}"
    );
    assert_eq!(progress(&s), Some((0, 2)));
}

#[test]
fn ep1_a_cancel_input_during_the_wait_does_not_accept_early() {
    // 受付を返す `on.cancel` の規則があっても、処理中の `wait` の Step は取り消しの入力で受付にならない（受付は最後の進行。
    // EP-1）。固定文の `Warning` だけで状態を変えず、残りの進行で通常どおり受付・達成になる。停止も効いたまま。
    let mut ir = wait_ir();
    for n in &mut ir.nodes {
        if n.uid == "main/st-2" {
            n.step.rules = vec![
                json!({ "id": "r-cancel", "on": { "cancel": true }, "outcome": { "kind": "accept" } }),
            ];
        }
    }
    let mut s = at_wait(ir);
    tick(&mut s);
    let run = s.state().run.clone();
    let events = s.apply(Op::Input(Input::Cancel)).to_vec();
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Event::Accepted { .. } | Event::Judged { .. })),
        "{events:?}"
    );
    assert_eq!(warning_messages(&events), vec![WAIT_BUSY], "{events:?}");
    assert_eq!(s.state().run, run, "状態を変えない");
    let last = tick(&mut s);
    assert!(
        last.iter().any(|e| matches!(e, Event::Accepted { .. })),
        "{last:?}"
    );
    assert_eq!(s.state().run.current, Some(uid("main/st-3")));
}

#[test]
fn ep1_an_input_to_a_wait_step_that_is_not_busy_does_not_accept() {
    // 遷移の上限で止まると、`wait` の Step は `Entered` に戻り処理中でなくなる。その状態でも、受付を返す `on.cancel` の
    // 規則に当たる取り消しの入力で受付にならない（受付は最後の進行だけ。EP-1）。状態を変えない。
    let mut ir = wait_ir();
    for n in &mut ir.nodes {
        if n.uid == "main/st-2" {
            n.step.rules = vec![
                json!({ "id": "r-cancel", "on": { "cancel": true }, "outcome": { "kind": "accept" } }),
            ];
        }
    }
    let mut state = at_wait(ir.clone()).state().clone();
    state.run.busy = None;
    let mut s = Session::from_state(ir, state);
    assert_eq!(s.step_status(&uid("main/st-2")), StepStatus::Entered);
    let run = s.state().run.clone();
    let events = s.apply(Op::Input(Input::Cancel)).to_vec();
    assert!(
        !events.iter().any(|e| matches!(e, Event::Accepted { .. })),
        "{events:?}"
    );
    assert_eq!(s.state().run, run, "状態を変えない");
    // 処理中でないので「処理が完了したら受け付ける」とは言わない（次の進行は予約されない。#2251）。
    assert_eq!(warning_messages(&events), vec![WAIT_IDLE], "{events:?}");
}

#[test]
fn ep1_the_entered_at_test_entry_also_starts_processing_on_a_wait_step() {
    // 試験用の入口 `Session::entered_at` も着地と同じく、`wait` の Step なら最初の進行から処理中にし、入口の写しも
    // 同じ値にする（停止で最初の進行から始め直す）。対照: `wait` でない Step では処理中にしない。
    let mut s = Session::entered_at(wait_ir(), "main/st-2");
    assert_eq!(progress(&s), Some((0, 2)));
    tick(&mut s);
    assert_eq!(progress(&s), Some((1, 2)));
    s.apply(Op::Control(Control::Stop));
    assert_eq!(progress(&s), Some((0, 2)), "停止で最初の進行から始め直す");
    let last = {
        tick(&mut s);
        tick(&mut s)
    };
    assert!(
        last.iter().any(|e| matches!(e, Event::Achieved { .. })),
        "{last:?}"
    );
    assert_eq!(
        Session::entered_at(wait_ir(), "main/st-1").state().run.busy,
        None
    );
}

#[test]
fn evt8_reentering_the_same_wait_step_in_the_same_generation_ignores_the_previous_run() {
    // st-2（`wait`・`confirm: none`）→ st-3（承認を待つ）→ st-2 へ戻る輪。受講者の承認を挟むので巡回の検査は通り、
    // 遷移も入力も世代を変えないため、同じ世代のまま st-2 に入り直す。着地ごとに処理の回（`started`）が違い、
    // 前の回の最初の進行は `Stale` の `Ignored` 1 件だけで状態を変えない（EVT-8・#2217）。
    let mut ir = wait_ir();
    for n in &mut ir.nodes {
        if n.uid == "main/st-3" {
            n.step.is_final = false;
            n.step.next = vec![fandhe_workshop_contract::ir::Transition {
                to: "main/st-2".into(),
                when: None,
            }];
        }
    }
    let mut s = at_wait(ir);
    let old = next_tick(s.state()).expect("入った時点で処理中");
    while next_tick(s.state()).is_some() {
        tick(&mut s);
    }
    assert_eq!(s.state().run.current, Some(uid("main/st-3")));
    s.apply(Op::Input(Input::Approval {
        decision: fandhe_workshop_core::input::Decision::Approve,
        target: None,
    }));
    s.apply(Op::Input(Input::Approval {
        decision: fandhe_workshop_core::input::Decision::Approve,
        target: None,
    }));
    assert_eq!(
        s.state().run.current,
        Some(uid("main/st-2")),
        "承認で st-2 へ戻る"
    );
    let new = next_tick(s.state()).expect("入り直した時点で処理中");
    assert_eq!(new.generation, old.generation, "同じ世代のまま");
    assert_eq!((new.step.clone(), new.index), (old.step.clone(), old.index));
    assert_ne!(new.started, old.started, "入った操作ごとに処理の回が違う");

    let mut expected = s.state().clone();
    let events = s.apply(Op::Tick(old)).to_vec();
    assert!(
        matches!(
            events.as_slice(),
            [Event::Ignored {
                reason: fandhe_workshop_core::event::IgnoreReason::Stale,
                ..
            }]
        ),
        "前の回の進行は当たらない: {events:?}"
    );
    expected.log.extend(events);
    assert_eq!(s.state(), &expected, "Ignored を足すだけ");
    // 今の回の宛先は進み、最後の進行で受付・達成になる。
    tick(&mut s);
    let last = tick(&mut s);
    assert!(
        last.iter().any(|e| matches!(e, Event::Accepted { .. })),
        "{last:?}"
    );
    assert_eq!(s.state().run.current, Some(uid("main/st-3")));
    // 受付は Step に入ってから出るまで（入り直しの間）に 1 回。ログ全体では st-2 の `Entered` と `Accepted` が
    // 2 回ずつ交互に並ぶ。入り直すと前の受付が失効するのは通常の Step と同じ（`op_sequence_properties.rs` の P-3）。
    let st2 = uid("main/st-2");
    let seq: Vec<&str> = s
        .log()
        .iter()
        .filter_map(|e| match e {
            Event::Entered { at } if at.step == st2 => Some("entered"),
            Event::Accepted { at } if at.step == st2 => Some("accepted"),
            _ => None,
        })
        .collect();
    assert_eq!(seq, ["entered", "accepted", "entered", "accepted"]);
}

/// 確認を省く `wait` の Step の最後の進行で次の `wait` の Step に入ったとき、早送りは今の処理の完了を
/// `Finished` で返し、次の Step の処理は適用しない（失速 `Stalled` にしない）。次の処理は続けて早送りできる。
#[test]
fn ep1_fast_forward_finishes_when_the_last_tick_enters_the_next_wait_step() {
    use fandhe_workshop_core::fast_forward::{fast_forward, FastForwardEnd};
    let mut ir = wait_ir();
    for n in &mut ir.nodes {
        if n.uid == "main/st-3" {
            n.step.input = Some(json!({ "kind": "wait" }));
            n.step.rules = vec![];
            n.step.confirm = Some(json!({ "kind": "none", "reason": "待つだけの場面" }));
            n.step.processing = vec![json!({ "name": "w3", "effects": [] })];
        }
    }
    let mut s = at_wait(ir);
    let ff = fast_forward(&mut s, 100);
    assert_eq!(ff.end, FastForwardEnd::Finished, "{:?}", ff.events);
    assert_eq!(ff.ticks.len(), 2, "st-2 の 2 段だけ");
    assert_eq!(s.state().run.current, Some(uid("main/st-3")));
    assert_eq!(progress(&s), Some((0, 1)), "st-3 の処理が始まっている");
    let ff = fast_forward(&mut s, 100);
    assert_eq!(ff.end, FastForwardEnd::Finished, "{:?}", ff.events);
    assert_eq!(ff.ticks.len(), 1);
    assert_eq!(progress(&s), None);
}

/// EP-1: 宣言の壊れた `wait` の Step の壊し方の表（`transit::wait_of` が `Broken` を返す場合の全部）。各行で、
/// - 入った操作の `Warning` は 1 件だけで、処理中にならず（`busy` が `None`）、予約できる進行が無い
/// - 進行（手で作った宛先）と、受付を返す `on.cancel` の規則に当たる取り消しの入力で、受付・達成にならず状態を変えない
///   （受付は最後の進行だけが起こす。`accept` の `BusyEntered`）。進行の効果（`checks/w`）も書かない
/// - 自分へ戻る `next` を足しても、読み込み（`load_ir`）の確認を省く `wait` の輪に数えない（実行時に進まないため）
///
/// 対照: 壊さない `wait_ir` は入ると処理中になり、自分へ戻る `next` を足すと輪として断られる。
#[test]
fn ep1_broken_wait_declarations_warn_on_entry_and_never_run() {
    type Break = fn(&mut fandhe_workshop_contract::ir::Step);
    let table: [(&str, Break); 6] = [
        ("余分な欄", |st| {
            st.input = Some(json!({ "kind": "wait", "extra": true }));
        }),
        ("空の進行", |st| st.processing = vec![]),
        ("読めない進行の項目", |st| {
            st.processing.push(json!({ "name": 5 }));
        }),
        ("未知の確認", |st| {
            st.confirm = Some(json!({ "kind": "nope" }))
        }),
        ("欄の欠けた answer", |st| {
            st.confirm = Some(json!({ "kind": "answer" }));
        }),
        ("理由なしの none", |st| {
            st.confirm = Some(json!({ "kind": "none" }));
        }),
    ];
    let with_self_loop = |ir: &Ir| {
        let mut v = serde_json::to_value(ir).expect("ir to json");
        for n in v["nodes"].as_array_mut().expect("nodes") {
            if n["uid"] == "main/st-2" {
                n["step"]["next"] = json!([{ "to": "main/st-2" }]);
            }
        }
        serde_json::to_vec(&v).expect("json")
    };
    // 対照: 壊さない `wait` は処理中になり、輪は断られる。
    assert!(matches!(
        load_ir(&with_self_loop(&wait_ir())),
        Err(fandhe_workshop_core::IrLoadError::AutoWaitCycle(_))
    ));
    assert_eq!(progress(&at_wait(wait_ir())), Some((0, 2)));

    for (name, broken) in table {
        let mut ir = wait_ir();
        for n in &mut ir.nodes {
            if n.uid == "main/st-2" {
                broken(&mut n.step);
                n.step.rules = vec![
                    json!({ "id": "r-cancel", "on": { "cancel": true }, "outcome": { "kind": "accept" } }),
                ];
            }
        }
        assert!(
            load_ir(&with_self_loop(&ir)).is_ok(),
            "{name}: 輪に数えない"
        );
        let mut s = Session::new(ir);
        s.apply(Op::Control(Control::Begin("s-1".into())));
        s.apply(Op::Input(Input::Command("/make-note first-note".into())));
        while let Some(addr) = next_tick(s.state()) {
            s.apply(Op::Tick(addr));
        }
        let landed = s
            .apply(Op::Input(Input::Ui {
                view: "v-files".into(),
                path: "notes/draft".into(),
            }))
            .to_vec();
        assert_eq!(s.state().run.current, Some(uid("main/st-2")), "{name}");
        let warnings = landed
            .iter()
            .filter(|e| matches!(e, Event::Warning { .. }))
            .count();
        assert_eq!(warnings, 1, "{name}: 着地で 1 回だけ知らせる: {landed:?}");
        assert_eq!(s.state().run.busy, None, "{name}: 処理中にしない");
        assert_eq!(next_tick(s.state()), None, "{name}: 予約できる進行が無い");
        let run = s.state().run.clone();
        let addr = fandhe_workshop_core::addr::TickAddr {
            generation: run.generation,
            step: uid("main/st-2"),
            index: 0,
            started: u32::try_from(s.log().len()).expect("log len"),
        };
        for op in [Op::Tick(addr), Op::Input(Input::Cancel)] {
            let is_input = matches!(op, Op::Input(_));
            let events = s.apply(op).to_vec();
            assert!(
                !events
                    .iter()
                    .any(|e| matches!(e, Event::Accepted { .. } | Event::Achieved { .. })),
                "{name}: {events:?}"
            );
            assert_eq!(s.state().run, run, "{name}: 状態を変えない");
            if is_input {
                assert_eq!(warning_messages(&events), vec![WAIT_IDLE], "{name}");
            }
        }
        assert!(
            !s.state().run.world.contains_key("checks/w"),
            "{name}: 進行の効果を適用しない"
        );
        assert_eq!(
            s.step_status(&uid("main/st-2")),
            StepStatus::Entered,
            "{name}"
        );
    }
}
