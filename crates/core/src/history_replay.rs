//! 履歴の `ops` を初期状態に順に適用し直して状態を復元する（TASK-316 1/3、SAVE-1）。
//!
//! 履歴の復元の主は、初期状態に入力の列 `ops` を適用し直すことである。包みの写し（`snapshot`）は照合と
//! 表示だけの元で、写しだけを信じて開かない。右のログ（結果のイベント）だけでは、停止・移動・下書きを
//! 一意に戻せないためである。[`verify_envelope_upgrading`] が適用し直した結果を写しと照合し、一致したときだけ
//! 適用し直した状態（写しではない）を返す。食い違いは書き換え・壊れとして [`VerifyError::load_reason`] が
//! `replay_mismatch` に対応づける。「表示だけ」で開く場合の元は [`view_only_source`] が写しを読み取り専用で渡す。
//! 呼び出し元は、版の判定（TASK-174）、読み込み（TASK-310）、入力欄の結線（TASK-275・TASK-347。送信の分類に
//! [`submit_input`] を使う）である。
//! I/O・時刻・乱数を持たない純関数だけを置く。契約の版（`CONTRACT_VERSION`）の対象外。
//!
//! 適用し直しの規則（`ops` の 1 件ごと）。
//!
//! | `ops` の要素 | 適用し直し |
//! |---|---|
//! | `Engine(op)` | [`apply`]（記録側の [`crate::ops_record::apply_recorded`] と同じ遷移） |
//! | `Draft(text)` | [`record_draft`]。`apply` は呼ばず、現在の根の `drafts` だけを更新する |
//! | `Submit(text)` | [`record_submit`] で現在の根の下書きを除いてから、[`submit_input`] で分類した入力を `apply` する |
//! | `Reload` | [`reload`]（世代 +1・`Reloaded`。記録側の [`crate::ops_record::reload_recorded`] と同じ遷移。TASK-320） |
//!
//! 途中を観測したい呼び出し元は [`replay_with`] を使う（同じ規則に前後の hook を足したもの）。
//!
//! 下書きの同期は記録側と同じ関数を通す。作業用の [`OpsRecorder`] を 1 つ持つのは、そのためだけである
//! （規則を二重に定義しない）。
//!
//! 不変条件。
//! 1. 全域で panic しない。決定的で、I/O を持たない
//! 2. `ops` の文字列は、送信の分類（接頭辞で始まるか）以外で解釈しない。`Input` には受け取った値のまま入れる
//!    （試作は trim してから入れていたが、現行の core は受講者の文を原文のまま保つ。SAVE-24）
//! 3. 適用し直せない `ops`（読めない操作プロファイル・記録側が残さない空白だけの送信）は、
//!    黙って飛ばさず型つきのエラーで拒否する（fail-closed）。エラーは位置だけを持ち、利用者由来の文字列を持たない
//! 4. 連続する `Draft` は記録側が畳むため通常は現れない。あっても状態は最後の値と同じになるので拒否しない
//!
//! 境界（含まないもの）。
//! - 版の軸が違う場合の `replay_diverged`（表示だけ）への読み替えと、どの理由が表示だけになるかの線引き（TASK-174）
//! - 読み込みの全段の順序（TASK-310 3/3・TASK-331）。`pack_id`・`versions`・`start`・`format` は見ない
//! - 開始点 `start` からの初期状態の構築（`Control::Begin`。TASK-217・TASK-294）。初期状態は引数で受ける
//! - 件数・長さ・入れ子の上限の検査（`history_size`・`json_depth`・`load_gate`）。呼び出し側が検査済みの `ops` を渡す

use std::fmt;

use fandhe_workshop_contract::history::HistoryOp;
use fandhe_workshop_contract::ir::Ir;
use fandhe_workshop_contract::load_reason::LoadReason;
use fandhe_workshop_contract::profile::{
    classify_input, read_profile, InputClass, ProfileReadError,
};

