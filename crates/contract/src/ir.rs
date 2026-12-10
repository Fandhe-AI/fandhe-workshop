//! 実行時に読む IR（JSON）の型。`ir_format` 1 と 2 の契約である。
//!
//! pack の `compile` が書き出し、core の `load_ir` が読む。両者が共有する置き場として contract に置く
//! （`docs/architecture.md` 第 6 節の判定規則 1）。連想配列は `BTreeMap`（`serde_json::Value` の
//! `Object` も同様）で、キーの順が決定的になる。これが、同じ教材から同じバイト列を作る前提である。
//! バイト列の形（整形した JSON と末尾の改行 1 つ）は [`to_canonical_json`] が持つ。
//!
//! # 版 1 の固定（TASK-41、PACK-24）
//!
//! `ir_format` は 1 のまま保ち、語彙の追加（v1.1〜v1.3）は任意の欄の加算だけで行う。
//!
//! - 版 1 の後に足す欄は、`Option` か空を既定値とする型にし、`#[serde(default, skip_serializing_if = ...)]`
//!   を付ける。既定値のときは書き出さない。新しい項目を使わない教材パックは、バイト単位で同じ IR になる
//! - 既存の欄の名前・型・意味・必須かどうかは変えない。消す・改名する・必須にする変更は
//!   `ir_format` の版上げ（TASK-60）として扱う
//! - 版 1 の構造の欄は、空でも常に書き出す（`Ir` の最上位の表・`Start::effects`・`Instance::args`）。
//!   明示した空の値と省略は同じバイト列になる
//! - 読むときは `null` を `None` として受ける（試作の golden が `null` を含むため）。未知の欄は拒否する
//! - 固定しないもの: 語彙の中身（[`serde_json::Value`] のまま通す欄。TASK-42 以降）、モジュールの展開
//!   （TASK-50）
//!
//! # 版 2（TASK-60、D-51・D-52）
//!
//! 版 2 は、Step の本文（`body`・`body_levels`）と練習データの内容を、ビルド時に安全な木（[`crate::doc`]）に
//! 変えて載せる。実行時に Markdown は解釈しない。木の欄は IR 専用の型だけに置く
//! （[`Node::body_doc`]・[`Node::body_levels_doc`]・[`Ir::fixture_docs`]）。人が書く層と共有する
//! [`Step`]・[`FixtureDef`] に置くと、作成者が変換器を通らない木を直接書けてしまうため。
//!
//! - 版 2 の欄はすべて空を既定値とし、空なら書き出さない。木を使わない教材パックは、版 1 とバイト単位で
//!   同じ IR になる。`step.body`（参照の文字列）は残す
//! - 変換器は、使った項目に足りる最小の `ir_format` を出す（[`Ir::required_ir_format`]）。`format_version` と
//!   `pack.ir_format` は常に同じ値にする
//! - エンジンは版 1 と 2 の両方を読む（次節）
//!
//! # 版 1 の IR の扱い（TASK-60 の 2/2、D-52・D-59、PACK-24）
//!
//! - 版 2 の欄を持たない版 1 の IR は、変換せずそのまま読む（加算の旧 → 新と同じ）。木を補わず、
//!   `step.body`（参照の文字列）を実行時に解釈しない。`format_version`・`pack.ir_format` は 1 のまま、
//!   書き戻すとバイト列が一致する。本文も練習データも持たない教材は、今も版 1 で出力される
//! - 版 1 と名乗りながら版 2 の欄を持つ IR、`format_version` と `pack.ir_format` が食い違う IR は、
//!   版を偽る入力として理由つきで拒否する（判定は [`Ir::has_consistent_format`]）
//! - 1 でも 2 でもない版（0・3 など）は、未知の欄より先に版が未対応として拒否する
//! - 版 1 の履歴を版 2 の IR で開く扱い（表示だけ・開かない）は、判定を TASK-174、理由コードの契約を
//!   TASK-310 が受け持つ。ここでは扱わない
//!
//! 型の水準の適合試験は `tests/ir_v1_handling.rs`、読み込み口 `load_ir` の水準は
//! `crates/pack/tests/ir_compat.rs`。本文を表示するタスクは、統合の完了条件としてこの 2 つを参照する。
//!
//! 互換の向きは、旧 → 新は読める（任意の欄を使わない IR は加算の後の型でも同じバイト列に戻る）、
//! 新 → 旧は読めない（型付きの項目の未知の欄は拒否し、黙って捨てない）である。`Value` で通す語彙の中身の
//! 中の未知の欄は、型が決まった語（効果・条件）では pack の読み込み時の検査が拒否する。型の側では拒否されない（TASK-42 以降で他の語も同様）。適合試験は `tests/ir_compat.rs` と
//! `crates/pack/tests/ir_compat.rs`（エンジンの読み込み口 `load_ir`）に置く。
//!
//! 版 1 の出力は、エンジン repo の golden（`crates/contract/tests/data/ir_format_1/`・
//! `crates/pack/tests/data/ir_format_1/`）、版 2 の出力は `crates/contract/tests/data/ir_format_2/`・
//! `crates/pack/tests/data/golden/` とのバイト一致で固定する。golden の書き換えは契約の変更であり、
//! spec を先に直す。

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::doc::Doc;

