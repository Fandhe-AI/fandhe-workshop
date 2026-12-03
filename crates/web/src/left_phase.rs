//! 左の成果物の、操作の前と後の切り替え（#2390。ART-2）の定数と描画。
//!
//! 呼び出し元は `engine_parts::ArtifactPart`（切り替えのボタンを置く）と `host::EngineHost`（`select-phase` の action）である。
//! ボタンは 1 つで、左の成果物の最後に置く。置き場所を動かすときは [`phase_list`] の呼び出しごと動かす。
//! 「前」は変化の印が付く前の世界状態（core の `Projection::world_before`）で、印と同じ元から作るため前後と印はずれない。
//! 状態の組み合わせ（いつ出すか・いつ「後」に戻るか）は `docs/testing.md` 5.583 が正である。
//!
//! どちらを見せているかは、ボタンの文字（次に押すと何になるか）で分かる。`aria-pressed` は a11y の閉じた一覧に無い。
//! 文字・属性値は固定の `&'static str` だけで、教材の値を使わない（SAFE-11）。

use fandhe_frontend_core::{el, text, Node};

use crate::artifact_view::{Phase, ACTION_ATTR, PAYLOAD_ATTR};
use crate::list_policy::keyed_view_or_notice;
use crate::parts::{FieldKind, PartField};

/// 切り替える action の名前。payload は [`phase_str`] の綴りの完全一致だけを受ける。
pub const ACTION_SELECT_PHASE: &str = "select-phase";

/// 切り替えの keyed list の field。
pub const LEFT_PHASE_FIELD: PartField = PartField {
    name: "left_phase",
    kind: FieldKind::KeyedList,
};

/// 切り替えの一覧の `data-testid`。
pub const LEFT_PHASE_TESTID: &str = "left-phase";

/// 切り替えのボタンの `data-testid`。
pub const LEFT_PHASE_BUTTON_TESTID: &str = "left-phase-button";

/// payload の綴り。
pub const fn phase_str(phase: Phase) -> &'static str {
    match phase {
        Phase::Before => "before",
        Phase::After => "after",
    }
}

/// payload を読む。綴りが完全に一致しないものは `None`。
pub fn parse_phase(payload: &str) -> Option<Phase> {
    [Phase::Before, Phase::After]
        .into_iter()
        .find(|p| phase_str(*p) == payload)
}

/// 切り替えのボタン（言葉と形は #2390 の決定）。`shown` は今見せている側で、`None`（比べるものが無い）なら空にする。
/// 項目のキーは側によらず同じにし、押した後もボタンの要素とフォーカスを残す。
pub fn phase_list(shown: Option<Phase>) -> Node {
    let mut items = Vec::new();
    let next = match shown {
        None => None,
        Some(Phase::After) => Some((Phase::Before, "送信前と比べる")),
        Some(Phase::Before) => Some((Phase::After, "送信後に戻る")),
    };
    if let Some((to, label)) = next {
        let button = el(
            "button",
            vec![
                ("type", "button"),
                ("data-testid", LEFT_PHASE_BUTTON_TESTID),
                (ACTION_ATTR, ACTION_SELECT_PHASE),
                (PAYLOAD_ATTR, phase_str(to)),
            ],
            vec![text(label)],
        );
        items.push(("phase".to_owned(), el("li", vec![], vec![button])));
    }
    let attrs = vec![("data-testid", LEFT_PHASE_TESTID)];
    keyed_view_or_notice("ul", attrs, &LEFT_PHASE_FIELD, items)
}
