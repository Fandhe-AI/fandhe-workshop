//! 受講の履歴から、復習に出す Step ごとの入力・左の変化・確認の結果を導出する（REVIEW-13、#1096）。
//!
//! 呼び出し元は web の復習の画面。文言・並べ方・開き方は決めず、値だけを返す。
//! 右のログの受付の表示名（[`crate::session::Session::input_label`]）も同じ引き方で、`Session` の適用と履歴の適用し直しが控える（#2515）。
//! 適用し直しは [`replay_with`]、左の変化は [`Projection::review`]、確認の数え方は `derive_records` に任せる。
//!
//! 返す文字列は教材と履歴に由来する未信頼の値で、HTML へのエスケープは web の責務である。
//! 契約の版（`CONTRACT_VERSION`）の対象外。

use std::collections::BTreeMap;

use fandhe_workshop_contract::confirm_spec::answer_spec_of;
use fandhe_workshop_contract::ir::{Ir, Step};
use fandhe_workshop_contract::lo_check::{derive_records, CheckTarget, LoCheckRecord};

use crate::addr::StepUid;
use crate::event::Event;
use crate::history_replay::{replay_with, ReplayError};
use crate::input::{Input, Op};
use crate::lo_observe::{answer_phase, answers_current, check_method, observe_op};
use crate::ops_record::SessionOp;
use crate::projection::{Projection, ReviewChange};
use crate::select_judge::{choice_options, revise_candidates};
use crate::session::{RunState, SessionState};

/// 受講者が触れた Step 1 つの復習の中身。
#[derive(Debug, Clone, PartialEq)]
pub struct ReviewStep {
    /// 対象の Step。
    pub step: StepUid,
    /// 送った順の入力。受け付けられなかったものも含む。保存で達成する Step などでは空になる。
    pub inputs: Vec<ReviewInput>,
    /// 左の変化（前と後）。変化が無ければ空。
    pub changes: Vec<ReviewChange>,
    /// 確認の結果と開いたヒントの段。学習目標（`lo`）か確認の無い Step は `None`。
    /// 正誤の区分は [`crate::lo_first_answer::classify`] で引く。
    pub check: Option<LoCheckRecord>,
}

/// 受講者が送った入力 1 件。
#[derive(Debug, Clone, PartialEq)]
pub struct ReviewInput {
    /// ログ上のイベントの位置。画面操作の題は、この時点の要素から引く。
    pub event: u32,
    /// 送った入力（原文のまま）。
    pub input: Input,
    /// 選択肢・「直す」の対象の表示名。宣言に無ければ `None`。
    pub label: Option<String>,
}

/// 入力の ID の表示名。`confirming` は確認への回答か（受付と確認は同じ ID を別の名前で使える）。
fn label_of(step: &Step, confirming: bool, input: &Input) -> Option<String> {
    match input {
        Input::Choice(id) if confirming => answer_spec_of(step.confirm.as_ref()?)?
            .display_name(id)
            .map(str::to_string),
        Input::Choice(id) => choice_options(step)
            .ok()?
            .into_iter()
            .find(|o| o.id == *id)
            .map(|o| o.label),
        Input::Approval {
            target: Some(id), ..
        } => revise_candidates(step)
            .ok()?
            .iter()
            .find(|c| c.id == *id)
            .map(|c| c.display().to_string()),
        _ => None,
    }
}

/// 受付の表示名の控え（キーはログの位置）。読み口は [`crate::session::Session::input_label`]。
pub(crate) type InputLabels = BTreeMap<u32, String>;

/// 実行の位置 `before` で送る `op` の、選択肢・「直す」の対象の表示名（#2515）。宣言に無ければ `None`。
///
/// 確認待ちか（[`answer_phase`] と同じ条件。引いた Step で [`answers_current`] を見る）で、受付と確認の表示名を引き分ける。
/// 適用し直しの hook でも全件に呼ぶため、表示名の無い操作は Step を引く前に `None` を返す。
pub(crate) fn input_label(ir: &Ir, before: &RunState, op: &Op) -> Option<String> {
    let Op::Input(
        input @ (Input::Choice(_)
        | Input::Approval {
            target: Some(_), ..
        }),
    ) = op
    else {
        return None;
    };
    let uid = before.current.as_ref()?;
    let node = ir.nodes.iter().find(|n| n.uid == uid.0)?;
    label_of(
        &node.step,
        answers_current(ir, before, uid, &node.step, input),
        input,
    )
}

