//! 枠の履歴の書き出し・読み込みの操作の描画（TASK-531 1/2。SHELL-15）。
//!
//! 呼び出し元は `host::EngineHost::view` だけで、「…」のメニュー（`top_menu`）の中に [`history_ops`] と、その直後に
//! [`restart_op`] を置く。
//! tabpanel の外なので、幅 960px 未満でもどちらのタブからも開ける。
//! 識別子・action の名前・宛先の形は `shell`（版 1）が固定済みで、本モジュールは従う側である。
//!
//! フレームワークの属性の検査（`is_safe_url`）は `blob:` の `href` を落とすため、リンクの URL は `data-export-url`（[`EXPORT_URL_ATTR`]）に
//! 載せ、`static/app.js` が `a.href` へ写す（`setAttribute` は使わない）。写すのは `blob:<自分のオリジン>/` で始まる値だけである。
//! 書き出しは 2 段である。「履歴を書き出す」ボタン（`shell-export`）を押すとホストが `export_live` の関門を通し、出せるときだけ
//! `blob:` URL のリンク（`export-download`）が現れる。受講者がそのリンクを押してダウンロードする。プログラムからの
//! `.click()` と属性の書き込みは `tests/no_hidden_triggers.rs` が禁じているため、押下を受講者の操作に残す。
//! 出せないとき（秘密情報の警告の間・履歴が無い）は、リンクの代わりに固定の短い文（`export-status`）を出す。
//! リンクと文は同じ keyed list（[`EXPORT_RESULT_FIELD`]。項目は 0 か 1 件）に置き、履歴が変わるとホストが外す。
//!
//! 書き出し・読み込みは `details` の折りたたみ（見出し「履歴」。[`HISTORY_TOGGLE_TESTID`]）に入れ、既定は閉じる（#2293）。開いた直後の
//! 画面で本文より先に同じ重さで並ばないようにするためである。閉じている間は中の操作が描かれず Tab でも止まらないので、
//! 入力欄からの Shift+Tab は見出しに止まる。開閉は `details` の既定の動作（click・Enter・Space）だけで、ホストは状態を持たない
//! （`ops`・履歴・保存先に書かない）。静的なノードなので、描き直しで開閉が戻ることもない（FEND-3）。
//!
//! 削除のボタン（`shell-delete`。TASK-539 1/2）は「最初からやり直す」の名で、折りたたみの外の直後に置く（D-148。#2524）。
//! やり直しの手段として、「…」を開けば畳みを開かずに見える。`static/app.css` の `sh-history-delete` で線の種類を変えて、
//! ほかの項目と同じ見た目で並ばないようにする（#2293）。押すと確認の通知（`shell_notice`）が出るだけで、何も消さない。
//! 見るだけの記録を開いている間は押しても何も起きないため、`disabled` にして理由の文を添える。
//!
//! 読み込みは、`shell-import` の入れ物（`data-action="import-history"`。契約の要求）の中に `label` と `input[type=file]` を置く。
//! 入れ物は `display: contents`（`static/app.css`）で箱を持たず、クリックの起点にならない。label・input は上流の
//! 「対話要素の境界」で止まるため、ファイル画面を開くクリックでは `import-history` が届かない（空の本文と区別できないため。
//! 届くと何もしていないのに開かない通知が出る）。ファイルの本文は `static/app.js` が読んで `import_history`（wasm 書き出し）で
//! 届け、Rust は DOM の値を読まない（BUILD-6）。`data-payload` は置かない（`shell` の `import-payload-in-dom`）。

use fandhe_frontend_core::{el, text, Node};

use crate::artifact_view::ACTION_ATTR;
use crate::list_policy::keyed_view_or_notice;
use crate::parts::{FieldKind, PartField};
use crate::shell::{ShellOp, ACTION_DELETE_HISTORY, ACTION_EXPORT_HISTORY, ACTION_IMPORT_HISTORY};

/// 書き出しの結果（リンクか文。0 か 1 件）の keyed list の field。変わると `host::EngineHost` がこの名前を dirty に積む。
pub const EXPORT_RESULT_FIELD: PartField = PartField {
    name: "export_result",
    kind: FieldKind::KeyedList,
};

/// 削除のボタンと、押せない理由の文の keyed list の field。見るだけの記録を開く・やめるときに `host::EngineHost` が dirty に積む。
pub const HISTORY_DELETE_FIELD: PartField = PartField {
    name: "history_delete",
    kind: FieldKind::KeyedList,
};

