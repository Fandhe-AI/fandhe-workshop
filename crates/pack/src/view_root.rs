//! `views.<ID>.root`（ビューの経路の接頭辞。語彙 v1.12、PACK-55・D-153）の検査と診断への変換。
//!
//! `compile` と `validate` が呼ぶ。値の読み取りと接頭辞の判定は contract の `view_root` にあり、画面（web）と同じ
//! 関数を使う。本モジュールは次の 2 つを報告する。
//!
//! - 読めない `root`（文字列でない・空・先頭が `/`・末尾が `/` でない）: `E-PARSE`（item は `view:<ID>`）
//! - 指す入力（`ui_action`・`point_at`）の宛先の `path` が、宛先のビューの `root` の下に無い: `E-VIEW-ROOT-TARGET`。
//!   その行は画面に出ず Step を達成できないため、`left_pane` の設定によらず止める
//!
//! 診断の文面は固定の英語で、`root` の値は写さない。ビュー ID・経路は `safe_ident` を通るときだけ写す。
//!
//! 仕様の出典: submodule `docs/spec` の `16753ff5`。`views.root` の規定（D-153・PACK-55）は
//! Fandhe-AI/fandhe-workshop-spec#67 で入った。同じ commit までに REVIEW-8 へ、旧版が残っていないときに
//! 確かめた振る舞い（#2583 で実装し `docs/testing.md` 5.606 で確かめたもの）を足した spec#69 も含む。

use std::collections::BTreeSet;

use fandhe_workshop_contract::ir::{Node, Step};
use fandhe_workshop_contract::view_root::{is_under, read_view_root, ViewRootReadError};

use crate::diag::{DiagCode, Diagnostic};
use crate::left_pane::pointing_targets;
use crate::source::{safe_ident, LoadedPack, ScopeKind, WorkshopSrc};
use crate::validate::{diag, shown};

/// `workshop.views` の `root` を ID の順に読んで検査する。読めないビューごとに `E-PARSE` を 1 件返す。
pub fn check_view_roots(workshop_file: &str, w: &WorkshopSrc) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for (id, view) in &w.views {
        let Err(e) = read_view_root(view) else {
            continue;
        };
        let (item, name) = if safe_ident(id) {
            (format!("view:{id}"), id.as_str())
        } else {
            ("view".to_string(), "<id>")
        };
        let message = match e {
            ViewRootReadError::NotAString => format!("views.{name}.root must be a string"),
            ViewRootReadError::BadShape => format!(
                "views.{name}.root must be non-empty, must not start with / and must end with /"
            ),
        };
        out.push(diag(workshop_file, &item, DiagCode::Parse, message));
    }
    out
}

/// 展開の前の全スコープの全 Step で、宛先の経路が宛先のビューの `root` の下にあるかを検査する。
///
/// `${...}` が意味を持つのはモジュールの定義だけ（展開のときに引数が差し込まれる）。モジュールで `${` を含む宛先は
/// 展開の前に決まらないため飛ばし、[`check_root_targets_expanded`] が見る。章は差し込みをしないので `${` はただの
/// 文字で、画面と同じく文字のまま `root` と比べる。
pub fn check_root_targets(pack: &LoadedPack) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for scope in &pack.scopes {
        let before_expansion = scope.kind == ScopeKind::Module;
        for step in &scope.src.steps {
            check_step(
                &mut out,
                &pack.workshop,
                &scope.file,
                step,
                before_expansion,
            );
        }
    }
    out
}

/// 展開の後のモジュールの Step で同じ検査をする。診断は Step を定義したモジュールのファイルに付け、同じ内容は 1 件にする。
///
/// 引数の置換は 1 回だけなので、差し込んだ値の `${` は展開の後も文字のまま残る。画面は残った `${` も文字として
/// `root` と比べるため、ここでも飛ばさずに同じ判定をする。
pub fn check_root_targets_expanded(pack: &LoadedPack, nodes: &[Node]) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for node in nodes.iter().filter(|n| n.scope != "main") {
        let file = pack
            .scopes
            .iter()
            .find(|s| s.kind == ScopeKind::Module && s.src.id == node.unit)
            .map_or(pack.workshop_file.as_str(), |s| s.file.as_str());
        check_step(&mut out, &pack.workshop, file, &node.step, false);
    }
    let mut seen = BTreeSet::new();
    out.retain(|d| seen.insert(format!("{d:?}")));
    out
}

/// `before_expansion` が真のときだけ、`${` を含む宛先を展開の後の検査に回して飛ばす。
fn check_step(
    out: &mut Vec<Diagnostic>,
    w: &WorkshopSrc,
    file: &str,
    step: &Step,
    before_expansion: bool,
) {
    for (view, path) in pointing_targets(step) {
        if before_expansion && (view.contains("${") || path.contains("${")) {
            continue;
        }
        // 未定義のビューは `E-REF-VIEW`、読めない `root` は `E-PARSE` の持ち分。
        let Some(Ok(Some(root))) = w.views.get(view).map(read_view_root) else {
            continue;
        };
        if !is_under(path, Some(root)) {
            out.push(diag(
                file,
                &format!("step:{}", step.id),
                DiagCode::ViewRootTarget,
                format!(
                    "target path {} is outside the root of view {}",
                    shown(path),
                    shown(view)
                ),
            ));
        }
    }
}
