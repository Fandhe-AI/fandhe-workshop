//! エンジンを持つホストの Component（TASK-347 1/2。FEND-2）。`glue::mount_app` が `Runtime::mount` に渡す。
//!
//! `Runtime::mount` は Component を 1 つだけ受け取るため、表示部品（TASK-343 の [`DisplayPart`]）は個別に
//! mount されず、ホストが [`PartRegistry`] を持って `view`・`dirty_fields`・`bound_value` を振り分ける。
//! 既存の入力欄（`HelloView`）は、ホストの入力欄の部分として内包する。
//!
//! 表示層は進行管理を持たない。状態を変える経路は、[`EngineHost`] の `update` から core の `Session::apply`
//! を呼ぶ 1 本だけである（`tests/no_progress.rs` が静的に固定し、`tests/host_contract.rs` が core の純関数との
//! 一致で確かめる）。世代・Step の状態・処理中かどうかは core が持ち、ホストは判定も変更もしない。
//!
//! dirty field の求め方は、束縛点（Bound）は操作の前後で値が変わったものだけ、keyed list は
//! イベントが返った（またはログの長さが変わった）ときだけである（FEND-3）。
//! 3 つの表示（ログ・左の成果物・復習。`engine_parts`）は `new()` が登録する標準の登録簿に入る（TASK-347 2/2）。
//! 3 つの表示の部品は同じイベント列（`Session::log()`）から導いた値だけを読み、選択肢の部品（`offers`）は `Session` の現在の Step と IR を読む。`tick`・`complete` の action は
//! `Runtime::dispatch_action` から届く（TASK-349。`decode_action` が `action::RuntimeAction` の検査を通す）。
//! 送信（Enter・送信ボタン。TASK-438）は、入力欄の一覧に積んだ後、操作プロファイルの接頭辞で分類して
//! `Op::Input` として `apply_engine` に渡す。下書きは、エンジンが拒否したとき以外は空にし、`<textarea>` への
//! 書き戻しは `set_draft_sync_request` の通知先に頼む（上流は `<textarea>` の値を同期しないため）。
//! 拒否で残した下書きは全体を選択状態にし（D-67。JUDGE-27・TERM-22）、その要求は `set_draft_select_request` の通知先へ渡す。
//! 進行の宛先は、`update` の後に `set_tick_request` の通知先へ渡す（表示側のタイマーが予約する）。試験の設定（`test-hooks`）だけ、`raw` の action（`Op` の JSON）・見えない `raw-trigger`・
//! 状態の書き出し（`engine_snapshot_json`）・試験用の教材の読み込み（`for_mount`）・再読み込みの模擬（`raw` の
//! 固定の合図。TASK-221 2/2）・履歴ファイルの読み込み（`raw` の固定の接頭辞。TASK-330 2/2）・試験用の教材への差し替え（`raw` の固定の接頭辞 `load-fixture:`。TASK-445 2/2）を持つ（BUILD-27・SHELL-35）。
//! 選択肢のクリック（`choose`）は配信する設定にも入り、`decode_action` が `Op::Input(Input::Choice)` に変える。
//! ビューの選択（`select-view`。TASK-470）も配信する設定に入り、`decode_action` が `HostAction::SelectView` に変える。
//! 承認のクリック（`decide`・`revise-target`。TASK-447 1/2）も同じで、`Op::Input(Input::Approval)` に変える。
//! 指せる行のクリック（`ui`。TASK-480 2/2）も配信する設定に入り、`PointTarget::decode` を通して `Op::Input(Input::Ui)` に変える。
//!
//! 入力欄なしの教材（`pack.profile.input_field: hidden`。PACK-20。TASK-450 2/3）では、入力欄・候補の一覧・送信を
//! `HelloView` が描かない。ホストは教材を読んだとき（`with_session`・`load-fixture:`）に 1 度だけ設定を渡し、mount の後には
//! 変えない（入力欄の有無は構造の違いで、束縛点の差分更新に乗らないため）。口が無いので、下書き・送信・補完の action は
//! 状態を変えず、保存済みの下書きも入力欄へ戻さない。停止（Esc・停止ボタン）と選択肢・承認・画面操作の経路は変えない。
//!
//! 履歴ファイルの読み込み（[`EngineHost::open_history`]）は、core の `load_session`（段 1〜8）が開いたときだけ `Session` を差し替える。
//! 開かないときは状態・導出した値・dirty のどれにも触れない（SAVE-19）。ファイルの選択と読み取りは DOM の値を読むため、
//! Rust ではなく試験の設定だけの `static/test-hooks.js` が行う（`make check-dom-reads`）。可視の画面は TASK-531 の担当である。
//!
//! ライブの欄（`live-response`・`live-left`。A11Y-6・TASK-370 1/2）は `view()` が root の直下に置き、`step_engine` が 1 回の応答で伸びた行から
//! `live-response` の文と通し番号を求めて dirty に積む（`live_region`）。表示の状態で、`ops`・履歴・保存先には書かない。
//!
//! [`DisplayPart`]: crate::parts::DisplayPart

// native ビルドでは glue が無く、試験以外から使われない。
#![cfg_attr(
    not(target_arch = "wasm32"),
    allow(
        dead_code,
        reason = "native ビルドでは glue が無く、試験以外から使われない"
    )
)]

use core::fmt;
use std::collections::{BTreeMap, BTreeSet};

use crate::key_route::field_state;
use crate::shell_notice::RefusedNotice;
#[cfg(feature = "test-hooks")]
use fandhe_frontend_core::text;
use fandhe_frontend_core::{el, Node};
use fandhe_frontend_interactive::{Component, DirtyTracked};
use fandhe_frontend_wasm_client::{BindingSource, BoundValue};
use fandhe_workshop_contract::content_hash::content_hash;
#[cfg(feature = "test-hooks")]
use fandhe_workshop_contract::history_version::ReasonCode;
use fandhe_workshop_contract::history_version::{ContentHash, HistoryVersions, Verdict, Version3};
#[cfg(feature = "test-hooks")]
use fandhe_workshop_contract::history_version::{ConversionNotes, VersionAxis, VocabVersion};
use fandhe_workshop_contract::ir::Ir;
use fandhe_workshop_contract::judgment::Judgment;
use fandhe_workshop_contract::key_decide::FieldState;
use fandhe_workshop_contract::load_reason::{HistoryLoadStage, LoadReason};
use fandhe_workshop_contract::storage::{DeliveryScope, HistoryKey, StorageError};
use fandhe_workshop_contract::view_root::is_under;
use fandhe_workshop_core::addr::StepUid;
use fandhe_workshop_core::addr::TickAddr;
use fandhe_workshop_core::changed::replay_changes;
use fandhe_workshop_core::event::Event;
use fandhe_workshop_core::history_boot::{boot_session, BootOutcome};
use fandhe_workshop_core::history_export::{bytes_include_unsent_draft, export_bytes};
use fandhe_workshop_core::history_limit;
use fandhe_workshop_core::history_load::{
    load_session, parse_history_envelope, parse_history_json,
};
use fandhe_workshop_core::history_open::OpeningCaps;
use fandhe_workshop_core::history_replay::{verify_envelope_upgrading, ReplayError};
use fandhe_workshop_core::input::{Control, Decision, Input, Op};
use fandhe_workshop_core::ir_load::IrLoadError;
use fandhe_workshop_core::learner_os::LearnerOs;
use fandhe_workshop_core::ops_record::OpsRecorder;
use fandhe_workshop_core::projection::Mark;
use fandhe_workshop_core::receptor_gate::{
    self, Activation, LearnerConsent, ReceptorId, ReceptorSettings,
};
use fandhe_workshop_core::recorded_session::RecordedSession;
use fandhe_workshop_core::text_fill::{filled_text, filled_texts_of_log_at};
use fandhe_workshop_core::version_record::record_versions;
#[cfg(feature = "test-hooks")]
use fandhe_workshop_core::version_record::record_versions_with;
use fandhe_workshop_core::world::World;
use fandhe_workshop_core::{Projection, Session, SessionState};

use crate::a11y::{self, KeyModifiers, PaneTab, TabKey};
use crate::action::{RuntimeAction, ESC_KEYDOWN_ATTRS};
use crate::artifact_view::{declared_kinds, dirty_list_fields, Phase, ViewKind, VIEW_LIST_FIELDS};
use crate::artifact_view::{PointTarget, POINT_ACTION};
use crate::candidates;
use crate::checkpoint_ops::{
    checkpoint_list, checkpoint_section, CheckpointOffer, CHECKPOINT_LIST_FIELD,
    CHECKPOINT_OPS_FIELD,
};
use crate::engine_parts::standard_registry;
use crate::export_notice::{chapter_end_in, ExportHint, EXPORT_NOTICE_FIELD};
use crate::fast_forward_ops::{
    fast_forward_section, FastForwardOffer, FAST_FORWARD_FIELD, FAST_FORWARD_LIMIT,
};
use crate::hello::{HelloAction, HelloView, HELLO_FIELDS};
use crate::hint_ops::{hint_section, HintOffer, HINT_OPS_FIELD};
use crate::history_export::ExportGate;
use crate::history_ops::{
    history_ops, restart_op, ExportResult, EXPORT_RESULT_FIELD, HISTORY_DELETE_FIELD,
};
use crate::left_phase;
use crate::live_region::{LIVE_LEFT_FIELD, LIVE_RESPONSE_FIELD};
use crate::next_chapter::{chapter_end, next_chapter_list, ChapterEnd, NEXT_CHAPTER_FIELD};
use crate::parts::{FieldKind, PartKind, PartRegistry};
use crate::profile::{InputField, LeftPane};
use crate::review_screen::{
    old_version_href, review_screen, view_only_review_screen, Past, REVIEW_SCREEN_FIELD,
    VIEW_ONLY_NOTICE,
};
use crate::secret_notice::{unacknowledged, SECRET_CHOICE_FIELD, SECRET_NOTICE_FIELD};
use crate::shell_frame::TOP_PLACE_FIELD;
use crate::shell_frame::{
    pane_bound_value, pane_from_payload, ACTION_PANE_KEY, ACTION_SELECT_PANE,
    PANE_LABELLEDBY_FIELDS, PANE_ROLE_FIELD, PANE_TABS_FIELD,
};
use crate::shell_notice::SHELL_NOTICES_FIELD;
use crate::stale_notice::STALE_NOTICE_FIELD;
use crate::step_body::STEP_BODY_FIELD;
use crate::storage_select::SyncKv;
use crate::tick_schedule::next_tick;
use crate::top_menu::{menu_toggle, top_menu, MENU_REVIEW_FIELD};
use crate::view_only_notice::VIEW_ONLY_NOTICE_FIELD;
use crate::view_select::{self, ViewChoice};
use fandhe_workshop_contract::profile::InputFieldMode;
use fandhe_workshop_core::review_content::{recorded_review, review_content, ReviewStep};
use fandhe_workshop_core::secret_scan::{shapes_of, Finding, SecretShape};

/// 部品が読む表示用の値。読み出しの口だけを持ち、可変の口は持たない。
#[derive(Debug)]
pub struct HostModel {
    /// 操作を `ops` に記録する実行環境。`None` は IR が未読込であることを表す。
    ///
    /// 記録（`ops`）は離れる直前の保存の元になる（TASK-319）。表示の部品は [`HostModel::session`] で `Session` だけを読む。
    recorded: Option<RecordedSession>,
    /// ログから導いた表示用の値。
    projection: Projection,
    /// ログの `Changed` だけから組み立てた世界状態（P-1b。左の成果物の元）。
    world: World,
    /// `world` が読み終えたログの長さ。
    world_consumed: usize,
    /// 左エリアの設定（`world_list`・`view_tabs`。PACK-22）。教材から導く値で、履歴の差し替えで読み直す。
    left_pane: LeftPane,
    /// 拒否の `Judged` ごとの、充填済みの理由の文面（キーはイベントの位置）。
    ///
    /// 文面は IR の文面の ID の解決と実行時の値の差し込みが要り、拒否を適用した直後の状態でしか作れない
    /// （後の操作で状態が進むため）。そのため `apply_engine` が適用の直後に 1 度だけ作って控える。
    /// 作れなかった拒否（文面の解決の失敗）は控えず、行を出さない（fail-closed）。
    /// 復元（`with_session`）と履歴の差し替え（`install_session`）では、ログの各判定の時点の Step・進み具合から全件を作り直す。
    judged_texts: BTreeMap<u32, String>,
    /// 左の成果物で選んだビュー（TASK-470。`select-view`）。表示の状態で、履歴（`ops`）には記録しない。
    /// 読み方は [`HostModel::selected_view`] が決め、宣言に無い種類のときは読まれない。今の Step が変わると
    /// `step_engine` が捨てる（ART-12。元の Step へ戻っても以前の選択は戻らない）。
    view_choice: Option<ViewChoice>,
    /// 完了の表示の間、画面が残る達成した Step（`step_done`）。「次へ」で `None` に戻る。表示の状態で、履歴（`ops`）にも
    /// 保存先にも書かない。
    done: Option<StepUid>,
    /// 左の成果物で操作の前を見せるか（#2390。`select-phase`）。表示の状態で、履歴（`ops`）には記録しない。
    /// 左の中身が変わる操作と Step の移動で `step_engine` が「後」へ戻す。読み方は [`HostModel::left_phase`] が決める。
    show_before: bool,
    /// 左で今回の操作で変わった行の経路（#2556）。`ArtifactPart` が「後」のこの行に [`left_phase::LEFT_FOCUS_ATTR`] を付ける。
    /// 表示の状態で、`ops`・履歴・保存先には書かない。`live_left` の文を求める更新ごとにその区間から決め直し
    /// （空の文なら空）、文を求めない更新では印の消えた経路を外す。常に [`HostModel::left_marks`] の部分集合で、
    /// 空でなければ `live-left` も非空（app.js はこの属性の行へ寄せる。状態を持たない）。
    left_focus: BTreeSet<String>,
    /// 直近の保存の失敗の種類（SAVE-10・SAVE-11）。`shell-notice` の `save-failed` 項目の元で、履歴（`ops`）には記録しない表示の状態。
    /// 保存に成功すると `None` に戻る。同期の保存の結果（`EngineHost::save_after_change`）と、非同期の保存の失敗の probe
    /// （`EngineHost::refresh_save_failure`）から決まる。
    save_failure: Option<StorageError>,
    /// 履歴の書き出しの案内（SAVE-29・D-57。`export-notice` の元）。表示の状態で、履歴（`ops`）にも保存先にも書かない。
    /// 次の起点・履歴の差し替えで置き換わり、再読み込みでは出ない（消える時機は仮置き）。
    export_hint: Option<ExportHint>,
    /// 保存の直前に見つけた秘密情報らしい文字列の形（SAFE-27・TASK-164 1/3。`secret-notice` の元）。形だけを持ち、値は持たない。
    /// 表示の状態で、履歴（`ops`）にも保存先にも書かない。見つけた間は、その値を保存先へ積まない。
    secret_warning: Vec<SecretShape>,
    /// このタブが他のタブに追い越された（古いタブ）ことの表示（SAVE-13・D-56。`stale-notice` の元）。
    /// 表示の状態で、履歴（`ops`）にも保存先にも書かない。一度立てたら戻さない（`BootGuard` の stale も戻らない）。
    stale_tab: bool,
    /// `prefers-reduced-motion: reduce` のとき真（TASK-372 1/2）。表示だけの値で、`ops`・履歴・保存先の鍵には入れない。
    reduced_motion: bool,
    /// 動きを抑える設定で処理中の間、左が描く処理の前の世界状態と変化の印（EVT-19。#984 の決定）。処理中でなくなった
    /// 操作で外し、そこで 1 回だけ描き直す。`world` と `projection` は今どおり進める（履歴・状態・試験用の書き出しは変えない）。
    left_hold: Option<LeftHold>,
    /// 表示だけで開いた履歴の理由（VER-8・TASK-176 1/2。`view-only-notice` の元）。`Some` の間は、操作の関門（`update`）が
    /// 状態・ログを変える action を捨て、保存と進行も止める。表示の状態で、履歴（`ops`）にも保存先にも書かない。
    /// 開ける履歴の読み込み（`install_recorded`）で `None` に戻る。
    view_only: Option<LoadReason>,
}

/// [`HostModel::left_hold`] の控え。
#[derive(Debug)]
struct LeftHold {
    /// 処理の前の世界状態。
    world: World,
    /// `marks` が付く前の世界状態。
    before: World,
    /// 処理の前の変化の印。
    marks: Vec<Mark>,
    /// 控えた操作の前のログの長さ（外すときに、左の変化の要約をこの位置からの全体で作る）。
    log_from: usize,
}

impl LeftHold {
    /// `world` と `projection`（同じログから導いたもの）の控え。
    fn new(world: &World, projection: &Projection, log_from: usize) -> Self {
        Self {
            world: world.clone(),
            before: projection.world_before(world),
            marks: projection.marks().to_vec(),
            log_from,
        }
    }
}

impl HostModel {
    /// 左の成果物が描く世界状態。動きを抑える設定で処理中なら処理の前の値（EVT-19）、それ以外は [`Self::world`]。
    pub fn left_world(&self) -> &World {
        self.left_hold.as_ref().map_or(&self.world, |h| &h.world)
    }

    /// 左の成果物が描く変化の印（[`Self::left_world`] と同じ時点）。
    pub fn left_marks(&self) -> &[Mark] {
        self.left_hold
            .as_ref()
            .map_or(self.projection.marks(), |h| &h.marks)
    }

    /// [`Self::left_marks`] の印が付く前の世界状態（[`Self::left_world`] と同じ時点から戻したもの）。
    pub fn left_world_before(&self) -> World {
        self.left_hold.as_ref().map_or_else(
            || self.projection.world_before(&self.world),
            |h| h.before.clone(),
        )
    }

    /// 左の成果物が今のビューで出す経路の接頭辞（PACK-55）。`None` は絞らない。
    /// 行の表示・前後の切り替えの有無・`live-left` の件数は、どれもこの値で絞る（見えない行の変化を扱わない）。
    pub fn left_root(&self) -> Option<&str> {
        let s = self.session()?;
        let views = view_select::declared_views(s, self.screen_step());
        view_select::view_root(s.ir(), &declared_kinds(&views), self.selected_view())
    }

    /// 左で今見せている側。今のビューの `root` の下に印が無い・世界状態の行を出さない教材では比べるものが無く、
    /// 切り替えも出さない（`None`）。
    pub fn left_phase(&self) -> Option<Phase> {
        let root = self.left_root();
        (self.left_pane.world_list.is_shown()
            && self.left_marks().iter().any(|m| is_under(&m.path, root)))
        .then_some(if self.show_before {
            Phase::Before
        } else {
            Phase::After
        })
    }

    /// 左で今回の更新で変わった行の経路（[`Self::left_marks`] の部分集合。`live-left` が空なら空）。
    pub fn left_focus(&self) -> &BTreeSet<String> {
        &self.left_focus
    }

    /// 左の成果物の折り畳みに使うログの長さ（[`Self::left_world`] と同じ時点）。
    pub fn left_log_len(&self) -> usize {
        self.left_hold
            .as_ref()
            .map_or(self.world_consumed, |h| h.log_from)
    }

    /// 表示だけで開いた理由。表示だけでなければ `None`（`view-only-notice` が空になる）。
    pub fn view_only_reason(&self) -> Option<LoadReason> {
        self.view_only
    }

    /// 警告に出す形。無ければ空（`secret-notice` が空になる）。
    pub fn secret_warning(&self) -> &[SecretShape] {
        &self.secret_warning
    }

    /// 動きの抑制のとき真（TASK-372 1/2）。真なら段階の行を出さない。
    pub fn reduced_motion(&self) -> bool {
        self.reduced_motion
    }

    /// 古いタブか。真なら `stale-notice` に文が出る。
    pub fn stale_tab(&self) -> bool {
        self.stale_tab
    }

    /// 書き出しの案内の種類。無ければ `None`（`export-notice` が空になる）。
    pub fn export_hint(&self) -> Option<ExportHint> {
        self.export_hint
    }

    /// 左の成果物で今見せるビュー。保持した選択が今の Step のもので、今の宣言に含まれるときだけそれを返し、
    /// それ以外は既定のビュー（宣言の先頭。`view_select::effective_view`）を返す。
    pub fn selected_view(&self) -> ViewKind {
        view_select::effective_view(
            self.session(),
            self.screen_step(),
            self.view_choice.as_ref(),
            self.left_pane.view_tabs,
        )
    }

    /// 左エリアの設定（`pack.left_pane`）。読めない設定は既定である。
    pub fn left_pane(&self) -> LeftPane {
        self.left_pane
    }

    /// 直近の保存の失敗の種類。失敗していなければ `None`（`shell-notice` の `save-failed` 項目が消える）。
    pub fn save_failure(&self) -> Option<StorageError> {
        self.save_failure
    }

    /// 位置 `event` の拒否の理由の文面（core の `filled_text` が返した値）。控えが無ければ `None`。
    pub fn judged_text(&self, event: u32) -> Option<&str> {
        self.judged_texts.get(&event).map(String::as_str)
    }

    /// 実行環境。未読込なら `None`。
    pub fn session(&self) -> Option<&Session> {
        self.recorded.as_ref().map(RecordedSession::session)
    }

    /// 完了の表示の間、達成した Step。
    pub fn done(&self) -> Option<&StepUid> {
        self.done.as_ref()
    }

    /// 画面に出している Step。完了の表示の間は達成した Step、それ以外は記録の今の Step。
    pub fn screen_step(&self) -> Option<&StepUid> {
        self.done()
            .or_else(|| self.session()?.state().run.current.as_ref())
    }

    /// 今の Step の操作（選択肢・承認・次の一手・処理中）を出す元。完了の表示の間は次の Step のものを出さないので `None`。
    pub fn live_session(&self) -> Option<&Session> {
        self.session().filter(|_| self.done.is_none())
    }

    /// ログから導いた表示用の値。
    pub fn projection(&self) -> &Projection {
        &self.projection
    }

    /// ログの `Changed` から導いた世界状態。`Session` の状態は読まない（イベント列だけで左が描けることの確認）。
    pub fn world(&self) -> &World {
        &self.world
    }

    /// 世界状態の導出が読み終えたログの長さ。
    pub fn world_consumed(&self) -> usize {
        self.world_consumed
    }
}

/// 画面に出している書き出しの結果。リンクは URL の破棄の責務（`link`）を持つ。
enum ExportShown {
    /// 受講者が押すリンク。
    Link {
        /// ファイル名。
        file_name: String,
        /// URL と破棄の責務。
        link: ExportLink,
        /// 書き出しに未送信の下書きが入る案内（SHELL-22）を枠の通知欄に出しているか。閉じると偽になる。
        draft_notice: bool,
    },
    /// 出せない理由の固定の文。
    Status(&'static str),
}

impl ExportShown {
    /// 書き出しに未送信の下書きが入る案内を出しているか。
    fn draft_notice(&self) -> bool {
        matches!(
            self,
            ExportShown::Link {
                draft_notice: true,
                ..
            }
        )
    }
}

/// ホストが受ける action。
#[derive(Debug)]
pub enum HostAction {
    /// 履歴の書き出し（`export-history`。TASK-531 1/2）。`export_live` の関門を通し、出せるときだけリンクを出す。
    ExportHistory,
    /// 履歴の読み込み（`import-history`。TASK-531 1/2）。本文はファイルの文字列そのもので、`open_history` の段 1〜8 が断る。
    ImportHistory(String),
    /// 入力欄の action。
    Input(HelloAction),
    /// core への操作。
    Engine(Op),
    /// 試験の口（`raw`）からの core への操作。完了の表示を挟まない。
    #[cfg(feature = "test-hooks")]
    Raw(Op),
    /// 左の成果物のビューの選択（TASK-470）。今の Step が宣言した種類だけを受け、それ以外は何も変えない。
    SelectView(ViewKind),
    /// 左の成果物の、操作の前と後の切り替え（#2390）。切り替えが出ているときだけ受ける。
    SelectPhase(Phase),
    /// 「次の章へ進む」の押下（`next-chapter`。TASK-526 2/2）。payload は開始点の ID で、今の提示との照合は `update` が行う。
    NextChapter(String),
    /// チェックポイントの保存（`save-checkpoint`。TASK-529 1/2）。今の提示に保存のボタンがあるときだけ `Control::Save` を送る。
    SaveCheckpoint,
    /// チェックポイントへの復帰（`restore-checkpoint`。TASK-529 1/2）。payload は正規形の ID で、今の提示との照合は `update` が行う。
    RestoreCheckpoint(u32),
    /// ヒントを 1 段開く（`open-hint`。TASK-530 1/2）。今の提示にボタンがあるときだけ `Control::OpenHint` を送り、上限は core が判定する。
    OpenHint,
    /// 本文の「例」を入力欄に入れる（`insert-example`。TERM-37）。payload は例の番号で、今の本文との照合は `update` が行う。送信はしない。
    InsertExample(usize),
    /// 「次へ」（`next-step`）。完了の表示を閉じて今の Step を見せる。表示の状態だけを変え、`ops`・履歴・保存先には書かない。
    NextStep,
    /// 早送りの入・切の切り替え（`toggle-fast-forward`。SHELL-24。TASK-540 1/2）。処理中でなくても切り替えられ、`ops`・履歴・保存先には書かない（D-54）。
    ToggleFastForward,
    /// 復習画面の開閉（`toggle-review`。REVIEW-13）。表示の状態だけを変え、`ops`・履歴・保存先には書かない。
    ToggleReview,
    /// 章の終わりから復習画面を開く（`review-chapter`）。章の終わりの提示があるときだけ開く。
    ReviewChapter,
    /// チェックポイントの一覧のページ送り（`checkpoint-page`。FEND-22）。payload は正規形のページ番号で、ページ数との照合は `update` が行う。
    CheckpointPage(usize),
    /// 960px 未満のタブのクリック（`select-pane`。TASK-517 2/2）。表示の状態だけを変える。
    SelectPane(PaneTab),
    /// 画面の幅が 960px 以上か（`set-wide`。#2214）。`static/app.js` が読んだ値で、表示の状態だけを変える。
    SetWide(bool),
    /// 枠の通知の「閉じる」（`dismiss-notice`。TASK-535 1/2）。いま描いている種類（変換して開いた）だけを消し、状態・履歴には触れない。
    DismissNotice(crate::shell::NoticeKind),
    /// tablist の上の矢印・Home・End（`pane-key`。TASK-517 2/2）。選択の移り先は `a11y::tab_key_target` が決める。
    PaneKey(TabKey),
    /// 遅延保存の結果（SAVE-10）。先頭は書き込んだ時点の保存世代で、今の世代と違えば古い結果として捨てる。
    /// `None` は成功で通知を消し、`Some` は失敗の種類で通知を出す。
    SaveResult(u64, Option<StorageError>),
    /// 遅延保存の直前の検出（SAFE-27・TASK-164 1/3）。見つけた形だけを持ち、値は持たない。
    SecretHold(u64, Vec<SecretShape>),
    /// 「このまま保存する」（SAFE-28）。警告の対象の値を確認済みにして保存する。payload は読まない。
    SecretKeep,
    /// 「この入力を残さない」（SAFE-28）。保存せずに保存先の内容から読み直す。payload は読まない。
    SecretDiscard,
    /// 「この入力を残さない」の保存先の取り直しの完了（`true` は取り直せた）と、頼んだときの世代。今の要求の世代と違う完了は捨てる。
    SecretDiscardRead(bool, u64),
    /// 保存済みの履歴の削除の要求（`delete-history`。SAVE-32）。確認待ちの印を立てるだけ。
    DeleteHistory,
    /// 「保存された履歴を捨てて始める」（`discard-and-start`。SAVE-21・TASK-333 2/2）。payload は空だけ。起動時に壊れた履歴の案内があるときだけ動く。
    DiscardAndStart,
    /// 削除の確定（`confirm-delete-history`）。確認待ちのときだけ削除を行う。
    ConfirmDelete,
    /// 削除をやめる（`cancel-delete-history`）。確認待ちの印を下ろすだけ。
    CancelDelete,
    /// 削除の完了（頼んだときの世代と結果）。今の要求の世代と違う完了は捨てる。成功のときだけ始め直す。
    DeleteResult(u64, Result<usize, StorageError>),
    /// 補完（FEND-4）。配送の時点で一覧が開いていて文字があるときだけ、下書きを先頭の候補に置き換える（TERM-11）。
    Complete,
    /// 再読み込みの模擬（試験の設定だけ）。メモリ上の `Session` の世代を上げ、予約済みのタイマーは取り消さない。
    ///
    /// `Session::apply` 以外で状態を変える唯一の経路であり、配信する設定には入らない。web 本来の再読み込み
    /// （保存した状態の復元）は起動の分岐（[`EngineHost::boot`]、TASK-319 1/3）が担い、この模擬は使わない。
    #[cfg(feature = "test-hooks")]
    Reload,
    /// 履歴ファイルの読み込み（試験の設定だけ。本文は未検査の文字列で、`open_history` の段 1〜8 が断る）。
    ///
    /// 状態を変える口は `Session::apply` と再読み込みの模擬に加え、開いたときの `Session` の差し替えだけである。
    /// 選んだファイルの読み取りは試験の設定の `test-hooks.js` が行い、この action で届ける。
    #[cfg(feature = "test-hooks")]
    OpenHistory(String),
    /// 試験用の教材への差し替え（試験の設定だけ。TASK-445 2/2）。名前は固定の一覧（[`FixtureName`]）だけ。
    ///
    /// 開始の状態・補完表・導出した値を新しい教材から作り直す。作れなければ何もしない。
    #[cfg(feature = "test-hooks")]
    LoadFixture(FixtureName),
    /// 任意の教材（IR の JSON）への差し替え（試験の設定だけ。TASK-175 2/2）。本文は未検査の文字列で、読めなければ何もしない。
    ///
    /// 版の違う履歴 15 件のうち、開く側の教材が mount の教材と違う行を開くために使う。判定は `load_session` に任せたまま、
    /// 開く側の教材だけを入れ替える。
    #[cfg(feature = "test-hooks")]
    LoadIr(String),
    /// 開く側の版の上書き（試験の設定だけ。TASK-175 2/2）。読めなければ何もしない。
    #[cfg(feature = "test-hooks")]
    OpeningOverride(OpeningOverride),
}

/// 開く側の版の上書き（試験の設定だけ）。`None` の欄は、教材と現行のエンジンから求めた値のまま使う。
///
/// 実在しない別の版のエンジンや、語彙の上限が低い実装を模して、版の違う履歴 15 件の開く側の条件を作る（VER-2）。
/// 配信する設定には存在せず、`open_history` の配信の経路は常に現行の値を使う。
#[cfg(feature = "test-hooks")]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OpeningOverride {
    /// 開く側のエンジンの版。
    pub engine: Option<Version3>,
    /// 開く側が扱える語彙の版の上限。
    pub vocab_max: Option<VocabVersion>,
}

