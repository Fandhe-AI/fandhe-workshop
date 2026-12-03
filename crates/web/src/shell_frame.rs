//! 画面の枠の組み立て（TASK-517。SHELL-1）。幅 960px 以上の 2 列の骨格と、960px 未満のタブの切り替えを DOM で作る。
//!
//! 呼び出し元は `host::EngineHost::view`（描画）と `host::EngineHost::update`（`select-pane`・`pane-key` の
//! action）だけである。部品の左右の振り分けと、`tablist`・tabpanel・取り付け点（`shell-left`・`shell-right`）の描画を持つ。
//! 従う契約は `shell`（取り付け点の識別子と個数）と `a11y`（tab・tabpanel の id・属性・順）で、本モジュールは
//! 契約の版を持たない（実装であって契約ではない）。2 列にする幅・`tablist` を隠す規則・960px 未満で選んでいない
//! 領域を隠す規則は `static/app.css` が持ち、クラス名の正は [`PANES_CLASS`]、選択の写しの属性の正は [`PANE_ATTR`] である。
//!
//! 選択の持ち方:
//! - 選択は `host::EngineHost` が表示の状態として持つ（`ops`・履歴・保存先には書かない）。本モジュールは引数で受ける。
//! - a11y は tab の aria・`tabindex` の束縛を禁じるので、`tablist` は keyed list（[`PANE_TABS_FIELD`]）にする。
//!   項目の root を `button[role=tab]` そのものにするのは、子の作り直しでボタンのフォーカスが失われないようにするためである。
//! - `.sh-panes`・tabpanel は静的なまま描き直さない（要素の同一性。FEND-3）。隠すのは `tablist` の `data-pane` を
//!   読む CSS だけが行う。
//! - tabpanel の `role`・`aria-labelledby` だけは束縛点（[`PANE_ROLE_FIELD`]・[`pane_labelledby_field`]）にし、幅
//!   960px 以上で空にする（a11y 版 3。spec の D-118。#1039）。値の組は `a11y::PaneTab::panel_attrs` が持ち、
//!   `host::EngineHost` が受けた幅（`set_wide`）から出す。
//! - キーの action（[`ACTION_PANE_KEY`]）の `data-keys` に Esc を含めるのは、keydown の属性が最も近い 1 つにしか届かず、
//!   含めないとタブにフォーカスがある Esc が root の Esc に届かなくなる（ちょうど 1 回、FEND-6）ためである。
//!   `data-keydown-prevent-default` は Esc にも掛かるが、ボタンの上の Esc に既定の動作は無く、観察できる差は無い。
//!   Home・End はこれが無いとページを先頭・末尾へ動かす。
//! - キーで切り替えたときは、選んだタブへフォーカスも移す（`a11y::tab_key_target` の契約）。移さないと、元のタブに
//!   フォーカスが残り Enter・Space で元の選択へ戻る。ホストが `set_pane_focus_request` の通知先へ要求し、glue が
//!   描画の後に `aria-selected="true"` のタブへ `focus()` する。クリックでは移さない。置き方の細部は A11Y-21 が未決である
//!   （`docs/known-gaps.md`）。
//!
//! ライブの欄（`live-response`・`live-left`）は tabpanel の外（root の直下）に置く（TASK-370 1/2 で `host::EngineHost::view` が
//! `live_region::live_nodes` を `panes` の後ろに置く）。tabpanel の中に置くと a11y の `live-in-tabpanel` に違反する。

use fandhe_frontend_core::{bind_attr_tokens, el, text, Node};

use crate::a11y::Region;
use crate::a11y::{PaneTab, PANE_ROLE_BIND, TABLIST_LABEL, TABLIST_TESTID, TAB_TESTID};
use crate::artifact_view::{ACTION_ATTR, PAYLOAD_ATTR};
use crate::list_policy::keyed_view_or_notice;
use crate::parts::{FieldKind, PartField, PartKind};
use crate::review_screen::ACTION_TOGGLE_REVIEW;
use crate::shell::{PaneMount, StepPosition, TopSection, MOCK_LABEL};

