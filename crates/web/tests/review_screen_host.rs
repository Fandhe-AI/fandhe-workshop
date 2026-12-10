//! 復習画面と開閉のボタンの試験（REVIEW-13、#1096）。
//!
//! - 判定の範囲: 3 つの枠の文言（マーク・変化なし・確認なし・ヒント）、左の変化が `ReviewChange` の前・後の値と同じ行で並ぶこと
//!   （#1099）、途中の章から始めた記録の断り（#1109）、文書の行の本文（#2377）、省略した Step の 1 行と並び（#1108）、文字のエスケープ、開閉で状態・ログ・書き出す履歴が変わらないこと（#1100）、章の終わりのボタンで開いて戻ること
//! - 限界: 履歴を開いて閉じることは `version_notice.rs`、中身の導出は `crates/core/tests/review_content.rs` が確かめる
//! - 範囲外: 見た目・幅・隠す範囲（`tools/browser/review-screen.test.mjs`）
//!
//! 試験では `unwrap` を使ってよい。

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use fandhe_frontend_core::render;
use fandhe_frontend_wasm_full::render_component_html;
use fandhe_workshop_contract::history::HistoryOp;
use fandhe_workshop_contract::ir::Ir;
use fandhe_workshop_contract::lo_check::{CheckMethod, FirstAnswer, LoCheckRecord, Reselection};
use fandhe_workshop_core::addr::StepUid;
use fandhe_workshop_core::input::{Control, Input, Op};
use fandhe_workshop_core::lo_self_reliant::SelfRelianceRule;
use fandhe_workshop_core::projection::ReviewChange;
use fandhe_workshop_core::review_content::{review_content, ReviewInput, ReviewStep};
use fandhe_workshop_core::session::SessionState;
use fandhe_workshop_core::step_status::StepStatus;
use fandhe_workshop_core::world::Element;
use fandhe_workshop_core::{lo_first_answer, lo_self_reliant, load_ir, Session};
use fandhe_workshop_pack::compile::compile_dir;
use fandhe_workshop_web::engine_parts::standard_registry;
use fandhe_workshop_web::history_export::ExportGate;
use fandhe_workshop_web::host::{EngineHost, HostAction};
use fandhe_workshop_web::parts::Component;
use fandhe_workshop_web::review_screen::review_screen;
use fandhe_workshop_web::{a11y, shell};

fn testdata(rel: &str) -> Vec<u8> {
    std::fs::read(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../testdata")
            .join(rel),
    )
    .unwrap()
}

fn session() -> Session {
    let ir: Ir = load_ir(&testdata(
        "engine-event-consistency/test-data/min-3step.json",
    ))
    .unwrap();
    let sample: serde_json::Value =
        serde_json::from_slice(&testdata("contract/event-sequence.json")).unwrap();
    let state: SessionState = serde_json::from_value(sample["initial"].clone()).unwrap();
    Session::from_state(ir, state)
}

fn host() -> EngineHost {
    EngineHost::with_session(session(), standard_registry()).unwrap()
}

/// フォーカスの通知の記録（`true` は章の終わりのボタンへ）。
fn focus_log(h: &mut EngineHost) -> Rc<RefCell<Vec<bool>>> {
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = Rc::clone(&log);
    h.set_review_focus_request(Box::new(move |end| l.borrow_mut().push(end)));
    log
}

fn step(method: CheckMethod, first: FirstAnswer, re: Reselection, max_hint: u32) -> ReviewStep {
    ReviewStep {
        step: StepUid("main/st-1".into()),
        inputs: Vec::new(),
        changes: Vec::new(),
        check: Some(LoCheckRecord {
            step: "main/st-1".into(),
            lo: vec!["LO-1".into()],
            method,
            first_answer: first,
            reselection: re,
            after_comparison: false,
            max_hint,
        }),
    }
}

/// 凡例を除いた、Step の枠の HTML。
fn html(step: ReviewStep) -> String {
    html_in(&session(), step)
}

fn html_in(s: &Session, step: ReviewStep) -> String {
    let all = render(&review_screen(Some(s), Some(&Ok(vec![step])), false));
    all.split_once("<section").unwrap().1.to_owned()
}

