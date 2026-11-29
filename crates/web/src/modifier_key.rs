//! 推定した OS に合う修飾キーの表示の文言（決定 D-48・JUDGE-28。TASK-285 1/2）。
//!
//! core の [`LearnerOs`]（User-Agent からの推定）を受け、画面に出す固定の文字列だけを返す純関数を置く。
//! 呼び出し元は `hello` の入力欄の操作の説明（`op-guide`。貼り付けの項目が `key-hint`）で、後続のヒントへの適用
//! （TASK-456）も同じ関数を使う。User-Agent そのものは受け取らず、画面にも属性にも出さない。
//! 推定できない OS（`Unknown`）は修飾キーを出さず、OS を選ぶよう促す（Ctrl に倒さない）。
//! 受講者が選ぶ欄（`os-select`。TASK-285 2/2）の値と OS の対応も、この 1 か所に置く。

use fandhe_workshop_core::learner_os::LearnerOs;

/// 修飾キーの語。Mac は `Cmd`、Windows は `Ctrl`、推定できなければ `None`。
#[must_use]
pub fn modifier_label(os: LearnerOs) -> Option<&'static str> {
    match os {
        LearnerOs::Mac => Some("Cmd"),
        LearnerOs::Windows => Some("Ctrl"),
        LearnerOs::Unknown => None,
    }
}

/// 貼り付けのキーの案内文。修飾キーが決まらないときは、Cmd・Ctrl を出さず OS を選ぶよう促す。
#[must_use]
pub fn paste_key_hint(os: LearnerOs) -> &'static str {
    match os {
        LearnerOs::Mac => "貼り付け: Cmd+V",
        LearnerOs::Windows => "貼り付け: Ctrl+V",
        LearnerOs::Unknown => "OS を選ぶと、貼り付けのキーが表示されます",
    }
}

/// 修飾キーを使わない 4 つの操作の案内（`op-guide` の項目。A11Y-25）。キーごとに 1 項目で、「キー: 働き」の形にする。
pub const OPERATION_KEYS: [&str; 4] = [
    "Enter: 送信",
    "Shift+Enter: 改行",
    "Tab: 補完",
    "Esc: 処理中は停止、候補が開いていれば閉じる、それ以外は取り消し",
];

/// 操作の説明の「キー: 働き」の区切りの「:」に付けるクラス（`hello` が描き、`app.css` が見た目からだけ隠す。#2277）。
pub const KEY_SEP_CLASS: &str = "sh-key-sep";

/// コピーのキーの案内（`op-guide` の項目）。推定できない OS では空の文字（項目を出さない）で、
/// OS を選ぶ促しは貼り付けの案内（[`paste_key_hint`]）の 1 か所だけに出す。
#[must_use]
pub fn copy_key_hint(os: LearnerOs) -> &'static str {
    match os {
        LearnerOs::Mac => "コピー: Cmd+C",
        LearnerOs::Windows => "コピー: Ctrl+C",
        LearnerOs::Unknown => "",
    }
}

/// 操作プロファイルの説明（`op-guide`。A11Y-25）の項目を画面の順に返す。4 つの操作（[`OPERATION_KEYS`]）、
/// コピー（[`copy_key_hint`]）、貼り付け（[`paste_key_hint`]。`key-hint`）の順で、修飾キーの語は [`modifier_label`] と一致する。
/// 貼り付けの案内は説明の中の 1 項目で、説明の外に重ねて出さない（#2295）。記号は使わず文字だけで示す（D-79）。
#[must_use]
pub fn operation_guide(os: LearnerOs) -> [&'static str; 6] {
    let [enter, shift_enter, tab, esc] = OPERATION_KEYS;
    [
        enter,
        shift_enter,
        tab,
        esc,
        copy_key_hint(os),
        paste_key_hint(os),
    ]
}

/// 選ぶ欄の option の値。`Unknown` は選択肢ではない（空の option で表す）。
#[must_use]
pub fn os_choice_value(os: LearnerOs) -> Option<&'static str> {
    match os {
        LearnerOs::Mac => Some("mac"),
        LearnerOs::Windows => Some("windows"),
        LearnerOs::Unknown => None,
    }
}

/// 選ぶ欄の `change` の payload を OS にする。`mac`・`windows` の完全一致だけを受け、
/// 空・未知・大文字違いは `None`（信頼できない入力として何もしない）。
#[must_use]
pub fn parse_os_choice(payload: &str) -> Option<LearnerOs> {
    match payload {
        "mac" => Some(LearnerOs::Mac),
        "windows" => Some(LearnerOs::Windows),
        _ => None,
    }
}
