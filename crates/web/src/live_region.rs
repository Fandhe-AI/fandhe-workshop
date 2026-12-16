//! 読み上げ用のライブの欄（`live-response`・`live-left`）の描画と、`live-response` の文の導出（A11Y-6。TASK-370 1/2）。
//!
//! 呼び出し元は `host::EngineHost` だけである。`view()` が [`live_nodes`] を root の直下に置き、`step_engine` が
//! 1 回の応答で伸びたログの行から [`response_summary`] を求めて [`LIVE_RESPONSE_FIELD`] を dirty に積む。
//! 要約は [`SUMMARY_MAX_CHARS`] 文字以内に切る（A11Y-15。D-123 の仮の決定）。全文は右のログに残る。
//! 「どの行が応答か」の判定は契約 `a11y::counts_for_live_response` に任せ、ここで種類を数え直さない。
//! 属性は `a11y::LIVE_REGION_ATTRS` を `view()` の直接の属性として付ける（束縛で aria を書かない。F-2）。
//! 欄は文字ノード 1 つだけを持ち、生の HTML の経路は使わない（SAFE-11）。
//! `live-left` の文は [`left_summary`] が導く（A11Y-8。TASK-370 2/2）。ある Step の間に左の成果物が 1 件以上
//! 変わったとき「「<題>」: 左の画面が N 件変わりました」を知らせる。件数の文で、変化の中身は含めない。
//! 変化の有無は契約 `a11y::live_left_should_update` に任せる。

use std::collections::{BTreeMap, BTreeSet};

use fandhe_frontend_core::{bind_text, Node};
use fandhe_workshop_contract::ir::Ir;
use fandhe_workshop_contract::judgment::NextAction;
use fandhe_workshop_contract::view_root::is_under;
use fandhe_workshop_core::addr::StepUid;
use fandhe_workshop_core::event::{Cause, Event};
use fandhe_workshop_core::projection::{Mark, ReviewItem};
use fandhe_workshop_core::world::Element;

use crate::a11y::{
    counts_for_live_response, live_left_should_update, LiveRegion, LIVE_REGION_ATTRS,
};
use crate::log_lines::{
    checkpoint_limit_heading, limit_body, LogLine, CHECKPOINT_LIMIT_BODY, LIMIT_HEADING,
    RELOADED_TEXT, STOPPED_TEXT,
};
use crate::parts::{FieldKind, PartField};

/// `live-response` の束縛点。値は「応答 N: 要約」で、応答ごとに N が 1 増える。
pub const LIVE_RESPONSE_FIELD: PartField = PartField {
    name: "live_response",
    kind: FieldKind::Bound,
};

/// `live-left` の束縛点。値は左の変化の要約で、変化が無い間は空（A11Y-8）。
pub const LIVE_LEFT_FIELD: PartField = PartField {
    name: "live_left",
    kind: FieldKind::Bound,
};

/// 欄の文の接頭辞（A11Y-15。D-123 の仮の決定で今の形のまま。変えるときはこの定数だけを直す）。
/// 通し番号を付けるのは、同じ拒否が続いても値が変わり、束縛点が確実に 1 回書くようにするため。
pub const RESPONSE_PREFIX: &str = "応答 ";

/// 応答の要約の長さの上限（文字〔Unicode のスカラー値〕の数。接頭辞「応答 N: 」は数えない）。
/// A11Y-15 の D-123 の仮の決定（2026-12-02。100 字前後）。全文は右のログに残る。
/// 人が VoiceOver で聞く確認（TASK-381）の後で見直す。
pub const SUMMARY_MAX_CHARS: usize = 100;

/// 文の切れ目で切れなかったときに末尾に付ける記号。
const ELLIPSIS: char = '…';

/// `live-left` の通し番号の接頭辞。`live-response` の「応答 N: 」と同じ理由で付ける。
const LEFT_PREFIX: &str = "左 ";

/// `live-left` の文の中間と末尾（A11Y-15。D-123 の仮の決定で今の形のまま。変えるときはこの 2 つだけを直す）。
const LEFT_MIDDLE: &str = "」: 左の画面が ";
const LEFT_SUFFIX: &str = " 件変わりました";

/// 視覚的にだけ隠す CSS のクラス名（`static/app.css`）。`hidden` は AX ツリーから消えるため使わない。
pub const VISUALLY_HIDDEN_CLASS: &str = "a11y-live";

/// 複数の行の要約を区切る語。
const LINE_SEPARATOR: &str = "／";

/// 欄の文。`seq` は 1 始まりの応答の通し番号。
pub fn response_text(seq: u64, summary: &str) -> String {
    format!("{RESPONSE_PREFIX}{seq}: {summary}")
}