/// 版 1。本文は参照の文字列だけで、練習データの内容を持たない。
pub const IR_FORMAT_V1: u32 = 1;

/// 版 2。本文と練習データの内容を木で持つ（D-51）。
pub const IR_FORMAT_V2: u32 = 2;

/// 本リポジトリが読む `format_version`・`pack.ir_format`。
pub const SUPPORTED_IR_FORMATS: [u32; 2] = [IR_FORMAT_V1, IR_FORMAT_V2];

/// `v` が読める版か。pack の `compile` と core の `load_ir` がこの判定を共有する。
pub fn is_supported_ir_format(v: u32) -> bool {
    SUPPORTED_IR_FORMATS.contains(&v)
}

/// IR を出力のバイト列にする。整形した JSON に改行を 1 つ付ける。
///
/// pack の `compile`・`compare` が書き出す形の正で、golden とのバイト一致の対象である。
/// I/O・時刻・乱数を持たない純関数で、同じ `Ir` からは常に同じバイト列を返す。
pub fn to_canonical_json(ir: &Ir) -> Result<Vec<u8>, serde_json::Error> {
    let mut v = serde_json::to_vec_pretty(ir)?;
    v.push(b'\n');
    Ok(v)
}

fn is_false(b: &bool) -> bool {
    !*b
}

/// 教材の基本情報。`workshop.*` の `pack` 節と IR の `pack` で共通。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackInfo {
    /// 教材の ID。
    pub id: String,
    /// 教材の題名。
    pub title: String,
    /// 教材の版。
    pub version: String,
    /// IR の形式の版。
    pub ir_format: u32,
    /// 案内の水準（`A`・`B`・`C`）。
    pub guidance: String,
    /// 語彙の版の指定。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vocab: Option<Value>,
    /// 水準ごとの規則。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guidance_levels: Option<Value>,
    /// 入力欄の設定。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<Value>,
    /// 見た目の設定。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub appearance: Option<Value>,
    /// 左側の表示の設定。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left_pane: Option<Value>,
    /// 早送りの初期値を入にする設定（語彙 v1.9。SHELL-25・SESS-3）。web が教材を開くときに読む。
    /// 省略・false は切で始める。false は書き出さない（使わない教材の IR はバイト同一）。
    /// 属性の並びを `Step.normal_speed` と変えてあるのは、変異の定義（`find`）が行で一意に当たるようにするためである。
    #[serde(skip_serializing_if = "is_false", default)]
    pub fast_forward: bool,
    /// 次の周が始まる章の ID（語彙 v1.10。REVIEW-11）。最初の章は 1 周目で、ここに書かない。
    /// 復習画面が周ごとに並べるために読む。空なら書き出さない（使わない教材の IR はバイト同一）。
    #[serde(skip_serializing_if = "BTreeSet::is_empty", default)]
    pub round_starts: BTreeSet<String>,
    /// 学習目標の ID（`Step.lo`）ごとの短い名前（語彙 v1.10。REVIEW-11）。空なら書き出さない。
    #[serde(skip_serializing_if = "BTreeMap::is_empty", default)]
    pub lo_titles: BTreeMap<String, String>,
}

