//! ビューの経路の接頭辞（`views.<ID>.root`。語彙 v1.12）の読み取りと、経路がその下にあるかの判定（PACK-55・D-153）。
//!
//! 呼び出し元は web の左の成果物と復習画面（`view_select::view_root` で解決した宣言を読む）である。
//! 教材の検査（`E-PARSE`・`E-VIEW-ROOT-TARGET`）も同じ読みを使う。
//!
//! contract に置く理由: 画面と教材の検査は同じ値の形と同じ接頭辞の判定を使うが、web から pack への
//! normal 依存は禁じられている（`docs/architecture.md` 第 4 節。前例は `view_body`・`view_kind`）。
//!
//! `Ir::views` は値をそのまま通す欄のため、`root` を足しても IR の型と `ir_format` は変わらない。
//! I/O も状態も持たない純関数だけで構成し、wasm32 でも動く。誤りの型は入力の値を持たない。
//!
//! 仕様の出典: submodule `docs/spec` は Fandhe-AI/fandhe-workshop-spec#67 を含む commit を指し、
//! そこで記録した D-153・PACK-55（ビューの宣言に経路の接頭辞 `root` を足す決定）を使う。

use serde_json::Value;

/// `views.<ID>.root` が読めない理由。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewRootReadError {
    /// 文字列ではない（`null` を含む）。
    NotAString,
    /// 空・先頭が `/`・末尾が `/` でない。
    BadShape,
}

/// 1 つのビューの宣言から `root` を読む。
///
/// - 戻り値: 鍵が無い・ビューが表でないときは `Ok(None)`（絞らない）。形の合う値は `Ok(Some(接頭辞))`
/// - エラー: 文字列でない値と、空・先頭が `/`・末尾が `/` でない値
pub fn read_view_root(view: &Value) -> Result<Option<&str>, ViewRootReadError> {
    let Some(v) = view.as_object().and_then(|m| m.get("root")) else {
        return Ok(None);
    };
    let s = v.as_str().ok_or(ViewRootReadError::NotAString)?;
    if s.is_empty() || s.starts_with('/') || !s.ends_with('/') {
        return Err(ViewRootReadError::BadShape);
    }
    Ok(Some(s))
}

/// 経路 `path` が接頭辞 `root` の下にあるか。`root` が `None` なら常に真（絞らない）。
///
/// `root` は末尾が `/` の値だけが通るため、`src/` は `src/a` を含み `srcx/a` と `src` は含まない。
pub fn is_under(path: &str, root: Option<&str>) -> bool {
    root.is_none_or(|r| path.starts_with(r))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_absent_as_none_and_valid_as_prefix() {
        assert_eq!(read_view_root(&json!({"kind": "file_tree"})), Ok(None));
        assert_eq!(read_view_root(&json!("file_tree")), Ok(None));
        assert_eq!(read_view_root(&json!({"root": "src/"})), Ok(Some("src/")));
        assert_eq!(read_view_root(&json!({"root": "a/b/"})), Ok(Some("a/b/")));
    }

    #[test]
    fn rejects_non_strings_and_bad_shapes() {
        for v in [json!(null), json!(3), json!(["src/"])] {
            assert_eq!(
                read_view_root(&json!({ "root": v })),
                Err(ViewRootReadError::NotAString)
            );
        }
        for s in ["", "/", "/src/", "src", "src/a"] {
            assert_eq!(
                read_view_root(&json!({ "root": s })),
                Err(ViewRootReadError::BadShape),
                "{s}"
            );
        }
    }

    #[test]
    fn prefix_match_needs_the_closing_separator() {
        assert!(is_under("src/a.txt", Some("src/")));
        assert!(is_under("src/x/y", Some("src/")));
        assert!(!is_under("srcx/a", Some("src/")));
        assert!(!is_under("src", Some("src/")));
        assert!(!is_under("other/c1", Some("src/")));
        assert!(is_under("other/c1", None));
        assert!(is_under("", None));
    }
}
