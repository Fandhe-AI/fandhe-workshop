//! 右の区画の並び（#2295・#2517）と停止の見た目（#2297）の試験。右の区画が「答えのボタン」→「入力と送信」→
//! 「結果（状態とログ）」の順に並ぶこと、選択肢が新しく出たときの主操作へのフォーカスの通知、
//! キーの説明が 1 つの一覧に 1 キー 1 項目で載ること、停止と早送りを処理中だけ見せる CSS の前提
//! （停止の `data-state` と、早送りの区画が停止の直後にあること）、処理が終わる通知の回数を確かめる。
//! 焦点の順は DOM の順に従うため、描いた木（`Node`）の data-testid の出現順が Tab の順でもある。
//! 判定の範囲: 描いた木の順と属性。見た目（CSS）と実際の Tab の移動は `tools/browser/right-pane-order.test.mjs`。
//! 試験では `unwrap` を使ってよい。

use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;

use fandhe_frontend_core::Node;
use fandhe_frontend_interactive::Component;
use fandhe_workshop_core::addr::{Generation, StepUid, TickAddr};
use fandhe_workshop_core::input::{Input, Op};
use fandhe_workshop_core::session::SessionState;
use fandhe_workshop_core::{load_ir, Session};
use fandhe_workshop_web::a11y::{PaneTab, TESTID_ATTR};
use fandhe_workshop_web::engine_parts::standard_registry;
use fandhe_workshop_web::host::{EngineHost, HostAction};

fn testdata() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata")
}

fn begun_host() -> EngineHost {
    let bytes = std::fs::read(testdata().join("engine-event-consistency/test-data/min-3step.json"))
        .unwrap();
    let sample: serde_json::Value = serde_json::from_slice(
        &std::fs::read(testdata().join("contract/event-sequence.json")).unwrap(),
    )
    .unwrap();
    let state: SessionState = serde_json::from_value(sample["initial"].clone()).unwrap();
    let session = Session::from_state(load_ir(&bytes).unwrap(), state);
    EngineHost::with_session(session, standard_registry()).unwrap()
}

fn attr<'a>(n: &'a Node, name: &str) -> Option<&'a str> {
    match n {
        Node::Element { attrs, .. } => attrs
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str()),
        _ => None,
    }
}

fn find<'a>(n: &'a Node, testid: &str) -> Option<&'a Node> {
    if attr(n, TESTID_ATTR) == Some(testid) {
        return Some(n);
    }
    match n {
        Node::Element { children, .. } => children.iter().find_map(|c| find(c, testid)),
        _ => None,
    }
}

/// 木を文書順に辿り、data-testid を並べる。
fn testids(n: &Node, out: &mut Vec<String>) {
    if let Some(id) = attr(n, TESTID_ATTR) {
        out.push(id.to_owned());
    }
    if let Node::Element { children, .. } = n {
        for c in children {
            testids(c, out);
        }
    }
}

fn text_of(n: &Node) -> String {
    match n {
        Node::Text(t) => t.clone(),
        Node::Element { children, .. } => children.iter().map(text_of).collect(),
        _ => String::new(),
    }
}

fn pos(ids: &[String], id: &str) -> usize {
    ids.iter()
        .position(|x| x == id)
        .unwrap_or_else(|| panic!("{id} が右の区画に無い: {ids:?}"))
}

#[test]
fn 右の区画は_入力と送信_結果の順に並ぶ() {
    let host = begun_host();
    let view = host.view();
    let right = find(&view, "shell-right").unwrap();
    let mut ids = Vec::new();
    testids(right, &mut ids);
    // 入力と送信（停止と早送りを含む）→ 結果（状態とログ）。各群の中の順も固める。
    let order = [
        "draft-input",
        "submit-input",
        "stop-btn",
        "shell-fast-forward",
        "op-guide",
        "run-status",
        "log-list",
    ];
    let at: Vec<usize> = order.iter().map(|id| pos(&ids, id)).collect();
    for w in order.windows(2).zip(at.windows(2)) {
        assert!(
            w.1[0] < w.1[1],
            "{} が {} より後にある: {ids:?}",
            w.0[0],
            w.0[1]
        );
    }
    assert!(!ids.contains(&"os-select".to_owned()), "{ids:?}");
}

