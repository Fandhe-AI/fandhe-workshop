//! 右のログの行のモデルと描画（TASK-434 1/2）。行の構造は `terminal_area`（TASK-431、版 1）に準拠する。
//!
//! 呼び出し元は `engine_parts` の `LogPart`（TASK-343 の `DisplayPart`）で、イベント 1 件を
//! [`line_from_event`] で行に写し、[`line_node`] で `li` に描く。一覧にする [`log_list_node`] は
//! `list_policy::keyed_view` を通す薄い包みで、適合試験と後続のタスクが使う。
//! 本文・理由・段階の名前・対象などの文字列は受講者・教材に由来する信頼できない値で、
//! `learner_text::learner_part` の文字ノードだけで描く。属性値には enum の固定の語と 10 進の数字だけを入れる
//! （SAFE-11。HTML 風の文字列が要素にならないことは `tests/log_lines_contract.rs` が木の上で確かめる）。
//!
//! 遷移の上限で止めた理由の行（`limit`。SAFE-34・D-45・TASK-160 2/3）は、専用の `TransitionLimitReached` 1 件を
//! 見出しと本文の 1 行に写す。個々の着地（`ModuleEntered`・`ModuleExited`・`Transitioned`）は行にしない。これが
//! 「同じ遷移の行を上限まで並べず、まとめて表示する」の実体で、`tests/log_lines_contract.rs` が固定する。
//! それらを行にする後続のタスクは、まとめの規則を一緒に持ち込む。
//!
//! 結線の範囲: `InputReceived`（`received`）・`Progress`（`progress`）・`Stopped`（`stopped`）・`Reloaded`（`reloaded`。TASK-322）と、
//! 拒否の `Judged`（`rejected`。TASK-437 1/2）・問い返しの `Judged`（`clarified`。TASK-437 2/2）。理由・問いは、IR の文面の ID の解決と実行時の値の差し込みを
//! 済ませた文面（`host::HostModel::judged_text`）を呼び出し側が渡す。ここでは文面を作らず、渡されなければ
//! 行にしない（fail-closed）。
//! 画面操作の受付の行（`Input::Ui`）の文言は `選んだ行: {題}`（#2287）。題はイベント列から [`ui_labels`] が引き、
//! ビューの ID と経路は出さない。選択肢と「直す」の対象も ID でなく表示名を出す（呼び出し側が渡す）。
//! 承認の操作の行の文言は `承認の操作: {語}（対象: {対象}）`（対象なしは括弧なし。TASK-447 2/2）。
//! 応答の行（`response`）は、自然文の受付の注記（`free_text_unjudged`。EXT-3・TASK-185 2/2）だけを結線する。
//! 内容の良し悪しは判定せず、自己確認の観点の文面と次の行動を出す。文面は拒否と同じく呼び出し側が渡し、渡されなければ
//! 行にしない（fail-closed）。受付の注記が無い受付（`Accepted(None)`）は行にしない。
//!
//! 親の識別子 `log-list` は引き継がない。`hello.rs` の送信済みの一覧が使っており、ブラウザ試験が数えているため、
//! `LogPart` の親は仮の `part-log-list` のままにする。引き継ぎ（hello の一覧の退役と `part-log*` の仮の識別子の
//! 撤去）は TASK-517（配置）で行う。TASK-438 では引き継がない。配信設定には教材（IR）が無く、エンジンのログが空に
//! なるため、`log-list` を数える配信設定の試験が壊れる。画面からの送信は TASK-438 の結線で `received` の行に出る。適合は、`log-list` の親に載せ替えた木で
//! `terminal_area::check_area` が確かめる。
//!
//! 世代は 10 進の数字で出す。`terminal_area` は 18 桁までを受け付ける。

use std::collections::{BTreeMap, BTreeSet};

use fandhe_frontend_core::{el, text, Node};
use fandhe_workshop_contract::judgment::{Judgment, NextAction, RejectCategory};
use fandhe_workshop_contract::limits::MAX_CHECKPOINTS;
use fandhe_workshop_core::event::{ControlKind, Event, RefuseReason};
use fandhe_workshop_core::input::{Decision, Input};
use fandhe_workshop_core::world::Element;