use crate::event::Event;
use crate::history_envelope::{record_draft, record_submit, SessionEnvelope};
use crate::input::{Input, Op};
use crate::ops_record::{OpsRecorder, SessionOp};
use crate::review_content::{input_label, note_input_label, InputLabels};
use crate::session::{apply, reload, SessionState};

/// 適用し直せなかった理由。位置（`ops` の添字）だけを持ち、利用者由来の文字列は持たない。
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ReplayError {
    /// IR の `pack.profile` を読めない（送信を分類できない）。
    Profile(ProfileReadError),
    /// 空白だけの送信。記録側は残さないため、書き換えか壊れとして拒否する。
    BlankSubmit {
        /// `ops` の添字。
        index: usize,
    },
}

impl fmt::Display for ReplayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReplayError::Profile(_) => f.write_str("pack profile is not readable"),
            ReplayError::BlankSubmit { index } => write!(f, "blank submit at ops[{index}]"),
        }
    }
}

impl std::error::Error for ReplayError {}

/// 送信の本文を、操作プロファイルの接頭辞でコマンドか自然文に分ける。
///
/// 本文は受け取った値のまま入れる（trim しない）。分けの判定だけは [`classify_input`] が前後の空白を除いて行う。
/// 入力欄の結線と適用し直しが同じ分け方を使うための、core の 1 か所の入口である。
pub fn submit_input(prefix: &str, text: String) -> Input {
    match classify_input(prefix, &text) {
        InputClass::Command => Input::Command(text),
        InputClass::Text => Input::Text(text),
    }
}

/// 初期状態に `ops` を順に適用し直した状態を返す。イベントは戻りの状態の `log` に入っている。
///
/// # Errors
///
/// [`ReplayError`]。`pack.profile` を読めないとき、空白だけの送信を含むとき。
pub fn replay(
    ir: &Ir,
    initial: SessionState,
    ops: &[SessionOp],
) -> Result<SessionState, ReplayError> {
    replay_with(ir, initial, ops, |_, _| (), |(), _| ())
}

/// [`replay`] と同じ規則で適用し直し、受付の表示名の控え（[`crate::session::Session::input_label`]）も返す。
///
/// 読み込みの適用し直しの中で控え、表示名のために 2 回目の適用し直しをしない（#2515）。
pub(crate) fn replay_labeled(
    ir: &Ir,
    initial: SessionState,
    ops: &[SessionOp],
) -> Result<(SessionState, InputLabels), ReplayError> {
    let mut labels = InputLabels::new();
    let state = replay_with(
        ir,
        initial,
        ops,
        |state, op| (input_label(ir, &state.run, op), state.log.len()),
        |(label, base), events| note_input_label(&mut labels, base, events, label),
    )?;
    Ok((state, labels))
}

/// [`replay`] と同じ規則で適用し直しながら、`apply` を通す操作の前後に hook を呼ぶ。
///
/// 規則を二重に定義せず、適用し直しの途中を観測したい呼び出し元（[`crate::lo_observe`]）のための口である。
/// `before_apply` は `apply` の直前に操作の前の状態と操作を受け取り、小さな値 `P` を返す。`after_apply` は `apply` の直後に
/// その `P` と、その操作が出したイベントを受け取る。操作の前の状態を丸ごと複製せずに済ませるため、
/// 状態の読み取りは `before_apply` の中で済ませる（全体で `ops` の件数に線形）。
///
/// hook を呼ぶのは `apply` を通す操作（`Engine`・`Submit`）だけである。`Draft` は下書きだけを変え、
/// `Reload` は `Reloaded` だけを出し、どちらも確認の観測を生まないため hook を呼ばない。
///
/// # Errors
///
/// [`replay`] と同じ。
pub fn replay_with<P>(
    ir: &Ir,
    initial: SessionState,
    ops: &[SessionOp],
    before_apply: impl FnMut(&SessionState, &Op) -> P,
    after_apply: impl FnMut(P, &[Event]),
) -> Result<SessionState, ReplayError> {
    replay_core(ir, initial, ops, |_, op| op, before_apply, after_apply)
}

