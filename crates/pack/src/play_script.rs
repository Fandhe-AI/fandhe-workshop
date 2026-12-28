//! 教材テスト（`playthroughs`・`error_inputs`・`text_checks`・`guidance_checks`）を型つきで読む（TASK-404 1/3、AUTHOR-4）。
//!
//! 呼び出し元は `fandhe-pack test` の実行系 [`crate::play_run`] で、`source::load` が読んだ
//! `TestsSrc`（中身は未解釈の JSON 値）を、実行できる形（入力の列と期待）にする。読めない欄は `E-PARSE`、
//! 教材テストが無い・模範解答が 0 件のときは `E-STRUCTURE` にして、試験を流す前の関門（fail-closed）で止める。
//!
//! 入力の記法と期待の語は、PoC の `playthrough-model.md`・`error-inputs.md` が固定している。語の解釈は
//! [`crate::vocab::result_kind`]・[`crate::vocab::rejection_category`] を通す（[`crate::play_expect`] と同じ入口）。
//!
//! 診断の文面は英語の固定文と位置の番号だけで、入力・期待・本文の値は写さない。項目に写す ID は `safe_ident` を
//! 通ったものだけで、通らなければ 1 始まりの位置（`#n`）にする。
//!
//! 扱わないこと
//! - 流して判定すること（[`crate::play_run`]）
//! - `cmd:`・`text:` を分けること（[`crate::play_run`] が画面と同じ関数で行う。TASK-406）
//! - `asserts` のうち「Step の実体が達成」以外の条件の判定（定義があることだけを [`Unsupported`] に積む）
//!
//! 入力の後の世界状態の確かめ（`world:`。#2562）は、条件の語 `world_has`・`world_attr` の読み方
//! （[`Condition::from_value`]）で読み、実行系が core の条件の評価で判定する。

use fandhe_workshop_contract::condition::{Condition, StepState};
use fandhe_workshop_contract::guidance::GuidanceLevel;
use serde_json::{Map, Value};

use crate::diag::{DiagCode, Diagnostic};
use crate::play_expect::{parse_expect, read_error_input_expects, ResultExpect};
use crate::source::{safe_ident, LoadedPack};

/// 1 操作で受講者がする入力。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlayOp {
    /// `cmd:`。入力欄に打つ文字列そのまま。実行時は `text:` と同じく画面と同じ関数で分ける。
    Command(String),
    /// `text:`。入力欄に打つ文字列そのまま。実行時は `cmd:` と同じく画面と同じ関数で分ける。
    Text(String),
    /// `choice:`。
    Choice(String),
    /// `ui: "<view> <path>"`。
    Ui {
        /// ビューの ID。
        view: String,
        /// ビュー内の指す先。
        path: String,
    },
    /// `approval:`。
    Approval {
        /// `approve`・`reject`・`revise`。
        decision: ApprovalWord,
        /// 「直す」の対象。
        target: Option<String>,
    },
    /// `cancel: true`。
    Cancel,
    /// `tick: true`（進行 1 つ）。
    Tick,
    /// `env: save`。実行環境の保存（画面の上部の保存のボタン）。`input: env_action save` の Step が待つ操作。
    /// 書き出し（`export`）は実行時に結線していないため、読み取りで断る。
    Save,
}

/// 承認の 3 語。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalWord {
    /// 承認。
    Approve,
    /// 却下。
    Reject,
    /// 直す。
    Revise,
}

/// 通し試験の 1 操作の期待。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Expect {
    /// 受付・拒否・問い返し（誤入力の期待と同じ 3 形）。
    Result(ResultExpect),
    /// `achieved`（確認の操作の達成）。
    Achieved,
    /// `progress`（進行が 1 つ進んだ）。
    Progress,
}

/// 世界状態の確かめの種類（`world:` の欄の名前）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorldCheckKind {
    /// `has`: 経路の行がある。
    Has,
    /// `lacks`: 経路の行が無い。
    Lacks,
    /// `attrs`: 行の属性が値と等しい（`world_attr` と同じ形 `{path, attr, eq}`）。
    Attr,
}

/// 入力の後に確かめる世界状態 1 件。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldCheck {
    /// 種類。
    pub kind: WorldCheckKind,
    /// 種類の列の中の位置（1 始まり）。外れたときの注記に使う。
    pub nth: usize,
    /// 評価する条件（`lacks` は `world_has` の否定）。
    pub cond: Condition,
}

/// 入力と期待の組。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptStep {
    /// 入力。
    pub op: PlayOp,
    /// 期待。
    pub expect: Expect,
    /// 期待が合った後に確かめる世界状態（`world:`。省略で空）。
    pub world: Vec<WorldCheck>,
}

