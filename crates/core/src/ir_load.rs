//! エンジン側の IR の読み込みの入口。
//!
//! 実行時のエンジンは IR だけを読み、構造定義や Markdown を読まない（PACK-1）。そのため入力は
//! バイト列だけで、ファイルを扱う標準ライブラリの機能は使わない（結合試験が機械で確かめる）。
//! web から呼ばれ、pack の `compile` が書き出した IR を受ける。
//! 大きさ・入れ子の上限は契約（TASK-199、`contract::limits`）に従う。判定の順序（大きさ、入れ子の深さ、
//! JSON の解釈、型・内容）は contract の `LOAD_STAGE_ORDER` が正で、最初の 3 段と型の段の分離は
//! 共有の関門（[`crate::load_gate`]）が持つ。ここでは関門の後ろで、版と参照の整合と、`caller` が呼び出しの Step を指すこと（#2244）と、確認を省く `wait` の Step の輪（#2219）だけを確かめる。

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use fandhe_workshop_contract::effect::ProcessingTick;
use fandhe_workshop_contract::input_spec::InputKind;
use fandhe_workshop_contract::ir::{is_supported_ir_format, Ir, Node, SUPPORTED_IR_FORMATS};
use fandhe_workshop_contract::limits::{
    IrValueLimitReason, LimitReason, LoadEntry, MAX_TRANSITIONS_PER_INPUT,
};
use serde::Deserialize;

use crate::load_gate::{check_limits, parse_json_value, LoadError};
use crate::value_limits::check_value_limits;

/// IR を読めない理由。メッセージには ID だけを含め、IR の本文は含めない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IrLoadError {
    /// 大きさまたは入れ子の上限を超えた（解析前に判定する）。
    Limit(LimitReason),
    /// 型は合うが、配列・連想配列の要素数か文字列の長さが上限を超えた（SAFE-25。TASK-162）。
    ValueLimit(IrValueLimitReason),
    /// JSON として解釈できない、または欄が合わない（分類だけで、入力値・位置は含まない）。
    Json(String),
    /// `format_version` が未対応。
    FormatVersion(u32),
    /// `pack.ir_format` が未対応。
    PackIrFormat(u32),
    /// 版の整合が取れていない（`format_version` と `pack.ir_format` が違う、または版 1 と名乗りながら
    /// 版 2 の欄を持つ）。メッセージには版の数値だけを入れる。
    FormatInconsistent {
        /// `format_version`。
        format_version: u32,
        /// `pack.ir_format`。
        pack_ir_format: u32,
    },
    /// `nodes[].uid` が重複している。
    DuplicateUid(String),
    /// 開始または遷移の宛先が存在しない。
    UnresolvedRef {
        /// 参照元（開始の ID または Step の `uid`）。
        from: String,
        /// 存在しない宛先。
        to: String,
    },
    /// 確認を省く `wait` の Step だけで同じ Step に戻る輪がある（#2219）。値は輪に入る Step の `uid` の 1 つ。
    ///
    /// 受講者の入力なしに進行が続いて止まらない（遷移の上限〔SAFE-23〕は 1 操作の中だけを数える）。pack の
    /// `validate` は同じスコープの `next` で閉じる輪だけを `E-STRUCTURE` で断り、`compile` からは呼ばない。
    /// `use` の出入りをまたぐ輪や、手で組んだ IR もここで断る。
    AutoWaitCycle(String),
    /// 実体の `caller` が、呼び出しの Step（`enter` を持つ節点）でない節点を指す（#2244）。
    ///
    /// Step の状態は `instance::owner_of` で `caller` の Step を呼ばれた実体の根へ寄せる。入口の導出
    /// （`entry_derive`）は「処理中の Step は呼び出しの Step にならない」として `root_of` で引くので、処理を持つ
    /// 通常の節点を `caller` にした IR では持ち主が食い違う。`caller` が節点に解決しない IR は、持ち主が
    /// 寄る Step が無いので断らない（`instance_graph` の範囲）。
    CallerNotUse {
        /// 呼ばれた実体の ID。
        instance: String,
        /// `enter` を持たない節点の `uid`。
        caller: String,
    },
}