fn join_parts(parts: &[&str]) -> String {
    parts
        .iter()
        .filter(|p| !p.trim().is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join(" ")
}

/// 1 行の要約。応答に数えない行（`received`・`progress`）は `None`。
pub fn line_summary(line: &LogLine) -> Option<String> {
    if !counts_for_live_response(line.kind().as_str()) {
        return None;
    }
    Some(match line {
        LogLine::Response { body, next_action } => {
            join_parts(&[body, next_action.as_ref().map_or("", NextAction::as_str)])
        }
        LogLine::Rejected {
            reason,
            next_action,
            ..
        } => join_parts(&[reason, next_action.as_str()]),
        LogLine::Clarified {
            question,
            next_action,
        } => join_parts(&[question, next_action.as_str()]),
        LogLine::Stopped => STOPPED_TEXT.to_owned(),
        LogLine::Reloaded => RELOADED_TEXT.to_owned(),
        LogLine::Limit { landings } => join_parts(&[LIMIT_HEADING, &limit_body(*landings)]),
        LogLine::CheckpointLimit => {
            join_parts(&[&checkpoint_limit_heading(), CHECKPOINT_LIMIT_BODY])
        }
        // 受領・承認・進捗は上で除外済み。到達しない分岐も数えない側に倒す。
        LogLine::Received { .. } | LogLine::Approval { .. } | LogLine::Progress { .. } => {
            return None
        }
    })
}

/// 1 回の応答で伸びたログの行から、欄の要約を求める。数える行が 0 件なら `None`（欄を触らない）。
/// 長さは [`clamp_summary`] で上限に収める。
pub fn response_summary(lines: &[LogLine]) -> Option<String> {
    let parts: Vec<String> = lines.iter().filter_map(line_summary).collect();
    (!parts.is_empty()).then(|| clamp_summary(parts.join(LINE_SEPARATOR)))
}

/// 要約を [`SUMMARY_MAX_CHARS`] 文字以内に収める（A11Y-15。D-123）。
///
/// 上限以内ならそのまま。超えたら、先頭の上限の文字の中で最後の「。」の直後で切る（教材の文面は「。」で文を
/// 区切るため、文の途中で切らない）。その「。」が上限の半分より前にしかない、または無いときは、上限より 1 文字
/// 少なく切って「…」を付ける（文の切れ目を探すために半分以上を捨てない）。
pub fn clamp_summary(summary: String) -> String {
    if summary.chars().count() <= SUMMARY_MAX_CHARS {
        return summary;
    }
    let head: String = summary.chars().take(SUMMARY_MAX_CHARS).collect();
    if let Some(i) = head.rfind('。') {
        let end = i + '。'.len_utf8();
        if head[..end].chars().count() >= SUMMARY_MAX_CHARS / 2 {
            return head[..end].to_owned();
        }
    }
    let mut cut: String = head.chars().take(SUMMARY_MAX_CHARS - 1).collect();
    cut.push(ELLIPSIS);
    cut
}

/// `live-left` の文。`title` は教材由来の未信頼の文字列で、文字ノードとしてだけ出す（SAFE-11）。
/// 件数が 0 なら空（契約 `live_left_should_update`）。
pub fn left_text(title: &str, count: usize) -> String {
    if live_left_should_update(count) {
        format!("「{title}{LEFT_MIDDLE}{count}{LEFT_SUFFIX}")
    } else {
        String::new()
    }
}

/// 1 回の更新で伸びたイベント列 `events` から、`live-left` の文を求める（A11Y-8）。
///
/// 対象の Step は、原因が入力の変化のうち最後のものの Step とする。確認を省く Step では変化と次の Step への
/// 移動が同じ更新に入るため、変えた側の題で知らせる。入力の変化が無く基準点（入った・開始・移動・停止・復帰・
/// 再読み込み）があれば空にする（古い件数を言わない）。どちらでもなければ `None`（今の欄をそのまま保つ。
/// 今の Step の復習件数から文を作り直さない。復帰後の拒否で過去の変化を新しい要約として読み上げないため）。
/// 節点・項目が見つからないときは空に倒す。件数は `root`（左の今のビューの接頭辞。`None` は絞らない）の下の変化だけを数える。
pub fn left_summary(
    events: &[Event],
    review: &[ReviewItem],
    ir: &Ir,
    root: Option<&str>,
) -> Option<LeftSummary> {
    summarize(events, ir, |target| {
        review
            .iter()
            .find(|item| &item.step == target)
            .map_or(0, |item| {
                item.changes
                    .iter()
                    .filter(|c| is_under(&c.path, root))
                    .count()
            })
    })
}

/// [`left_summary`] と同じ対象の Step で、件数を `count` にした文（動きを抑える設定で、控えた左を外す更新。EVT-19）。
pub fn left_summary_counted(events: &[Event], count: usize, ir: &Ir) -> Option<LeftSummary> {
    summarize(events, ir, |_| count)
}

/// 区間 `events` で入力が変えた経路のうち、区間の前後で値が違い、今 `marks` に印がある経路（左の寄せ先。#2556）。
///
/// 印は基準点からの差なので、区間の中で打ち消された経路にも残りうる。区間の最初の変更前と最後の変更後で絞り、
/// 通知の件数（控えを外す更新では区間の前後の世界状態の差）と同じ変化だけを寄せ先にする。
pub fn left_focus(events: &[Event], marks: &[Mark]) -> BTreeSet<String> {
    let mut span: BTreeMap<&str, (&Option<Element>, &Option<Element>, bool)> = BTreeMap::new();
    for e in events {
        if let Event::Changed {
            path,
            before,
            after,
            cause,
            ..
        } = e
        {
            let s = span.entry(path.as_str()).or_insert((before, after, false));
            s.1 = after;
            s.2 |= *cause == Cause::Input;
        }
    }
    span.into_iter()
        .filter(|(path, (first, last, input))| {
            *input && first != last && marks.iter().any(|m| m.path == *path)
        })
        .map(|(path, _)| path.to_owned())
        .collect()
}

/// 2 つの要約の共通部分。対象の Step を決め、節点を 1 回だけ探して、件数を `count` で求めた文を作る。
fn summarize(
    events: &[Event],
    ir: &Ir,
    count: impl FnOnce(&StepUid) -> usize,
) -> Option<LeftSummary> {
    let changed_by_input = events.iter().rev().find_map(|e| match e {
        Event::Changed {
            at,
            cause: Cause::Input,
            ..
        } => Some(&at.step),
        _ => None,
    });
    let Some(target) = changed_by_input else {
        let reset = events.iter().any(|e| {
            matches!(
                e,
                Event::Entered { .. }
                    | Event::Begun { .. }
                    | Event::Moved { .. }
                    | Event::Stopped { .. }
                    | Event::Restored { .. }
                    | Event::Reloaded { .. }
            )
        });
        return reset.then(|| LeftSummary {
            step: None,
            text: String::new(),
        });
    };
    let Some(node) = ir.nodes.iter().find(|n| n.uid == target.0) else {
        return Some(LeftSummary {
            step: None,
            text: String::new(),
        });
    };
    Some(LeftSummary {
        step: Some(target.0.clone()),
        text: left_text(&node.step.title, count(target)),
    })
}

/// [`left_summary`] の結果。`step` は知らせる対象の Step（空の文では `None`）。
///
/// 題の一意性は教材に求めない。同じ題・同じ件数の連続する 2 Step でも別の通知にするため、
/// 呼び出し側は文だけでなく `step` も含めて前回と比べる。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeftSummary {
    /// 知らせる対象の Step の uid。空の文では `None`。
    pub step: Option<String>,
    /// 番号を付ける前の文。
    pub text: String,
}

