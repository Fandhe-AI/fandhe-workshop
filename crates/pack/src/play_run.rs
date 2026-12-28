//! 教材テストを共通エンジン（core の `Session`）で流す実行系と、合否の判定（TASK-404 1/3、AUTHOR-4）。
//!
//! 呼び出し元は `cli::run_test` と結合試験である。判定の論理は core の `apply` に任せ、ここは入力を `Op` に写し、
//! 追加されたイベント列から 1 操作の観測値を決めて、期待と比べるだけにする（判定を再実装しない）。
//!
//! 流す前の関門（[`run_pack`]）は、読み込み → `validate` → 教材テストの読み取り → `compile` の順で、
//! 1 つでも診断があれば試験を流さない（fail-closed。[`TestOutcome::NotRun`]）。
//!
//! 開始は画面（`web::start_select`）と同じく `ir.starts` の `node` から `Session::begun_at`（`Control::Begin` と同じ規則）で作る。
//! 進行の宛先も `web::tick_schedule::next_tick` と同じ式で組む。pack から web へは依存しないので式を写し、
//! 画面側が変わるときは本モジュールも同じ変更で追従する。
//!
//! `cmd:`・`text:` は、どちらも入力欄に打つ文字列として画面の送信と同じ `submit_input` で分ける（TASK-406 1/2、AUTHOR-7）。
//! 接頭辞は IR の `pack.profile` から 1 回だけ読み、読めなければ送らず `no_judgment` にする（画面も送らない）。
//! 鍵と分けの食い違い（`E-PLAY-INPUT-CLASS`）は [`run_loaded`] が `profile::check_play_inputs` で集め、入力は止めず画面と
//! 同じ判定で流した上で [`Report::input_class`] に持つ。1 件でもあれば [`Report::all_passed`] は偽になる（TASK-406 2/2）。
//! 画面の表示（ビューの行・本文・外観・入力欄が隠れること・見た目）と停止（Esc）は確かめない（`docs/cli.md` 12.1）。
//!
//! R-22・R-21 の数（TASK-405 1/2、AUTHOR-5）は [`Tally`] に操作ごとに足す。達成はイベントの `Achieved` から区分し
//! （確認の操作・省くと明示した Step・確認なし）、返した文面は `Judged` から数える。差し込みの後に「次の行動」が空になる
//! 入力は core が `Judged` を置かず `Warning` に倒すため、イベントだけでは数えられない。そこで `Op::Input` の前に
//! `judge::judge_input` を同じ評価器（`accept::on_input` と同じ `NoConditions`）で 1 回呼んで検出する。core が評価器を
//! 変えるときは本モジュールも同じ変更で追従する。
//!
//! 入った Step の実体（TASK-405 2/2、AUTHOR-6）は、全件で入った `uid` の集合を [`Report::entered`] に集める。
//! 開始点には `Session::begun_at`（`Control::Begin` と同じ規則。#2164）で入り、その入場は返った `Event::Entered` から数える。
//! 以後の入場は `apply` が返す `Event::Entered` から、2 つ目以降の `Control::Begin` の入場も同じ読み方で足す。`use` の節点は分母（[`Report::steps`]）に入れない。
//!
//! 扱わないこと
//! - 最終行（後続）。開始点の切り替え（`Control::Begin`）の拒否は文面を持たず、R-21 の数に入れない。PASS・FAIL・集計の行は `cli::run_test` が `cli_contract` の関数で書く（TASK-404 2/3・3/3）。報告 [`Report`] が材料と試験の診断を持つ
//! - 空白だけの `cmd:`・`text:` を送らないこと（画面は送らないが、ここは分けた結果をそのまま適用する。既知の差）
//! - `asserts` の「Step の実体が達成」以外の条件の判定（[`Report::unsupported`] に積み、不合格に倒す）
//!
//! 全域かつ決定的である。I/O は [`run_pack`] の `source::load` だけで、時刻・乱数を持たない。

use std::collections::BTreeSet;
use std::path::Path;

use fandhe_workshop_contract::confirm_spec::{achievement, Achievement, ConfirmKind};
use fandhe_workshop_contract::guidance::{visible_hints, GuidanceLevel};
use fandhe_workshop_contract::ir::Ir;
use fandhe_workshop_contract::judgment::{Judgment, RejectCategory};
use fandhe_workshop_contract::profile::read_profile;
use fandhe_workshop_core::addr::{Root, StepUid, TickAddr};
use fandhe_workshop_core::chapter_end::chapter_end_in;
use fandhe_workshop_core::condition::eval_condition;
use fandhe_workshop_core::effect::NoConditions;
use fandhe_workshop_core::event::{ControlKind, Event, RefuseReason};
use fandhe_workshop_core::history_replay::submit_input;
use fandhe_workshop_core::input::{Control, Decision, Input, Op};
use fandhe_workshop_core::judge::{judge_input, JudgeError};
use fandhe_workshop_core::session::RunState;
use fandhe_workshop_core::step_status::StepStatus;
use fandhe_workshop_core::text_fill::{filled_text, FilledText};
use fandhe_workshop_core::{BeginAtRefusal, Session};

use crate::cli_contract::PackSummary;
use crate::compile::compile;
use crate::diag::{DiagCode, Diagnostic};
use crate::guidance::body_for;
use crate::play_expect::ResultExpect;
use crate::play_script::{
    self, ApprovalWord, End, ErrorInput, Expect, GuidanceCheck, PlayOp, Playthrough, Script,
    ScriptStep, StepAssert, TextExpect, Unsupported, WorldCheckKind, NO_BODY,
};
use crate::source::{self, LoadedPack};
use crate::validate;

/// 1 操作で観測した結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Observed {
    /// 受付（`free_text` は自然文の受付の注記つき）。
    Accepted {
        /// `accepted:free_text_unjudged` か。
        free_text: bool,
    },
    /// 拒否。
    Rejected(RejectCategory),
    /// 問い返し。
    Clarified,
    /// 確認の操作による達成。
    Achieved,
    /// 進行が 1 つ進んだ。
    Progress,
    /// 無視された。
    Ignored,
    /// 実行環境の操作が拒否された。
    Refused,
    /// 警告が出た（想定外の状態）。
    Warning,
    /// 遷移の上限で止まった（SAFE-23）。
    TransitionLimit,
    /// 判定が 1 件も無かった。
    NoJudgment,
    /// 開始点が無い。
    UnknownStart,
    /// 開始点の `requires`（開始条件）が成り立たず、入れなかった。
    StartUnmet,
    /// 開始点に入れなかった（効果・案内が読めないなど。`Control::Begin` が成立しない）。
    StartBlocked,
}