/// 版の軸の固定の名前（snake_case）。試験の期待の表の綴りと一致させ、Debug 名には頼らない。
#[cfg(feature = "test-hooks")]
fn axis_name(axis: VersionAxis) -> &'static str {
    match axis {
        VersionAxis::Engine => "engine",
        VersionAxis::IrFormat => "ir_format",
        VersionAxis::Vocab => "vocab",
        VersionAxis::Content => "content",
        VersionAxis::ContentHash => "content_hash",
        VersionAxis::Refs => "refs",
    }
}

/// 変換して開いたときの違いの軸の名前（`notes` の順）。
#[cfg(feature = "test-hooks")]
fn axes_of(notes: &ConversionNotes) -> Vec<&'static str> {
    notes.diffs().iter().map(|d| axis_name(d.axis)).collect()
}

/// 履歴の読み込みの観察の控え（試験の設定だけ）。結果の種類以外の、差し替えの回数・違いの軸・開いた直後の状態を持つ。
#[cfg(feature = "test-hooks")]
#[derive(Debug, Default)]
struct ImportProbe {
    /// `install_recorded` を呼んだ回数。開かない履歴で実行環境を作り直していないことを数で見る。
    install_count: u32,
    /// 直近の読み込みで変換して開いたときの違いの軸の名前。それ以外は空。
    last_axes: Vec<&'static str>,
    /// 直近に開いた直後（進行の前）の状態の JSON。開いていなければ `None`。
    last_state: Option<String>,
    /// 開く側の版の上書き。
    opening: OpeningOverride,
}

/// 差し替えられる試験用の教材の名前（試験の設定だけ）。未知の名前は復号の時点で断る。
#[cfg(feature = "test-hooks")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FixtureName {
    /// 確認が `answer` の Step を持つ教材（選択肢のボタンの試験）。
    Answer,
    /// 入力方式が `approval` で、対象つきの「直す」の規則を持つ Step の教材（承認のボタンの試験。TASK-447 1/2）。
    Approval,
    /// 入力方式が `approval` で、「直す」の候補と表示名（誤った候補つき）を宣言した Step の教材（TASK-448 1/2）。
    ApprovalCandidates,
    /// 差し戻しの Step の次に、再承認の Step を置いた教材（TASK-448 2/2）。
    ApprovalReapprove,
    /// 複数の種類のビューを Step ごとに宣言する教材（ビューの切り替えの試験。TASK-470 2/2）。
    Views,
    /// 入力方式が `ui_action` の Step を持つ教材（入力方式ごとの入力の口の試験。TASK-450 1/3）。
    UiAction,
    /// `enter` が自分を指して巡回する IR（遷移の上限の試験。TASK-160 1/3）。
    CycleEnterSelf,
    /// `enter` が 2 者で巡回する IR。
    CycleEnter2,
    /// `exit_to` が 2 者で巡回する IR。
    CycleExit2,
    /// 巡回していても 1 入力あたりの遷移が少数の IR（上限に当たらない対照）。
    CycleD07,
    /// 巡回しない `use` の連鎖で、着地がちょうど 1,000 回（通る）。
    Chain1000,
    /// 巡回しない `use` の連鎖で、着地が 1,001 回（止まる）。
    Chain1001,
}

/// `raw` の action で試験用の教材への差し替えを指す固定の接頭辞（試験の設定だけ）。
///
/// 後ろは [`FixtureName`] の名前（`answer`・`approval`・`approval-candidates`・`approval-reapprove`・`views`・`ui-action`・`cycle-enter-self`・`cycle-enter-2`・`cycle-exit-2`・`cycle-d07`・`chain-1000`・`chain-1001`）だけ。`Op` の JSON は `{` か `[` で始まるため衝突しない。
#[cfg(feature = "test-hooks")]
pub const RAW_LOAD_FIXTURE: &str = "load-fixture:";

/// `raw` の action で再読み込みの模擬を指す固定の合図（試験の設定だけ）。
///
/// 完全に一致したときだけ [`HostAction::Reload`] になる。`Op` の JSON としては復号できない形のため、
/// `Op` との衝突は無い（`tests/host_contract.rs` が固定する）。新しい隠し要素は足さず、`raw-trigger` を使う。
#[cfg(feature = "test-hooks")]
pub const RAW_RELOAD: &str = "{\"reload\":{}}";

/// `raw` の action で保存済みの履歴の削除の要求・確定・やめるを指す固定の合図（試験の設定だけ。SAVE-32。TASK-341）。
///
/// 完全一致のときだけ受ける。配信する設定は、枠の契約の 3 つの名前（`delete-history`・`confirm-delete-history`・`cancel-delete-history`）を
/// 空の payload のときだけ復号する（確認の通知の表示は TASK-539 1/2）。この合図は試験の設定の `raw` 経由の別口である。
#[cfg(feature = "test-hooks")]
pub const RAW_DELETE_HISTORY: &str = "{\"delete-history\":{}}";
/// 削除の確定の合図（試験の設定だけ）。
#[cfg(feature = "test-hooks")]
pub const RAW_CONFIRM_DELETE: &str = "{\"confirm-delete-history\":{}}";
/// 削除をやめる合図（試験の設定だけ）。
#[cfg(feature = "test-hooks")]
pub const RAW_CANCEL_DELETE: &str = "{\"cancel-delete-history\":{}}";

/// `raw` の action で履歴ファイルの読み込みを指す固定の接頭辞（試験の設定だけ）。
///
/// 接頭辞が一致したときだけ、後ろの本文を [`HostAction::OpenHistory`] として届ける。`Op` の JSON は `{` か `[` で
/// 始まるため衝突しない。`RuntimeAction`（版つきの契約）は変えず、新しい隠し要素も足さない。
#[cfg(feature = "test-hooks")]
pub const RAW_OPEN_HISTORY: &str = "open-history:";

/// `raw` の action で任意の教材（IR の JSON）への差し替えを指す固定の接頭辞（試験の設定だけ。TASK-175 2/2）。
#[cfg(feature = "test-hooks")]
pub const RAW_LOAD_IR: &str = "load-ir:";

/// `raw` の action で開く側の版の上書きを指す固定の接頭辞（試験の設定だけ。TASK-175 2/2）。
///
/// 後ろは `{"engine": "<x.y.z>" | null, "vocab_max": "<x.y>" | null}`。両方 `null` で解除する。
#[cfg(feature = "test-hooks")]
pub const RAW_OPENING_OVERRIDE: &str = "opening-override:";

/// 開く側の版の上書きの本文を読む。鍵は `engine`・`vocab_max` の 2 つだけで、値は版の文字列か `null`。
/// 未知の鍵・読めない版・大きさや深さの関門を通らない本文は `None`。
#[cfg(feature = "test-hooks")]
fn parse_opening_override(body: &str) -> Option<OpeningOverride> {
    use fandhe_workshop_contract::limits::LoadEntry;
    let value: serde_json::Value =
        fandhe_workshop_core::load_gate::load_json(LoadEntry::History, body.as_bytes()).ok()?;
    let obj = value.as_object()?;
    if obj.keys().any(|k| k != "engine" && k != "vocab_max") {
        return None;
    }
    let field = |name: &str| -> Option<Option<String>> {
        match obj.get(name) {
            None | Some(serde_json::Value::Null) => Some(None),
            Some(serde_json::Value::String(s)) => Some(Some(s.clone())),
            Some(_) => None,
        }
    };
    let engine = match field("engine")? {
        None => None,
        Some(s) => Some(Version3::parse(&s)?),
    };
    let vocab_max = match field("vocab_max")? {
        None => None,
        Some(s) => Some(VocabVersion::parse(&s)?),
    };
    Some(OpeningOverride { engine, vocab_max })
}

/// 履歴ファイルの読み込みの結果（TASK-330 2/2）。理由は固定のコードだけで、ファイルの内容を含めない（SAFE-40）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportOutcome {
    /// 変換なしで開いた。
    Open,
    /// 変換して開いた。
    Converted,
    /// 表示だけ。状態は変えない。
    ViewOnly(LoadReason),
    /// 開かない。状態は変えない。
    Refused(LoadReason),
    /// 開く側の条件（実行環境・開始時の状態・開く側の版）が無く、判定できなかった。状態は変えない。
    Unavailable,
}

impl ImportOutcome {
    /// 結果の種類を表す固定の名前。
    pub fn as_str(self) -> &'static str {
        match self {
            ImportOutcome::Open => "open",
            ImportOutcome::Converted => "converted",
            ImportOutcome::ViewOnly(_) => "view_only",
            ImportOutcome::Refused(_) => "refused",
            ImportOutcome::Unavailable => "unavailable",
        }
    }

    /// 開かなかったときの理由コード。
    pub fn reason(self) -> Option<LoadReason> {
        match self {
            ImportOutcome::ViewOnly(c) | ImportOutcome::Refused(c) => Some(c),
            _ => None,
        }
    }

    /// 状態を差し替えたか。
    pub fn is_loaded(self) -> bool {
        matches!(self, ImportOutcome::Open | ImportOutcome::Converted)
    }
}

/// `Session` から導く表示用の値。`with_session` と読み込みの差し替えが同じ導出を使う。
struct Derived {
    projection: Projection,
    world: World,
    world_consumed: usize,
    judged_texts: BTreeMap<u32, String>,
    command_prefix: Option<String>,
    /// 入力欄の表示（PACK-20）。読めない設定は既定の `Shown` に倒す。
    input_field: InputField,
    /// 左エリアの設定（PACK-22・TASK-481 1/2）。読めない設定は既定（`shown`・`all`）に倒す。
    left_pane: LeftPane,
}

/// 教材の `pack.left_pane` を読む。読めない設定（未知の値・型違い）は既定に倒す（fail-closed）。
/// ビューの種類が 1 つだけの教材は、`view_tabs` の値によらず切り替えを出さない（[`crate::view_select::single_kind`]）。
fn read_left_pane_setting(session: &Session) -> LeftPane {
    let mut pane =
        fandhe_workshop_contract::left_pane::read_left_pane(session.ir().pack.left_pane.as_ref())
            .unwrap_or_default();
    if crate::view_select::single_kind(session.ir()) {
        pane.view_tabs = fandhe_workshop_contract::left_pane::ViewTabs::Hidden;
    }
    pane
}

/// 教材の `pack.profile.input_field` を表示層の型で返す。契約の `Hidden` のときだけ `Hidden` で、
/// 読めない設定・指定なしは既定の `Shown` にする（`DisplaySettings::default` と同じ）。
fn read_input_field(session: &Session) -> InputField {
    match fandhe_workshop_contract::profile::read_profile(session.ir().pack.profile.as_ref()) {
        Ok(p) if p.input_field == InputFieldMode::Hidden => InputField::Hidden,
        _ => InputField::Shown,
    }
}

/// 見るだけで開いた記録の描き方・状態・復習の中身。記録を読めなければ `None`。
/// `bytes` は読み込みの判定（大きさ・入れ子・件数）を通ったもの。
/// - 今の教材でたどり直した結果が記録の写しと一致すれば、たどり直した状態と中身（[`Past::Replayed`]）
/// - 一致しなければ、記録の写しと、そのログだけから組んだ中身（[`Past::Recorded`]。#2406）
fn past_review(
    ir: &Ir,
    initial: &SessionState,
    bytes: &[u8],
) -> Option<(Past, SessionState, Vec<ReviewStep>)> {
    let env = parse_history_json(bytes)
        .and_then(parse_history_envelope)
        .ok()?;
    if let Ok((state, filled)) = verify_envelope_upgrading(ir, initial.clone(), &env) {
        let ops = filled.as_deref().unwrap_or(&env.ops);
        if let Ok(steps) = review_content(ir, initial.clone(), ops) {
            return Some((Past::Replayed, state, steps));
        }
    }
    let steps = recorded_review(&env.snapshot.log);
    Some((Past::Recorded, env.snapshot, steps))
}

/// 左の寄せ先 `slot` を `focus` に置き換え、変わったときだけビュー `kind` の一覧を dirty に積む（#2556）。
fn replace_left_focus(
    slot: &mut BTreeSet<String>,
    kind: ViewKind,
    dirty: &mut Vec<&'static str>,
    focus: BTreeSet<String>,
) {
    if focus == *slot {
        return;
    }
    *slot = focus;
    for name in dirty_list_fields(Some(kind), Some(kind), true) {
        if !dirty.contains(&name) {
            dirty.push(name);
        }
    }
}

/// 2 つの世界状態で値が違う経路の数（片方にだけある経路を含む）。
fn world_diff(a: &World, b: &World, root: Option<&str>) -> usize {
    a.keys()
        .chain(b.keys().filter(|k| !a.contains_key(*k)))
        .filter(|k| is_under(k, root) && a.get(*k) != b.get(*k))
        .count()
}

/// 動きを抑える設定で、処理中の控えの区間を区切るイベントか（EVT-19。#2218 の判断）。区切りでないのは、処理の通常の
/// 進行（受付・進行・達成・遷移・入る・変化など）と、状態を変えない記録（拒否・無視・保存・ヒント・診断・再読み込み）だけ。
/// それ以外（停止・移動・開始・復帰・遷移の上限・省略と、今後足される種類）は既定で区切りに倒す。区切りを含む操作では
/// 控えた区間の要約を捨て、その操作の分だけで作る。呼び出し元は [`EngineHost::step_engine`] と [`left_hold_of`]。
fn ends_hold(e: &Event) -> bool {
    !matches!(
        e,
        Event::Entered { .. }
            | Event::ModuleEntered { .. }
            | Event::ModuleExited { .. }
            | Event::InputReceived { .. }
            | Event::Progress { .. }
            | Event::Judged { .. }
            | Event::Accepted { .. }
            | Event::Achieved { .. }
            | Event::Transitioned { .. }
            | Event::ChapterCompleted { .. }
            | Event::Flag { .. }
            | Event::Changed { .. }
            | Event::CheckpointSaved { .. }
            | Event::Reloaded { .. }
            | Event::HintOpened { .. }
            | Event::Refused { .. }
            | Event::Ignored { .. }
            | Event::Warning { .. }
    )
}

/// ログの `Changed` だけから世界状態を組み立てる。
fn world_of(log: &[Event]) -> World {
    let mut world = World::new();
    replay_changes(&mut world, log);
    world
}

/// 動きを抑える設定で処理中のとき、左が描く処理の前の値を、ログから作る（再読み込み・差し替え・設定の反映の時点。EVT-19）。
/// 処理の始まりは、今の Step の最後の受付（`Accepted`）か入った時点（`Entered`。`wait` の Step）のうち後のもの。
/// 受付なら、その操作の `Changed` は操作の末尾に記録されるので、それより前のログで作ると、処理を始めた操作の前の値になる。
/// 入った時点（`wait` の Step。移動・開始で着いた場合も、最後の進行の達成から続けて入った場合も）は区間の区切りで
/// （#2221 の決定）、入った操作の後（末尾の `Changed` を含む）から控える。区切り（[`ends_hold`]）が後なら、区切りの操作の
/// 後から控える。処理中のまま区切りを越えるのは復帰（`Restored`）と停止（`wait` の Step）で、その後の世界状態から控える
/// （操作の中では、区切りの操作で控えを外して描き、次の操作から控える。[`EngineHost::step_engine`]）。
fn left_hold_of(session: &Session) -> Option<LeftHold> {
    let current = session.state().run.current.as_ref()?;
    session.state().run.busy.as_ref()?;
    let log = session.log();
    let from = hold_from(log, current);
    let before = log.get(..from).unwrap_or_default();
    Some(LeftHold::new(
        &world_of(before),
        &Projection::from_events(before),
        from,
    ))
}

/// 控えの基準のログの位置（[`left_hold_of`] の規則）。操作の切れ目はログに残らないので、入った操作・区切りの操作の
/// 終わりは、後ろに続く `Changed` の終わりで近似する。操作の中で基準を置く [`EngineHost::step_engine`] も同じ関数で
/// 求め、再読み込みの後と同じ値にする（章末の自動保存の `CheckpointSaved` など、`Changed` の後ろに同じ操作で足される
/// 記録は基準に含めない。直後の手動の保存と見分けられないため）。
fn hold_from(log: &[Event], current: &StepUid) -> usize {
    log.iter()
        .rposition(|e| match e {
            Event::Accepted { at } | Event::Entered { at } => at.step == *current,
            e => ends_hold(e),
        })
        .map_or(0, |i| match log.get(i) {
            Some(Event::Accepted { .. }) => i,
            // `wait` の Step に入った操作と区切りの操作（復帰は `Restored` と、末尾の `Changed` だけ）の後から。
            _ => {
                i + 1
                    + log
                        .get(i + 1..)
                        .unwrap_or_default()
                        .iter()
                        .take_while(|e| matches!(e, Event::Changed { .. }))
                        .count()
            }
        })
}

/// ログ全体から表示用の値を導く。
fn derive(session: &Session) -> Derived {
    let projection = Projection::from_events(session.log());
    let world = world_of(session.log());
    let mut judged_texts = BTreeMap::new();
    restore_judged_texts(&mut judged_texts, session);
    let command_prefix =
        fandhe_workshop_contract::profile::read_profile(session.ir().pack.profile.as_ref())
            .ok()
            .map(|p| p.command_prefix);
    Derived {
        projection,
        world,
        world_consumed: session.log().len(),
        judged_texts,
        command_prefix,
        input_field: read_input_field(session),
        left_pane: read_left_pane_setting(session),
    }
}

/// 次の進行の宛先の通知先。`apply_engine` の後に、次に届けるべき進行（無ければ `None`）と、間隔を待たないか（早送りが入。SHELL-24）を渡す。
///
/// glue が `set_timeout` の予約に使う。第 2 引数が真なら遅延 0 で予約する（間隔の値は決めない。EVT-17・D-113）。
/// ホストは予約の状態を持たず、重複の抑止も glue が受け持つ。
pub type TickRequest = Box<dyn Fn(Option<TickAddr>, bool)>;

/// 下書きの書き戻しの要求の通知先。送信で下書きを空にしたとき、`update` の中から呼ばれる。
/// 拒否の後に下書きの全体を選択状態にする要求（`set_draft_select_request`）の通知先にも同じ型を使う。
///
/// glue が `<textarea>` の値の同期・選択（タイマー経由）に使う。通知先は Runtime にも App にも触れてはならない（再入になる）。
pub type DraftSyncRequest = Box<dyn Fn()>;

/// 復習画面の開閉のボタンへフォーカスを移す要求の通知先。引数は、章の終わりのボタンへ移すか（`false` は上部）。
pub type ReviewFocusRequest = Box<dyn Fn(bool)>;

/// 変更のたびに履歴の値を保存先へ書く口（SAVE-10。TASK-323 1/2）。引数は `history_to_save` の値で、結果は書けたかどうか。
///
/// 実体は `persist` が mount の前に注入する（保留と保存先を持つのは `persist` だけ）。書けなかった値は注入側が保留に残す。
/// 値・鍵の文字列は結果に含めない（`StorageError` は種類だけ）。`Runtime` にも `App` にも触れてはならない（再入になる）。
pub type HistorySaver = Box<dyn Fn(&str) -> Result<(), StorageError>>;

/// 保存済みの履歴を読む口（「この入力を残さない」の読み直し用。SAFE-28）。`persist::boot_and_mount` が結ぶ。
///
/// 起動の読み取り（`persist::read`）と同じ値を返す。読めなかったときは `Err` で、ホストは新しく始めて保存を止める（fail-closed）。
/// `Runtime` にも `App` にも触れてはならない（再入になる）。
pub type SavedReader = Box<dyn Fn() -> Result<Option<String>, StorageError>>;

/// 保存済みの履歴の削除の口（SAVE-32。TASK-341）。`persist::boot_and_mount` が結ぶ。
///
/// 対象の教材と配信の区間は結ぶ側が閉じ込めており、ホストは対象を指定できない。引数は頼んだときの世代で、全 delete の確定の後に
/// 結ぶ側が `HostAction::DeleteResult(世代, 件数か失敗の種類)` を配送のタイマーで届ける（コールバックからホストへは触れない）。
/// `Runtime` にも `App` にも触れてはならない（再入になる）。
pub type HistoryDeleter = Box<dyn Fn(u64)>;

/// 壊れた履歴を捨てる口（「保存された履歴を捨てて始める」。SAVE-21・TASK-333 2/2）。`persist::boot_and_mount` が結ぶ。
///
/// 消すのは結ぶ側が閉じ込めた今の鍵 1 つだけ（配信先・教材・開始点）で、ホストは対象を指定できない。教材の全開始点を消す
/// `HistoryDeleter`（SAVE-32）とは別の口である。同期に結果を返す。`Runtime` にも `App` にも触れてはならない（再入になる）。
pub type HistoryDiscarder = Box<dyn Fn() -> Result<(), StorageError>>;

/// 保存先の実データの取り直しを頼む口（「この入力を残さない」。SAFE-28）。`persist::boot_and_mount` が結ぶ。
///
/// IndexedDB は取得の完了が非同期で、保存先の写しは他のタブの保存や自タブの書き込みの失敗を反映していない。呼ぶと取り直しを始め、
/// 完了したら `secret-discard-read` を配送する。ホストは届くまで読み直さない。未設定なら、`SavedReader` をその場で読む。
pub type SavedRefresh = Box<dyn Fn(u64)>;

/// 非同期の保存の失敗（IndexedDB。SAVE-11）を読む口。読み取り専用で、`update` のたびに引かれる。
///
/// IndexedDB の確定は後から届き、そのコールバックからホストへは触れない（`state_paths`）。そのため実体（`persist`）は失敗の種類を
/// 保存先に残し、ホストがこの口で引く。`Runtime` にも `App` にも触れてはならない（再入になる）。
pub type SaveFailureProbe = Box<dyn Fn() -> Option<StorageError>>;

/// このタブが古いタブ（起動番号の照合で追い越された）かを読む口（SAVE-13・D-56）。読み取り専用で、`update` のたびに引かれる。
///
/// 実体（`persist`）は `BootGuard` が覚えた真偽を返すだけで、保存領域は読まない。
/// `Runtime` にも `App` にも触れてはならない（再入になる）。
pub type StaleProbe = Box<dyn Fn() -> bool>;

/// 自前の変換中の印（compositionstart〜compositionend）を読む口（JUDGE-14・JUDGE-16。TASK-276）。読み取り専用。
///
/// 実体は glue の `is_composing` で、Enter の判定（glue）と Esc の判定（`HostAction::Input(HelloAction::Esc)`）が
/// `key_field_state` 経由で同じ印を使う。Esc は上流が Component の action として届けるため、glue が介在できない。
/// `Runtime` にも `App` にも触れてはならない（再入になる）。
pub type ComposingProbe = Box<dyn Fn() -> bool>;

/// 書き出しのバイト列からダウンロード用の URL を作る口（TASK-531 1/2）。未設定・作れないときは `None`（リンクを出さない）。
///
/// ホストは native でも試験するため `web_sys` に触れず、wasm 側（`glue`）が `history_download::object_url` を包んで結ぶ。
pub type ExportUrlMaker = Box<dyn Fn(&[u8]) -> Option<ExportLink>>;

/// 作った書き出しの URL と、その破棄の責務を持つ値（drop で破棄する）。
pub struct ExportLink {
    /// `blob:` URL。
    pub url: String,
    /// drop で URL を破棄する値（wasm では `ExportUrl`）。ホストは中身を読まず、リンクを外すときに捨てる。
    pub guard: Box<dyn std::any::Any>,
}

/// 送信の後に下書きを残すか。エンジンが拒否したときだけ残す（TERM-1・JUDGE-5）。
///
/// 問い返しの後は空にし、拒否の後は下書きを選択状態で残すと 2026-10-21 に確定した（D-67。JUDGE-27・TERM-22）。
/// 拒否でなければ空にする（問い返しは拒否に数えない）。問い返しの後に空になることは、試験 `clarify_draft` と
/// ブラウザ試験 `clarify-draft` が固定する（TASK-284 1/2）。拒否の後の選択状態は `selects_draft` が決める（TASK-284 2/2）。
pub(crate) fn keeps_draft(rejected: bool) -> bool {
    rejected
}

/// 送信の後に、残した下書きの全体を選択状態にするか。エンジンが拒否したときだけ選ぶ（D-67。JUDGE-27・TERM-22）。
///
/// 選ぶと、続けて打った文字が下書きの後ろに連結されず、下書きを置き換える。問い返し・受け付けでは選ばない
/// （問い返しの後は空、受け付けの後も空）。接頭辞を読めずに残した下書きは拒否ではないので選ばない。
pub(crate) fn selects_draft(rejected: bool) -> bool {
    rejected
}

/// 起動の結果の種類（TASK-319 1/3）。保存済みの履歴の中身は含めない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BootKind {
    /// 新しく始めた（保存済みの履歴が無い、または未操作）。世代は上がらない。
    Fresh,
    /// 保存済みの履歴を開いて復元した（世代 +1）。
    Restored,
    /// 保存済みの履歴を開かなかった。初期状態で始め、保存は止める。
    NotOpened,
    /// 実行環境が無く、何もしなかった。
    NoSession,
}

impl BootKind {
    /// 固定の名前。
    pub fn as_str(self) -> &'static str {
        match self {
            BootKind::Fresh => "fresh",
            BootKind::Restored => "restored",
            BootKind::NotOpened => "not_opened",
            BootKind::NoSession => "no_session",
        }
    }
}

/// 構築の拒否の理由。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostError {
    /// 部品の field 名がホスト自身の field と衝突した。
    FieldCollision(&'static str),
}

impl fmt::Display for HostError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HostError::FieldCollision(n) => write!(f, "field collides with the host: {n}"),
        }
    }
}

impl std::error::Error for HostError {}

