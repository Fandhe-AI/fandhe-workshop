//! 操作を履歴の `ops` に記録しながら進める実行環境（TASK-319 1/3、SAVE-2・SAVE-3・SAVE-28）。
//!
//! 呼び出し元は web のホスト（受講中の操作の記録と、離れる直前の保存用の包みの組み立て）と、起動の分岐
//! （[`crate::history_boot`]）である。web の表示層は状態を直に触れない（`crates/web/tests/no_progress.rs`）ため、
//! `ops` への記録と、写しの下書き `drafts` の同期（[`record_draft`]・[`record_submit`]）はここに集める。
//! 下書きの保存の口は [`RecordedSession::set_draft`]（spec の `Session::set_draft` に当たる。SAVE-23）。
//! 進行の規則は [`Session`] が持ち、この型は記録を足すだけで、世代・Step・処理中の判定は変えない。
//!
//! 不変条件。
//! 1. エンジンの操作・送信・下書き・再読み込みは、結果（受付・拒否・無視）にかかわらず記録する（[`OpsRecorder`] の規則）
//! 2. `ops` が 0 件のときは保存用の包みを作らない（[`RecordedSession::envelope_for_save`]）。
//!    最初の変更まで保存しないことが、未操作の再読み込みで世代が上がらないことの根拠である（SAVE-28）
//! 3. 包みを組み立てられないとき（開始点が IR に無い等）は保存しない側に倒す（fail-closed）
//! 4. 早送り（[`RecordedSession::fast_forward`]）の入・切は記録しない（D-54）。適用した進行を 1 件ずつ通常の操作として記録する
//!
//! 文字列（下書き・送信の本文）は利用者由来で信頼できない。加工せず保持し、表示時のエスケープは web 層が行う。

use fandhe_workshop_contract::ir::Ir;

use crate::addr::{Root, StepUid};
use crate::event::Event;
use crate::fast_forward::{drive, FastForward, TickTarget};
use crate::history_envelope::{build_envelope, record_draft, record_submit, SessionEnvelope};
use crate::history_export::includes_unsent_draft;
use crate::history_replay::submit_input;
use crate::input::Op;
use crate::ops_record::{OpsRecorder, SessionOp};
use crate::session::{Session, SessionState};

/// 記録つきの実行環境。実行環境・記録器・最初の開始点の ID を束ねる。
#[derive(Debug, Clone)]
pub struct RecordedSession {
    session: Session,
    recorder: OpsRecorder,
    start: String,
}

impl RecordedSession {
    /// 記録が空の状態で作る。`start` は最初の開始点の ID で、保存用の包みに入る。
    pub fn new(session: Session, start: impl Into<String>) -> Self {
        Self::with_recorder(session, OpsRecorder::new(), start)
    }

    /// 既存の記録の続きとして作る（保存済みの履歴を開いた直後）。
    pub fn with_recorder(
        session: Session,
        recorder: OpsRecorder,
        start: impl Into<String>,
    ) -> Self {
        Self {
            session,
            recorder,
            start: start.into(),
        }
    }

    /// 実行環境（読み取りのみ）。
    pub fn session(&self) -> &Session {
        &self.session
    }

    /// 教材の最初の開始点の ID（空の `starts` では空文字列。このとき包みは作れない）。
    pub fn start(&self) -> &str {
        &self.start
    }

    /// 記録済みの `ops`。
    pub fn ops(&self) -> &[SessionOp] {
        self.recorder.ops()
    }

    /// 教材の最初の開始点の ID を IR から求める。無ければ空文字列。
    pub fn first_start(ir: &Ir) -> String {
        ir.starts.first().map(|s| s.id.clone()).unwrap_or_default()
    }

    /// エンジンの操作を記録してから適用し、今回足されたイベントを返す。
    pub fn apply(&mut self, op: Op) -> &[Event] {
        self.recorder.engine(op.clone());
        self.session.apply(op)
    }

    /// 送信を記録してから適用し、今回足されたイベントを返す。空白だけの送信は記録も適用もしない。
    ///
    /// 下書きを除くのは `apply` の前（送った時点の根）で、着地した根ではない。順序を変えない（S-7）。
    ///
    /// `prefix` は操作プロファイルのコマンド接頭辞。分類は適用し直し（`replay`）と同じ [`submit_input`] を使う。
    pub fn submit(&mut self, prefix: &str, text: String) -> &[Event] {
        if !record_submit(self.session.state_mut(), &mut self.recorder, text.clone()) {
            return &[];
        }
        self.session.apply(Op::Input(submit_input(prefix, text)))
    }