#[test]
fn キーの説明は_1_つの一覧にまとまり_貼り付けの案内は右の区画に_1_か所だけ() {
    let host = begun_host();
    let view = host.view();
    let right = find(&view, "shell-right").unwrap();
    let mut ids = Vec::new();
    testids(right, &mut ids);
    assert_eq!(
        ids.iter().filter(|x| *x == "op-guide").count(),
        1,
        "{ids:?}"
    );
    assert_eq!(
        ids.iter().filter(|x| *x == "key-hint").count(),
        1,
        "{ids:?}"
    );
    let guide = find(right, "op-guide").unwrap();
    assert!(
        find(guide, "key-hint").is_some(),
        "貼り付けの案内が説明の一覧の外にある"
    );
    let all = text_of(right);
    assert_eq!(all.matches("貼り付け").count(), 1, "{all}");
}

fn start(host: &mut EngineHost) {
    host.update(HostAction::Engine(Op::Input(Input::Command(
        "/make-note first-note".to_owned(),
    ))));
}

fn tick(host: &mut EngineHost, index: u32) {
    host.update(HostAction::Engine(Op::Tick(TickAddr {
        generation: Generation(1),
        step: StepUid::parse("main/st-1").unwrap(),
        index,
        started: 0,
    })));
}

#[test]
fn 停止の_data_state_は処理中だけ_busy_で_直後に早送りの区画がある() {
    let mut host = begun_host();
    let state = |host: &EngineHost| {
        let view = host.view();
        let stop = find(&view, "stop-btn").unwrap();
        // 隠すのは CSS で、`disabled` は付けない。束縛は状態表示と同じ field。
        assert_eq!(attr(stop, "disabled"), None);
        assert_eq!(
            attr(stop, "data-bind-attr"),
            Some("data-state:run_status_state")
        );
        // CSS は「停止の直後の兄弟」で早送りを隠すため、`main` の子として隣り合うことを固める。
        let Node::Element { children, .. } = find(&view, "hello-root").unwrap() else {
            panic!("main が要素でない");
        };
        let at = children
            .iter()
            .position(|c| attr(c, TESTID_ATTR) == Some("stop-btn"))
            .unwrap();
        assert_eq!(
            attr(&children[at + 1], TESTID_ATTR),
            Some("shell-fast-forward")
        );
        attr(stop, "data-state").unwrap().to_owned()
    };
    assert_eq!(state(&host), "idle");
    start(&mut host);
    assert_eq!(state(&host), "busy");
    for index in 0..5 {
        tick(&mut host, index);
    }
    assert_eq!(state(&host), "idle");
}

#[test]
fn 処理が終わる通知は_処理中から待機中になった_update_で_1_回だけ届く() {
    for (wide, pane, want) in [
        (true, PaneTab::Ops, 1),
        (true, PaneTab::Artifacts, 1),
        (false, PaneTab::Ops, 1),
        // 操作の領域がタブで隠れている間は動かさない。
        (false, PaneTab::Artifacts, 0),
    ] {
        let mut host = begun_host();
        let n = Rc::new(Cell::new(0));
        let count = Rc::clone(&n);
        host.set_busy_end_request(Box::new(move || count.set(count.get() + 1)));
        host.update(HostAction::SetWide(wide));
        host.update(HostAction::SelectPane(pane));
        start(&mut host);
        for index in 0..4 {
            tick(&mut host, index);
        }
        assert_eq!(n.get(), 0, "処理中に届いた: {wide} {pane:?}");
        tick(&mut host, 4);
        assert_eq!(n.get(), want, "{wide} {pane:?}");
        host.update(HostAction::ToggleFastForward);
        assert_eq!(n.get(), want, "待機中に届いた: {wide} {pane:?}");
    }
}

/// 受付の後に答えの選択肢で確かめる Step（`min-3step` の先頭を書き換えたもの）。始めた直後は選択肢が無い。
fn answer_host() -> EngineHost {
    let p = testdata().join("engine-event-consistency/test-data/min-3step.json");
    let mut v: serde_json::Value = serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap();
    v["nodes"][0]["step"]["confirm"] = serde_json::json!({
        "kind": "answer",
        "options": [
            { "id": "opt-wrong", "correct": false, "label": "誤った案" },
            { "id": "opt-right", "correct": true, "label": "正しい案" }
        ],
        "on_wrong": "rj-decline"
    });
    let sample: serde_json::Value = serde_json::from_slice(
        &std::fs::read(testdata().join("contract/event-sequence.json")).unwrap(),
    )
    .unwrap();
    let state: SessionState = serde_json::from_value(sample["initial"].clone()).unwrap();
    let ir = load_ir(&serde_json::to_vec(&v).unwrap()).unwrap();
    EngineHost::with_session(Session::from_state(ir, state), standard_registry()).unwrap()
}

