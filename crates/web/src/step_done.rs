//! 完了の表示（達成した Step で止まり、「次へ」で次の Step を見せる）を出すかの規則（#2365。`docs/testing.md` 5.587）。
//!
//! 記録（`ops`）の上では、達成と同時に次の Step へ進んでいる。ここは画面だけが達成した Step に残るかを、
//! ログと IR から決める純関数で、状態は `host::HostModel` が持つ。

use fandhe_frontend_core::{el, text, Node};
use fandhe_workshop_contract::confirm_spec::answer_spec_of;
use fandhe_workshop_contract::ir::{Ir, Step};
use fandhe_workshop_core::addr::StepUid;
use fandhe_workshop_core::chapter_end::chapter_end_in;
use fandhe_workshop_core::event::Event;
use fandhe_workshop_core::select_judge::choice_options;
use fandhe_workshop_core::Session;

use crate::artifact_view::{ACTION_ATTR, PAYLOAD_ATTR};

/// 「次へ」の action 名。payload は空だけを受ける。
pub const ACTION_NEXT_STEP: &str = "next-step";
/// 「次へ」の `data-testid`。フォーカスの宛先（`glue`）と同じ綴り。
pub const NEXT_STEP_TESTID: &str = "next-step";
/// 「次へ」の文言。
pub const NEXT_LABEL: &str = "次へ";
/// 完了の表示の `data-testid`。
pub const STEP_DONE_TESTID: &str = "step-done";
/// 完了の表示の文言。
pub const DONE_LABEL: &str = "完了";

/// 達成の後に完了の表示を出す Step か。読むだけの Step（1 択の選択肢と確認の回答。TERM-30）では出さない。
/// IR に無い Step も出さない。
pub fn shows_done(ir: &Ir, step: &StepUid) -> bool {
    ir.nodes
        .iter()
        .find(|n| n.uid == step.0)
        .is_some_and(|n| !read_only(&n.step))
}

fn read_only(step: &Step) -> bool {
    choice_options(step).is_ok_and(|o| o.len() == 1)
        && step.confirm.as_ref().and_then(answer_spec_of).is_some()
}

/// 操作 1 回で伸びたログ `events` で、操作の前の Step `before` を達成して離れたなら、その Step。
/// 章の終わりは「次の章へ進む」が続きを示すので `None`。
pub fn done_step(s: &Session, before: Option<&StepUid>, events: &[Event]) -> Option<StepUid> {
    let before = before?;
    let achieved = events
        .iter()
        .any(|e| matches!(e, Event::Achieved { at, .. } if at.step == *before));
    (achieved
        && s.state().run.current.as_ref() != Some(before)
        && !chapter_end_in(s.ir(), events)
        && shows_done(s.ir(), before))
    .then(|| before.clone())
}

/// 完了の表示。「いまやること」の場所に置く。
pub fn done_node() -> Node {
    el(
        "div",
        vec![("data-testid", STEP_DONE_TESTID)],
        vec![
            el("p", vec![], vec![text(DONE_LABEL)]),
            el(
                "button",
                vec![
                    ("type", "button"),
                    ("data-testid", NEXT_STEP_TESTID),
                    (ACTION_ATTR, ACTION_NEXT_STEP),
                    (PAYLOAD_ATTR, ""),
                ],
                vec![text(NEXT_LABEL)],
            ),
        ],
    )
}