/// 適用し直しの規則の本体。`rewrite` は `Engine` の操作を `apply` の前に操作の前の状態で書き換える口で、
/// [`replay_with`] は書き換えず、[`replay_legacy`] だけが版 1 の進行の宛先を埋めるのに使う。
fn replay_core<P>(
    ir: &Ir,
    initial: SessionState,
    ops: &[SessionOp],
    mut rewrite: impl FnMut(&SessionState, Op) -> Op,
    mut before_apply: impl FnMut(&SessionState, &Op) -> P,
    mut after_apply: impl FnMut(P, &[Event]),
) -> Result<SessionState, ReplayError> {
    let profile = read_profile(ir.pack.profile.as_ref()).map_err(ReplayError::Profile)?;
    let prefix = profile.command_prefix;
    let mut rec = OpsRecorder::new();
    let mut state = initial;
    for (index, op) in ops.iter().enumerate() {
        match op {
            HistoryOp::Engine(op) => {
                let op = rewrite(&state, op.clone());
                let p = before_apply(&state, &op);
                let (next, events) = apply(ir, state, op);
                state = next;
                after_apply(p, &events);
            }
            HistoryOp::Draft(text) => record_draft(&mut state, &mut rec, text.clone()),
            HistoryOp::Submit(text) => {
                if !record_submit(&mut state, &mut rec, text.clone()) {
                    return Err(ReplayError::BlankSubmit { index });
                }
                let op = Op::Input(submit_input(&prefix, text.clone()));
                let p = before_apply(&state, &op);
                let (next, events) = apply(ir, state, op);
                state = next;
                after_apply(p, &events);
            }
            HistoryOp::Reload => state = reload(state).0,
        }
    }
    Ok(state)
}

/// 写しと食い違った最初の欄。欄の名前だけを持ち、値（ログ・下書きの文字列）は持たない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SnapshotField {
    /// 実行の位置（`run`）。
    Run,
    /// ログ（`log`）。
    Log,
    /// 入力欄の状態（`entry`）。
    Entry,
    /// チェックポイント（`checkpoints`）。
    Checkpoints,
    /// 次のチェックポイントの番号（`next_checkpoint`）。
    NextCheckpoint,
    /// 下書き（`drafts`）。
    Drafts,
    /// 開いたヒント（`hints_opened`）。
    HintsOpened,
}

/// 2 つの状態で最初に食い違う欄を固定の順で返す。一致すれば `None`。
///
/// 全欄を網羅の分割代入で受けるため、[`SessionState`] に欄が増えると、ここでコンパイルエラーになり
/// 照合の抜けに気付ける。
pub fn first_difference(a: &SessionState, b: &SessionState) -> Option<SnapshotField> {
    let SessionState {
        run,
        log,
        entry,
        checkpoints,
        next_checkpoint,
        drafts,
        hints_opened,
    } = a;
    if *run != b.run {
        Some(SnapshotField::Run)
    } else if *log != b.log {
        Some(SnapshotField::Log)
    } else if *entry != b.entry {
        Some(SnapshotField::Entry)
    } else if *checkpoints != b.checkpoints {
        Some(SnapshotField::Checkpoints)
    } else if *next_checkpoint != b.next_checkpoint {
        Some(SnapshotField::NextCheckpoint)
    } else if *drafts != b.drafts {
        Some(SnapshotField::Drafts)
    } else if *hints_opened != b.hints_opened {
        Some(SnapshotField::HintsOpened)
    } else {
        None
    }
}

/// 照合で開けなかった理由。位置・欄名だけを持ち、利用者由来の文字列は持たない。
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum VerifyError {
    /// 適用し直せなかった。
    Replay(ReplayError),
    /// 適用し直した結果が写しと食い違った。
    Mismatch {
        /// 最初に食い違った欄。
        field: SnapshotField,
    },
    /// 履歴の形式の版 1 の包みに、0 でない `started`（進行の宛先・処理中）がある。版 1 の形に `started` は無い（#2217）。
    LegacyStarted,
}