/// 左のビューの種類と `world_list` を差し替えた教材のセッション。
fn session_with(kind: &str, world_list: &str) -> Session {
    let mut ir = session().ir().clone();
    ir.views
        .insert("v-files".into(), serde_json::json!({ "kind": kind }));
    ir.pack.left_pane = Some(serde_json::json!({ "world_list": world_list }));
    Session::from_state(ir, session().state().clone())
}

fn element(title: &str, state: &str) -> Option<Element> {
    let attrs = [("title", title), ("state", state)];
    Some(Element {
        fixture: None,
        attrs: attrs.map(|(k, v)| (k.to_owned(), v.to_owned())).into(),
    })
}

fn changed(changes: Vec<(&str, Option<Element>, Option<Element>)>) -> ReviewStep {
    let mut s = step(
        CheckMethod::Answer,
        FirstAnswer::Correct,
        Reselection::None,
        0,
    );
    s.changes = changes
        .into_iter()
        .map(|(path, before, after)| ReviewChange {
            path: path.into(),
            before,
            after,
        })
        .collect();
    s
}

/// 左の変化の枠の一覧ごとの、見出し（前・後）と行の HTML。
fn lists(h: &str) -> Vec<(&str, Vec<&str>)> {
    h.split("<dd><div>")
        .skip(1)
        .map(|part| {
            let (name, rest) = part.split_once("<ul ").unwrap();
            let name = name.trim_start_matches("<small>");
            let ul = rest.split_once("</ul></div>").unwrap().0;
            (
                name.trim_end_matches("</small>"),
                ul.split("<li ").skip(1).collect(),
            )
        })
        .collect()
}

#[test]
fn left_changes_are_drawn_with_the_left_view_before_and_after() {
    let s = session_with("card_list", "shown");
    let h = html_in(
        &s,
        changed(vec![
            ("b", element("乙", "未着手"), element("乙", "完了")),
            ("a", None, element("甲", "新規")),
            ("c", element("丙", "古い"), None),
        ]),
    );
    let got = lists(&h);
    let names: Vec<_> = got.iter().map(|(n, rows)| (*n, rows.len())).collect();
    assert_eq!(names, [("前", 2), ("後", 3)], "{h}");
    for (list, row, mark, words) in [
        (0, 0, "", ["乙", "未着手"]),
        (0, 1, "", ["丙", "古い"]),
        (1, 0, "add", ["甲", "新規"]),
        (1, 1, "change", ["乙", "完了"]),
        (1, 2, "remove", ["丙", "古い"]),
    ] {
        let li = got[list].1[row];
        assert!(li.contains(&format!("data-mark=\"{mark}\"")), "{li}");
        assert!(words.iter().all(|w| li.contains(w)), "{words:?}: {li}");
    }
    assert!(!h.contains("data-action") && !h.contains("<button"), "{h}");

    let h = html_in(&s, changed(vec![("a", None, element("甲", "新規"))]));
    let names: Vec<_> = lists(&h).iter().map(|(n, _)| *n).collect();
    assert_eq!(names, [""], "前が無ければ見出しの無い一覧が 1 つ: {h}");
}

/// 受講中の左と同じく、ビューの `root` の外の変化は行にも文字にも出さない（PACK-55）。
#[test]
fn left_changes_outside_the_view_root_are_not_shown() {
    for world_list in ["shown", "hidden"] {
        let mut ir = session_with("card_list", world_list).ir().clone();
        ir.views.insert(
            "v-files".into(),
            serde_json::json!({ "kind": "card_list", "root": "board/" }),
        );
        let s = Session::from_state(ir, session().state().clone());
        let h = html_in(
            &s,
            changed(vec![
                ("board/a", element("甲", "未着手"), element("甲", "完了")),
                ("notes/x", None, element("乙", "新規")),
                ("notes/y", element("丙", "古い"), element("丙", "完了")),
            ]),
        );
        assert!(h.contains("甲"), "{world_list}: {h}");
        assert!(!h.contains("乙") && !h.contains("丙"), "{world_list}: {h}");
    }
}

/// 左のビューで前と後の違いが見えない変化と、行を出さない教材・アプリのデモは、文字で出す。
#[test]
fn changes_the_left_view_cannot_show_stay_as_text() {
    for (kind, world_list) in [
        ("file_tree", "shown"),
        ("card_list", "hidden"),
        ("app_demo", "shown"),
    ] {
        let one = ("a", element("甲", "未着手"), element("甲", "完了"));
        let h = html_in(&session_with(kind, world_list), changed(vec![one]));
        assert!(h.contains("<dd>甲: 未着手 → 完了</dd>"), "{kind}: {h}");
        assert!(lists(&h).is_empty(), "{kind}: {h}");
    }
}