/// mount するホスト。
pub struct EngineHost {
    /// 部品が読む値。
    model: HostModel,
    /// 表示部品の登録簿。
    registry: PartRegistry<HostModel>,
    /// 既存の入力欄。
    input: HelloView,
    /// 960px 未満で見せる領域（TASK-517 2/2）。表示の状態で、履歴・保存先には書かず、Step が変わっても捨てない。
    pane: PaneTab,
    /// 見えていない間に変化があったタブ（SHELL-5）。タブを選ぶと消す。表示の状態で、履歴・保存先には書かない。
    pane_changed: Vec<PaneTab>,
    /// 今の action で履歴を差し替えたか（SHELL-5 の前後の比較を飛ばす。`update` が毎回下ろす）。
    pane_baseline_reset: bool,
    /// 画面の幅が 960px 以上か（#2214）。`app.js` が開いた時点と変化のたびに届ける値で、届くまでは狭い側（`false`）。
    /// web は幅を読まない（BUILD-6）。表示の状態で、履歴・保存先には書かない。
    wide: bool,
    /// 変換して開いた通知（`shell-notice`。TASK-535 1/2。SHELL-20）を出すか。表示の状態で、`ops`・履歴・保存先には書かない。
    /// 実行環境の差し替え（`install_recorded`）で一度消し、変換して開いたときだけ立て直す。
    version_notice: bool,
    /// 受け口を許す実行環境の設定（TASK-191 1/2。EXT-10・D-53）。合成の根だけが組み立てる。既定は空（無効）で、
    /// action・URL・IR・履歴のどこからも変えられず、`ops`・履歴・保存先には書かない。
    receptors: ReceptorSettings,
    /// 受け口への受講者の同意。表示の状態と同じく保存せず、実行環境の差し替え（`install_recorded`）で未同意に戻す。
    consent: LearnerConsent,
    /// Chrome 以外のブラウザへの案内（SHELL-30・D-74。TASK-544）を出すか。表示の状態で、履歴・保存先（履歴の鍵）には書かない。
    /// 実行環境の差し替えでは消さない（ブラウザは変わらないため）。閉じた記録は `browser_store` に書く。
    browser_notice: bool,
    /// 閉じた記録の書き先（`browser_notice::BROWSER_NOTICE_KEY`）。未設定（native の試験など）なら書かない。
    browser_store: Option<Box<dyn SyncKv>>,
    /// 開かない履歴の理由の通知（`shell-notice`。TASK-176 2/2。VER-8・SHELL-16）。表示の状態で、`ops`・履歴・保存先には書かず、控えのバイト列も持たない。
    /// 読み込みで開かなかったとき、または起動時の復元が版の判定の段で開かなかったときに立つ。開ける履歴に替えると消える。
    refused_notice: Option<RefusedNotice>,
    /// 起動時に保存済みの履歴が壊れていた理由（SAVE-21・SHELL-17。TASK-333 1/2）。表示の状態で、`ops`・履歴・保存先には書かない。値は閉じた列挙だけで、履歴由来の文字列は持たない。
    /// `restore_from_saved` が毎回決め直し、`install_recorded` では消さない（読み込みで開ける履歴に替えても保存は止まったままなので、手がかりを隠さない）。
    /// 閉じる操作は無い。消えるのは、保存済みの履歴を消したとき（`restart_from(None)`）と、「捨てて始める」（`discard_and_start`。TASK-333 2/2）である。
    boot_corrupt: Option<LoadReason>,
    /// チェックポイントの復帰ボタンのページ（新しい側が 0。FEND-22）。表示の状態で、履歴・保存先には書かない。ページ数を超える値は提示の導出で丸める。
    checkpoint_page: usize,
    /// `live-response` の応答の通し番号と文（A11Y-6。TASK-370 1/2）。表示の状態で、`ops`・履歴・保存先には書かない。履歴の差し替えで初期値に戻す。
    live_response: (u64, String),
    /// `live-left` の文（A11Y-8。TASK-370 2/2）。表示の状態で、`ops`・履歴・保存先には書かない。履歴の差し替えで空に戻す。
    live_left: String,
    /// `live_left` の元になった（対象の Step, 番号なしの文）。文が同じでも Step が違えば別の通知にするための比較用。
    live_left_key: (Option<String>, String),
    /// `live_left` の通し番号。非空の文を積むたびに 1 進める。
    live_left_seq: u64,
    /// 早送りが入か（SHELL-24。TASK-540 1/2）。表示の状態で、`ops`・履歴・保存先には書かない（D-54）。初期値は教材の
    /// `pack.fast_forward`（省略は切。SHELL-25・SESS-3）で、教材を受けて作るとき（`with_session_at`）だけ決める。
    /// 履歴の差し替え・「捨てて始める」でも戻さない（読み込み直すと初期値に戻る）。入の間は今の宛先の進行が届くと `fast_forward_engine` が区切りまで続けて適用する。
    fast_forward: bool,
    /// 直近の `update` で変わった field。
    dirty: Vec<&'static str>,
    /// 次の進行の宛先の通知先。未設定（native の試験など）なら通知しない。
    tick_request: Option<TickRequest>,
    /// 履歴の差し替えのとき、これまでの進行のタイマーを無効にさせる通知先（表示側が登録する）。
    tick_reset: Option<Box<dyn Fn()>>,
    /// 下書きの書き戻しの通知先。未設定なら通知しない。
    draft_sync_request: Option<DraftSyncRequest>,
    /// 拒否の後に下書きの全体を選択状態にする要求の通知先。未設定なら通知しない（D-67）。
    draft_select_request: Option<DraftSyncRequest>,
    /// 拒否で残した下書きが、まだ選択されるべき状態にある印。下書きが変わる・次の送信が来ると下りる。
    /// 打鍵がタイマーより先に届いたとき、glue が打った文字を消す全選択をしないための印である。
    draft_select_pending: bool,
    /// キーで選んだタブへフォーカスを移す要求の通知先。未設定なら通知しない（`a11y::tab_key_target` の契約）。
    pane_focus_request: Option<DraftSyncRequest>,
    /// Step に入ったとき、右の主操作へフォーカスを移す要求の通知先。未設定なら通知しない（TASK-379 の決定。TASK-457）。
    step_focus_request: Option<DraftSyncRequest>,
    /// 処理が終わる（停止と早送りが見えなくなる）ことの通知先。未設定なら通知しない（版 8）。
    busy_end_request: Option<DraftSyncRequest>,
    /// 復習画面の開閉で、開閉のボタンへフォーカスを移す要求の通知先。未設定なら通知しない。
    review_focus_request: Option<ReviewFocusRequest>,
    /// この `update` の中で Step に入ったか（`step_engine` と `install_recorded` が立てる。spec の D-119）。
    step_entered: bool,
    /// 履歴が変わったときの通知先（変更の後の遅延保存。TASK-318）。未設定なら通知しない。
    save_request: Option<DraftSyncRequest>,
    /// 即時の保存が済んだとき、予約済みの遅延保存を無効にさせる通知先（TASK-318）。未設定なら通知しない。
    save_cancel: Option<DraftSyncRequest>,
    /// この `update` で履歴（op の列・下書きの記録）が変わった印。`update` の末尾で通知して下ろす。
    history_changed: bool,
    /// 変更のたびの保存の口。未設定（native の試験など）なら保存を試さない。
    history_saver: Option<HistorySaver>,
    /// 保存済みの履歴を読む口（「この入力を残さない」の読み直し。SAFE-28）。未設定なら保存済みの履歴が無いものとして読み直す。
    saved_reader: Option<SavedReader>,
    /// 保存済みの履歴の削除の口（SAVE-32）。未設定なら削除は失敗として扱う（fail-closed）。
    history_deleter: Option<HistoryDeleter>,
    /// 壊れた履歴を捨てる口（SAVE-21）。未設定でも、押下は新しく始めて保存を再開する。
    history_discarder: Option<HistoryDiscarder>,
    /// 削除の確認待ちの印（SHELL-38）。表示の状態だけで、履歴・保存先には書かない。確定はこの印があるときだけ行う。
    delete_pending: bool,
    /// 直近の削除の確定が失敗したことの表示（SHELL-38。確認の項目に失敗の文を足し、再試行を促す）。表示の状態で、履歴・保存先には書かない。
    delete_failed: bool,
    /// 削除を頼んで完了を待っている印。連打で削除を重ねない。完了（`DeleteResult`）でだけ解く。
    delete_inflight: bool,
    /// 削除の要求の世代。履歴の差し替えで進め、差し替え前に頼んだ削除の完了で画面を作り直さないために使う。
    delete_gen: u64,
    /// 実際に口へ頼んだ削除の世代。完了の突き合わせに使う。差し替えで進めないので、実処理の完了まで保存の停止を保てる（SAVE-32）。
    delete_issued_gen: u64,
    /// 直近の削除の結果（試験の設定の観察用。鍵・値は持たない）。
    #[cfg(feature = "test-hooks")]
    last_delete: Option<Result<usize, StorageError>>,
    /// 直近の「捨てて始める」で口が返した結果（試験の設定の観察用。鍵・値は持たない）。
    #[cfg(feature = "test-hooks")]
    last_discard: Option<Result<(), StorageError>>,
    /// 保存先の取り直しを頼む口。未設定ならその場で読み直す。
    saved_refresh: Option<SavedRefresh>,
    /// 取り直しを頼んで、完了を待っている印。完了（`SecretDiscardRead`）でだけ読み直しを行う。
    discard_pending: bool,
    /// 取り直しの要求の世代。「このまま保存する」・履歴の差し替えで進め、古い要求の完了を捨てる（SAFE-28）。
    discard_gen: u64,
    /// 「このまま保存する」で確認済みにした検出（形と指紋だけ。値は持たない）。このページの実行中だけ持ち、保存先にも履歴にも書かない。
    /// 起動時に保存済みの値から種を入れない（旧いエンジンが書いた値・読み込んだ履歴を黙って確認済みにしないため）。差し替え・読み直しで空にする。
    secret_acknowledged: Vec<Finding>,
    /// 非同期の保存の失敗を読む口（SAVE-11）。未設定なら同期の保存の結果だけで表示を決める。
    save_failure_probe: Option<SaveFailureProbe>,
    /// 古いタブかを読む口（SAVE-13）。未設定なら通知は出ない。
    stale_probe: Option<StaleProbe>,
    composing_probe: Option<ComposingProbe>,
    /// 直近の同期の保存（saver）の失敗。表示は「これ、無ければ probe の値」で決める。
    sync_save_failure: Option<StorageError>,
    /// 即時の保存の世代。遅延保存の結果は、書き込んだ時点の世代が今と一致するときだけ反映する。
    save_epoch: u64,
    /// 今の `update` で状態を変えた（ログが伸びた）印。`update` の末尾で 1 回だけ保存を試して下ろす。
    /// 下書きだけの変更では立てない（打鍵ごとに履歴の全体を書く費用を避ける。下書きは離れる直前に書く）。
    save_due: bool,
    /// 保存済みの履歴が無い状態で起動した（`boot` が `Fresh`）印。本番でも使う（`boot_kind` は試験の設定だけ）。
    fresh_start: bool,
    /// 初回の保存時の案内を 1 度出した印（SAVE-29）。
    first_save_hinted: bool,
    /// 操作プロファイルのコマンド接頭辞。session が無い・読めないときは `None`（送信をエンジンへ送らない）。
    command_prefix: Option<String>,
    /// 開始時の状態の控え。履歴ファイルを適用し直す出発点になる。session が無ければ `None`。
    ///
    /// 【推論】`Control::Begin` と `start` からの初期状態の構築（TASK-217・TASK-294）が入るまでは、
    /// 組み立て時の状態を出発点にする。
    initial: Option<SessionState>,
    /// 復習画面の中身。開いた時点で 1 回だけ導き、閉じている間は `None`。
    review: Option<Result<Vec<ReviewStep>, ReplayError>>,
    /// 見るだけで開いた記録の描き方と状態（[`past_review`]）。復習の中身を描くためだけに持ち、`Session` にしない（#1111）。
    past_state: Option<(Past, SessionState)>,
    /// 見るだけで開いた記録の旧版の URL（[`old_version_href`]）。復習を開いたときに求め、閉じると消す（REVIEW-8）。
    old_version: Option<String>,
    /// 配信の区間（D-56）。旧版の URL の根に使う。未設定（native の試験など）なら旧版のリンクを出さない。
    delivery: Option<DeliveryScope>,
    /// 復習画面を章の終わりのボタンで開いたか。
    review_from_chapter_end: bool,
    /// 直近に `ops` へ記録した下書き。入力欄の値がこれと違うときだけ、下書きを記録する（未操作の入力欄は記録しない）。
    draft_recorded: String,
    /// 保存を止める印。起動時に保存済みの履歴を開けなかった（上書きすると失う）、または読めなかったときに立てる（fail-closed）。
    save_blocked: bool,
    /// 表示だけで開いた履歴のバイト列の控え（VER-8・TASK-176 1/2）。書き出しが読み込んだバイト列そのものを返すための値で、
    /// 保存先へは書かず、ログ・結果にも出さない（履歴は受講者のデータである）。`model.view_only` と同時に入り、同時に消える。
    view_only_bytes: Option<Vec<u8>>,
    /// 表示だけで開いた履歴のバイト列に未送信の下書きが入るか（TASK-329）。`enter_view_only` で 1 回だけ求め、控えと同時に消える。
    view_only_has_draft: bool,
    /// 書き出しの URL を作る口（TASK-531 1/2）。未設定ならリンクを出さない（fail-closed）。
    export_url_maker: Option<ExportUrlMaker>,
    /// 書き出しの結果（リンクか文。`export_result` の元）。表示の状態で、履歴・保存先には書かない。履歴が変わる・差し替わると外す。
    export_result: Option<ExportShown>,
    /// 教材（IR）を読めなかった理由コード（VER-13。固定の ASCII だけで、入力値・ID を含めない）。
    ///
    /// 起動で断ったホスト（[`EngineHost::refused`]）は session が無く、`view` がこのコードの通知だけを描く。
    /// 起動後の `load-ir:` で読めなかったときは、session を差し替えずにコードだけを控える（試験の設定だけ）。
    ir_refusal: Option<&'static str>,
    /// 起動の結果の種類（試験用の口が読む）。`boot` を呼ばなかったときは `None`。
    #[cfg(feature = "test-hooks")]
    boot_kind: Option<BootKind>,
    /// 直近の読み込みの結果（試験用の口が読む）。
    #[cfg(feature = "test-hooks")]
    last_import: Option<ImportOutcome>,
    /// 読み込みの観察の控え（試験用の口が読む）。
    #[cfg(feature = "test-hooks")]
    probe: ImportProbe,
    /// 補完の action を受け取った回数（試験用の口が読む）。
    #[cfg(feature = "test-hooks")]
    complete_count: u32,
    /// 上流から届いた下書きの配送（`SetDraft`）の回数（試験用）。変換中の延期と確定値が 1 回だけ届くことを数える（FEND-10）。
    #[cfg(feature = "test-hooks")]
    draft_set_count: u32,
}

impl fmt::Debug for EngineHost {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EngineHost")
            .field("model", &self.model)
            .field("parts", &self.registry.len())
            .finish_non_exhaustive()
    }
}

impl Default for EngineHost {
    fn default() -> Self {
        Self::new()
    }
}

impl EngineHost {
    /// IR なし・標準の登録簿（3 つの表示）のホストを作る。未読込のときの部品は空の表示になる。
    /// ブラウザでの IR の取得は後続のタスクが足す。
    pub fn new() -> Self {
        Self {
            model: HostModel {
                recorded: None,
                projection: Projection::new(),
                world: World::new(),
                world_consumed: 0,
                left_pane: LeftPane::default(),
                judged_texts: BTreeMap::new(),
                view_choice: None,
                done: None,
                show_before: false,
                left_focus: BTreeSet::new(),
                save_failure: None,
                export_hint: None,
                secret_warning: Vec::new(),
                stale_tab: false,
                reduced_motion: false,
                left_hold: None,
                view_only: None,
            },
            registry: standard_registry(),
            input: HelloView::new(),
            pane: PaneTab::Ops,
            pane_changed: Vec::new(),
            pane_baseline_reset: false,
            wide: false,
            version_notice: false,
            receptors: ReceptorSettings::default(),
            consent: LearnerConsent::default(),
            browser_notice: false,
            browser_store: None,
            refused_notice: None,
            boot_corrupt: None,
            checkpoint_page: 0,
            live_response: (0, String::new()),
            live_left: String::new(),
            live_left_key: (None, String::new()),
            live_left_seq: 0,
            fast_forward: false,
            dirty: Vec::new(),
            tick_request: None,
            tick_reset: None,
            draft_sync_request: None,
            draft_select_request: None,
            draft_select_pending: false,
            pane_focus_request: None,
            step_focus_request: None,
            busy_end_request: None,
            review_focus_request: None,
            step_entered: false,
            save_request: None,
            save_cancel: None,
            history_changed: false,
            history_saver: None,
            saved_reader: None,
            history_deleter: None,
            history_discarder: None,
            delete_pending: false,
            delete_failed: false,
            delete_inflight: false,
            delete_gen: 0,
            delete_issued_gen: 0,
            #[cfg(feature = "test-hooks")]
            last_delete: None,
            #[cfg(feature = "test-hooks")]
            last_discard: None,
            saved_refresh: None,
            discard_pending: false,
            discard_gen: 0,
            secret_acknowledged: Vec::new(),
            save_failure_probe: None,
            stale_probe: None,
            composing_probe: None,
            sync_save_failure: None,
            save_epoch: 0,
            save_due: false,
            fresh_start: false,
            first_save_hinted: false,
            command_prefix: None,
            initial: None,
            review: None,
            past_state: None,
            old_version: None,
            delivery: None,
            review_from_chapter_end: false,
            draft_recorded: String::new(),
            save_blocked: false,
            view_only_bytes: None,
            view_only_has_draft: false,
            export_url_maker: None,
            export_result: None,
            ir_refusal: None,
            #[cfg(feature = "test-hooks")]
            boot_kind: None,
            #[cfg(feature = "test-hooks")]
            last_import: None,
            #[cfg(feature = "test-hooks")]
            probe: ImportProbe::default(),
            #[cfg(feature = "test-hooks")]
            complete_count: 0,
            #[cfg(feature = "test-hooks")]
            draft_set_count: 0,
        }
    }

    /// 教材（IR）を読めなかったホストを作る（旧いエンジンが新しい教材を断る場面。VER-13）。
    ///
    /// [`EngineHost::new`] と同じ空の状態に、理由コード（`IrLoadError::reason_code`）だけを入れる。
    /// session が無いので `history_key` は `None` になり、保存先を開かず、何も書かない（fail-closed）。
    /// `view` は教材を描かず、通知欄の `pack-unloadable` 項目だけを描く。
    pub fn refused(err: &IrLoadError) -> Self {
        let mut host = Self::new();
        host.ir_refusal = Some(err.reason_code());
        host
    }

    /// 直接リンクの開始点の指定（`?start=`）を断ったホストを作る（TASK-109 1/2。DLV-9・SAFE-33）。
    ///
    /// [`EngineHost::refused`] と同じく session なしで、理由コード（固定の ASCII。入力値は持たない）だけを入れる。
    /// `history_key` は `None` になり、保存先を開かず何も書かない（保存済みの履歴を壊さない）。
    pub fn refused_start(refusal: crate::start_select::StartRefusal) -> Self {
        let mut host = Self::new();
        host.ir_refusal = Some(refusal.reason_code());
        host
    }

    /// 教材が見つからないホストを作る（`./ir/main.json` の取得が 404。SHELL-32・D-74）。
    ///
    /// [`EngineHost::refused_start`] と同じく session なしで、固定の理由コードだけを入れる。保存先を開かず何も書かない。
    pub fn refused_not_found() -> Self {
        let mut host = Self::new();
        host.ir_refusal = Some(crate::start_select::IR_NOT_FOUND_CODE);
        host
    }