impl Observed {
    /// 教材テストの期待と同じ書き方の語（`rejected:busy` など）。後続の FAIL の行が使う。
    pub fn word(&self) -> String {
        match self {
            Observed::Accepted { free_text: false } => "accepted".to_string(),
            Observed::Accepted { free_text: true } => "accepted:free_text_unjudged".to_string(),
            Observed::Rejected(c) => format!("rejected:{}", c.as_str()),
            Observed::Clarified => "clarified".to_string(),
            Observed::Achieved => "achieved".to_string(),
            Observed::Progress => "progress".to_string(),
            Observed::Ignored => "ignored".to_string(),
            Observed::Refused => "refused".to_string(),
            Observed::Warning => "warning".to_string(),
            Observed::TransitionLimit => "transition_limit".to_string(),
            Observed::NoJudgment => "no_judgment".to_string(),
            Observed::UnknownStart => "unknown_start".to_string(),
            Observed::StartUnmet => "start_unmet".to_string(),
            Observed::StartBlocked => "start_blocked".to_string(),
        }
    }

    fn matches_expect(&self, e: &Expect) -> bool {
        match (e, self) {
            (Expect::Achieved, Observed::Achieved) | (Expect::Progress, Observed::Progress) => true,
            (Expect::Result(r), o) => o.matches_result(r),
            _ => false,
        }
    }

    fn matches_result(&self, r: &ResultExpect) -> bool {
        match (r, self) {
            (ResultExpect::Accepted { free_text }, Observed::Accepted { free_text: f }) => {
                free_text == f
            }
            (ResultExpect::Rejected(c), Observed::Rejected(o)) => c == o,
            (ResultExpect::Clarified, Observed::Clarified) => true,
            _ => false,
        }
    }
}

/// 不合格の位置。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    /// 入力が期待と合わなかった。
    Mismatch {
        /// 何番目の segment か（1 始まり。誤入力は 0）。
        segment: usize,
        /// 何番目の入力か（1 始まり。誤入力の本番の入力と開始できない場合は 0）。
        step: usize,
        /// 期待の語。
        expected: String,
        /// 観測した結果。
        observed: Observed,
    },
    /// 入力の結果は期待どおりだったが、その後の世界状態の確かめ（`world:`）が外れた。経路・値は持たない。
    World {
        /// 何番目の segment か（1 始まり。誤入力の `pre` は 0）。
        segment: usize,
        /// 何番目の入力か（1 始まり）。
        step: usize,
        /// 外れた確かめの種類。
        kind: WorldCheckKind,
        /// 種類の列の中の位置（1 始まり）。
        nth: usize,
    },
    /// 終わりの条件を満たさなかった。実体 ID は持たず、条件の種類だけを持つ。
    EndNotReached {
        /// `end: complete` だったか（偽なら Step の指定）。
        complete: bool,
    },
    /// 終わりの条件は満たしたが、`asserts` の Step の実体の達成が期待と違った。
    Assert {
        /// 外れた確かめ。
        assert: StepAssert,
        /// その実体が教材にあるか。無ければ `expect` に依らず不合格にする。
        known: bool,
    },
    /// 判定結果は期待どおりだったが、返った文面が `expect_*` と違った。文面の値は持たない。
    Text {
        /// 外れた欄（`expect_rejection` など）。
        key: &'static str,
        /// 期待の固定語（`text_id` など）。
        word: &'static str,
        /// 返った文面の ID。文面が返らなかった（充填できない場合を含む）なら `None`。
        returned: Option<String>,
    },
    /// 案内レベルの確認が外れた。本文のパスとヒントの ID は持たない。
    Guidance {
        /// 外れた欄。
        miss: GuidanceMiss,
        /// 確かめた Step の実体 ID。
        step: String,
        /// 確かめたときの水準。
        level: GuidanceLevel,
    },
}

/// 案内レベルの確認で外れた欄。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuidanceMiss {
    /// `expect_level`。期待の水準を持つ。
    Level(GuidanceLevel),
    /// `step`。その実体が教材に無い。
    Step,
    /// `body`。
    Body,
    /// `hints`。最初に違った位置（1 始まり）を持つ。
    Hints(usize),
}

/// 案内レベルの確認 1 件の結果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuidanceResult {
    /// 合否。入力は流さないので、件数と R-22・R-21 の数は 0。
    pub case: CaseResult,
    /// 確かめた Step の実体 ID。
    pub step: String,
    /// 確かめたときの水準。開始できなかった件は既定値。
    pub level: GuidanceLevel,
}

/// R-22（受付と達成の分離）・R-21（返した文面の「次の行動」）の数（TASK-405 1/2、AUTHOR-5）。
///
/// 数えるのは差し込みの後の値である。`unconfirmed`・`empty_next` は 0 であるべき数で、0 でなければ試験の診断になる。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tally {
    /// 確認の操作で達成になった件数。
    pub confirmed: usize,
    /// 確認を省くと明示した Step（`confirm: none`）の達成の件数。
    pub explicit_skip: usize,
    /// 確認なしで達成になった件数（0 であるべき）。
    pub unconfirmed: usize,
    /// 返した文面（拒否・問い返し・自然文の受付の注記）の件数。次の行動が空の件数を含む。
    pub texts: usize,
    /// そのうち「次の行動」が空の件数（0 であるべき）。
    pub empty_next: usize,
}

impl Tally {
    fn add(&mut self, o: Tally) {
        self.confirmed += o.confirmed;
        self.explicit_skip += o.explicit_skip;
        self.unconfirmed += o.unconfirmed;
        self.texts += o.texts;
        self.empty_next += o.empty_next;
    }
}

/// 1 件（模範解答・誤入力・文面の確認のどれか）の結果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaseResult {
    /// ID。
    pub id: String,
    /// 流した入力の件数。
    pub inputs: usize,
    /// 不合格の理由。合格なら `None`。
    pub failure: Option<Failure>,
    /// 誤入力・文面の確認の本番の入力の観測値（模範解答は `None`）。
    pub observed: Option<Observed>,
    /// 流した操作の R-22・R-21 の数。途中で外れた件も、外れるまでの分を持つ。
    pub tally: Tally,
}

impl CaseResult {
    /// 合格か。
    pub fn passed(&self) -> bool {
        self.failure.is_none()
    }
}