/// 文書の行には、受講中の左と同じ条件（`body: shown`）で前と後の本文が文字のまま出る（#2377）。
#[test]
fn document_rows_show_the_body_before_and_after() {
    let base = session_with("document", "shown");
    let note = |fixture: &str| {
        let mut e = element("メモ", "下書き").unwrap();
        e.fixture = Some(fixture.into());
        Some(e)
    };
    for body in ["shown", "hidden"] {
        let mut ir = base.ir().clone();
        ir.views.insert(
            "v-files".into(),
            serde_json::json!({ "kind": "document", "body": body }),
        );
        for (id, words) in [("doc-a", "<b>前の本文"), ("doc-b", "<b>後の本文")] {
            let doc = serde_json::json!({ "version": 1, "blocks": [
                { "t": "paragraph", "children": [{ "t": "text", "text": words }] }
            ] });
            ir.fixture_docs
                .insert(id.into(), serde_json::from_value(doc).unwrap());
        }
        let s = Session::from_state(ir, base.state().clone());
        let h = html_in(&s, changed(vec![("notes", note("doc-a"), note("doc-b"))]));
        if body == "hidden" {
            assert!(h.contains("<dd>メモ: 内容を変更</dd>"), "{h}");
            assert!(!h.contains("の本文"), "{h}");
            continue;
        }
        let got = lists(&h);
        assert_eq!(got.len(), 2, "{h}");
        for ((name, rows), words) in got.iter().zip(["前の本文", "後の本文"]) {
            assert_eq!(rows.len(), 1, "{name}: {h}");
            assert!(rows[0].contains(&format!("&lt;b&gt;{words}")), "{h}");
            assert_eq!(rows[0].matches("の本文").count(), 1, "{h}");
        }
        assert!(!h.contains("data-action"), "指せる行にしない: {h}");
    }
}

#[test]
fn check_is_shown_as_mark_with_words_and_approval_is_not_a_check() {
    use CheckMethod::{Answer, Approve, PointAt};
    use FirstAnswer::{Correct, Unanswered, Wrong};
    for (s, want) in [
        (step(Answer, Correct, Reselection::None, 0), "1 回で正解"),
        (
            step(PointAt, Wrong, Reselection::Correct, 0),
            "選び直して正解",
        ),
        (step(Answer, Wrong, Reselection::NotCorrect, 0), "まだ"),
        (step(Answer, Unanswered, Reselection::None, 0), "未回答"),
        (step(Approve, Correct, Reselection::None, 0), "確認なし"),
    ] {
        let h = html(s);
        assert!(h.contains(want), "{want}: {h}");
        assert_eq!(h.contains("1 回で正解"), want == "1 回で正解", "{h}");
        assert!(!h.contains("ヒント"), "{h}");
    }
    let h = html(step(Approve, Correct, Reselection::None, 2));
    assert!(h.contains("確認なし") && h.contains("ヒント 2 段"), "{h}");
}

