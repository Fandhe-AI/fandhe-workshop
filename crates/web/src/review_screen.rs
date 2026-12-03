//! 復習画面（REVIEW-13。#1096）。受講者が触れた Step ごとに、入力・左の変化・確認結果の 3 つの枠を並べる。
//!
//! 呼び出し元は `host::EngineHost` だけで、開いた時点の `review_content` の結果を受けて描く。点数・合否は出さない。
//! 開く操作は、上部（[`ACTION_TOGGLE_REVIEW`]。`shell_frame::top_place_list`）と章の終わり（[`ACTION_REVIEW_CHAPTER`]。
//! `next_chapter::next_chapter_list`）に置く。開く画面は同じで、教材の画面は `static/app.css` が隠す。
//! 教材・受講者の文字列は未信頼の値なので、文字ノードにだけ入れる（SAFE-11）。

use std::collections::BTreeSet;

use fandhe_frontend_core::{el, text, Node};
use fandhe_workshop_contract::lo_check::{CheckMethod, LoCheckRecord};
use fandhe_workshop_core::history_replay::ReplayError;
use fandhe_workshop_core::input::Input;
use fandhe_workshop_core::lo_first_answer::{classify, FirstAnswerOutcome};
use fandhe_workshop_core::projection::ReviewChange;
use fandhe_workshop_core::review_content::{ReviewInput, ReviewStep};
use fandhe_workshop_core::Session;

use crate::list_policy::keyed_view_or_notice;
use crate::log_lines::{ui_labels, UI_PREFIX};
use crate::parts::{FieldKind, PartField};
use crate::product_rows::read_cell;
use crate::shell_frame::position_label;
use crate::terminal_area::decision_word;
use crate::top_position::top_position;

/// 復習画面の開閉の action の名前。payload は空だけを受ける。
pub const ACTION_TOGGLE_REVIEW: &str = "toggle-review";

/// 章の終わりから復習画面を開く action の名前。payload は空だけを受ける。
pub const ACTION_REVIEW_CHAPTER: &str = "review-chapter";

/// 章の終わりのボタンの `data-testid`（0 か 1 個）。
pub const REVIEW_CHAPTER_TESTID: &str = "review-chapter";

/// 章の終わりのボタンの文言。
pub const REVIEW_CHAPTER_LABEL: &str = "この章を振り返る";

/// 復習画面の keyed list の field。閉じている間は項目 0 件で描く。
pub const REVIEW_SCREEN_FIELD: PartField = PartField {
    name: "review_screen",
    kind: FieldKind::KeyedList,
};

/// 復習画面の `data-testid`。
pub const SCREEN_TESTID: &str = "review-screen";

/// Step 1 つの `data-testid`。
pub const STEP_TESTID: &str = "review-step";

/// 復習画面の CSS クラス。`static/app.css` の同名のクラスと一致させる。
pub const SCREEN_CLASS: &str = "sh-review";

/// 開いたときに見せ始める Step の CSS クラス（`scroll-initial-target`）。`static/app.css` の同名のクラスと一致させる。
pub const START_CLASS: &str = "sh-review-start";

/// 確認結果のマークと読み。一覧（凡例）もこの順に出す。
const MARKS: [(&str, &str); 4] = [
    ("◎", "1 回目で正解"),
    ("○", "選び直して正解"),
    ("△", "まだ正解していない"),
    ("−", "未回答"),
];

/// 確認結果 1 件。承認だけの Step は正誤を問わないので「確認なし」にする。
fn check_node(check: Option<&LoCheckRecord>) -> Node {
    let Some(c) = check.filter(|c| c.method != CheckMethod::Approve) else {
        return text("確認なし");
    };
    match classify(c) {
        Ok(FirstAnswerOutcome::SelfReliant) => mark_node(MARKS[0]),
        Ok(FirstAnswerOutcome::Reselected { .. }) => mark_node(MARKS[1]),
        Ok(FirstAnswerOutcome::NotCorrect) => mark_node(MARKS[2]),
        Ok(FirstAnswerOutcome::Unanswered) => mark_node(MARKS[3]),
        Err(_) => text("表示できません"),
    }
}

fn mark_node((glyph, word): (&str, &str)) -> Node {
    el(
        "span",
        vec![("class", "sh-review-mark")],
        vec![el("span", vec![], vec![text(glyph)]), text(word)],
    )
}

/// 送った入力の文字。取り消し（Esc）は出さない。
fn input_text(i: &ReviewInput, ui_label: Option<&str>) -> Option<String> {
    let named = |id: &str| i.label.clone().unwrap_or_else(|| id.to_owned());
    Some(match &i.input {
        Input::Command(s) | Input::Text(s) => s.clone(),
        Input::Choice(id) => format!("選んだ答え: {}", named(id)),
        Input::Ui { path, .. } => format!("{UI_PREFIX}{}", ui_label.unwrap_or(path)),
        Input::Approval { decision, target } => match target {
            Some(t) => format!("{}（{}）", decision_word(*decision), named(t)),
            None => decision_word(*decision).to_owned(),
        },
        _ => return None,
    })
}

