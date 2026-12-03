//! 完了の表示と「次へ」の host の層の試験（#2365。`docs/testing.md` 5.587 の表）。
//!
//! - 判定の範囲: 完了の表示を出す場面と出さない場面、表示の間に記録（`ops`）・ログ・ヒントの数が変わらず次の進行が始まらないこと、
//!   「次へ」の前後で保存する履歴が同じこと、保存・復帰・読み込みの後の画面
//! - 範囲外: フォーカスと実際の画面（`tools/browser/step-done.test.mjs`）

#[path = "common/ch0_3_journey.rs"]
mod ch0_3_journey;

use std::path::PathBuf;

use ch0_3_journey::{act, page, state, F, V};
use fandhe_frontend_core::render;
use fandhe_workshop_core::addr::StepUid;
use fandhe_workshop_core::event::Event;
use fandhe_workshop_core::input::{Control, Input, Op};
use fandhe_workshop_core::step_status::StepStatus;
use fandhe_workshop_core::{load_ir, Session, SessionState};
use fandhe_workshop_web::engine_parts::standard_registry;
use fandhe_workshop_web::host::{EngineHost, HostAction, ImportOutcome};
use fandhe_workshop_web::parts::Component;
use fandhe_workshop_web::shell::NEXT_CHAPTER_TESTID;
use fandhe_workshop_web::step_done::NEXT_STEP_TESTID;
use serde_json::{json, Value};

fn html(h: &EngineHost) -> String {
    render(&h.view())
}

fn shows(h: &EngineHost, testid: &str) -> bool {
    html(h).contains(&format!("data-testid=\"{testid}\""))
}

fn done(h: &EngineHost) -> Option<&str> {
    let d = h.model().done().map(|u| u.0.as_str());
    assert_eq!(d.is_some(), shows(h, NEXT_STEP_TESTID), "状態と画面の一致");
    d
}

fn at(h: &EngineHost) -> String {
    state(h).run.current.unwrap().0
}

fn point(h: &mut EngineHost, view: &str, path: &str) {
    h.update(HostAction::Engine(Op::Input(Input::Ui {
        view: view.into(),
        path: path.into(),
    })));
}

fn log_len(h: &EngineHost) -> usize {
    h.model().session().unwrap().log().len()
}

/// `uid` を今の Step にして `name`（`testdata/` の相対パス）の教材を `edit` で変えて開く。
fn open(name: &str, uid: &str, edit: impl FnOnce(&mut Value)) -> EngineHost {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata")
        .join(name);
    let mut v: Value = serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap();
    edit(&mut v);
    let mut s = SessionState::default();
    let uid = StepUid(uid.to_owned());
    s.run.current = Some(uid.clone());
    let slice = s.run.slices.entry(uid.root()).or_default();
    slice.status.insert(uid, StepStatus::Entered);
    let ir = load_ir(&serde_json::to_vec(&v).unwrap()).unwrap();
    EngineHost::with_session(Session::from_state(ir, s), standard_registry()).unwrap()
}

const MIN3: &str = "engine-event-consistency/test-data/min-3step.json";

/// `min-3step` の st-1 を、進行を最後まで届けて達成にする。
fn achieve_first(h: &mut EngineHost) {
    h.update(HostAction::Engine(Op::Input(Input::Command(
        "/make-note first-note".to_owned(),
    ))));
    while let Some(addr) = h.next_tick() {
        h.update(HostAction::Engine(Op::Tick(addr)));
    }
    point(h, "v-files", "notes/draft");
}

/// 最初の Step を達成した、完了の表示の画面。
fn first_done() -> EngineHost {
    let mut h = page();
    h.update(act("choose", "opt-right"));
    assert_eq!(done(&h), None, "受付だけでは出ない");
    point(&mut h, V, "cards/notice");
    assert_eq!(done(&h), Some("main/st-0-1"));
    h
}

#[test]
fn 章の途中の達成で出て_次へで次の_step_の画面になる() {
    let mut h = first_done();
    assert_eq!(at(&h), "main/st-0-2a", "記録は次の Step にいる");
    assert_eq!(h.model().screen_step().unwrap().0, "main/st-0-1");
    h.update(act("next-step", ""));
    assert_eq!(done(&h), None);
    assert_eq!(h.model().screen_step().unwrap().0, "main/st-0-2a");
    let before = (html(&h), log_len(&h));
    h.update(act("next-step", ""));
    assert_eq!((html(&h), log_len(&h)), before, "2 度押しは 1 回と同じ");
}

#[test]
fn 読むだけの_step_と達成していない操作では出ない() {
    let mut h = page();
    h.update(act("choose", "opt-left"));
    assert_eq!(done(&h), None, "拒否");
    h.update(act("choose", "opt-right"));
    point(&mut h, V, "cards/notice");
    h.update(act("next-step", ""));
    h.update(act("choose", "opt-read-a"));
    h.update(act("choose", "ans-a-ng"));
    assert_eq!(done(&h), None, "誤答");
    h.update(act("choose", "ans-a-ok"));
    assert_eq!(at(&h), "main/st-0-2b");
    assert_eq!(done(&h), None, "読むだけの Step の達成");
}