/// 選択肢の確認に答えた履歴ごとに、枠の文字と、同じ記録を「自力」に数えるか（GUIDE-11・GUIDE-12・GUIDE-18）を並べて固定する（#1104）。
/// 画面は「自力」を数えず、記録を見せるだけ。どの規則を当てるかは教材の約束で、答えを含むヒントは 3 段目とする。
#[test]
fn check_results_from_histories_are_distinct_and_keep_the_self_reliance_rules() {
    const UID: &str = "main/st-2";
    let mut ir = session().ir().clone();
    let node = ir.nodes.iter_mut().find(|n| n.uid == UID).unwrap();
    node.step.hints = ["h-1-1", "h-1-2", "h-1-3"].map(String::from).into();
    node.step.confirm = Some(serde_json::json!({
        "kind": "answer", "on_wrong": "rj-decline", "options": [
            { "id": "right", "correct": true }, { "id": "wrong", "correct": false }
        ]
    }));
    let uid = StepUid(UID.into());
    let mut start = SessionState::default();
    start.run.current = Some(uid.clone());
    let slice = start.run.slices.entry(uid.root()).or_default();
    slice.status.insert(uid, StepStatus::Entered);
    let s = Session::from_state(ir, start.clone());

    let guide11 = SelfRelianceRule::reselectable(3).unwrap();
    let guide12 = SelfRelianceRule::no_reselection(3).unwrap();
    for (ops, shown, self_reliant) in [
        ("right", "1 回で正解", [true, true, true]),
        (
            "hint right",
            "1 回で正解（ヒント 1 段）",
            [true, true, true],
        ),
        (
            "hint hint hint right",
            "1 回で正解（ヒント 3 段）",
            [false, false, true],
        ),
        ("wrong right", "選び直して正解", [true, false, false]),
        (
            "wrong hint right",
            "選び直して正解（ヒント 1 段）",
            [true, false, false],
        ),
        (
            "wrong hint hint hint right",
            "選び直して正解（ヒント 3 段）",
            [false, false, false],
        ),
        ("wrong", "まだ", [false, false, false]),
        ("", "未回答", [false, false, false]),
    ] {
        let ops: Vec<_> = std::iter::once("opt-memo")
            .chain(ops.split_whitespace())
            .map(|op| {
                HistoryOp::Engine(match op {
                    "hint" => Op::Control(Control::OpenHint),
                    id => Op::Input(Input::Choice(id.into())),
                })
            })
            .collect();
        let step = review_content(s.ir(), start.clone(), &ops)
            .unwrap()
            .swap_remove(0);
        let check = step.check.clone().unwrap();
        let h = html_in(&s, step);
        let frame = h.split_once("<dt>確認結果</dt>").unwrap().1;
        let line = frame.split_once("</dd>").unwrap().0;
        let words: String = line
            .split('<')
            .filter_map(|t| Some(t.split_once('>')?.1))
            .collect();
        assert_eq!(words, shown, "{h}");
        let got = [
            lo_self_reliant::classify(&check, &guide11)
                .unwrap()
                .is_self_reliant(),
            lo_self_reliant::classify(&check, &guide12)
                .unwrap()
                .is_self_reliant(),
            lo_first_answer::classify(&check).unwrap().is_self_reliant(),
        ];
        assert_eq!(got, self_reliant, "{shown}");
    }
}

/// 途中から始めて省略した Step は、題と「省略」の 1 行で本来の順に並ぶ。触れた後は普通の枠になる（#1108）。
#[test]
fn omitted_steps_are_one_line_in_order_until_touched() {
    let mut ir = session().ir().clone();
    ir.starts[0].node = "main/st-3".into();
    let (s, _) = Session::begun_at(ir, "s-1").unwrap();
    let touched = |uid: &str| ReviewStep {
        step: StepUid(uid.into()),
        inputs: Vec::new(),
        changes: Vec::new(),
        check: None,
    };
    let rows = |steps: Vec<ReviewStep>| {
        let all = render(&review_screen(Some(&s), Some(&Ok(steps)), true));
        let rows: Vec<_> = all.split("<section ").skip(1).map(str::to_owned).collect();
        rows
    };
    let omitted = |h: &str, title: &str| {
        assert!(h.contains(&format!("{title}<small>省略</small>")), "{h}");
        assert!(!h.contains("<dl>") && !h.contains("sh-review-mark"), "{h}");
    };

    let h = rows(vec![touched("main/st-3")]);
    assert_eq!(h.len(), 3, "{h:?}");
    omitted(&h[0], "ノートを作る");
    omitted(&h[1], "ノートの種類を選ぶ");
    assert!(h[2].contains("<dl>") && !h[2].contains("省略"), "{}", h[2]);
    let starts = h.iter().map(|x| x.contains("sh-review-start"));
    assert!(starts.eq([true, false, false]), "章の頭から見せる: {h:?}");

    let h = rows(vec![touched("main/st-3"), touched("main/st-2")]);
    assert_eq!(h.len(), 3, "{h:?}");
    omitted(&h[0], "ノートを作る");
    assert!(h.iter().skip(1).all(|x| !x.contains("省略")), "{h:?}");
}