impl fmt::Display for IrLoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IrLoadError::Limit(r) => write!(f, "IR rejected: {r}"),
            IrLoadError::ValueLimit(r) => write!(f, "IR rejected: {r}"),
            IrLoadError::Json(m) => write!(f, "invalid IR JSON: {m}"),
            IrLoadError::FormatVersion(v) => write!(f, "unsupported format_version: {v}"),
            IrLoadError::PackIrFormat(v) => write!(f, "unsupported pack.ir_format: {v}"),
            IrLoadError::FormatInconsistent {
                format_version,
                pack_ir_format,
            } => write!(
                f,
                "inconsistent IR format: format_version {format_version}, pack.ir_format {pack_ir_format}"
            ),
            IrLoadError::DuplicateUid(u) => write!(f, "duplicate node uid: {u}"),
            IrLoadError::UnresolvedRef { from, to } => {
                write!(f, "unresolved reference: {from} -> {to}")
            }
            IrLoadError::AutoWaitCycle(u) => write!(
                f,
                "wait steps with confirm none form a cycle without learner input: {u}"
            ),
            IrLoadError::CallerNotUse { instance, caller } => {
                write!(f, "instance {instance} has a caller without enter: {caller}")
            }
        }
    }
}

impl std::error::Error for IrLoadError {}

impl IrLoadError {
    /// 画面に出してよい理由コード（固定の ASCII。入力値・ID を含めない。SAFE-11・SAFE-40）。
    ///
    /// web の旧いエンジンの断りの通知（`ir_notice`）が呼ぶ。`Display` は `DuplicateUid`・`UnresolvedRef` で
    /// IR の ID を含むため、画面には使わず、このコードだけを使う。版が読める最大より新しいときは
    /// `format_newer`、それ以外の版の食い違いは `format_unsupported` にする（履歴の `LoadReason` と同じ綴りは
    /// 意味もそろえる）。`format_unsupported`・`format_inconsistent` は【推論】による仮置きの名前で、
    /// 最終の名前と受講者向けの文面は TASK-545・D-57 が決める。
    pub fn reason_code(&self) -> &'static str {
        let newest = SUPPORTED_IR_FORMATS.iter().copied().max().unwrap_or(0);
        let version = |v: u32| {
            if v > newest {
                "format_newer"
            } else {
                "format_unsupported"
            }
        };
        match self {
            IrLoadError::Limit(r) => r.as_str(),
            IrLoadError::ValueLimit(r) => r.as_str(),
            IrLoadError::Json(m) if m == SYNTAX_ERROR => "not_json",
            IrLoadError::Json(_)
            | IrLoadError::DuplicateUid(_)
            | IrLoadError::UnresolvedRef { .. }
            | IrLoadError::AutoWaitCycle(_)
            | IrLoadError::CallerNotUse { .. } => "malformed",
            IrLoadError::FormatVersion(v) | IrLoadError::PackIrFormat(v) => version(*v),
            IrLoadError::FormatInconsistent { .. } => "format_inconsistent",
        }
    }
}

/// 関門の解釈の段の失敗（`NotJson`）を表す分類。
const SYNTAX_ERROR: &str = "syntax error";
/// 型・内容の段の失敗（関門の `Malformed`、または `Ir` への変換の失敗）を表す分類。
const TYPE_MISMATCH: &str = "type or field mismatch";

/// 関門の理由を IR の読み込みの理由へ写す。`serde_json` のエラー文は入力値を含みうるため使わない。
fn from_gate(e: LoadError) -> IrLoadError {
    match e {
        LoadError::Limit(r) => IrLoadError::Limit(r),
        LoadError::NotJson => IrLoadError::Json(SYNTAX_ERROR.to_owned()),
        LoadError::Malformed => IrLoadError::Json(TYPE_MISMATCH.to_owned()),
    }
}

/// IR のバイト列が大きさと入れ子の上限（契約の `MAX_IR_BYTES`・`MAX_JSON_DEPTH`）に収まるかを、解析せずに判定する。
///
/// `load_ir` が通す関門と同じ判定（`load_gate::check_limits(LoadEntry::Ir, _)` をそのまま呼ぶ）で、
/// pack の `compile` が成功を返す前に使い、「書き出せたが読めない IR」を作らないために公開する
/// （上限の値は contract だけが持ち、深さの数え方は `json_depth` だけが持つ）。両者の一致は試験で確かめる。
///
/// # Errors
///
/// 大きさが `MAX_IR_BYTES` を超えれば `TooLarge`、入れ子が `MAX_JSON_DEPTH` を超えれば `TooDeep`。
pub fn check_ir_limits(bytes: &[u8]) -> Result<(), LimitReason> {
    check_limits(LoadEntry::Ir, bytes)
}

