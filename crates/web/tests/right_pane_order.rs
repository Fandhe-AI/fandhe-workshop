//! 右の区画の並び（#2295）と停止の見た目（#2297）の試験。右の区画が「入力と送信」→「結果（状態とログ）」→
//! 「設定（OS・早送り）」の 3 群の順に並ぶこと、キーの説明が 1 つの一覧に 1 キー 1 項目で載ること、
//! 停止のボタンが処理中だけ押せる見た目（`data-state`）を持ち、処理中でなければ理由の文を出すことを、
//! 描いた木（`Node`）の data-testid の出現順で確かめる。焦点の順は DOM の順に従うため、この順が Tab の順でもある。
//! 判定の範囲: 描いた木の順と属性。見た目（CSS）と実際の Tab の移動は `tools/browser/right-pane-order.test.mjs`。
//! 試験では `unwrap` を使ってよい。

use std::path::PathBuf;

use fandhe_frontend_core::Node;
use fandhe_frontend_interactive::Component;
use fandhe_workshop_core::addr::{Generation, StepUid, TickAddr};
use fandhe_workshop_core::input::{Input, Op};
use fandhe_workshop_core::session::SessionState;
use fandhe_workshop_core::{load_ir, Session};
use fandhe_workshop_web::a11y::TESTID_ATTR;
use fandhe_workshop_web::engine_parts::standard_registry;
use fandhe_workshop_web::host::{EngineHost, HostAction, SETTINGS_CLASS};
use fandhe_workshop_web::terminal_area::{stop_reason, RunStatus, STOP_REASON_TESTID};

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

fn find_class<'a>(n: &'a Node, class: &str) -> Option<&'a Node> {
    if attr(n, "class") == Some(class) {
        return Some(n);
    }
    match n {
        Node::Element { children, .. } => children.iter().find_map(|c| find_class(c, class)),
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
fn 右の区画は_入力と送信_結果_設定の順に並ぶ() {
    let host = begun_host();
    let view = host.view();
    let right = find(&view, "shell-right").unwrap();
    let mut ids = Vec::new();
    testids(right, &mut ids);
    // 入力と送信 → 結果（状態とログ）→ 設定（OS・早送り）。各群の中の順も固める。
    let order = [
        "draft-input",
        "submit-input",
        "stop-btn",
        STOP_REASON_TESTID,
        "op-guide",
        "run-status",
        "log-list",
        "os-select",
        "shell-fast-forward",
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
    // 設定の 2 つは 1 つの入れ物に入り、入れ物の外に結果の部品が無い。
    let settings = find_class(right, SETTINGS_CLASS).unwrap();
    let mut inner = Vec::new();
    testids(settings, &mut inner);
    assert!(inner.contains(&"os-select".to_owned()), "{inner:?}");
    assert!(
        inner.contains(&"shell-fast-forward".to_owned()),
        "{inner:?}"
    );
    assert!(!inner.contains(&"log-list".to_owned()), "{inner:?}");
    assert!(!inner.contains(&"run-status".to_owned()), "{inner:?}");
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

#[test]
fn 停止は処理中でないとき押せない見た目と理由を出し_処理中は押せる見た目になる() {
    let mut host = begun_host();
    let idle = host.view();
    let stop = find(&idle, "stop-btn").unwrap();
    // 焦点の順を保つため disabled にしない。見た目は data-state、理由は文で出す。
    assert_eq!(attr(stop, "disabled"), None);
    assert_eq!(attr(stop, "data-state"), Some("idle"));
    assert_eq!(
        attr(stop, "data-bind-attr"),
        Some("data-state:run_status_state")
    );
    let reason = find(&idle, STOP_REASON_TESTID).unwrap();
    assert_eq!(text_of(reason), "処理中ではないため、停止は使えません");
    assert_eq!(text_of(reason), stop_reason(RunStatus::Idle));

    host.update(HostAction::Engine(Op::Input(Input::Command(
        "/make-note first-note".to_owned(),
    ))));
    let busy = host.view();
    let stop = find(&busy, "stop-btn").unwrap();
    assert_eq!(attr(stop, "data-state"), Some("busy"));
    assert_eq!(text_of(find(&busy, STOP_REASON_TESTID).unwrap()), "");

    // 進行が最後まで届くと待機中に戻り、理由が戻る。
    for index in 0..5 {
        host.update(HostAction::Engine(Op::Tick(TickAddr {
            generation: Generation(1),
            step: StepUid::parse("main/st-1").unwrap(),
            index,
            started: 0,
        })));
    }
    let back = host.view();
    assert_eq!(
        attr(find(&back, "stop-btn").unwrap(), "data-state"),
        Some("idle")
    );
    assert_eq!(
        text_of(find(&back, STOP_REASON_TESTID).unwrap()),
        stop_reason(RunStatus::Idle)
    );
    assert_eq!(
        stop_reason(RunStatus::Stopped),
        stop_reason(RunStatus::Idle)
    );
}