/// タブのクリック（と Enter・Space による click）の action 名。payload は [`PaneTab::id`] の完全一致だけを受ける。
pub const ACTION_SELECT_PANE: &str = "select-pane";

/// tablist の上のキーの action 名。payload は `KeyboardEvent.key` で、[`PANE_KEYS`] の値だけが届く。
pub const ACTION_PANE_KEY: &str = "pane-key";

/// tablist が受けるキー。矢印・Home・End に加え、Esc を root へ届けるために含める（モジュールの doc）。
pub const PANE_KEYS: &str = "ArrowLeft ArrowRight Home End Escape";

/// tablist の keyed list の field。選択が変わると `host::EngineHost` がこの名前を dirty に積む。
pub const PANE_TABS_FIELD: PartField = PartField {
    name: "pane_tabs",
    kind: FieldKind::KeyedList,
};

/// 選択の写しの属性名。値は [`PaneTab::id`]。`static/app.css` が 960px 未満の表示の切り替えに読む。
pub const PANE_ATTR: &str = "data-pane";

/// payload からタブを引く。[`PaneTab::id`] の完全一致だけを受け、それ以外は `None`（fail-closed）。
pub fn pane_from_payload(payload: &str) -> Option<PaneTab> {
    PaneTab::ALL.into_iter().find(|t| t.id() == payload)
}

/// 画面の幅が 960px 以上か（左右の 2 列が両方見えて tablist が隠れる）の配送の action 名（#2214）。
/// `static/app.js` が `matchMedia` を読み、wasm の `set_wide` が届ける。payload は [`WIDE_PAYLOAD`] か [`NARROW_PAYLOAD`] だけ。
pub const ACTION_SET_WIDE: &str = "set-wide";

/// 幅 960px 以上の payload。
pub const WIDE_PAYLOAD: &str = "wide";

/// 幅 960px 未満の payload。
pub const NARROW_PAYLOAD: &str = "narrow";

/// [`ACTION_SET_WIDE`] の payload を読む。2 値の完全一致だけを受け、それ以外は `None`（fail-closed）。
pub fn wide_from_payload(payload: &str) -> Option<bool> {
    match payload {
        WIDE_PAYLOAD => Some(true),
        NARROW_PAYLOAD => Some(false),
        _ => None,
    }
}

/// 2 つの領域を並べる入れ物の CSS クラス。`shell-` で始まる識別子は shell 契約が閉じた一覧で持つため、
/// 入れ物には `data-testid` を付けずクラスだけを付ける。`static/app.css` の同名のクラスと一致させる。
pub const PANES_CLASS: &str = "sh-panes";

/// 部品の種類から、置く領域を求める。
///
/// 網羅的に `match` し、種類が増えたらコンパイルで気づけるようにする。左は成果物だけで、他は右（操作）に置く。
/// `Review` の置き場は暫定で、REVIEW-10 の担当が決めたら、ここの 1 行を移す。チェックポイントの操作は host が registry の外で
/// 上部の `shell-checkpoint` に描く（TASK-529）ので、`Checkpoints` の DisplayPart は未登録で、この行は使われない。
pub fn pane_of(kind: PartKind) -> PaneMount {
    match kind {
        PartKind::ArtifactView => PaneMount::Left,
        PartKind::Log => PaneMount::Right,
        PartKind::Offers => PaneMount::Right,
        PartKind::Candidates => PaneMount::Right,
        PartKind::Review => PaneMount::Right,
        PartKind::Checkpoints => PaneMount::Right,
    }
}

/// 見えていない側に変化があったタブの名前に足す文字（SHELL-5。#1013 の決定。色に頼らない）。
pub const TAB_CHANGED_SUFFIX: &str = "（変化あり）";

/// 変化の印のあるタブに付けるクラス（`static/app.css` が点線の下線を付ける。文字に加えて見た目でも示す。太字は選択中のタブの印）。
pub const TAB_CHANGED_CLASS: &str = "sh-tab-changed";