/// 練習データの宣言。内容の木は [`Ir::fixture_docs`] に ID をキーとして載せる。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FixtureDef {
    /// パックの根からの相対パス（`fixtures/` の下）。
    pub path: String,
    /// 種類。
    pub kind: String,
}

/// Step の遷移。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Transition {
    /// 遷移先（人が書く層では Step の ID、IR では `uid`）。
    pub to: String,
    /// 遷移の条件。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<Value>,
}

/// Step。人が書く層と IR で同じ型を使う。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    /// Step の ID。
    pub id: String,
    /// 題名。
    pub title: String,
    /// 本文の参照（章・モジュールのディレクトリからの相対パス）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// 水準ごとの本文の参照。
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub body_levels: BTreeMap<String, String>,
    /// 「今の Step でやること」の短い文。
    #[serde(default, rename = "do", skip_serializing_if = "Option::is_none")]
    pub do_: Option<String>,
    /// 水準ごとの `do`（語彙 v1.6。PACK-50）。鍵は `B`・`C` で、水準 A の文は `do` に書く。空なら書き出さない。
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub do_levels: BTreeMap<String, String>,
    /// 学習目標の ID。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lo: Vec<String>,
    /// 最後の Step か。
    #[serde(default, rename = "final", skip_serializing_if = "is_false")]
    pub is_final: bool,
    /// 処理中の進行そのものが学習内容の Step で、早送りの設定にかかわらず通常の速さで動かす印（語彙 v1.8。SHELL-26）。
    /// web が読む。省略・false は従来どおり（早送りに従う）。false は書き出さない。
    #[serde(default, skip_serializing_if = "is_false")]
    pub normal_speed: bool,
    /// 使うビュー。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub views: Vec<String>,
    /// 使う練習データ。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fixtures: Vec<String>,
    /// ヒント。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hints: Vec<String>,
    /// 入るときの効果（語彙の中身は通す）。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub on_enter: Vec<Value>,
    /// 処理中の進行（語彙の中身は通す）。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub processing: Vec<Value>,
    /// 入力条件（語彙の中身は通す）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input: Option<Value>,
    /// 規則（語彙の中身は通す）。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rules: Vec<Value>,
    /// 拒否の分類ごとの文面の ID。
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub on_reject: BTreeMap<String, String>,
    /// 確認の操作（語彙の中身は通す）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confirm: Option<Value>,
    /// 達成のときの効果（語彙の中身は通す）。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub on_achieved: Vec<Value>,
    /// 遷移。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub next: Vec<Transition>,
    /// モジュールの呼び出し（展開は TASK-50）。
    #[serde(default, rename = "use", skip_serializing_if = "Option::is_none")]
    pub use_module: Option<Value>,
}

/// 途中開始の定義。人が書く層と IR で同じ型を使う。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Start {
    /// 開始の ID。
    pub id: String,
    /// 開始する Step（人が書く層では Step の ID、IR では `uid`）。
    pub node: String,
    /// 開始用の世界状態を作る効果。版 1 の構造の欄で、空でも書き出す。
    #[serde(default)]
    pub effects: Vec<Value>,
    /// 案内の水準。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guidance: Option<Value>,
    /// 開始条件。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requires: Option<Value>,
    /// 開始条件を満たさないときの文面の ID。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unmet: Option<Value>,
}