/// `live-left` の欄に書く文。非空の文の前に通し番号「左 N: 」を付け、同じ文でも通知のたびに DOM の文字が変わるようにする。
/// 空の文は空のまま（件数 0 の間は何も言わない）。
pub fn left_numbered(seq: u64, text: &str) -> String {
    if text.is_empty() {
        String::new()
    } else {
        format!("{LEFT_PREFIX}{seq}: {text}")
    }
}

/// 2 つのライブの欄（`live-response`・`live-left`）。順に応答・左の変化で、root の直下に置く。
pub fn live_nodes(response_text: &str, left_text: &str) -> [Node; 2] {
    let node = |region: LiveRegion, field: &PartField, value: &str| {
        let mut attrs: Vec<(&str, &str)> = vec![
            ("data-testid", region.testid()),
            ("class", VISUALLY_HIDDEN_CLASS),
        ];
        attrs.extend(LIVE_REGION_ATTRS);
        bind_text("p", attrs, field.name, value)
    };
    [
        node(LiveRegion::Response, &LIVE_RESPONSE_FIELD, response_text),
        node(LiveRegion::Left, &LIVE_LEFT_FIELD, left_text),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use fandhe_workshop_contract::judgment::RejectCategory;

    fn next(s: &str) -> NextAction {
        NextAction::new(s).unwrap()
    }

    /// 区間の中で打ち消された経路は、基準点からの印が残っていても寄せ先に入れない（#2556）。
    #[test]
    fn left_focus_drops_paths_reverted_within_the_interval() {
        use fandhe_workshop_core::addr::{Generation, Stamp};
        use fandhe_workshop_core::projection::MarkKind;
        let el = |v: &str| {
            Some(Element {
                fixture: None,
                attrs: [("state".to_owned(), v.to_owned())].into(),
            })
        };
        let changed = |path: &str, before, after| Event::Changed {
            at: Stamp {
                generation: Generation::INITIAL,
                step: StepUid("main/s".to_owned()),
            },
            path: path.to_owned(),
            before,
            after,
            cause: Cause::Input,
        };
        let events = [
            changed("a", el("x"), el("y")),
            changed("b", el("x"), el("y")),
            changed("a", el("y"), el("x")),
        ];
        let marks = ["a", "b"].map(|p| Mark {
            path: p.to_owned(),
            kind: MarkKind::AttrChanged,
        });
        let got: Vec<String> = left_focus(&events, &marks).into_iter().collect();
        assert_eq!(got, ["b"]);
        // 印の無い経路は、区間で変わっても入れない。
        let got: Vec<String> = left_focus(&events, &marks[..1]).into_iter().collect();
        assert!(got.is_empty(), "{got:?}");
    }

    #[test]
    fn progress_is_not_a_response() {
        let p = LogLine::Progress {
            stage: "s".into(),
            index: 0,
            total: 2,
        };
        assert_eq!(line_summary(&p), None);
        assert_eq!(response_summary(&[p]), None);
    }

    #[test]
    fn rejected_and_clarified_carry_text() {
        let j = LogLine::Rejected {
            category: RejectCategory::UnknownCommand,
            reason: "理由".into(),
            next_action: next("次"),
        };
        assert_eq!(line_summary(&j).as_deref(), Some("理由 次"));
        let c = LogLine::Clarified {
            question: "問い".into(),
            next_action: next("答える"),
        };
        assert_eq!(line_summary(&c).as_deref(), Some("問い 答える"));
        assert_eq!(
            line_summary(&LogLine::Stopped).as_deref(),
            Some(STOPPED_TEXT)
        );
    }

    #[test]
    fn several_lines_join_into_one_summary() {
        let lines = [
            LogLine::Stopped,
            LogLine::Reloaded,
            LogLine::Progress {
                stage: "s".into(),
                index: 0,
                total: 1,
            },
        ];
        assert_eq!(
            response_summary(&lines).as_deref(),
            Some("停止しました／再読み込みしました")
        );
    }

    #[test]
    fn left_text_names_title_and_count() {
        assert_eq!(left_text("題", 2), "「題」: 左の画面が 2 件変わりました");
        assert_eq!(left_text("題", 0), "");
    }

    #[test]
    fn left_text_keeps_markup_as_characters() {
        let t = left_text("<b>x</b>", 1);
        assert!(t.contains("<b>x</b>"));
    }

    #[test]
    fn left_numbered_changes_for_same_text() {
        assert_ne!(left_numbered(1, "a"), left_numbered(2, "a"));
        assert_eq!(left_numbered(3, "a"), "左 3: a");
        assert_eq!(left_numbered(3, ""), "");
    }

    #[test]
    fn summary_within_the_limit_is_kept() {
        let s = "あ".repeat(SUMMARY_MAX_CHARS);
        assert_eq!(clamp_summary(s.clone()), s);
    }

    #[test]
    fn long_summary_is_cut_after_the_last_sentence_end() {
        let first = format!("{}。", "あ".repeat(59));
        let s = format!("{first}{}。{}", "い".repeat(30), "う".repeat(30));
        let second = format!("{first}{}。", "い".repeat(30));
        assert_eq!(clamp_summary(s), second);
        assert_eq!(second.chars().count(), 91);
    }

    #[test]
    fn long_summary_without_a_late_sentence_end_gets_an_ellipsis() {
        let early = format!("{}。{}", "あ".repeat(10), "い".repeat(200));
        let out = clamp_summary(early);
        assert_eq!(out.chars().count(), SUMMARY_MAX_CHARS);
        assert!(out.ends_with(ELLIPSIS));
        assert!(out.starts_with("ああ"));
        let none = clamp_summary("x".repeat(101));
        assert_eq!(none, format!("{}…", "x".repeat(99)));
    }

    #[test]
    fn response_summary_applies_the_limit() {
        let long = LogLine::Rejected {
            category: RejectCategory::UnknownCommand,
            reason: "う".repeat(300),
            next_action: next("次"),
        };
        let out = response_summary(&[long]).unwrap();
        assert_eq!(out.chars().count(), SUMMARY_MAX_CHARS);
    }

    #[test]
    fn response_text_has_sequence() {
        assert_eq!(response_text(3, "a"), "応答 3: a");
    }
}