    /// 下書きの置き換えを保存の口として記録する（SAVE-23。TASK-328 1/3）。
    ///
    /// `ops` への記録と、写しの現在の根の下書き（`drafts`）の更新を 1 か所で行う。連続する置き換えは最後の 1 つに畳む
    /// （直前が `Draft` のときだけ。`Reload`・`Engine`・`Submit` を挟むと畳まず追記する）。空文字列も `Some("")` で保持する。
    /// 現在の Step が無い（開始前の）間は `ops` にだけ残る。
    ///
    /// spec の `Session::set_draft` に当たる口である。`Session` は記録器を持たないため、状態だけを書く口を公開すると
    /// `ops` の末尾の `Draft` と写しが食い違い、読み込みで `replay_mismatch` になる。口をここに置く理由はこれである。
    /// 版 1 の写しは現在の根の下書きも `drafts` に持つ。spec の `snapshot.draft` は [`RecordedSession::current_draft`] に当たる。
    pub fn set_draft(&mut self, text: String) {
        record_draft(self.session.state_mut(), &mut self.recorder, text);
    }

    /// [`RecordedSession::set_draft`] と同じ。既存の呼び出し元のための名前。
    pub fn draft(&mut self, text: String) {
        self.set_draft(text);
    }

    /// 現在の根の下書き（MOD-4）。[`Session::current_draft`] と同じ。
    pub fn current_draft(&self) -> Option<&str> {
        self.session.current_draft()
    }

    /// その Step の実体で開いたヒントの段数（GUIDE-7）。[`Session::hints_opened_at`] と同じ。
    pub fn hints_opened_at(&self, uid: &StepUid) -> u32 {
        self.session.hints_opened_at(uid)
    }

    /// 根（実体）ごとのヒントの段数の合計（GUIDE-7）。[`Session::hints_opened_in`] と同じ。
    pub fn hints_opened_in(&self, root: &Root) -> u32 {
        self.session.hints_opened_in(root)
    }

    /// 再読み込みを記録してから行い、今回足されたイベントを返す（SAVE-4）。
    pub fn reload(&mut self) -> &[Event] {
        self.recorder.reload();
        self.session.reload()
    }

    /// 処理中の進行を、間隔を待たずに最大 `limit` 件まで 1 件ずつ記録してから適用する（EVT-17）。
    ///
    /// 記録の規則は [`RecordedSession::apply`] と同じで、早送りの入・切そのものは記録しない（D-54）。
    pub fn fast_forward(&mut self, limit: u32) -> FastForward {
        drive(self, limit)
    }

    /// `from` の受付の表示名の控えのうち、ログの位置が `upto` 未満のものを引き継ぐ（[`Session::input_label`]）。
    ///
    /// 初期状態にログがあるとき、復元・破棄で初期状態から作り直した実行環境へ、その分の控えを戻すための口。
    /// - 前提: このログの先頭 `upto` 件は `from` のログの先頭と同じ（同じ初期状態から始めた）
    pub fn inherit_input_labels(&mut self, from: &Session, upto: usize) {
        self.session.inherit_input_labels(from, upto);
    }

    /// 書き出しに未送信の下書きが入るか（SAVE-18・D-111。TASK-329）。包みを組み立てず、参照のまま規則に当てる。
    /// 入力欄が空でも、`ops` に送信していない空でない下書きが残っていれば真（打った後に消した下書きを含む）。
    ///
    /// 呼び出し元は web の `EngineHost::export_includes_unsent_draft`（画面の案内。SHELL-22）。規則の置き場は
    /// [`crate::history_export::includes_unsent_draft`]。記録が 0 件なら偽（書き出しが `Empty` になる場面と揃う）。
    pub fn has_unsent_draft(&self) -> bool {
        !self.recorder.is_empty()
            && includes_unsent_draft(self.recorder.ops(), &self.session.state().drafts)
    }

    /// 保存用の包み。`ops` が 0 件のとき、組み立てられないときは `None`（保存しない）。
    pub fn envelope_for_save(&self) -> Option<SessionEnvelope> {
        if self.recorder.is_empty() {
            return None;
        }
        build_envelope(
            self.session.ir(),
            &self.start,
            self.recorder.ops().to_vec(),
            self.session.state().clone(),
        )
        .ok()
    }
}

impl TickTarget for RecordedSession {
    fn state(&self) -> &SessionState {
        self.session.state()
    }

    fn apply_tick(&mut self, op: Op) -> Vec<Event> {
        self.apply(op).to_vec()
    }
}