    /// 教材を読めなかった理由コード。読めた・断っていないときは `None`。
    pub fn ir_refusal(&self) -> Option<&'static str> {
        self.ir_refusal
    }

    /// 実行環境と登録簿からホストを作る。登録簿の field がホスト自身の field と衝突したら拒否する。
    ///
    /// # Errors
    ///
    /// 部品の field 名が入力欄の field と同じなら [`HostError::FieldCollision`]。
    pub fn with_session(
        session: Session,
        registry: PartRegistry<HostModel>,
    ) -> Result<Self, HostError> {
        let start = RecordedSession::first_start(session.ir());
        Self::with_session_at(session, registry, start)
    }

    /// [`EngineHost::with_session`] の開始点を、教材の先頭でなく呼び出し側が選んだ ID にしたもの（直接リンク。TASK-109 1/2）。
    ///
    /// `start` は記録の開始点と、保存先の鍵・起動の分岐が使う開始点になる。選ぶ規則は `start_select::select_start`。
    ///
    /// # Errors
    ///
    /// [`EngineHost::with_session`] と同じ。
    pub fn with_session_at(
        session: Session,
        registry: PartRegistry<HostModel>,
        start: String,
    ) -> Result<Self, HostError> {
        if let Some(f) = registry.fields().find(|f| {
            HELLO_FIELDS.contains(&f.name)
                || f.name == PANE_TABS_FIELD.name
                || f.name == PANE_ROLE_FIELD.name
                || PANE_LABELLEDBY_FIELDS.iter().any(|p| p.name == f.name)
                || f.name == SHELL_NOTICES_FIELD.name
                || f.name == NEXT_CHAPTER_FIELD.name
                || f.name == CHECKPOINT_OPS_FIELD.name
                || f.name == CHECKPOINT_LIST_FIELD.name
                || f.name == MENU_REVIEW_FIELD.name
                || f.name == HINT_OPS_FIELD.name
                || f.name == FAST_FORWARD_FIELD.name
                || f.name == TOP_PLACE_FIELD.name
                || f.name == REVIEW_SCREEN_FIELD.name
                || f.name == STEP_BODY_FIELD.name
                || f.name == EXPORT_RESULT_FIELD.name
                || f.name == HISTORY_DELETE_FIELD.name
                || f.name == LIVE_RESPONSE_FIELD.name
                || f.name == LIVE_LEFT_FIELD.name
        }) {
            return Err(HostError::FieldCollision(f.name));
        }
        let mut input = HelloView::new();
        input.set_command_table(candidates::command_table(session.ir()));
        let initial = Some(session.state().clone());
        let fast_forward = session.ir().pack.fast_forward;
        let d = derive(&session);
        input.set_input_field(d.input_field);
        Ok(Self {
            model: HostModel {
                recorded: Some(RecordedSession::new(session, start)),
                projection: d.projection,
                world: d.world,
                world_consumed: d.world_consumed,
                left_pane: d.left_pane,
                judged_texts: d.judged_texts,
                view_choice: None,
                done: None,
                show_before: false,
                left_focus: BTreeSet::new(),
                save_failure: None,
                export_hint: None,
                secret_warning: Vec::new(),
                stale_tab: false,
                reduced_motion: false,
                left_hold: None,
                view_only: None,
            },
            registry,
            input,
            pane: PaneTab::Ops,
            pane_changed: Vec::new(),
            pane_baseline_reset: false,
            wide: false,
            version_notice: false,
            receptors: ReceptorSettings::default(),
            consent: LearnerConsent::default(),
            browser_notice: false,
            browser_store: None,
            refused_notice: None,
            boot_corrupt: None,
            checkpoint_page: 0,
            live_response: (0, String::new()),
            live_left: String::new(),
            live_left_key: (None, String::new()),
            live_left_seq: 0,
            fast_forward,
            dirty: Vec::new(),
            tick_request: None,
            tick_reset: None,
            draft_sync_request: None,
            draft_select_request: None,
            draft_select_pending: false,
            pane_focus_request: None,
            step_focus_request: None,
            busy_end_request: None,
            review_focus_request: None,
            step_entered: false,
            save_request: None,
            save_cancel: None,
            history_changed: false,
            history_saver: None,
            saved_reader: None,
            history_deleter: None,
            history_discarder: None,
            delete_pending: false,
            delete_failed: false,
            delete_inflight: false,
            delete_gen: 0,
            delete_issued_gen: 0,
            #[cfg(feature = "test-hooks")]
            last_delete: None,
            #[cfg(feature = "test-hooks")]
            last_discard: None,
            saved_refresh: None,
            discard_pending: false,
            discard_gen: 0,
            secret_acknowledged: Vec::new(),
            save_failure_probe: None,
            stale_probe: None,
            composing_probe: None,
            sync_save_failure: None,
            save_epoch: 0,
            save_due: false,
            fresh_start: false,
            first_save_hinted: false,
            command_prefix: d.command_prefix,
            initial,
            review: None,
            past_state: None,
            old_version: None,
            delivery: None,
            review_from_chapter_end: false,
            draft_recorded: String::new(),
            save_blocked: false,
            view_only_bytes: None,
            view_only_has_draft: false,
            export_url_maker: None,
            export_result: None,
            ir_refusal: None,
            #[cfg(feature = "test-hooks")]
            boot_kind: None,
            #[cfg(feature = "test-hooks")]
            last_import: None,
            #[cfg(feature = "test-hooks")]
            probe: ImportProbe::default(),
            #[cfg(feature = "test-hooks")]
            complete_count: 0,
            #[cfg(feature = "test-hooks")]
            draft_set_count: 0,
        })
    }

    /// 教材からホストを作る。`Session::new` を包むだけである。
    ///
    /// # Errors
    ///
    /// [`EngineHost::with_session`] と同じ。
    pub fn with_ir(ir: Ir, registry: PartRegistry<HostModel>) -> Result<Self, HostError> {
        Self::with_session(Session::new(ir), registry)
    }

    /// `persist::mount_with_history` が mount するホスト（配信する設定）。
    ///
    /// `ir` は `static/app.js` が固定の `./ir/main.json` から取得して渡したバイト列で、同梱の印（meta）が無い配信物では `None`
    /// （[`EngineHost::new`] と同じ。IR を持たない）。`Some` なら `start_select::open_bundled_ir` で開き、読めない・開始点を選べない
    /// ときは session なしの断りのホスト（`refused`・`refused_start`）に倒す（fail-closed。VER-13・DLV-9）。
    ///
    /// 試験の設定（`test-hooks`）では代わりに [`EngineHost::for_mount_with`] が、試験データの教材（既定は
    /// `min-3step.json`）と開始直後の状態を埋め込んで読み込み、3 つの表示が動く状態から始める。
    /// 読み込みに失敗したら session なしに倒す（ブラウザ試験が `irLoaded: true` を必須にするため、失敗は試験で検出される）。
    #[cfg(not(feature = "test-hooks"))]
    pub(crate) fn for_mount(ir: Option<&[u8]>, ir_not_found: bool, start: Option<&str>) -> Self {
        use crate::start_select::{open_fetched_ir, BundledIrRefusal, FetchedIr};
        let Some(bytes) = ir else {
            return Self::new();
        };
        // 404 は本文より先に判定する（SHELL-32・D-74）。
        let fetched = if ir_not_found {
            FetchedIr::NotFound
        } else {
            FetchedIr::Body(bytes)
        };
        match open_fetched_ir(fetched, start) {
            Ok((session, start_id)) => {
                Self::with_session_at(session, standard_registry(), start_id)
                    .unwrap_or_else(|_| Self::new())
            }
            Err(BundledIrRefusal::NotFound) => Self::refused_not_found(),
            Err(BundledIrRefusal::Load(err)) => Self::refused(&err),
            Err(BundledIrRefusal::Start(refusal)) => Self::refused_start(refusal),
        }
    }

    /// 起動の前に選んだ教材で mount するホスト（試験の設定だけ。TASK-319 3/3）。
    ///
    /// `persist::mount_with_history` が URL のクエリから選んだ教材を渡す。読み込みに失敗したら session なしに倒す。
    #[cfg(feature = "test-hooks")]
    pub(crate) fn for_mount_with(
        fixture: crate::test_fixture::MountFixture,
        start: Option<&str>,
    ) -> Self {
        if let Some(err) = crate::test_fixture::mount_refusal(fixture) {
            return Self::refused(&err);
        }
        match crate::test_fixture::mount_session_at(fixture, start) {
            Ok(Some((session, start_id))) => {
                if let Ok(host) = Self::with_session_at(session, standard_registry(), start_id) {
                    return host;
                }
            }
            // 指定された開始点を選べない。session を作らず、理由だけを出して開かない（fail-closed）。
            Err(refusal) => return Self::refused_start(refusal),
            Ok(None) => {}
        }
        Self::new()
    }

    /// 推定した受講者の OS を入力欄の表示に渡す（TASK-285 1/2。JUDGE-28）。
    ///
    /// `persist::mount_with_history` が mount の前に 1 度だけ呼ぶ。表示だけの値で、履歴・実行環境には入れない。
    pub fn set_learner_os(&mut self, os: LearnerOs) {
        self.input.set_learner_os(os);
    }

    /// 配信の区間（D-56）を渡す。`persist::mount_with_history` が mount の前に 1 度だけ呼ぶ。旧版の URL の根にだけ使う（REVIEW-8）。
    pub fn set_delivery_scope(&mut self, scope: DeliveryScope) {
        self.delivery = Some(scope);
    }

    /// 動きの抑制の設定（`prefers-reduced-motion: reduce`）を渡す（TASK-372 1/2。A11Y-11）。
    ///
    /// `persist::mount_with_history` が mount の前に 1 度だけ呼ぶ。真のとき、右のログの段階の行を出さない。表示だけの値で、
    /// `ops`・履歴・保存先の鍵には入れない。進行のイベント列は変わらない（EVT-19）。
    pub fn set_reduced_motion(&mut self, on: bool) {
        self.model.reduced_motion = on;
        // 処理中に設定が入ったら、処理の前の値を控える（再読み込みで処理中から始まる場合。EVT-19）。
        self.model.left_hold = on
            .then(|| self.model.session().and_then(left_hold_of))
            .flatten();
    }

    /// 起動時に保存済みの履歴（あれば）を渡し、新しく始めるか復元するかを決めて実行環境を差し替える（TASK-319 1/3。SAVE-3・SAVE-28）。
    ///
    /// 分岐は core の `boot_session` に任せ、条件は複製しない。保存済みの値が無い・未操作なら、いまの初期状態のまま
    /// 世代を上げずに始める。開けたら再読み込みとして復元する（世代 +1）。開けなければ初期状態のまま始め、
    /// 保存済みの値を上書きしないよう保存を止める（fail-closed）。実行環境が無い（IR 未読込）ときは何もせず
    /// [`BootKind::NoSession`] を返す。`mount` の前に 1 度だけ呼ぶ。
    pub fn boot(&mut self, saved: Option<&[u8]>) -> BootKind {
        let kind = self.restore_from_saved(saved);
        #[cfg(feature = "test-hooks")]
        if kind != BootKind::NoSession {
            self.boot_kind = Some(kind);
        }
        kind
    }

    /// 起動の分岐の本体。[`EngineHost::boot`] と「この入力を残さない」の読み直しが共有する（SAFE-28）。
    ///
    /// 条件は複製せず `boot_session` に任せる。実行環境の差し替えで警告・確認済み・予約済みの保存の世代を落とすのは `install_recorded` である。
    /// 入力欄の下書きは、復元した値があればそれに置き換え、無ければ呼び出し側が先に空にしておく。
    fn restore_from_saved(&mut self, saved: Option<&[u8]>) -> BootKind {
        let (Some(session), Some(initial)) = (self.model.session(), self.initial.as_ref()) else {
            return BootKind::NoSession;
        };
        let ir = session.ir().clone();
        let start = self.model.recorded.as_ref().map_or_else(
            || RecordedSession::first_start(&ir),
            |r| r.start().to_owned(),
        );
        let initial = initial.clone();
        let upto = initial.log.len();
        let Ok(hash) = content_hash(&ir) else {
            self.save_blocked = true;
            return BootKind::NoSession;
        };
        let Ok(opening) = record_versions(&ir, &hash) else {
            self.save_blocked = true;
            return BootKind::NoSession;
        };
        let outcome = boot_session(
            saved,
            ir,
            &opening,
            &OpeningCaps::current(),
            initial,
            &start,
        );
        let mut converted = false;
        let mut view_only: Option<(LoadReason, Vec<u8>)> = None;
        let mut refused: Option<LoadReason> = None;
        let mut corrupt: Option<LoadReason> = None;
        let (mut recorded, kind) = match outcome {
            BootOutcome::Fresh(r) => (r, BootKind::Fresh),
            BootOutcome::Restored { session, notes } => {
                converted = notes.is_some();
                (session, BootKind::Restored)
            }
            BootOutcome::NotOpened { session, verdict } => {
                self.save_blocked = true;
                // 表示だけの判定のときだけ、理由と控えを持つ。
                match (verdict, saved) {
                    (Verdict::ViewOnly { code }, Some(bytes)) => {
                        view_only = Some((code, bytes.to_vec()));
                    }
                    // 版の判定の段の拒否は `import-refused`、壊れた履歴（他の段）は `corrupt-history` で出す（SAVE-21）。
                    // どちらも条件は core の判定のままで、ここでは段で振り分けるだけにする。文面の確定は TASK-533。
                    (Verdict::Refused { code }, _) => {
                        if code.stage() == HistoryLoadStage::VersionJudgment {
                            refused = Some(code);
                        } else {
                            corrupt = Some(code);
                        }
                    }
                    _ => {}
                }
                (session, BootKind::NotOpened)
            }
        };
        // 復元した現在の根の下書きを入力欄へ戻す（記録の基準も同じ値にして、戻しただけでは記録を増やさない）。
        let restored_draft = recorded
            .session()
            .state()
            .run
            .current
            .as_ref()
            .map(StepUid::root)
            .and_then(|root| recorded.session().state().drafts.get(&root).cloned());
        // 初期状態から作り直した実行環境へ、初期状態のログの分の表示名の控えを戻す（#2537）。
        if let Some(old) = self.model.session() {
            recorded.inherit_input_labels(old, upto);
        }
        self.install_recorded(recorded);
        // 版の違いを変換して復元したときだけ通知を出す（配信する設定で変換して開く経路はここだけ。SHELL-20）。
        self.set_version_notice(converted);
        if let Some((code, bytes)) = view_only {
            self.enter_view_only(code, bytes);
        }
        // 起動時に開けなかった通知は閉じられない（保存が止まったままであることの手がかりを隠さない）。
        self.set_refused_notice(refused.map(|code| RefusedNotice {
            code,
            dismissable: false,
        }));
        // 壊れた履歴の案内も閉じられない。押せるのは「捨てて始める」だけである（`discard_and_start`。TASK-333 2/2）。
        self.set_boot_corrupt(corrupt);
        // `install_recorded` が落とした印を、起動の種類で立て直す（案内は Fresh の最初の操作だけ。SAVE-29）。
        self.fresh_start = kind == BootKind::Fresh;
        // 入力欄なしの教材は、復元した下書きを戻す先が無い。
        if let Some(text) = restored_draft.filter(|_| self.input.shows_input_area()) {
            self.input.update(HelloAction::SetDraft(text));
            self.draft_recorded = self.input.draft().to_owned();
        }
        kind
    }

    /// 入力欄の値が最後に記録した下書きと違うときだけ、下書きとして記録する。
    fn record_draft_change(&mut self) {
        // 表示だけの間は記録を増やさない（二重の防御。関門が下書きの変更を先に捨てる）。
        if self.model.view_only.is_some() || self.input.draft() == self.draft_recorded {
            return;
        }
        let draft = self.input.draft().to_owned();
        if let Some(recorded) = self.model.recorded.as_mut() {
            recorded.set_draft(draft.clone());
            self.history_changed = true;
        }
        self.draft_recorded = draft;
    }

    /// 離れる直前に保存する値（履歴ファイルと同じ書き出し）。保存しない場合は `None`。
    ///
    /// 保存しない場合: 読み込みの上限（`history_limit::check_save`）を超える、記録した `ops` が 0 件（未操作。最初の変更まで保存しない。SAVE-28）、起動時に開けなかった履歴がある
    /// （上書きすると失う）、包みを組み立てられない・書き出せない（fail-closed）。値は呼び出し側が保存先へ渡すだけで、
    /// ログにも結果にも出さない（履歴は下書きを含む受講者のデータである）。
    pub fn history_to_save(&self) -> Option<String> {
        // 表示だけの間は保存しない。`save_blocked` は消えない印なので、読み込みで入ったモードには使わない。
        // 削除の完了待ちの間も保存しない。遅延保存・離脱時の保存が削除済みの鍵を作り直すのを防ぐ（SAVE-32）。失敗で完了待ちが解ければ保存へ戻る。
        if self.save_blocked || self.delete_inflight || self.model.view_only.is_some() {
            return None;
        }
        let envelope = self.model.recorded.as_ref()?.envelope_for_save()?;
        let bytes = export_bytes(&envelope).ok()?;
        // 読み込めない包みは保存しない。最後に読み込めた保存を残す（`history_limit` の規則 2）。
        history_limit::check_save(bytes.len(), envelope.ops.len()).ok()?;
        String::from_utf8(bytes).ok()
    }

    /// 受講中の履歴を書き出す唯一の入口（SAFE-27・SAFE-28・D-44。TASK-164 2/3）。
    ///
    /// 呼び出し元は書き出しの画面（TASK-531）と試験用の状態 JSON。リンクを描く前にここを呼び、`Held` なら出さない。
    /// 判定の順は、(1) 書き出す履歴が無ければ `Empty`、(2) 警告の間は `Held`、(3) 遅延保存の検出が届く前の下書きだけの値も
    /// 自分で走査して `Held`（fail-closed）、(4) それ以外は `Ready`。UTF-8 として読めないときも `Empty` に倒す。
    /// 読み取りだけで、警告・dirty は変えない（警告の表示は保存の経路が持つ）。
    ///
    /// `save_blocked` と `history_limit::check_save` は見ない。書き出しは保存先を上書きせず、保存できない場面ほど要るため（SAVE-29）。
    /// 読み込みの上限を超える書き出しの扱いは TASK-531 に残す。「このまま保存する」で確認済みにした値は、`secret_gate` が除く（TASK-164 3/3）。
    pub fn export_live(&self) -> ExportGate {
        // 表示だけの間は、読み込んだバイト列そのものを返す（作り直さない。SAVE-25）。秘密情報の検査は通常の書き出しと同じく通す。
        if let Some(bytes) = self.view_only_bytes.as_ref() {
            let Ok(text) = std::str::from_utf8(bytes) else {
                return ExportGate::Empty;
            };
            let found = self.secret_gate(text);
            return if found.is_empty() {
                ExportGate::Ready(bytes.clone())
            } else {
                ExportGate::Held(found)
            };
        }
        let Some(envelope) = self
            .model
            .recorded
            .as_ref()
            .and_then(|r| r.envelope_for_save())
        else {
            return ExportGate::Empty;
        };
        let Ok(bytes) = export_bytes(&envelope) else {
            return ExportGate::Empty;
        };
        if !self.model.secret_warning.is_empty() {
            return ExportGate::Held(self.model.secret_warning.clone());
        }
        let Ok(text) = std::str::from_utf8(&bytes) else {
            return ExportGate::Empty;
        };
        let found = self.secret_gate(text);
        if found.is_empty() {
            ExportGate::Ready(bytes)
        } else {
            ExportGate::Held(found)
        }
    }

    /// 保存先の鍵。教材の `pack.id` と、開いている開始点（直接リンクで選んだもの。指定なしは先頭）から求める（SAVE-14。D-68）。
    /// IR が無い・開始点が無いときは `None`。指定なしの鍵は `HistoryKey::from_ir` と同じ文字列になる。
    pub fn history_key(&self, scope: DeliveryScope) -> Option<HistoryKey> {
        let recorded = self.model.recorded.as_ref()?;
        let ir = recorded.session().ir();
        ir.starts.first()?;
        Some(HistoryKey::for_pack(scope, &ir.pack.id, recorded.start()))
    }

    /// 教材の `pack.id`。保存済みの履歴の削除の対象を結ぶ側（`persist`）が使う。IR が無いときは `None`。
    pub(crate) fn pack_id(&self) -> Option<String> {
        let recorded = self.model.recorded.as_ref()?;
        Some(recorded.session().ir().pack.id.clone())
    }

    /// 起動の前に、保存先の読み込みに失敗したことを伝える。保存済みの値を読めなかったまま保存すると失うため、保存を止める。
    pub(crate) fn block_saving(&mut self) {
        self.save_blocked = true;
    }

    /// 次に届けるべき進行の宛先。処理中でなければ・未読込なら `None`。
    pub fn next_tick(&self) -> Option<TickAddr> {
        if self.model.view_only.is_some() {
            return None;
        }
        self.model.live_session().and_then(next_tick)
    }

    /// 書き出しの URL を作る口を結ぶ（mount の前。TASK-531 1/2）。
    pub fn set_export_url_maker(&mut self, f: ExportUrlMaker) {
        self.export_url_maker = Some(f);
    }

    /// 書き出しの結果を外す（URL は drop で破棄する）。出ていたときだけ field を dirty に積む。
    fn clear_export_result(&mut self) {
        let Some(old) = self.export_result.take() else {
            return;
        };
        if !self.dirty.contains(&EXPORT_RESULT_FIELD.name) {
            self.dirty.push(EXPORT_RESULT_FIELD.name);
        }
        // 案内はリンクと一緒に消す（リンクを作り直すと、そのときの下書きで判定し直す）。
        if old.draft_notice() && !self.dirty.contains(&SHELL_NOTICES_FIELD.name) {
            self.dirty.push(SHELL_NOTICES_FIELD.name);
        }
    }

    /// 書き出しに未送信の下書きが入る案内（SHELL-22）を閉じる。出ているときだけ消す。リンクは残す。
    fn dismiss_export_draft(&mut self) {
        if let Some(ExportShown::Link { draft_notice, .. }) = self.export_result.as_mut() {
            if *draft_notice {
                *draft_notice = false;
                if !self.dirty.contains(&SHELL_NOTICES_FIELD.name) {
                    self.dirty.push(SHELL_NOTICES_FIELD.name);
                }
            }
        }
    }

    /// いま書き出すと未送信の下書きがファイルに入るか（SAVE-18・D-52。TASK-329）。画面の案内（SHELL-22。TASK-537）が読む口。
    ///
    /// `export_live` と同じ源を見るため、ずれない。表示だけの間は、開いた時点で求めた控えの値を返す。
    /// 変換中（IME）で延期した値は記録されておらず書き出しにも入らないため、ここでも数えない（整合している）。
    /// 真偽だけを返し、下書きの値は返さない（受講者のデータ）。読み取りだけで、状態・保存先・書き出しは変えない。
    #[must_use]
    pub fn export_includes_unsent_draft(&self) -> bool {
        if self.view_only_bytes.is_some() {
            return self.view_only_has_draft;
        }
        self.model
            .recorded
            .as_ref()
            .is_some_and(RecordedSession::has_unsent_draft)
    }

    /// 「履歴を書き出す」の押下。前の結果を外してから `export_live` の関門を通し、出せるときだけリンクを作る。
    /// 秘密情報の警告の間（`Held`）・履歴が無い（`Empty`）・URL を作る口が無い／作れないときは、リンクを出さず固定の文だけを出す。
    fn export_press(&mut self) {
        self.clear_export_result();
        let shown = match self.export_live() {
            ExportGate::Ready(bytes) => {
                let pack = self
                    .model
                    .session()
                    .map(|s| s.ir().pack.id.clone())
                    .unwrap_or_default();
                match self.export_url_maker.as_ref().and_then(|f| f(&bytes)) {
                    Some(link) => ExportShown::Link {
                        file_name: crate::history_export::file_name(&pack),
                        link,
                        // リンク（ダウンロードの前の段）と同時に出し、押す前に知らせる（D-52）。判定は書き出すバイト列と同じ源の口。
                        draft_notice: self.export_includes_unsent_draft(),
                    },
                    None => ExportShown::Status(crate::history_export::FAILED_STATUS),
                }
            }
            other => ExportShown::Status(
                crate::history_export::status_text(&other)
                    .unwrap_or(crate::history_export::EMPTY_STATUS),
            ),
        };
        if shown.draft_notice() && !self.dirty.contains(&SHELL_NOTICES_FIELD.name) {
            self.dirty.push(SHELL_NOTICES_FIELD.name);
        }
        self.export_result = Some(shown);
        if !self.dirty.contains(&EXPORT_RESULT_FIELD.name) {
            self.dirty.push(EXPORT_RESULT_FIELD.name);
        }
    }

    /// 履歴の差し替えで進行のタイマーを無効にする通知先を結ぶ。通知先は Runtime にも App にも触れてはならない。
    pub fn set_tick_reset(&mut self, f: Box<dyn Fn()>) {
        self.tick_reset = Some(f);
    }

    /// 進行の宛先の通知先を結ぶ。結んだ時点で、現在の宛先を 1 回通知する（開始時にすでに処理中の場合に備える）。
    ///
    /// 通知は `Component::update` の中から呼ばれる。通知先は Runtime にも App にも触れてはならない（再入になる）。
    pub fn set_tick_request(&mut self, f: TickRequest) {
        f(self.next_tick(), self.fast_now());
        self.tick_request = Some(f);
    }

    /// 下書きの書き戻しの通知先を結ぶ。送信で下書きを空にしたとき、`update` の中から呼ばれる。
    pub fn set_draft_sync_request(&mut self, f: DraftSyncRequest) {
        self.draft_sync_request = Some(f);
    }

    /// 拒否の後に下書きの全体を選択状態にする通知先を結ぶ（D-67）。`update` の中から呼ばれ、Runtime にも App にも触れてはならない。
    pub fn set_draft_select_request(&mut self, f: DraftSyncRequest) {
        self.draft_select_request = Some(f);
    }

    /// キーで選んだタブへフォーカスを移す通知先を結ぶ。`pane-key` の `update` の中から呼ばれ、Runtime にも App にも触れてはならない。
    pub fn set_pane_focus_request(&mut self, f: DraftSyncRequest) {
        self.pane_focus_request = Some(f);
    }

    /// Step に入ったとき、右の主操作へフォーカスを移す通知先を結ぶ（TASK-379 の決定。TASK-457。spec の FEND-20・D-119）。
    /// Step に入った `update` の末尾から呼ばれ、Runtime にも App にも触れてはならない。
    pub fn set_step_focus_request(&mut self, f: DraftSyncRequest) {
        self.step_focus_request = Some(f);
    }

    /// 処理が終わり、停止と早送りが見えなくなるときの通知先を結ぶ（spec の FEND-20・SHELL-24）。描画の前の `update` の末尾から
    /// 呼ばれ（受け手はまだ見えているボタンにフォーカスがあるかを調べられる）、Runtime にも App にも触れてはならない。
    pub fn set_busy_end_request(&mut self, f: DraftSyncRequest) {
        self.busy_end_request = Some(f);
    }

    /// 復習画面の開閉で、開閉のボタンへフォーカスを移す通知先を結ぶ。開閉する `update` の中から呼ばれ、Runtime にも App にも触れてはならない。
    pub fn set_review_focus_request(&mut self, f: ReviewFocusRequest) {
        self.review_focus_request = Some(f);
    }

    /// 拒否で残した下書きを、まだ選択するべきか。glue が選択の直前に読む（読み取り専用）。
    #[must_use]
    pub fn draft_select_pending(&self) -> bool {
        self.draft_select_pending
    }

    /// 履歴が変わった `update` の末尾で呼ぶ通知先を結ぶ（変更の後の遅延保存。TASK-318）。
    ///
    /// 通知は `Component::update` の中から呼ばれる。通知先は Runtime にも App にも触れず、タイマーを予約するだけにする（再入になる）。
    /// 起動（`boot`）は `update` を通らないので通知しない（未操作の再読み込みは保存しない。SAVE-28）。
    pub fn set_save_request(&mut self, f: DraftSyncRequest) {
        self.save_request = Some(f);
    }

    /// 即時の保存が済んだときに、予約済みの遅延保存を無効にさせる通知先を結ぶ（同じ履歴の二重の書き込みを避ける）。
    pub fn set_save_cancel(&mut self, f: DraftSyncRequest) {
        self.save_cancel = Some(f);
    }

    /// 変更のたびの保存の口を結ぶ。`persist::boot_and_mount` が mount の前に 1 回だけ呼ぶ。
    ///
    /// 保存の起点は状態を変える操作の `update` の末尾に 1 回で、遅延も畳み込みも無い。下書きだけの変更は `set_save_request` の遅延保存が受ける（TASK-318）。
    pub fn set_history_saver(&mut self, f: HistorySaver) {
        self.history_saver = Some(f);
    }

    /// 非同期の保存の失敗を読む口を結ぶ。`persist::boot_and_mount` が mount の前に 1 回だけ呼ぶ。
    ///
    /// 結んだ時点で 1 回引き、最初の描画から表示に反映する（開けたが読めなかった保存先は、操作の前から理由が出る）。
    pub fn set_save_failure_probe(&mut self, f: SaveFailureProbe) {
        self.save_failure_probe = Some(f);
        self.refresh_save_failure();
    }

    /// 表示する保存の失敗を求め直し、前と違うときだけ `save_failure` を更新して dirty に積む。
    /// 同期の保存の失敗を先に採り、無ければ非同期の probe の値を採る（SAVE-10・SAVE-11）。
    /// `update` の末尾で毎回呼ぶ。非同期の失敗は次の `update` で表示される（IndexedDB の確定が後から届くため）。
    fn refresh_save_failure(&mut self) {
        let failure = self
            .sync_save_failure
            .or_else(|| self.save_failure_probe.as_ref().and_then(|probe| probe()));
        if failure != self.model.save_failure {
            self.model.save_failure = failure;
            if !self.dirty.contains(&SHELL_NOTICES_FIELD.name) {
                self.dirty.push(SHELL_NOTICES_FIELD.name);
            }
        }
    }

    /// 自前の変換中の印を読む口を結ぶ。`glue::mount_host` が mount の前に 1 回だけ呼ぶ（TASK-276）。
    pub fn set_composing_probe(&mut self, f: ComposingProbe) {
        self.composing_probe = Some(f);
    }

    /// 自前の変換中の印。口が無ければ偽（native の試験・未結線）。
    ///
    /// 印が立つと Enter・Esc は IME に任せる側（送信しない・停止しない）へ倒れる。印が下りる経路は compositionend と focusout（#2121）で、補完の配送も変換中は適用しない側へ倒す。
    /// 口の実体は借用に失敗しても立つ側（真）を返すが、借用は印の更新の中で閉じるため実際には通らない。
    fn composing_marker(&self) -> bool {
        self.composing_probe.as_ref().is_some_and(|probe| probe())
    }

    /// keydown の判定表へ渡す入力欄の状態（glue の Enter・Tab の経路が使う）。印は読み取り口から引く（JUDGE-14）。
    pub fn key_field_state(&self) -> FieldState {
        FieldState {
            composing_marker: self.composing_marker(),
            ..field_state(!self.draft().is_empty(), self.candidates_open())
        }
    }

    /// 古いタブかを読む口を結ぶ。`persist::boot_and_mount` が mount の前に 1 回だけ呼ぶ。結んだ時点で 1 回引く。
    pub fn set_stale_probe(&mut self, f: StaleProbe) {
        self.stale_probe = Some(f);
        self.refresh_stale();
    }

    /// probe が古いタブを示したとき、`stale_tab` を立てて dirty に積む（SAVE-13）。一度立てたら戻さず、再び積まない。
    /// `update` の末尾で、保存の試みの直後に毎回呼ぶ（その `update` の保存で追い越しが分かった場合に同じ描画で出す）。
    fn refresh_stale(&mut self) {
        if self.model.stale_tab {
            return;
        }
        if self.stale_probe.as_ref().is_some_and(|probe| probe()) {
            self.model.stale_tab = true;
            self.dirty.push(STALE_NOTICE_FIELD);
        }
    }

    /// 起動が `Fresh` だったページで最初に状態を変えたとき、書き出しの案内を出す（SAVE-29・D-57）。
    /// 保存を止めた状態でも出す（失う場面ほど必要）。同じ操作で章の終わりが立っていればそれを残す。
    fn note_first_save(&mut self) {
        if !self.fresh_start || self.first_save_hinted {
            return;
        }
        self.first_save_hinted = true;
        if self.model.export_hint.is_none() {
            self.model.export_hint = Some(ExportHint::FirstSave);
            self.dirty.push(EXPORT_NOTICE_FIELD);
        }
    }

    /// 状態を変えた操作の後に履歴を保存し、結果を `save_failure` と dirty に反映する（SAVE-10）。
    ///
    /// 保存する値が無い（未操作・保存停止・上限超過）ときは何もしない。表示も変えない（それぞれ別の規則が持つ）。
    /// 失敗しても状態は巻き戻さない。書けなかった値は注入側の保留に残り、次の変更か離れる直前に再び試される。
    fn save_after_change(&mut self) {
        if self.history_saver.is_none() {
            return;
        }
        let Some(value) = self.history_to_save() else {
            return;
        };
        // 秘密情報らしい文字列は保存先へ積まない（D-44 の失敗側）。形だけを警告に出す。世代・保存の失敗の表示は変えない。
        // 止めた場合も世代を進め、それ以前の値の遅延保存の結果が警告を消さないようにする。
        self.save_epoch = self.save_epoch.wrapping_add(1);
        let held = self.secret_gate(&value);
        let found = !held.is_empty();
        self.set_secret_warning(held);
        if found {
            return;
        }
        let Some(saver) = self.history_saver.as_ref() else {
            return;
        };
        let failure = saver(&value).err();
        self.set_save_failure(failure);
    }

    /// 警告の形を置き換え、変わったときだけ dirty に積む（文の欄と、選択のボタンの一覧）。
    fn set_secret_warning(&mut self, shapes: Vec<SecretShape>) {
        if self.model.secret_warning != shapes {
            let toggled = self.model.secret_warning.is_empty() != shapes.is_empty();
            self.model.secret_warning = shapes;
            self.dirty.push(SECRET_NOTICE_FIELD);
            // ボタンは警告の有無だけで出入りする。形が変わるだけなら一覧は変わらない。
            if toggled {
                self.dirty.push(SECRET_CHOICE_FIELD);
            }
            // 警告が解けたら、警告の間に出した書き出しの文（`HELD_STATUS`）は古いので外す。
            if toggled && self.model.secret_warning.is_empty() {
                self.clear_export_result();
            }
        }
    }

    /// 保存・書き出しの直前の判定の唯一の入口（SAFE-27・SAFE-28）。確認済みの検出を除いた形を、固定の順序で返す。
    ///
    /// 呼び出し元は即時の保存・書き出し（このファイル）と、`glue::secret_gate` 経由の遅延保存・離れる直前の保存（`persist`）。
    /// 値は返さず、保存もしない。
    pub(crate) fn secret_gate(&self, text: &str) -> Vec<SecretShape> {
        shapes_of(&unacknowledged(text, &self.secret_acknowledged))
    }

    /// 保存済みの履歴を読む口を結ぶ。`persist::boot_and_mount` が mount の前に 1 回だけ呼ぶ（「この入力を残さない」の読み直し用）。
    pub fn set_saved_reader(&mut self, f: SavedReader) {
        self.saved_reader = Some(f);
    }

    /// 保存済みの履歴の削除の口を結ぶ（SAVE-32。mount の前に 1 回だけ）。
    pub fn set_history_deleter(&mut self, f: HistoryDeleter) {
        self.history_deleter = Some(f);
    }

    /// 壊れた履歴を捨てる口を結ぶ（SAVE-21。mount の前に 1 回だけ）。
    pub fn set_history_discarder(&mut self, f: HistoryDiscarder) {
        self.history_discarder = Some(f);
    }

    /// 保存先の取り直しを頼む口を結ぶ。`persist::boot_and_mount` が mount の前に 1 回だけ呼ぶ。
    pub fn set_saved_refresh(&mut self, f: SavedRefresh) {
        self.saved_refresh = Some(f);
    }

    /// 「このまま保存する」（SAFE-28）。警告の対象の値を確認済みにして、今の履歴を保存する。
    ///
    /// 警告が無いとき（古いクリック）は何もしない。警告に出した形と、今の履歴の未確認の検出の形が違うとき（警告の後に
    /// 別の形の値が入った）は、見ていない値を確認済みにせず、警告を今の形へ置き換えて終える。
    /// 同じ形の別の値は区別できない（指紋を action に載せないため。`docs/testing.md` 5.183 の限界）。
    fn secret_keep(&mut self) {
        if self.model.secret_warning.is_empty() {
            return;
        }
        // 取り直し待ちの「残さない」は、選び直した時点で取り下げる（古い完了が新しい警告を破棄しないため）。
        self.invalidate_discard();
        // 確認対象は保存の可否と独立に包みから取る（上限超過でも確認と書き出しの解除は行う）。
        let Some(envelope) = self
            .model
            .recorded
            .as_ref()
            .and_then(|r| r.envelope_for_save())
        else {
            return;
        };
        let Ok(bytes) = export_bytes(&envelope) else {
            return;
        };
        let Ok(value) = String::from_utf8(bytes) else {
            return;
        };
        let pending = unacknowledged(&value, &self.secret_acknowledged);
        let shapes = shapes_of(&pending);
        if !shapes.is_empty() && shapes != self.model.secret_warning {
            self.set_secret_warning(shapes);
            return;
        }
        for f in pending {
            if !self.secret_acknowledged.contains(&f) {
                self.secret_acknowledged.push(f);
            }
        }
        // 予約済みの遅延保存は、この即時の保存が書くので不要になる。`save_due` には依存しない（下書きだけの検出も保存する）。
        self.history_changed = false;
        if let Some(f) = self.save_cancel.as_ref() {
            f();
        }
        self.save_after_change();
        // 保存できない場合（上限超過など）も、確認済みになった分だけ警告と書き出しの保留を解く。保存できた場合は同じ結果で変わらない。
        let held = self.secret_gate(&value);
        self.set_secret_warning(held);
    }

    /// 削除の完了待ちを取り下げる。履歴の差し替えの後に届く古い完了で、新しい状態を始め直さないため。
    /// 確認待ちの印も外す。差し替えた新しい履歴は、改めて削除の要求を経ないと消せない（SHELL-38）。
    ///
    /// 頼んだ削除の実処理は取り消せないので、`delete_inflight` は解かない。完了が届くまで保存を止め、
    /// 差し替えた新しい履歴が、続行する古い delete に消されない順序にする（SAVE-32）。
    fn invalidate_delete(&mut self) {
        self.set_delete_pending(false);
        self.delete_gen = self.delete_gen.wrapping_add(1);
    }

    /// 取り直しの要求を取り下げる。世代を進めるので、届く前の完了は捨てられる。
    fn invalidate_discard(&mut self) {
        self.discard_pending = false;
        self.discard_gen = self.discard_gen.wrapping_add(1);
    }

    /// 「この入力を残さない」（SAFE-28）。保存せずに、保存先の内容から起動の分岐を読み直す。
    ///
    /// ページの再読み込みではなくホストの中で行う（ブラウザが `<textarea>` の値を復元しうるため）。実行環境・入力欄の下書き・送信済みの一覧・
    /// 警告・確認済みを作り直し、`<textarea>` へ書き戻す。保存先へは何も書かない。読めなかったときは新しく始めて保存を止める（fail-closed）。
    ///
    /// 取り直しの口があるときは、保存先の実データの取得が終わってから読み直す（IndexedDB の写しは他のタブの保存や自タブの
    /// 失敗した書き込みを反映しないため。SAFE-28）。頼んだ後の連打は取り直しを重ねない。
    fn secret_discard(&mut self) {
        if self.model.secret_warning.is_empty() || self.model.recorded.is_none() {
            return;
        }
        if let Some(refresh) = self.saved_refresh.as_ref() {
            if !self.discard_pending {
                self.discard_pending = true;
                refresh(self.discard_gen);
            }
            return;
        }
        self.finish_discard(true);
    }

    /// 取り直しの完了を受けて読み直しを行う。頼んでいない完了・警告が消えた後の完了は捨てる。
    fn secret_discard_read(&mut self, ok: bool, generation: u64) {
        if !self.discard_pending || generation != self.discard_gen {
            return;
        }
        self.discard_pending = false;
        if self.model.secret_warning.is_empty() || self.model.recorded.is_none() {
            return;
        }
        self.finish_discard(ok);
    }

    /// 読み直し本体。`fetched` が偽（取り直せなかった）なら保存先を読まずに新しく始めて保存を止める。
    fn finish_discard(&mut self, fetched: bool) {
        let saved = match self.saved_reader.as_ref() {
            None => None,
            Some(_) if !fetched => {
                self.save_blocked = true;
                None
            }
            Some(read) => match read() {
                Ok(v) => v,
                Err(_) => {
                    self.save_blocked = true;
                    None
                }
            },
        };
        self.restart_from(saved);
    }

    /// 保存済みの値（なければ新しく）から始め直し、入力欄・保存の予約・DOM の下書きを揃える。
    /// 「この入力を残さない」の読み直しと、保存済みの履歴の削除（SAVE-32）が共有する。保存はしない。
    fn restart_from(&mut self, saved: Option<String>) {
        self.input.reset_for_reload();
        self.secret_acknowledged.clear();
        self.restore_from_saved(saved.as_deref().map(str::as_bytes));
        // 差し替えが積んだ dirty（部品の全 field）に、入力欄の field を足す。
        for f in HELLO_FIELDS {
            if !self.dirty.contains(&f) {
                self.dirty.push(f);
            }
        }
        // 保存しない。予約済みの遅延保存と、この `update` の保存の印を取り下げる。
        self.save_due = false;
        self.history_changed = false;
        if let Some(f) = self.save_cancel.as_ref() {
            f();
        }
        if let Some(f) = self.draft_sync_request.as_ref() {
            f();
        }
    }

    /// 削除の要求。確認待ちの印を立てるだけで、何も消さない（SHELL-38）。session が無いときは立てない。
    fn delete_request(&mut self) {
        if self.model.recorded.is_some() {
            self.set_delete_pending(true);
        }
    }

    /// 削除の確定。確認待ちの印があるときだけ口を呼ぶ（`data-action` の書き換えでも確認を飛ばせない）。
    ///
    /// 口は完了を後から `DeleteResult` で返す。それまで画面の状態は変えない（確定前に始め直さない）。頼んでいる間の確定は重ねない。
    fn delete_confirm(&mut self) {
        if !self.delete_pending || self.delete_inflight {
            return;
        }
        self.set_delete_pending(false);
        match self.history_deleter.as_ref() {
            Some(f) => {
                self.delete_inflight = true;
                // 予約済みの遅延保存を取り下げる。完了待ちの間は `history_to_save` も `None` を返す。
                if let Some(c) = self.save_cancel.as_ref() {
                    c();
                }
                self.delete_issued_gen = self.delete_gen;
                f(self.delete_gen);
            }
            None => self.finish_delete(Err(StorageError::Unavailable)),
        }
    }

    /// 削除の完了を受ける。頼んでいない完了・世代の違う完了は捨てる。
    fn delete_result(&mut self, generation: u64, result: Result<usize, StorageError>) {
        if !self.delete_inflight || generation != self.delete_issued_gen {
            return;
        }
        self.delete_inflight = false;
        // 頼んだ後に履歴を差し替えていたら、新しい状態を始め直さない。保存の停止だけを解く。
        if generation != self.delete_gen {
            self.save_after_change();
            return;
        }
        self.finish_delete(result);
    }

    /// 成功したら、保存済みの値が無いときと同じく最初から始め直す（SAVE-3）。開けなかった履歴も消えたので保存の停止は解く。
    /// 失敗は画面の状態を変えない（一部の鍵だけ消えうる限界は `docs/known-gaps.md`）。
    fn finish_delete(&mut self, result: Result<usize, StorageError>) {
        let ok = result.is_ok();
        #[cfg(feature = "test-hooks")]
        {
            self.last_delete = Some(result);
        }
        if ok {
            self.restart_from(None);
            self.save_blocked = false;
        } else {
            // 失敗は画面の状態を変えない。止めていた間の変更を、秘密情報の検査を通る既存の保存で書き戻す（SAVE-7）。
            self.save_after_change();
            // 失敗を知らせる。確認を立て直し（再試行は同じ「削除する」）、確認の項目に失敗の文を足す。
            self.set_delete_pending(true);
            self.delete_failed = true;
            // 削除中に再度押されて確認が既に立っていると上の呼び出しは何もしない。失敗の表示は必ず通知欄を再描画する。
            if !self.dirty.contains(&SHELL_NOTICES_FIELD.name) {
                self.dirty.push(SHELL_NOTICES_FIELD.name);
            }
        }
    }

    /// 「保存された履歴を捨てて始める」（SAVE-21・SHELL-17。TASK-333 2/2）。起動時に壊れた履歴を見つけた案内があるときだけ動く。
    ///
    /// 今の鍵 1 つを口で消し、最初から始め直して保存を再開する。`data-action` の書き換えや案内の無い場面の押下では、
    /// 正常な履歴を持つ受講者の状態を消せない（SAFE-6）。削除（SAVE-32）の完了待ちの間は動かない。
    /// 消すのに失敗しても再開する。受講者は捨てることに同意しており、次の保存が同じ鍵を上書きすれば結果は同じになる
    /// （保存先そのものが使えないときは、保存の失敗の通知が出る。SAVE-10・SAVE-11）。
    fn discard_and_start(&mut self) {
        if self.boot_corrupt.is_none() || self.delete_inflight {
            return;
        }
        let result = match self.history_discarder.as_ref() {
            Some(f) => f(),
            None => Ok(()),
        };
        #[cfg(feature = "test-hooks")]
        {
            self.last_discard = Some(result);
        }
        #[cfg(not(feature = "test-hooks"))]
        let _ = result;
        // `restore_from_saved(None)` は Fresh になり、案内（`boot_corrupt`）を下ろす。保存の停止はここで解く。
        self.restart_from(None);
        self.save_blocked = false; // 捨てた後は保存を再開する（SAVE-21）
    }

    /// 保存の結果（即時・遅延の同期の書き込み）を `sync_save_failure` に入れ、表示する失敗を求め直す。
    fn set_save_failure(&mut self, failure: Option<StorageError>) {
        self.sync_save_failure = failure;
        self.refresh_save_failure();
    }

    /// 今の保存世代。即時の保存のたびに進み、遅延保存の結果の配送が古いかの判定に使う（SAVE-10）。
    pub fn save_epoch(&self) -> u64 {
        self.save_epoch
    }

    /// 部品が読む値。
    pub fn model(&self) -> &HostModel {
        &self.model
    }

    /// 表示部品の登録簿。
    pub fn registry(&self) -> &PartRegistry<HostModel> {
        &self.registry
    }

    /// 入力欄の値。glue が DOM へ書き戻すために読む。
    pub fn draft(&self) -> &str {
        self.input.draft()
    }

    /// 候補の一覧が開いているか。glue が Tab の判定（補完か通常のフォーカス移動か）に使う（TERM-42）。
    pub fn candidates_open(&self) -> bool {
        self.input.candidates_open()
    }

    /// 直近の入力で切り捨てが起きたか（試験用の口が読む）。
    #[cfg(feature = "test-hooks")]
    pub(crate) fn over_limit(&self) -> bool {
        self.input.over_limit()
    }

    /// 起動の種類（`bootKind`）だけを返す。未定なら空文字列（読み取りのみ。TASK-156）。
    ///
    /// 状態の全体の直列化を避けて、2 万件の履歴を開く時間の計測を歪めないための口。
    #[cfg(feature = "test-hooks")]
    pub fn boot_kind_str(&self) -> &'static str {
        self.boot_kind.map(BootKind::as_str).unwrap_or("")
    }

    /// 3 つの表示の照合用の状態を JSON 文字列で返す（読み取りのみ。試験の設定だけ）。
    ///
    /// 表示の導出（増分）とは別に、ログの全体から一括で導いた値を出す。ブラウザ試験が、DOM がこの値と
    /// 一致することを確かめる。文字列のエスケープは `serde_json` に任せる。
    ///
    /// 拒否の分類（`judgedCategories`）は、`busy` の回数を数えるために足した（TASK-222）。
    /// `stateWithoutLog`（ログを除いた状態の全体）と `ignoredReasons`（無視の理由）は、B-3〜B-5 の
    /// 状態の一致と無視の理由を確かめるために足した（TASK-222）。
    #[cfg(feature = "test-hooks")]
    pub fn engine_snapshot_json(&self) -> String {
        use crate::engine_parts::{artifact_rows, event_kind_name};
        use serde_json::json;

        let Some(session) = self.model.session() else {
            return json!({
                "irLoaded": false,
                "irRefusal": self.ir_refusal,
                "lastImport": self.last_import_json(),
            })
            .to_string();
        };
        let log = session.log();
        let gate = self.export_live();
        let bulk = Projection::from_events(log);
        let mut world = World::new();
        replay_changes(&mut world, log);
        let rows: Vec<_> = bulk
            .log()
            .iter()
            .map(|r| {
                json!({
                    "event": r.event,
                    "generation": r.at.generation.0,
                    "step": r.at.step.0,
                    "kind": log.get(r.event as usize).map_or("other", event_kind_name),
                    // DOM の `data-kind`（行の種類）と照合する。行にしないイベントは null（DOM に行が無い）。
                    "line": log
                        .get(r.event as usize)
                        .and_then(|e| {
                            crate::log_lines::line_from_event(e, self.model.judged_text(r.event))
                        })
                        .filter(|l| crate::motion::shows_line(self.model.reduced_motion, l))
                        .map(|l| l.kind().as_str()),
                })
            })
            .collect();
        let artifacts: Vec<_> = artifact_rows(&world, bulk.marks())
            .into_iter()
            .map(
                |(path, mark)| json!({ "path": path, "mark": mark.map_or("", |m| m.data_value()) }),
            )
            .collect();
        let review: Vec<_> = bulk
            .review()
            .iter()
            .map(|i| {
                json!({
                    "step": i.step.0,
                    "achieved": i.achieved,
                    "skipped": i.skipped,
                    "changeCount": i.changes.len(),
                    "paths": i.changes.iter().map(|c| c.path.clone()).collect::<Vec<_>>(),
                    "keptInWorld": i.changes.iter().filter(|c| c.after.is_some() && world.contains_key(&c.path)).map(|c| c.path.clone()).collect::<Vec<_>>(),
                })
            })
            .collect();
        // 拒否の `Judged` だけの分類。EVT-7 の `busy` の回数をブラウザ試験が数える（TASK-222）。
        // ログ行の欄は DOM の照合（three-views）が使うため、増やさずここへ分けて置く。
        let judged_categories: Vec<_> = log
            .iter()
            .enumerate()
            .filter_map(|(i, e)| match e {
                fandhe_workshop_core::event::Event::Judged {
                    at,
                    judgment: fandhe_workshop_contract::judgment::Judgment::Rejected(r),
                    ..
                } => Some(json!({
                    "event": i,
                    "generation": at.generation.0,
                    "step": at.step.0,
                    "category": r.category.as_str(),
                    // 画面の理由・次の行動との照合用（TASK-437）。控えが無ければ null。
                    "reason": self.model.judged_text(i as u32),
                    "nextAction": r.next_action.as_str(),
                })),
                _ => None,
            })
            .collect();
        // 受け付けた入力の本文（TASK-438）。Enter と送信ボタンが同じ記録になること、改行が保たれることを
        // ブラウザ試験が照合する。ログ行の欄は DOM の照合が使うため、増やさず別のキーに置く。
        let received: Vec<_> = log
            .iter()
            .enumerate()
            .filter_map(|(i, e)| match e {
                Event::InputReceived { input, .. } => Some(json!({
                    "event": i,
                    "input": serde_json::to_value(input).unwrap_or(serde_json::Value::Null),
                })),
                _ => None,
            })
            .collect();
        // 無視の理由は `IgnoreReason`（non_exhaustive）の serde の表記に任せる。
        let ignored_reasons: Vec<_> = log
            .iter()
            .enumerate()
            .filter_map(|(i, e)| match e {
                fandhe_workshop_core::event::Event::Ignored { at, reason } => Some(json!({
                    "event": i,
                    "generation": at.generation.0,
                    "step": at.step.0,
                    "reason": serde_json::to_value(reason).unwrap_or(serde_json::Value::Null),
                })),
                _ => None,
            })
            .collect();
        // 警告の文面（TASK-160）。エンジンの固定文だけで、教材・入力の値は含まない。遷移の上限で止めた警告を、効果の
        // 適用などの他の警告と区別して数えるために、ブラウザ試験が使う。
        let warnings: Vec<_> = log
            .iter()
            .enumerate()
            .filter_map(|(i, e)| match e {
                fandhe_workshop_core::event::Event::Warning { message, .. } => {
                    Some(json!({ "event": i, "message": message }))
                }
                _ => None,
            })
            .collect();
        // 遷移の上限で止めた専用のイベント（SAFE-34）。着地の回数だけで、文面は含まない。DOM の見出しの行・通知欄と
        // 件数を照合するために、ブラウザ試験が使う。
        let limits: Vec<_> = log
            .iter()
            .enumerate()
            .filter_map(|(i, e)| match e {
                fandhe_workshop_core::event::Event::TransitionLimitReached { landings, .. } => {
                    Some(json!({ "event": i, "landings": landings }))
                }
                _ => None,
            })
            .collect();
        // ログは無視のたびに伸びるため、状態の一致の比較からは外す。失敗は Null に倒す。
        let mut state_without_log =
            serde_json::to_value(session.state()).unwrap_or(serde_json::Value::Null);
        if let Some(obj) = state_without_log.as_object_mut() {
            obj.remove("log");
        }
        json!({
            "irLoaded": true,
            // 書き出しに未送信の下書きが入るか（真偽だけ。SAVE-18・TASK-329）。
            "exportIncludesUnsentDraft": self.export_includes_unsent_draft(),
            // 警告に出す形の ID だけ（値は入れない。SAFE-27）。
            "secretWarning": self.model.secret_warning.iter().map(|s| s.id()).collect::<Vec<_>>(),
            // 確認済みの件数だけ（形・指紋・値は入れない。SAFE-28）。
            "secretAcknowledged": self.secret_acknowledged.len(),
            // 書き出しの関門の判定と長さ（中身は入れない。SAFE-28）。
            "exportGate": match &gate {
                ExportGate::Ready(_) => "ready",
                ExportGate::Held(_) => "held",
                ExportGate::Empty => "empty",
            },
            "exportBytes": match &gate {
                ExportGate::Ready(b) => Some(b.len()),
                _ => None,
            },
            "irRefusal": self.ir_refusal,
            "bootKind": self.boot_kind.map(BootKind::as_str),
            "lastImport": self.last_import_json(),
            "viewOnly": self.model.view_only.map(LoadReason::as_str),
            // 保存済みの履歴の削除（SAVE-32）。鍵・値は含めない。
            "deletePending": self.delete_pending,
            "lastDiscard": match &self.last_discard {
                None => serde_json::Value::Null,
                Some(Ok(())) => serde_json::json!("ok"),
                Some(Err(e)) => serde_json::json!(format!("{e:?}")),
            },
            "lastDelete": match &self.last_delete {
                None => serde_json::Value::Null,
                Some(Ok(n)) => serde_json::json!({"outcome": "deleted", "removed": n}),
                Some(Err(e)) => serde_json::json!({"outcome": "failed", "error": format!("{e:?}")}),
            },
            "installCount": self.probe.install_count,
            "logLen": log.len(),
            "judgedCategories": judged_categories,
            "received": received,
            "ignoredReasons": ignored_reasons,
            "warnings": warnings,
            "limits": limits,
            "stateWithoutLog": state_without_log,
            "consumed": bulk.consumed(),
            "generation": session.generation().0,
            "current": session.state().run.current.as_ref().map(|s| s.0.clone()),
            // DOM の `run-status` の `data-state` と照合する（TASK-436）。
            "runStatus": crate::run_status::run_status(Some(session)).data_state(),
            // 動きの抑制の設定（TASK-372 1/2。表示だけの値）。
            "reducedMotion": self.model.reduced_motion,
            // 届いた画面の幅が 960px 以上か（#2214。表示だけの値）。ブラウザ試験が配送を確かめる。
            "wide": self.wide,
            // DOM の `step-status` の語と照合する（TASK-435）。
            "stepStatus": match crate::step_status::step_status(Some(session)) {
                Some(fandhe_workshop_core::step_status::StepStatus::Accepted) => Some("accepted"),
                Some(fandhe_workshop_core::step_status::StepStatus::Achieved) => Some("achieved"),
                _ => None,
            },
            "log": rows,
            "artifacts": artifacts,
            "review": review,
            "ticks": log
                .iter()
                .filter_map(|e| match e {
                    fandhe_workshop_core::event::Event::Progress { at, index, .. } => {
                        Some((at.generation.0, *index))
                    }
                    _ => None,
                })
                .collect::<Vec<_>>(),
            "worldMatchesState": world == session.state().run.world,
            "incrementalMatches": &bulk == self.model.projection() && world == self.model.world,
        })
        .to_string()
    }

    /// 履歴ファイルのバイト列を読み込み、開いたときだけ `Session` を差し替える（SAVE-16・SAVE-19）。
    ///
    /// 判定は core の `load_session`（段 1〜8）に任せ、条件は複製しない。開く側の版は、いま載せている教材の IR から求める。
    /// 実行環境・開始時の状態・開く側の版のどれかが無ければ、何も変えずに `Unavailable` を返す（開けない側に倒す）。
    /// 開かない（表示だけ・開かない）ときも、状態・導出した値には触れない。開かないときは理由の通知（`shell_notices`）だけを dirty に積む。
    /// 差し替えでは、導出した値を作り直し、全 field を dirty に積み、次の進行の宛先を通知する。
    /// 保存先へは書かない（離れる直前の書き出しは `persist`。TASK-319）。入力欄の下書きも変えない（SHELL-22・TASK-531）。
    /// 開いた履歴の `ops` の続きに以後の操作を記録する。
    pub fn open_history(&mut self, bytes: &[u8]) -> ImportOutcome {
        let (Some(session), Some(initial)) = (self.model.session(), self.initial.as_ref()) else {
            return ImportOutcome::Unavailable;
        };
        let ir = session.ir().clone();
        let Ok(hash) = content_hash(&ir) else {
            return ImportOutcome::Unavailable;
        };
        let Some((opening, caps)) = self.opening_conditions(&ir, &hash) else {
            return ImportOutcome::Unavailable;
        };
        let upto = initial.log.len();
        match load_session(bytes, ir, &opening, &caps, initial.clone()) {
            Ok(loaded) => {
                #[cfg(feature = "test-hooks")]
                {
                    self.probe.last_axes = loaded.notes.as_ref().map(axes_of).unwrap_or_default();
                    self.probe.last_state = serde_json::to_string(loaded.session.state()).ok();
                }
                let outcome = if loaded.notes.is_some() {
                    ImportOutcome::Converted
                } else {
                    ImportOutcome::Open
                };
                // 開いた履歴の `ops` の続きに記録する（開いた後に離れても、開いた内容から続きが復元される）。
                let mut recorded = RecordedSession::with_recorder(
                    loaded.session,
                    OpsRecorder::from_ops(loaded.ops),
                    loaded.start,
                );
                // 初期状態のログの分の表示名の控えは、開く前の実行環境から引き継ぐ（#2537）。
                if let Some(old) = self.model.session() {
                    recorded.inherit_input_labels(old, upto);
                }
                self.install_recorded(recorded);
                // 変換して開いたときだけ通知を出す。開かなかったときは触れない（SAVE-19）。
                self.set_version_notice(outcome == ImportOutcome::Converted);
                outcome
            }
            Err(Verdict::ViewOnly { code }) => {
                // 読み込みの通知は直近の結果を表す。表示だけになるときは前の開かない通知を消す。
                self.set_refused_notice(None);
                self.enter_view_only(code, bytes.to_vec());
                self.closed(ImportOutcome::ViewOnly(code))
            }
            Err(Verdict::Refused { code }) => {
                // 状態・ログ・下書き・保存先には触れず、理由だけを通知する。
                self.set_refused_notice(Some(RefusedNotice {
                    code,
                    // 保存が止まっている間（起動時の拒否など）は、後続の拒否でも閉じられない通知のままにする。
                    dismissable: !self.save_blocked,
                }));
                self.closed(ImportOutcome::Refused(code))
            }
            // `load_session` は開く 2 種を `Err` にしない。来ても開かない側に倒す。
            Err(_) => self.closed(ImportOutcome::Unavailable),
        }
    }

    /// 開かなかった結果を返す。試験の設定では、前の読み込みの軸・状態の控えを捨てる（開いていないのに残さない）。
    fn closed(&mut self, outcome: ImportOutcome) -> ImportOutcome {
        #[cfg(feature = "test-hooks")]
        {
            self.probe.last_axes = Vec::new();
            self.probe.last_state = None;
        }
        outcome
    }

    /// 開く側の版と上限。配信する設定では、教材と現行のエンジンから求めた値だけを使う。
    #[cfg(not(feature = "test-hooks"))]
    fn opening_conditions(
        &self,
        ir: &Ir,
        hash: &ContentHash,
    ) -> Option<(HistoryVersions, OpeningCaps)> {
        record_versions(ir, hash)
            .ok()
            .map(|v| (v, OpeningCaps::current()))
    }

    /// 開く側の版と上限。試験の設定では、上書き（[`OpeningOverride`]）があればそれを使う。
    #[cfg(feature = "test-hooks")]
    fn opening_conditions(
        &self,
        ir: &Ir,
        hash: &ContentHash,
    ) -> Option<(HistoryVersions, OpeningCaps)> {
        let o = &self.probe.opening;
        let versions = match &o.engine {
            Some(e) => record_versions_with(ir, *e, hash),
            None => record_versions(ir, hash),
        }
        .ok()?;
        let caps = match &o.vocab_max {
            Some(v) => OpeningCaps::with_vocab_max(*v),
            None => OpeningCaps::current(),
        };
        Some((versions, caps))
    }

    /// 受け口の設定を差し替える。合成の根からだけ使う（action・`raw`・URL・`mount_app` の引数には結線しない。
    /// 配信する設定で有効にする経路は無い。EXT-10・D-53）。
    #[must_use]
    pub fn with_receptor_settings(mut self, settings: ReceptorSettings) -> Self {
        self.receptors = settings;
        self
    }

    /// 受け口への受講者の同意を記録した状態で返す（`self` を消費する builder。`with_receptor_settings` と同じく合成の根からだけ使う。
    /// 試験の設定の代役の受け口の有効化が、マウントの前に 1 回だけ使う。TASK-191 2/2）。
    #[must_use]
    pub fn with_receptor_consent(mut self, id: ReceptorId) -> Self {
        self.consent.grant(id);
        self
    }

    /// 受け口への受講者の同意を記録する（同意を求める画面は未実装）。世界状態・`ops` を変えない。
    pub fn grant_receptor_consent(&mut self, id: ReceptorId) {
        self.consent.grant(id);
    }

    /// 受け口への同意を取り消す。
    pub fn revoke_receptor_consent(&mut self, id: ReceptorId) {
        self.consent.revoke(id);
    }

    /// 受け口の有効・無効（既定は無効）。
    pub fn receptor_activation(&self, id: ReceptorId) -> Activation {
        receptor_gate::activation(&self.receptors, &self.consent, id)
    }

    /// 開いた履歴の実行環境に差し替え、導出した値・dirty・進行の宛先を作り直す。
    ///
    /// 下書きの記録の基準は空に戻す。入力欄に文字が残っていれば、次の操作で新しい記録の先頭に下書きとして記録される。
    fn install_recorded(&mut self, recorded: RecordedSession) {
        #[cfg(feature = "test-hooks")]
        {
            self.probe.install_count = self.probe.install_count.saturating_add(1);
        }
        let d = derive(recorded.session());
        // 履歴の読み込み・差し替えは Step に入ったとみなす（spec の D-119）。
        self.step_entered = true;
        self.draft_recorded = String::new();
        self.model.recorded = Some(recorded);
        self.model.projection = d.projection;
        self.model.world = d.world;
        self.model.world_consumed = d.world_consumed;
        self.model.left_hold = self
            .model
            .reduced_motion
            .then(|| self.model.session().and_then(left_hold_of))
            .flatten();
        self.model.left_pane = d.left_pane;
        // 拒否の文面の控えはイベントの位置がキーのため、差し替え前の控えを残さず新しいログから作り直す。
        self.model.judged_texts = d.judged_texts;
        self.model.view_choice = None;
        self.model.done = None;
        self.model.show_before = false;
        // 同意は保存しない。読み込んだ履歴・新しい始まりは常に未同意から始める（無効が既定。D-53）。
        self.consent = LearnerConsent::default();
        // 差し替えた履歴では、前の案内も初回の印も持ち越さない。
        self.model.export_hint = None;
        self.model.secret_warning = Vec::new();
        self.secret_acknowledged.clear();
        self.invalidate_discard();
        self.invalidate_delete();
        // 差し替え前に予約された検出・保存結果が、差し替え後の警告・失敗を書き換えないよう世代を進める。
        self.save_epoch = self.save_epoch.wrapping_add(1);
        self.fresh_start = false;
        self.command_prefix = d.command_prefix;
        self.dirty = self.registry.fields().map(|f| f.name).collect();
        // 前の履歴の応答・左の要約を欄に残さない。文が変わったときだけ積む。
        if !self.live_left.is_empty() {
            self.live_left = String::new();
            self.dirty.push(LIVE_LEFT_FIELD.name);
        }
        self.live_left_key = (None, String::new());
        self.model.left_focus.clear();
        if self.live_response != (0, String::new()) {
            self.live_response = (0, String::new());
            self.dirty.push(LIVE_RESPONSE_FIELD.name);
        }
        // 復習画面も前の履歴のものなので閉じる。
        self.close_review();
        // タブの変化の印も前の履歴のもの（SHELL-5）。この action の前後の比較もしない（`update`）。
        self.clear_pane_marks();
        self.pane_baseline_reset = true;
        // 変換して開いた通知は前の実行環境のものなので、持ち越さない（立て直すのは呼び出し側）。dirty の作り直しの後に消す。
        self.version_notice = false;
        self.refused_notice = None;
        // 書き出しのリンクは前の履歴のものなので外す（`dirty` の作り直しの後に積む）。
        self.clear_export_result();
        // 表示だけのモードも前の履歴のものなので、開ける履歴に替えるときに出る（`dirty` は全 field で作り直し済み）。
        if self.model.view_only.take().is_some() {
            self.dirty.push(HISTORY_DELETE_FIELD.name);
        }
        self.view_only_bytes = None;
        self.view_only_has_draft = false;
        // `shell_notices` は registry の外にあり、dirty の作り直しに入らない。前の通知を DOM から消すため明示して積む（FEND-15）。
        if !self.dirty.contains(&SHELL_NOTICES_FIELD.name) {
            self.dirty.push(SHELL_NOTICES_FIELD.name);
        }
        // 「次の章へ進む」も registry の外にある。前の教材の項目を DOM から消すため明示して積む。
        if !self.dirty.contains(&NEXT_CHAPTER_FIELD.name) {
            self.dirty.push(NEXT_CHAPTER_FIELD.name);
        }
        // チェックポイントの操作も registry の外にある。前の教材の項目を DOM から消すため明示して積む（TASK-529）。
        self.mark_checkpoint_ops();
        // ヒントの操作も registry の外にある。前の教材の項目を DOM から消すため明示して積む（TASK-530）。
        if !self.dirty.contains(&HINT_OPS_FIELD.name) {
            self.dirty.push(HINT_OPS_FIELD.name);
        }
        // 早送りの区画も registry の外にある。「早送り中」が処理中かどうかで変わるので明示して積む（SHELL-24）。
        if !self.dirty.contains(&FAST_FORWARD_FIELD.name) {
            self.dirty.push(FAST_FORWARD_FIELD.name);
        }
        // 上部の教材名・位置も registry の外にある。教材・復元した Step が変わるので明示して積む（TASK-524）。
        if !self.dirty.contains(&TOP_PLACE_FIELD.name) {
            self.dirty.push(TOP_PLACE_FIELD.name);
        }
        // Step の題・do・本文も registry の外にある。前の Step の文字を DOM から消すため明示して積む（TASK-525）。
        if !self.dirty.contains(&STEP_BODY_FIELD.name) {
            self.dirty.push(STEP_BODY_FIELD.name);
        }
        // 差し替え前のタイマーは宛先が違えば `Ignored` を新しいログへ足し、一致すれば読み込み後の処理を進めてしまう。先に無効にする。
        if let Some(reset) = self.tick_reset.as_ref() {
            reset();
        }
        if let (Some(notify), Some(session)) = (self.tick_request.as_ref(), self.model.session()) {
            notify(next_tick(session), self.fast_now());
        }
    }

    /// 教材ごと差し替える（試験の設定だけ）。開始の状態・補完表・導出した値を新しい教材から作り直す。
    ///
    /// 入力欄の有無は構造の違いで mount 後に変えられない。差し替えでは更新せず、構築時の値を保つ。
    /// 早送りの入・切は、教材を開くのと同じく新しい教材の `pack.fast_forward` に戻す（SHELL-25。履歴の差し替えとは別）。
    #[cfg(feature = "test-hooks")]
    fn replace_pack(&mut self, session: Session) {
        self.initial = Some(session.state().clone());
        self.fast_forward = session.ir().pack.fast_forward;
        self.input
            .set_command_table(candidates::command_table(session.ir()));
        let start = RecordedSession::first_start(session.ir());
        self.install_recorded(RecordedSession::new(session, start));
    }

    /// 直近の読み込みの結果（試験の設定だけ）。まだ読み込んでいなければ `None`。
    #[cfg(feature = "test-hooks")]
    pub fn last_import(&self) -> Option<ImportOutcome> {
        self.last_import
    }

    /// 直近の読み込みの結果を JSON にする（種類と理由のコードだけ。内容は含めない）。
    #[cfg(feature = "test-hooks")]
    fn last_import_json(&self) -> serde_json::Value {
        match self.last_import {
            None => serde_json::Value::Null,
            Some(o) => serde_json::json!({
                "verdict": o.as_str(),
                "reason": o.reason().map(|r| ReasonCode::as_str(&r)),
                // 変換して開いたときの違いの軸。それ以外は空（理由コードと同じく固定の名前だけ）。
                "axes": self.probe.last_axes,
            }),
        }
    }

    /// 直近に開いた直後（進行の前）の状態の JSON。開いていなければ `None`（写しの一致の確認用。試験の設定だけ）。
    #[cfg(feature = "test-hooks")]
    pub fn last_import_state_json(&self) -> Option<&str> {
        self.probe.last_state.as_deref()
    }

    /// keydown の probe が受け取った回数（試験用の口が読む）。
    #[cfg(feature = "test-hooks")]
    pub(crate) fn keydown_probe(&self) -> u32 {
        self.input.keydown_probe()
    }

    /// root の中の Esc を受け取った回数（試験用の口が読む）。
    #[cfg(feature = "test-hooks")]
    pub(crate) fn esc_count(&self) -> u32 {
        self.input.esc_count()
    }

    /// 上流からの下書きの配送の回数（試験用の口が読む）。復元の経路（`input.update` の直接呼び出し）は数えない。
    #[cfg(feature = "test-hooks")]
    pub(crate) fn draft_set_count(&self) -> u32 {
        self.draft_set_count
    }

    /// 補完の action を受け取った回数（試験用の口が読む）。
    #[cfg(feature = "test-hooks")]
    pub(crate) fn complete_count(&self) -> u32 {
        self.complete_count
    }

    /// 登録済みの束縛点の現在値を、field 名と組で控える。
    fn bound_snapshot(&self) -> Vec<(&'static str, Option<BoundValue>)> {
        self.registry
            .fields()
            .filter(|f| f.kind == FieldKind::Bound)
            .map(|f| (f.name, self.registry.bound_value(f.name, &self.model)))
            .collect()
    }

    /// core への操作を適用し、変わった field を dirty に積む。未読込なら何もしない。
    ///
    /// 戻りは、今回の操作で拒否の判定（`Judged` の `Rejected`）が出たか。送信の後に下書きを残すかの判断に使う。
    fn apply_engine(&mut self, op: Op) -> bool {
        self.step_engine(|session| events_summary(session.apply(op)))
    }

    /// 早送りが入の間に今の宛先の進行が届いたとき、core の連続適用を 1 区切り（[`FAST_FORWARD_LIMIT`]）だけ行う（EVT-17。SHELL-24）。
    ///
    /// 適用するのは通常の速さで届くのと同じ `Op::Tick` の列で、記録も同じ（SHELL-27）。区切りの後は `step_engine` が次の宛先を
    /// 遅延 0 で通知し、event loop に戻る間に停止（Esc・停止ボタン）を受ける。古い宛先の進行はここに来ず `apply_engine` が `Ignored` にする。
    fn fast_forward_engine(&mut self) {
        self.step_engine(|session| {
            events_summary(&session.fast_forward(FAST_FORWARD_LIMIT).events)
        });
    }

    /// 送信の本文を記録してから、操作プロファイルの接頭辞で分類して適用する。戻りは `apply_engine` と同じ。
    fn submit_engine(&mut self, prefix: &str, text: String) -> bool {
        self.step_engine(|session| events_summary(session.submit(prefix, text)))
    }

    /// 再読み込みの模擬（試験の設定だけ）。`apply_engine` と同じ後処理を行い、新しい世代の宛先を通知する。
    /// 記録（`ops`）にも `Reload` を足す（SAVE-4）。
    ///
    /// 再読み込みの前に glue が予約したタイマーは取り消されず、古い宛先のまま後から届く。届いた分は core が
    /// `Ignored(Stale)` として記録する（EVT-6・EVT-8・EVT-12）。
    #[cfg(feature = "test-hooks")]
    fn reload_engine(&mut self) {
        self.step_engine(|session| events_summary(session.reload()));
    }

    /// `Session` を 1 段進める共通の後処理。`f` が返したイベント列を使い、projection・world・dirty・宛先の通知を更新する。
    /// 状態を変える口（`apply_engine`・`reload_engine`）だけが呼ぶ。未読込なら何もしない。戻りは拒否の判定が出たか。
    fn step_engine(&mut self, f: impl FnOnce(&mut RecordedSession) -> (usize, bool)) -> bool {
        if self.model.recorded.is_none() {
            return false;
        }
        let before = self.bound_snapshot();
        let prev_view = self.model.selected_view();
        let prev_screen = self.model.screen_step().cloned();
        let prev_step = self
            .model
            .session()
            .and_then(|s| s.state().run.current.clone());
        let Some(recorded) = self.model.recorded.as_mut() else {
            return false;
        };
        let len_before = recorded.session().log().len();
        let (returned, rejected) = f(recorded);
        self.history_changed = true;
        // 区切り（[`ends_hold`]。停止・移動・開始・復帰・遷移の上限など）を含む操作では控えを外して今の世界状態を描き、
        // 処理中なら（復帰だけ）次の操作から控える。左の変化の要約は、その操作の分だけで作る（EVT-19。#2218 の判断）。
        let boundary = recorded
            .session()
            .log()
            .get(len_before..)
            .is_some_and(|ev| ev.iter().any(ends_hold));
        // 今の Step に入った操作か（処理中なら `wait` の Step に着いた。移動・開始〔X1〕でも、最後の進行の達成から続けて
        // 入った〔X2〕のでも同じ）。#2221 の決定で区間の区切りにし、入った操作の後を新しい基準に置く。前の区間の控えは、
        // 区切りでない終わりと同じに外して控えとの差で 1 回だけ描く（再読み込みの `left_hold_of` も入った操作の後から控える）。
        let entered_now = {
            let s = recorded.session();
            let current = s.state().run.current.as_ref();
            s.log().get(len_before..).is_some_and(|ev| {
                ev.iter()
                    .any(|e| matches!(e, Event::Entered { at } if Some(&at.step) == current))
            })
        };
        // 動きを抑える設定で処理中になったら、左が描く値を処理の前のまま控え、処理中でなくなった操作で外す（EVT-19。
        // #984 の決定。区間は `busy` が `Some` の間で、結果は処理中でなくなった時点の世界状態）。控えは読み取りの口から作る
        // （左の状態を書く形は `pane_isolation` の試験が固定している）。
        let reduce_busy = self.model.reduced_motion
            && self
                .model
                .session()
                .is_some_and(|s| s.state().run.busy.is_some());
        // Step に入った: 前後で現在の Step が変わった（チェックポイントからの復帰は `Restored` だけで `Entered` を出さない）か、
        // 入った記録がある（同じ Step への入り直し。core の `go_to.rs`）。spec の D-119。
        self.step_entered |= entered_now
            || self.model.session().map(|s| s.state().run.current.as_ref())
                != Some(prev_step.as_ref());
        let hold = reduce_busy && !boundary && !entered_now;
        if hold && self.model.left_hold.is_none() {
            self.model.left_hold = Some(LeftHold::new(
                self.model.world(),
                self.model.projection(),
                len_before,
            ));
        }
        let released = if hold {
            None
        } else {
            self.model.left_hold.take()
        };
        let Some(recorded) = self.model.recorded.as_ref() else {
            return rejected;
        };
        let session = recorded.session();
        // extend はログの全体を受け取る（処理済みの先頭は読み飛ばす）。返ったイベントの列を渡さない。
        let log = session.log();
        self.model.projection.extend(log);
        let changed = returned > 0 || log.len() != len_before;
        // 拒否の理由の文面は、適用の直後（拒否は状態を変えないため、判定の直前と同じ状態）でだけ作れる。
        record_judged_texts(&mut self.model.judged_texts, session, len_before);
        // 世界状態も同じ列から、未処理の分だけ導く。session の借用中のため、欄ごとに触る。
        let from = self.model.world_consumed.min(log.len());
        replay_changes(&mut self.model.world, &log[from..]);
        self.model.world_consumed = log.len();
        // 区切りの後も処理中なら（復帰・`wait` の Step の停止）か、処理を持つ `wait` の Step に入ったなら、この操作の後を次の区間の基準として控える。次の操作で処理が終わっても、
        // 件数はこの基準との差分で数える（再読み込みの `left_hold_of` も区切りの操作の後から控える）。
        // 基準の位置は再読み込みと同じ `hold_from` で求める（`Changed` の後ろの記録は世界状態と印を変えない）。
        if let (true, Some(current)) = (
            reduce_busy && (boundary || entered_now),
            session.state().run.current.as_ref(),
        ) {
            let base = LeftHold::new(
                self.model.world(),
                self.model.projection(),
                hold_from(log, current),
            );
            self.model.left_hold = Some(base);
        }
        // 左の中身が変わった操作では「後」へ戻す（#2390）。拒否・進行など左が変わらない操作では、見ている側を保つ。
        // 左を控えている間は描く中身が変わらないので、外した操作で戻す。
        if !hold
            && (released.is_some()
                || log.get(len_before..).is_some_and(|ev| {
                    ev.iter().any(|e| {
                        matches!(e, Event::Changed { .. } | Event::Entered { .. }) || ends_hold(e)
                    })
                }))
        {
            self.model.show_before = false;
        }
        // 1 回の応答で伸びた行から `live-response` の文を求める。数える行（契約 `a11y`）が 1 つ以上なら、
        // 行の数にかかわらず通し番号を 1 進めて 1 回だけ更新する（A11Y-6）。`received`・`progress` だけなら触らない。
        let from_event = len_before.min(log.len());
        let lines: Vec<_> = log[from_event..]
            .iter()
            .enumerate()
            .filter_map(|(i, e)| {
                let idx = u32::try_from(from_event + i).ok()?;
                let t = self.model.judged_texts.get(&idx).map(String::as_str);
                crate::log_lines::line_from_event(e, t)
            })
            .collect();
        if let Some(summary) = crate::live_region::response_summary(&lines) {
            let seq = self.live_response.0.saturating_add(1);
            self.live_response = (seq, crate::live_region::response_text(seq, &summary));
            if !self.dirty.contains(&LIVE_RESPONSE_FIELD.name) {
                self.dirty.push(LIVE_RESPONSE_FIELD.name);
            }
        }
        // 達成して離れたら完了の表示で止まる。復帰など区切りの操作では閉じ、チェックポイントの保存では残す。
        // 左の `root`（[`HostModel::left_root`]）が画面の Step とビューの選択で決まるため、両方を `live-left` より先に決める。
        let ev = &log[from_event..];
        if let Some(step) = crate::step_done::done_step(session, prev_step.as_ref(), ev) {
            self.model.done = Some(step);
        } else if ev
            .iter()
            .any(|e| ends_hold(e) || matches!(e, Event::Reloaded { .. }))
        {
            self.model.done = None;
        }
        // 画面の Step が選んだときの Step と違えば、ビューの選択を捨てる（ART-12。移動すると宣言の先頭に戻る）。
        // 読まないだけで残すと、元の Step へ戻ったときに以前の選択が戻ってしまう。Step を変える口はすべてここを通り、
        // 差し替え（`install_recorded`）と構築は選択を持たずに始める。dirty は下の `changed` が list をすべて積む。
        if self
            .model
            .view_choice
            .as_ref()
            .is_some_and(|c| Some(&c.step) != self.model.screen_step())
        {
            self.model.view_choice = None;
        }
        // 左の変化の要約（A11Y-8）。同じ文なら積まず、DOM に書かない。件数は今のビューの `root` の下だけを数える。
        // `root` は画面の Step と選択を決めた後の値（描画の `ArtifactPart` と同じ）。
        let root = self.model.left_root();
        // `session` が `model.recorded` を借用中のため、`projection` は欄で直接借りる（別の欄で衝突しない）。
        let proj = &self.model.projection;
        // 入力の変化も基準点も無い更新では `None`（今の文を保つ）。左を控えている間は作らず、外した操作で控えた位置からの
        // 全体で 1 回だけ作る（EVT-19）。
        // 区切りで外したときは控えた区間の要約を捨て、その操作の分だけで作る。その分に入力の変化も基準点も無くても
        // 空にする（遷移の上限の巻き戻しなど。控えた区間の変化を入力の成果として残さない）。
        let discarded = boundary && released.is_some();
        let released = released.filter(|_| !boundary);
        // 区切りでなく外した操作は、処理の区間の終わりで 1 区間に 1 回だけ来る。前の区間と同じ文（同じ Step・同じ件数）でも
        // 別の通知として書く（A11Y-8。#2218）。同じ文を積まない比較は、区間の中の更新の重複だけを除く。
        let interval_end = released.is_some();
        // 区切りを含む操作では、最後の区切りのイベントから作る（#2218）。早送り・復帰など、1 回の操作に区切りより前の
        // 進行がまとまっていても、区切りで取り消された途中の入力の変化を要約に入れない。区切りでなければ操作の分の全体。
        let left_from = match released.as_ref() {
            Some(h) => h.log_from.min(log.len()),
            None => log[from_event..]
                .iter()
                .rposition(ends_hold)
                .map_or(from_event, |i| from_event + i),
        };
        // 外した操作では、件数を控えた世界状態と今の世界状態の差で数える（途中で打ち消された変更は数えない）。
        let summary = |events: &[Event]| match released.as_ref() {
            Some(h) => crate::live_region::left_summary_counted(
                events,
                world_diff(&h.world, &self.model.world, root),
                session.ir(),
            ),
            None => crate::live_region::left_summary(events, proj.review(), session.ir(), root),
        };
        let empty = || crate::live_region::LeftSummary {
            step: None,
            text: String::new(),
        };
        if let Some(left) = (!hold)
            .then(|| summary(&log[left_from..]).or_else(|| discarded.then(empty)))
            .flatten()
        {
            // 寄せ先は文の比較と別に毎回この区間から決め直す（空の文なら空）。同じ Step・同じ件数で文を書かない更新でも、
            // 前の操作の経路が残って印の外へずれないようにする。
            let focus = if left.text.is_empty() {
                BTreeSet::new()
            } else {
                crate::live_region::left_focus(&log[left_from..], self.model.left_marks())
            };
            let key = (left.step, left.text);
            if key != self.live_left_key || (interval_end && !key.1.is_empty()) {
                if key.1.is_empty() {
                    self.live_left = String::new();
                } else {
                    self.live_left_seq = self.live_left_seq.saturating_add(1);
                    self.live_left = crate::live_region::left_numbered(self.live_left_seq, &key.1);
                }
                self.live_left_key = key;
                if !self.dirty.contains(&LIVE_LEFT_FIELD.name) {
                    self.dirty.push(LIVE_LEFT_FIELD.name);
                }
            }
            let kind = self.model.selected_view();
            replace_left_focus(&mut self.model.left_focus, kind, &mut self.dirty, focus);
        } else if !hold {
            // 文を作らない更新でも、印が消えた経路は寄せ先から外す（寄せ先は常に印の部分集合）。
            let marks = self.model.left_marks();
            let kept = self
                .model
                .left_focus
                .iter()
                .filter(|p| marks.iter().any(|m| &m.path == *p))
                .cloned()
                .collect();
            let kind = self.model.selected_view();
            replace_left_focus(&mut self.model.left_focus, kind, &mut self.dirty, kept);
        }
        // 今の操作で伸びたログに章の終わりがあれば、書き出しを案内する（SAVE-29。起動時に復元した分は見ない）。
        if chapter_end_in(session.ir(), &log[len_before.min(log.len())..]) {
            self.model.export_hint = Some(ExportHint::ChapterEnd);
        }
        for (name, old) in before {
            if self.registry.bound_value(name, &self.model) != old {
                self.dirty.push(name);
            }
        }
        // 次の進行の宛先を通知する（`None` も渡す。予約済みの印を glue が消すため）。
        if let Some(notify) = self.tick_request.as_ref() {
            notify(self.next_tick(), self.fast_now());
        }
        if changed {
            self.save_due = true;
            self.push_changed_lists(prev_view, prev_screen, hold);
        }
        rejected
    }

    /// ログが伸びたときに dirty へ積む keyed list を決める（ART-5・ART-12）。
    ///
    /// ビューの list 7 本は `dirty_list_fields` で絞る（ビューが変われば旧と新、同じなら今のビューだけ）。
    /// 選択のボタンの list は、Step かビューが変わったときだけ積む（宣言の集合は Step で決まるため）。
    /// それ以外の list（ログ・選択肢・候補など）は従来どおりすべて積む。行の中身が変わったかは再導出せず
    /// `changed`（ログが伸びた）で代用する。行は世界状態と印だけから導かれ、どちらもログが伸びたときにしか
    /// 変わらない。迷う側は積みすぎる側で、束縛点として解決できるため全再描画にはならない。
    /// 動きを抑える設定で左を控えている間（`hold`）は、左が描く世界状態・印が操作の前と同じなので、ビューが
    /// 変わらない限りビューの list を積まない（EVT-19。控えを外した操作・区切りでは積む）。
    fn push_changed_lists(&mut self, prev_view: ViewKind, prev_step: Option<StepUid>, hold: bool) {
        let next_view = self.model.selected_view();
        let next_step = self.model.screen_step().cloned();
        let view_lists: Vec<&'static str> = VIEW_LIST_FIELDS.iter().map(|f| f.name).collect();
        let narrowed = dirty_list_fields(Some(prev_view), Some(next_view), !hold);
        let select_changed = prev_step != next_step || prev_view != next_view;
        let lists: Vec<&'static str> = self
            .registry
            .fields()
            .filter(|f| f.kind == FieldKind::KeyedList)
            .map(|f| f.name)
            .filter(|n| {
                if view_lists.contains(n) {
                    narrowed.contains(n)
                } else if *n == view_select::VIEW_SELECT_FIELD.name {
                    select_changed
                } else {
                    true
                }
            })
            .collect();
        self.dirty.extend(lists);
    }

    /// 早送りが入で、今の宛先の進行が届いたときだけ連続適用に回す。古い宛先・他の操作は 1 件だけ適用する（SHELL-27）。
    fn engine_action(&mut self, op: Op) {
        match op {
            Op::Tick(addr) if self.fast_now() && self.next_tick().as_ref() == Some(&addr) => {
                self.fast_forward_engine();
            }
            op => {
                self.apply_engine(op);
            }
        }
    }

    /// 「次へ」。完了の表示を閉じ、今の Step に入ったときと同じ後処理（フォーカス・進行の開始）をする。
    /// 閉じた後の 2 度押しでは何もしない。
    fn next_step(&mut self) {
        if self.model.done.is_none() {
            return;
        }
        let before = self.bound_snapshot();
        let prev_view = self.model.selected_view();
        let prev_screen = self.model.done.take();
        self.model.view_choice = None;
        self.model.show_before = false;
        self.step_entered = true;
        for (name, old) in before {
            if self.registry.bound_value(name, &self.model) != old {
                self.dirty.push(name);
            }
        }
        if let Some(notify) = self.tick_request.as_ref() {
            notify(self.next_tick(), self.fast_now());
        }
        self.push_changed_lists(prev_view, prev_screen, false);
    }

    /// ビューを選ぶ。session があり、今の Step の宣言に含まれ、今の選択と違うときだけ状態を変える。
    /// dirty は旧と新のビューの list と選択のボタンの list である（上流が親の属性を同期する束縛点）。
    fn select_view(&mut self, kind: ViewKind) {
        let Some(session) = self.model.session() else {
            return;
        };
        let Some(step) = self.model.screen_step().cloned() else {
            return;
        };
        let views = view_select::declared_views(session, Some(&step));
        let declared = declared_kinds(&views);
        if !view_select::selectable(self.model.left_pane.view_tabs, &declared).contains(&kind) {
            return;
        }
        let prev = self.model.selected_view();
        if prev == kind {
            return;
        }
        let prev_phase = self.model.left_phase();
        self.model.view_choice = Some(ViewChoice { step, kind });
        self.dirty
            .extend(dirty_list_fields(Some(prev), Some(kind), false));
        self.dirty.push(view_select::VIEW_SELECT_FIELD.name);
        // 切り替えの有無はビューの `root` で変わる（[`HostModel::left_phase`]）。
        if self.model.left_phase() != prev_phase {
            self.dirty.push(left_phase::LEFT_PHASE_FIELD.name);
        }
    }

    /// 左の操作の前と後を切り替える（#2390）。切り替えが出ていて、今と違う側のときだけ状態を変える。
    fn select_phase(&mut self, phase: Phase) {
        if self.model.left_phase().is_none_or(|now| now == phase) {
            return;
        }
        self.model.show_before = phase == Phase::Before;
        let kind = self.model.selected_view();
        self.dirty
            .extend(dirty_list_fields(Some(kind), Some(kind), true));
        self.dirty.push(left_phase::LEFT_PHASE_FIELD.name);
    }

    /// 表示だけのモードに入る（VER-8・TASK-176 1/2）。実行環境は差し替えず、理由と読み込んだバイト列の控えだけを持つ。
    ///
    /// 以後の操作の関門は `update`、保存の停止は `history_to_save`、書き出しは `export_live` が見る。
    /// 予約済みの進行のタイマーは無効にし、宛先も取り下げる。通知欄の field を dirty に積む。
    fn enter_view_only(&mut self, code: LoadReason, bytes: Vec<u8>) {
        self.next_step();
        // 「次の章へ進む」が出ていたかは、表示だけに入る前に調べる。
        let offered = self.chapter_end_offer().is_some();
        let ops_shown = self.checkpoint_offer() != CheckpointOffer::default();
        let hint_before = self.hint_offer();
        let ff_before = self.fast_forward_offer();
        let insert_before = self.insert_offer();
        self.model.view_only = Some(code);
        // 「入力欄に入れる」ボタンも表示だけの間は出さない。
        self.mark_insert_change(insert_before);
        // 理由の欄は教材の画面ごと隠れるので、知らせは読み上げ用の欄からも伝える。
        self.live_response.1 = VIEW_ONLY_NOTICE.to_owned();
        for name in [TOP_PLACE_FIELD.name, LIVE_RESPONSE_FIELD.name] {
            if !self.dirty.contains(&name) {
                self.dirty.push(name);
            }
        }
        self.view_only_has_draft = bytes_include_unsent_draft(&bytes);
        self.view_only_bytes = Some(bytes);
        // 開いた記録は復習画面で見せる。`update` を経由しない切り替えでも、前の記録の復習が残らないように開き直す（#1111）。
        self.review_from_chapter_end = false;
        self.open_review();
        self.clear_export_result();
        // 保持中の警告・破棄要求・予約済みの検出と保存は、表示だけの間に状態・ログを差し替えさせない（`install_recorded` と同じ世代の進め方）。
        self.set_secret_warning(Vec::new());
        self.invalidate_discard();
        self.invalidate_delete();
        self.save_epoch = self.save_epoch.wrapping_add(1);
        for name in [VIEW_ONLY_NOTICE_FIELD, HISTORY_DELETE_FIELD.name] {
            if !self.dirty.contains(&name) {
                self.dirty.push(name);
            }
        }
        // 「次の章へ進む」は表示だけの間は出さない。`update` を経由しない公開 API からの切り替えでも、出ていた項目の削除を通知する（FEND-3）。出ていなかったときは変えない（SAVE-19）。
        if offered && !self.dirty.contains(&NEXT_CHAPTER_FIELD.name) {
            self.dirty.push(NEXT_CHAPTER_FIELD.name);
        }
        // チェックポイントの操作も表示だけの間は出さない。出ていたときだけ削除を通知する。
        if ops_shown {
            self.mark_checkpoint_ops();
        }
        // ヒントのボタンも同じ。表示だけの間はボタンを消し、開いた段は残す。
        if self.hint_offer() != hint_before && !self.dirty.contains(&HINT_OPS_FIELD.name) {
            self.dirty.push(HINT_OPS_FIELD.name);
        }
        // 早送りのボタンも表示だけの間は出さない。入・切の文字は残す。
        if self.fast_forward_offer() != ff_before && !self.dirty.contains(&FAST_FORWARD_FIELD.name)
        {
            self.dirty.push(FAST_FORWARD_FIELD.name);
        }
        if let Some(reset) = self.tick_reset.as_ref() {
            reset();
        }
        if let Some(notify) = self.tick_request.as_ref() {
            notify(None, self.fast_now());
        }
    }

    /// 上部に出す教材名・教材の ID・位置（章の題（無ければ ID）と M / K。D-151）。表示だけのモードでも、復元した Step の位置を出す。
    /// 位置は導けないとき `None`（出さない）。session が無いときは全体が `None`。
    fn top_place(&self) -> Option<TopPlace> {
        let s = self.model.session()?;
        let ir = s.ir();
        let pos = self
            .model
            .screen_step()
            .and_then(|uid| crate::top_position::top_position(ir, &uid.0))
            .map(|(c, p)| (crate::top_position::chapter_name(ir, &c).to_owned(), p));
        Some((
            ir.pack.title.clone(),
            ir.pack.id.clone(),
            pos,
            self.review.is_some(),
        ))
    }

    /// 復習画面を開く。session が無いときは何もしない。
    fn open_review(&mut self) {
        let (Some(rec), Some(initial)) = (self.model.recorded.as_ref(), self.initial.as_ref())
        else {
            return;
        };
        let ir = rec.session().ir();
        self.old_version = self
            .view_only_bytes
            .as_deref()
            .and_then(|bytes| self.old_version_of(ir, bytes));
        self.review = Some(match self.view_only_bytes.as_deref() {
            None => review_content(ir, initial.clone(), rec.ops()),
            Some(bytes) => {
                let (state, steps) = past_review(ir, initial, bytes)
                    .map(|(past, state, steps)| ((past, state), steps))
                    .unzip();
                self.past_state = state;
                Ok(steps.unwrap_or_default())
            }
        });
        self.dirty.push(REVIEW_SCREEN_FIELD.name);
    }

    /// 見るだけで開いた記録の旧版の URL。理由が `content_major` のときだけ求める（D-52。ほかの理由では旧版が残らない）。
    fn old_version_of(&self, ir: &Ir, bytes: &[u8]) -> Option<String> {
        if self.model.view_only != Some(LoadReason::ContentMajor) {
            return None;
        }
        let env = parse_history_json(bytes)
            .and_then(parse_history_envelope)
            .ok()?;
        let record = Version3::parse(&env.versions.content)?;
        let opening = Version3::parse(&ir.pack.version)?;
        old_version_href(
            self.delivery.as_ref()?,
            record.major,
            opening.major,
            &env.start,
        )
    }

    /// 復習画面を閉じる。閉じているときは何もしない。
    fn close_review(&mut self) {
        self.past_state = None;
        self.old_version = None;
        if self.review.take().is_some() {
            self.dirty.push(REVIEW_SCREEN_FIELD.name);
        }
    }

    /// 復習画面を受講者の操作で閉じ、開いたボタンへフォーカスを戻させる（章の終わりのボタンは、その位置まで画面も戻る）。
    fn leave_review(&mut self) {
        self.close_review();
        self.request_review_focus(self.review_from_chapter_end);
    }

    fn request_review_focus(&self, chapter_end: bool) {
        if let Some(f) = self.review_focus_request.as_ref() {
            f(chapter_end);
        }
    }

    /// [`Self::top_place`] を描く keyed list。session が無いときは項目 0 件。
    fn top_place_node(&self) -> Node {
        match self.top_place() {
            Some((title, id, pos, review)) => crate::shell_frame::top_place_list(
                Some(title.as_str()),
                &id,
                pos.as_ref().map(|(c, p)| (c.as_str(), *p)),
                review,
            ),
            None => crate::shell_frame::top_place_list(None, "", None, false),
        }
    }

    /// 題・`do`・本文を描く keyed list。session が無いときは項目 0 件。表示だけのモードでも復元した Step を出す。
    fn step_text_node(&self) -> Node {
        let t = self
            .model
            .session()
            .and_then(|s| crate::step_body::step_text(s, self.model.done()));
        crate::step_body::step_text_list(t.as_ref(), self.insert_offer())
    }

    /// 「入力欄に入れる」ボタンが使えるか（下書きが空か）。表示だけの間と入力欄なしの教材ではボタンを出さない（`None`）。
    fn insert_offer(&self) -> Option<bool> {
        (self.model.view_only.is_none()
            && self.model.done.is_none()
            && self.input.shows_input_area())
        .then(|| self.input.draft().is_empty())
    }

    /// ボタンの提示が変わり、今の本文に「例」があれば、本文を dirty に積む。
    fn mark_insert_change(&mut self, before: Option<bool>) {
        if self.insert_offer() != before
            && !self.dirty.contains(&STEP_BODY_FIELD.name)
            && self
                .model
                .session()
                .is_some_and(|s| crate::step_body::example_text(s, 0).is_some())
        {
            self.dirty.push(STEP_BODY_FIELD.name);
        }
    }

    /// 本文の表示を決める値（現在の uid・案内レベル・達成の知らせ・`answer` の確認待ちか）。
    fn step_text_key(&self) -> Option<crate::step_body::StepTextKey> {
        self.model
            .session()
            .and_then(crate::step_body::step_text_key)
    }

    /// 今提示する章の終わりのボタン。表示だけの間と session が無いときは出さない（fail-closed。update が押下を捨てるため）。
    fn chapter_end_offer(&self) -> Option<ChapterEnd> {
        if self.model.view_only.is_some() {
            return None;
        }
        let s = self.model.session()?;
        chapter_end(s.ir(), s.state())
    }

    /// 保存のボタンと、メニューの中の「復習」・チェックポイントの一覧を dirty に積む。3 つとも session と表示だけのモードで出し入れが決まる。
    fn mark_checkpoint_ops(&mut self) {
        for f in [
            CHECKPOINT_OPS_FIELD,
            CHECKPOINT_LIST_FIELD,
            MENU_REVIEW_FIELD,
        ] {
            if !self.dirty.contains(&f.name) {
                self.dirty.push(f.name);
            }
        }
    }

    /// 今提示するチェックポイントの操作。表示だけの間と session が無いときは空（fail-closed。update が押下を捨てるため）。
    fn checkpoint_offer(&self) -> CheckpointOffer {
        if self.model.view_only.is_some() {
            return CheckpointOffer::default();
        }
        match self.model.session() {
            Some(s) => crate::checkpoint_ops::offer(s.ir(), s.state(), self.checkpoint_page),
            None => CheckpointOffer::default(),
        }
    }

    /// 今提示するヒントの操作。session が無いときは空。表示だけの間はボタンを出さず（押下は allowlist が捨てる）、
    /// 復元した状態で開いた段の閲覧だけを残す（TASK-530）。
    fn hint_offer(&self) -> HintOffer {
        match self.model.live_session() {
            Some(s) => {
                let mut o = crate::hint_ops::offer(s.ir(), s.state());
                if self.model.view_only.is_some() {
                    o.can_open = false;
                }
                o
            }
            None => HintOffer::default(),
        }
    }

    /// 今提示する早送りの区画。入・切の文字は常に出し、ボタンは表示だけの間と session が無いときは出さない（押下は allowlist が捨てる）。
    /// 「早送り中」は入かつ処理中だけ（表示だけの間は進行が届かないので出さない）。
    fn fast_forward_offer(&self) -> FastForwardOffer {
        let live = self.model.session().is_some() && self.model.view_only.is_none();
        let pinned = live && self.step_normal_speed();
        FastForwardOffer {
            on: self.fast_forward,
            can_toggle: live && !pinned,
            pinned,
            // 固定の Step では SHELL-26 の文言だけを出す（同じ場所に文言を 2 つ並べない。`docs/testing.md` 5.564）。
            reduced: live && !pinned && self.model.reduced_motion,
            active: self.fast_now() && live && self.is_busy(),
        }
    }

    /// 画面の Step が `normal_speed`（通常の速さに固定）か。範囲は Step 全体で、入力待ちの間も含む（SHELL-26）。
    fn step_normal_speed(&self) -> bool {
        self.model.session().is_some_and(|s| {
            self.model.screen_step().is_some_and(|uid| {
                s.ir()
                    .nodes
                    .iter()
                    .find(|n| n.uid == uid.0)
                    .is_some_and(|n| n.step.normal_speed)
            })
        })
    }

    /// いま早送りで進めるか。入で、動きを抑える設定でなく、今の Step が固定でないとき。予約の印（待たない）と連続適用の判断に使う。
    /// 動きを抑える設定では入でも通常の速さで進め、入・切の値は保つ（SHELL-29。#1049 の決定 Q1。`docs/testing.md` 5.564）。
    fn fast_now(&self) -> bool {
        self.fast_forward && !self.model.reduced_motion && !self.step_normal_speed()
    }

    /// 変換して開いた通知の表示を替える。同じ値なら何もしない。表示の状態だけで、保存・履歴は起こさない。
    ///
    /// `install_recorded` の後（dirty が全 field で作り直された後）に呼ぶ。そのとき `shell_notices` は `install_recorded` が dirty に積み済みなので重ねて積まない。
    fn set_version_notice(&mut self, on: bool) {
        if self.version_notice != on {
            self.version_notice = on;
            if !self.dirty.contains(&SHELL_NOTICES_FIELD.name) {
                self.dirty.push(SHELL_NOTICES_FIELD.name);
            }
        }
    }

    /// ブラウザの案内の表示を替える。同じ値なら何もしない。`store` は閉じた記録の書き先（起動の配線が渡す）。
    ///
    /// 起動の配線から 1 回呼ぶ想定で、`update` の外なので変わったときは `shell_notices` を自分で積む。
    pub fn set_browser_notice(&mut self, show: bool, store: Option<Box<dyn SyncKv>>) {
        self.browser_store = store;
        if self.browser_notice != show {
            self.browser_notice = show;
            if !self.dirty.contains(&SHELL_NOTICES_FIELD.name) {
                self.dirty.push(SHELL_NOTICES_FIELD.name);
            }
        }
    }

    /// ブラウザの案内を閉じる。出ているときだけ消し、閉じた記録を書く（失敗は無視。そのページでは閉じたままにする）。
    fn dismiss_browser_notice(&mut self) {
        if !self.browser_notice {
            return;
        }
        self.browser_notice = false;
        if let Some(store) = self.browser_store.as_ref() {
            let _ = store.set(
                crate::browser_notice::BROWSER_NOTICE_KEY,
                crate::browser_notice::DISMISSED,
            );
        }
        if !self.dirty.contains(&SHELL_NOTICES_FIELD.name) {
            self.dirty.push(SHELL_NOTICES_FIELD.name);
        }
    }

    /// 開かない履歴の通知を替える。同じ値なら何もしない。表示の状態だけで、保存・履歴は起こさない。
    ///
    /// 読み込みは `install_recorded` を通らず `update` が先頭で dirty を空にするため、変えたときは `shell_notices` を自分で積む。
    fn set_refused_notice(&mut self, notice: Option<RefusedNotice>) {
        if self.refused_notice != notice {
            self.refused_notice = notice;
            if !self.dirty.contains(&SHELL_NOTICES_FIELD.name) {
                self.dirty.push(SHELL_NOTICES_FIELD.name);
            }
        }
    }

    /// 起動時に壊れていた履歴の理由を替える。同じ値なら何もしない。表示の状態だけで、保存・履歴は起こさない。
    fn set_boot_corrupt(&mut self, reason: Option<LoadReason>) {
        if self.boot_corrupt != reason {
            self.boot_corrupt = reason;
            if !self.dirty.contains(&SHELL_NOTICES_FIELD.name) {
                self.dirty.push(SHELL_NOTICES_FIELD.name);
            }
        }
    }

    /// 削除の確認待ちの印を替える。変わったときだけ通知欄を dirty に積む（確認の通知の出し入れ。TASK-539 1/2）。
    /// 表示の状態だけで、保存・履歴は起こさない。
    fn set_delete_pending(&mut self, pending: bool) {
        if self.delete_pending != pending {
            self.delete_pending = pending;
            // 新しい確認（または取り下げ）では前の失敗の表示を残さない。失敗の再提示は `finish_delete` が確認を立てた後に足す。
            self.delete_failed = false;
            if !self.dirty.contains(&SHELL_NOTICES_FIELD.name) {
                self.dirty.push(SHELL_NOTICES_FIELD.name);
            }
        }
    }

    /// 出ている選択肢・承認のボタンの段（`offers::OffersPart` と同じ条件）。入力段は `Some(true)`、確認段は
    /// `Some(false)`、ボタンが無ければ `None`。段が変わるとボタンは作り直される（keyed list のキーが段で分かれる）。
    fn answer_buttons_stage(&self) -> Option<bool> {
        let s = self.model.live_session()?;
        if !crate::offers::answer_offers(s).is_empty() {
            return Some(false);
        }
        if !crate::offers::input_choice_offers(s).is_empty() {
            return Some(true);
        }
        crate::offers::approval_offers(s)
            .first()
            .map(|o| o.input_stage)
    }

    /// 右のエリア（操作）の列。「答えのボタン」「入力と送信」「結果」の順に並べる（#2295・#2517）。
    /// - 答えのボタン: 選択肢・承認のボタン（`Offers`）。答えに使う部品なので入力欄より前に置く
    /// - 入力と送信: 入力欄の `main`（入力欄・送信・処理中だけ見える停止と早送り（SHELL-24）・操作の説明）
    /// - 結果: 残りの部品を登録順に並べ、ログの部品（状態表示とログ）の直後に送信済みの一覧（`log-list`）を置く
    fn right_column(&self, parts: Vec<(PartKind, Node)>) -> Vec<Node> {
        let (offers, parts): (Vec<_>, Vec<_>) =
            parts.into_iter().partition(|(k, _)| *k == PartKind::Offers);
        let mut right: Vec<Node> = offers.into_iter().map(|(_, n)| n).collect();
        right.push(self.input.input_main(
            crate::run_status::run_status(self.model.live_session()),
            fast_forward_section(&self.fast_forward_offer()),
        ));
        let mut log_placed = false;
        for (kind, node) in parts {
            right.push(node);
            if kind == PartKind::Log {
                right.push(self.input.log_view());
                log_placed = true;
            }
        }
        // ログの部品を登録しない登録簿でも、送信済みの一覧は結果の群（部品の後ろ）に置く。
        if !log_placed {
            right.push(self.input.log_view());
        }
        right
    }

    /// タブの領域の描画から `hidden` の要素（読み取り用の数の欄など）を除いたもの（SHELL-5 の変化の判定に使う）。
    /// 画面に出るものだけを比べるため、教材の設定（`world_list: hidden`）や動きを抑える設定で出ない行は変化にならない。
    fn pane_shown(&self, tab: PaneTab) -> Vec<Node> {
        fn strip(n: &Node) -> Option<Node> {
            match n {
                Node::Element {
                    tag,
                    attrs,
                    children,
                } => (!attrs.iter().any(|(k, _)| k == "hidden")).then(|| Node::Element {
                    tag,
                    attrs: attrs.clone(),
                    children: children.iter().filter_map(strip).collect(),
                }),
                other => Some(other.clone()),
            }
        }
        let nodes = match tab {
            PaneTab::Artifacts => self
                .registry
                .view(PartKind::ArtifactView, &self.model)
                .into_iter()
                .collect(),
            PaneTab::Ops => self.right_column(
                self.registry
                    .views(&self.model)
                    .into_iter()
                    .filter(|(k, _)| {
                        crate::shell_frame::pane_of(*k) == crate::shell::PaneMount::Right
                    })
                    .collect(),
            ),
        };
        nodes.iter().filter_map(strip).collect()
    }

    /// 見えていない側（選ばれておらず、まだ印も無いタブ）の領域の描画。画面に出るものだけで変化を判定するため、
    /// 見えている側は描かない（印を付けないので比べる必要が無い）。幅 960px 以上（`wide`。#2214）では両方が見えるので空。
    fn unseen_panes(&self) -> Vec<(PaneTab, Vec<Node>)> {
        PaneTab::ALL
            .into_iter()
            .filter(|t| !self.wide && *t != self.pane && !self.pane_changed.contains(t))
            .map(|t| (t, self.pane_shown(t)))
            .collect()
    }

    /// [`Self::unseen_panes`] の前の描画と今の描画が違うタブに印を付ける（SHELL-5）。
    fn mark_unseen_changes(&mut self, before: Vec<(PaneTab, Vec<Node>)>) {
        for (tab, nodes) in before {
            if nodes != self.pane_shown(tab) {
                self.mark_pane_changed(tab);
            }
        }
    }

    /// タブの変化の印をすべて消す（SHELL-5）。消したときだけ tablist を積む。
    fn clear_pane_marks(&mut self) {
        if !self.pane_changed.is_empty() {
            self.pane_changed.clear();
            if !self.dirty.contains(&PANE_TABS_FIELD.name) {
                self.dirty.push(PANE_TABS_FIELD.name);
            }
        }
    }

    /// 選ばれていないタブに変化の印を付ける（SHELL-5）。選ばれているタブ・印のあるタブと、両方が見える幅（`wide`）では何もしない。
    fn mark_pane_changed(&mut self, tab: PaneTab) {
        if !self.wide && self.pane != tab && !self.pane_changed.contains(&tab) {
            self.pane_changed.push(tab);
            if !self.dirty.contains(&PANE_TABS_FIELD.name) {
                self.dirty.push(PANE_TABS_FIELD.name);
            }
        }
    }

    /// 届いた画面の幅が 960px 以上か（#2214）。届く前は `false`。
    #[must_use]
    pub fn wide(&self) -> bool {
        self.wide
    }

    /// 960px 未満で見せる領域を替える。同じ値なら何もしない。表示の状態だけで、保存・履歴は起こさない。
    fn select_pane(&mut self, tab: PaneTab) {
        let had_mark = self.pane_changed.contains(&tab);
        // 選んだタブの変化の印は消す（見た側の変化は知らせ終えた。SHELL-5）。
        self.pane_changed.retain(|t| *t != tab);
        if self.pane != tab || had_mark {
            self.pane = tab;
            if !self.dirty.contains(&PANE_TABS_FIELD.name) {
                self.dirty.push(PANE_TABS_FIELD.name);
            }
        }
    }

    /// 処理中の Step があるか（Esc・停止ボタンが停止を送るかの判断に使う）。
    fn is_busy(&self) -> bool {
        self.model
            .live_session()
            .is_some_and(|s| s.state().run.busy.is_some())
    }

    /// 今の Step（未読込・開始前は `None`）。操作の前後で比べ、移動が受け付けられたかを見る。
    fn current_step(&self) -> Option<StepUid> {
        self.model
            .session()
            .and_then(|s| s.state().run.current.clone())
    }

    /// 次の章へ入った後、前の章の「章の終わりです」の案内と読み上げ欄の応答を消す（#2656）。
    /// 初回の保存の案内は章に依らないので残す。読み上げ欄の通し番号は進めたままにし、空にするだけで読み上げない。
    fn clear_chapter_leftovers(&mut self) {
        if self.model.export_hint == Some(ExportHint::ChapterEnd) {
            self.model.export_hint = None;
            self.dirty.retain(|f| *f != EXPORT_NOTICE_FIELD);
            self.dirty.push(EXPORT_NOTICE_FIELD);
        }
        if !self.live_response.1.is_empty() {
            self.live_response.1.clear();
            self.dirty.retain(|f| *f != LIVE_RESPONSE_FIELD.name);
            self.dirty.push(LIVE_RESPONSE_FIELD.name);
        }
    }

    /// 入力欄を空にし、dirty を積み、`<textarea>` への書き戻しを頼む。記録は `update` の末尾の `record_draft_change` が行う。
    fn clear_draft_field(&mut self) {
        self.draft_select_pending = false;
        self.input.clear_draft();
        self.extend_input_dirty();
        if let Some(f) = self.draft_sync_request.as_ref() {
            f();
        }
    }

    /// 入力欄の dirty を、既に積んだ分と重複させずに足す。
    fn extend_input_dirty(&mut self) {
        for f in self.input.dirty_fields() {
            if !self.dirty.contains(f) {
                self.dirty.push(f);
            }
        }
    }

    /// 送信を受ける（Enter・送信ボタン）。入力欄の一覧に積み、エンジンへ渡し、必要なら下書きを空にする。
    ///
    /// 本文は加工しない（trim も分割もしない。改行は保つ）。空白だけの本文はエンジンへ送らない
    /// （後から適用し直す処理が空白だけの送信を拒否するのと同じ基準）。接頭辞を読めない・session が無い
    /// 場合はエンジンへ送らず、読めないときは入力を失わないよう下書きを残す。
    fn submit(&mut self) {
        let text = self.input.draft().to_owned();
        if text.is_empty() {
            return;
        }
        self.input.update(HelloAction::Submit);
        let mut clear = true;
        let mut select = false;
        self.draft_select_pending = false;
        if self.model.recorded.is_some() {
            match self.command_prefix.clone() {
                None => clear = false,
                Some(prefix) if !text.trim().is_empty() => {
                    // 直前の下書きを先に記録してから送信する（`ops` は操作の順のまま残す）。
                    self.record_draft_change();
                    let rejected = self.submit_engine(&prefix, text);
                    // 送信の記録は、その根の下書きを写しから除く。入力欄に残る下書き（拒否のとき）は、
                    // この後の `record_draft_change` が記録し直す。
                    self.draft_recorded.clear();
                    clear = !keeps_draft(rejected);
                    select = selects_draft(rejected);
                }
                Some(_) => {}
            }
        }
        // apply_engine は dirty を積むので、入力欄の分はその後に足す。
        self.dirty.extend_from_slice(self.input.dirty_fields());
        if clear {
            self.clear_draft_field();
        } else if select {
            self.draft_select_pending = true;
            if let Some(f) = self.draft_select_request.as_ref() {
                f();
            }
        }
    }
}