/// 模範解答の終わりの条件。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum End {
    /// 章を完了している。
    Complete,
    /// 現在の Step がこの実体 ID である。
    AtStep(String),
}

/// 開始点 1 つ分の入力列。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Segment {
    /// 開始点の ID。
    pub start: String,
    /// 入力列。
    pub steps: Vec<ScriptStep>,
}

/// 模範解答の終わりの後の確かめ 1 件（`asserts`）。Step の実体が達成か。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepAssert {
    /// `asserts` の列の中の位置（1 始まり）。
    pub nth: usize,
    /// Step の実体 ID（`<scope>/<step>`）。
    pub uid: String,
    /// 達成であることを期待するか（偽なら達成でないこと）。
    pub achieved: bool,
}

/// 模範解答 1 本。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Playthrough {
    /// 項目の名前（`playthrough:<id>`）から接頭辞を除いた ID。安全でなければ `#n`。
    pub id: String,
    /// 終わりの条件。
    pub end: End,
    /// 開始点ごとの入力列。
    pub segments: Vec<Segment>,
    /// 終わりの後の確かめ（省略で空）。
    pub asserts: Vec<StepAssert>,
    /// 判定しない条件の `asserts` があるか。
    pub unjudged_asserts: bool,
}

/// 返った文面の期待（`text_checks` の `input` の `expect_*`）。書かれた欄だけを確かめる。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TextExpect {
    /// `expect_rejection`。文面の ID。
    pub id: Option<String>,
    /// `expect_message`。差し込みの後の文面。
    pub message: Option<String>,
    /// `expect_next_action`。差し込みの後の次の行動。
    pub next_action: Option<String>,
}

/// 誤入力 1 件、または文面の確認 1 件。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorInput {
    /// ID。安全でなければ `#n`。
    pub id: String,
    /// 開始点の ID。
    pub start: String,
    /// 本番の入力の前に流す入力列。
    pub pre: Vec<ScriptStep>,
    /// 本番の入力。
    pub input: PlayOp,
    /// 期待。
    pub expect: ResultExpect,
    /// 文面の期待。誤入力では空。
    pub text: TextExpect,
}

/// 案内レベルの確認 1 件。開始点に入った状態で、Step の実体に出す本文とヒントを確かめる。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuidanceCheck {
    /// ID。安全でなければ `#n`。
    pub id: String,
    /// 開始点。
    pub start: String,
    /// 確かめる Step の実体 ID。
    pub step: String,
    /// 確かめる前に切り替える水準。
    pub set_level: Option<GuidanceLevel>,
    /// 期待する水準。
    pub expect_level: Option<GuidanceLevel>,
    /// 期待する本文のパス。本文が無いことの期待は [`NO_BODY`]。
    pub body: Option<String>,
    /// 期待するヒントの ID の並び。
    pub hints: Option<Vec<String>>,
}

/// `guidance_checks` の `body` で、本文が無いことを表す語。
pub const NO_BODY: &str = "なし";

/// 本版では判定しない定義（定義があるのに通ったと見せないため、実行系が不合格に倒す）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unsupported {
    /// 模範解答の `asserts` に、「Step の実体が達成」以外の条件がある。
    Asserts,
}

impl Unsupported {
    /// 教材テストの欄の名前（固定語）。
    pub fn word(self) -> &'static str {
        match self {
            Self::Asserts => "asserts",
        }
    }
}

/// 型つきで読んだ教材テスト。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Script {
    /// 模範解答。
    pub playthroughs: Vec<Playthrough>,
    /// 誤入力。
    pub error_inputs: Vec<ErrorInput>,
    /// 文面の確認。
    pub text_checks: Vec<ErrorInput>,
    /// 案内レベルの確認。
    pub guidance_checks: Vec<GuidanceCheck>,
    /// 判定しない定義。
    pub unsupported: Vec<Unsupported>,
}

fn diag(file: &str, item: &str, code: DiagCode, message: String) -> Diagnostic {
    let file = if file.trim().is_empty() { "." } else { file };
    // file と item は空でない値にしたので、Diagnostic::new は失敗しない。
    Diagnostic::new(file, item, code, message).expect("file and item are non-empty")
}

/// 一覧の要素の ID。`safe_ident` を通るときだけ写し、そうでなければ 1 始まりの位置にする。
fn id_of(index: usize, v: &Value) -> String {
    match v.get("id").and_then(Value::as_str) {
        Some(id) if safe_ident(id) => id.to_string(),
        _ => format!("#{}", index + 1),
    }
}

