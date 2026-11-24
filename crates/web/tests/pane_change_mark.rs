//! 見えていない側に変化があったタブの印（SHELL-5・A11Y-21。#1038。#1013 の決定）の試験。
//!
//! 選ばれていないタブの側に変化があると、そのタブの名前に「（変化あり）」が付き（`shell_frame::TAB_CHANGED_SUFFIX`）、
//! クラス `sh-tab-changed` が付く。そのタブを選ぶと消える。見えていない側の領域の描画（`hidden` の要素を除く）が操作の前後で違えば変化とみなす。
//! 選ばれている側の変化では印を付けない。完成した画面は `shell`・`a11y` の検査を通る。試験では `unwrap` を使ってよい。

use std::path::PathBuf;

use fandhe_frontend_core::Node;
use fandhe_workshop_core::{load_ir, Session, SessionState};
use fandhe_workshop_web::engine_parts::standard_registry;
use fandhe_workshop_web::host::EngineHost;
use fandhe_workshop_web::parts::Component;
use fandhe_workshop_web::shell_frame::{TAB_CHANGED_CLASS, TAB_CHANGED_SUFFIX};
use fandhe_workshop_web::{a11y, shell};

fn testdata() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata")
}

fn host() -> EngineHost {
    host_with(None)
}

/// `pack.left_pane` を差し替えた教材のホスト（`None` は元の教材のまま）。
fn host_with(left_pane: Option<serde_json::Value>) -> EngineHost {
    let mut ir: serde_json::Value = serde_json::from_slice(
        &std::fs::read(testdata().join("engine-event-consistency/test-data/min-3step.json"))
            .unwrap(),
    )
    .unwrap();
    if let Some(lp) = left_pane {
        ir["pack"]["left_pane"] = lp;
    }
    let ir = load_ir(&serde_json::to_vec(&ir).unwrap()).unwrap();
    let v: serde_json::Value = serde_json::from_slice(
        &std::fs::read(testdata().join("contract/event-sequence.json")).unwrap(),
    )
    .unwrap();
    let initial: SessionState = serde_json::from_value(v["initial"].clone()).unwrap();
    let mut h =
        EngineHost::with_session(Session::from_state(ir, initial), standard_registry()).unwrap();
    h.boot(None);
    h
}

fn act(h: &mut EngineHost, name: &str, payload: &str) {
    h.update(EngineHost::decode_action(name, payload).unwrap());
}