#[test]
fn 章の最後の達成では出さず_次の章へ進むを出す() {
    let mut h = open(
        "../crates/web/tests/data/ch0_3/ir.json",
        "main/st-0-1",
        |d| {
            d["nodes"][0]["step"]["final"] = json!(true);
            d["nodes"][0]["step"]["next"] = json!([]);
            d["starts"] = json!([
                {"id": "s-0-1", "node": "main/st-0-1", "effects": []},
                {"id": "s-1-1", "node": "main/st-1-1", "effects": []}
            ]);
        },
    );
    h.update(act("choose", "opt-right"));
    point(&mut h, V, "cards/notice");
    assert_eq!(done(&h), None);
    assert!(shows(&h, NEXT_CHAPTER_TESTID));
}

#[test]
fn 遷移の上限で戻ったときは出ない() {
    let cycle = "untrusted-input-safety/test-data-addendum-3/cycle-ir/cycle-enter-self.json";
    let mut h = open(cycle, "main/st-1", |d| {
        d["nodes"][0]["step"]["next"] = json!([{"to": "main/u-self", "when": null}]);
    });
    achieve_first(&mut h);
    let limited = |e: &Event| matches!(e, Event::TransitionLimitReached { .. });
    assert!(h.model().session().unwrap().log().iter().any(limited));
    assert_eq!(at(&h), "main/st-1");
    assert_eq!(done(&h), None);
}

#[test]
fn 通り過ぎた場面があっても_1_回だけ出て_処理中は次への後に始まる() {
    let cycle = "untrusted-input-safety/test-data-addendum-3/cycle-ir/cycle-d07-flat.json";
    let mut h = open(cycle, "main/st-7-1", |d| {
        let nodes = d["nodes"].as_array_mut().unwrap();
        let first = nodes.iter_mut().find(|n| n["uid"] == "main/st-7-1");
        let step = &mut first.unwrap()["step"];
        step["input"]["args"].as_array_mut().unwrap().truncate(1);
        step["rules"][0]["outcome"]["effects"] = json!([]);
    });
    h.update(HostAction::Engine(Op::Input(Input::Command(
        "/implement-issue-tree 42".to_owned(),
    ))));
    h.update(act("choose", "ans-none-explicit"));
    // u-impl を通り過ぎて、入ると処理中になる Step に着く。
    assert_eq!(at(&h), "impl-run@round1/st-7-2");
    assert_eq!(done(&h), Some("main/st-7-1"));
    assert!(state(&h).run.busy.is_some());
    assert_eq!(h.next_tick(), None, "進行の宛先を出さない");
    let len = log_len(&h);
    h.update(act("stop", ""));
    h.update(HostAction::Engine(Op::Control(Control::Stop)));
    assert_eq!(log_len(&h), len, "停止も受けない");
    h.update(act("next-step", ""));
    assert_eq!(done(&h), None);
    let addr = h.next_tick().expect("進行が始まる");
    h.update(HostAction::Engine(Op::Tick(addr)));
    assert!(log_len(&h) > len);
}

#[test]
fn 早送りが入のままの達成でも止まり_入のまま残る() {
    let mut h = open(MIN3, "main/st-1", |d| {
        d["nodes"][0]["step"]["confirm"] = json!({"kind": "none", "reason": "試験"});
    });
    h.update(act("toggle-fast-forward", ""));
    achieve_first(&mut h);
    assert_eq!(done(&h), Some("main/st-1"));
    h.update(act("next-step", ""));
    assert!(html(&h).contains("早送り: 入"));
}

#[test]
fn 表示の間は今の_step_への操作を受けず_次への前後で履歴が同じ() {
    let mut h = first_done();
    let saved = h.history_to_save().unwrap();
    let (len, hints) = (log_len(&h), state(&h).hints_opened.clone());
    for (name, payload) in [
        ("submit", ""),
        ("choose", "opt-read-a"),
        ("decide", "approve"),
        ("open-hint", ""),
        ("toggle-fast-forward", ""),
    ] {
        h.update(act(name, payload));
    }
    point(&mut h, F, "docs/readme");
    h.update(HostAction::Engine(Op::Control(Control::Stop)));
    h.update(act("esc", "Escape"));
    h.update(act("stop", ""));
    assert_eq!(log_len(&h), len);
    assert_eq!(state(&h).hints_opened, hints);
    assert_eq!(done(&h), Some("main/st-0-1"));
    assert_eq!(h.history_to_save().unwrap(), saved);
    h.update(act("next-step", ""));
    assert_eq!(h.history_to_save().unwrap(), saved);
}

#[test]
fn チェックポイントの保存では残り_復帰と読み込みで消える() {
    let mut h = first_done();
    h.update(act("save-checkpoint", ""));
    assert_eq!(done(&h), Some("main/st-0-1"), "保存では残る");
    let saved = h.history_to_save().unwrap();
    h.update(act("restore-checkpoint", "1"));
    assert_eq!(done(&h), None, "復帰で消える");
    assert_eq!(h.model().screen_step().unwrap().0, "main/st-0-2a");

    let mut h = first_done();
    assert!(matches!(h.open_history(b"{"), ImportOutcome::Refused(_)));
    assert_eq!(done(&h), Some("main/st-0-1"), "断られた読み込みでは残る");
    assert_eq!(h.open_history(saved.as_bytes()), ImportOutcome::Open);
    assert_eq!(done(&h), None, "読み込みで消える");
}