/// 入力の鍵の組を読む。`expect` は呼び出し側が扱うので、ここでは鍵として許す。
fn read_op(obj: &Map<String, Value>) -> Result<PlayOp, &'static str> {
    const INPUT_KEYS: [&str; 8] = [
        "cmd", "text", "choice", "ui", "approval", "cancel", "tick", "env",
    ];
    for k in obj.keys() {
        if !INPUT_KEYS.contains(&k.as_str()) && !["expect", "target", "world"].contains(&k.as_str())
        {
            return Err("input has an unknown key");
        }
    }
    let present: Vec<&str> = INPUT_KEYS
        .iter()
        .copied()
        .filter(|k| obj.contains_key(*k))
        .collect();
    let [key] = present.as_slice() else {
        return Err("input must have exactly one input key");
    };
    let string = |k: &str| obj.get(k).and_then(Value::as_str).map(str::to_string);
    if obj.contains_key("target") && *key != "approval" {
        return Err("target is only for approval");
    }
    match *key {
        "cmd" => string("cmd")
            .map(PlayOp::Command)
            .ok_or("cmd must be a string"),
        "text" => string("text")
            .map(PlayOp::Text)
            .ok_or("text must be a string"),
        "choice" => string("choice")
            .map(PlayOp::Choice)
            .ok_or("choice must be a string"),
        "ui" => {
            let s = string("ui").ok_or("ui must be a string")?;
            match s.split_once(' ') {
                Some((view, path)) if !view.is_empty() && !path.is_empty() => Ok(PlayOp::Ui {
                    view: view.to_string(),
                    path: path.to_string(),
                }),
                _ => Err("ui must be `<view> <path>`"),
            }
        }
        "approval" => {
            let decision = match string("approval").as_deref() {
                Some("approve") => ApprovalWord::Approve,
                Some("reject") => ApprovalWord::Reject,
                Some("revise") => ApprovalWord::Revise,
                _ => return Err("approval must be approve, reject or revise"),
            };
            let target = match obj.get("target") {
                None => None,
                Some(Value::String(t)) => Some(t.clone()),
                Some(_) => return Err("target must be a string"),
            };
            Ok(PlayOp::Approval { decision, target })
        }
        "cancel" if obj.get("cancel") == Some(&Value::Bool(true)) => Ok(PlayOp::Cancel),
        "tick" if obj.get("tick") == Some(&Value::Bool(true)) => Ok(PlayOp::Tick),
        "env" => match string("env").as_deref() {
            Some("save") => Ok(PlayOp::Save),
            _ => Err("env must be save"),
        },
        _ => Err("cancel and tick must be true"),
    }
}

fn read_step_expect(obj: &Map<String, Value>) -> Result<Expect, &'static str> {
    match obj.get("expect") {
        Some(Value::String(s)) => match s.as_str() {
            "achieved" => Ok(Expect::Achieved),
            "progress" => Ok(Expect::Progress),
            other => parse_expect(other)
                .map(Expect::Result)
                .map_err(|_| "expect is not a known result"),
        },
        Some(_) => Err("expect must be a string"),
        None => Err("expect is missing"),
    }
}

/// `world: { has: [<path>], lacks: [<path>], attrs: [{path, attr, eq}] }` を読む。欄はどれも省略できる。
fn read_world(v: Option<&Value>) -> Result<Vec<WorldCheck>, &'static str> {
    let Some(v) = v else {
        return Ok(Vec::new());
    };
    let obj = v.as_object().ok_or("world must be a table")?;
    if obj
        .keys()
        .any(|k| !["has", "lacks", "attrs"].contains(&k.as_str()))
    {
        return Err("world has an unknown key");
    }
    let mut out = Vec::new();
    for (key, kind, word) in [
        ("has", WorldCheckKind::Has, "world_has"),
        ("lacks", WorldCheckKind::Lacks, "world_has"),
        ("attrs", WorldCheckKind::Attr, "world_attr"),
    ] {
        let Some(list) = obj.get(key) else { continue };
        let list = list
            .as_array()
            .ok_or("world has, lacks and attrs must be lists")?;
        for (n, item) in list.iter().enumerate() {
            let one = Value::Object(Map::from_iter([(word.to_string(), item.clone())]));
            let c = Condition::from_value(&one).map_err(|_| "world check is not readable")?;
            let cond = match kind {
                WorldCheckKind::Lacks => Condition::Not(Box::new(c)),
                _ => c,
            };
            out.push(WorldCheck {
                kind,
                nth: n + 1,
                cond,
            });
        }
    }
    Ok(out)
}

fn read_step(v: &Value) -> Result<ScriptStep, &'static str> {
    let obj = v.as_object().ok_or("step must be a table")?;
    Ok(ScriptStep {
        op: read_op(obj)?,
        expect: read_step_expect(obj)?,
        world: read_world(obj.get("world"))?,
    })
}