/// タブ（`pane-tab`）の `id` と、その子の文字・クラス。
fn tabs(v: &Node) -> Vec<(String, String, String)> {
    fn walk(n: &Node, out: &mut Vec<(String, String, String)>) {
        if let Node::Element {
            attrs, children, ..
        } = n
        {
            let get = |k: &str| {
                attrs
                    .iter()
                    .find(|(a, _)| a == k)
                    .map(|(_, v)| v.clone())
                    .unwrap_or_default()
            };
            if get("data-testid") == "pane-tab" {
                let label = format!("{children:?}");
                out.push((get("id"), label, get("class")));
            }
            for c in children {
                walk(c, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(v, &mut out);
    out
}

/// 印のあるタブの `id`。名前の文字とクラスが食い違えば失敗する。
fn marked(h: &EngineHost) -> Vec<String> {
    let v = h.view();
    shell::check_complete_v2(&v).unwrap();
    a11y::check_no_undefined(&v).unwrap();
    tabs(&v)
        .into_iter()
        .filter_map(|(id, label, class)| {
            let by_text = label.contains(TAB_CHANGED_SUFFIX);
            let by_class = class == TAB_CHANGED_CLASS;
            assert_eq!(by_text, by_class, "{id}: 文字とクラスが食い違う");
            by_text.then_some(id)
        })
        .collect()
}

#[test]
fn shell5_unseen_left_change_marks_the_artifacts_tab_until_it_is_selected() {
    let mut h = host();
    assert!(marked(&h).is_empty(), "開いた直後は印なし");
    // 操作のタブのまま受け付けると、左（成果物）に行が増える。右は見えているので印を付けない。
    act(&mut h, "draft", "/make-note first-note");
    act(&mut h, "submit", "");
    assert_eq!(marked(&h), vec!["pane-tab-artifacts".to_owned()]);
    act(&mut h, "select-pane", "artifacts");
    assert!(marked(&h).is_empty(), "選ぶと消える");
}

#[test]
fn shell5_unseen_right_change_marks_the_ops_tab() {
    let mut h = host();
    act(&mut h, "select-pane", "artifacts");
    // 成果物のタブのまま断られる入力を送ると、右（操作）に拒否の行が増える。左は変わらない。
    act(&mut h, "draft", "/zzz");
    act(&mut h, "submit", "");
    assert_eq!(marked(&h), vec!["pane-tab-ops".to_owned()]);
    act(&mut h, "select-pane", "ops");
    assert!(marked(&h).is_empty());
}

#[test]
fn shell5_marks_do_not_survive_a_history_swap() {
    // 印が付いた状態で別の履歴を開くと、前の履歴の印は残らない。
    let mut h = host();
    act(&mut h, "draft", "/make-note first-note");
    act(&mut h, "submit", "");
    assert_eq!(marked(&h), vec!["pane-tab-artifacts".to_owned()]);
    let sample = std::fs::read(testdata().join("contract/history/two-rounds.json")).unwrap();
    let ir = load_ir(
        &std::fs::read(testdata().join("engine-event-consistency/test-data/min-3step.json"))
            .unwrap(),
    )
    .unwrap();
    let env = fandhe_workshop_core::history_load::parse_history_envelope(
        fandhe_workshop_core::history_load::parse_history_json(&sample).unwrap(),
    )
    .unwrap();
    let v: serde_json::Value = serde_json::from_slice(
        &std::fs::read(testdata().join("contract/event-sequence.json")).unwrap(),
    )
    .unwrap();
    let initial: SessionState = serde_json::from_value(v["initial"].clone()).unwrap();
    let (state, ops) =
        fandhe_workshop_core::history_replay::replay_legacy(&ir, initial, &env.ops).unwrap();
    let built = fandhe_workshop_core::history_envelope::build_envelope(&ir, &env.start, ops, state)
        .unwrap();
    let bytes = fandhe_workshop_core::history_export::export_bytes(&built).unwrap();
    assert_eq!(
        h.open_history(&bytes),
        fandhe_workshop_web::host::ImportOutcome::Open
    );
    assert!(marked(&h).is_empty(), "差し替えると印は消える");
}

#[test]
fn shell5_a_progress_line_alone_marks_the_ops_tab() {
    // 成果物のタブを見ている間に、効果の無い進行（右のログの進行の行だけが増える）が届くと、操作のタブに印が付く。
    let mut h = host();
    act(&mut h, "draft", "/make-note first-note");
    act(&mut h, "submit", "");
    act(&mut h, "select-pane", "artifacts");
    assert!(marked(&h).is_empty());
    let t = h.next_tick().expect("処理中");
    act(
        &mut h,
        "tick",
        &format!("{} {} {} {}", t.generation.0, t.index, t.started, t.step.0),
    );
    assert_eq!(marked(&h), vec!["pane-tab-ops".to_owned()]);
}

#[test]
fn shell5_progress_lines_hidden_by_reduced_motion_do_not_mark_the_ops_tab() {
    // 動きを抑える設定では進行の行を出さない（A11Y-11）。出ない行では操作のタブに印を付けない。
    let mut h = host();
    h.set_reduced_motion(true);
    act(&mut h, "draft", "/make-note first-note");
    act(&mut h, "submit", "");
    act(&mut h, "select-pane", "artifacts");
    let t = h.next_tick().expect("処理中");
    act(
        &mut h,
        "tick",
        &format!("{} {} {} {}", t.generation.0, t.index, t.started, t.step.0),
    );
    assert!(marked(&h).is_empty(), "{:?}", marked(&h));
}

/// 処理中の進行を最後まで届ける。
fn run_ticks(h: &mut EngineHost) {
    while let Some(t) = h.next_tick() {
        act(
            h,
            "tick",
            &format!("{} {} {} {}", t.generation.0, t.index, t.started, t.step.0),
        );
    }
}

#[test]
fn shell5_world_changes_hidden_by_world_list_do_not_mark_the_artifacts_tab() {
    // `world_list: hidden` の教材では世界状態の行を左に出さない（PACK-22）。左の画面が変わらない世界状態の変化では印を付けない。
    let mut h = host_with(Some(serde_json::json!({"world_list": "hidden"})));
    act(&mut h, "draft", "/make-note first-note");
    act(&mut h, "submit", "");
    run_ticks(&mut h);
    assert!(
        !marked(&h).contains(&"pane-tab-artifacts".to_owned()),
        "{:?}",
        marked(&h)
    );
    // 対照: 行を出す設定では、同じ操作で印が付く。
    let mut h = host_with(Some(serde_json::json!({"world_list": "shown"})));
    act(&mut h, "draft", "/make-note first-note");
    act(&mut h, "submit", "");
    run_ticks(&mut h);
    assert!(marked(&h).contains(&"pane-tab-artifacts".to_owned()));
}

#[test]
fn shell5_a_change_of_the_ops_pane_without_shown_lines_marks_the_ops_tab() {
    // 動きを抑える設定で、成果物のタブを見ている間に処理が終わる。出る行が無くても、操作の領域の表示（実行の状態など）が
    // 替われば操作のタブに印を付ける（Step の移動で題・本文・選択肢が替わるときも同じ判定で付く）。
    let mut h = host();
    h.set_reduced_motion(true);
    act(&mut h, "draft", "/make-note first-note");
    act(&mut h, "submit", "");
    act(&mut h, "select-pane", "artifacts");
    let before = h.view();
    run_ticks(&mut h);
    let moved = format!("{before:?}") != format!("{:?}", h.view());
    assert!(moved, "処理で画面が変わる");
    assert!(
        marked(&h).contains(&"pane-tab-ops".to_owned()),
        "{:?}",
        marked(&h)
    );
}

#[test]
fn shell5_no_mark_while_both_panes_are_shown_and_widening_clears_marks() {
    // 幅 960px 以上（`set-wide` の `wide`。#2214）では両方が見えるので、見えていない側は無い。
    let mut h = host();
    act(&mut h, "set-wide", "wide");
    act(&mut h, "draft", "/make-note first-note");
    act(&mut h, "submit", "");
    assert!(marked(&h).is_empty(), "広い間の変化では印なし");
    act(&mut h, "set-wide", "narrow");
    assert!(marked(&h).is_empty(), "狭めても、広い間の変化の印は出ない");
    // 狭い間に付いた印は、広げると消える（両方が見えて知らせ終えた）。
    act(&mut h, "select-pane", "artifacts");
    act(&mut h, "draft", "/zzz");
    act(&mut h, "submit", "");
    assert_eq!(marked(&h), vec!["pane-tab-ops".to_owned()]);
    act(&mut h, "set-wide", "wide");
    assert!(marked(&h).is_empty(), "広げると消える");
    act(&mut h, "set-wide", "narrow");
    assert!(marked(&h).is_empty(), "狭め直しても戻らない");
}

#[test]
fn shell5_secret_warning_from_the_save_check_marks_the_ops_tab() {
    // 保存の判定（遅延保存）は Step の適用の後に届く。操作の領域に警告が出るので、成果物のタブを見ていれば印を付ける。
    let mut h = host();
    act(&mut h, "select-pane", "artifacts");
    assert!(marked(&h).is_empty());
    let epoch = h.save_epoch();
    act(&mut h, "secret-hold", &format!("{epoch} jwt"));
    assert_eq!(marked(&h), vec!["pane-tab-ops".to_owned()]);
    act(&mut h, "select-pane", "ops");
    assert!(marked(&h).is_empty());
}

/// 教材の版を `version` にした `min-3step` の IR（表示だけになる履歴の試験に使う）。
fn ir_versioned(version: &str) -> fandhe_workshop_contract::ir::Ir {
    let mut v: serde_json::Value = serde_json::from_slice(
        &std::fs::read(testdata().join("engine-event-consistency/test-data/min-3step.json"))
            .unwrap(),
    )
    .unwrap();
    v["pack"]["version"] = serde_json::json!(version);
    v["pack"]["vocab"] = serde_json::json!("1.2");
    load_ir(&serde_json::to_vec(&v).unwrap()).unwrap()
}

#[test]
fn shell5_entering_view_only_marks_the_ops_tab() {
    // 成果物のタブを見ている間に、表示だけになる履歴（教材の主版が違う）を読み込むと、操作の領域に理由が出て
    // 操作が取り下げられる。core の操作を通らない表示の変化でも、操作のタブに印を付ける。
    use fandhe_workshop_core::history_envelope::build_envelope;
    use fandhe_workshop_core::history_export::export_bytes;
    use fandhe_workshop_core::history_load::{parse_history_envelope, parse_history_json};
    use fandhe_workshop_core::history_replay::replay_legacy;
    use fandhe_workshop_web::host::HostAction;
    let v: serde_json::Value = serde_json::from_slice(
        &std::fs::read(testdata().join("contract/event-sequence.json")).unwrap(),
    )
    .unwrap();
    let initial: SessionState = serde_json::from_value(v["initial"].clone()).unwrap();
    let mut h = EngineHost::with_session(
        Session::from_state(ir_versioned("1.0.0"), initial.clone()),
        standard_registry(),
    )
    .unwrap();
    h.boot(None);
    let other = ir_versioned("2.0.0");
    let sample = std::fs::read(testdata().join("contract/history/two-rounds.json")).unwrap();
    let env = parse_history_envelope(parse_history_json(&sample).unwrap()).unwrap();
    let (state, ops) = replay_legacy(&other, initial, &env.ops).unwrap();
    let bytes = export_bytes(&build_envelope(&other, &env.start, ops, state).unwrap()).unwrap();
    act(&mut h, "select-pane", "artifacts");
    h.update(HostAction::ImportHistory(String::from_utf8(bytes).unwrap()));
    assert!(h.model().view_only_reason().is_some(), "表示だけになった");
    assert_eq!(marked(&h), vec!["pane-tab-ops".to_owned()]);
}
