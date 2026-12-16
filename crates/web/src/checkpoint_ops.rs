//! チェックポイントの保存（端末の枠の上の区画 `shell-checkpoint`）と復帰（「…」のメニュー。`top_menu`）の操作（SHELL-13。TASK-529 1/2）の導出・復号・描画。
//!
//! 呼び出し元は `host::EngineHost` だけで、`view` が [`checkpoint_section`] と [`checkpoint_list`] を置き、`update` が
//! 前後の [`offer`] を比べて [`CHECKPOINT_OPS_FIELD`]・[`CHECKPOINT_LIST_FIELD`] を dirty に積み、押下を [`parse_restore_payload`] と今の提示で照合して
//! `Control::Save`・`Control::Restore` を core へ送る。保存・復帰の規則そのもの（EVT-12・MOD-9）は core の `checkpoint` が持つ。
//!
//! 枠の契約（`shell`。版 2）は変えない。`shell-checkpoint` の入れ物の識別子は契約済みで、中のボタンの名前は
//! `offers::ACTION_CHOOSE` と同じく `shell-` の名前空間の外で本モジュールが定める。ボタンの文言は定数と u32 の 10 進だけで、
//! 教材由来の値は入れない（SAFE-11）。
//!
//! 出す条件は、session があり、表示だけのモードでなく、現在の Step があること（欠けたら 0 件。fail-closed）。
//! 押下の payload は DOM 上で書き換えられうるので、復帰先は payload から作らず、今の提示（`state.checkpoints` の鍵）と
//! 完全一致したときだけ使う（SAFE-33 と同じ方針）。
//!
//! 一覧（2/2。TASK-529 2/2）: 復帰のボタンは、保存した時点の章の名前（題。無ければ ID）と Step の位置を文字に、章の ID と位置を属性
//! （[`CHECKPOINT_CHAPTER_ATTR`]・[`CHECKPOINT_M_ATTR`]・[`CHECKPOINT_K_ATTR`]）で持つ。値は `state.checkpoints` と IR だけから導き、
//! 時刻・乱数・DOM を使わない。履歴の `ops` から作り直した状態でも同じ値になるので、再読み込み・書き出し→読み込みの前後で一致する。
//! 位置が導けないときは項目を残し、位置だけを出さない（fail-closed）。
//!
//! 境界: 章の終わりの自動保存は core の `apply` が行い（TASK-339 1/2）一覧に出る。数の上限（200 件。SAVE-31）は core の保存が判定し、上限の後の保存は `Refused` で断る（保存のボタンは隠さず、右のログの 1 行で理由を示す。TASK-339 2/2）。ページ送りの位置は表示の状態で、再読み込みで 0 に戻る。

use fandhe_frontend_core::{el, text, Node};
use fandhe_workshop_contract::ir::Ir;
use fandhe_workshop_core::SessionState;

use crate::artifact_view::{ACTION_ATTR, PAYLOAD_ATTR};
use crate::list_policy::keyed_view_or_notice;
use crate::parts::{FieldKind, PartField};
use crate::shell::{StepPosition, TopSection};
use crate::shell_frame::position_label;
use crate::top_menu::CLOSE_MENU_ATTRS;
use crate::top_position::{chapter_name, top_position};

/// 保存の action の名前。payload は空だけを受ける。
pub const ACTION_SAVE_CHECKPOINT: &str = "save-checkpoint";

/// 復帰の action の名前。payload はチェックポイントの ID の 10 進（正規形）だけを受ける。
pub const ACTION_RESTORE_CHECKPOINT: &str = "restore-checkpoint";

/// 保存のボタンの `data-testid`（0 か 1 個）。
pub const SAVE_TESTID: &str = "checkpoint-save";

/// 復帰のボタンの `data-testid`（チェックポイントごとに 0 個以上）。
pub const RESTORE_TESTID: &str = "checkpoint-restore";