/// 操作の入れ物（`details`）の識別子。
pub const HISTORY_OPS_TESTID: &str = "history-ops";
/// 折りたたみの見出し（`summary`）の識別子。
pub const HISTORY_TOGGLE_TESTID: &str = "history-toggle";
/// 折りたたみの見出しの文字。
pub const HISTORY_TOGGLE_LABEL: &str = "履歴";
/// 書き出しのリンクの識別子。
pub const EXPORT_DOWNLOAD_TESTID: &str = "export-download";
/// 書き出せないときの文の識別子。
pub const EXPORT_STATUS_TESTID: &str = "export-status";

/// 書き出しのボタンの文字。
pub const EXPORT_LABEL: &str = "履歴を書き出す";
/// 削除のボタンの文字（SHELL-38・D-148）。押した結果（最初の Step から始まる）で示し、消えるものは確認の文が示す。
pub const DELETE_LABEL: &str = "最初からやり直す";
/// 見るだけの記録を開いている間、削除のボタンが押せない理由の文。
pub const DELETE_DISABLED_REASON: &str = "見るだけの間は使えません";
/// 読み込みの label の文字。
pub const IMPORT_LABEL: &str = "履歴を読み込む";
/// 読み込みで選べるファイルの種類（`input` の `accept`）。
const IMPORT_ACCEPT: &str = "application/json,.json";

/// リンクの URL を載せる属性。`href` には直接書けない（上流が `blob:` を落とす）ため、`app.js` が `href` へ写す。
pub const EXPORT_URL_ATTR: &str = "data-export-url";

/// 書き出しの結果 1 件。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExportResult<'a> {
    /// 受講者が押すリンク。URL はホストが作った `blob:` URL（`data-export-url` に載せる）、`file_name` は `history_export::file_name` の値。
    Link {
        /// `blob:` URL。
        href: &'a str,
        /// 保存するファイルの名前。
        file_name: &'a str,
    },
    /// 出せない理由の固定の文。
    Status(&'static str),
}

/// 枠の書き出し・読み込みの操作。`result` は書き出しの結果（無ければ項目 0 件）。
#[must_use]
pub fn history_ops(result: Option<&ExportResult<'_>>) -> Node {
    let items: Vec<(String, Node)> = result
        .map(|r| match r {
            ExportResult::Link { href, file_name } => (
                (*href).to_owned(),
                el(
                    "a",
                    vec![
                        ("data-testid", EXPORT_DOWNLOAD_TESTID),
                        (EXPORT_URL_ATTR, href),
                        ("download", file_name),
                        ("class", "sh-history-link"),
                    ],
                    vec![text(crate::history_export::LINK_LABEL)],
                ),
            ),
            ExportResult::Status(message) => (
                "status".to_owned(),
                el(
                    "p",
                    vec![("data-testid", EXPORT_STATUS_TESTID)],
                    vec![text(*message)],
                ),
            ),
        })
        .into_iter()
        .collect();
    let export = el(
        "button",
        vec![
            ("type", "button"),
            ("data-testid", ShellOp::Export.testid()),
            (ACTION_ATTR, ACTION_EXPORT_HISTORY),
        ],
        vec![text(EXPORT_LABEL)],
    );
    let result_list = keyed_view_or_notice(
        "div",
        vec![("class", "sh-history-result")],
        &EXPORT_RESULT_FIELD,
        items,
    );
    let import = el(
        "div",
        vec![
            ("data-testid", ShellOp::Import.testid()),
            (ACTION_ATTR, ACTION_IMPORT_HISTORY),
            ("class", "sh-import"),
        ],
        vec![el(
            "label",
            vec![("class", "sh-import-label")],
            vec![
                text(IMPORT_LABEL),
                el(
                    "input",
                    vec![("type", "file"), ("accept", IMPORT_ACCEPT)],
                    vec![],
                ),
            ],
        )],
    );
    el(
        "details",
        vec![("data-testid", HISTORY_OPS_TESTID), ("class", "sh-history")],
        vec![
            el(
                "summary",
                vec![("data-testid", HISTORY_TOGGLE_TESTID)],
                vec![text(HISTORY_TOGGLE_LABEL)],
            ),
            el(
                "div",
                vec![("class", "sh-history-body")],
                vec![export, result_list, import],
            ),
        ],
    )
}