/// `tablist`。タブの順は `a11y::PaneTab::ALL`（操作→成果物）で、`selected` のタブが選択の状態になる。
/// `changed` に入っているタブは、名前の後ろに [`TAB_CHANGED_SUFFIX`] を足し、[`TAB_CHANGED_CLASS`] を付ける。
///
/// 項目が 2 件・キーが固定なので `keyed_view` は拒否しないが、拒否しても panic せず、親の `data-bind-list` を保った
/// 一覧に退く（`keyed_view_or_notice`。全再描画を避ける）。
fn tablist(selected: PaneTab, changed: &[PaneTab]) -> Node {
    let items = PaneTab::ALL
        .into_iter()
        .map(|t| {
            let on = t == selected;
            let mark = changed.contains(&t);
            let name = if mark {
                format!("{}{TAB_CHANGED_SUFFIX}", t.label())
            } else {
                t.label().to_owned()
            };
            let button = el(
                "button",
                vec![
                    ("type", "button"),
                    ("class", if mark { TAB_CHANGED_CLASS } else { "" }),
                    ("role", "tab"),
                    ("data-testid", TAB_TESTID),
                    ("id", t.tab_id()),
                    ("aria-controls", t.panel_id()),
                    ("aria-selected", if on { "true" } else { "false" }),
                    ("tabindex", if on { "0" } else { "-1" }),
                    (ACTION_ATTR, ACTION_SELECT_PANE),
                    (PAYLOAD_ATTR, t.id()),
                ],
                vec![text(&name)],
            );
            (t.id().to_owned(), button)
        })
        .collect();
    keyed_view_or_notice(
        "div",
        vec![
            ("role", "tablist"),
            ("data-testid", TABLIST_TESTID),
            ("aria-label", TABLIST_LABEL),
            (PANE_ATTR, selected.id()),
            ("data-action-keydown", ACTION_PANE_KEY),
            ("data-keys", PANE_KEYS),
            ("data-keydown-prevent-default", ""),
        ],
        &PANE_TABS_FIELD,
        items,
    )
}

/// tabpanel 2 つが共有する `role` の束縛点。値は `PaneTab::panel_attrs` の 1 つ目（2 つで同じ）。名前は a11y の契約が持つ。
pub const PANE_ROLE_FIELD: PartField = PartField {
    name: PANE_ROLE_BIND,
    kind: FieldKind::Bound,
};

/// tabpanel ごとの `aria-labelledby` の束縛点。並びは `PaneTab::ALL` と同じ。名前は `PaneTab::panel_labelledby_bind`。
pub const PANE_LABELLEDBY_FIELDS: [PartField; 2] = [
    PartField {
        name: PaneTab::Ops.panel_labelledby_bind(),
        kind: FieldKind::Bound,
    },
    PartField {
        name: PaneTab::Artifacts.panel_labelledby_bind(),
        kind: FieldKind::Bound,
    },
];

/// `tab` の tabpanel の `aria-labelledby` の束縛点。
pub const fn pane_labelledby_field(tab: PaneTab) -> PartField {
    match tab {
        PaneTab::Ops => PANE_LABELLEDBY_FIELDS[0],
        PaneTab::Artifacts => PANE_LABELLEDBY_FIELDS[1],
    }
}

/// tabpanel の束縛点の値。`field` が tabpanel の束縛点でなければ `None`。呼び出し元は `host::EngineHost` の `bound_value`。
pub fn pane_bound_value(field: &str, wide: bool) -> Option<&'static str> {
    if field == PANE_ROLE_FIELD.name {
        return Some(PaneTab::Ops.panel_attrs(wide).0);
    }
    PaneTab::ALL
        .into_iter()
        .find(|t| pane_labelledby_field(*t).name == field)
        .map(|t| t.panel_attrs(wide).1)
}