use crate::learner_text::learner_part;
use crate::list_policy::{keyed_view, ListError};
use crate::parts::PartField;
use crate::row_title::row_label;
use crate::terminal_area::{
    decision_value, decision_word, InputMethod, LineKind, CATEGORY_ATTR, DECISION_ATTR, GEN_ATTR,
    INDEX_ATTR, INPUT_ATTR, KIND_ATTR, LINE_BODY_TESTID, LINE_DECISION_TESTID, LINE_HEADING_TESTID,
    LINE_NEXT_ACTION_TESTID, LINE_QUESTION_TESTID, LINE_REASON_TESTID, LINE_STAGE_TESTID,
    LINE_TARGET_TESTID, TOTAL_ATTR,
};

/// 停止の行の固定の文言。行の文言は TASK-434 の持ち分で、教材の値は含めない。
pub const STOPPED_TEXT: &str = "停止しました";

/// 再読み込みの行の固定の文言（SAVE-6・D-57）。決まっているのは「再読み込みしました」の趣旨だけで、
/// 言い回しは未決。変えるときはこの定数だけを直す。教材・受講者の値は含めない。
pub const RELOADED_TEXT: &str = "再読み込みしました";

/// 遷移の上限で止めた行の見出し（SAFE-34）。教材の定義の誤りではなく、実行時の上限であることを示す。
/// 文言は決定（D-45）に記録が無く、エンジンの側の仮置き。変えるときはこの 3 つの定数だけを直す。
/// 教材・受講者の値は含めない固定の文言で、数は着地の回数（`u32`）を 10 進で区切ったものだけである。
pub const LIMIT_HEADING: &str = "実行時の上限で止めました";

/// 上限の行の本文で、数の前に置く固定の文言。
pub const LIMIT_BODY_BEFORE: &str = "1 回の操作で起きる内部の遷移が上限の ";

/// 上限の行の本文で、数の後に置く固定の文言。
pub const LIMIT_BODY_AFTER: &str = " 回に達したため、実行を止めました。教材の定義の誤りではなく、実行時の上限です。同じ遷移の行は表示せず、この 1 行にまとめています。";

/// チェックポイントの数が上限に達したため保存しなかった行の見出し（SAVE-31。TASK-339 2/2）。手動の保存の拒否と、
/// 章の終わりの自動保存の見送りの両方に使う（文面は分けない）。文言は仮置きで、変えるときはこの 3 つの定数だけを直す。
/// 教材・受講者の値は含めない固定の文言で、数はエンジンの定数 [`MAX_CHECKPOINTS`] だけである。
pub const CHECKPOINT_LIMIT_HEADING_BEFORE: &str = "チェックポイントの数が上限の ";

/// 上限の行の見出しで、数の後に置く固定の文言。
pub const CHECKPOINT_LIMIT_HEADING_AFTER: &str = " 件に達したため、保存しませんでした";

/// 上限の行の本文。今までのチェックポイントが残ることと、進行の保存が続くことを示す（次の行動）。
pub const CHECKPOINT_LIMIT_BODY: &str =
    "今までのチェックポイントは残ります。進行の保存は続きます。";

/// チェックポイントの上限の行の見出し。
pub fn checkpoint_limit_heading() -> String {
    format!("{CHECKPOINT_LIMIT_HEADING_BEFORE}{MAX_CHECKPOINTS}{CHECKPOINT_LIMIT_HEADING_AFTER}")
}