/// 復帰のボタンに載せる ID の属性名。試験が読むための値で、payload と同じ。
pub const CHECKPOINT_ATTR: &str = "data-checkpoint";

/// 復帰のボタンに載せる、保存した時点の章の ID の属性名。位置が導けたときだけ付く。
pub const CHECKPOINT_CHAPTER_ATTR: &str = "data-checkpoint-chapter";

/// 復帰のボタンに載せる、保存した時点の Step の M の属性名。
pub const CHECKPOINT_M_ATTR: &str = "data-checkpoint-m";

/// 復帰のボタンに載せる、保存した時点の Step の K の属性名。
pub const CHECKPOINT_K_ATTR: &str = "data-checkpoint-k";

/// 保存のボタンの文言。
pub const SAVE_LABEL: &str = "ここまでを保存";

/// 入れ物の CSS クラス。`static/app.css` の同名のクラスと一致させる。
pub const CHECKPOINT_CLASS: &str = "sh-checkpoint";

/// 保存のボタンの keyed list の field。提示が変わると `host::EngineHost` がこの名前を dirty に積む。
pub const CHECKPOINT_OPS_FIELD: PartField = PartField {
    name: "checkpoint_ops",
    kind: FieldKind::KeyedList,
};

/// メニューの中の一覧の keyed list の field。
pub const CHECKPOINT_LIST_FIELD: PartField = PartField {
    name: "checkpoint_list",
    kind: FieldKind::KeyedList,
};

/// メニューの中の一覧の `data-testid`。
pub const LIST_TESTID: &str = "checkpoint-list";

/// 1 ページに出す復帰のボタンの数。保存・ページ送りのボタンと合わせて 1 リストの目安（`LIST_ITEMS_TARGET`）に収める（FEND-22・D-46）。
/// 新しい側から数えて分け、チェックポイントの数に関わらず、どれにもページ送りで届く（上限で黙って切らない）。
pub const PAGE_SIZE: usize = 500;

/// ページ送りの action の名前。payload はページ番号（新しい側が 0）の 10 進（正規形）だけを受ける。
pub const ACTION_CHECKPOINT_PAGE: &str = "checkpoint-page";

/// 「古い側のページへ」のボタンの `data-testid`（0 か 1 個）。
pub const OLDER_TESTID: &str = "checkpoint-older";

/// 「新しい側のページへ」のボタンの `data-testid`（0 か 1 個）。
pub const NEWER_TESTID: &str = "checkpoint-newer";

/// 一覧の 1 項目。保存した位置は `state.checkpoints` と IR から導き、導けないときは `None`。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckpointEntry {
    /// チェックポイントの ID。
    pub id: u32,
    /// 保存した時点の（章の ID, 画面に出す章の名前, 位置）。名前は上部の位置と同じく章の題で、無ければ章の ID。
    pub place: Option<(String, String, StepPosition)>,
}

/// 復帰のボタンの文言。位置が導けたときは章の名前と位置を添える。
pub fn restore_label(id: u32, place: Option<&(String, String, StepPosition)>) -> String {
    match place {
        Some((_, name, p)) => {
            format!(
                "チェックポイント {id}（{}）に戻る",
                position_label(name, *p)
            )
        }
        None => format!("チェックポイント {id} に戻る"),
    }
}

/// 今提示する操作。前後で比べて dirty を積むための値で、出さないときは空の値。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CheckpointOffer {
    /// 保存のボタンを出すか。
    pub can_save: bool,
    /// 今のページで復帰のボタンを出すチェックポイント（ID の昇順）。
    pub entries: Vec<CheckpointEntry>,
    /// 今のページ（新しい側が 0）。ページ数に収まるよう丸めた値。
    pub page: usize,
    /// ページ数（チェックポイントが無いときは 0）。
    pub page_count: usize,
}