/// 解釈済みの値から版を先読みし、読める版（1・2）でなければその理由を返す。
///
/// 版が違う IR は、この版の知らない欄を持ちうる。型付きの変換の後に版を見ると、未知の欄の拒否が先に出て
/// 「版が未対応」という分類が失われる（PACK-24）。そのため型付きの変換より前に見る。整数として読めて
/// `u32` に収まる値だけを判定し、それ以外（欠落・非整数・範囲外）は型付きの変換に任せて拒否させる。
/// 範囲外の値を切り詰めて別の版として報告しない。
fn probe_version(value: &serde_json::Value) -> Option<IrLoadError> {
    let version = |v: Option<&serde_json::Value>| {
        v.and_then(serde_json::Value::as_u64)
            .and_then(|n| u32::try_from(n).ok())
    };
    if let Some(v) = version(value.get("format_version")).filter(|v| !is_supported_ir_format(*v)) {
        return Some(IrLoadError::FormatVersion(v));
    }
    if let Some(v) = version(value.get("pack").and_then(|p| p.get("ir_format")))
        .filter(|v| !is_supported_ir_format(*v))
    {
        return Some(IrLoadError::PackIrFormat(v));
    }
    None
}

/// バイト列の IR を読み、版と参照の整合を確かめて返す。
///
/// 判定は契約の順（大きさ、入れ子の深さ、JSON の解釈、型・内容）に行う。最初の 3 段は共有の関門に任せ、
/// 解釈と `Ir` への変換を分ける（`from_slice::<Ir>` の 1 回だと、構文の誤りより先に型の誤りが返りうる）。
/// 型・内容の段の中では、版の先読み、値の上限（要素数・文字列長。型が合うときだけ。合わなければ `malformed`）、型付きの変換、版の整合、参照の整合の順に確かめる（先読みの理由は
/// `probe_version`）。拒否する側に倒す。確かめるのは、JSON の形（未知の欄を含む）・`format_version`・`pack.ir_format`（1 と 2 を読む。
/// 2 つは同じ値で、版 2 の欄を使うなら 2）・`uid` の重複・開始と遷移の宛先の解決・実体の `caller` が呼び出しの
/// Step を指すこと（`CallerNotUse`）・確認を省く `wait` の Step の輪（`find_auto_wait_cycle`）である。
pub fn load_ir(bytes: &[u8]) -> Result<Ir, IrLoadError> {
    let value = parse_json_value(LoadEntry::Ir, bytes).map_err(from_gate)?;
    if let Some(e) = probe_version(&value) {
        return Err(e);
    }
    // 値の上限（SAFE-25）は型の段の後に数える。型が合わない巨大な入力は `malformed` を優先する（SAFE-24）ため、
    // 超過があるときだけ借用の変換で型を確かめる。収まる普通の経路は走査が 1 回増えるだけで、`Value` と `Ir` を
    // 同時に持つ期間は増えない。版・uid・参照の検査より先に断る。
    if let Err(reason) = check_value_limits(&value) {
        // 型が合わないときは下の変換が `malformed` で断るので、ここでは返さず流す。
        if Ir::deserialize(&value).is_ok() {
            return Err(IrLoadError::ValueLimit(reason));
        }
    }
    let ir: Ir =
        serde_json::from_value(value).map_err(|_| IrLoadError::Json(TYPE_MISMATCH.to_owned()))?;
    if !is_supported_ir_format(ir.format_version) {
        return Err(IrLoadError::FormatVersion(ir.format_version));
    }
    if !is_supported_ir_format(ir.pack.ir_format) {
        return Err(IrLoadError::PackIrFormat(ir.pack.ir_format));
    }
    // 2 つの版は同じ値でなければならない。版 1 と名乗りながら版 2 の欄（本文・練習データの木）を持つ IR は、
    // 版を偽っているので拒否する（安全側）。判定の正は `Ir::has_consistent_format`。
    if !ir.has_consistent_format() {
        return Err(IrLoadError::FormatInconsistent {
            format_version: ir.format_version,
            pack_ir_format: ir.pack.ir_format,
        });
    }
    let mut uids = BTreeSet::new();
    for n in &ir.nodes {
        if !uids.insert(n.uid.as_str()) {
            return Err(IrLoadError::DuplicateUid(n.uid.clone()));
        }
    }
    for s in &ir.starts {
        if !uids.contains(s.node.as_str()) {
            return Err(IrLoadError::UnresolvedRef {
                from: s.id.clone(),
                to: s.node.clone(),
            });
        }
    }
    for n in &ir.nodes {
        for t in &n.step.next {
            if !uids.contains(t.to.as_str()) {
                return Err(IrLoadError::UnresolvedRef {
                    from: n.uid.clone(),
                    to: t.to.clone(),
                });
            }
        }
    }
    // `caller` は呼び出しの Step だけを指す（#2244。`CallerNotUse`）。
    let nodes: BTreeMap<&str, &Node> = ir.nodes.iter().map(|n| (n.uid.as_str(), n)).collect();
    for i in &ir.instances {
        let Some(caller) = i.caller.as_deref() else {
            continue;
        };
        if nodes.get(caller).is_some_and(|n| n.enter.is_none()) {
            return Err(IrLoadError::CallerNotUse {
                instance: i.id.clone(),
                caller: caller.to_owned(),
            });
        }
    }
    if let Some(uid) = find_auto_wait_cycle(&ir) {
        return Err(IrLoadError::AutoWaitCycle(uid));
    }
    Ok(ir)
}