impl VerifyError {
    /// 版の軸がすべて同じ場合の読み込みの理由。
    ///
    /// 食い違いと、記録側が残さない空白だけの送信は、書き換え・壊れとして `replay_mismatch` にする。
    /// 教材側の不備（読めない操作プロファイル）は `None` で、
    /// 呼び出し元は開かない（fail-closed）。版の軸が違う場合の `replay_diverged` への読み替えは TASK-174 の責務。
    pub fn load_reason(&self) -> Option<LoadReason> {
        match self {
            VerifyError::Mismatch { .. } | VerifyError::Replay(ReplayError::BlankSubmit { .. }) => {
                Some(LoadReason::ReplayMismatch)
            }
            // JSON の入口（段 5）で欄があれば `malformed` にするのと同じ理由にする。
            VerifyError::LegacyStarted => Some(LoadReason::Malformed),
            VerifyError::Replay(_) => None,
        }
    }
}

impl fmt::Display for VerifyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            VerifyError::Replay(e) => write!(f, "replay failed: {e}"),
            VerifyError::Mismatch { field } => {
                write!(f, "replayed state differs from the snapshot in {field:?}")
            }
            VerifyError::LegacyStarted => f.write_str("history format 1 has a nonzero started"),
        }
    }
}

impl std::error::Error for VerifyError {}

/// 包みの `ops` を初期状態に適用し直し、写しと照合する。一致したときだけ、適用し直した状態を返す。
///
/// 返すのは写しではなく適用し直した状態である（写しだけを信じて開かない）。`envelope` は読み込み口
/// （`load_gate`・`history_size`）で件数・長さ・深さを検査済みとする。
///
/// 版 1 の包みなら `started` を埋めた `ops` も返す（#2217）。続きを記録するなら包みの `ops` ではなくこの列に続ける。
/// 埋めた `ops` を捨てて元の `ops` に続けると次の読み込みで開かなくなるため、状態だけを返す入口は置かない（契約の版 9）。
/// 呼び出し元は読み込みの段 8（[`open_history_upgrading`](crate::history_open::open_history_upgrading)）と、
/// 型つきの包みを照合する利用者。照合の規則はここに 1 か所だけ置く。版 1 は [`replay_legacy`] で適用し直し、
/// `started` を除いて写しと比べる（版 1 の写しは `started` を持たない。`docs/history-format.md` の 7 節）。
/// 版 2 以降は適用し直した状態をそのまま比べ、`ops` は `None`（包みの `ops` のまま続きを書ける）。
///
/// # Errors
///
/// [`VerifyError`]。適用し直せないとき、結果が写しと食い違うとき、版 1 の包みに 0 でない `started` があるとき。
/// どれも開いてはならない。
pub fn verify_envelope_upgrading(
    ir: &Ir,
    initial: SessionState,
    envelope: &SessionEnvelope,
) -> Result<(SessionState, Option<Vec<SessionOp>>), VerifyError> {
    verify_envelope_labeled(ir, initial, envelope).map(|(state, ops, _)| (state, ops))
}