/// 全件の報告。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    /// 模範解答の結果。
    pub playthroughs: Vec<CaseResult>,
    /// 誤入力の結果。
    pub error_inputs: Vec<CaseResult>,
    /// 文面の確認の結果。
    pub text_checks: Vec<CaseResult>,
    /// 案内レベルの確認の結果。
    pub guidance_checks: Vec<GuidanceResult>,
    /// 判定していない定義。あれば不合格に倒す。
    pub unsupported: Vec<Unsupported>,
    /// 教材テストのファイル（パック根からの相対パス）。試験の診断の `file` 欄に使う。
    pub tests_file: String,
    /// 入力の分けの診断（`E-PLAY-INPUT-CLASS`。接頭辞が `/` 以外のときだけ）。流した結果とは別に持ち、
    /// 1 件でもあれば不合格に倒す（食い違いを通ったと見せない）。
    pub input_class: Vec<Diagnostic>,
    /// 入った Step の実体の分母（`use` の節点を除く `ir.nodes` の `uid`。`ir.nodes` の順。AUTHOR-6）。
    pub steps: Vec<String>,
    /// 全件の流しで入った実体の `uid`（合否に関わらず、外れるまでの分を含む）。
    pub entered: BTreeSet<String>,
}

impl CaseResult {
    /// FAIL の行の材料（期待の語・実際の語・位置の注記）。合格なら `None`。
    ///
    /// 語は固定語彙だけで、教材データの値は含めない。実体 ID は `asserts` と案内レベルの確認の注記にだけ、`printable_uid` を通るときに写す。
    pub fn fail_parts(&self) -> Option<(String, String, Option<String>)> {
        match self.failure.as_ref()? {
            Failure::Mismatch {
                segment,
                step,
                expected,
                observed,
            } => {
                let note = match (*segment, *step) {
                    (0, 0) => None,
                    (0, n) => Some(format!("事前の入力 {n}")),
                    (s, 0) => Some(format!("区間 {s} の開始")),
                    (s, n) => Some(format!("区間 {s} の入力 {n}")),
                };
                Some((expected.clone(), observed.word(), note))
            }
            Failure::World {
                segment,
                step,
                kind,
                nth,
            } => {
                let (e, o, key) = match kind {
                    WorldCheckKind::Has => ("world_has", "world_lacks", "has"),
                    WorldCheckKind::Lacks => ("world_lacks", "world_has", "lacks"),
                    WorldCheckKind::Attr => ("world_attr", "world_attr_differs", "attrs"),
                };
                let at = match *segment {
                    0 => format!("事前の入力 {step}"),
                    s => format!("区間 {s} の入力 {step}"),
                };
                Some((
                    e.to_string(),
                    o.to_string(),
                    Some(format!("{at}・{key} の {nth} 件目")),
                ))
            }
            Failure::EndNotReached { complete } => {
                let (e, o) = if *complete {
                    ("complete", "incomplete")
                } else {
                    ("end_step", "other_step")
                };
                Some((
                    e.to_string(),
                    o.to_string(),
                    Some("終わりの条件".to_string()),
                ))
            }
            Failure::Assert { assert, known } => {
                let word = |achieved| if achieved { "achieved" } else { "not_achieved" };
                let observed = if *known {
                    word(!assert.achieved)
                } else {
                    "unknown_step"
                };
                let mut note = format!("asserts の {} 件目", assert.nth);
                if source::printable_uid(&assert.uid) {
                    note.push('・');
                    note.push_str(&assert.uid);
                }
                Some((
                    word(assert.achieved).to_string(),
                    observed.to_string(),
                    Some(note),
                ))
            }
            Failure::Text {
                key,
                word,
                returned,
            } => {
                let observed = match returned {
                    Some(_) => format!("{word}_differs"),
                    None => "no_text".to_string(),
                };
                let mut note = key.to_string();
                if let Some(id) = returned.as_deref().filter(|id| source::safe_ident(id)) {
                    note.push('・');
                    note.push_str(id);
                }
                Some((word.to_string(), observed, Some(note)))
            }
            Failure::Guidance { miss, step, level } => {
                let (expected, observed, key) = match miss {
                    GuidanceMiss::Level(want) => {
                        (want.as_str(), level.as_str(), "expect_level".to_string())
                    }
                    GuidanceMiss::Step => ("step", "unknown_step", "step".to_string()),
                    GuidanceMiss::Body => ("body", "body_differs", "body".to_string()),
                    GuidanceMiss::Hints(nth) => {
                        ("hints", "hints_differs", format!("hints の {nth} 件目"))
                    }
                };
                let note = format!("{key}・{}", guidance_at(*level, step));
                Some((expected.to_string(), observed.to_string(), Some(note)))
            }
        }
    }
}

impl Report {
    /// 全件を、診断の項目の種類と組で、流した順に返す。
    fn cases(&self) -> impl Iterator<Item = (&'static str, &CaseResult)> {
        [
            ("playthrough", &self.playthroughs),
            ("error_input", &self.error_inputs),
            ("text_check", &self.text_checks),
        ]
        .into_iter()
        .flat_map(|(kind, list)| list.iter().map(move |c| (kind, c)))
        .chain(
            self.guidance_checks
                .iter()
                .map(|g| ("guidance_check", &g.case)),
        )
    }

    /// 入った実体の数 N・分母 M・入らなかった実体（1 始まりの位置と `uid`。`steps` の順）。情報であり、合否に影響しない。
    pub fn entered_steps(&self) -> (usize, usize, Vec<(usize, &str)>) {
        let missed: Vec<(usize, &str)> = self
            .steps
            .iter()
            .enumerate()
            .filter(|(_, u)| !self.entered.contains(*u))
            .map(|(i, u)| (i + 1, u.as_str()))
            .collect();
        (self.steps.len() - missed.len(), self.steps.len(), missed)
    }

    /// 合格した模範解答の数。
    pub fn passed_playthroughs(&self) -> usize {
        self.playthroughs.iter().filter(|c| c.passed()).count()
    }

    /// 期待どおりだった誤入力の数。
    pub fn passed_error_inputs(&self) -> usize {
        self.error_inputs.iter().filter(|c| c.passed()).count()
    }

    /// 期待どおりだった文面の確認の数。
    pub fn passed_text_checks(&self) -> usize {
        self.text_checks.iter().filter(|c| c.passed()).count()
    }