#[test]
fn empty_frames_say_so_and_untrusted_text_is_escaped() {
    let mut s = step(
        CheckMethod::Answer,
        FirstAnswer::Correct,
        Reselection::None,
        0,
    );
    s.check = None;
    let h = html(s.clone());
    for want in ["入力なし", "変化なし", "確認なし"] {
        assert!(h.contains(want), "{want}: {h}");
    }

    let xss = "<img src=x onerror=1>";
    s.inputs = vec![
        ReviewInput {
            event: 0,
            input: Input::Text(xss.into()),
            label: None,
        },
        ReviewInput {
            event: 1,
            input: Input::Cancel,
            label: None,
        },
        ReviewInput {
            event: 2,
            input: Input::Choice("c-1".into()),
            label: None,
        },
    ];
    s.changes = vec![ReviewChange {
        path: "a".into(),
        before: element(xss, "未着手"),
        after: element(xss, "完了"),
    }];
    let h = html(s.clone());
    assert!(!h.contains("<img"), "{h}");
    assert!(h.contains("未着手 → 完了"), "{h}");
    let choice = r#"<span class="sh-review-name">選んだ答え: </span>c-1"#;
    assert!(h.contains(choice), "種類は読み上げにだけ出す: {h}");
    assert!(h.contains("<small>Step 1 / "), "章の ID は出さない: {h}");
    assert_eq!(h.matches("&lt;img").count(), 2, "{h}");

    let h = html_in(&session_with("card_list", "shown"), s);
    assert!(!h.contains("<img"), "{h}");
    assert_eq!(h.matches("&lt;img").count(), 3, "入力と前・後の題: {h}");
}

#[test]
fn toggle_and_esc_only_change_what_is_shown() {
    let mut h = host();
    let focus = focus_log(&mut h);
    h.update(HostAction::Engine(Op::Input(Input::Command(
        "/help".into(),
    ))));
    let state = h.model().session().unwrap().state().clone();
    let log = h.model().session().unwrap().log().len();
    let exported = h.export_live();
    assert!(matches!(exported, ExportGate::Ready(_)), "{exported:?}");
    let open = |h: &EngineHost| render_component_html(h).contains("review-step");
    assert!(!open(&h));
    h.update(HostAction::ToggleReview);
    assert!(open(&h));
    assert_eq!(h.export_live(), exported, "開いても履歴は変わらない");
    assert!(render_component_html(&h).contains("教材に戻る"));
    assert_eq!(a11y::check_no_undefined(&h.view()), Ok(()));
    assert_eq!(shell::check_no_undefined(&h.view()), Ok(()));

    h.update(EngineHost::decode_action("esc", "Escape").unwrap());
    assert!(!open(&h), "Esc は閉じるだけ");
    h.update(HostAction::ToggleReview);
    h.update(HostAction::ToggleReview);
    assert!(!open(&h));
    assert_eq!(*focus.borrow(), [false; 4], "開閉のたびに上部のボタンへ");
    let s = h.model().session().unwrap();
    assert_eq!((s.state(), s.log().len()), (&state, log));
    assert_eq!(h.export_live(), exported, "閉じても履歴は変わらない");
}

/// 最後の Step を達成した（章の終わりの）ホスト。次の章は無い。
fn ended_host() -> EngineHost {
    let s = session();
    let mut ir = s.ir().clone();
    let mut state = s.state().clone();
    let uid = state.run.current.clone().unwrap();
    for n in &mut ir.nodes {
        if n.uid == uid.0 {
            n.step.is_final = true;
        }
    }
    state.run.busy = None;
    let slice = state.run.slices.entry(uid.root()).or_default();
    slice.status.insert(uid, StepStatus::Achieved);
    EngineHost::with_session(Session::from_state(ir, state), standard_registry()).unwrap()
}

#[test]
fn chapter_end_button_opens_the_same_screen_and_returns_to_itself() {
    let press = || EngineHost::decode_action("review-chapter", "").unwrap();
    let open = |h: &EngineHost| render_component_html(h).contains("教材に戻る");
    assert!(EngineHost::decode_action("review-chapter", "x").is_none());

    let mut h = host();
    assert!(!render_component_html(&h).contains("この章を振り返る"));
    h.update(press());
    assert!(!open(&h), "章の終わりでなければ開かない");

    let mut h = ended_host();
    let focus = focus_log(&mut h);
    assert!(render_component_html(&h).contains("この章を振り返る"));
    let state = h.model().session().unwrap().state().clone();
    for close in [
        EngineHost::decode_action("esc", "Escape").unwrap(),
        HostAction::ToggleReview,
    ] {
        focus.borrow_mut().clear();
        h.update(press());
        assert!(open(&h));
        h.update(press());
        assert!(open(&h), "開いている間の再送は何もしない");
        h.update(close);
        assert!(!open(&h));
        assert_eq!(
            *focus.borrow(),
            [false, true],
            "開いたら上部、閉じたら章の終わりへ"
        );
    }
    assert_eq!(h.model().session().unwrap().state(), &state);

    h.update(HostAction::ToggleReview);
    assert!(!render_component_html(&h).contains("sh-review-start"));
}