/// 変化 1 件の文字。状態・補足のうち変わった方を「前 → 後」で出す。
fn change_text(c: &ReviewChange) -> String {
    let before = read_cell(&c.path, c.before.as_ref());
    let after = read_cell(&c.path, c.after.as_ref());
    let label = if c.after.is_some() {
        &after.label
    } else {
        &before.label
    };
    let word = |s: &str| if s.is_empty() { "なし" } else { s }.to_owned();
    let diff = [
        (&before.state, &after.state),
        (&before.detail, &after.detail),
    ]
    .into_iter()
    .find(|(b, a)| b != a)
    .map(|(b, a)| format!("{} → {}", word(b), word(a)));
    let what = diff.unwrap_or_else(|| {
        match (&c.before, &c.after) {
            (None, _) => "追加",
            (_, None) => "削除",
            _ => "内容を変更",
        }
        .to_owned()
    });
    format!("{label}: {what}")
}

/// 枠 1 つ。`lines` が空なら `empty` の文字を出す。
fn frame(name: &str, mut lines: Vec<Node>, empty: &str) -> Node {
    if lines.is_empty() {
        lines.push(text(empty));
    }
    let mut children = vec![el("dt", vec![], vec![text(name)])];
    children.extend(lines.into_iter().map(|n| el("dd", vec![], vec![n])));
    el("div", vec![], children)
}

fn step_node(s: &Session, step: &ReviewStep, start: bool) -> Node {
    let wanted: BTreeSet<u32> = step.inputs.iter().map(|i| i.event).collect();
    let labels = ui_labels(s.log(), &wanted);
    let inputs = step
        .inputs
        .iter()
        .filter_map(|i| input_text(i, labels.get(&i.event).copied()))
        .map(text)
        .collect();
    let changes = step.changes.iter().map(|c| text(change_text(c))).collect();
    let mut check = vec![check_node(step.check.as_ref())];
    if let Some(c) = step.check.as_ref().filter(|c| c.max_hint > 0) {
        let hint = format!("ヒント {} 段", c.max_hint);
        check.push(el("small", vec![], vec![text(hint)]));
    }
    let uid = step.step.0.as_str();
    let title = s
        .ir()
        .nodes
        .iter()
        .find(|n| n.uid == uid)
        .map_or(uid, |n| n.step.title.as_str());
    let mut heading = vec![text(title)];
    if let Some((chapter, p)) = top_position(s.ir(), uid) {
        heading.push(el("small", vec![], vec![text(position_label(&chapter, p))]));
    }
    el(
        "section",
        vec![
            ("data-testid", STEP_TESTID),
            ("class", if start { START_CLASS } else { "" }),
        ],
        vec![
            el("h3", vec![], heading),
            el(
                "dl",
                vec![],
                vec![
                    frame("入力", inputs, "入力なし"),
                    frame("左の変化", changes, "変化なし"),
                    frame("確認結果", check, ""),
                ],
            ),
        ],
    )
}

/// 今の章の最初の項目の位置。
fn chapter_start(s: &Session, steps: &[ReviewStep]) -> Option<usize> {
    let chapter = |uid: &str| top_position(s.ir(), uid).map(|(c, _)| c);
    let now = chapter(&s.state().run.current.as_ref()?.0)?;
    steps
        .iter()
        .position(|x| chapter(&x.step.0).as_ref() == Some(&now))
}

/// 復習画面。`content` が `None`（閉じている）なら項目 0 件の入れ物だけを描く。
/// `from_chapter_end` なら、今の章の最初の Step が見える位置から始める。
pub fn review_screen(
    session: Option<&Session>,
    content: Option<&Result<Vec<ReviewStep>, ReplayError>>,
    from_chapter_end: bool,
) -> Node {
    let mut items = Vec::new();
    if let (Some(s), Some(content)) = (session, content) {
        let mut body = vec![el("h2", vec![], vec![text("復習")])];
        match content {
            Ok(steps) if !steps.is_empty() => {
                body.push(el(
                    "p",
                    vec![("class", "sh-review-legend")],
                    MARKS.into_iter().map(mark_node).collect(),
                ));
                let start = from_chapter_end.then(|| chapter_start(s, steps)).flatten();
                body.extend(
                    steps
                        .iter()
                        .enumerate()
                        .map(|(i, step)| step_node(s, step, start == Some(i))),
                );
            }
            Ok(_) => body.push(el(
                "p",
                vec![],
                vec![text(
                    "まだ振り返る Step がありません。教材に戻って進めてください。",
                )],
            )),
            Err(_) => body.push(el("p", vec![], vec![text("復習を表示できませんでした。")])),
        }
        // この項目がスクロールの入れ物になる。キーボードでも送れるように Tab で入れる。
        let body = el("div", vec![("tabindex", "0")], body);
        items.push(("body".to_owned(), body));
    }
    keyed_view_or_notice(
        "div",
        vec![("data-testid", SCREEN_TESTID), ("class", SCREEN_CLASS)],
        &REVIEW_SCREEN_FIELD,
        items,
    )
}