    /// 期待どおりだった案内レベルの確認の数。
    pub fn passed_guidance_checks(&self) -> usize {
        self.guidance_checks
            .iter()
            .filter(|g| g.case.passed())
            .count()
    }

    /// 全件の R-22・R-21 の数の和。
    pub fn tally(&self) -> Tally {
        let mut t = Tally::default();
        for (_, c) in self.cases() {
            t.add(c.tally);
        }
        t
    }

    /// 試験の診断を、入力の分け（流す前に静的に決まる）、模範解答、誤入力、文面の確認、案内レベルの確認、R-22、R-21 の記載の順で返す（TASK-404 3/3・TASK-406 2/2・TASK-405 1/2）。
    ///
    /// メッセージは英語の固定文と固定語彙だけで、教材データの値は写さない。
    pub fn diagnostics(&self) -> Vec<Diagnostic> {
        let file = if self.tests_file.trim().is_empty() {
            "."
        } else {
            self.tests_file.as_str()
        };
        let failed = self.cases().filter_map(|(kind, c)| {
            let (expected, observed, _) = c.fail_parts()?;
            let (code, what) = match kind {
                "playthrough" => (
                    DiagCode::PlayIncomplete,
                    "playthrough did not complete as scripted",
                ),
                "error_input" => (
                    DiagCode::PlayCategoryMismatch,
                    "error input result differs from expected",
                ),
                "text_check" => (
                    DiagCode::PlayCategoryMismatch,
                    "text check result differs from expected",
                ),
                _ => (
                    DiagCode::PlayCategoryMismatch,
                    "guidance check result differs from expected",
                ),
            };
            Diagnostic::new(
                file,
                format!("{kind}:{}", c.id),
                code,
                format!("{what}: expected {expected}, got {observed}"),
            )
            .ok()
        });
        let r22 = self
            .cases()
            .filter(|(_, c)| c.tally.unconfirmed > 0)
            .filter_map(|(k, c)| {
                Diagnostic::new(
                    file,
                    format!("{k}:{}", c.id),
                    DiagCode::NoConfirm,
                    "step was achieved without a confirm operation (R-22)",
                )
                .ok()
            });
        let r21 = self
            .cases()
            .filter(|(_, c)| c.tally.empty_next > 0)
            .filter_map(|(k, c)| {
                Diagnostic::new(
                    file,
                    format!("{k}:{}", c.id),
                    DiagCode::EmptyNextAction,
                    "next action was empty after filling (R-21)",
                )
                .ok()
            });
        self.input_class
            .iter()
            .cloned()
            .chain(failed)
            .chain(r22)
            .chain(r21)
            .collect::<Vec<_>>()
    }

    /// 全件が合格で、判定していない定義と入力の分けの診断が無く、1 件以上流したとき真。
    pub fn all_passed(&self) -> bool {
        !self.playthroughs.is_empty()
            && self.unsupported.is_empty()
            && self.input_class.is_empty()
            && self.cases().all(|(_, c)| c.passed())
            && self.tally().unconfirmed == 0
            && self.tally().empty_next == 0
    }

    /// 流した入力の総数。
    pub fn total_inputs(&self) -> usize {
        self.cases().map(|(_, c)| c.inputs).sum()
    }
}

/// `run_pack` の結果。関門で止まったかどうかが型で見える。
#[derive(Debug)]
pub enum TestOutcome {
    /// 読み込めなかった。
    Unreadable(Vec<Diagnostic>),
    /// 関門の診断があり、試験を流していない。
    NotRun {
        /// 関門の診断。
        diags: Vec<Diagnostic>,
        /// 最終行の要約。
        summary: PackSummary,
    },
    /// 試験を流した。
    Ran(Report),
}

/// 関門を通してから教材テストを流す。ディレクトリを読むのはここだけ。
pub fn run_pack(dir: &Path) -> TestOutcome {
    match source::load(dir) {
        Err(d) => TestOutcome::Unreadable(d),
        Ok(pack) => run_loaded(&pack),
    }
}

/// 案内レベルの確認の行に写す、水準と Step の実体。写せない実体 ID は省く。
pub(crate) fn guidance_at(level: GuidanceLevel, step: &str) -> String {
    if source::printable_uid(step) {
        format!("案内レベル {level}、{step}")
    } else {
        format!("案内レベル {level}")
    }
}

/// 読み込み済みのパックに関門を当て、通れば流す。
pub fn run_loaded(pack: &LoadedPack) -> TestOutcome {
    let summary = PackSummary::of(pack);
    let mut diags = validate::validate(pack);
    let script = match play_script::read(pack) {
        Ok(s) => Some(s),
        Err(d) => {
            diags.extend(d);
            None
        }
    };
    let (Some(script), true) = (script, diags.is_empty()) else {
        return TestOutcome::NotRun { diags, summary };
    };
    match compile(pack) {
        Ok(ir) => {
            let mut report = run(&ir, &script);
            report.tests_file = pack.tests_file.clone().unwrap_or_default();
            report.input_class = crate::profile::check_play_inputs(pack);
            TestOutcome::Ran(report)
        }
        Err(d) => TestOutcome::NotRun { diags: d, summary },
    }
}

/// 教材テスト全件を流す。
pub fn run(ir: &Ir, script: &Script) -> Report {
    // 画面の適用し直し（`history_replay::replay`）と同じ読み方。読めなければ None で、入力は送らない。
    let prefix = read_profile(ir.pack.profile.as_ref())
        .ok()
        .map(|p| p.command_prefix);
    let prefix = prefix.as_deref();
    let mut entered = BTreeSet::new();
    let playthroughs = script
        .playthroughs
        .iter()
        .map(|p| run_playthrough(ir, prefix, p, &mut entered))
        .collect();
    let error_inputs = script
        .error_inputs
        .iter()
        .map(|e| run_error_input(ir, prefix, e, &mut entered))
        .collect();
    let text_checks = script
        .text_checks
        .iter()
        .map(|e| run_error_input(ir, prefix, e, &mut entered))
        .collect();
    Report {
        playthroughs,
        error_inputs,
        text_checks,
        guidance_checks: script
            .guidance_checks
            .iter()
            .map(|g| run_guidance_check(ir, g))
            .collect(),
        unsupported: script.unsupported.clone(),
        tests_file: String::new(),
        input_class: Vec::new(),
        steps: ir
            .nodes
            .iter()
            .filter(|n| n.step.use_module.is_none())
            .map(|n| n.uid.clone())
            .collect(),
        entered,
    }
}