/// 周の始まりが 5 周ぶんある教材。どの章にも同じ学習目標の確認が 1 つある。
fn five_rounds() -> (Session, Vec<ReviewStep>) {
    let base = session();
    let mut ir = base.ir().clone();
    let node = ir.nodes.swap_remove(0);
    let confirm = serde_json::json!({ "kind": "answer" });
    let at = |i: usize| (format!("main/s{i}"), format!("ch-{i}"));
    ir.nodes = (1..=5)
        .map(|i| {
            let mut n = node.clone();
            (n.uid, n.unit) = at(i);
            n.step.lo = ["LO-1", "LO-<b>"].map(String::from).into();
            n.step.confirm = Some(confirm.clone());
            n
        })
        .collect();
    ir.pack.round_starts = (2..=5).map(|i| at(i).1).collect();
    ir.pack.lo_titles = [("LO-1".to_owned(), "変化を見つける".to_owned())].into();
    let (correct, wrong) = (FirstAnswer::Correct, FirstAnswer::Wrong);
    let marks = [
        (1, wrong, Reselection::NotCorrect),
        (2, wrong, Reselection::Correct),
        (4, FirstAnswer::Unanswered, Reselection::None),
        (5, correct, Reselection::None),
    ];
    let steps = marks.map(|(i, first, re)| {
        let mut s = step(CheckMethod::Answer, first, re, 0);
        s.step = StepUid(at(i).0);
        s
    });
    let state = base.state().clone();
    (Session::from_state(ir, state), steps.into())
}