/// [`verify_envelope_upgrading`] と同じ照合で、適用し直しで控えた受付の表示名も返す（読み込みの経路が使う）。
pub(crate) fn verify_envelope_labeled(
    ir: &Ir,
    initial: SessionState,
    envelope: &SessionEnvelope,
) -> Result<(SessionState, Option<Vec<SessionOp>>, InputLabels), VerifyError> {
    if legacy_started(envelope) {
        return Err(VerifyError::LegacyStarted);
    }
    let legacy = lacks_started(envelope.history_format);
    let (mut replayed, filled, labels) = if legacy {
        let (state, ops, labels) =
            replay_legacy_labeled(ir, initial, &envelope.ops).map_err(VerifyError::Replay)?;
        (state, Some(ops), labels)
    } else {
        let (state, labels) =
            replay_labeled(ir, initial, &envelope.ops).map_err(VerifyError::Replay)?;
        (state, None, labels)
    };
    // 版 1 の写しの `started` はすべて 0（`legacy_started` を通った）。適用し直した状態の回をその場で 0 にして比べ、
    // 比べた後に戻す（写しも状態も複製しない）。
    let saved = legacy.then(|| {
        busy_started(&mut replayed)
            .map(std::mem::take)
            .collect::<Vec<_>>()
    });
    let difference = match saved {
        Some(saved) => {
            let difference = first_difference(&envelope.snapshot, &replayed);
            busy_started(&mut replayed)
                .zip(saved)
                .for_each(|(started, v)| *started = v);
            difference
        }
        None => first_difference(&replayed, &envelope.snapshot),
    };
    match difference {
        None => Ok((replayed, filled, labels)),
        Some(field) => Err(VerifyError::Mismatch { field }),
    }
}

/// 履歴の形式の版 1 の `ops` を適用し直し、進行の宛先の `started` を埋めた `ops` と状態を返す（#2217）。
///
/// 版 1 の進行の宛先は `started` を持たず、読むと 0 になる。版 1 の照合は世代・Step・番号の 3 要素だったので、
/// 各 `Tick` の `started` をその時点の処理中の `started`（処理中でなければ 0）で埋めて適用すれば、版 1 と同じ判定になる。
/// 戻りの `ops` は埋めた後の列で、版 2 の履歴として書き出し直すとそのまま照合が通る。
///
/// # Errors
///
/// [`replay`] と同じ。
pub fn replay_legacy(
    ir: &Ir,
    initial: SessionState,
    ops: &[SessionOp],
) -> Result<(SessionState, Vec<SessionOp>), ReplayError> {
    replay_legacy_labeled(ir, initial, ops).map(|(state, ops, _)| (state, ops))
}

/// [`replay_legacy`] に、[`replay_labeled`] と同じ受付の表示名の控えを足したもの。
fn replay_legacy_labeled(
    ir: &Ir,
    initial: SessionState,
    ops: &[SessionOp],
) -> Result<(SessionState, Vec<SessionOp>, InputLabels), ReplayError> {
    let mut labels = InputLabels::new();
    let mut filled = Vec::new();
    let fill = |state: &SessionState, op: Op| {
        let op = match op {
            Op::Tick(mut addr) => {
                addr.started = state.run.busy.as_ref().map_or(0, |b| b.started);
                Op::Tick(addr)
            }
            other => other,
        };
        filled.push(op.clone());
        op
    };
    let state = replay_core(
        ir,
        initial,
        ops,
        fill,
        |state, op| (input_label(ir, &state.run, op), state.log.len()),
        |(label, base), events| note_input_label(&mut labels, base, events, label),
    )?;
    // `rewrite` は `Engine` の要素ごとに 1 回ずつ呼ばれるので、同じ順に差し戻す。
    let mut filled = filled.into_iter();
    let upgraded = ops
        .iter()
        .map(|op| match op {
            HistoryOp::Engine(_) => filled.next().map_or_else(|| op.clone(), HistoryOp::Engine),
            _ => op.clone(),
        })
        .collect();
    Ok((state, upgraded, labels))
}

/// 版 1 の包みに 0 でない `started`（`ops` の進行の宛先、写しと各チェックポイントの `run.busy`・`entry.run.busy`）があるか。
///
/// 版 1 の照合は写しの `started` を 0 にそろえ、`ops` の `started` を埋め直す。型つきの包みを直接受ける公開の口では、
/// 書き足した 0 でない値がそろえ・埋め直しで消えて通るため、その前に断る（欄の有無は JSON の入口の段 5 が見る）。
/// [`verify_envelope_upgrading`] と、版・開始点の判定より前の `history_open::open_history_upgrading`（段 5 相当）が使う。
pub(crate) fn legacy_started(envelope: &SessionEnvelope) -> bool {
    fn busy(run: &crate::session::RunState) -> bool {
        run.busy.as_ref().is_some_and(|b| b.started != 0)
    }
    let s = &envelope.snapshot;
    let mut runs = std::iter::once(&s.run)
        .chain(s.entry.iter().map(|e| &e.run))
        .chain(
            s.checkpoints
                .values()
                .flat_map(|c| std::iter::once(&c.run).chain(c.entry.iter().map(|e| &e.run))),
        );
    lacks_started(envelope.history_format) && (has_tick_started(&envelope.ops) || runs.any(busy))
}