/// 開始点 `start` に画面と同じ入口で入る。入れなかったときは観察の種類（無い・条件不成立・成立しない）を返す。
fn open(ir: &Ir, start: &str, entered: &mut BTreeSet<String>) -> Result<Session, Observed> {
    let s = ir
        .starts
        .iter()
        .find(|s| s.id == start)
        .ok_or(Observed::UnknownStart)?;
    ir.nodes
        .iter()
        .find(|n| n.uid == s.node)
        .ok_or(Observed::UnknownStart)?;
    // 画面と同じ入口（`Control::Begin` と同じ規則。#2164）。入った Step は返った `Entered` から数える。
    let (session, events) = Session::begun_at(ir.clone(), start).map_err(|e| match e {
        BeginAtRefusal::Refused(RefuseReason::UnknownStart) => Observed::UnknownStart,
        BeginAtRefusal::Refused(RefuseReason::StartUnmet) => Observed::StartUnmet,
        BeginAtRefusal::Refused(_) | BeginAtRefusal::Blocked => Observed::StartBlocked,
    })?;
    note_entered(&events, entered);
    Ok(session)
}

/// 入力欄に打つ文字列を画面と同じ関数で分けて `Op` にする。接頭辞が無い（読めない）ときは送らない。
fn typed(prefix: Option<&str>, raw: &str) -> Option<Op> {
    prefix.map(|p| Op::Input(submit_input(p, raw.to_string())))
}

fn to_op(session: &Session, prefix: Option<&str>, op: &PlayOp) -> Option<Op> {
    if let PlayOp::Command(s) | PlayOp::Text(s) = op {
        return typed(prefix, s);
    }
    Some(match op {
        PlayOp::Command(_) | PlayOp::Text(_) => return None,
        PlayOp::Choice(s) => Op::Input(Input::Choice(s.clone())),
        PlayOp::Ui { view, path } => Op::Input(Input::Ui {
            view: view.clone(),
            path: path.clone(),
        }),
        PlayOp::Approval { decision, target } => Op::Input(Input::Approval {
            decision: match decision {
                ApprovalWord::Approve => Decision::Approve,
                ApprovalWord::Reject => Decision::Reject,
                ApprovalWord::Revise => Decision::Revise,
            },
            target: target.clone(),
        }),
        PlayOp::Cancel => Op::Input(Input::Cancel),
        // 画面の保存のボタンと同じ操作。受付は core の保存の後の結線（`env_action`）が決める。
        PlayOp::Save => Op::Control(Control::Save),
        PlayOp::Tick => {
            let run = &session.state().run;
            // web の tick_schedule::next_tick と同じ式。処理中でなければ index・started 0 で送り、core が無視する。
            Op::Tick(TickAddr {
                generation: run.generation,
                step: run
                    .current
                    .clone()
                    .unwrap_or_else(|| StepUid(String::new())),
                index: run.busy.as_ref().map_or(0, |b| b.done),
                started: run.busy.as_ref().map_or(0, |b| b.started),
            })
        }
    })
}

fn observe(events: &[Event]) -> Observed {
    if events
        .iter()
        .any(|e| matches!(e, Event::TransitionLimitReached { .. }))
    {
        return Observed::TransitionLimit;
    }
    // 章の終わりの自動保存の見送り（保存の上限。core が末尾に足す）は、操作そのものの結果を隠さない。
    // 手動の保存の拒否は他のイベントを伴わないため、下の後回しの判定で拒否として見る。
    let save_limit = |e: &Event| {
        matches!(
            e,
            Event::Refused {
                op: ControlKind::Save,
                reason: RefuseReason::CheckpointLimit,
                ..
            }
        )
    };
    if events
        .iter()
        .any(|e| matches!(e, Event::Refused { .. }) && !save_limit(e))
    {
        return Observed::Refused;
    }
    if let Some(j) = events.iter().find_map(|e| match e {
        Event::Judged { judgment, .. } => Some(judgment),
        _ => None,
    }) {
        return match j {
            Judgment::Accepted(note) => Observed::Accepted {
                free_text: note.is_some(),
            },
            Judgment::Rejected(r) => Observed::Rejected(r.category),
            Judgment::Clarified(_) => Observed::Clarified,
            Judgment::Confirmed => Observed::Achieved,
            Judgment::Progressed => Observed::Progress,
            Judgment::Ignored => Observed::Ignored,
        };
    }
    // 進行は Judged を出さない。最後の進行は受付、途中は進行として見る。
    if events.iter().any(|e| matches!(e, Event::Ignored { .. })) {
        return Observed::Ignored;
    }
    if events.iter().any(|e| matches!(e, Event::Accepted { .. })) {
        return Observed::Accepted { free_text: false };
    }
    if events.iter().any(|e| matches!(e, Event::Progress { .. })) {
        return Observed::Progress;
    }
    if events.iter().any(save_limit) {
        return Observed::Refused;
    }
    // 警告は判定・受付・進行と同時に出ることがある。それらが無いときだけ警告として見る。
    if events.iter().any(|e| matches!(e, Event::Warning { .. })) {
        return Observed::Warning;
    }
    Observed::NoJudgment
}

/// 達成のイベントを R-22 の 3 区分に分ける（確認の操作・省くと明示した Step・確認なし）。
///
/// 返す順は (confirmed, explicit_skip, unconfirmed)。Step の節点が見つからない・`confirm.kind` が読めない達成は
/// 確認なしに数える（fail-closed）。core の `Achieved.explicit_skip` は常に偽で使えないため、`confirm` の宣言から決める。
fn tally_achievements(ir: &Ir, events: &[Event]) -> (usize, usize, usize) {
    let (mut c, mut e, mut u) = (0, 0, 0);
    for ev in events {
        let Event::Achieved { at, .. } = ev else {
            continue;
        };
        let confirmed = events.iter().any(|j| {
            matches!(j, Event::Judged { judgment: Judgment::Confirmed, at: a } if a.step == at.step)
        });
        if confirmed {
            c += 1;
            continue;
        }
        let skip = ir
            .nodes
            .iter()
            .find(|n| n.uid == at.step.0)
            .and_then(|n| n.step.confirm.as_ref())
            .and_then(|d| d.get("kind"))
            .and_then(|k| k.as_str())
            .and_then(ConfirmKind::from_str_opt)
            .is_some_and(|k| achievement(Some(k)) == Achievement::OnAccept);
        if skip {
            e += 1;
        } else {
            u += 1;
        }
    }
    (c, e, u)
}

