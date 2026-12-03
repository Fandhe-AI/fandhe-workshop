//! 周の印 `pack.round_starts` と学習目標の短い名前 `pack.lo_titles` の検査（語彙 v1.10。REVIEW-11）。
//!
//! `compile` と `validate` の両方が呼ぶ。診断の文面は固定文で、教材の値を写さない。

use crate::diag::{DiagCode, Diagnostic};
use crate::source::{LoadedPack, ScopeKind};
use crate::validate::diag;

/// 周の始まりが「2 つ目以降の章」を指すことと、短い名前が空でないことを検査する。
pub(crate) fn check_rounds(pack: &LoadedPack) -> Vec<Diagnostic> {
    let info = &pack.workshop.pack;
    let chapters: Vec<&str> = pack
        .scopes
        .iter()
        .filter(|s| s.kind == ScopeKind::Chapter)
        .map(|s| s.src.id.as_str())
        .collect();
    let mut out = Vec::new();
    let mut add = |item: &str, message: &str| {
        out.push(diag(
            &pack.workshop_file,
            item,
            DiagCode::Structure,
            message,
        ));
    };
    for id in &info.round_starts {
        match chapters.iter().position(|c| c == id) {
            Some(0) => add(
                "pack:round_starts",
                "the first chapter is always round 1 and must not be listed in pack.round_starts",
            ),
            Some(_) => {}
            None => add(
                "pack:round_starts",
                "pack.round_starts must list existing chapter ids",
            ),
        }
    }
    if info
        .lo_titles
        .iter()
        .any(|(lo, title)| lo.trim().is_empty() || title.trim().is_empty())
    {
        add(
            "pack:lo_titles",
            "pack.lo_titles must not contain an empty id or title",
        );
    }
    out
}