fn read_steps(v: Option<&Value>, what: &'static str) -> Result<Vec<ScriptStep>, String> {
    let arr = match v {
        None => return Ok(Vec::new()),
        Some(Value::Array(a)) => a,
        Some(_) => return Err(format!("{what} must be a list")),
    };
    arr.iter()
        .enumerate()
        .map(|(n, s)| read_step(s).map_err(|m| format!("{what} {}: {m}", n + 1)))
        .collect()
}

/// `asserts` を読む。戻り値は判定する確かめと、判定しない条件があったか。
///
/// 判定するのは `cond: { step: { step, state: achieved } }` だけ。形の誤りは `Err`（`E-PARSE`）で、
/// どの欄かを固定の語で書く（入力の値・未知の欄の名前は写さない）。
fn read_asserts(v: Option<&Value>) -> Result<(Vec<StepAssert>, bool), String> {
    let Some(v) = v else {
        return Ok((Vec::new(), false));
    };
    let mut out = Vec::new();
    let mut unjudged = false;
    for (n, item) in v
        .as_array()
        .ok_or("asserts must be a list")?
        .iter()
        .enumerate()
    {
        let nth = n + 1;
        let bad = |m: &str| format!("assert {nth}: {m}");
        let obj = item.as_object().ok_or_else(|| bad("must be a table"))?;
        let scope = obj
            .get("scope")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| bad("scope must be a non-empty string"))?;
        let cond = obj.get("cond").ok_or_else(|| bad("cond is missing"))?;
        let expect = obj
            .get("expect")
            .and_then(Value::as_bool)
            .ok_or_else(|| bad("expect must be true or false"))?;
        if obj.len() > 3 {
            return Err(bad("has a field other than scope, cond and expect"));
        }
        match Condition::from_value(cond) {
            Ok(Condition::Step(s)) if s.state == StepState::Achieved => out.push(StepAssert {
                nth,
                uid: format!("{scope}/{}", s.step),
                achieved: expect,
            }),
            Ok(_) => unjudged = true,
            Err(_) => return Err(bad("cond is not readable")),
        }
    }
    Ok((out, unjudged))
}

fn read_playthrough(index: usize, v: &Value) -> Result<Playthrough, String> {
    let obj = v.as_object().ok_or("playthrough must be a table")?;
    let end = match obj.get("end").and_then(Value::as_str) {
        Some("complete") => End::Complete,
        Some(s) if !s.is_empty() => End::AtStep(s.to_string()),
        _ => return Err("playthrough: end must be a non-empty string".to_string()),
    };
    let Some(Value::Array(segs)) = obj.get("segments") else {
        return Err("playthrough: segments must be a list".to_string());
    };
    if segs.is_empty() {
        return Err("playthrough: segments must not be empty".to_string());
    }
    let mut segments = Vec::new();
    for (n, s) in segs.iter().enumerate() {
        let start = s
            .get("start")
            .and_then(Value::as_str)
            .filter(|t| !t.is_empty())
            .ok_or_else(|| format!("playthrough: segment {}: start must be a string", n + 1))?;
        let steps = match s.get("steps") {
            Some(st @ Value::Array(_)) => read_steps(Some(st), "step")
                .map_err(|m| format!("playthrough: segment {}: {m}", n + 1))?,
            _ => {
                return Err(format!(
                    "playthrough: segment {}: steps must be a list",
                    n + 1
                ))
            }
        };
        segments.push(Segment {
            start: start.to_string(),
            steps,
        });
    }
    let (asserts, unjudged_asserts) =
        read_asserts(obj.get("asserts")).map_err(|m| format!("playthrough: {m}"))?;
    Ok(Playthrough {
        id: id_of(index, v),
        end,
        segments,
        asserts,
        unjudged_asserts,
    })
}

/// 誤入力・文面の確認の `input` と `pre` と `start` を読む。`expect` は呼び出し側が読む。
/// `kind` は診断の文面の頭に付ける固定語（`error_input`・`text_check`）。
fn read_error_input(
    kind: &str,
    index: usize,
    v: &Value,
    expect: Option<ResultExpect>,
) -> Result<Option<ErrorInput>, String> {
    let start = v
        .get("start")
        .and_then(Value::as_str)
        .filter(|t| !t.is_empty())
        .ok_or_else(|| format!("{kind}: start must be a string"))?;
    let pre = read_steps(v.get("pre"), "pre").map_err(|m| format!("{kind}: {m}"))?;
    let obj = v
        .get("input")
        .and_then(Value::as_object)
        .ok_or_else(|| format!("{kind}: input must be a table"))?;
    if obj.contains_key("world") {
        return Err(format!(
            "{kind}: world is only for playthrough and pre steps"
        ));
    }
    let op = read_op(obj).map_err(|m| format!("{kind}: {m}"))?;
    Ok(expect.map(|expect| ErrorInput {
        id: id_of(index, v),
        start: start.to_string(),
        pre,
        input: op,
        expect,
        text: TextExpect::default(),
    }))
}

