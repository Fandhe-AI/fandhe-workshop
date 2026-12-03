//! 復習画面と開閉のボタンの試験（REVIEW-13、#1096）。
//!
//! - 判定の範囲: 3 つの枠の文言（マーク・変化なし・確認なし・ヒント）、文字のエスケープ、開閉で状態とログが変わらないこと
//! - 限界: 履歴を開いて閉じることは `version_notice.rs`、中身の導出は `crates/core/tests/review_content.rs` が確かめる
//! - 範囲外: 見た目・幅・隠す範囲（`tools/browser/review-screen.test.mjs`）
//!
//! 試験では `unwrap` を使ってよい。

use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;

use fandhe_frontend_core::render;
use fandhe_frontend_wasm_full::render_component_html;
use fandhe_workshop_contract::ir::Ir;
use fandhe_workshop_contract::lo_check::{CheckMethod, FirstAnswer, LoCheckRecord, Reselection};
use fandhe_workshop_core::addr::StepUid;
use fandhe_workshop_core::input::{Input, Op};
use fandhe_workshop_core::projection::ReviewChange;
use fandhe_workshop_core::review_content::{ReviewInput, ReviewStep};
use fandhe_workshop_core::session::SessionState;
use fandhe_workshop_core::world::Element;
use fandhe_workshop_core::{load_ir, Session};
use fandhe_workshop_web::engine_parts::standard_registry;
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
    let node = review_screen(Some(&session()), Some(&Ok(vec![step])));
    let all = render(&node);
    all.split_once("<section").unwrap().1.to_owned()
}

#[test]
fn check_is_shown_as_mark_with_words_and_approval_is_not_a_check() {
    use CheckMethod::{Answer, Approve, PointAt};
    use FirstAnswer::{Correct, Unanswered, Wrong};
    for (s, want) in [
        (step(Answer, Correct, Reselection::None, 0), "1 回目で正解"),
        (
            step(PointAt, Wrong, Reselection::Correct, 0),
            "選び直して正解",
        ),
        (
            step(Answer, Wrong, Reselection::NotCorrect, 0),
            "まだ正解していない",
        ),
        (step(Answer, Unanswered, Reselection::None, 0), "未回答"),
        (step(Approve, Correct, Reselection::None, 0), "確認なし"),
    ] {
        let h = html(s);
        assert!(h.contains(want), "{want}: {h}");
        assert_eq!(h.contains("1 回目で正解"), want == "1 回目で正解", "{h}");
        assert!(!h.contains("ヒント"), "{h}");
    }
    let h = html(step(Approve, Correct, Reselection::None, 2));
    assert!(h.contains("確認なし") && h.contains("ヒント 2 段"), "{h}");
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
    let state = |v: &str| Element {
        fixture: None,
        attrs: [("title", xss), ("state", v)]
            .map(|(k, v)| (k.to_owned(), v.to_owned()))
            .into(),
    };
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
    ];
    s.changes = vec![ReviewChange {
        path: "a".into(),
        before: Some(state("未着手")),
        after: Some(state("完了")),
    }];
    let h = html(s);
    assert!(!h.contains("<img"), "{h}");
    assert!(h.contains("未着手 → 完了"), "{h}");
    assert_eq!(h.matches("&lt;img").count(), 2, "{h}");
}

#[test]
fn toggle_and_esc_only_change_what_is_shown() {
    let mut h = host();
    let focus = Rc::new(Cell::new(0));
    let c = Rc::clone(&focus);
    h.set_review_focus_request(Box::new(move || c.set(c.get() + 1)));
    h.update(HostAction::Engine(Op::Input(Input::Command(
        "/help".into(),
    ))));
    let state = h.model().session().unwrap().state().clone();
    let log = h.model().session().unwrap().log().len();
    let open = |h: &EngineHost| render_component_html(h).contains("review-step");
    assert!(!open(&h));
    h.update(HostAction::ToggleReview);
    assert!(open(&h));
    assert!(render_component_html(&h).contains("教材に戻る"));
    assert_eq!(a11y::check_no_undefined(&h.view()), Ok(()));
    assert_eq!(shell::check_no_undefined(&h.view()), Ok(()));

    h.update(EngineHost::decode_action("esc", "Escape").unwrap());
    assert!(!open(&h), "Esc は閉じるだけ");
    h.update(HostAction::ToggleReview);
    h.update(HostAction::ToggleReview);
    assert!(!open(&h));
    assert_eq!(focus.get(), 1, "フォーカスの戻しは Esc で閉じたときだけ");
    let s = h.model().session().unwrap();
    assert_eq!((s.state(), s.log().len()), (&state, log));
}