/// 状態から提示を導く。現在の Step が無いときは空（core の保存・復帰が no-op になるため）。処理中は止めない（EVT-12）。
/// `page` は希望のページで、ページ数を超えるときは最も古いページへ丸める。
pub fn offer(ir: &Ir, state: &SessionState, page: usize) -> CheckpointOffer {
    if state.run.current.is_none() {
        return CheckpointOffer::default();
    }
    let all: Vec<u32> = state.checkpoints.keys().map(|k| k.0).collect();
    let mut o = offer_for(&all, page);
    // 位置は今のページの窓にだけ導く（数千件でも窓の分だけ）。保存した時点の `run.current` から導き、今の Step には依らない。
    for e in &mut o.entries {
        e.place = state
            .checkpoints
            .iter()
            .find(|(k, _)| k.0 == e.id)
            .and_then(|(_, cp)| cp.run.current.as_ref())
            .and_then(|uid| top_position(ir, &uid.0))
            .map(|(c, p)| (c.clone(), chapter_name(ir, &c).to_owned(), p));
    }
    o
}

/// 昇順の ID の列とページから提示を導く（`offer` の本体。native の試験で多数の ID を直接与えるため分ける）。
pub fn offer_for(all: &[u32], page: usize) -> CheckpointOffer {
    let page_count = all.len().div_ceil(PAGE_SIZE);
    let page = page.min(page_count.saturating_sub(1));
    // 新しい側から page 番目の窓。窓の中は昇順のまま。
    let end = all.len().saturating_sub(page * PAGE_SIZE);
    let start = end.saturating_sub(PAGE_SIZE);
    CheckpointOffer {
        can_save: true,
        entries: all[start..end]
            .iter()
            .map(|&id| CheckpointEntry { id, place: None })
            .collect(),
        page,
        page_count,
    }
}

/// ページ送りの payload をページ番号に直す。正規形の 10 進（`"0"` は許す。先頭 `0` は断る）だけを受ける。
pub fn parse_page_payload(payload: &str) -> Option<usize> {
    let b = payload.as_bytes();
    if b.is_empty()
        || b.len() > 10
        || (b[0] == b'0' && b.len() > 1)
        || !b.iter().all(u8::is_ascii_digit)
    {
        return None;
    }
    payload.parse::<u32>().ok().map(|n| n as usize)
}

/// ページ送りの押下が今の提示のページ数に収まるときだけ、そのページを返す。
pub fn page_target(offer: &CheckpointOffer, page: usize) -> Option<usize> {
    (page < offer.page_count).then_some(page)
}

/// 復帰の payload を ID に直す。正規形の 10 進（空でない・数字だけ・10 桁以下・先頭が `0` でない・`u32` に収まる）だけを受ける。
/// ID は 1 から振られるので `"0"` も断る。
pub fn parse_restore_payload(payload: &str) -> Option<u32> {
    let b = payload.as_bytes();
    if b.is_empty() || b.len() > 10 || b[0] == b'0' || !b.iter().all(u8::is_ascii_digit) {
        return None;
    }
    payload.parse::<u32>().ok()
}

/// 押下が今の提示と一致するときだけ復帰先の ID を返す（SAFE-33）。
pub fn restore_target(offer: &CheckpointOffer, id: u32) -> Option<u32> {
    offer.entries.iter().any(|e| e.id == id).then_some(id)
}

/// ページ送りのボタン。文言は定数だけで、押下の payload は移動先のページ番号。
fn page_button(testid: &str, label: &str, target: usize) -> Node {
    let payload = target.to_string();
    el(
        "button",
        vec![
            ("type", "button"),
            ("data-testid", testid),
            (ACTION_ATTR, ACTION_CHECKPOINT_PAGE),
            (PAYLOAD_ATTR, payload.as_str()),
        ],
        vec![text(label)],
    )
}