/// 文面の確認 1 件を読む。形は誤入力と同じで、`input` に `expect_*` を 1 つ以上書く。
///
/// 1 つも無いと文面を確かめずに合格するため、`Err`（`E-PARSE`）にする。
fn read_text_check(index: usize, v: &Value) -> Result<Option<ErrorInput>, String> {
    let bad = |m: &str| format!("text_check: {m}");
    let mut v = v.clone();
    let obj = v.as_object_mut().ok_or_else(|| bad("must be a table"))?;
    if obj
        .keys()
        .any(|k| !["id", "start", "pre", "input"].contains(&k.as_str()))
    {
        return Err(bad("has a field other than id, start, pre and input"));
    }
    let input = obj
        .get_mut("input")
        .and_then(Value::as_object_mut)
        .ok_or_else(|| bad("input must be a table"))?;
    let mut take = |k: &str| match input.remove(k) {
        None => Ok(None),
        Some(Value::String(s)) => Ok(Some(s)),
        Some(_) => Err(bad(&format!("{k} must be a string"))),
    };
    let text = TextExpect {
        id: take("expect_rejection")?,
        message: take("expect_message")?,
        next_action: take("expect_next_action")?,
    };
    if text == TextExpect::default() {
        return Err(bad(
            "input needs expect_rejection, expect_message or expect_next_action",
        ));
    }
    let expect = match input.get("expect") {
        Some(Value::String(s)) => parse_expect(s).map_err(|e| bad(&e.to_string()))?,
        Some(_) => return Err(bad("expect must be a string")),
        None => return Err(bad("expect is missing")),
    };
    let check = read_error_input("text_check", index, &v, Some(expect))?;
    Ok(check.map(|c| ErrorInput { text, ..c }))
}

/// 案内レベルの確認 1 件を読む。
///
/// `expect_level`・`body`・`hints` が 1 つも無いと、水準も表示も確かめずに合格するため、`Err`（`E-PARSE`）にする。
fn read_guidance_check(index: usize, v: &Value) -> Result<GuidanceCheck, String> {
    let bad = |m: &str| format!("guidance_check: {m}");
    let obj = v.as_object().ok_or_else(|| bad("must be a table"))?;
    let known = [
        "id",
        "start",
        "step",
        "set_level",
        "expect_level",
        "body",
        "hints",
    ];
    if obj.keys().any(|k| !known.contains(&k.as_str())) {
        return Err(bad(
            "has a field other than id, start, step, set_level, expect_level, body and hints",
        ));
    }
    let text = |k: &str| match obj.get(k) {
        None => Ok(None),
        Some(Value::String(s)) if !s.is_empty() => Ok(Some(s.clone())),
        Some(_) => Err(bad(&format!("{k} must be a non-empty string"))),
    };
    let need = |k: &str| text(k)?.ok_or_else(|| bad(&format!("{k} is missing")));
    let level = |k: &str| {
        obj.get(k)
            .map(|v| v.as_str().and_then(GuidanceLevel::parse))
            .map(|l| l.ok_or_else(|| bad(&format!("{k} must be one of A, B, C"))))
            .transpose()
    };
    let hints = match obj.get("hints") {
        None => None,
        Some(v) => Some(
            v.as_array()
                .and_then(|a| a.iter().map(|h| h.as_str().map(String::from)).collect())
                .ok_or_else(|| bad("hints must be a list of strings"))?,
        ),
    };
    let check = GuidanceCheck {
        id: id_of(index, v),
        start: need("start")?,
        step: need("step")?,
        set_level: level("set_level")?,
        expect_level: level("expect_level")?,
        body: text("body")?,
        hints,
    };
    if check.expect_level.is_none() && check.body.is_none() && check.hints.is_none() {
        return Err(bad("needs expect_level, body or hints"));
    }
    Ok(check)
}