/// 復元で、ログ全体の拒否・問い返しの文面を core に作り直させて控える。
///
/// 各判定の時点の状態の組み直しは core の [`filled_texts_of_log_at`] が持つ。作れなかった拒否・問い返しは控えず、
/// 行を出さない（fail-closed）。
fn restore_judged_texts(texts: &mut BTreeMap<u32, String>, session: &Session) {
    // 案内レベルはログに残らないため、復元後の現在のレベルで充填する（記録時と同じ値）。
    let level = session.state().run.guidance_level;
    for (i, f) in filled_texts_of_log_at(session.ir(), session.log(), level) {
        if let Ok(key) = u32::try_from(i) {
            texts.insert(key, f.message);
        }
    }
}

/// `from` 以降の新しいイベントのうち、`InputReceived` の直後の拒否・問い返しの `Judged` について文面を充填して控える。
///
/// 充填に失敗した（`Err`・`None`）拒否・問い返しは控えない。問い返しも状態を変えないため、適用直後の状態で充填できる。エラーは文面も入力値も含まないが、ここでは出力しない。
fn record_judged_texts(texts: &mut BTreeMap<u32, String>, session: &Session, from: usize) {
    let log = session.log();
    for i in from..log.len() {
        let (Some(Event::InputReceived { input, .. }), Some(judged)) =
            (i.checked_sub(1).and_then(|p| log.get(p)), log.get(i))
        else {
            continue;
        };
        let Event::Judged { judgment, .. } = judged else {
            continue;
        };
        if !keeps_text(judgment) {
            continue;
        }
        let Ok(key) = u32::try_from(i) else {
            continue;
        };
        // 受付は適用で現在の Step が進みうるので、適用後の状態では充填しない。core が `at.step`（判定の時点の Step）から
        // 組み直す `filled_texts_of_log` に、入力と判定の 2 件だけを渡す（実行状態の組み立ては web に持ち込まない）。
        // 拒否・問い返しは状態を変えないため、適用後の状態のままでよい。
        if matches!(judgment, Judgment::Accepted(_)) {
            if let Some((_, f)) = log
                .get(i - 1..=i)
                .map(|pair| {
                    filled_texts_of_log_at(session.ir(), pair, session.state().run.guidance_level)
                })
                .and_then(|v| v.into_iter().next())
            {
                texts.insert(key, f.message);
            }
        } else if let Ok(Some(f)) = filled_text(session.ir(), &session.state().run, input, judgment)
        {
            texts.insert(key, f.message);
        }
    }
}