/// 返した文面の件数（拒否・問い返し・自然文の受付の注記）。次の行動は差し込み済みで型が空でないことを保つ。
fn count_texts(events: &[Event]) -> usize {
    events
        .iter()
        .filter(|e| {
            matches!(
                e,
                Event::Judged {
                    judgment: Judgment::Rejected(_)
                        | Judgment::Clarified(_)
                        | Judgment::Accepted(Some(_)),
                    ..
                }
            )
        })
        .count()
}

/// イベント列の `Entered` の `uid` を入った集合へ足す（`ModuleEntered`・`Skipped` は数えない）。
fn note_entered(events: &[Event], entered: &mut BTreeSet<String>) {
    for e in events {
        if let Event::Entered { at } = e {
            entered.insert(at.step.0.clone());
        }
    }
}

fn step_once(
    ir: &Ir,
    session: &mut Session,
    prefix: Option<&str>,
    op: &PlayOp,
    tally: &mut Tally,
    entered: &mut BTreeSet<String>,
) -> (Observed, bool) {
    let Some(op) = to_op(session, prefix, op) else {
        return (Observed::NoJudgment, false);
    };
    // 次の行動が空になる入力は core が `Judged` を置かず `Warning` に倒す。事前に同じ判定で検出する。
    let empty_next = match &op {
        Op::Input(input) => matches!(
            judge_input(ir, &session.state().run, input, &NoConditions),
            Err(JudgeError::EmptyNextAction)
        ),
        _ => false,
    };
    let events = session.apply(op);
    note_entered(events, entered);
    let (c, e, u) = tally_achievements(ir, events);
    tally.confirmed += c;
    tally.explicit_skip += e;
    tally.unconfirmed += u;
    tally.texts += count_texts(events);
    if empty_next && !events.iter().any(|e| matches!(e, Event::Judged { .. })) {
        tally.texts += 1;
        tally.empty_next += 1;
    }
    (observe(events), chapter_end_in(ir, events))
}

#[allow(
    clippy::too_many_arguments,
    reason = "流しの状態（集計・入った集合・件数）を呼び出し元と共有するため。束ねる型は 2 呼び出しだけで増やさない"
)]
/// 入力列を流し、最初に外れた位置を返す。`segment` は 1 始まり（0 は誤入力の `pre`）。
fn run_steps(
    ir: &Ir,
    tally: &mut Tally,
    entered: &mut BTreeSet<String>,
    session: &mut Session,
    prefix: Option<&str>,
    steps: &[ScriptStep],
    segment: usize,
    count: &mut usize,
) -> Result<bool, Failure> {
    let mut ended = false;
    for (n, s) in steps.iter().enumerate() {
        *count += 1;
        let (observed, end) = step_once(ir, session, prefix, &s.op, tally, entered);
        ended = end;
        if !observed.matches_expect(&s.expect) {
            return Err(Failure::Mismatch {
                segment,
                step: n + 1,
                expected: match s.expect {
                    Expect::Achieved => "achieved".to_string(),
                    Expect::Progress => "progress".to_string(),
                    Expect::Result(r) => expect_word(&r),
                },
                observed,
            });
        }
        // 世界状態の経路は根を持たないので、`world_has`・`world_attr` の評価は根に依らない。
        let run = &session.state().run;
        let root = Root(String::new());
        if let Some(c) = s
            .world
            .iter()
            .find(|c| eval_condition(&c.cond, run, &root, None, &ir.instances) != Some(true))
        {
            return Err(Failure::World {
                segment,
                step: n + 1,
                kind: c.kind,
                nth: c.nth,
            });
        }
    }
    Ok(ended)
}

fn expect_word(r: &ResultExpect) -> String {
    match r {
        ResultExpect::Accepted { free_text: false } => "accepted".to_string(),
        ResultExpect::Accepted { free_text: true } => "accepted:free_text_unjudged".to_string(),
        ResultExpect::Rejected(c) => format!("rejected:{}", c.as_str()),
        ResultExpect::Clarified => "clarified".to_string(),
    }
}

/// 終わりの条件を満たすか。`complete` は `run.completed` を見る。ただし core は章の完了（`completed` の更新）を
/// まだ結線していない（後続のタスク）ため、それまでの間は、全入力が期待どおりに通ったうえで最後の入力が
/// 確認の操作による達成（`achieved`）であること、または最後の入力のイベント列に core の `chapter_end_in` が
/// 章の終わりを見つけたこと（`ended`。`confirm: none` の受付・`wait` の最後の進行で章末を達成した場合。期待の語は
/// `accepted`）でも満たすとする。章末の Step に無条件の `next` があると現在の Step は先へ移っているため、
/// 現在の Step ではなくイベントで見る。遷移の上限で前の状態へ戻した操作は、`observe` が先に `Mismatch` で
/// 落とすため（期待の語に上限の停止は無い）、ここで除外しなくてよい。完了の結線後は後半を外す。
fn end_reached(session: &Session, p: &Playthrough, ended: bool) -> bool {
    let run = &session.state().run;
    match &p.end {
        End::Complete => {
            run.completed
                || ended
                || p.segments
                    .last()
                    .and_then(|s| s.steps.last())
                    .is_some_and(|s| s.expect == Expect::Achieved)
        }
        End::AtStep(id) => run.current.as_ref().is_some_and(|c| &c.0 == id),
    }
}

/// 終わりの後の状態で `asserts` を記載の順に確かめ、最初に外れた 1 件を返す。
fn failed_assert(ir: &Ir, session: &Session, asserts: &[StepAssert]) -> Option<Failure> {
    asserts.iter().find_map(|a| {
        let known = ir.nodes.iter().any(|n| n.uid == a.uid);
        let achieved = session.step_status(&StepUid(a.uid.clone())) == StepStatus::Achieved;
        (!known || achieved != a.achieved).then(|| Failure::Assert {
            assert: a.clone(),
            known,
        })
    })
}

