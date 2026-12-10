//! アプリのデモで補足（`detail`）を描かない種類の要素に `detail` を書いた教材の検査（`E-STRUCTURE`。#2558）。
//!
//! 要素の属性 `kind` を読むのはアプリのデモのビューだけで、補足を描くのは `field`・`item`・`text` だけである
//! （文字の行はラベルに続ける。`crates/web/src/app_demo_view.rs` の `part`・`content_b`）。`kind` に [`NO_DETAIL_KINDS`] を明示した要素に
//! 空でない `detail` を書くと画面に出ないため、作成者が気づけるよう `validate` だけが報告する（`compile` は呼ばない）。
//!
//! 静的な近似で、次は報告しない（誤検出を出さない側）。
//!
//! - `kind` の無い要素（他のビューのための `detail` と見分けられない）・`kind` が `${` を含む値
//! - `set_attr` で後から足した `detail`・`kind`（経路の突き合わせをしない）
//!
//! 診断は Step・開始点ごとに 1 件で、文面は固定の英語にし、属性値を写さない。

use fandhe_workshop_contract::effect::{Effect, EffectItem};
use serde_json::Value;

use crate::diag::{DiagCode, Diagnostic};
use crate::placed::step_effect_lists;
use crate::source::LoadedPack;
use crate::validate::diag;

/// アプリのデモで補足を描かない `kind` の語。web の `RowKind` の `heading`・`tab`・`button`。
pub const NO_DETAIL_KINDS: [&str; 3] = ["heading", "tab", "button"];

/// 診断の文面。試験と作成者向けの文書が同じ文を使う。
pub const APP_DEMO_DETAIL_HIDDEN: &str =
    "app_demo: detail is not shown for kind heading, tab or button";

/// 全スコープの開始点と Step を調べ、補足を描かない種類に `detail` を置く `put`・`replace` があれば 1 件ずつ返す。
pub fn check_app_demo_details(pack: &LoadedPack) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for scope in &pack.scopes {
        for start in &scope.src.starts {
            if has_hidden_detail(&start.effects) {
                let item = format!("start:{}", start.id);
                out.push(diag(
                    &scope.file,
                    &item,
                    DiagCode::Structure,
                    APP_DEMO_DETAIL_HIDDEN,
                ));
            }
        }
        for step in &scope.src.steps {
            if step_effect_lists(step).into_iter().any(has_hidden_detail) {
                let item = format!("step:{}", step.id);
                out.push(diag(
                    &scope.file,
                    &item,
                    DiagCode::Structure,
                    APP_DEMO_DETAIL_HIDDEN,
                ));
            }
        }
    }
    out
}

/// 効果の列に、補足を描かない種類で `detail` が空でない `put`・`replace` があるか。読めない項目は飛ばす。
fn has_hidden_detail(list: &[Value]) -> bool {
    list.iter().any(|v| {
        let Ok(item) = EffectItem::from_value(v) else {
            return false;
        };
        let attrs = match &item.effect {
            Effect::Put(p) | Effect::Replace(p) => &p.attrs,
            _ => return false,
        };
        let kind = attrs.get("kind").map(String::as_str);
        kind.is_some_and(|k| NO_DETAIL_KINDS.contains(&k))
            && attrs.get("detail").is_some_and(|d| !d.is_empty())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn put(attrs: Value) -> Value {
        json!({"put": {"path": "app/01", "attrs": attrs}})
    }

    #[test]
    fn detail_on_kinds_without_detail_is_found() {
        for k in NO_DETAIL_KINDS {
            assert!(
                has_hidden_detail(&[put(json!({"kind": k, "detail": "x"}))]),
                "{k}"
            );
        }
        let replace = json!({"replace": {"path": "a", "attrs": {"kind": "button", "detail": "x"}}});
        assert!(has_hidden_detail(&[replace]));
    }

    #[test]
    fn shown_or_unknown_cases_are_not_found() {
        let cases = [
            put(json!({"kind": "field", "detail": "x"})),
            put(json!({"kind": "item", "detail": "x"})),
            put(json!({"kind": "text", "detail": "x"})),
            put(json!({"detail": "x"})),
            put(json!({"kind": "button"})),
            put(json!({"kind": "button", "detail": ""})),
            put(json!({"kind": "${k}", "detail": "x"})),
            put(json!({"kind": "Button", "detail": "x"})),
            json!({"set_attr": {"path": "a", "attr": "detail", "value": "x"}}),
            json!({"put": 1}),
        ];
        for c in cases {
            assert!(!has_hidden_detail(std::slice::from_ref(&c)), "{c}");
        }
    }
}
