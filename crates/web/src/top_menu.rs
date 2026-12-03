//! 上部の「…」のメニュー。毎回は使わない操作（復習・履歴・OS の選択・チェックポイントの一覧）を畳む（#2365）。
//!
//! 呼び出し元は `host::EngineHost::view` で、開くボタン [`menu_toggle`] を上部の区画の最後に、中身 [`top_menu`] を通知欄の後ろに置く。
//! 開閉・外側のクリックと Esc での終了・フォーカスの戻しは、ブラウザの `popover` が行う。ホストは状態を持たない。

use fandhe_frontend_core::{el, text, Node};

use crate::artifact_view::ACTION_ATTR;
use crate::list_policy::keyed_view_or_notice;
use crate::parts::{FieldKind, PartField};
use crate::review_screen::ACTION_TOGGLE_REVIEW;
use crate::shell_frame::REVIEW_OPEN_LABEL;

/// メニューの中身の要素の `id`（`popovertarget` の宛先）と識別子。
pub const MENU_ID: &str = "top-menu";

/// メニューを開くボタンの識別子。
pub const MENU_TOGGLE_TESTID: &str = "menu-toggle";

/// メニューを開くボタンの読み上げの名前。見た目は `static/app.css` が描く 3 つの点。
pub const MENU_LABEL: &str = "メニュー";

/// 復習画面を開くボタンの識別子（戻るボタンは `shell_frame::REVIEW_TOGGLE_TESTID`）。
pub const REVIEW_OPEN_TESTID: &str = "review-open";

/// 「復習」の keyed list（0 か 1 件）の field。
pub const MENU_REVIEW_FIELD: PartField = PartField {
    name: "menu_review",
    kind: FieldKind::KeyedList,
};

/// 押すとメニューを閉じるボタンに足す属性。閉じるとフォーカスはメニューを開くボタンへ戻る。
pub const CLOSE_MENU_ATTRS: [(&str, &str); 2] =
    [("popovertarget", MENU_ID), ("popovertargetaction", "hide")];

/// メニューを開くボタン。
pub fn menu_toggle() -> Node {
    el(
        "button",
        vec![
            ("type", "button"),
            ("data-testid", MENU_TOGGLE_TESTID),
            ("class", "sh-menu-toggle"),
            ("popovertarget", MENU_ID),
        ],
        vec![el("span", vec![], vec![text(MENU_LABEL)])],
    )
}

/// メニューの中身。`review` は「復習」を出すかで、`rest` をその後ろに並べる。
///
/// 中の Esc はメニューを閉じるだけにする。空の `data-action-keydown` で、root の Esc（停止・取り消し）へ届くのを止める。
pub fn top_menu(review: bool, rest: Vec<Node>) -> Node {
    let mut attrs = vec![
        ("type", "button"),
        ("data-testid", REVIEW_OPEN_TESTID),
        (ACTION_ATTR, ACTION_TOGGLE_REVIEW),
        ("autofocus", ""),
    ];
    attrs.extend(CLOSE_MENU_ATTRS);
    let items = review
        .then(|| {
            let button = el("button", attrs, vec![text(REVIEW_OPEN_LABEL)]);
            ("review".to_owned(), button)
        })
        .into_iter()
        .collect();
    let mut children = vec![keyed_view_or_notice(
        "div",
        vec![],
        &MENU_REVIEW_FIELD,
        items,
    )];
    children.extend(rest);
    el(
        "div",
        vec![
            ("id", MENU_ID),
            ("data-testid", MENU_ID),
            ("class", "sh-menu"),
            ("popover", ""),
            ("data-action-keydown", ""),
        ],
        children,
    )
}