fn run_playthrough(
    ir: &Ir,
    prefix: Option<&str>,
    p: &Playthrough,
    entered: &mut BTreeSet<String>,
) -> CaseResult {
    let mut inputs = 0;
    let mut tally = Tally::default();
    let mut session: Option<Session> = None;
    let mut ended = false;
    let result = |inputs, failure, tally| CaseResult {
        id: p.id.clone(),
        inputs,
        failure,
        observed: None,
        tally,
    };
    for (n, seg) in p.segments.iter().enumerate() {
        let begin_failed = |observed| Failure::Mismatch {
            segment: n + 1,
            step: 0,
            expected: "begin".to_string(),
            observed,
        };
        let current = match session.as_mut() {
            Some(s) => {
                // 2 つ目以降の開始点は、状態を引き継いだまま重ねる。
                let events = s.apply(Op::Control(Control::Begin(seg.start.clone())));
                note_entered(events, entered);
                let refused = events.iter().find_map(|e| match e {
                    Event::Refused { reason, .. } => Some(*reason),
                    _ => None,
                });
                if let Some(reason) = refused {
                    let observed = match reason {
                        RefuseReason::StartUnmet => Observed::StartUnmet,
                        _ => Observed::UnknownStart,
                    };
                    return result(inputs, Some(begin_failed(observed)), tally);
                }
                s
            }
            None => match open(ir, &seg.start, entered) {
                Ok(s) => session.insert(s),
                Err(observed) => {
                    return result(inputs, Some(begin_failed(observed)), tally);
                }
            },
        };
        match run_steps(
            ir,
            &mut tally,
            entered,
            current,
            prefix,
            &seg.steps,
            n + 1,
            &mut inputs,
        ) {
            Ok(e) => ended = e,
            Err(f) => return result(inputs, Some(f), tally),
        }
    }
    let failure = match session.as_ref().filter(|s| end_reached(s, p, ended)) {
        Some(s) => failed_assert(ir, s, &p.asserts),
        None => Some(Failure::EndNotReached {
            complete: matches!(p.end, End::Complete),
        }),
    };
    result(inputs, failure, tally)
}

fn run_error_input(
    ir: &Ir,
    prefix: Option<&str>,
    e: &ErrorInput,
    entered: &mut BTreeSet<String>,
) -> CaseResult {
    let fail = |inputs, failure, observed, tally| CaseResult {
        id: e.id.clone(),
        inputs,
        failure: Some(failure),
        observed,
        tally,
    };
    let mut session = match open(ir, &e.start, entered) {
        Ok(s) => s,
        Err(observed) => {
            return fail(
                0,
                Failure::Mismatch {
                    segment: 0,
                    step: 0,
                    expected: expect_word(&e.expect),
                    observed,
                },
                Some(observed),
                Tally::default(),
            );
        }
    };
    let mut inputs = 0;
    let mut tally = Tally::default();
    if let Err(f) = run_steps(
        ir,
        &mut tally,
        entered,
        &mut session,
        prefix,
        &e.pre,
        0,
        &mut inputs,
    ) {
        return fail(inputs, f, None, tally);
    }
    inputs += 1;
    let before = session.state().run.clone();
    let from = session.log().len();
    let (observed, _) = step_once(ir, &mut session, prefix, &e.input, &mut tally, entered);
    let failure = if observed.matches_result(&e.expect) {
        let returned = returned_text(ir, &before, &session.log()[from.min(session.log().len())..]);
        failed_text(&e.text, returned.as_ref())
    } else {
        Some(Failure::Mismatch {
            segment: 0,
            step: 0,
            expected: expect_word(&e.expect),
            observed,
        })
    };
    CaseResult {
        id: e.id.clone(),
        inputs,
        failure,
        observed: Some(observed),
        tally,
    }
}

/// 案内レベルの確認 1 件。水準・Step の実体・本文・ヒントの順に比べ、最初に外れた 1 件を持つ。
///
/// 入力を流さないので、開始点への入場は入った Step の実体（[`Report::entered`]）に数えない。
fn run_guidance_check(ir: &Ir, g: &GuidanceCheck) -> GuidanceResult {
    let result = |failure, level| GuidanceResult {
        case: CaseResult {
            id: g.id.clone(),
            inputs: 0,
            failure,
            observed: None,
            tally: Tally::default(),
        },
        step: g.step.clone(),
        level,
    };
    let mut session = match open(ir, &g.start, &mut BTreeSet::new()) {
        Ok(s) => s,
        Err(observed) => {
            let failure = Failure::Mismatch {
                segment: 0,
                step: 0,
                expected: "begin".to_string(),
                observed,
            };
            return result(Some(failure), GuidanceLevel::default());
        }
    };
    if let Some(level) = g.set_level {
        session.apply(Op::Control(Control::SetGuidance(level)));
    }
    let level = session.state().run.guidance_level;
    let failure = guidance_miss(ir, g, level).map(|miss| Failure::Guidance {
        miss,
        step: g.step.clone(),
        level,
    });
    result(failure, level)
}

/// 水準 `level` での表示を期待と比べる。本文とヒントは、画面と同じ選び方の関数で引く。
fn guidance_miss(ir: &Ir, g: &GuidanceCheck, level: GuidanceLevel) -> Option<GuidanceMiss> {
    if let Some(want) = g.expect_level.filter(|want| *want != level) {
        return Some(GuidanceMiss::Level(want));
    }
    let Some(node) = ir.nodes.iter().find(|n| n.uid == g.step) else {
        return Some(GuidanceMiss::Step);
    };
    if let Some(want) = &g.body {
        if want != body_for(&node.step, level).unwrap_or(NO_BODY) {
            return Some(GuidanceMiss::Body);
        }
    }
    let want = g.hints.as_ref()?;
    let got = visible_hints(ir, &node.step, level);
    let same = want.iter().zip(&got).take_while(|(w, g)| w == *g).count();
    (same < want.len().max(got.len())).then_some(GuidanceMiss::Hints(same + 1))
}

/// 1 操作のイベントが返した、差し込みの後の文面。`before` は判定の直前の状態。
fn returned_text(ir: &Ir, before: &RunState, events: &[Event]) -> Option<FilledText> {
    events.windows(2).find_map(|w| match w {
        [Event::InputReceived { input, .. }, Event::Judged { judgment, .. }] => {
            filled_text(ir, before, input, judgment).ok().flatten()
        }
        _ => None,
    })
}