/// `shell-checkpoint` の入れ物と保存のボタン。入れ物は常に描き、中の keyed list の項目の出し入れだけで表す（FEND-3）。
pub fn checkpoint_section(offer: &CheckpointOffer) -> Node {
    let items = offer
        .can_save
        .then(|| {
            let button = el(
                "button",
                vec![
                    ("type", "button"),
                    ("data-testid", SAVE_TESTID),
                    (ACTION_ATTR, ACTION_SAVE_CHECKPOINT),
                    (PAYLOAD_ATTR, ""),
                ],
                vec![text(SAVE_LABEL)],
            );
            ("save".to_owned(), button)
        })
        .into_iter()
        .collect();
    el(
        "div",
        vec![
            ("data-testid", TopSection::Checkpoint.testid()),
            ("class", CHECKPOINT_CLASS),
        ],
        vec![keyed_view_or_notice(
            "div",
            Vec::new(),
            &CHECKPOINT_OPS_FIELD,
            items,
        )],
    )
}

/// 「…」のメニューに置く、戻れるチェックポイントの一覧。並びはページ送り、続いて復帰の ID の昇順。
/// 項目の要素はボタンそのもので、フォーカスを保つため子にしない。
pub fn checkpoint_list(offer: &CheckpointOffer) -> Node {
    let mut items: Vec<(String, Node)> = Vec::new();
    if offer.page + 1 < offer.page_count {
        items.push((
            "older".to_owned(),
            page_button(OLDER_TESTID, "古いチェックポイントを表示", offer.page + 1),
        ));
    }
    if offer.page > 0 {
        items.push((
            "newer".to_owned(),
            page_button(NEWER_TESTID, "新しいチェックポイントを表示", offer.page - 1),
        ));
    }
    for e in &offer.entries {
        let id = e.id;
        let id_s = id.to_string();
        let mut attrs = vec![
            ("type", "button"),
            ("data-testid", RESTORE_TESTID),
            (ACTION_ATTR, ACTION_RESTORE_CHECKPOINT),
            (PAYLOAD_ATTR, id_s.as_str()),
            (CHECKPOINT_ATTR, id_s.as_str()),
        ];
        let m_s;
        let k_s;
        if let Some((chapter, _, p)) = &e.place {
            m_s = p.m().to_string();
            k_s = p.k().to_string();
            attrs.push((CHECKPOINT_CHAPTER_ATTR, chapter.as_str()));
            attrs.push((CHECKPOINT_M_ATTR, m_s.as_str()));
            attrs.push((CHECKPOINT_K_ATTR, k_s.as_str()));
        }
        attrs.extend(CLOSE_MENU_ATTRS);
        items.push((
            format!("restore:{id}"),
            el(
                "button",
                attrs,
                vec![text(restore_label(id, e.place.as_ref()))],
            ),
        ));
    }
    keyed_view_or_notice(
        "div",
        vec![("data-testid", LIST_TESTID), ("class", "sh-checkpoints")],
        &CHECKPOINT_LIST_FIELD,
        items,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payloadは正規形の10進だけ() {
        assert_eq!(parse_restore_payload("1"), Some(1));
        assert_eq!(parse_restore_payload("4294967295"), Some(u32::MAX));
        for bad in [
            "",
            "0",
            "01",
            "+1",
            " 1",
            "1 ",
            "12345678901",
            "4294967296",
            "a",
            "１",
        ] {
            assert_eq!(parse_restore_payload(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn 位置ありはラベルと属性に出て位置なしは文言だけに戻る() {
        let p = StepPosition::new(2, 6).unwrap();
        let o = CheckpointOffer {
            can_save: true,
            entries: vec![
                CheckpointEntry {
                    id: 1,
                    place: Some(("ch-1".to_owned(), "章の題".to_owned(), p)),
                },
                CheckpointEntry { id: 2, place: None },
            ],
            page: 0,
            page_count: 1,
        };
        let n = checkpoint_list(&o);
        let s = format!("{n:?}");
        assert!(
            s.contains("チェックポイント 1（章の題") && s.contains("Step 2 / 6）に戻る"),
            "{s}"
        );
        assert!(s.contains("チェックポイント 2 に戻る"), "{s}");
        assert_eq!(s.matches(CHECKPOINT_CHAPTER_ATTR).count(), 1, "{s}");
        assert_eq!(s.matches(CHECKPOINT_M_ATTR).count(), 1, "{s}");
        assert_eq!(s.matches(CHECKPOINT_K_ATTR).count(), 1, "{s}");
        assert!(crate::shell::check_no_undefined(&n).is_ok());
        assert!(crate::a11y::check_no_undefined(&n).is_ok());
    }

    #[test]
    fn 提示なしは入れ物だけで項目を持たない() {
        let s = format!("{:?}", checkpoint_section(&CheckpointOffer::default()));
        assert!(s.contains("shell-checkpoint"), "{s}");
        assert!(!s.contains(SAVE_TESTID), "{s}");
        let s = format!("{:?}", checkpoint_list(&CheckpointOffer::default()));
        assert!(
            s.contains(LIST_TESTID) && !s.contains(RESTORE_TESTID),
            "{s}"
        );
    }

    #[test]
    fn 提示ありは保存1と復帰の個数で検査器を通る() {
        let o = CheckpointOffer {
            can_save: true,
            entries: vec![
                CheckpointEntry { id: 1, place: None },
                CheckpointEntry { id: 2, place: None },
            ],
            page: 0,
            page_count: 1,
        };
        let n = checkpoint_list(&o);
        let s = format!("{n:?}");
        assert_eq!(s.matches(RESTORE_TESTID).count(), 2, "{s}");
        assert!(!s.contains(SAVE_TESTID), "{s}");
        let save = format!("{:?}", checkpoint_section(&o));
        assert_eq!(save.matches(SAVE_TESTID).count(), 1, "{save}");
        assert!(!save.contains(RESTORE_TESTID), "{save}");
        assert!(crate::shell::check_no_undefined(&n).is_ok());
        assert!(crate::a11y::check_no_undefined(&n).is_ok());
        assert_eq!(restore_target(&o, 2), Some(2));
        assert_eq!(restore_target(&o, 999), None);
    }

    #[test]
    fn 数千件でも最新の復帰にページ送りで届く() {
        // 4,096 件超（keyed list の上限を超える数）。
        let all: Vec<u32> = (1..=5_000).collect();
        let mut seen = std::collections::BTreeSet::new();
        let first = offer_for(&all, 0);
        assert_eq!(first.page_count, 10);
        assert_eq!(first.entries.last().map(|e| e.id), Some(5_000));
        for p in 0..first.page_count {
            let o = offer_for(&all, p);
            let n = checkpoint_list(&o);
            let s = format!("{n:?}");
            // 1 リストは目安以内で、上限超過の通知（打ち切り）は出ない。
            assert!(o.entries.len() + 3 <= crate::list_policy::LIST_ITEMS_TARGET);
            assert!(!s.contains("limit"), "{s}");
            assert_eq!(s.matches(RESTORE_TESTID).count(), o.entries.len(), "{s}");
            assert_eq!(s.matches(OLDER_TESTID).count(), usize::from(p + 1 < 10));
            assert_eq!(s.matches(NEWER_TESTID).count(), usize::from(p > 0));
            seen.extend(o.entries.iter().map(|e| e.id));
        }
        assert_eq!(seen.len(), 5_000);
        // 範囲外のページは最も古いページへ丸める。
        assert_eq!(offer_for(&all, 99).page, 9);
        assert_eq!(page_target(&first, 10), None);
        assert_eq!(page_target(&first, 9), Some(9));
        assert_eq!(parse_page_payload("0"), Some(0));
        assert_eq!(parse_page_payload("01"), None);
        assert_eq!(parse_page_payload("-1"), None);
        assert_eq!(parse_page_payload(""), None);
    }
}