/// 削除の要求のボタン（「最初からやり直す」）と、押せない理由の文。`view_only` は見るだけの記録を開いているか。
#[must_use]
pub fn restart_op(view_only: bool) -> Node {
    // 削除の要求。押しても確認の通知を出すだけで何も消さない（確定は通知の「削除する」。`EngineHost::delete_confirm`）。
    // 書き出し・読み込みの直後に置き、上部には置かない（SHELL-38・D-75・D-148）。`data-payload` は持たない。
    let mut delete_attrs = vec![
        ("type", "button"),
        ("data-testid", ShellOp::DeleteHistory.testid()),
        (ACTION_ATTR, ACTION_DELETE_HISTORY),
    ];
    if view_only {
        delete_attrs.push(("disabled", ""));
    }
    let mut delete_items = vec![(
        "delete".to_owned(),
        el("button", delete_attrs, vec![text(DELETE_LABEL)]),
    )];
    if view_only {
        let reason = el("p", vec![], vec![text(DELETE_DISABLED_REASON)]);
        delete_items.push(("reason".to_owned(), reason));
    }
    keyed_view_or_notice(
        "div",
        vec![("class", "sh-history-delete")],
        &HISTORY_DELETE_FIELD,
        delete_items,
    )
}

/// 選んだファイルのバイト列を、読み込みの配送に載せる本文の文字列にする（SHELL-15・SAFE。入力の検証は `parse_history_json` が持つ）。
///
/// JS 側で文字列にすると不正な UTF-8 が U+FFFD に置換されて検証をすり抜けるため、バイト列のまま受けてここで検証する。
/// UTF-8 として読めるものはそのまま文字列にする。読めないものは、`parse_history_json` と同じ理由（途切れ → `truncated`、
/// それ以外 → `not_json`）で断られる固定の本文に置き換える（置換した文字で通ることはない）。大きさ・入れ子の上限の理由は
/// UTF-8 の検査より先に出るので、その場合は `same_shape_ascii` で長さと括弧・引用符の並びを保つ本文にし、同じ理由で
/// 断られるようにする（`from_utf8_lossy` は U+FFFD で長さが変わり、入れ子の理由が大きさの理由に変わりうるため使わない）。
/// 本文は出力しない。
#[must_use]
pub fn import_body(bytes: &[u8]) -> String {
    use fandhe_workshop_contract::load_reason::LoadReason;
    match String::from_utf8(bytes.to_vec()) {
        Ok(text) => text,
        Err(_) => match fandhe_workshop_core::history_load::parse_history_json(bytes) {
            Err(LoadReason::Truncated) => "{".to_owned(),
            Err(LoadReason::NotJson) => "\u{1}".to_owned(),
            _ => same_shape_ascii(bytes),
        },
    }
}

/// 不正な UTF-8 のバイトを 1 バイトずつ ASCII の `?` に置き換える。長さはバイト単位で変わらず、深さの検査
/// （`json_depth`）が見る ASCII の `"`・`\`・括弧の位置も変わらないため、大きさ・入れ子の判定は元のバイト列と同じになる。
fn same_shape_ascii(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len());
    for chunk in bytes.utf8_chunks() {
        out.push_str(chunk.valid());
        out.extend(std::iter::repeat_n('?', chunk.invalid().len()));
    }
    out
}

