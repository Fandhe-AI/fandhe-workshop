//! 復習の中身を、学習目標ごと・周ごとの確認の結果にまとめる（REVIEW-11、#1102）。
//!
//! 呼び出し元は web の復習画面。返す文字列は教材に由来する未信頼の値で、HTML へのエスケープは web の責務である。
//! 契約の版（`CONTRACT_VERSION`）の対象外。

use std::collections::{BTreeMap, BTreeSet};

use fandhe_workshop_contract::ir::Ir;
use fandhe_workshop_contract::lo_check::CheckMethod;

use crate::addr::StepUid;
use crate::closed_round::{round_anchor, MAIN};
use crate::lo_first_answer::{classify, FirstAnswerOutcome};
use crate::lo_observe::check_method;
use crate::review_content::ReviewStep;

/// 学習目標 1 つの、周ごとの確認の結果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewRow {
    /// 学習目標の短い名前。教材に無ければ ID。
    pub title: String,
    /// 1 周目からの結果。長さはどの行も同じで、確認の無い周は `None`。
    pub rounds: Vec<Option<ReviewRound>>,
}

/// 1 周の確認の結果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewRound {
    /// その周の確認をまとめた結果。数える確認が無ければ（記録なし）`None`。
    pub outcome: Option<FirstAnswerOutcome>,
    /// その周の確認のうち、受講者が触れた Step。
    pub steps: Vec<StepUid>,
}

/// 2 つの確認の結果をまとめる。全部が正解か全部が未回答でなければ「まだ」にする。
fn merge(a: FirstAnswerOutcome, b: FirstAnswerOutcome) -> FirstAnswerOutcome {
    use FirstAnswerOutcome::{NotCorrect, Reselected, SelfReliant};
    match (a, b) {
        (a, b) if a == b => a,
        (r @ Reselected { .. }, SelfReliant | Reselected { .. })
        | (SelfReliant, r @ Reselected { .. }) => r,
        _ => NotCorrect,
    }
}

/// 章ごとの周（1 から）。
fn chapter_rounds(ir: &Ir) -> BTreeMap<&str, usize> {
    let mut round = 1;
    let mut out = BTreeMap::new();
    for n in ir.nodes.iter().filter(|n| n.scope == MAIN) {
        out.entry(n.unit.as_str()).or_insert_with(|| {
            round += usize::from(ir.pack.round_starts.contains(&n.unit));
            round
        });
    }
    out
}

/// 学習目標（教材に現れる順）ごとの結果を、受講者が触れた最後の周まで返す。
///
/// `steps` は [`crate::review_content::review_content`] の結果。正誤を問わない承認だけの Step は数えない。
/// 触れていない確認は、`omitted`（途中の開始で飛ばした Step か）が真のときと、その周のどの Step にも触れていないときは数えない。
/// 周の始まりを書いていない教材では空を返す。
#[must_use]
pub fn review_rounds(
    ir: &Ir,
    steps: &[ReviewStep],
    omitted: impl Fn(&StepUid) -> bool,
) -> Vec<ReviewRow> {
    if ir.pack.round_starts.is_empty() {
        return Vec::new();
    }
    let chapters = chapter_rounds(ir);
    let round_of = |uid: &str| chapters.get(round_anchor(ir, uid)?.unit.as_str()).copied();
    let seen: BTreeSet<_> = steps.iter().filter_map(|s| round_of(&s.step.0)).collect();
    let last = seen.last().copied().unwrap_or(0);
    let mut rows: Vec<(&str, ReviewRow)> = Vec::new();
    for n in &ir.nodes {
        if check_method(&n.step).is_none_or(|m| m == CheckMethod::Approve) {
            continue;
        }
        let Some(round) = round_of(&n.uid).filter(|r| *r <= last) else {
            continue;
        };
        let touched = steps.iter().find(|s| s.step.0 == n.uid);
        let outcome = match touched.and_then(|s| s.check.as_ref()).map(classify) {
            None if touched.is_none()
                && (!seen.contains(&round) || omitted(&StepUid(n.uid.clone()))) =>
            {
                None
            }
            None => Some(FirstAnswerOutcome::Unanswered),
            Some(Ok(o)) => Some(o),
            Some(Err(_)) => continue,
        };
        for lo in &n.step.lo {
            let at = rows.iter().position(|(id, _)| id == lo).unwrap_or_else(|| {
                let title = ir.pack.lo_titles.get(lo).unwrap_or(lo).clone();
                let rounds = vec![None; last];
                rows.push((lo, ReviewRow { title, rounds }));
                rows.len() - 1
            });
            let Some(cell) = rows
                .get_mut(at)
                .and_then(|(_, row)| row.rounds.get_mut(round - 1))
            else {
                continue;
            };
            let cell = cell.get_or_insert_with(|| ReviewRound {
                outcome,
                steps: Vec::new(),
            });
            cell.outcome = match (cell.outcome, outcome) {
                (Some(a), Some(b)) => Some(merge(a, b)),
                (a, b) => a.or(b),
            };
            cell.steps.extend(touched.map(|s| s.step.clone()));
        }
    }
    rows.into_iter().map(|(_, row)| row).collect()
}