/// 数を 3 桁ごとに `,` で区切った 10 進の文字列にする（`1000` は `1,000`）。
pub fn group_digits(n: u32) -> String {
    let digits = n.to_string();
    let len = digits.len();
    let mut out = String::with_capacity(len + len / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (len - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// 上限の行の本文。
pub fn limit_body(landings: u32) -> String {
    format!(
        "{LIMIT_BODY_BEFORE}{}{LIMIT_BODY_AFTER}",
        group_digits(landings)
    )
}

/// 画面操作の受付の行の接頭辞（#2287）。文言は `選んだ行: {題}`。教材・受講者の値は含めない固定の文言。
pub const UI_PREFIX: &str = "選んだ行: ";

/// 承認の操作の行の接頭辞（TERM-27。TASK-447 2/2）。文言は `承認の操作: {語}（対象: {対象}）`。
/// 教材・受講者の値は含めない固定の文言で、変えるときはこの 3 つの定数だけを直す。
pub const APPROVAL_PREFIX: &str = "承認の操作: ";

/// 承認の操作の行で、対象の前に置く固定の文言。対象が無い行には出さない。
pub const APPROVAL_TARGET_OPEN: &str = "（対象: ";

/// 承認の操作の行で、対象の後に置く固定の文言。対象が無い行には出さない。
pub const APPROVAL_TARGET_CLOSE: &str = "）";

/// ログの 1 行。種類ごとに、TASK-431 が定める部品だけを持つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LogLine {
    /// 承認以外の入力の記録。
    Received {
        /// 入力の種類（`Approval` 以外）。
        method: InputMethod,
        /// 入力の本文。
        body: String,
    },
    /// 承認の操作の記録（`received` と `data-input="approval"`）。
    Approval {
        /// 承認の 3 値。
        decision: Decision,
        /// 対象。
        target: Option<String>,
    },
    /// 応答。
    Response {
        /// 本文。
        body: String,
        /// 次の行動。
        next_action: Option<NextAction>,
    },
    /// 拒否の理由と次の行動。
    Rejected {
        /// 拒否の分類。
        category: RejectCategory,
        /// 理由。
        reason: String,
        /// 次の行動（空を作れない型）。
        next_action: NextAction,
    },
    /// 問い返し。
    Clarified {
        /// 問い。
        question: String,
        /// 次の行動（空を作れない型）。
        next_action: NextAction,
    },
    /// 処理中の段階。
    Progress {
        /// 進行の名前。
        stage: String,
        /// 何番目か（0 始まり）。
        index: u32,
        /// 総数。`index < total` でなければ行にしない。
        total: u32,
    },
    /// 停止。
    Stopped,
    /// 再読み込みの告知。
    Reloaded,
    /// 遷移の上限で止めた理由の見出しと、まとめた遷移の回数（SAFE-34）。
    Limit {
        /// 止めるまでに数えた着地の回数。
        landings: u32,
    },
    /// チェックポイントの数の上限で保存しなかった行（SAVE-31）。固定の文言だけで描く。
    CheckpointLimit,
}

impl LogLine {
    /// 行の種類。承認の記録は `Received`。
    pub fn kind(&self) -> LineKind {
        match self {
            LogLine::Received { .. } | LogLine::Approval { .. } => LineKind::Received,
            LogLine::Response { .. } => LineKind::Response,
            LogLine::Rejected { .. } => LineKind::Rejected,
            LogLine::Clarified { .. } => LineKind::Clarified,
            LogLine::Progress { .. } => LineKind::Progress,
            LogLine::Stopped => LineKind::Stopped,
            LogLine::Reloaded => LineKind::Reloaded,
            LogLine::Limit { .. } => LineKind::Limit,
            LogLine::CheckpointLimit => LineKind::CheckpointLimit,
        }
    }
}

/// イベントを行に写す。行にしないイベント（と、契約に違反する進行）は `None`。
///
/// `text` は、そのイベントの拒否の理由・問い返しの問いとして core が充填した文面（`HostModel::judged_text`）。
/// 拒否・問い返しの `Judged` は `text` が空白だけでないときだけ行にする（理由・問いの無い行を出さない）。
/// 受付（`InputReceived`）では、`text` は表示名で、無ければ内部の値に倒す。画面操作（`Input::Ui`）は押した行の題
/// （[`ui_labels`]）、選択肢と「直す」の対象は宣言の表示名（core の `Session::input_label`。呼び出し側の `LogPart` が
/// 引いて渡す）。他の受付は読まない。
///
/// `Event` は `non_exhaustive` のため、足された種類は `None` に倒す（行を黙って捏造しない）。
pub fn line_from_event(event: &Event, text: Option<&str>) -> Option<LogLine> {
    match event {
        Event::Judged {
            judgment: Judgment::Rejected(r),
            ..
        } => {
            let reason = text.filter(|t| !t.trim().is_empty())?;
            Some(LogLine::Rejected {
                category: r.category,
                reason: reason.to_owned(),
                next_action: r.next_action.clone(),
            })
        }
        Event::Judged {
            judgment: Judgment::Clarified(c),
            ..
        } => {
            let question = text.filter(|t| !t.trim().is_empty())?;
            Some(LogLine::Clarified {
                question: question.to_owned(),
                next_action: c.next_action.clone(),
            })
        }
        Event::Judged {
            judgment: Judgment::Accepted(Some(n)),
            ..
        } => {
            let body = text.filter(|t| !t.trim().is_empty())?;
            Some(LogLine::Response {
                body: body.to_owned(),
                next_action: Some(n.next_action.clone()),
            })
        }
        Event::InputReceived { input, .. } => {
            let method = InputMethod::from_input(input)?;
            Some(match input {
                // 選択肢・「直す」の対象は ID でなく表示名を出す（#2515）。引けなければ ID に倒す。
                Input::Approval { decision, target } => LogLine::Approval {
                    decision: *decision,
                    target: target.as_ref().map(|t| shown_or(text, t)),
                },
                Input::Choice(id) => LogLine::Received {
                    method,
                    body: shown_or(text, id),
                },
                Input::Command(s) | Input::Text(s) => LogLine::Received {
                    method,
                    body: s.clone(),
                },
                // 内部の ID（ビューと経路）は出さず、押した時点の行の題を出す（#2287）。
                Input::Ui { path, .. } => LogLine::Received {
                    method,
                    body: shown_or(text, path),
                },
                _ => return None,
            })
        }
        Event::Progress {
            name, index, total, ..
        } if index < total => Some(LogLine::Progress {
            stage: name.clone(),
            index: *index,
            total: *total,
        }),
        Event::Stopped { .. } => Some(LogLine::Stopped),
        Event::Reloaded { .. } => Some(LogLine::Reloaded),
        Event::TransitionLimitReached { landings, .. } => Some(LogLine::Limit {
            landings: *landings,
        }),
        e if is_checkpoint_limit(e) => Some(LogLine::CheckpointLimit),
        _ => None,
    }
}

/// 表示名が空白だけでなければそれを、無ければ `fallback`（内部の ID・経路）を返す。
fn shown_or(text: Option<&str>, fallback: &str) -> String {
    text.filter(|t| !t.trim().is_empty())
        .unwrap_or(fallback)
        .to_owned()
}

/// 保存の数の上限で断った（または自動保存を見送った）イベントか。ほかの `Refused` は行にしない。
fn is_checkpoint_limit(event: &Event) -> bool {
    matches!(
        event,
        Event::Refused {
            op: ControlKind::Save,
            reason: RefuseReason::CheckpointLimit,
            ..
        }
    )
}

/// `line_from_event(event, text)` が返す行の種類だけを、文字列を複製せずに返す。
///
/// 右のログが、畳まれて捨てる行の `LogLine` を作らずに行を数えるための判定である（TASK-232 2/3）。
/// 不変条件は `line_kind_from_event(e, t) == line_from_event(e, t).map(|l| l.kind())`。
/// `line_from_event` と同じ分岐を保つこと。片方を変えたら両方を変える（一致は `tests/log_kind_match.rs` が固定する）。
pub fn line_kind_from_event(event: &Event, text: Option<&str>) -> Option<LineKind> {
    let non_blank = || text.is_some_and(|t| !t.trim().is_empty());
    match event {
        Event::Judged {
            judgment: Judgment::Rejected(_),
            ..
        } => non_blank().then_some(LineKind::Rejected),
        Event::Judged {
            judgment: Judgment::Clarified(_),
            ..
        } => non_blank().then_some(LineKind::Clarified),
        Event::Judged {
            judgment: Judgment::Accepted(Some(_)),
            ..
        } => non_blank().then_some(LineKind::Response),
        Event::InputReceived { input, .. } => {
            InputMethod::from_input(input)?;
            match input {
                Input::Approval { .. }
                | Input::Command(_)
                | Input::Text(_)
                | Input::Choice(_)
                | Input::Ui { .. } => Some(LineKind::Received),
                _ => None,
            }
        }
        Event::Progress { index, total, .. } if index < total => Some(LineKind::Progress),
        Event::Stopped { .. } => Some(LineKind::Stopped),
        Event::Reloaded { .. } => Some(LineKind::Reloaded),
        Event::TransitionLimitReached { .. } => Some(LineKind::Limit),
        e if is_checkpoint_limit(e) => Some(LineKind::CheckpointLimit),
        _ => None,
    }
}

/// 画面操作の受付（`Input::Ui`）の位置ごとに、その受付の時点で経路にあった要素の題を引く（#2287）。
///
/// `wanted` は題の要る受付の位置。イベント列の `Changed` を先頭から 1 回だけたどって経路ごとの最後の要素を控え、
/// 題は `row_title::row_label` で引く。左の世界状態（`HostModel::world`）は読まない（右は左の状態を読まない。
/// `tests/pane_isolation.rs`）。受付の後に要素が変わっても、行は押した時点の題のまま変わらない。
pub fn ui_labels<'a>(events: &'a [Event], wanted: &BTreeSet<u32>) -> BTreeMap<u32, &'a str> {
    let mut out = BTreeMap::new();
    let Some(&last) = wanted.last() else {
        return out;
    };
    let mut latest: BTreeMap<&str, Option<&Element>> = BTreeMap::new();
    for (i, event) in (0u32..=last).zip(events) {
        match event {
            Event::Changed { path, after, .. } => {
                latest.insert(path.as_str(), after.as_ref());
            }
            Event::InputReceived {
                input: Input::Ui { path, .. },
                ..
            } if wanted.contains(&i) => {
                let element = latest.get(path.as_str()).copied().flatten();
                out.insert(i, row_label(path, element));
            }
            _ => {}
        }
    }
    out
}