/// Step の実体。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Node {
    /// 実体の ID（`<実体 ID>/<Step ID>`）。
    pub uid: String,
    /// 属する実体の ID。
    pub scope: String,
    /// 定義した章・モジュールの ID。
    pub unit: String,
    /// `next[].to` を `uid` に直した Step。
    pub step: Step,
    /// `use` の Step で、呼び出した実体の最初の Step の `uid`。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enter: Option<String>,
    /// モジュールの最後の Step が達成になったときの戻り先。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit_to: Option<String>,
    /// `step.body` の木（版 2）。本文が無いときは書き出さない。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body_doc: Option<Doc>,
    /// `step.body_levels` の木（版 2）。キーは `body_levels` と同じ。空なら書き出さない。
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub body_levels_doc: BTreeMap<String, Doc>,
}

/// 章またはモジュールの実体。`main` は章の実体。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Instance {
    /// 実体の ID。
    pub id: String,
    /// モジュールの ID（章の実体は `None`）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub module: Option<String>,
    /// 既定値を重ねた引数。版 1 の構造の欄で、空でも書き出す。
    #[serde(default)]
    pub args: BTreeMap<String, String>,
    /// 呼び出した `use` の Step の `uid`。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caller: Option<String>,
}

/// 実行時に読む IR 全体。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ir {
    /// IR の形式の版（[`IR_FORMAT_V1`]・[`IR_FORMAT_V2`]）。`pack.ir_format` と同じ値。
    pub format_version: u32,
    /// 教材の基本情報。
    pub pack: PackInfo,
    /// 参照元の版（語彙の中身は通す）。版 1 の構造の欄で、空でも書き出す。
    #[serde(default)]
    pub refs: Vec<Value>,
    /// コマンドの表（語彙の中身は通す）。版 1 の構造の欄で、空でも書き出す。
    #[serde(default)]
    pub commands: BTreeMap<String, Value>,
    /// ビューの表（語彙の中身は通す）。版 1 の構造の欄で、空でも書き出す。
    #[serde(default)]
    pub views: BTreeMap<String, Value>,
    /// 練習データの宣言。版 1 の構造の欄で、空でも書き出す。
    #[serde(default)]
    pub fixtures: BTreeMap<String, FixtureDef>,
    /// ヒントの表（語彙の中身は通す）。版 1 の構造の欄で、空でも書き出す。
    #[serde(default)]
    pub hints: BTreeMap<String, Value>,
    /// 拒否の文面の表（語彙の中身は通す）。版 1 の構造の欄で、空でも書き出す。
    #[serde(default)]
    pub rejections: BTreeMap<String, Value>,
    /// 問い返しの文面の表（語彙の中身は通す）。版 1 の構造の欄で、空でも書き出す。
    #[serde(default)]
    pub clarifications: BTreeMap<String, Value>,
    /// 拒否の分類ごとの既定の文面の ID。版 1 の構造の欄で、空でも書き出す。
    #[serde(default)]
    pub defaults: BTreeMap<String, String>,
    /// 実体の一覧。版 1 の構造の欄で、空でも書き出す。
    #[serde(default)]
    pub instances: Vec<Instance>,
    /// Step の実体の一覧。
    pub nodes: Vec<Node>,
    /// 途中開始の一覧。
    pub starts: Vec<Start>,
    /// 練習データの内容の木（版 2）。キーは `fixtures` の ID。空なら書き出さない。
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub fixture_docs: BTreeMap<String, Doc>,
    /// 章の ID（`Node::unit`）ごとの章の題（SHELL-8・D-151）。変換器が `chapter.*` の `title` から作る。
    /// 空なら書き出さない。`ir_format` は上げない加算の欄で、無い・空の章は ID のまま出す。
    /// IR 専用の欄で、人が書く層（`PackInfo`）に置かない（作成者が章の定義と食い違う題を書けないように）。
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub chapter_titles: BTreeMap<String, String>,
}