/// 入ると処理中になり、最後の進行で受講者の入力なしに達成する Step か（語彙 v1 の EP-1。#2205）。
///
/// `wait` の入力で `processing` を持ち、その全項目が読め（`ProcessingTick::from_value`）、確認の省略が読める
/// （`confirm::on_accept_mode` が `Achieve`）もの。読めない進行の項目や省略の宣言を持つ Step は、進行の途中か完了で
/// `tick` が `Warning` を出して止まり、達成にならないので含めない。
/// `use` の Step は入ると呼び出し先へ移るので含めない。`wait` の宣言は `kind` だけを読む。実行時に処理中を始める
/// 判定（#2207 の `transit::wait_busy`）も `kind` だけを読むので、`WaitSpec` が拒む余分な欄を持つ宣言も自動で進む。
fn is_auto_wait(node: &Node) -> bool {
    node.enter.is_none()
        && !node.step.processing.is_empty()
        && node
            .step
            .processing
            .iter()
            .all(|v| ProcessingTick::from_value(v).is_ok())
        && node
            .step
            .input
            .as_ref()
            .and_then(|v| v.get("kind"))
            .and_then(serde_json::Value::as_str)
            .and_then(InputKind::from_str_opt)
            == Some(InputKind::Wait)
        && matches!(
            crate::confirm::on_accept_mode(&node.step),
            crate::confirm::OnAccept::Achieve(_)
        )
}

/// 着く通常の Step と、そこまでの着地の回数（`transit` の予算が数える回数）。着けなければ `None`。
type Landing<'a> = Option<(&'a Node, usize)>;

/// 1 歩の結果。
enum Hop<'a> {
    /// ここで決まる。
    Done(Landing<'a>),
    /// 着地を 1 回数えて次の節点へ進む。
    Via(&'a Node),
}

/// `start` から `hop` で 1 本道をたどり、着く Step と着地の回数を返す。途中の節点の結果も `memo` に残す。
///
/// 各節点は高々 1 回だけ解かれるので、同じ経路を共有する起点が多くても全体で節点の数に比例する。道が自分に
/// 戻れば（壊れた出入り）着けないとする。再帰を使わない。
fn chain<'a>(
    memo: &mut BTreeMap<&'a str, Landing<'a>>,
    start: &'a Node,
    mut hop: impl FnMut(&'a Node) -> Hop<'a>,
) -> Landing<'a> {
    let mut path: Vec<&'a Node> = Vec::new();
    let mut on_path: BTreeSet<&'a str> = BTreeSet::new();
    let mut at = start;
    let end = loop {
        if let Some(v) = memo.get(at.uid.as_str()) {
            break *v;
        }
        if !on_path.insert(at.uid.as_str()) {
            break None;
        }
        match hop(at) {
            Hop::Done(v) => {
                memo.insert(at.uid.as_str(), v);
                break v;
            }
            Hop::Via(next) => {
                path.push(at);
                at = next;
            }
        }
    };
    let mut v = end;
    for n in path.into_iter().rev() {
        v = v.map(|(t, c)| (t, c.saturating_add(1)));
        memo.insert(n.uid.as_str(), v);
    }
    v
}

/// 達成の後の着地を、`transit::after_achieved`・`land` と同じ規則と数え方で解く。
struct Landings<'a> {
    index: BTreeMap<&'a str, &'a Node>,
    /// `enter` を通常の Step までたどった結果（呼び出し先への着地を 1 回ずつ数える）。
    entered: BTreeMap<&'a str, Landing<'a>>,
    /// 達成の後に着く Step（最初の無条件の `next` の着地、`final` の `exit_to` への戻りを 1 回ずつ数える）。
    achieved: BTreeMap<&'a str, Landing<'a>>,
}

/// 着いた `n` が `use` の Step なら呼び出し先へ 1 回進む（`transit::land`）。通常の Step なら着地が決まる。
fn enter_hop<'a>(index: &BTreeMap<&'a str, &'a Node>, n: &'a Node) -> Hop<'a> {
    match n.enter.as_deref() {
        None => Hop::Done(Some((n, 0))),
        Some(e) => index.get(e).map_or(Hop::Done(None), |c| Hop::Via(c)),
    }
}