/// 行 1 件を `li` に描く。契約に違反する行（`index >= total` の進行）は `None`。
pub fn line_node(generation: u64, line: &LogLine) -> Option<Node> {
    let gen = generation.to_string();
    let kind = line.kind().as_str();
    let mut attrs: Vec<(&str, &str)> = vec![(KIND_ATTR, kind), (GEN_ATTR, gen.as_str())];
    let index;
    let total;
    let mut children: Vec<Node> = Vec::new();
    match line {
        LogLine::Received { method, body } => {
            attrs.push((INPUT_ATTR, method.as_str()));
            if *method == InputMethod::Ui {
                children.push(text(UI_PREFIX));
            }
            children.push(learner_part(LINE_BODY_TESTID, body));
        }
        LogLine::Approval { decision, target } => {
            attrs.push((INPUT_ATTR, InputMethod::Approval.as_str()));
            // 固定の文言は文字ノードで前後に置き、観察点の span の文字と属性は変えない。
            // 対象は教材由来の値なので、文言と連結した 1 本の文字列にせず learner_part の文字ノードのままにする。
            children.push(text(APPROVAL_PREFIX));
            children.push(el(
                "span",
                vec![
                    ("data-testid", LINE_DECISION_TESTID),
                    (DECISION_ATTR, decision_value(*decision)),
                ],
                vec![text(decision_word(*decision))],
            ));
            if let Some(t) = target {
                children.push(text(APPROVAL_TARGET_OPEN));
                children.push(learner_part(LINE_TARGET_TESTID, t));
                children.push(text(APPROVAL_TARGET_CLOSE));
            }
        }
        LogLine::Response { body, next_action } => {
            children.push(learner_part(LINE_BODY_TESTID, body));
            if let Some(n) = next_action {
                children.push(learner_part(LINE_NEXT_ACTION_TESTID, n.as_str()));
            }
        }
        LogLine::Rejected {
            category,
            reason,
            next_action,
        } => {
            attrs.push((CATEGORY_ATTR, category.as_str()));
            children.push(learner_part(LINE_REASON_TESTID, reason));
            children.push(learner_part(LINE_NEXT_ACTION_TESTID, next_action.as_str()));
        }
        LogLine::Clarified {
            question,
            next_action,
        } => {
            children.push(learner_part(LINE_QUESTION_TESTID, question));
            children.push(learner_part(LINE_NEXT_ACTION_TESTID, next_action.as_str()));
        }
        LogLine::Progress {
            stage,
            index: i,
            total: t,
        } => {
            if i >= t {
                return None;
            }
            index = i.to_string();
            total = t.to_string();
            attrs.push((INDEX_ATTR, index.as_str()));
            attrs.push((TOTAL_ATTR, total.as_str()));
            children.push(learner_part(LINE_STAGE_TESTID, stage));
        }
        LogLine::Stopped => children.push(learner_part(LINE_BODY_TESTID, STOPPED_TEXT)),
        LogLine::Reloaded => children.push(learner_part(LINE_BODY_TESTID, RELOADED_TEXT)),
        LogLine::Limit { landings } => {
            children.push(learner_part(LINE_HEADING_TESTID, LIMIT_HEADING));
            children.push(learner_part(LINE_BODY_TESTID, &limit_body(*landings)));
        }
        LogLine::CheckpointLimit => {
            children.push(learner_part(
                LINE_HEADING_TESTID,
                &checkpoint_limit_heading(),
            ));
            children.push(learner_part(LINE_BODY_TESTID, CHECKPOINT_LIMIT_BODY));
        }
    }
    Some(el("li", attrs, children))
}

/// 行の `li` を keyed list の親に並べる。必ず `list_policy::keyed_view` を通す。
///
/// # Errors
///
/// 項目数の上限・キーの不正などは [`ListError`]。呼び出し側は握りつぶさず、固定の通知に倒す。
pub fn log_list_node(
    attrs: Vec<(&str, &str)>,
    field: &PartField,
    items: Vec<(String, Node)>,
) -> Result<Node, ListError> {
    keyed_view("ul", attrs, field, items)
}