/// 処理を最後まで進め、答えの選択肢が出た状態にする。
fn run_to_answers(host: &mut EngineHost) {
    start(host);
    for index in 0..5 {
        tick(host, index);
    }
}

#[test]
fn 選択肢は入力欄より前に並ぶ() {
    let mut host = answer_host();
    run_to_answers(&mut host);
    let view = host.view();
    let mut ids = Vec::new();
    testids(find(&view, "shell-right").unwrap(), &mut ids);
    // 答えに使うボタンが先、入力と送信、結果の順（D-119。#2517）。
    let order = ["choice-btn", "draft-input", "submit-input", "log-list"];
    let at: Vec<usize> = order.iter().map(|id| pos(&ids, id)).collect();
    assert!(at.windows(2).all(|w| w[0] < w[1]), "{ids:?}");
}

#[test]
fn 選択肢が新しく出た_update_で主操作へ移す通知が_1_回だけ届く() {
    for (wide, pane, want) in [
        (true, PaneTab::Ops, 1),
        (true, PaneTab::Artifacts, 1),
        (false, PaneTab::Ops, 1),
        // 操作の領域がタブで隠れている間は動かさない。
        (false, PaneTab::Artifacts, 0),
    ] {
        let mut host = answer_host();
        let n = Rc::new(Cell::new(0));
        let count = Rc::clone(&n);
        host.set_step_focus_request(Box::new(move || count.set(count.get() + 1)));
        host.update(HostAction::SetWide(wide));
        host.update(HostAction::SelectPane(pane));
        run_to_answers(&mut host);
        assert_eq!(n.get(), want, "{wide} {pane:?}");
        // 誤答の後も選択肢は出たままなので、もう一度は届かない。
        host.update(EngineHost::decode_action("choose", "opt-wrong").unwrap());
        assert_eq!(n.get(), want, "誤答の後に届いた: {wide} {pane:?}");
    }
}

/// 処理の無い承認の Step（入力欄なしの教材の `st-3`）で、入力段のボタンから確認段のボタンへ 1 回の `update` で移る。
/// ボタンは作り直されて元のフォーカスが失われるので、新しく出たとみなして 1 回だけ通知する（D-149 の 3）。
#[test]
fn 入力段のボタンから確認段のボタンへ移る_update_で主操作へ移す通知が_1_回届く() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/input_field_hidden/ir.json");
    let sample: serde_json::Value = serde_json::from_slice(
        &std::fs::read(testdata().join("contract/event-sequence.json")).unwrap(),
    )
    .unwrap();
    let state: SessionState = serde_json::from_value(sample["initial"].clone()).unwrap();
    let ir = load_ir(&std::fs::read(p).unwrap()).unwrap();
    let mut host =
        EngineHost::with_session(Session::from_state(ir, state), standard_registry()).unwrap();
    host.update(HostAction::SetWide(true));
    let ui = || {
        HostAction::Engine(Op::Input(Input::Ui {
            view: "v-files".into(),
            path: "notes/draft".into(),
        }))
    };
    for a in [
        EngineHost::decode_action("choose", "opt-a").unwrap(),
        ui(),
        ui(),
        EngineHost::decode_action("choose", "opt-right").unwrap(),
    ] {
        host.update(a);
        loop {
            // 達成の後は「次へ」で次の Step へ進める。
            host.update(HostAction::NextStep);
            let Some(addr) = host.next_tick() else { break };
            host.update(HostAction::Engine(Op::Tick(addr)));
        }
    }
    let current = |h: &EngineHost| {
        let s = h.model().session().unwrap().state();
        s.run.current.as_ref().unwrap().0.clone()
    };
    assert_eq!(current(&host), "main/st-3");
    let n = Rc::new(Cell::new(0));
    let count = Rc::clone(&n);
    host.set_step_focus_request(Box::new(move || count.set(count.get() + 1)));
    host.update(EngineHost::decode_action("decide", "approve").unwrap());
    assert_eq!(current(&host), "main/st-3", "同じ Step の確認段に留まる");
    assert_eq!(n.get(), 1);
}
