//! 右のログの画面操作の行と復習の一覧が、内部の ID（ビューの ID・経路）でなく行の題を出すことの試験（#2287・#2288）。
//!
//! 判定の範囲: 合成したイベント列（題つきの要素の追加 → その行を指す画面操作の受付 → 題の書き換え → 達成）から
//! ホストを描き、(1) ログの行が `選んだ行: {押した時点の題}` でビューの ID と経路を文字に出さない、
//! (2) 復習の一覧に見出しがあり、変化を題で出し経路は属性にだけ残す、(3) 題の無い要素は経路に倒す、を確かめる。
//! 限界: 実教材・ブラウザの DOM は見ない（画面は PR の撮影で確かめる）。題の規則そのもの（`title` 属性）は
//! `row_title` の仮置きで、確定は `docs/views.md` の未決の事項。
//! 試験では `unwrap` を使ってよい。

use std::collections::BTreeMap;
use std::path::PathBuf;

use fandhe_frontend_wasm_full::render_component_html;
use fandhe_workshop_contract::ir::Ir;
use fandhe_workshop_core::addr::{Generation, Stamp, StepUid};
use fandhe_workshop_core::event::{Cause, Event};
use fandhe_workshop_core::input::Input;
use fandhe_workshop_core::session::SessionState;
use fandhe_workshop_core::world::Element;
use fandhe_workshop_core::{load_ir, Session};
use fandhe_workshop_web::engine_parts::{standard_registry, REVIEW_HEADING};
use fandhe_workshop_web::host::EngineHost;
use fandhe_workshop_web::log_lines::UI_PREFIX;

const VIEW: &str = "v-pr-cards";

fn at() -> Stamp {
    Stamp {
        generation: Generation::INITIAL,
        step: StepUid("main/r0".to_owned()),
    }
}

fn element(title: Option<&str>) -> Element {
    let mut attrs = BTreeMap::new();
    if let Some(t) = title {
        attrs.insert("title".to_owned(), t.to_owned());
    }
    Element {
        attrs,
        ..Element::default()
    }
}

/// 経路 `path` に題 `title` の要素を置き、その行を指して受け付け、題を `later` に書き換えて達成したログのホスト。
fn host(path: &str, title: Option<&str>, later: Option<&str>) -> EngineHost {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata");
    let bytes =
        std::fs::read(root.join("engine-event-consistency/test-data/min-3step.json")).unwrap();
    let ir: Ir = load_ir(&bytes).unwrap();
    let sample: serde_json::Value =
        serde_json::from_slice(&std::fs::read(root.join("contract/event-sequence.json")).unwrap())
            .unwrap();
    let mut state: SessionState = serde_json::from_value(sample["initial"].clone()).unwrap();
    let before = element(title);
    state.log.extend([
        Event::Changed {
            at: at(),
            path: path.to_owned(),
            before: None,
            after: Some(before.clone()),
            cause: Cause::Input,
        },
        Event::InputReceived {
            at: at(),
            input: Input::Ui {
                view: VIEW.to_owned(),
                path: path.to_owned(),
            },
        },
        Event::Changed {
            at: at(),
            path: path.to_owned(),
            before: Some(before),
            after: Some(element(later)),
            cause: Cause::Input,
        },
        Event::Achieved {
            at: at(),
            explicit_skip: false,
        },
    ]);
    EngineHost::with_session(Session::from_state(ir, state), standard_registry()).unwrap()
}

/// `data-testid` が `id` の section の範囲。
fn section<'a>(html: &'a str, id: &str) -> &'a str {
    let start = html.find(&format!("data-testid=\"{id}\"")).unwrap();
    let rest = &html[start..];
    &rest[..rest.find("</section>").unwrap()]
}

#[test]
fn ログの画面操作の行は押した時点の題で出し_ビューの_id_と経路を出さない() {
    let html = render_component_html(&host("ui/help", Some("できること"), Some("後の題")));
    let log = section(&html, "part-log");
    assert!(
        log.contains(&format!(
            "{UI_PREFIX}<span data-testid=\"line-body\">できること</span>"
        )),
        "{log}"
    );
    assert!(!log.contains(VIEW), "ビューの ID が出た: {log}");
    assert!(!log.contains("ui/help"), "経路が出た: {log}");
    assert!(!log.contains("後の題"), "押した後の題が出た: {log}");
}

#[test]
fn 復習の一覧は見出しを持ち_変化を題で出して経路は属性にだけ残す() {
    let html = render_component_html(&host("ui/help", Some("できること"), Some("後の題")));
    let review = section(&html, "part-review");
    assert!(review.contains(REVIEW_HEADING), "見出しが無い: {review}");
    assert!(
        review.contains("<span data-change-path=\"ui/help\">後の題</span>"),
        "{review}"
    );
    assert!(!review.contains(">ui/help<"), "経路が文字で出た: {review}");
}

#[test]
fn 題の無い要素は経路に倒す() {
    let html = render_component_html(&host("ui/plain", None, None));
    let log = section(&html, "part-log");
    assert!(
        log.contains(&format!(
            "{UI_PREFIX}<span data-testid=\"line-body\">ui/plain</span>"
        )),
        "{log}"
    );
    assert!(!log.contains(VIEW), "{log}");
    let review = section(&html, "part-review");
    assert!(
        review.contains("<span data-change-path=\"ui/plain\">ui/plain</span>"),
        "{review}"
    );
}