/// 文面の期待を ID・文面・次の行動の順に比べ、最初に外れた 1 件を返す。
fn failed_text(want: &TextExpect, got: Option<&FilledText>) -> Option<Failure> {
    [
        (
            "expect_rejection",
            "text_id",
            &want.id,
            got.map(|t| t.text.as_str()),
        ),
        (
            "expect_message",
            "message",
            &want.message,
            got.map(|t| t.message.as_str()),
        ),
        (
            "expect_next_action",
            "next_action",
            &want.next_action,
            got.map(|t| t.next_action.as_str()),
        ),
    ]
    .into_iter()
    .find(|(_, _, want, got)| want.is_some() && want.as_deref() != *got)
    .map(|(key, word, _, _)| Failure::Text {
        key,
        word,
        returned: got.map(|t| t.text.clone()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cmd_and_text_are_split_by_submit_input() {
        for p in ["/", "$", "::", ""] {
            for raw in [
                "/ls",
                "ls",
                "  $ls ",
                "\u{3000}$ls",
                "一行目\n二行目",
                "::x",
                ":x",
            ] {
                let want = Some(Op::Input(submit_input(p, raw.to_string())));
                assert_eq!(typed(Some(p), raw), want);
                assert_eq!(typed(None, raw), None);
            }
        }
    }

    #[test]
    fn observed_words_match_expect_notation() {
        assert_eq!(Observed::Accepted { free_text: false }.word(), "accepted");
        assert_eq!(
            Observed::Accepted { free_text: true }.word(),
            "accepted:free_text_unjudged"
        );
        assert_eq!(
            Observed::Rejected(RejectCategory::Busy).word(),
            "rejected:busy"
        );
        assert!(Observed::Achieved.matches_expect(&Expect::Achieved));
        assert!(!Observed::Progress.matches_expect(&Expect::Achieved));
        assert!(!Observed::Ignored.matches_expect(&Expect::Result(ResultExpect::Clarified)));
    }

    fn stamp() -> fandhe_workshop_core::addr::Stamp {
        fandhe_workshop_core::addr::Stamp {
            generation: fandhe_workshop_core::addr::Generation::INITIAL,
            step: StepUid(String::new()),
        }
    }

    fn warning() -> Event {
        Event::Warning {
            at: stamp(),
            message: "w".into(),
        }
    }

    #[test]
    fn warning_does_not_hide_accepted() {
        let events = [warning(), Event::Accepted { at: stamp() }];
        assert_eq!(observe(&events), Observed::Accepted { free_text: false });
    }

    fn save_limit() -> Event {
        Event::Refused {
            at: stamp(),
            op: ControlKind::Save,
            reason: RefuseReason::CheckpointLimit,
            rejection: None,
        }
    }

    #[test]
    fn auto_save_skip_does_not_hide_accepted_or_confirmed() {
        // 章の終わりの自動保存が上限で見送られると、core はイベント列の末尾に `Refused` を足す。
        let tick = [Event::Accepted { at: stamp() }, save_limit()];
        assert_eq!(observe(&tick), Observed::Accepted { free_text: false });
        let confirm = [
            Event::Judged {
                at: stamp(),
                judgment: Judgment::Confirmed,
            },
            save_limit(),
        ];
        assert_eq!(observe(&confirm), Observed::Achieved);
    }

    #[test]
    fn manual_save_refused_at_limit_is_refused() {
        assert_eq!(observe(&[save_limit()]), Observed::Refused);
    }

    #[test]
    fn warning_alone_is_observed_as_warning() {
        assert_eq!(observe(&[warning()]), Observed::Warning);
    }

    #[test]
    fn empty_report_is_not_a_pass() {
        assert!(!Report::default().all_passed());
        let mut r = Report::default();
        r.playthroughs.push(CaseResult {
            id: "p".into(),
            inputs: 1,
            failure: None,
            observed: None,
            tally: Tally::default(),
        });
        assert!(r.all_passed());
        r.unsupported.push(Unsupported::Asserts);
        assert!(!r.all_passed());
    }

    #[test]
    fn input_class_diagnostic_is_not_a_pass() {
        let mut r = Report::default();
        r.playthroughs.push(CaseResult {
            id: "p".into(),
            inputs: 1,
            failure: None,
            observed: None,
            tally: Tally::default(),
        });
        assert!(r.all_passed());
        r.input_class.push(
            Diagnostic::new("t.yaml", "playthrough:p", DiagCode::PlayInputClass, "m")
                .expect("diag"),
        );
        assert!(!r.all_passed());
        assert_eq!(r.diagnostics().len(), 1);
    }

    fn at(uid: &str) -> fandhe_workshop_core::addr::Stamp {
        fandhe_workshop_core::addr::Stamp {
            generation: fandhe_workshop_core::addr::Generation::INITIAL,
            step: StepUid(uid.into()),
        }
    }

    fn achieved(uid: &str) -> Event {
        Event::Achieved {
            at: at(uid),
            explicit_skip: false,
        }
    }

    #[test]
    fn achievements_are_split_into_three_classes() {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/min-3step-pack-b");
        let bytes = crate::compile::compile_dir(&path).expect("compile");
        let mut ir = fandhe_workshop_core::load_ir(&bytes).expect("load_ir");
        let uid = ir.nodes[0].uid.clone();
        let confirmed = Event::Judged {
            at: at(&uid),
            judgment: Judgment::Confirmed,
        };
        // 確認の操作の判定つき。
        assert_eq!(
            tally_achievements(&ir, &[confirmed, achieved(&uid)]),
            (1, 0, 0)
        );
        // 判定なし: 宣言が none なら省くと明示した Step、それ以外と節点なしは確認なし（fail-closed）。
        ir.nodes[0].step.confirm = Some(serde_json::json!({"kind": "none"}));
        assert_eq!(tally_achievements(&ir, &[achieved(&uid)]), (0, 1, 0));
        ir.nodes[0].step.confirm = Some(serde_json::json!({"kind": "point_at"}));
        assert_eq!(tally_achievements(&ir, &[achieved(&uid)]), (0, 0, 1));
        ir.nodes[0].step.confirm = Some(serde_json::json!({"kind": 1}));
        assert_eq!(tally_achievements(&ir, &[achieved(&uid)]), (0, 0, 1));
        assert_eq!(tally_achievements(&ir, &[achieved("no-such")]), (0, 0, 1));
    }

    #[test]
    fn tally_failures_are_not_a_pass() {
        let case = |tally| CaseResult {
            id: "p".into(),
            inputs: 1,
            failure: None,
            observed: None,
            tally,
        };
        for t in [
            Tally {
                unconfirmed: 1,
                ..Tally::default()
            },
            Tally {
                empty_next: 1,
                ..Tally::default()
            },
        ] {
            let mut r = Report::default();
            r.playthroughs.push(case(t));
            assert!(!r.all_passed());
            assert_eq!(r.diagnostics().len(), 1);
        }
    }
}