/// 取り付け点の `section` を tabpanel で包む。id は `PaneMount::pane_tab` から、`role`・`aria-labelledby` は幅から求める。
fn pane(mount: PaneMount, children: Vec<Node>, wide: bool) -> Node {
    let tab = mount.pane_tab();
    let (role, labelledby) = tab.panel_attrs(wide);
    // 束縛の組は a11y の検査と同じ定義（`PaneTab::panel_binds`）から作る。
    let binds = bind_attr_tokens(&tab.panel_binds());
    let mut section_attrs = vec![("data-testid", mount.testid())];
    // 領域の `aria-label` は左（成果物）だけに付ける。右の「案内とログ」「コマンドの入力」は TERM の担当である。
    if mount == PaneMount::Left {
        section_attrs.push(("aria-label", Region::Artifacts.aria_label()));
    }
    el(
        "div",
        vec![
            ("role", role),
            ("id", tab.panel_id()),
            ("aria-labelledby", labelledby),
            ("data-bind-attr", binds.as_str()),
        ],
        vec![el("section", section_attrs, children)],
    )
}

/// 枠を組む。`[tablist, 入れ物]` を返し、呼び出し側が root の子として並べる。
/// 入れ物の中の DOM 順は右→左にする。Tab の順を「右の主操作 → 右の補助 → 左の行 → 上部」にするためである（TASK-379 の決定。
/// #980 の 2026-11-21）。見た目の 2 列（1 列目が左）は `static/app.css` が tabpanel の id で列を指定して保つ。`selected` は 960px 未満で見せる領域、`changed` は
/// 見えていない間に変化があったタブ（SHELL-5）、`wide` は幅 960px 以上か（tabpanel の役割を外す。D-118）である。
pub fn frame(
    left: Vec<Node>,
    right: Vec<Node>,
    selected: PaneTab,
    changed: &[PaneTab],
    wide: bool,
) -> [Node; 2] {
    let panes = el(
        "div",
        vec![("class", PANES_CLASS)],
        vec![
            pane(PaneMount::Right, right, wide),
            pane(PaneMount::Left, left, wide),
        ],
    );
    [tablist(selected, changed), panes]
}

/// 上部の区画の CSS クラス。`static/app.css` の同名のクラスと一致させる（識別子は `data-testid` が持つ）。
pub const TOP_CLASS: &str = "sh-top";

/// 「練習用」の表示の CSS クラス。`static/app.css` の同名のクラスと一致させる。
pub const MOCK_CLASS: &str = "sh-mock";

/// 画面の枠の上部（`shell-top`）。「練習用」（`shell-mock`）を常に先頭に置く（TASK-523。SHELL-6・D-72）。
///
/// 教材が本物の環境と取り違えられないよう、どの Step・どの幅・通知の有無でも消えない表示にする。
/// 呼び出し元は `host::EngineHost::view` で、root の先頭の子として置く。tabpanel の外なので 960px 未満でも隠れない。
/// 静的なノードで、dirty の field にも registry にも入れない（要素の同一性。FEND-3）。
/// `role`・`aria-label` は付けない（a11y 契約の閉じた一覧を増やさない）。見えている文字ノードとして
/// アクセシビリティツリーに載る。文字は定数 [`MOCK_LABEL`] だけで、教材由来の値・利用者の入力は使わない。
///
/// 教材名（`shell-title`）・位置（`shell-position`）は [`top_place_list`] を `rest` に渡して「練習用」の後ろに足す（TASK-524）。
/// チェックポイントの操作の区画（`checkpoint_ops::checkpoint_section`）も `rest` で受ける（TASK-529）。
pub fn top_bar(rest: Vec<Node>) -> Node {
    let mut children = vec![el(
        "span",
        vec![
            ("data-testid", TopSection::Mock.testid()),
            ("class", MOCK_CLASS),
        ],
        vec![text(MOCK_LABEL)],
    )];
    children.extend(rest);
    el(
        "div",
        vec![
            ("data-testid", TopSection::Top.testid()),
            ("class", TOP_CLASS),
        ],
        children,
    )
}