/// 文面を控える判定か。拒否・問い返しと、自然文の受付の注記（応答の行。EXT-3）だけである。
fn keeps_text(j: &Judgment) -> bool {
    matches!(
        j,
        Judgment::Rejected(_) | Judgment::Clarified(_) | Judgment::Accepted(Some(_))
    )
}

/// 上部の教材名・教材の ID・位置・復習画面を開いているか。前後で比べて dirty を積むための値。
type TopPlace = (
    String,
    String,
    Option<(String, crate::shell::StepPosition)>,
    bool,
);

impl Component for EngineHost {
    type Action = HostAction;

    fn update(&mut self, action: Self::Action) {
        self.dirty.clear();
        // 見えていない側（選ばれておらず、まだ印も無いタブ）の領域だけ、描画を action の前後で比べる（SHELL-5。#1013 の決定）。
        // 保存の判定・表示だけへの移行など、core の操作を通らない表示の変化も含めるため、全ての action が通るここで比べる
        // （比べるのは末尾。表示だけの間に捨てる action は何も変えないので、途中の `return` では比べない）。
        let unseen = self.unseen_panes();
        self.pane_baseline_reset = false;
        // 「次の章へ進む」の提示は、どの経路の更新でも前後で比べて 1 か所で dirty に積む（FEND-3）。
        let offer_before = self.chapter_end_offer();
        // 上部の教材名・位置も同じく前後で比べる（TASK-524）。
        let place_before = self.top_place();
        // チェックポイントの操作の提示も前後で比べる（TASK-529）。
        let ops_before = self.checkpoint_offer();
        // ヒントの操作と開いた段も前後で比べる（TASK-530）。
        let hint_before = self.hint_offer();
        // 早送りの入・切と「早送り中」も前後で比べる（SHELL-24）。
        let ff_before = self.fast_forward_offer();
        // 処理が終わったか（停止と早送りが見えなくなるか）も前後で比べる。
        let busy_before = self.is_busy();
        // 選択肢・承認のボタンの段も前後で比べる（新しく出たら主操作へフォーカスを移す。D-149）。
        let answers_before = self.answer_buttons_stage();
        // Step の題・do・本文も前後で比べる（TASK-525）。
        let step_before = (self.step_text_key(), self.model.done.clone());
        // 本文の「例」のボタンが使えるかも前後で比べる（TERM-37）。
        let insert_before = self.insert_offer();
        // Step に入ったか（`step_engine` が立てる）は、この `update` の分だけを見る（D-119）。
        self.step_entered = false;
        // 表示だけの間は、閲覧に必要な action（allowlist）以外を全部捨てる（fail-closed。VER-8）。通すのは表示だけを変える action と、
        // モードから出る経路（試験の設定の読み込み・差し替え）に限る。新しい action は既定で捨てられる。
        // 下書きの変更を捨てたときは、DOM の値を戻させる。
        if self.model.view_only.is_some() {
            let allowed = match &action {
                HostAction::SelectView(_)
                | HostAction::SelectPhase(_)
                | HostAction::SelectPane(_)
                | HostAction::SetWide(_)
                | HostAction::DismissNotice(_)
                | HostAction::PaneKey(_)
                // 復習画面の開閉は表示だけを変える。Esc は復習を閉じるときだけ通す（#1111）。
                | HostAction::ToggleReview
                // 書き出しは読み込んだバイト列そのものを返す（状態を変えない）。読み込みは表示だけから出る経路（TASK-531 1/2）。
                | HostAction::ExportHistory
                | HostAction::ImportHistory(_)
                // 削除の完了通知は、保存の停止（`delete_inflight`）を解くために通す。要求・確定は捨てたまま。世代の照合で表示の巻き戻しは防ぐ。
                | HostAction::DeleteResult(_, _)
                // 壊れた起動の後に表示だけの履歴を開いても案内と「捨てて始める」は残る。押せるようにして、保存の停止から出られなくなるのを防ぐ
                // （処理は案内があるときだけ動く。`discard_and_start`）。
                | HostAction::DiscardAndStart
                | HostAction::Input(HelloAction::SetOs(_)) => true,
                HostAction::Input(HelloAction::Esc) => self.review.is_some(),
                #[cfg(feature = "test-hooks")]
                HostAction::Input(HelloAction::KeydownProbe)
                | HostAction::OpenHistory(_)
                | HostAction::LoadFixture(_)
                | HostAction::LoadIr(_)
                | HostAction::OpeningOverride(_) => true,
                _ => false,
            };
            if !allowed {
                if matches!(
                    action,
                    HostAction::Input(HelloAction::SetDraft(_)) | HostAction::Complete
                ) {
                    if let Some(f) = self.draft_sync_request.as_ref() {
                        f();
                    }
                }
                return;
            }
        }
        match action {
            // 完了の表示の間は、今の Step への操作を受けない（「次へ」で閉じてから受ける。`docs/testing.md` 5.587）。
            HostAction::Input(HelloAction::Submit | HelloAction::Stop)
            | HostAction::Engine(_)
            | HostAction::OpenHint
            | HostAction::InsertExample(_)
            | HostAction::ToggleFastForward
                if self.model.done.is_some() => {}
            HostAction::NextStep => self.next_step(),
            // 入力欄なしの教材（PACK-20）は、口が無いので下書き・送信・補完・OS の選択を受けても状態を変えない（fail-closed）。
            HostAction::Input(
                HelloAction::SetDraft(_) | HelloAction::Submit | HelloAction::SetOs(_),
            )
            | HostAction::Complete
            | HostAction::InsertExample(_)
                if !self.input.shows_input_area() => {}
            // 書き込みの後に即時の保存が走っていれば（世代が進んでいる）、古い結果は捨てる。新しい通知を消さない・古い失敗を出さない。
            HostAction::SaveResult(epoch, failure) => {
                if epoch == self.save_epoch {
                    // 書き込みが走った値は、検出に掛からなかった値である。
                    self.set_secret_warning(Vec::new());
                    self.set_save_failure(failure);
                }
            }
            // 履歴の差し替え・即時の保存で世代が進んでいれば、古い検出は捨てる（存在しない警告を出さない）。
            HostAction::SecretHold(epoch, shapes) => {
                if epoch == self.save_epoch {
                    self.set_secret_warning(shapes);
                }
            }
            // 表示だけの間は上の allowlist が捨てる（allowlist には足さない）。
            HostAction::DeleteHistory => self.delete_request(),
            HostAction::ConfirmDelete => self.delete_confirm(),
            HostAction::CancelDelete => self.set_delete_pending(false),
            HostAction::DeleteResult(generation, result) => self.delete_result(generation, result),
            HostAction::SecretKeep => self.secret_keep(),
            HostAction::SecretDiscard => self.secret_discard(),
            HostAction::SecretDiscardRead(ok, generation) => {
                self.secret_discard_read(ok, generation)
            }
            HostAction::Input(HelloAction::Submit) => self.submit(),
            // 復習画面の Esc は閉じるだけで、停止・取り消しを core へ送らない。
            HostAction::Input(HelloAction::Esc) if self.review.is_some() => self.leave_review(),
            HostAction::Input(HelloAction::Esc) => {
                let busy = self.is_busy();
                let composing = self.composing_marker();
                let route = self.input.esc(busy, composing);
                // 処理中の停止と、処理中でなく候補が閉じているときの取り消しの入力（TASK-441 2/2。TERM-8）を
                // Session へ適用する。候補を閉じるだけの Esc は op を持たず、ログを増やさない。取り消しの規則が
                // 無い Step の拒否は core が記録する。許可する op を明示し、将来の行き先が黙って流れないようにする。
                if let Some(op @ (Op::Control(Control::Stop) | Op::Input(Input::Cancel))) =
                    route.op.filter(|_| self.model.done.is_none())
                {
                    self.apply_engine(op);
                }
                self.extend_input_dirty();
            }
            HostAction::Input(HelloAction::Stop) => {
                if self.is_busy() {
                    self.apply_engine(Op::Control(Control::Stop));
                }
            }
            HostAction::Input(a) => {
                #[cfg(feature = "test-hooks")]
                if matches!(a, HelloAction::SetDraft(_)) {
                    self.draft_set_count = self.draft_set_count.saturating_add(1);
                }
                let before = self.input.draft().to_owned();
                self.input.update(a);
                // 打鍵が選択のタイマーより先に届いたら、予約は取り下げる（打った文字を消す全選択をさせない）。
                if self.input.draft() != before {
                    self.draft_select_pending = false;
                }
                self.dirty.extend_from_slice(self.input.dirty_fields());
            }
            HostAction::Engine(op) => self.engine_action(op),
            #[cfg(feature = "test-hooks")]
            HostAction::Raw(op) => {
                self.next_step();
                self.engine_action(op);
                self.next_step();
            }
            HostAction::SelectView(kind) => self.select_view(kind),
            HostAction::SelectPhase(phase) => self.select_phase(phase),
            // 今の提示と完全一致したときだけ、一致した開始点を `Control::Begin` で始める。提示なし・処理中・不一致は core を呼ばない（fail-closed）。
            // 表示だけの間は上の allowlist が捨てる（allowlist には足さない）。
            HostAction::NextChapter(id) => {
                let target = self
                    .model
                    .session()
                    .and_then(|s| crate::next_chapter::press_target(s.ir(), s.state(), &id));
                if let Some(start_id) = target {
                    let before = self.current_step();
                    self.apply_engine(Op::Control(Control::Begin(start_id)));
                    // 入れたら欄を空にする（D-154）。core の `Begin` は下書きに触れず、末尾の `record_draft_change` が
                    // 開始の後に `Draft("")` として記録する。前の章の下書きは `ops` に残り、書き出しの案内の対象のまま（SAVE-18）。
                    if self.current_step() != before {
                        self.clear_draft_field();
                        self.clear_chapter_leftovers();
                    }
                }
            }
            // 保存は今の提示に保存のボタンがあるときだけ、復帰は今の提示の ID と完全一致したときだけ core へ送る（fail-closed）。
            // 表示だけの間は上の allowlist が捨てる（allowlist には足さない）。
            HostAction::SaveCheckpoint => {
                if self.checkpoint_offer().can_save {
                    self.apply_engine(Op::Control(Control::Save));
                }
            }
            HostAction::RestoreCheckpoint(id) => {
                if let Some(id) =
                    crate::checkpoint_ops::restore_target(&self.checkpoint_offer(), id)
                {
                    self.apply_engine(Op::Control(Control::Restore(
                        fandhe_workshop_core::input::CheckpointId(id),
                    )));
                }
            }
            // ヒントを開くのは今の提示にボタンがあるときだけ core へ送る。上限の判定は core の `hint_open` に任せる（TASK-530）。
            HostAction::OpenHint => {
                if self.hint_offer().can_open {
                    self.apply_engine(Op::Control(Control::OpenHint));
                }
            }
            // 入・切を替え、予約済みのタイマーを捨ててから今の宛先を新しい間隔で通知し直す（捨てたタイマーは届かず `Ignored` も増えない）。
            // 表示だけの間は上の allowlist が捨てる（allowlist には足さない）。
            HostAction::ToggleFastForward => {
                // 通常の速さに固定した Step（SHELL-26）では何も変えない。ボタンを書き換えた click でも入・切は動かない。
                if !self.step_normal_speed() {
                    self.fast_forward = !self.fast_forward;
                    if let Some(reset) = self.tick_reset.as_ref() {
                        reset();
                    }
                    if let Some(notify) = self.tick_request.as_ref() {
                        notify(self.next_tick(), self.fast_now());
                    }
                }
            }
            HostAction::ToggleReview if self.review.is_some() => self.leave_review(),
            HostAction::ToggleReview => {
                self.review_from_chapter_end = false;
                self.open_review();
                self.request_review_focus(false);
            }
            HostAction::ReviewChapter => {
                if self.review.is_none() && self.chapter_end_offer().is_some() {
                    self.review_from_chapter_end = true;
                    self.open_review();
                    // 押したボタンは教材の画面ごと隠れるため、残る上部のボタンへ移させる。
                    self.request_review_focus(false);
                }
            }
            HostAction::CheckpointPage(page) => {
                if let Some(page) =
                    crate::checkpoint_ops::page_target(&self.checkpoint_offer(), page)
                {
                    self.checkpoint_page = page;
                }
            }
            HostAction::SelectPane(tab) => self.select_pane(tab),
            HostAction::SetWide(wide) => {
                // tabpanel の `role`・`aria-labelledby` は幅から出す（a11y 版 3。D-118）。変わったときだけ積む。
                // 教材を読めずに起動した画面（`view` の先頭の分岐）は tabpanel を描かないので積まない（束縛点が無い
                // field を積むと全再描画に退くため）。
                let panes_drawn = !(self.model.session().is_none() && self.ir_refusal.is_some());
                if self.wide != wide && panes_drawn {
                    for f in std::iter::once(PANE_ROLE_FIELD).chain(PANE_LABELLEDBY_FIELDS) {
                        if !self.dirty.contains(&f.name) {
                            self.dirty.push(f.name);
                        }
                    }
                }
                self.wide = wide;
                // 広げると両方が見えるので、見えていなかった側の印は知らせ終えた（SHELL-5。#2214）。
                if wide {
                    self.clear_pane_marks();
                }
            }
            // 描いている通知（変換して開いた）だけを閉じる。他の種類は枠の通知欄に描いていないので何もしない（fail-closed）。
            HostAction::DismissNotice(kind) => {
                match kind {
                    crate::shell::NoticeKind::VersionConverted => self.set_version_notice(false),
                    crate::shell::NoticeKind::BrowserNotice => self.dismiss_browser_notice(),
                    crate::shell::NoticeKind::ExportDraft => self.dismiss_export_draft(),
                    // 起動時の通知は閉じない（`dismissable` が偽。保存が止まっていることを隠さない）。
                    // `CorruptHistory` も閉じない（下の `_`。消えるのは保存済みの履歴を消したときと「捨てて始める」だけ）。
                    crate::shell::NoticeKind::ImportRefused
                        if self.refused_notice.is_some_and(|n| n.dismissable) =>
                    {
                        self.set_refused_notice(None);
                    }
                    _ => {}
                }
            }
            HostAction::PaneKey(key) => {
                let current = PaneTab::ALL.iter().position(|t| *t == self.pane);
                let target = current
                    .and_then(|c| {
                        a11y::tab_key_target(key, c, PaneTab::ALL.len(), KeyModifiers::default())
                    })
                    .and_then(|i| PaneTab::ALL.get(i).copied());
                if let Some(tab) = target {
                    self.select_pane(tab);
                    // 選択に合わせてフォーカスも移す（クリックでは移さない。押した要素が既にフォーカスを持つため）。
                    if let Some(f) = self.pane_focus_request.as_ref() {
                        f();
                    }
                }
            }
            #[cfg(feature = "test-hooks")]
            HostAction::Reload => self.reload_engine(),
            HostAction::ExportHistory => self.export_press(),
            HostAction::DiscardAndStart => self.discard_and_start(),
            HostAction::ImportHistory(text) => {
                let outcome = self.open_history(text.as_bytes());
                #[cfg(feature = "test-hooks")]
                {
                    self.last_import = Some(outcome);
                }
                #[cfg(not(feature = "test-hooks"))]
                let _ = outcome;
            }
            #[cfg(feature = "test-hooks")]
            HostAction::OpenHistory(text) => {
                self.last_import = Some(self.open_history(text.as_bytes()));
            }
            #[cfg(feature = "test-hooks")]
            HostAction::LoadIr(text) => {
                match crate::test_fixture::load_session_from_ir_bytes(text.as_bytes()) {
                    Ok(Some(session)) => self.replace_pack(session),
                    // 読めない IR は session を差し替えず、理由コードだけを控える（履歴・画面の構造は変えない）。
                    Err(e) => self.ir_refusal = Some(e.reason_code()),
                    Ok(None) => {}
                }
            }
            #[cfg(feature = "test-hooks")]
            HostAction::OpeningOverride(o) => self.probe.opening = o,
            #[cfg(feature = "test-hooks")]
            HostAction::LoadFixture(name) => {
                let built = match name {
                    FixtureName::Answer => crate::test_fixture::answer_session(),
                    FixtureName::Approval => crate::test_fixture::approval_session(),
                    FixtureName::ApprovalCandidates => {
                        crate::test_fixture::approval_candidates_session()
                    }
                    FixtureName::ApprovalReapprove => {
                        crate::test_fixture::approval_reapprove_session()
                    }
                    FixtureName::Views => crate::test_fixture::views_session(),
                    FixtureName::UiAction => crate::test_fixture::ui_action_session(),
                    FixtureName::CycleEnterSelf => {
                        crate::test_fixture::cycle_session(crate::test_fixture::CycleIr::EnterSelf)
                    }
                    FixtureName::CycleEnter2 => {
                        crate::test_fixture::cycle_session(crate::test_fixture::CycleIr::Enter2)
                    }
                    FixtureName::CycleExit2 => {
                        crate::test_fixture::cycle_session(crate::test_fixture::CycleIr::Exit2)
                    }
                    FixtureName::CycleD07 => {
                        crate::test_fixture::cycle_session(crate::test_fixture::CycleIr::D07)
                    }
                    FixtureName::Chain1000 => crate::test_fixture::chain_session(999),
                    FixtureName::Chain1001 => crate::test_fixture::chain_session(1000),
                };
                if let Some(session) = built {
                    self.replace_pack(session);
                }
            }
            // 補完は入力欄だけの操作で、エンジンへは何も渡さない（ログ・世代・projection は変わらない）。
            // 下書きが変わったときだけ、`<textarea>` への書き戻しを頼む（上流は値を同期しない）。
            HostAction::Complete => {
                #[cfg(feature = "test-hooks")]
                {
                    self.complete_count = self.complete_count.saturating_add(1);
                }
                // 変換中の補完は適用しない（#2121）。配送は keydown の後のタイマーを通るため、配送の時点で変換が
                // 始まっていることがある。適用すると書き戻しの保留が立ち、`compositionend` で変換前の値が欄へ
                // 書かれて確定した文字が消える。補完を捨てても入力は失われない（打ち直せる）。
                if !self.composing_marker() && self.input.complete() {
                    self.draft_select_pending = false;
                    self.extend_input_dirty();
                    if let Some(f) = self.draft_sync_request.as_ref() {
                        f();
                    }
                }
            }
            // 補完と同じく入力欄だけの操作で、変換中は適用しない。
            HostAction::InsertExample(index) => {
                let example = self
                    .model
                    .session()
                    .and_then(|s| crate::step_body::example_text(s, index));
                if let Some(example) = example.filter(|_| !self.composing_marker()) {
                    if self.input.insert_example(&example) {
                        self.draft_select_pending = false;
                        self.extend_input_dirty();
                        if let Some(f) = self.draft_sync_request.as_ref() {
                            f();
                        }
                    }
                }
            }
        }
        // 入力欄の値が変わっていれば下書きとして記録する。どの action の後でも 1 か所で行う。
        self.record_draft_change();
        // 履歴（ログ・下書き）が変わったら、出していた書き出しのリンクは古いので外す（下書きも書き出しに入る。SAVE-18）。
        if self.save_due || self.history_changed {
            self.clear_export_result();
        }
        // 状態を変えた操作の後は、下書きの記録も済んだ値を保存する（SAVE-10）。遅延保存の予約は、この即時の保存が書くので不要になる。
        if self.save_due {
            self.save_due = false;
            self.note_first_save();
            self.history_changed = false;
            if let Some(f) = self.save_cancel.as_ref() {
                f();
            }
            self.save_after_change();
        } else if self.history_changed {
            // 下書きだけの変更は、打鍵ごとに書かず遅延保存へ畳む（TASK-318。SAVE-7）。
            self.history_changed = false;
            if let Some(f) = self.save_request.as_ref() {
                f();
            }
        }
        // 非同期の保存の失敗（IndexedDB）の表示を、打鍵・送信・進行のどの `update` でも求め直す（SAVE-11）。
        self.refresh_save_failure(); // update の末尾
        self.refresh_stale(); // 保存の試み（照合）の後に求める
        if self.chapter_end_offer() != offer_before
            && !self.dirty.contains(&NEXT_CHAPTER_FIELD.name)
        {
            self.dirty.push(NEXT_CHAPTER_FIELD.name);
        }
        if self.checkpoint_offer() != ops_before {
            self.mark_checkpoint_ops();
        }
        if self.hint_offer() != hint_before && !self.dirty.contains(&HINT_OPS_FIELD.name) {
            self.dirty.push(HINT_OPS_FIELD.name);
        }
        if self.fast_forward_offer() != ff_before && !self.dirty.contains(&FAST_FORWARD_FIELD.name)
        {
            self.dirty.push(FAST_FORWARD_FIELD.name);
        }
        if self.top_place() != place_before && !self.dirty.contains(&TOP_PLACE_FIELD.name) {
            self.dirty.push(TOP_PLACE_FIELD.name);
        }
        if (self.step_text_key(), self.model.done.clone()) != step_before
            && !self.dirty.contains(&STEP_BODY_FIELD.name)
        {
            self.dirty.push(STEP_BODY_FIELD.name);
        }
        self.mark_insert_change(insert_before);
        // Step に入ったら、右の主操作へフォーカスを移させる。幅 960px 未満で操作タブが選ばれていなければ、通知せず
        // タブも切り替えない（spec の FEND-20・D-119）。
        // 同じ Step の中で選択肢・承認のボタンが新しく出たとき（無い→出た、入力段→確認段）も同じく移させる。
        // 誤答で同じ段のボタンが残るときは移さない（D-149 の 3）。
        let answers_now = self.answer_buttons_stage();
        let answers_appeared = answers_now.is_some() && answers_now != answers_before;
        if (self.step_entered || answers_appeared) && (self.wide || self.pane == PaneTab::Ops) {
            if let Some(f) = self.step_focus_request.as_ref() {
                f();
            }
        }
        // 処理が終わったら、見えなくなるボタンにフォーカスがあるかを調べさせる。タブで隠れている間は通知しない。
        if busy_before && !self.is_busy() && (self.wide || self.pane == PaneTab::Ops) {
            if let Some(f) = self.busy_end_request.as_ref() {
                f();
            }
        }
        // 履歴を差し替えた action では、前の履歴の印を持ち越さず（消したまま）、前後も比べない。
        if !self.pane_baseline_reset {
            self.mark_unseen_changes(unseen);
        }
    }