/// 学習目標を行、周を列にした表に、読み上げの名前つきのマークが並び、触れた周だけが押せる（#1102）。
#[test]
fn rounds_table_has_named_marks_that_open_the_touched_steps() {
    let (s, steps) = five_rounds();
    let view = review_screen(Some(&s), Some(&Ok(steps.clone())), false);
    assert_eq!(a11y::check_no_undefined(&view), Ok(()));
    let h = render(&view);
    let (table, rest) = h.split_once("</table>").unwrap();
    assert!(table.contains(r#"data-rounds="5""#), "{h}");
    assert_eq!(rest.matches("<section").count(), steps.len(), "{h}");
    let row = table.split("<tr>").nth(2).unwrap();
    let names: Vec<_> = row
        .split(r#"<span class="sh-review-name">"#)
        .skip(1)
        .map(|part| part.split_once('<').unwrap().0)
        .collect();
    assert_eq!(
        names,
        [
            "変化を見つける、1 周目、まだ",
            "変化を見つける、2 周目、選び直して正解",
            "変化を見つける、4 周目、未回答",
            "変化を見つける、5 周目、1 回で正解",
        ]
    );
    assert_eq!(row.matches("記録なし").count(), 1, "触れていない 3 周目");
    assert_eq!(row.matches("<summary>").count(), 4, "{row}");
    assert_eq!(row.matches("<dt>左の変化</dt>").count(), 4, "{row}");
    assert!(
        table.contains("LO-&lt;b&gt;") && !table.contains("<b>"),
        "{h}"
    );

    let mut ir = s.ir().clone();
    ir.pack.round_starts.clear();
    let s = Session::from_state(ir, s.state().clone());
    let h = render(&review_screen(Some(&s), Some(&Ok(steps)), false));
    assert!(
        !h.contains("<table"),
        "周の始まりが無い教材では出さない: {h}"
    );
}

/// 途中から始めて飛ばした確認は、前の章の確認も含めて、同じ周の結果に数えない（#2399）。
#[test]
fn omitted_checks_do_not_change_the_mark_of_the_round() {
    let mut ir = session().ir().clone();
    ir.pack.round_starts = ["ch-next".to_owned()].into();
    for n in &mut ir.nodes {
        n.step.lo = vec!["LO-1".into()];
        n.step.confirm = Some(serde_json::json!({ "kind": "answer" }));
    }
    let mut touched = step(
        CheckMethod::Answer,
        FirstAnswer::Correct,
        Reselection::None,
        0,
    );
    touched.step = StepUid("main/st-3".into());
    // 章の途中から・先頭から・次の章の頭から始める。
    for (start, next_chapter, want) in [
        ("main/st-3", false, "1 回で正解"),
        ("main/st-1", false, "まだ"),
        ("main/st-3", true, "1 回で正解"),
        ("main/st-1", true, "まだ"),
    ] {
        ir.starts[0].node = start.into();
        if next_chapter {
            let last = ir.nodes.iter_mut().find(|n| n.uid == "main/st-3").unwrap();
            last.unit = "ch-later".into();
        }
        let (s, _) = Session::begun_at(ir.clone(), "s-1").unwrap();
        let h = render(&review_screen(
            Some(&s),
            Some(&Ok(vec![touched.clone()])),
            false,
        ));
        assert!(h.contains(&format!("LO-1、1 周目、{want}")), "{start}: {h}");
    }
}

/// 展開した確認も、記録の始まりより前なら数えない。始まりより後と、先頭から始めたときは数える（#2402）。
#[test]
fn expanded_checks_before_the_start_do_not_change_the_mark_of_the_round() {
    let pack = "module-reuse-rounds/test-data/pack";
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata");
    let mut ir = load_ir(&compile_dir(&dir.join(pack)).unwrap()).unwrap();
    ir.pack.round_starts = ["ch-round2".to_owned()].into();
    let mut touched = step(
        CheckMethod::Answer,
        FirstAnswer::Correct,
        Reselection::None,
        0,
    );
    touched.step = StepUid("issue-to-merge@round1/st-6-1".into());
    for (start, other, want) in [
        ("main/r1-impl", "idea-cycle@round1/st-2-1", "1 回で正解"),
        (
            "issue-to-merge@round1/st-6-1",
            "idea-cycle@round1/st-2-1",
            "1 回で正解",
        ),
        ("main/r1-impl", "issue-to-merge@round1/st-7-1", "まだ"),
        ("main/r1-idea", "idea-cycle@round1/st-2-1", "まだ"),
    ] {
        for n in &mut ir.nodes {
            n.step.lo.clear();
            if n.uid == other || n.uid == touched.step.0 {
                n.step.lo = vec!["LO-X".into()];
                n.step.confirm = Some(serde_json::json!({ "kind": "answer" }));
            }
        }
        let first = ir.starts.iter_mut().find(|s| s.id == "s-r1").unwrap();
        first.node = start.into();
        let (s, _) = Session::begun_at(ir.clone(), "s-r1").unwrap();
        let steps = Ok(vec![touched.clone()]);
        let h = render(&review_screen(Some(&s), Some(&steps), false));
        let want = format!("LO-X、1 周目、{want}");
        assert!(h.contains(&want), "{start} {other}: {want}");
    }
}

#[test]
fn a_record_begun_in_a_later_chapter_says_there_is_nothing_earlier() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/ch0_3/ir.json");
    let mut ir: Ir = load_ir(&std::fs::read(path).unwrap()).unwrap();
    let mut add = |id: &str, node: &str| {
        let mut start = ir.starts[0].clone();
        start.id = id.into();
        start.node = node.into();
        start.requires = None;
        start.effects.clear();
        ir.starts.push(start);
    };
    add("first", "main/st-0-1");
    add("first-midway", "main/st-0-2a");
    add("later", "main/st-1-1");
    let said = |s: &Session| {
        let one = step(
            CheckMethod::Approve,
            FirstAnswer::Correct,
            Reselection::None,
            0,
        );
        render(&review_screen(Some(s), Some(&Ok(vec![one])), false))
            .contains("これより前の記録はありません")
    };
    for (id, want) in [("first", false), ("first-midway", false), ("later", true)] {
        let (mut s, _) = Session::begun_at(ir.clone(), id).unwrap();
        assert_eq!(said(&s), want, "{id}");
        // 次の章へ進んでも、記録の始まりは変わらない。
        s.apply(Op::Control(Control::Begin("later".into())));
        assert_eq!(said(&s), want, "{id} の後に次の章");
    }
}