/// `import_body` の本文を読み込みの操作にする（`glue::import_history` の配送の 1 か所）。
#[must_use]
pub fn import_op(bytes: &[u8]) -> crate::shell::ShellAction {
    crate::shell::ShellAction::Import(import_body(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dump(n: &Node) -> String {
        format!("{n:?}")
    }

    #[test]
    fn 結果なしは項目を持たず操作は1つずつ() {
        let n = history_ops(None);
        let s = dump(&n);
        assert_eq!(s.matches("shell-export").count(), 1, "{s}");
        assert_eq!(s.matches("shell-import").count(), 1, "{s}");
        assert!(!s.contains("shell-delete"), "削除は畳みの外に置く: {s}");
        assert!(!s.contains(EXPORT_DOWNLOAD_TESTID), "{s}");
        assert!(!s.contains(EXPORT_STATUS_TESTID), "{s}");
        assert!(crate::shell::check_no_undefined(&n).is_ok());
        assert!(crate::a11y::check_no_undefined(&n).is_ok());
    }

    #[test]
    fn リンクは_url_と_download_を持ち_href_は直接書かない() {
        let r = ExportResult::Link {
            href: "blob:x/1",
            file_name: "f.json",
        };
        let n = history_ops(Some(&r));
        let s = dump(&n);
        assert!(s.contains("blob:x/1") && s.contains("f.json"), "{s}");
        assert!(s.contains(EXPORT_URL_ATTR), "{s}");
        assert!(!s.contains("\"href\""), "{s}");
        assert_eq!(s.matches(EXPORT_DOWNLOAD_TESTID).count(), 1, "{s}");
        assert!(crate::shell::check_no_undefined(&n).is_ok());
        assert!(crate::a11y::check_no_undefined(&n).is_ok());
    }

    #[test]
    fn 削除のボタンは_payload_を持たず1つだけ() {
        let s = dump(&restart_op(false));
        assert_eq!(s.matches("shell-delete").count(), 1, "{s}");
        assert_eq!(s.matches("\"delete-history\"").count(), 1, "{s}");
        assert!(s.contains(DELETE_LABEL), "{s}");
        assert_eq!(s.matches(&format!("data-{}", "payload")).count(), 0, "{s}");
    }

    #[test]
    fn 文は固定の文を出す() {
        let r = ExportResult::Status(crate::history_export::EMPTY_STATUS);
        let s = dump(&history_ops(Some(&r)));
        assert!(s.contains(crate::history_export::EMPTY_STATUS), "{s}");
        assert!(!s.contains(EXPORT_DOWNLOAD_TESTID), "{s}");
    }

    #[test]
    fn 読み込みの入れ物は_payload_を持たない() {
        let s = dump(&history_ops(None));
        assert_eq!(s.matches(&format!("data-{}", "payload")).count(), 0, "{s}");
        assert_eq!(s.matches("import-history").count(), 1, "{s}");
    }

    #[test]
    fn 不正な_utf8_は置換されず理由つきで断られる() {
        use fandhe_workshop_core::history_load::parse_history_json;
        // JSON の文字列の中の不正なバイト（0xFF）。置換されると正常な JSON になってしまう形。
        let bad = b"{\"a\":\"x\xFFy\"}";
        let body = import_body(bad);
        assert_eq!(
            parse_history_json(body.as_bytes()).unwrap_err(),
            parse_history_json(bad).unwrap_err()
        );
        assert!(!body.contains('\u{FFFD}'));
        // 末尾で途切れた列は truncated。
        let cut = b"{\"a\":\"\xE3\x81";
        assert_eq!(
            parse_history_json(import_body(cut).as_bytes()).unwrap_err(),
            parse_history_json(cut).unwrap_err()
        );
        // 正しい UTF-8 はそのまま。
        assert_eq!(import_body("{\"a\":\"あ\"}".as_bytes()), "{\"a\":\"あ\"}");
    }

    #[test]
    fn 上限の理由で断られる不正な_utf8_は長さを保ち同じ理由で断られる() {
        use fandhe_workshop_contract::limits::{MAX_HISTORY_BYTES, MAX_JSON_DEPTH};
        use fandhe_workshop_core::history_load::parse_history_json;
        let max = usize::try_from(MAX_HISTORY_BYTES).unwrap_or(usize::MAX);
        // 大きさ: 上限 + 1 バイトの読み取り（`history_read_limit`）で、不正なバイトと途切れた列を含む形。
        let mut large = b"{\"a\":\"".to_vec();
        large.resize(max + 1 - 3, b'x');
        large.extend_from_slice(b"\xFF\xE3\x81");
        // 入れ子: 上限ちょうどの長さで、不正なバイトを U+FFFD（3 バイト）にすると上限を超える形。
        let mut deep = vec![b'['; MAX_JSON_DEPTH + 1];
        deep.extend_from_slice(b"\"");
        deep.resize(max, 0xFF);
        for bad in [large, deep] {
            let reason = parse_history_json(&bad).unwrap_err();
            let body = import_body(&bad);
            assert_eq!(body.len(), bad.len());
            assert!(!body.contains('\u{FFFD}'));
            assert_eq!(parse_history_json(body.as_bytes()).unwrap_err(), reason);
        }
    }
}