/// 教材テストを読む。誤りがあれば、一覧の順の診断（`E-PARSE`、無い・空は `E-STRUCTURE`）を返す。
///
/// 診断が 1 件でもあれば `Err` で、試験は流さない。誤入力の `expect` の診断は [`read_error_input_expects`] のものを
/// 1 回だけ出す。
pub fn read(pack: &LoadedPack) -> Result<Script, Vec<Diagnostic>> {
    let (Some(file), Some(tests)) = (pack.tests_file.as_deref(), pack.tests.as_ref()) else {
        return Err(vec![diag(
            "tests",
            "tests",
            DiagCode::Structure,
            "test requires at least one playthrough".to_string(),
        )]);
    };
    let mut diags = Vec::new();
    if tests.playthroughs.is_empty() {
        diags.push(diag(
            file,
            "tests",
            DiagCode::Structure,
            "test requires at least one playthrough".to_string(),
        ));
    }
    let mut script = Script::default();
    for (n, v) in tests.playthroughs.iter().enumerate() {
        match read_playthrough(n, v) {
            Ok(p) => script.playthroughs.push(p),
            Err(m) => diags.push(diag(
                file,
                &format!("playthrough:{}", id_of(n, v)),
                DiagCode::Parse,
                m,
            )),
        }
    }
    let expects = match read_error_input_expects(pack) {
        Ok(e) => Some(e),
        Err(d) => {
            diags.extend(d);
            None
        }
    };
    for (n, v) in tests.error_inputs.iter().enumerate() {
        let expect = expects
            .as_ref()
            .and_then(|e| e.get(n))
            .map(|(_, expect)| *expect);
        match read_error_input("error_input", n, v, expect) {
            Ok(Some(e)) => script.error_inputs.push(e),
            Ok(None) => {}
            Err(m) => diags.push(diag(
                file,
                &format!("error_input:{}", id_of(n, v)),
                DiagCode::Parse,
                m,
            )),
        }
    }
    for (n, v) in tests.text_checks.iter().enumerate() {
        match read_text_check(n, v) {
            Ok(c) => script.text_checks.extend(c),
            Err(m) => diags.push(diag(
                file,
                &format!("text_check:{}", id_of(n, v)),
                DiagCode::Parse,
                m,
            )),
        }
    }
    for (n, v) in tests.guidance_checks.iter().enumerate() {
        match read_guidance_check(n, v) {
            Ok(c) => script.guidance_checks.push(c),
            Err(m) => diags.push(diag(
                file,
                &format!("guidance_check:{}", id_of(n, v)),
                DiagCode::Parse,
                m,
            )),
        }
    }
    if script.playthroughs.iter().any(|p| p.unjudged_asserts) {
        script.unsupported.push(Unsupported::Asserts);
    }
    if diags.is_empty() {
        Ok(script)
    } else {
        Err(diags)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fandhe_workshop_contract::judgment::RejectCategory;
    use serde_json::json;

    fn op(v: Value) -> Result<PlayOp, &'static str> {
        read_op(v.as_object().expect("object"))
    }

    #[test]
    fn reads_every_input_shape() {
        assert_eq!(
            op(json!({"cmd": "/x a"})),
            Ok(PlayOp::Command("/x a".into()))
        );
        assert_eq!(op(json!({"text": "hi"})), Ok(PlayOp::Text("hi".into())));
        assert_eq!(op(json!({"choice": "c"})), Ok(PlayOp::Choice("c".into())));
        assert_eq!(
            op(json!({"ui": "v-files a/b c"})),
            Ok(PlayOp::Ui {
                view: "v-files".into(),
                path: "a/b c".into()
            })
        );
        assert_eq!(
            op(json!({"approval": "revise", "target": "t"})),
            Ok(PlayOp::Approval {
                decision: ApprovalWord::Revise,
                target: Some("t".into())
            })
        );
        assert_eq!(op(json!({"cancel": true})), Ok(PlayOp::Cancel));
        assert_eq!(op(json!({"tick": true})), Ok(PlayOp::Tick));
        assert_eq!(op(json!({"env": "save"})), Ok(PlayOp::Save));
    }

    #[test]
    fn rejects_malformed_inputs() {
        for v in [
            json!({}),
            json!({"expect": "accepted"}),
            json!({"cmd": "a", "text": "b"}),
            json!({"cmd": 1}),
            json!({"foo": "x"}),
            json!({"ui": "only-view"}),
            json!({"approval": "maybe"}),
            json!({"cancel": false}),
            json!({"tick": "yes"}),
            json!({"cmd": "a", "target": "t"}),
        ] {
            assert!(op(v.clone()).is_err(), "{v}");
        }
    }

    #[test]
    fn rejects_env_other_than_save() {
        for (v, why) in [
            (json!({"env": "export"}), "env must be save"),
            (json!({"env": "Save"}), "env must be save"),
            (json!({"env": true}), "env must be save"),
            (
                json!({"env": "save", "choice": "c"}),
                "input must have exactly one input key",
            ),
            (
                json!({"env": "save", "target": "t"}),
                "target is only for approval",
            ),
        ] {
            assert_eq!(op(v.clone()), Err(why), "{v}");
        }
    }

    #[test]
    fn reads_expect_words() {
        let e = |s: &str| read_step_expect(json!({"expect": s}).as_object().expect("object"));
        assert_eq!(e("achieved"), Ok(Expect::Achieved));
        assert_eq!(e("progress"), Ok(Expect::Progress));
        assert_eq!(
            e("accepted"),
            Ok(Expect::Result(ResultExpect::Accepted { free_text: false }))
        );
        assert_eq!(
            e("rejected:busy"),
            Ok(Expect::Result(ResultExpect::Rejected(RejectCategory::Busy)))
        );
        assert!(e("bogus").is_err());
        assert!(e("rejected").is_err());
    }

    #[test]
    fn reads_world_checks_in_key_order() {
        let w = read_world(Some(&json!({
            "attrs": [{"path": "a", "attr": "k", "eq": "v"}],
            "lacks": ["b"],
            "has": ["a", "c"],
        })))
        .expect("reads");
        let kinds: Vec<_> = w.iter().map(|c| (c.kind, c.nth)).collect();
        assert_eq!(
            kinds,
            [
                (WorldCheckKind::Has, 1),
                (WorldCheckKind::Has, 2),
                (WorldCheckKind::Lacks, 1),
                (WorldCheckKind::Attr, 1)
            ]
        );
        assert_eq!(
            w[2].cond,
            Condition::Not(Box::new(Condition::WorldHas("b".into())))
        );
        assert_eq!(read_world(None), Ok(Vec::new()));
    }

    #[test]
    fn rejects_malformed_world_checks() {
        for v in [
            json!("a"),
            json!({"has": "a"}),
            json!({"has": [""]}),
            json!({"has": [1]}),
            json!({"seen": ["a"]}),
            json!({"attrs": [{"path": "a", "attr": "k"}]}),
            json!({"attrs": [{"path": "a", "attr": "k", "eq": "v", "x": 1}]}),
        ] {
            assert!(read_world(Some(&v)).is_err(), "{v}");
        }
        let world_on_input = json!({"start": "s", "input": {"cmd": "/x", "world": {}}});
        assert!(read_error_input("error_input", 0, &world_on_input, None).is_err());
    }

    #[test]
    fn unsafe_ids_become_positions() {
        assert_eq!(id_of(1, &json!({"id": "a b"})), "#2");
        assert_eq!(id_of(0, &json!({"id": "ok-1"})), "ok-1");
        assert_eq!(id_of(0, &json!({})), "#1");
    }

    #[test]
    fn asserts_read_step_achieved_and_mark_the_rest_unjudged() {
        let step = |state: &str| json!({"step": {"step": "st-1", "state": state}});
        let one = |cond: Value| json!([{"scope": "m@i", "cond": cond, "expect": false}]);
        let want = StepAssert {
            nth: 1,
            uid: "m@i/st-1".into(),
            achieved: false,
        };
        assert_eq!(
            read_asserts(Some(&one(step("achieved")))),
            Ok((vec![want], false))
        );
        for cond in [
            step("skipped"),
            json!({"flag": "f"}),
            json!({"world_has": "a"}),
            json!({"not": step("achieved")}),
            json!({"all": [step("achieved")]}),
        ] {
            assert_eq!(read_asserts(Some(&one(cond))), Ok((Vec::new(), true)));
        }
        for none in [None, Some(&json!([]))] {
            assert_eq!(read_asserts(none), Ok((Vec::new(), false)));
        }
    }

    #[test]
    fn rejects_malformed_asserts() {
        let cond = json!({"step": {"step": "st-1", "state": "achieved"}});
        let list = "asserts must be a list";
        let scope = "assert 1: scope must be a non-empty string";
        let expect = "assert 1: expect must be true or false";
        let unreadable = "assert 1: cond is not readable";
        for (v, want) in [
            (json!(null), list),
            (json!({}), list),
            (json!(["main/st-1"]), "assert 1: must be a table"),
            (json!([{"scope": "main", "cond": cond}]), expect),
            (
                json!([{"scope": "main", "cond": cond, "expect": "SECRET"}]),
                expect,
            ),
            (json!([{"scope": "", "cond": cond, "expect": true}]), scope),
            (json!([{"scope": 1, "cond": cond, "expect": true}]), scope),
            (json!([{"cond": cond, "expect": true}]), scope),
            (
                json!([{"scope": "main", "expect": true}]),
                "assert 1: cond is missing",
            ),
            // 未知の欄の名前は写さない。
            (
                json!([{"scope": "main", "cond": cond, "expect": true, "SECRET": 1}]),
                "assert 1: has a field other than scope, cond and expect",
            ),
            (
                json!([{"scope": "main", "cond": {"step": "st-1"}, "expect": true}]),
                unreadable,
            ),
            (
                json!([{"scope": "main", "cond": {"step": {"step": "st-1", "state": "SECRET"}}, "expect": true}]),
                unreadable,
            ),
        ] {
            assert_eq!(read_asserts(Some(&v)), Err(want.to_string()), "{v}");
        }
    }

    #[test]
    fn rejects_malformed_text_checks() {
        let with = |k: &str, val: Value| {
            let mut input = json!({"cmd": "/x", "expect": "rejected:busy", "expect_message": "m"});
            input[k] = val;
            json!({"start": "s", "input": input})
        };
        assert!(read_text_check(0, &with("expect_rejection", json!("rj"))).is_ok());
        for (v, want) in [
            (json!("SECRET"), "must be a table"),
            (
                json!({"start": "s", "SECRET": 1}),
                "has a field other than id, start, pre and input",
            ),
            (json!({"start": "s"}), "input must be a table"),
            (
                json!({"input": with("cmd", json!("/x"))["input"]}),
                "start must be a string",
            ),
            (
                json!({"start": "s", "input": {"cmd": "/x", "expect": "rejected:busy"}}),
                "input needs expect_rejection, expect_message or expect_next_action",
            ),
            (
                json!({"start": "s", "input": {"cmd": "/x", "expect_message": "m"}}),
                "expect is missing",
            ),
            (with("expect", json!(1)), "expect must be a string"),
            (
                with("expect", json!("rejected")),
                "expect: rejected needs a category",
            ),
            (
                with("expect_rejection", json!(1)),
                "expect_rejection must be a string",
            ),
            (
                with("expect_message", json!(["SECRET"])),
                "expect_message must be a string",
            ),
            (
                with("expect_next_action", json!(null)),
                "expect_next_action must be a string",
            ),
            (with("SECRET", json!(1)), "input has an unknown key"),
            (
                json!({"start": "s", "input": with("cmd", json!("/x"))["input"],
                    "pre": [{"cmd": "/x", "expect": "accepted", "expect_message": "m"}]}),
                "pre 1: input has an unknown key",
            ),
        ] {
            assert_eq!(
                read_text_check(0, &v),
                Err(format!("text_check: {want}")),
                "{v}"
            );
        }
    }

    #[test]
    fn rejects_malformed_guidance_checks() {
        let with = |k: &str, val: Value| {
            let mut v = json!({"id": "g", "start": "s", "step": "main/a", "hints": []});
            v[k] = val;
            v
        };
        assert!(read_guidance_check(0, &with("set_level", json!("C"))).is_ok());
        for (v, want) in [
            (json!("SECRET"), "must be a table"),
            (
                with("SECRET", json!(1)),
                "has a field other than id, start, step, set_level, expect_level, body and hints",
            ),
            (json!({"step": "main/a", "hints": []}), "start is missing"),
            (json!({"start": "s", "hints": []}), "step is missing"),
            (with("step", json!("")), "step must be a non-empty string"),
            (
                with("set_level", json!("SECRET")),
                "set_level must be one of A, B, C",
            ),
            (
                with("expect_level", json!(null)),
                "expect_level must be one of A, B, C",
            ),
            (with("body", json!(null)), "body must be a non-empty string"),
            (
                with("hints", json!("SECRET")),
                "hints must be a list of strings",
            ),
            (with("hints", json!([1])), "hints must be a list of strings"),
            (
                json!({"start": "s", "step": "main/a", "set_level": "B"}),
                "needs expect_level, body or hints",
            ),
        ] {
            assert_eq!(
                read_guidance_check(0, &v),
                Err(format!("guidance_check: {want}")),
                "{v}"
            );
        }
    }

    #[test]
    fn playthrough_needs_segments_and_end() {
        let ok = json!({"id": "p", "end": "complete", "segments": [
            {"start": "s-1", "steps": [{"cmd": "/x", "expect": "accepted"}]}]});
        let p = read_playthrough(0, &ok).expect("reads");
        assert_eq!(p.end, End::Complete);
        assert_eq!(p.segments.len(), 1);
        for bad in [
            json!({"id": "p", "end": "", "segments": []}),
            json!({"id": "p", "end": "complete", "segments": []}),
            json!({"id": "p", "end": "complete"}),
            json!({"id": "p", "end": "complete", "segments": [{"steps": []}]}),
            json!({"id": "p", "end": "complete", "segments": [{"start": "s", "steps": [{"cmd": "x"}]}]}),
        ] {
            assert!(read_playthrough(0, &bad).is_err(), "{bad}");
        }
    }
}
