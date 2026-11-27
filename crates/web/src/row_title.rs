//! 世界状態の要素の題（受講者に見せる行の名前）を引く唯一の口（#2287・#2288）。
//!
//! 呼び出し元は左の行の読み方（`product_rows::read_cell`）・復習の一覧（`engine_parts::ReviewPart`）・
//! 右のログの画面操作の行（`log_lines::ui_labels`）の 3 か所。どれも同じ規則で題を引き、内部の経路を受講者に
//! 見せるのは題が無いときだけにする。左右のどちらの状態も持たない共有の部品で、`tests/pane_isolation.rs` の
//! 左右の一覧には入れない（要素は呼び出し側が自分の導出から渡す）。
//!
//! 規則（仮置き。確定は `docs/views.md` の未決の事項、記録は #2059）: 要素の属性 `title` を題とし、
//! 要素が無いか `title` が無ければ経路を返す。値は教材由来の信頼できない文字列で、文字ノードとしてだけ描く（SAFE-11）。

use fandhe_workshop_core::world::Element;

/// 題を読む属性の名前。
pub const TITLE_ATTR: &str = "title";

/// 経路 `path` にある要素 `element` の題。題が無ければ経路をそのまま返す。
pub fn row_label<'a>(path: &'a str, element: Option<&'a Element>) -> &'a str {
    element
        .and_then(|e| e.attrs.get(TITLE_ATTR))
        .map_or(path, String::as_str)
}