/// 進行の宛先・処理中に `started` が入った最初の形式の版（`docs/history-format.md` の 7 節）。
const FIRST_FORMAT_WITH_STARTED: u32 = 2;

/// 包みの形式の版が `started` を持たない版 1 の形か（版 1 として変換して読むか）。
///
/// 判定はこの述語 1 か所に置き、`history_load::parse_history_envelope`・[`verify_envelope_upgrading`]・
/// [`legacy_started`] が呼ぶ。書き出しの最新版（`HISTORY_CONTRACT_VERSION`）とは比べない。最新版を上げても、
/// `started` を持つ既存の版 2 の履歴が版 1 の経路に入らないためである（#2239）。
pub(crate) const fn lacks_started(history_format: u32) -> bool {
    history_format < FIRST_FORMAT_WITH_STARTED
}

/// `ops` の進行の宛先に 0 でない `started` があるか。
fn has_tick_started(ops: &[SessionOp]) -> bool {
    ops.iter()
        .any(|op| matches!(op, HistoryOp::Engine(Op::Tick(a)) if a.started != 0))
}

/// 状態の処理中（`run`・`entry.run`・各チェックポイントの `run`・`entry.run`）の `started` を固定の順で返す。
/// 版 1 の照合が、適用し直した状態の回を 0 にそろえて比べ、比べた後に戻すために使う。
fn busy_started(state: &mut SessionState) -> impl Iterator<Item = &mut u32> {
    let SessionState {
        run,
        entry,
        checkpoints,
        ..
    } = state;
    std::iter::once(run)
        .chain(entry.iter_mut().map(|e| &mut e.run))
        .chain(checkpoints.values_mut().flat_map(|c| {
            let crate::session::Checkpoint { run, entry, .. } = c;
            std::iter::once(run).chain(entry.iter_mut().map(|e| &mut e.run))
        }))
        .filter_map(|r| r.busy.as_mut().map(|b| &mut b.started))
}

/// 「表示だけ」で開く場合の元。写しへの読み取り専用の参照だけを持ち、実行の状態へ変換する関数は持たない。
///
/// 適用し直さず、実行の状態としても開かない。ただし `snapshot()` の戻りの `SessionState` は `Clone` なので、
/// 複製を `Session::from_state` へ渡せば実行を再開できてしまい、これは型では防げない。表示だけで開く約束は、
/// 呼び出し側が守る運用である（表示用の型への分離は別の課題）。どの理由が表示だけになるかの線引きは TASK-174 の責務である。
#[derive(Debug, Clone, Copy)]
pub struct ViewOnlySource<'a>(&'a SessionState);

impl<'a> ViewOnlySource<'a> {
    /// 表示の元にする写し。
    pub fn snapshot(&self) -> &'a SessionState {
        self.0
    }
}

/// 包みの写しを、表示だけの元として渡す。
pub fn view_only_source(envelope: &SessionEnvelope) -> ViewOnlySource<'_> {
    ViewOnlySource(&envelope.snapshot)
}

#[cfg(test)]
mod tests {
    use super::lacks_started;

    #[test]
    fn lacks_started_names_only_the_formats_before_started() {
        // 版 1（と、それより前の値）だけが `started` を持たない。版 2 と、書き出しの版を上げた先の版 3 は持つ側である
        // （述語が最新版に依存しないこと。#2239）。
        assert!(lacks_started(0));
        assert!(lacks_started(1));
        assert!(!lacks_started(2));
        assert!(!lacks_started(3));
    }
}