/// 適用で足された `events`（ログの位置 `base` から）の最初の受付に、`label` を控える。
pub(crate) fn note_input_label(
    labels: &mut InputLabels,
    base: usize,
    events: &[Event],
    label: Option<String>,
) {
    let Some(label) = label else {
        return;
    };
    let at = events
        .iter()
        .position(|e| matches!(e, Event::InputReceived { .. }));
    if let Some(Ok(key)) = at.map(|i| u32::try_from(base + i)) {
        labels.insert(key, label);
    }
}

/// `step` の項目。無ければ末尾に足す（並びは最初に触れた順）。
fn item<'a>(out: &'a mut Vec<ReviewStep>, step: &StepUid) -> Option<&'a mut ReviewStep> {
    let i = out.iter().position(|s| s.step == *step).unwrap_or_else(|| {
        out.push(ReviewStep {
            step: step.clone(),
            inputs: Vec::new(),
            changes: Vec::new(),
            check: None,
        });
        out.len() - 1
    });
    out.get_mut(i)
}

/// 初期状態に `ops` を適用し直し、受講者が触れた Step の復習の中身を、最初に触れた順に返す。
///
/// 触れた Step は、入力を送った・ヒントを開いた・達成した Step である。開始で省略しただけの Step は含まない。
///
/// # Errors
///
/// [`ReplayError`]（適用し直せない `ops`）。
pub fn review_content(
    ir: &Ir,
    initial: SessionState,
    ops: &[SessionOp],
) -> Result<Vec<ReviewStep>, ReplayError> {
    let mut out = Vec::new();
    let mut observations = Vec::new();
    let end = replay_with(
        ir,
        initial,
        ops,
        |state, op| {
            let phase = answer_phase(ir, state, op);
            let label = input_label(ir, &state.run, op);
            (phase, label, state.log.len())
        },
        |(phase, mut label, start), events| {
            for (i, event) in events.iter().enumerate() {
                match event {
                    Event::InputReceived { at, input } => {
                        if let Some(s) = item(&mut out, &at.step) {
                            s.inputs.push(ReviewInput {
                                event: u32::try_from(start + i).unwrap_or(u32::MAX),
                                input: input.clone(),
                                label: label.take(),
                            });
                        }
                    }
                    Event::HintOpened { at, .. } | Event::Achieved { at, .. } => {
                        item(&mut out, &at.step);
                    }
                    _ => {}
                }
            }
            observations.extend(observe_op(phase, events));
        },
    )?;
    let projection = Projection::from_events(&end.log);
    for s in &mut out {
        if let Some(r) = projection.review().iter().find(|r| r.step == s.step) {
            s.changes.clone_from(&r.changes);
        }
        let target = ir.nodes.iter().find(|n| n.uid == s.step.0).and_then(|n| {
            Some(CheckTarget {
                step: n.uid.clone(),
                lo: n.step.lo.clone(),
                method: check_method(&n.step)?,
            })
        });
        s.check = derive_records(target.as_slice(), &observations).pop();
    }
    Ok(out)
}

/// 記録の写しのログだけから、触れた Step の入力と左の変化を、最初に触れた順に返す（#2406）。
///
/// 今の教材でたどり直せない記録に使う。教材を引かないので、表示名（`label`）と確認の結果（`check`）は持たない。
/// 触れた Step の決め方と左の変化の導き方は [`review_content`] と同じ。
pub fn recorded_review(log: &[Event]) -> Vec<ReviewStep> {
    let mut out = Vec::new();
    for (i, event) in log.iter().enumerate() {
        let (at, input) = match event {
            Event::InputReceived { at, input } => (at, Some(input)),
            Event::HintOpened { at, .. } | Event::Achieved { at, .. } => (at, None),
            _ => continue,
        };
        let Some(s) = item(&mut out, &at.step) else {
            continue;
        };
        if let Some(input) = input {
            s.inputs.push(ReviewInput {
                event: u32::try_from(i).unwrap_or(u32::MAX),
                input: input.clone(),
                label: None,
            });
        }
    }
    let projection = Projection::from_events(log);
    for s in &mut out {
        if let Some(r) = projection.review().iter().find(|r| r.step == s.step) {
            s.changes.clone_from(&r.changes);
        }
    }
    out
}