/// 教材名・位置を入れる親のクラス。`static/app.css` の同名のクラスと一致させる。
pub const PLACE_CLASS: &str = "sh-place";

/// 教材名の CSS クラス。
pub const TITLE_CLASS: &str = "sh-title";

/// 位置の CSS クラス。
pub const POSITION_CLASS: &str = "sh-position";

/// 上部の教材名・位置の keyed list の field。`host::EngineHost` が、教材・位置が変わると dirty に積む。
pub const TOP_PLACE_FIELD: PartField = PartField {
    name: "top_place",
    kind: FieldKind::KeyedList,
};

/// 復習画面の開閉のボタンの `data-testid`（0 か 1 個）。
pub const REVIEW_TOGGLE_TESTID: &str = "review-toggle";

/// 復習画面を開くボタンの文言。
pub const REVIEW_OPEN_LABEL: &str = "復習";

/// 復習画面から戻るボタンの文言。
pub const REVIEW_CLOSE_LABEL: &str = "教材に戻る";

/// 位置の文字。章の ID と「Step M / K」を全角空白 1 つで区切る（D-72 の例 `CH-1　Step 3 / 6`）。Step の ID は出さない。
pub fn position_label(chapter: &str, p: StepPosition) -> String {
    format!("{chapter}\u{3000}Step {} / {}", p.m(), p.k())
}

/// 上部の教材名・位置（TASK-524。SHELL-8・D-72）。呼び出し元は `host::EngineHost::view` で、[`top_bar`] の `rest` に渡す。
///
/// registry の外の keyed list で、項目は 0〜3 件（教材名・位置・復習の開閉のボタン）。親は常に描き、項目の出し入れと差し替えだけで表す
/// （要素の同一性・全再描画の回避。FEND-3・FEND-15）。値は文字ノードにだけ入れ、`RawHtml` を使わない（教材由来の値）。
/// 位置は導けないときに出さない（`shell::check_position` の違反を作らない）。
/// `review` は復習画面を開いているかで、`None` はボタンを出さない。ボタンは鍵を固定し、開閉でフォーカスを保つ。
pub fn top_place_list(
    title: Option<&str>,
    pack_id: &str,
    pos: Option<(&str, StepPosition)>,
    review: Option<bool>,
) -> Node {
    let mut items = Vec::new();
    if let Some(t) = title {
        items.push((
            format!("title:{pack_id}"),
            el(
                "span",
                vec![
                    ("data-testid", TopSection::Title.testid()),
                    ("class", TITLE_CLASS),
                ],
                vec![text(t)],
            ),
        ));
    }
    if let Some((chapter, p)) = pos {
        let label = position_label(chapter, p);
        let [(ma, mv), (ka, kv)] = p.attrs();
        items.push((
            format!("position:{chapter}:{}:{}", p.m(), p.k()),
            el(
                "span",
                vec![
                    ("data-testid", TopSection::Position.testid()),
                    ("class", POSITION_CLASS),
                    (ma, mv.as_str()),
                    (ka, kv.as_str()),
                ],
                vec![text(&label)],
            ),
        ));
    }
    if let Some(open) = review {
        items.push((
            "review".to_owned(),
            el(
                "button",
                vec![
                    ("type", "button"),
                    ("data-testid", REVIEW_TOGGLE_TESTID),
                    (ACTION_ATTR, ACTION_TOGGLE_REVIEW),
                ],
                vec![text(if open {
                    REVIEW_CLOSE_LABEL
                } else {
                    REVIEW_OPEN_LABEL
                })],
            ),
        ));
    }
    keyed_view_or_notice("div", vec![("class", PLACE_CLASS)], &TOP_PLACE_FIELD, items)
}

#[cfg(test)]
mod place_tests {
    use super::*;

    #[test]
    fn label_has_fullwidth_space_and_no_step_id() {
        let p = StepPosition::new(3, 6).expect("p");
        assert_eq!(position_label("ch-1", p), "ch-1\u{3000}Step 3 / 6");
    }
}