    fn view(&self) -> Node {
        // 教材を読めずに起動したホストは、教材を描かず通知だけを出す（入力欄・部品・raw-trigger は描かない）。
        if let (None, Some(code)) = (self.model.session(), self.ir_refusal) {
            // 上部の区画は「練習用」だけを置く。通知欄の `pack-unloadable` 項目が文を持つ（SHELL-31。TASK-545）。
            return el(
                "div",
                vec![("data-testid", "workshop-root")],
                vec![
                    crate::shell_frame::top_bar(vec![]),
                    crate::shell_notice::notice_area(
                        false,
                        None,
                        None,
                        None,
                        self.browser_notice,
                        false,
                        false,
                        Some(code),
                        false,
                    ),
                ],
            );
        }
        // 部品は種類ごとに左（成果物）・右（操作）へ振り分け、枠（`shell_frame`）の取り付け点に載せる（TASK-517 1/2）。
        // 左は `workshop-parts` に包んで置く。右は入力欄の `main` の後ろに、部品を登録順に直接並べる。
        let mut left: Vec<Node> = Vec::new();
        let mut right_parts: Vec<(PartKind, Node)> = Vec::new();
        for (kind, node) in self.registry.views(&self.model) {
            match crate::shell_frame::pane_of(kind) {
                crate::shell::PaneMount::Left => left.push(node),
                crate::shell::PaneMount::Right => right_parts.push((kind, node)),
            }
        }
        let left = vec![el("div", vec![("data-testid", "workshop-parts")], left)];
        let right = self.right_column(right_parts);
        // 2 つの領域の上に置く、いまやること（Step の題・`do`・本文）と「次の章へ進む」。どちらのタブでも見える（#2365）。
        let step_text = self.step_text_node();
        let next_chapter = next_chapter_list(self.chapter_end_offer().as_ref());
        let [tablist, panes] =
            crate::shell_frame::frame(left, right, self.pane, &self.pane_changed, self.wide);
        let shown = self.export_result.as_ref().map(|r| match r {
            ExportShown::Link {
                file_name, link, ..
            } => ExportResult::Link {
                href: link.url.as_str(),
                file_name: file_name.as_str(),
            },
            ExportShown::Status(m) => ExportResult::Status(m),
        });
        // 上部の区画の中身は教材名・位置とメニューのボタン。
        let top_children = vec![self.top_place_node(), menu_toggle()];
        // 「最初からやり直す」は履歴の折りたたみの外の直後に置き、「…」を開けば見えるようにする（D-148。#2524）。
        let mut menu = vec![
            history_ops(shown.as_ref()),
            restart_op(self.model.view_only.is_some()),
        ];
        menu.extend(self.input.settings_view());
        menu.push(checkpoint_list(&self.checkpoint_offer()));
        #[allow(unused_mut, reason = "試験の設定でだけ raw-trigger を足す")]
        // 通知欄は root の先頭に置く（仮置き。配置の最終の決定は TASK-534）。tabpanel の外なので、幅 960px 未満でも見える。
        // 上部の区画（「練習用」。TASK-523）は通知欄より前に置く。tabpanel の外なので、どのタブでも・通知が出ても見える。
        let mut children = vec![
            crate::shell_frame::top_bar(top_children),
            crate::shell_notice::notice_area(
                self.version_notice,
                self.refused_notice,
                self.boot_corrupt,
                self.model.save_failure,
                self.browser_notice,
                self.delete_pending,
                self.delete_failed,
                None,
                self.export_result
                    .as_ref()
                    .is_some_and(ExportShown::draft_notice),
            ),
            top_menu(self.model.session().is_some(), menu),
            // 復習画面は tablist・panes より前に置く（開いている間、後ろの 2 つを CSS が隠す）。
            match (self.model.session(), self.review.as_ref()) {
                (Some(s), Some(Ok(steps))) if self.model.view_only.is_some() => {
                    let past = self.past_state.as_ref();
                    view_only_review_screen(
                        s.ir(),
                        past.map(|(p, st)| (*p, st, steps.as_slice())),
                        self.old_version.as_deref(),
                    )
                }
                (s, review) => review_screen(s, review, self.review_from_chapter_end),
            },
            // 見た目の順（題 → ヒント → タブ → 保存 → 端末の枠）に置き、Tab の順をそろえる（#2365）。
            step_text,
            hint_section(&self.hint_offer()),
            next_chapter,
            tablist,
            checkpoint_section(&self.checkpoint_offer()),
            panes,
        ];
        // 読み上げ用のライブの欄は panes の後ろに置く（仮置き。最終の配置は TASK-534）。tabpanel の外にある（A11Y-6）。
        children.extend(crate::live_region::live_nodes(
            &self.live_response.1,
            &self.live_left,
        ));
        // 試験の設定だけ: `raw` の action を送る見えないボタン。hidden のため Tab の巡回に入らない。
        // 試験は `data-payload` を書き換えて click する。
        #[cfg(feature = "test-hooks")]
        children.push(el(
            "button",
            vec![
                ("type", "button"),
                ("data-testid", "raw-trigger"),
                ("data-action", "raw"),
                ("data-payload", ""),
                ("hidden", ""),
            ],
            vec![text("raw")],
        ));
        // `main` の外の部品（`workshop-parts`）の Esc も上流の属性で届けるため、Esc の keydown 属性を root にも付ける。
        // `main` の属性と入れ子になっても、上流は最も近い 1 つにだけ届ける（二重に届かない。FEND-5・FEND-6・TASK-353 2/2）。
        // 教材を読めない場合の通知の root には付けない（入力欄が無く、Esc の宛先が無い）。
        let mut root_attrs = vec![("data-testid", "workshop-root")];
        root_attrs.extend(ESC_KEYDOWN_ATTRS);
        el("div", root_attrs, children)
    }