impl Ir {
    /// この IR を表すのに足りる最小の `ir_format`。版 2 の欄のどれかが空でなければ 2、それ以外は 1。
    ///
    /// pack の `compile` が出力の版を決め、core の `load_ir` が版と欄の整合を確かめるときに使う。
    /// 判定の正はここ 1 か所に置く。
    pub fn required_ir_format(&self) -> u32 {
        let uses_v2 = !self.fixture_docs.is_empty()
            || self
                .nodes
                .iter()
                .any(|n| n.body_doc.is_some() || !n.body_levels_doc.is_empty());
        if uses_v2 {
            IR_FORMAT_V2
        } else {
            IR_FORMAT_V1
        }
    }

    /// `format_version` と `pack.ir_format` が、読める版で、同じ値で、かつ使っている欄に足りるか。
    ///
    /// 偽りの版（版 1 と名乗る木つきの IR など）を弾く判定の正はここ 1 か所に置き、core の `load_ir` が使う。
    /// I/O を持たない純関数。
    pub fn has_consistent_format(&self) -> bool {
        self.format_version == self.pack.ir_format
            && is_supported_ir_format(self.pack.ir_format)
            && self.pack.ir_format >= self.required_ir_format()
    }
}

#[cfg(test)]
mod tests {
    //! 版 1 の契約適合は `tests/ir_contract.rs` を正とする。ここは型の基本の挙動だけを確かめる。
    use super::*;

    fn step(id: &str) -> Step {
        serde_json::from_str(&format!(r#"{{"id":"{id}","title":"t"}}"#)).unwrap()
    }

    #[test]
    fn ir1_defaults_are_omitted() {
        let s = serde_json::to_string(&step("a")).unwrap();
        assert_eq!(s, r#"{"id":"a","title":"t"}"#);
    }

    #[test]
    fn ir2_map_keys_are_sorted() {
        let mut s = step("a");
        s.on_reject.insert("z".into(), "1".into());
        s.on_reject.insert("b".into(), "2".into());
        let j = serde_json::to_string(&s).unwrap();
        assert!(j.find("\"b\"").unwrap() < j.find("\"z\"").unwrap());
    }

    #[test]
    fn ir3_unknown_field_is_rejected() {
        let r: Result<Step, _> = serde_json::from_str(r#"{"id":"a","title":"t","script":"x"}"#);
        assert!(r.is_err());
    }

    #[test]
    fn ir4_legacy_null_is_accepted() {
        let j = r#"{"id":"a","title":"t","use":null,"input":null,"confirm":null,
            "do":null,"body":null,"next":[],"final":false}"#;
        let s: Step = serde_json::from_str(j).unwrap();
        assert!(s.use_module.is_none() && s.input.is_none() && !s.is_final);
        let n: Node = serde_json::from_str(
            r#"{"uid":"main/a","scope":"main","unit":"u","step":{"id":"a","title":"t"},
            "enter":null,"exit_to":null,"body_doc":null}"#,
        )
        .unwrap();
        assert!(n.enter.is_none() && n.exit_to.is_none() && n.body_doc.is_none());
    }

    #[test]
    fn ir5_rename_roundtrip() {
        let j = r#"{"id":"a","title":"t","do":"x","final":true,"use":{"module":"m"}}"#;
        let s: Step = serde_json::from_str(j).unwrap();
        assert_eq!(s.do_.as_deref(), Some("x"));
        assert!(s.is_final);
        let back: Step = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!(s, back);
    }

    #[test]
    fn ir6_do_levels_roundtrip_and_omitted_when_empty() {
        let j = r#"{"id":"a","title":"t","do":"x","do_levels":{"B":"y"}}"#;
        let s: Step = serde_json::from_str(j).unwrap();
        assert_eq!(s.do_levels.get("B").map(String::as_str), Some("y"));
        assert_eq!(serde_json::to_string(&s).unwrap(), j);
        let r: Result<Step, _> =
            serde_json::from_str(r#"{"id":"a","title":"t","do_levels":{"B":null}}"#);
        assert!(r.is_err());
        let e = serde_json::to_string(&step("a")).unwrap();
        assert!(!e.contains("do_levels"));
    }
}