impl<'a> Landings<'a> {
    /// 達成にした `node` の後に着く通常の Step（`transit::after_achieved`）。
    ///
    /// 最初の無条件の `next`（`when` が無いか `null`）の先へ着き、無ければ `final` の `exit_to` へ戻ってその先で
    /// 同じことを繰り返す。
    fn after(&mut self, node: &'a Node) -> Landing<'a> {
        let Self {
            index,
            entered,
            achieved,
        } = self;
        chain(achieved, node, |n| {
            if let Some(edge) = n
                .step
                .next
                .iter()
                .find(|t| t.when.as_ref().is_none_or(serde_json::Value::is_null))
            {
                let Some(target) = index.get(edge.to.as_str()) else {
                    return Hop::Done(None);
                };
                let landed = chain(entered, target, |m| enter_hop(index, m));
                return Hop::Done(landed.map(|(t, c)| (t, c.saturating_add(1))));
            }
            match n.exit_to.as_deref().filter(|_| n.step.is_final) {
                Some(back) => index.get(back).map_or(Hop::Done(None), |b| Hop::Via(b)),
                None => Hop::Done(None),
            }
        })
    }
}

/// 確認を省く `wait` の Step だけを達成の後の着地でたどって戻る輪を探し、輪に入る Step の `uid` を 1 つ返す（#2219）。
///
/// 1 回の達成の後の着地が遷移の上限（`MAX_TRANSITIONS_PER_INPUT`）を超える辺は、実行時に `transit` が止めて
/// 操作の前へ戻すので辺に数えない。各 Step の自動の次は高々 1 本なので、たどり済みの印を付けて各 Step を 1 回ずつ見る
/// （再帰を使わない）。着地は節点ごとに覚えるので、グラフの走査は Step の数 n と読む `next` の要素の合計 m に対して
/// O((n + m) log n)。これとは別に、各 Step の宣言（`processing` の項目と効果、`confirm`・`on_achieved`）を
/// `is_auto_wait` で 1 回ずつ読み、その量に比例する。
fn find_auto_wait_cycle(ir: &Ir) -> Option<String> {
    let mut landings = Landings {
        index: ir.nodes.iter().map(|n| (n.uid.as_str(), n)).collect(),
        entered: BTreeMap::new(),
        achieved: BTreeMap::new(),
    };
    // 0: 未着手、1: いまの道の上、2: 済み。
    let mut mark: BTreeMap<&str, u8> = BTreeMap::new();
    for start in &ir.nodes {
        let mut path: Vec<&str> = Vec::new();
        let mut at = start;
        loop {
            match mark.get(at.uid.as_str()).copied().unwrap_or(0) {
                1 => return Some(at.uid.clone()),
                2 => break,
                _ => {}
            }
            if !is_auto_wait(at) {
                // 自動で進まない Step も済みにし、合流する起点ごとに判定し直さない。
                mark.insert(at.uid.as_str(), 2);
                break;
            }
            mark.insert(at.uid.as_str(), 1);
            path.push(at.uid.as_str());
            match landings
                .after(at)
                .filter(|(_, c)| *c <= MAX_TRANSITIONS_PER_INPUT)
            {
                Some((next, _)) => at = next,
                None => break,
            }
        }
        for u in path {
            mark.insert(u, 2);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use fandhe_workshop_contract::limits::{
        LoadStage, LOAD_STAGE_ORDER, MAX_IR_BYTES, MAX_JSON_DEPTH,
    };

    const MIN: &str = concat!(
        r#"{"format_version":1,"#,
        r#""pack":{"id":"p","title":"t","version":"0","ir_format":1,"guidance":"A"},"#,
        r#""nodes":[{"uid":"main/a","scope":"main","unit":"u","#,
        r#""step":{"id":"a","title":"t","next":[{"to":"main/b"}]}},"#,
        r#"{"uid":"main/b","scope":"main","unit":"u","step":{"id":"b","title":"t"}}],"#,
        r#""starts":[{"id":"s","node":"main/a"}]}"#,
    );

    fn load(s: &str) -> Result<Ir, IrLoadError> {
        load_ir(s.as_bytes())
    }

    #[test]
    fn reason_code_is_fixed_and_carries_no_input() {
        let cases: [(IrLoadError, &str); 11] = [
            (
                IrLoadError::ValueLimit(IrValueLimitReason::TooManyElements),
                "too_many_elements",
            ),
            (
                IrLoadError::ValueLimit(IrValueLimitReason::StringTooLong),
                "string_too_long",
            ),
            (IrLoadError::Limit(LimitReason::TooLarge), "too_large"),
            (IrLoadError::Limit(LimitReason::TooDeep), "too_deep"),
            (IrLoadError::Json(SYNTAX_ERROR.to_owned()), "not_json"),
            (IrLoadError::Json(TYPE_MISMATCH.to_owned()), "malformed"),
            (IrLoadError::FormatVersion(3), "format_newer"),
            (IrLoadError::PackIrFormat(3), "format_newer"),
            (IrLoadError::FormatVersion(0), "format_unsupported"),
            (
                IrLoadError::FormatInconsistent {
                    format_version: 1,
                    pack_ir_format: 2,
                },
                "format_inconsistent",
            ),
            (
                IrLoadError::DuplicateUid("secret-id".to_owned()),
                "malformed",
            ),
        ];
        for (e, code) in cases {
            assert_eq!(e.reason_code(), code, "{e}");
        }
        let unresolved = IrLoadError::UnresolvedRef {
            from: "secret-from".to_owned(),
            to: "secret-to".to_owned(),
        };
        assert_eq!(unresolved.reason_code(), "malformed");
    }

    #[test]
    fn l1_accepts_minimal() {
        assert_eq!(load(MIN).unwrap().nodes.len(), 2);
    }

    #[test]
    fn l2_rejects_broken_json() {
        assert!(matches!(load("{"), Err(IrLoadError::Json(_))));
    }

    #[test]
    fn l3_rejects_unknown_top_field() {
        let s = MIN.replacen("\"nodes\"", "\"extra\":1,\"nodes\"", 1);
        assert!(matches!(load(&s), Err(IrLoadError::Json(_))));
    }

    #[test]
    fn l4_rejects_versions() {
        let s = MIN.replacen("\"format_version\":1", "\"format_version\":3", 1);
        assert_eq!(load(&s).unwrap_err(), IrLoadError::FormatVersion(3));
        let s = MIN.replacen("\"ir_format\":1", "\"ir_format\":3", 1);
        assert_eq!(load(&s).unwrap_err(), IrLoadError::PackIrFormat(3));
    }

    /// `MIN` を版 2 にする（`format_version` と `pack.ir_format` の両方）。
    fn min_v2() -> String {
        MIN.replacen("\"format_version\":1", "\"format_version\":2", 1)
            .replacen("\"ir_format\":1", "\"ir_format\":2", 1)
    }

    /// 最初の Step の `uid` の直後（`step` を閉じた後）に、Node の欄を足す。
    fn with_node_field(base: &str, field: &str) -> String {
        base.replacen(
            "}},{\"uid\":\"main/b\"",
            &format!("}},{field}}},{{\"uid\":\"main/b\""),
            1,
        )
    }

    const BODY_DOC: &str = r#""body_doc":{"version":1,"blocks":[{"t":"rule"}]}"#;

    #[test]
    fn l16_accepts_version_two() {
        assert_eq!(load(&min_v2()).unwrap().format_version, 2);
        // 木を持つ版 2 の IR。
        let ir = load(&with_node_field(&min_v2(), BODY_DOC)).unwrap();
        assert!(ir.nodes[0].body_doc.is_some());
    }

    #[test]
    fn l17_rejects_inconsistent_versions() {
        let only_top = MIN.replacen("\"format_version\":1", "\"format_version\":2", 1);
        assert_eq!(
            load(&only_top).unwrap_err(),
            IrLoadError::FormatInconsistent {
                format_version: 2,
                pack_ir_format: 1
            }
        );
        let only_pack = MIN.replacen("\"ir_format\":1", "\"ir_format\":2", 1);
        assert_eq!(
            load(&only_pack).unwrap_err(),
            IrLoadError::FormatInconsistent {
                format_version: 1,
                pack_ir_format: 2
            }
        );
        // 版 1 と名乗りながら木を持つ IR。
        assert!(matches!(
            load(&with_node_field(MIN, BODY_DOC)),
            Err(IrLoadError::FormatInconsistent { .. })
        ));
    }

    #[test]
    fn l18_inconsistent_message_has_numbers_only() {
        let e = IrLoadError::FormatInconsistent {
            format_version: 1,
            pack_ir_format: 2,
        };
        assert_eq!(
            e.to_string(),
            "inconsistent IR format: format_version 1, pack.ir_format 2"
        );
    }

    #[test]
    fn l19_rejects_unknown_tree_content() {
        let bad = r#""body_doc":{"version":1,"blocks":[{"t":"script","text":"SECRET-VALUE"}]}"#;
        let Err(e) = load(&with_node_field(&min_v2(), bad)) else {
            panic!("must be rejected")
        };
        assert_eq!(e, IrLoadError::Json(TYPE_MISMATCH.to_owned()));
        assert!(!e.to_string().contains("SECRET-VALUE"));
    }

    #[test]
    fn l5_rejects_duplicate_uid() {
        let s = MIN.replace("main/b\",\"scope", "main/a\",\"scope");
        assert!(matches!(load(&s), Err(IrLoadError::DuplicateUid(_))));
    }

    #[test]
    fn l6_rejects_unresolved_refs() {
        let s = MIN.replace("\"to\":\"main/b\"", "\"to\":\"main/zz\"");
        assert!(matches!(load(&s), Err(IrLoadError::UnresolvedRef { .. })));
        let s = MIN.replace("\"node\":\"main/a\"", "\"node\":\"main/zz\"");
        assert!(matches!(load(&s), Err(IrLoadError::UnresolvedRef { .. })));
    }

    #[test]
    fn l7_error_message_has_ids_only() {
        let e = IrLoadError::UnresolvedRef {
            from: "a".into(),
            to: "b".into(),
        };
        assert_eq!(e.to_string(), "unresolved reference: a -> b");
    }

    #[test]
    fn l8_json_error_has_no_input_value() {
        let s = MIN.replacen(
            "\"format_version\":1",
            "\"format_version\":\"SECRET-VALUE\"",
            1,
        );
        let Err(e) = load(&s) else {
            panic!("must be rejected")
        };
        assert!(!e.to_string().contains("SECRET-VALUE"), "{e}");
    }

    #[test]
    fn l9_rejects_too_large_before_parse() {
        let v = vec![b' '; MAX_IR_BYTES as usize + 1];
        assert_eq!(
            load_ir(&v).unwrap_err(),
            IrLoadError::Limit(LimitReason::TooLarge)
        );
        // ちょうどは大きさでは拒否しない（空白だけなので JSON エラーになる）。
        let v = vec![b' '; MAX_IR_BYTES as usize];
        assert!(matches!(load_ir(&v), Err(IrLoadError::Json(_))));
    }

    #[test]
    fn l10_rejects_too_deep_before_parse() {
        let nest = |n: usize| format!("{}{}", "[".repeat(n), "]".repeat(n));
        assert_eq!(
            load(&nest(MAX_JSON_DEPTH + 1)).unwrap_err(),
            IrLoadError::Limit(LimitReason::TooDeep)
        );
        assert!(matches!(
            load(&nest(MAX_JSON_DEPTH)),
            Err(IrLoadError::Json(_))
        ));
        // 文字列の中の括弧は数えない。
        let s = format!("{{\"a\":\"{}\"}}", "[".repeat(100));
        assert!(matches!(load(&s), Err(IrLoadError::Json(_))));
    }

    #[test]
    fn l14_version_is_probed_before_unknown_fields() {
        let s = MIN.replacen(
            "\"format_version\":1",
            "\"format_version\":3,\"future\":1",
            1,
        );
        assert_eq!(load(&s).unwrap_err(), IrLoadError::FormatVersion(3));
        let s = MIN
            .replacen("\"ir_format\":1", "\"ir_format\":3,\"future\":1", 1)
            .replacen("\"id\":\"a\"", "\"id\":\"a\",\"future\":1", 1);
        assert_eq!(load(&s).unwrap_err(), IrLoadError::PackIrFormat(3));
        let s = MIN.replacen("\"nodes\"", "\"future\":1,\"nodes\"", 1);
        assert_eq!(
            load(&s).unwrap_err(),
            IrLoadError::Json(TYPE_MISMATCH.to_owned())
        );
    }

    #[test]
    fn l15_unprobeable_versions_fall_through_to_type_mismatch() {
        for v in ["4294967296", "-1", "1.5", "3.0"] {
            let s = MIN.replacen(
                "\"format_version\":1",
                &format!("\"format_version\":{v}"),
                1,
            );
            assert_eq!(
                load(&s).unwrap_err(),
                IrLoadError::Json(TYPE_MISMATCH.to_owned()),
                "{v}"
            );
        }
        for s in [
            r#"{"format_version":1}"#,
            r#"{"format_version":1,"pack":[]}"#,
        ] {
            assert_eq!(
                load(s).unwrap_err(),
                IrLoadError::Json(TYPE_MISMATCH.to_owned())
            );
        }
    }

    /// 拒否した段。`Json` は分類の文字列で解釈の段と型・内容の段を分ける。
    fn stage_of(e: &IrLoadError) -> LoadStage {
        match e {
            IrLoadError::Limit(r) => r.stage(),
            IrLoadError::Json(m) if m == SYNTAX_ERROR => LoadStage::JsonParse,
            _ => LoadStage::TypeAndContent,
        }
    }

    fn max_ir_len() -> usize {
        usize::try_from(MAX_IR_BYTES).expect("limit fits usize")
    }

    /// 末尾を空白で埋めて `len` バイトにする（空白は JSON として意味を変えない）。
    fn pad_to(s: &str, len: usize) -> Vec<u8> {
        let mut v = s.as_bytes().to_vec();
        v.resize(len.max(v.len()), b' ');
        v
    }

    #[test]
    fn l11_syntax_error_precedes_type_mismatch() {
        // 前半（`format_version`）に型の不一致、後半（末尾の `}` の欠落）に構文の誤りがある。
        let s = MIN.replacen("\"format_version\":1", "\"format_version\":\"x\"", 1);
        let s = s.strip_suffix('}').expect("MIN ends with }");
        // `from_slice::<Ir>` の 1 回では、構文の誤りより先に型の誤りが返る（直した不具合の再現）。
        assert_eq!(
            serde_json::from_slice::<Ir>(s.as_bytes())
                .unwrap_err()
                .classify(),
            serde_json::error::Category::Data
        );
        let e = load(s).unwrap_err();
        assert_eq!(e, IrLoadError::Json(SYNTAX_ERROR.to_owned()));
        assert_eq!(stage_of(&e), LoadStage::JsonParse);
        // 構文が正しければ、同じ型の不一致は型・内容の段で断る。
        let s = MIN.replacen("\"format_version\":1", "\"format_version\":\"x\"", 1);
        let e = load(&s).unwrap_err();
        assert_eq!(e, IrLoadError::Json(TYPE_MISMATCH.to_owned()));
        assert_eq!(stage_of(&e), LoadStage::TypeAndContent);
    }

    /// 違反の組み合わせごとに、返る段は違反した段のうち契約の順で最も前のものになる。
    /// 型の不一致は常に入れ、それより前の段の違反を足し引きする。
    #[test]
    fn l12_rejecting_stage_is_the_first_violated_in_contract_order() {
        let typed = MIN.replacen("\"format_version\":1", "\"format_version\":\"x\"", 1);
        let deep = format!(
            "{{\"format_version\":\"x\",\"pack\":{}{}}}",
            "[".repeat(MAX_JSON_DEPTH + 1),
            "]".repeat(MAX_JSON_DEPTH + 1)
        );
        for size in [false, true] {
            for is_deep in [false, true] {
                for broken in [false, true] {
                    let base = if is_deep { &deep } else { &typed };
                    let text = if broken {
                        base.strip_suffix('}').expect("ends with }")
                    } else {
                        base.as_str()
                    };
                    let bytes = if size {
                        pad_to(text, max_ir_len() + 1)
                    } else {
                        text.as_bytes().to_vec()
                    };
                    let violated = |s: LoadStage| match s {
                        LoadStage::Size => size,
                        LoadStage::Depth => is_deep,
                        LoadStage::JsonParse => broken,
                        LoadStage::TypeAndContent => true,
                    };
                    let expected = LOAD_STAGE_ORDER.into_iter().find(|s| violated(*s));
                    let got = stage_of(&load_ir(&bytes).unwrap_err());
                    assert_eq!(
                        Some(got),
                        expected,
                        "size={size} deep={is_deep} broken={broken}"
                    );
                }
            }
        }
    }

    /// `check_ir_limits` は、`load_ir` が大きさ・深さで断る入力とちょうど同じものを断る。
    #[test]
    fn l13_check_ir_limits_agrees_with_load_ir() {
        let nest = |n: usize| format!("{}{}", "[".repeat(n), "]".repeat(n));
        let inputs = [
            MIN.as_bytes().to_vec(),
            b"{".to_vec(),
            pad_to(MIN, max_ir_len()),
            pad_to(MIN, max_ir_len() + 1),
            nest(MAX_JSON_DEPTH).into_bytes(),
            nest(MAX_JSON_DEPTH + 1).into_bytes(),
            pad_to(&nest(MAX_JSON_DEPTH + 1), max_ir_len() + 1),
        ];
        for b in &inputs {
            let by_load = match load_ir(b) {
                Err(IrLoadError::Limit(r)) => Some(r),
                _ => None,
            };
            assert_eq!(check_ir_limits(b).err(), by_load, "len={}", b.len());
        }
    }
}