    fn decode_action(name: &str, payload: &str) -> Option<Self::Action> {
        // 試験の設定だけ: `Op` の JSON をそのまま core へ送る（BUILD-27）。大きさ・深さの関門を通し、
        // 復号できなければ何もしない（安全側）。
        #[cfg(feature = "test-hooks")]
        if name == "raw" {
            use fandhe_workshop_contract::limits::LoadEntry;
            // 再読み込みの模擬の合図は完全一致だけ。これ以外は `Op` として復号する。
            if payload == RAW_RELOAD {
                return Some(HostAction::Reload);
            }
            if payload == RAW_DELETE_HISTORY {
                return Some(HostAction::DeleteHistory);
            }
            if payload == RAW_CONFIRM_DELETE {
                return Some(HostAction::ConfirmDelete);
            }
            if payload == RAW_CANCEL_DELETE {
                return Some(HostAction::CancelDelete);
            }
            // 履歴ファイルの読み込みは接頭辞が一致したときだけ。本文の大きさ・深さ・JSON は `open_history` の段 1〜3 が断る。
            if let Some(body) = payload.strip_prefix(RAW_OPEN_HISTORY) {
                return Some(HostAction::OpenHistory(body.to_owned()));
            }
            // 任意の教材（IR の JSON）への差し替え。本文は `load_ir` の関門が断る（読めなければ何もしない）。
            if let Some(body) = payload.strip_prefix(RAW_LOAD_IR) {
                return Some(HostAction::LoadIr(body.to_owned()));
            }
            // 開く側の版の上書き。形が違えば何もしない（判定が食い違って試験が落ちる側に倒す）。
            if let Some(body) = payload.strip_prefix(RAW_OPENING_OVERRIDE) {
                return parse_opening_override(body).map(HostAction::OpeningOverride);
            }
            // 試験用の教材の差し替えは接頭辞が一致したときだけ。未知の名前は何もしない。
            if let Some(name) = payload.strip_prefix(RAW_LOAD_FIXTURE) {
                return match name {
                    "answer" => Some(HostAction::LoadFixture(FixtureName::Answer)),
                    "approval" => Some(HostAction::LoadFixture(FixtureName::Approval)),
                    "approval-candidates" => {
                        Some(HostAction::LoadFixture(FixtureName::ApprovalCandidates))
                    }
                    "approval-reapprove" => {
                        Some(HostAction::LoadFixture(FixtureName::ApprovalReapprove))
                    }
                    "views" => Some(HostAction::LoadFixture(FixtureName::Views)),
                    "ui-action" => Some(HostAction::LoadFixture(FixtureName::UiAction)),
                    "cycle-enter-self" => {
                        Some(HostAction::LoadFixture(FixtureName::CycleEnterSelf))
                    }
                    "cycle-enter-2" => Some(HostAction::LoadFixture(FixtureName::CycleEnter2)),
                    "cycle-exit-2" => Some(HostAction::LoadFixture(FixtureName::CycleExit2)),
                    "cycle-d07" => Some(HostAction::LoadFixture(FixtureName::CycleD07)),
                    "chain-1000" => Some(HostAction::LoadFixture(FixtureName::Chain1000)),
                    "chain-1001" => Some(HostAction::LoadFixture(FixtureName::Chain1001)),
                    _ => None,
                };
            }
            return fandhe_workshop_core::load_gate::load_json::<Op>(
                LoadEntry::History,
                payload.as_bytes(),
            )
            .ok()
            .map(HostAction::Raw);
        }
        // ビューの選択（TASK-470）。payload は種類の綴りの完全一致だけ。宣言に含まれるかは `update` が照合する。
        // タブのクリック（TASK-517 2/2）。payload は `PaneTab::id` の完全一致だけで、引けなければ何もしない。
        // 「次の章へ進む」（TASK-526 2/2）。空は何もしない。提示との照合は `update` が行う。
        if name == crate::next_chapter::ACTION_NEXT_CHAPTER {
            return (!payload.is_empty()).then(|| HostAction::NextChapter(payload.to_owned()));
        }
        if name == crate::checkpoint_ops::ACTION_SAVE_CHECKPOINT {
            return payload.is_empty().then_some(HostAction::SaveCheckpoint);
        }
        if name == crate::checkpoint_ops::ACTION_RESTORE_CHECKPOINT {
            return crate::checkpoint_ops::parse_restore_payload(payload)
                .map(HostAction::RestoreCheckpoint);
        }
        if name == crate::hint_ops::ACTION_OPEN_HINT {
            return payload.is_empty().then_some(HostAction::OpenHint);
        }
        if name == crate::step_body::ACTION_INSERT_EXAMPLE {
            return crate::checkpoint_ops::parse_page_payload(payload)
                .map(HostAction::InsertExample);
        }
        if name == crate::step_done::ACTION_NEXT_STEP {
            return payload.is_empty().then_some(HostAction::NextStep);
        }
        if name == crate::fast_forward_ops::ACTION_TOGGLE_FAST_FORWARD {
            return payload.is_empty().then_some(HostAction::ToggleFastForward);
        }
        if name == crate::review_screen::ACTION_TOGGLE_REVIEW {
            return payload.is_empty().then_some(HostAction::ToggleReview);
        }
        if name == crate::review_screen::ACTION_REVIEW_CHAPTER {
            return payload.is_empty().then_some(HostAction::ReviewChapter);
        }
        if name == crate::checkpoint_ops::ACTION_CHECKPOINT_PAGE {
            return crate::checkpoint_ops::parse_page_payload(payload)
                .map(HostAction::CheckpointPage);
        }
        if name == ACTION_SELECT_PANE {
            return pane_from_payload(payload).map(HostAction::SelectPane);
        }
        if name == crate::shell_frame::ACTION_SET_WIDE {
            return crate::shell_frame::wide_from_payload(payload).map(HostAction::SetWide);
        }
        // tablist の上のキー。Esc は root の Esc と同じ経路（`HelloAction::Esc`）へ渡し、他は矢印・Home・End だけを受ける。
        if name == ACTION_PANE_KEY {
            if payload == crate::action::ESC_KEY_TOKEN {
                return Some(HostAction::Input(HelloAction::Esc));
            }
            return TabKey::from_key(payload).map(HostAction::PaneKey);
        }
        // 通知を閉じる（TASK-535 1/2）。枠の復号（正規形・32 バイト以下）と種類の既知の照合の両方を通ったものだけを受ける。
        // 「保存された履歴を捨てて始める」（TASK-333 2/2）。空の payload だけを受け、処理は案内があるときだけ行う（`discard_and_start`）。
        if name == crate::shell::ACTION_DISCARD_AND_START {
            return match crate::shell::ShellAction::decode(name, payload) {
                Some(crate::shell::ShellAction::DiscardAndStart) => {
                    Some(HostAction::DiscardAndStart)
                }
                _ => None,
            };
        }
        // 削除の要求・確定・やめる（TASK-539 1/2）。復号は枠の契約の 1 か所で、空の payload だけを受ける。
        // 確定は確認待ちの印があるときだけ効く（`delete_confirm`）。
        if name == crate::shell::ACTION_DELETE_HISTORY
            || name == crate::shell::ACTION_CONFIRM_DELETE
            || name == crate::shell::ACTION_CANCEL_DELETE
        {
            return match crate::shell::ShellAction::decode(name, payload) {
                Some(crate::shell::ShellAction::DeleteHistory) => Some(HostAction::DeleteHistory),
                Some(crate::shell::ShellAction::ConfirmDelete) => Some(HostAction::ConfirmDelete),
                Some(crate::shell::ShellAction::CancelDelete) => Some(HostAction::CancelDelete),
                _ => None,
            };
        }
        if name == crate::shell::ACTION_DISMISS_NOTICE {
            return match crate::shell::ShellAction::decode(name, payload) {
                Some(crate::shell::ShellAction::DismissNotice(kind)) => {
                    crate::shell::NoticeKind::parse(&kind).map(HostAction::DismissNotice)
                }
                _ => None,
            };
        }
        // 履歴の書き出し・読み込み（TASK-531 1/2）。復号は枠の契約（`ShellAction::decode`）の 1 か所で、受けるのはこの 2 つだけ。
        if name == crate::shell::ACTION_EXPORT_HISTORY
            || name == crate::shell::ACTION_IMPORT_HISTORY
        {
            return match crate::shell::ShellAction::decode(name, payload) {
                Some(crate::shell::ShellAction::Export) => Some(HostAction::ExportHistory),
                Some(crate::shell::ShellAction::Import(body)) => {
                    Some(HostAction::ImportHistory(body))
                }
                _ => None,
            };
        }
        if name == view_select::ACTION_SELECT_VIEW {
            return ViewKind::parse(payload).map(HostAction::SelectView);
        }
        if name == left_phase::ACTION_SELECT_PHASE {
            return left_phase::parse_phase(payload).map(HostAction::SelectPhase);
        }
        // 指せる行のクリック（TASK-480 2/2）。復号は `PointTarget::decode` の 1 か所だけで、正規形でないものは何もしない。
        // 宛先が今の Step に合うかの照合と判定は core（`select_judge`）に任せ、ここでは判定しない。
        if name == POINT_ACTION {
            return PointTarget::decode(name, payload)
                .map(|t| HostAction::Engine(Op::Input(t.to_input())));
        }
        // 選択肢のクリック（TASK-445 2/2）。payload は選択肢の ID で、照合と判定は core に任せる。空は何もしない。
        if name == crate::offers::ACTION_CHOOSE {
            return (!payload.is_empty())
                .then(|| HostAction::Engine(Op::Input(Input::Choice(payload.to_owned()))));
        }
        // 承認のクリック（TASK-447 1/2）。`decide` の payload は `approve`・`reject`・`revise` の完全一致だけ。
        // 対象つきは payload が対象そのもの（分解しない）。照合と判定は core に任せ、空・未知の値は何もしない。
        if name == crate::offers::ACTION_DECIDE {
            return crate::terminal_area::decision_from_value(payload).map(|decision| {
                HostAction::Engine(Op::Input(Input::Approval {
                    decision,
                    target: None,
                }))
            });
        }
        if name == crate::offers::ACTION_REVISE_TARGET {
            return (!payload.is_empty()).then(|| {
                HostAction::Engine(Op::Input(Input::Approval {
                    decision: Decision::Revise,
                    target: Some(payload.to_owned()),
                }))
            });
        }
        // 遅延保存の結果（SAVE-10）。payload は完全一致だけを受け、未知の値は何もしない。
        // 遅延保存の検出（SAFE-27）。payload は完全一致だけを受け、未知の値は何もしない。
        // 警告の選択（SAFE-28）。名前は完全一致だけで、payload は読まない。警告が無いときの扱いは `update` が決める。
        if name == crate::secret_notice::ACTION_SECRET_KEEP {
            return Some(HostAction::SecretKeep);
        }
        if name == crate::secret_notice::ACTION_SECRET_DISCARD {
            return Some(HostAction::SecretDiscard);
        }
        if name == crate::secret_notice::ACTION_SECRET_DISCARD_READ {
            // payload は `ok <世代>` か `fail <世代>`（世代は 10 進の正規形）。
            let (word, generation) = payload.split_once(' ')?;
            if generation.is_empty()
                || generation.len() > 20
                || !generation.bytes().all(|b| b.is_ascii_digit())
                || (generation.len() > 1 && generation.starts_with('0'))
            {
                return None;
            }
            let generation = generation.parse::<u64>().ok()?;
            return match word {
                "ok" => Some(HostAction::SecretDiscardRead(true, generation)),
                "fail" => Some(HostAction::SecretDiscardRead(false, generation)),
                _ => None,
            };
        }
        if name == crate::delete_notice::ACTION_DELETE_RESULT {
            return crate::delete_notice::decode_delete_result(payload)
                .map(|(generation, result)| HostAction::DeleteResult(generation, result));
        }
        if name == crate::secret_notice::ACTION_SECRET_HOLD {
            return crate::secret_notice::decode_secret_hold(payload)
                .map(|(epoch, shapes)| HostAction::SecretHold(epoch, shapes));
        }
        if name == crate::save_notice::ACTION_SAVE_RESULT {
            return crate::save_notice::decode_save_result(payload)
                .map(|(epoch, failure)| HostAction::SaveResult(epoch, failure));
        }
        // `tick`・`complete` は `RuntimeAction::decode` の正規形の検査を必ず通す（payload は信頼しない）。
        // `esc` と未知の名前は、これまでどおり入力欄に委ねる。
        match RuntimeAction::decode(name, payload) {
            Some(RuntimeAction::Tick(addr)) => Some(HostAction::Engine(Op::Tick(addr))),
            Some(RuntimeAction::Complete) => Some(HostAction::Complete),
            Some(RuntimeAction::Esc) | None => {
                HelloView::decode_action(name, payload).map(HostAction::Input)
            }
        }
    }
}

impl DirtyTracked for EngineHost {
    fn dirty_fields(&self) -> &[&'static str] {
        &self.dirty
    }
}

impl BindingSource for EngineHost {
    fn bound_value(&self, field: &str) -> Option<BoundValue> {
        if HELLO_FIELDS.contains(&field) {
            return self.input.bound_value(field);
        }
        if field == LIVE_RESPONSE_FIELD.name {
            return Some(BoundValue::Text(self.live_response.1.clone()));
        }
        if field == LIVE_LEFT_FIELD.name {
            return Some(BoundValue::Text(self.live_left.clone()));
        }
        if let Some(v) = pane_bound_value(field, self.wide) {
            return Some(BoundValue::Text(v.to_owned()));
        }
        self.registry.bound_value(field, &self.model)
    }
}

/// 返ったイベントの列から、件数と、拒否の判定（`Judged` の `Rejected`）が含まれるかを求める。
fn events_summary(events: &[Event]) -> (usize, bool) {
    let rejected = events.iter().any(|e| {
        matches!(
            e,
            Event::Judged {
                judgment: Judgment::Rejected(_),
                ..
            }
        )
    });
    (events.len(), rejected)
}

#[cfg(test)]
mod tests {
    //! 内部の欄（前回の左の要約の鍵）を置く試験だけをここに置く。外から見える振る舞いは `tests/reduced_motion_left.rs`。
    use std::path::Path;

    use fandhe_workshop_core::input::{Input, Op};
    use fandhe_workshop_core::{load_ir, Session};

    use super::{EngineHost, HostAction};
    use crate::engine_parts::standard_registry;
    use crate::parts::Component;

    /// CH-1 の試験用の教材の st-1-5（4 段の処理）に入った、動きを抑える設定のホスト。
    fn reduced_host_at_st15() -> EngineHost {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../testdata/input-field-ime/test-data/ch1-pack");
        let bytes = fandhe_workshop_pack::compile::compile_dir(&dir).unwrap();
        let ir = load_ir(&bytes).unwrap();
        let session = Session::entered_at(ir, "main/st-1-5");
        let mut h = EngineHost::with_session(session, standard_registry()).unwrap();
        h.set_reduced_motion(true);
        h
    }

    /// 控えている間は、前に出した左の要約を消さず書き換えない（EVT-19・A11Y-8）。画面からは、処理が始まる前の経路
    /// （Step に入る・復帰・停止）が先に要約を空にするため作れない場面で、前の通知が出たまま処理を始める。
    #[test]
    fn evt19_holding_keeps_the_previous_left_summary() {
        let mut h = reduced_host_at_st15();
        let shown = "左 3: 前の通知".to_owned();
        h.live_left = shown.clone();
        h.live_left_key = (Some("main/st-1-5".to_owned()), "前の通知".to_owned());
        h.live_left_seq = 3;
        h.dirty.clear();
        h.update(HostAction::Engine(Op::Input(Input::Command(
            "/make-card sample".to_owned(),
        ))));
        let field = crate::live_region::LIVE_LEFT_FIELD.name;
        let mut ticks = 0;
        while h.model().session().unwrap().state().run.busy.is_some() {
            assert_eq!(
                h.live_left, shown,
                "処理中は前の通知のまま（{ticks} 回目の進行の後）"
            );
            assert!(!h.dirty.contains(&field), "処理中は live-left を積まない");
            h.dirty.clear();
            let addr = h.next_tick().unwrap();
            h.update(HostAction::Engine(Op::Tick(addr)));
            ticks += 1;
        }
        assert!(ticks > 1, "処理中の進行がある");
        assert_ne!(h.live_left, shown, "処理中でなくなった時点で書く");
        assert_eq!(h.live_left_seq, 4);
    }

    /// 処理の区間の終わり（控えを外した操作）は、前の区間と同じ文（同じ Step・同じ件数）でも別の通知として書く
    /// （EVT-19・A11Y-8。#2218）。前の区間の通知は、終わりの直前に鍵を同じ値へ置いて模す（今の core の効果は同じ値を
    /// 書くだけで、同じ Step の 2 回目の区間は差が 0 件になり、外からは同じ文を作れない）。
    #[test]
    fn evt19_the_end_of_an_interval_is_announced_even_with_the_same_text() {
        let mut h = reduced_host_at_st15();
        h.update(HostAction::Engine(Op::Input(Input::Command(
            "/make-card sample".to_owned(),
        ))));
        let tick = |h: &mut EngineHost| {
            let addr = h.next_tick().unwrap();
            h.update(HostAction::Engine(Op::Tick(addr)));
        };
        while h.model().session().unwrap().state().run.busy.is_some() {
            let last = h
                .model()
                .session()
                .unwrap()
                .state()
                .run
                .busy
                .as_ref()
                .is_some_and(|b| b.done.saturating_add(1) >= b.total);
            if last {
                h.live_left_key = (
                    Some("main/st-1-5".to_owned()),
                    crate::live_region::left_text(
                        &h.model()
                            .session()
                            .unwrap()
                            .ir()
                            .nodes
                            .iter()
                            .find(|n| n.uid == "main/st-1-5")
                            .unwrap()
                            .step
                            .title,
                        1,
                    ),
                );
                h.live_left_seq = 7;
            }
            tick(&mut h);
        }
        assert_eq!(h.live_left_seq, 8, "同じ文でも区間の終わりに 1 回書く");
        assert!(h.live_left.starts_with("左 8: "), "{}", h.live_left);
        assert!(h.dirty.contains(&crate::live_region::LIVE_LEFT_FIELD.name));
    }
}
