//! ホストの入力欄（Hello）。ホスト（`host::EngineHost`）が内包し、`glue::mount_app` 経由で mount される。
//!
//! 単体の Component としても動く（既存の試験が使う）。入力欄の上限（SAFE-21。TASK-158）の受け口と、
//! 送信済みの一覧（受講者の文字列の非解釈の表示。SAFE-11。TASK-150）への積み込みまでを持つ。送信の後に下書きを空にする判断（TERM-1）は、エンジンの判定を知るホストの責務である。core・contract に型を足さず、この crate の中で閉じる。

// native ビルドでは glue が無く、試験以外から使われない。
#![cfg_attr(
    not(target_arch = "wasm32"),
    allow(
        dead_code,
        reason = "native ビルドでは glue が無く、試験以外から使われない"
    )
)]

use std::collections::VecDeque;

use fandhe_frontend_core::{bind_attr_token, bind_text, el, text, Node};
use fandhe_frontend_interactive::{Component, DirtyTracked};
use fandhe_frontend_wasm_client::{BindingSource, BoundValue};

use fandhe_workshop_contract::key_decide::{decide, FieldState};
use fandhe_workshop_core::learner_os::LearnerOs;

use crate::a11y::LOG_LIST_TESTID;
use crate::action::{RuntimeAction, ESC_KEYDOWN_ATTRS};
use crate::candidates::CommandTable;
use crate::input_limit::{clamp_draft, notice_for};
use crate::key_route::{
    after_esc, completion_choice, esc_input, esc_route, field_state, tab_input, EscRoute,
};
use crate::learner_text::learner_line;
use crate::list_policy::keyed_view_or_notice;
use crate::modifier_key::{
    copy_key_hint, os_choice_value, parse_os_choice, paste_key_hint, KEY_SEP_CLASS, OPERATION_KEYS,
};
use crate::parts::{FieldKind, PartField};
use crate::profile::InputField;
use crate::terminal_area::{InputPort, RunStatus, RUN_STATE_FIELD, STATE_ATTR};

/// 右の入力欄の `id` と、見える名前（`<label for>`）の文字。名前は教材に依らない固定の文字（#2284）。
const DRAFT_INPUT_ID: &str = "draft-input";
const DRAFT_LABEL: &str = "コマンドや文の入力";
const DRAFT_PLACEHOLDER: &str = "コマンドを入力";
/// コマンドの無い教材（`commands: {}`）の案内。欄に打てるのは文だけで、「コマンド」と出すと
/// 手元の道具で打つ式などを欄に打つ取り違えを招く（#2662）。
const DRAFT_PLACEHOLDER_TEXT_ONLY: &str = "文を入力";

/// 案内欄が束縛される field 名。
const FIELD_NOTICE: &str = "input_notice";

/// 送信済みの一覧が束縛される field 名（`keyed_list` の差分更新の対象）。
const FIELD_LOG: &str = "learner_log";

/// 送信済みの一覧の field。`list_policy::keyed_view` を通すための宣言（FEND-15）。
const LEARNER_LOG_FIELD: PartField = PartField {
    name: FIELD_LOG,
    kind: FieldKind::KeyedList,
};

/// 候補の一覧が束縛される field 名（`keyed_list` の差分更新の対象。TASK-440）。
const FIELD_CANDIDATES: &str = "input_candidates";

/// 候補の一覧の field。`list_policy::keyed_view_or_notice` を通すための宣言（FEND-15）。
const CANDIDATES_FIELD: PartField = PartField {
    name: FIELD_CANDIDATES,
    kind: FieldKind::KeyedList,
};

/// 修飾キーの案内（`key-hint`）が束縛される field 名（TASK-285 1/2。JUDGE-28）。
const FIELD_KEY_HINT: &str = "key_hint";

/// 操作の説明（`op-guide`）のコピーの項目が束縛される field 名（TASK-392 1/2。A11Y-25。#2295）。
const FIELD_COPY_HINT: &str = "copy_hint";

/// 「キー: 働き」の項目を、キーを `kbd` の粒にした `li` にする（#2277）。区切りの「:」は見た目からだけ隠し、
/// 読み上げと `textContent` は「キー: 働き」のまま残す。区切りの無い文はそのまま 1 つの文字にする。
fn key_item(item: &str) -> Node {
    match item.split_once(": ") {
        Some((key, what)) => el(
            "li",
            vec![],
            vec![
                el("kbd", vec![], vec![text(key)]),
                el("span", vec![("class", KEY_SEP_CLASS)], vec![text(":")]),
                text(format!(" {what}")),
            ],
        ),
        None => el("li", vec![], vec![text(item)]),
    }
}

/// この入力欄が持つ field 名。ホストが、部品の field との衝突の検査に使う。
pub(crate) const HELLO_FIELDS: [&str; 5] = [
    FIELD_NOTICE,
    FIELD_LOG,
    FIELD_CANDIDATES,
    FIELD_KEY_HINT,
    FIELD_COPY_HINT,
];

/// 送信済みの一覧に残す最大の件数。超えたら古い順に捨てる。
/// `keyed_list` の上限（4,096 件）に届かない値にして、`Err` を通常の経路にしない。
const MAX_LEARNER_ENTRIES: usize = 256;

/// 固定の文言を描画するだけの画面。
///
/// 試験の設定（`test-hooks`）では、keydown の属性が届くことを確かめる受信回数を持つ（TASK-346）。
#[derive(Debug, Default)]
pub struct HelloView {
    /// 入力欄の値。上限（コードポイント）で切った後のもの。
    draft: String,
    /// 直近の入力で上限を超えて切り捨てたか。案内文の表示を決める。
    over_limit: bool,
    /// 送信済みの本文と、単調に増える通し番号（一覧の項目のキーになる）。
    entries: VecDeque<(u64, String)>,
    /// 次に振る通し番号。
    next_seq: u64,
    /// 候補の元になるコマンド表。IR を持たないホストでは空で、一覧は開かない。
    commands: CommandTable,
    /// Esc で一覧を閉じたときの下書き。下書きがこの値と違う値に変わるまで閉じたままにする。
    /// spec に明記が無く、prototype の `closed_for` の挙動に合わせた（TASK-440 1/2）。
    closed_for: Option<String>,
    /// 入力欄の表示（PACK-20）。`Hidden` なら入力欄・候補の一覧・送信を DOM に出さない。
    input_field: InputField,
    /// 推定した受講者の OS（D-48・JUDGE-28）。修飾キーの案内の文言だけを決める表示の状態で、履歴・実行環境には入れない。
    learner_os: LearnerOs,
    /// 直近の `update` で変わった field。上流が束縛点の更新に使う。
    dirty: Vec<&'static str>,
    /// keydown の probe が受け取った回数。配信する設定には存在しない。
    #[cfg(feature = "test-hooks")]
    keydown_probe: u32,
    /// root の中の Esc（`esc`）を受け取った回数。配信する設定には存在しない（TASK-350）。
    #[cfg(feature = "test-hooks")]
    esc_count: u32,
}

/// 入力欄が受け付けるアクション。配信する設定でも下書きの更新・送信・OS の選択・Esc・停止を受け付け、keydown の probe（`KeydownProbe`）だけが試験の設定（`test-hooks`）にある。
#[derive(Debug)]
pub enum HelloAction {
    /// 入力欄の値の更新（`data-action-input="draft"`。payload は欄の全文）。
    SetDraft(String),
    /// 送信（`data-action="submit"`）。本文は状態の下書きから取り、DOM は読まない。
    Submit,
    /// OS の選択（`data-action-change="os"`。payload は option の値 `mac`・`windows`。TASK-285 2/2）。
    /// 表示（`key-hint`）だけを変え、`Session`・履歴・保存には入らない。
    SetOs(LearnerOs),
    /// root の中の Esc（`data-action-keydown="esc"`。FEND-5）。状態を変えない。
    ///
    /// 単体では「Component に届いた」ことと候補を閉じることだけを表す。処理中の停止（`esc_route`）は
    /// ホストが [`HelloView::esc`] を通して Session へ適用する（TASK-436 2/2）。処理中でなく候補も閉じていれば
    /// 取り消しの入力になり、これもホストが適用する（TASK-441 2/2）。
    Esc,
    /// 停止ボタン（`data-action="stop"`。TERM-33）。payload は読まない。単体では状態を変えず、
    /// 処理中の停止への結線はホスト（`host::EngineHost`）が行う。
    Stop,
    /// keydown の probe への入力（`data-action-keydown="keydown-probe"`）。試験の設定のみ。
    #[cfg(feature = "test-hooks")]
    KeydownProbe,
}

impl HelloView {
    /// 画面を作る。
    pub fn new() -> Self {
        Self::default()
    }

    /// コマンド表を受ける。ホストが IR から作って渡す（入力欄は IR を直接引かない）。
    pub(crate) fn set_command_table(&mut self, table: CommandTable) {
        self.commands = table;
        self.closed_for = None;
        self.dirty.clear();
    }

    /// 入力欄の表示を受ける（PACK-20。TASK-450 2/3）。ホストが教材の `pack.profile.input_field` から決めて渡す。
    ///
    /// 入力欄の有無は構造の違いで、束縛点の差分更新では反映されない。そのため構築時（教材を読んだとき）に
    /// 1 度だけ呼び、mount の後には変えない。
    pub(crate) fn set_input_field(&mut self, field: InputField) {
        self.input_field = field;
    }

    /// 推定した受講者の OS を受ける（TASK-285 1/2）。`persist::mount_with_history` が mount の前に 1 度だけ呼ぶ。
    ///
    /// 束縛点の差分更新には乗せない（dirty にしない）。mount 後の切り替え（受講者が選ぶ欄）は
    /// [`HelloAction::SetOs`] が `key_hint` を dirty にして行う。
    pub(crate) fn set_learner_os(&mut self, os: LearnerOs) {
        self.learner_os = os;
    }

    /// OS を選ぶ欄。option はすべて固定の文字列で、いまの OS に合うものにだけ静的な `selected` を付ける。
    /// 変更後の DOM の選択は受講者の操作の値のまま状態と一致するため、束縛にはしない。
    fn os_field(&self) -> Node {
        let current = os_choice_value(self.learner_os);
        let opt = |value: &'static str, label: &'static str| {
            let mut attrs = vec![("value", value)];
            if current == Some(value) {
                attrs.push(("selected", ""));
            }
            el("option", attrs, vec![text(label)])
        };
        let mut placeholder = vec![("value", ""), ("disabled", "")];
        if current.is_none() {
            placeholder.push(("selected", ""));
        }
        el(
            "p",
            vec![("data-testid", "os-field")],
            vec![el(
                "label",
                vec![],
                vec![
                    text("キーの表示"),
                    el(
                        "select",
                        vec![("data-testid", "os-select"), ("data-action-change", "os")],
                        vec![
                            el("option", placeholder, vec![text("選んでください")]),
                            opt("mac", "macOS"),
                            opt("windows", "Windows"),
                        ],
                    ),
                ],
            )],
        )
    }

    /// 右の列の「入力と送信」の群（`main`）。入力欄・候補・案内欄・送信・停止・早送り・操作の説明の順（#2295）。
    /// `run` は描画の時点の処理の状態で、停止の `data-state` の初期値に使う。以後は束縛点が追う。
    /// `busy_tail` は、停止と同じく処理中だけ見せる区画（早送り）で、停止の直後に置く。
    pub(crate) fn input_main(&self, run: RunStatus, busy_tail: Node) -> Node {
        main_of(self.input_children(run, Some(busy_tail)))
    }

    /// 送信済みの一覧（`log-list`）。右の列の「結果」の群に置く（#2295）。
    /// 件数が 0 でも常に keyed_view で描く（最初の送信から差分の経路に乗せるため）。
    /// Err は data-bind-list を保った通知の一覧に倒す（空の要素にすると全再描画になる。FEND-15）。
    pub(crate) fn log_view(&self) -> Node {
        let items: Vec<(String, Node)> = self
            .entries
            .iter()
            .map(|(seq, body)| (format!("e{seq}"), learner_line(body)))
            .collect();
        let attrs = vec![("data-testid", LOG_LIST_TESTID)];
        keyed_view_or_notice("ol", attrs, &LEARNER_LOG_FIELD, items)
    }

    /// 上部の「…」のメニューに置く OS の選択欄（TERM-38）。入力欄なしの教材では出さない（キーの案内と同じ判定）。
    pub(crate) fn settings_view(&self) -> Option<Node> {
        self.shows_input_area().then(|| self.os_field())
    }

    /// 入力欄の案内。コマンド表が空なら文だけの案内にする。
    fn placeholder(&self) -> &'static str {
        if self.commands.is_empty() {
            DRAFT_PLACEHOLDER_TEXT_ONLY
        } else {
            DRAFT_PLACEHOLDER
        }
    }

    fn input_children(&self, run: RunStatus, busy_tail: Option<Node>) -> Vec<Node> {
        // 最小の画面だった頃の「Hello」の文字は置かない（#2081。受講者に意味の分からない表示のため）。
        let mut children: Vec<Node> = Vec::new();
        // フォーカスできる要素にするのは、上流の配線が keydown の target から closest で属性を探すため。
        // フォーカスが無いと target は body になり、何も起きない。
        #[cfg(feature = "test-hooks")]
        children.push(el(
            "button",
            vec![
                ("type", "button"),
                ("data-testid", "keydown-probe"),
                ("data-action-keydown", "keydown-probe"),
                ("data-keys", "Escape"),
            ],
            vec![text("probe")],
        ));
        // 入力欄なしの教材（`pack.profile.input_field: hidden`）では、入力欄・候補の一覧・送信を DOM に出さない。
        // 「0 件」を DOM の数で確かめられ、Tab 順・読み上げにも入らない。案内欄・停止・送信済みの一覧は残す。
        let shows_input = self.shows_input_area();
        if shows_input {
            // maxlength は UTF-16 の単位で数えるため使わない。上限は update が掛ける。
            // 欄に aria は付けない（a11y の契約）。名前は見える `<label for>` で付ける（WCAG 4.1.2。axe の label。#2284）。
            // 案内欄は role=status で読み上げに乗せる。
            children.push(el(
                "label",
                vec![("for", DRAFT_INPUT_ID), ("data-testid", "draft-label")],
                vec![text(DRAFT_LABEL)],
            ));
            children.push(el(
                "textarea",
                vec![
                    ("id", DRAFT_INPUT_ID),
                    ("data-testid", "draft-input"),
                    ("data-action-input", "draft"),
                    ("placeholder", self.placeholder()),
                ],
                // 再描画で欄が作り直されても、状態の下書きを初期内容として復元する。
                vec![text(&self.draft)],
            ));
            // 候補の一覧。閉じているときは hidden（Tab 順・読み上げから外す）。クリックで選ぶ操作は無く、
            // ボタンに action・payload・候補の文字列の属性は付けない（TERM-42・SAFE-11）。
            let shown = self.visible_candidates();
            let list_id = InputPort::CandidateList.testid();
            let btn_id = InputPort::Candidate.testid();
            let mut list_attrs = vec![("data-testid", list_id)];
            if shown.is_empty() {
                list_attrs.push(("hidden", ""));
            }
            let cand_items: Vec<(String, Node)> = shown
                .iter()
                .map(|c| {
                    let btn = el(
                        "button",
                        vec![
                            ("type", "button"),
                            ("tabindex", "-1"),
                            ("data-testid", btn_id),
                        ],
                        vec![text(c)],
                    );
                    (format!("c{c}"), el("li", vec![], vec![btn]))
                })
                .collect();
            children.push(keyed_view_or_notice(
                "ul",
                list_attrs,
                &CANDIDATES_FIELD,
                cand_items,
            ));
        }
        children.push(bind_text(
            "p",
            vec![("data-testid", "input-notice"), ("role", "status")],
            FIELD_NOTICE,
            notice_for(self.over_limit),
        ));
        if shows_input {
            children.push(el(
                "button",
                vec![
                    ("type", "button"),
                    ("data-testid", "submit-input"),
                    ("data-action", "submit"),
                ],
                vec![text("送信")],
            ));
        }
        // 停止ボタン（TERM-33）。ラベルは固定の文字だけで、payload・教材の文字列は持たない。
        // 見えるのは処理中だけである。要素は残し、`data-state`（状態表示と同じ field に束縛）が `busy` でない間は CSS が
        // `display: none` にする（Tab の順と読み上げからも外れる）。直後の早送りの区画も、この属性で一緒に隠す。
        let state_bind = bind_attr_token(STATE_ATTR, RUN_STATE_FIELD);
        children.push(el(
            "button",
            vec![
                ("type", "button"),
                ("data-testid", InputPort::Stop.testid()),
                ("data-action", "stop"),
                (STATE_ATTR, run.data_state()),
                ("data-bind-attr", state_bind.as_str()),
            ],
            vec![text("停止")],
        ));
        children.extend(busy_tail);
        if shows_input {
            children.push(self.operation_guide());
        }
        children
    }

    /// 操作の説明（`op-guide`。A11Y-25）。キーごとに 1 項目の一覧で、貼り付けの項目が `key-hint`（JUDGE-28）。
    /// 修飾キーを使う 2 項目だけを束縛し、OS の選び直しで項目の文字だけが替わる。role・aria は付けない。
    /// 推定できない OS ではコピーの項目が空の文字になり、CSS が隠す（OS を選ぶ促しは貼り付けの項目の 1 か所）。
    fn operation_guide(&self) -> Node {
        let mut items: Vec<Node> = OPERATION_KEYS.iter().map(|k| key_item(k)).collect();
        items.push(bind_text(
            "li",
            vec![],
            FIELD_COPY_HINT,
            copy_key_hint(self.learner_os),
        ));
        items.push(bind_text(
            "li",
            vec![("data-testid", "key-hint")],
            FIELD_KEY_HINT,
            paste_key_hint(self.learner_os),
        ));
        el("ul", vec![("data-testid", "op-guide")], items)
    }

    /// 入力欄を出すか。キーの案内（`key-hint`）もこの判定の下に置く。OS の選択欄（TERM-38。TASK-285 2/2）も同じ。
    pub(crate) fn shows_input_area(&self) -> bool {
        self.input_field.shows_input_area()
    }

    /// いま画面に出す候補。Esc で閉じた下書きのままなら空。
    fn visible_candidates(&self) -> Vec<String> {
        if self.closed_for.as_deref() == Some(self.draft.as_str()) {
            return Vec::new();
        }
        self.commands.candidates(&self.draft)
    }

    /// 候補の一覧が開いているか（TERM-42）。
    pub(crate) fn candidates_open(&self) -> bool {
        !self.visible_candidates().is_empty()
    }

    /// 入力欄の値。glue が DOM へ書き戻すために読む。
    pub(crate) fn draft(&self) -> &str {
        &self.draft
    }

    /// 下書きを空にする（`SetDraft("")` と同じ意味）。送信を受け入れた後に、ホストが呼ぶ（TERM-1）。
    ///
    /// `update` と違い dirty を消さない。直前の `Submit` が積んだ field を残したまま、案内・候補の変化を足すため、
    /// ホストは `Submit` と本関数の後に 1 度だけ `dirty_fields` を読む。単体の `Submit` は下書きを残す
    /// （空にするかどうかは、エンジンの判定を知るホストの責務である）。
    pub(crate) fn clear_draft(&mut self) {
        let before = self.visible_candidates();
        if self.over_limit {
            self.dirty.push(FIELD_NOTICE);
        }
        self.over_limit = false;
        self.draft.clear();
        self.closed_for = None;
        if self.visible_candidates() != before {
            self.dirty.push(FIELD_CANDIDATES);
        }
    }

    /// ページを読み直した直後と同じ状態に戻す（「この入力を残さない」。SAFE-28）。
    ///
    /// 下書き・上限の案内・閉じた印・送信済みの一覧を空にする。受講者が入れた値が画面に残らないようにするのが目的で、
    /// 呼び出し元はホスト（`EngineHost::secret_discard`）だけ。通し番号は戻さない（一覧のキーを一意に保つ）。
    /// 3 つの field を dirty にし、`<textarea>` への書き戻しはホストが頼む。
    pub(crate) fn reset_for_reload(&mut self) {
        self.draft.clear();
        self.over_limit = false;
        self.closed_for = None;
        self.entries.clear();
        self.dirty.clear();
        self.dirty
            .extend([FIELD_NOTICE, FIELD_LOG, FIELD_CANDIDATES]);
    }

    /// 直近の入力で切り捨てが起きたか（試験用の口が読む）。
    #[cfg(feature = "test-hooks")]
    pub(crate) fn over_limit(&self) -> bool {
        self.over_limit
    }

    /// keydown の probe が受け取った回数（試験用の口が読む）。
    #[cfg(feature = "test-hooks")]
    pub(crate) fn keydown_probe(&self) -> u32 {
        self.keydown_probe
    }

    /// Esc を 1 回受け取り、行き先を返す。候補を閉じる処理は中で行い、Session への適用は呼び出し元（ホスト）が
    /// 返り値の `op` で行う。`busy` はホストが Session から取る（処理中なら停止の行き先になる。TERM-7）。
    pub(crate) fn esc(&mut self, busy: bool, composing: bool) -> EscRoute {
        // `update` と同じく前の操作の dirty を引き継がない（今回変わった field だけを載せる）。
        self.dirty.clear();
        let state = FieldState {
            busy,
            composing_marker: composing,
            ..field_state(!self.draft.is_empty(), self.candidates_open())
        };
        let route = esc_route(decide(&esc_input(), &state));
        if state.candidates_open && !after_esc(state, &route).candidates_open {
            self.closed_for = Some(self.draft.clone());
            self.dirty.push(FIELD_CANDIDATES);
        }
        #[cfg(feature = "test-hooks")]
        {
            self.esc_count = self.esc_count.saturating_add(1);
        }
        route
    }

    /// Tab の補完を 1 回受け取り、下書きが変わったかを返す（TERM-11・D-60）。
    ///
    /// 呼び出し元はホストの `HostAction::Complete`（配送はタイマーの予約を通るため、keydown の時点から状態が
    /// 変わりうる）。配送の時点の状態で判定をやり直し、一覧が閉じている・文字が無い・候補が無いときは何もしない。
    /// 候補は `visible_candidates`（`unsupported` は表に入っていない。TERM-42）で、選び方は契約の
    /// `first_completion`（先頭）に任せる。DOM には触れない。書き戻しはホストが `draft_sync_request` で頼む。
    pub(crate) fn complete(&mut self) -> bool {
        // `update` と同じく前の操作の dirty を引き継がない。
        self.dirty.clear();
        let shown = self.visible_candidates();
        let state = field_state(!self.draft.is_empty(), !shown.is_empty());
        let Some(choice) = completion_choice(decide(&tab_input(), &state), &shown) else {
            return false;
        };
        let choice = choice.clone();
        let changed = self.draft != choice;
        self.replace_draft(&choice);
        changed
    }

    /// 本文の「例」を下書きに入れる（TERM-37）。下書きがあるときは黙って置き換えず、何もしないで偽を返す。
    pub(crate) fn insert_example(&mut self, value: &str) -> bool {
        self.dirty.clear();
        let ready = self.draft.is_empty();
        if ready {
            self.replace_draft(value);
        }
        ready
    }

    /// 下書きを置き換える。上限・案内・閉じた印・候補の変化の dirty を積む（`SetDraft`・補完・例の挿入が共有する）。
    fn replace_draft(&mut self, value: &str) {
        let before = self.visible_candidates();
        let (clamped, over) = clamp_draft(value);
        if over != self.over_limit {
            self.dirty.push(FIELD_NOTICE);
        }
        self.over_limit = over;
        // 値が変わらない入力でも、上限で切った値の書き戻しは glue が毎回確かめる。
        if self.draft != clamped {
            self.draft = clamped.to_owned();
        }
        // 閉じた下書きから変わったら、閉じた印を外す（再び開けるようにする）。
        if self.closed_for.as_deref() != Some(self.draft.as_str()) {
            self.closed_for = None;
        }
        if self.visible_candidates() != before {
            self.dirty.push(FIELD_CANDIDATES);
        }
    }

    /// root の中の Esc を受け取った回数（試験用の口が読む）。
    #[cfg(feature = "test-hooks")]
    pub(crate) fn esc_count(&self) -> u32 {
        self.esc_count
    }
}

impl Component for HelloView {
    type Action = HelloAction;

    fn update(&mut self, action: Self::Action) {
        self.dirty.clear();
        match action {
            HelloAction::SetDraft(value) => self.replace_draft(&value),
            HelloAction::Submit => {
                if self.draft.is_empty() {
                    return;
                }
                self.entries.push_back((self.next_seq, self.draft.clone()));
                self.next_seq = self.next_seq.saturating_add(1);
                while self.entries.len() > MAX_LEARNER_ENTRIES {
                    self.entries.pop_front();
                }
                self.dirty.push(FIELD_LOG);
            }
            HelloAction::SetOs(os) => {
                if self.learner_os != os {
                    self.learner_os = os;
                    self.dirty.push(FIELD_KEY_HINT);
                    self.dirty.push(FIELD_COPY_HINT);
                }
            }
            HelloAction::Esc => {
                self.esc(false, false);
            }
            // 停止の適用はホストの責務。単体では何も変えない。
            HelloAction::Stop => {}
            #[cfg(feature = "test-hooks")]
            HelloAction::KeydownProbe => {
                self.keydown_probe = self.keydown_probe.saturating_add(1);
            }
        }
    }

    /// 単体の画面。ホストの外（単体の試験）でだけ使い、入力の群の後ろに設定（OS の選択）と送信済みの一覧を足して
    /// `main` に包む。処理の状態を持たないので停止は待機中として描く。ホストは [`HelloView::input_main`]・
    /// [`HelloView::log_view`]・[`HelloView::settings_view`] を右の列の 3 群へ別々に置く（#2295）。
    fn view(&self) -> Node {
        let mut children = self.input_children(RunStatus::Idle, None);
        children.extend(self.settings_view());
        children.push(self.log_view());
        main_of(children)
    }

    fn decode_action(name: &str, payload: &str) -> Option<Self::Action> {
        if name == "os" {
            return parse_os_choice(payload).map(HelloAction::SetOs);
        }
        if name == "draft" {
            return Some(HelloAction::SetDraft(payload.to_owned()));
        }
        if name == "submit" {
            return Some(HelloAction::Submit);
        }
        if name == "stop" {
            return Some(HelloAction::Stop);
        }
        if let Some(RuntimeAction::Esc) = RuntimeAction::decode(name, payload) {
            return Some(HelloAction::Esc);
        }
        #[cfg(feature = "test-hooks")]
        if name == "keydown-probe" {
            return Some(HelloAction::KeydownProbe);
        }
        None
    }
}

/// 入力の群を `main` に包む。root の中の Esc を属性で届ける（FEND-5・D-30）。prevent-default・ignore-repeat は付けない
/// （押しっぱなしの扱いは FEND-18・TASK-364 で決める）。変換中の除外は上流が行う。
fn main_of(children: Vec<Node>) -> Node {
    let mut main_attrs = vec![("data-testid", "hello-root")];
    main_attrs.extend(ESC_KEYDOWN_ATTRS);
    el("main", main_attrs, children)
}

impl DirtyTracked for HelloView {
    fn dirty_fields(&self) -> &[&'static str] {
        &self.dirty
    }
}

impl BindingSource for HelloView {
    fn bound_value(&self, field: &str) -> Option<BoundValue> {
        match field {
            FIELD_NOTICE => Some(BoundValue::Text(notice_for(self.over_limit).to_owned())),
            FIELD_KEY_HINT => Some(BoundValue::Text(paste_key_hint(self.learner_os).to_owned())),
            FIELD_COPY_HINT => Some(BoundValue::Text(copy_key_hint(self.learner_os).to_owned())),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fandhe_frontend_wasm_full::render_component_html;

    fn table(names: &[&str]) -> CommandTable {
        CommandTable::new("/", names.iter().map(|n| (*n).to_owned()))
    }

    #[test]
    fn complete_は先頭の候補に置き換える() {
        let mut v = HelloView::new();
        v.set_command_table(table(&["make-note", "help"]));
        v.update(HelloAction::SetDraft("/".to_owned()));
        assert!(v.complete());
        assert_eq!(v.draft(), "/help");
        assert!(!v.candidates_open());
        assert_eq!(v.dirty_fields(), [FIELD_CANDIDATES]);
    }

    #[test]
    fn complete_は閉じた一覧と候補の無い下書きでは何もしない() {
        let mut v = HelloView::new();
        v.set_command_table(table(&["help"]));
        v.update(HelloAction::SetDraft("/he".to_owned()));
        v.esc(false, false);
        assert!(!v.complete());
        assert_eq!(v.draft(), "/he");
        assert!(v.dirty_fields().is_empty());
        v.update(HelloAction::SetDraft("/zzz".to_owned()));
        assert!(!v.complete());
        // コマンド表が空なら一覧は開かず、補完もしない。
        let mut empty = HelloView::new();
        empty.update(HelloAction::SetDraft("/he".to_owned()));
        assert!(!empty.complete());
    }

    #[test]
    fn renders_hello_root_without_placeholder() {
        let html = render_component_html(&HelloView::new());
        assert!(html.contains("data-testid=\"hello-root\""), "{html}");
        assert!(!html.contains("data-testid=\"message\""), "{html}");
        assert!(!html.contains(">Hello<"), "{html}");
    }

    #[test]
    fn 入力欄の案内はコマンドの無い教材では文の案内になる() {
        let html = render_component_html(&HelloView::new());
        assert!(html.contains("placeholder=\"文を入力\""), "{html}");
        assert!(!html.contains("コマンドを入力"), "{html}");
        let mut v = HelloView::new();
        v.set_command_table(table(&["help"]));
        let html = render_component_html(&v);
        assert!(html.contains("placeholder=\"コマンドを入力\""), "{html}");
    }

    #[cfg(not(feature = "test-hooks"))]
    #[test]
    fn 配信設定の描画には_keydown_の_probe_が入らない() {
        let html = render_component_html(&HelloView::new());
        assert!(
            !html.contains("data-action-keydown=\"keydown-probe\""),
            "{html}"
        );
        assert!(!html.contains("keydown-probe"), "{html}");
        assert!(HelloView::decode_action("keydown-probe", "").is_none());
    }

    #[cfg(feature = "test-hooks")]
    #[test]
    fn 試験設定の_probe_は_keydown_の属性を持ち_受信回数を数える() {
        let mut view = HelloView::new();
        let html = render_component_html(&view);
        assert!(
            html.contains("data-action-keydown=\"keydown-probe\""),
            "{html}"
        );
        assert!(html.contains("data-keys=\"Escape\""), "{html}");
        let a = HelloView::decode_action("keydown-probe", "").expect("decoded");
        view.update(a);
        assert_eq!(view.keydown_probe(), 1);
    }

    #[test]
    fn main_が_esc_の_keydown_の属性を持ち_prevent_default_などは持たない() {
        let html = render_component_html(&HelloView::new());
        let start = html.find("<main").expect("main");
        let tag = &html[start..start + html[start..].find('>').expect("end")];
        assert!(tag.contains("data-action-keydown=\"esc\""), "{tag}");
        assert!(tag.contains("data-keys=\"Escape\""), "{tag}");
        assert!(!html.contains("data-keydown-prevent-default"), "{html}");
        assert!(!html.contains("data-keydown-ignore-repeat"), "{html}");
    }

    #[test]
    fn esc_は_payload_が_escape_のときだけ復号される() {
        assert!(matches!(
            HelloView::decode_action("esc", "Escape"),
            Some(HelloAction::Esc)
        ));
        for (n, p) in [
            ("esc", ""),
            ("esc", "Enter"),
            ("esc", "Shift+Escape"),
            ("Esc", "Escape"),
        ] {
            assert!(HelloView::decode_action(n, p).is_none(), "{n} {p}");
        }
    }

    #[test]
    fn stop_ボタンは固定の属性と文字だけを持つ() {
        let html = render_component_html(&HelloView::new());
        assert!(html.contains("data-testid=\"stop-btn\""), "{html}");
        assert!(html.contains("data-action=\"stop\""), "{html}");
        assert!(html.contains(">停止</button>"), "{html}");
        assert_eq!(
            html.matches(concat!("data-", "payload")).count(),
            0,
            "{html}"
        );
    }

    #[test]
    fn stop_は_payload_を読まず復号され_状態を変えない() {
        for p in ["", "x"] {
            assert!(matches!(
                HelloView::decode_action("stop", p),
                Some(HelloAction::Stop)
            ));
        }
        let mut v = HelloView::new();
        v.update(HelloAction::SetDraft("下書き".to_owned()));
        v.update(HelloAction::Stop);
        assert_eq!(v.draft(), "下書き");
        assert!(v.dirty_fields().is_empty());
    }

    #[test]
    fn esc_は処理中なら停止へ向かう() {
        use fandhe_workshop_core::input::{Control, Op};
        let mut v = HelloView::new();
        assert_eq!(v.esc(true, false).op, Some(Op::Control(Control::Stop)));
        assert_ne!(v.esc(false, false).op, Some(Op::Control(Control::Stop)));
    }

    #[test]
    fn esc_は印が立つと停止も閉じるも取り消しもしない() {
        let mut v = HelloView::new();
        v.set_command_table(table(&["help"]));
        v.update(HelloAction::SetDraft("/he".to_owned()));
        let route = v.esc(true, true);
        assert_eq!(route.op, None);
        assert!(v.candidates_open());
    }

    #[test]
    fn esc_は状態を変えない() {
        let mut v = HelloView::new();
        v.update(HelloAction::SetDraft("下書き".to_owned()));
        v.update(HelloAction::Submit);
        v.update(HelloAction::SetDraft("続き".to_owned()));
        let entries = v.entries.clone();
        v.update(HelloAction::Esc);
        assert_eq!(v.draft(), "続き");
        assert_eq!(v.entries, entries);
        assert!(v.dirty_fields().is_empty());
    }

    #[test]
    fn esc_は前の操作の_dirty_を引き継がない() {
        let mut v = HelloView::new();
        v.update(HelloAction::SetDraft("下書き".to_owned()));
        v.update(HelloAction::SetDraft("x".repeat(100_000)));
        assert!(!v.dirty_fields().is_empty());
        v.esc(false, false);
        assert!(v.dirty_fields().is_empty());
    }

    #[cfg(feature = "test-hooks")]
    #[test]
    fn esc_の受信回数を数える() {
        let mut v = HelloView::new();
        v.update(HelloAction::Esc);
        v.update(HelloAction::Esc);
        assert_eq!(v.esc_count(), 2);
        assert_eq!(v.keydown_probe(), 0);
    }

    #[test]
    fn 描画に入力欄と案内欄があり_maxlength_は無い() {
        let html = render_component_html(&HelloView::new());
        assert!(html.contains("data-action-input=\"draft\""), "{html}");
        assert!(html.contains("data-testid=\"input-notice\""), "{html}");
        assert!(html.contains("role=\"status\""), "{html}");
        assert!(!html.contains("maxlength"), "{html}");
    }

    #[test]
    fn 超過と解除で案内が出て消え_dirty_は変化のときだけ() {
        use crate::input_limit::notice_for;
        use fandhe_workshop_contract::limits::MAX_INPUT_CODE_POINTS;
        let mut v = HelloView::new();
        let over = "あ".repeat(MAX_INPUT_CODE_POINTS + 1);
        v.update(HelloAction::SetDraft(over));
        assert_eq!(v.draft().chars().count(), MAX_INPUT_CODE_POINTS);
        assert_eq!(v.dirty_fields(), ["input_notice"]);
        assert_eq!(
            v.bound_value("input_notice"),
            Some(BoundValue::Text(notice_for(true).to_owned()))
        );
        // 超過のまま再入力しても、案内は変わらない。
        v.update(HelloAction::SetDraft(
            "あ".repeat(MAX_INPUT_CODE_POINTS + 5),
        ));
        assert!(v.dirty_fields().is_empty());
        // 1 文字消すと案内が消える。
        v.update(HelloAction::SetDraft(
            "あ".repeat(MAX_INPUT_CODE_POINTS - 1),
        ));
        assert_eq!(v.dirty_fields(), ["input_notice"]);
        assert_eq!(
            v.bound_value("input_notice"),
            Some(BoundValue::Text(String::new()))
        );
    }

    #[test]
    fn judge23_上限ちょうどで1文字打っても下書きは変わらず_案内だけが立つ() {
        use crate::input_limit::notice_for;
        use fandhe_workshop_contract::limits::MAX_INPUT_CODE_POINTS;
        let full = "あ".repeat(MAX_INPUT_CODE_POINTS);
        let mut v = HelloView::new();
        v.update(HelloAction::SetDraft(full.clone()));
        assert_eq!(
            v.bound_value("input_notice"),
            Some(BoundValue::Text(String::new()))
        );
        // 上限ちょうどの状態で 1 文字打つと、下書きは変わらず、案内だけが立つ。
        v.update(HelloAction::SetDraft(format!("{full}x")));
        assert_eq!(v.draft(), full);
        assert_eq!(v.dirty_fields(), ["input_notice"]);
        assert_eq!(
            v.bound_value("input_notice"),
            Some(BoundValue::Text(notice_for(true).to_owned()))
        );
        // 1 文字消すと案内が空に戻り、input_notice が dirty になる。
        v.update(HelloAction::SetDraft(
            "あ".repeat(MAX_INPUT_CODE_POINTS - 1),
        ));
        assert_eq!(
            v.bound_value("input_notice"),
            Some(BoundValue::Text(String::new()))
        );
        assert_eq!(v.dirty_fields(), ["input_notice"]);
    }

    #[test]
    fn judge23_上限で切った後の送信は上限の文字列を1件積む() {
        use fandhe_workshop_contract::limits::MAX_INPUT_CODE_POINTS;
        let mut v = HelloView::new();
        v.update(HelloAction::SetDraft(
            "あ".repeat(MAX_INPUT_CODE_POINTS + 1),
        ));
        // 貼り付け（SetDraft）だけでは一覧は増えない（JUDGE-25）。
        assert!(v.entries.is_empty());
        v.update(HelloAction::Submit);
        assert_eq!(v.entries.len(), 1);
        let body = v.entries.back().map(|e| e.1.as_str()).unwrap_or_default();
        assert_eq!(body.chars().count(), MAX_INPUT_CODE_POINTS);
    }

    #[test]
    fn 入力欄は下書きを初期内容として描画する() {
        let mut v = HelloView::new();
        v.update(HelloAction::SetDraft("下書き<b>".to_owned()));
        let html = render_component_html(&v);
        assert!(html.contains("下書き&lt;b&gt;</textarea>"), "{html}");
    }

    #[test]
    fn 読み直しの初期化は下書き_送信済みの一覧_案内を空にし_通し番号は戻さない() {
        let mut v = HelloView::new();
        v.update(HelloAction::SetDraft("first".to_owned()));
        v.update(HelloAction::Submit);
        v.update(HelloAction::SetDraft("second".to_owned()));
        let seq = v.next_seq;
        v.reset_for_reload();
        assert_eq!(v.draft(), "");
        assert!(v.entries.is_empty());
        assert_eq!(v.next_seq, seq);
        assert_eq!(
            v.dirty_fields(),
            [FIELD_NOTICE, FIELD_LOG, FIELD_CANDIDATES]
        );
        assert!(!render_component_html(&v).contains("first"));
    }

    #[test]
    fn 下書きが空の送信は一覧も_dirty_も変えない() {
        let mut v = HelloView::new();
        v.update(HelloAction::Submit);
        assert!(v.entries.is_empty());
        assert!(v.dirty_fields().is_empty());
    }

    #[test]
    fn 送信で一覧が増え_dirty_が立ち_下書きは残る() {
        let mut v = HelloView::new();
        v.update(HelloAction::SetDraft("a".to_owned()));
        v.update(HelloAction::Submit);
        assert_eq!(v.entries.len(), 1);
        assert_eq!(v.dirty_fields(), [FIELD_LOG]);
        assert_eq!(v.draft(), "a");
    }

    #[test]
    fn 複数行の下書きは改行を保って一覧に積まれる() {
        // JUDGE-13・S-29: 改行は trim も分割もせず、文字ノードの `\n` として残る。
        let body = "一行目のメモ\n二行目のメモ";
        let mut v = HelloView::new();
        v.update(HelloAction::SetDraft(body.to_owned()));
        v.update(HelloAction::Submit);
        assert_eq!(v.entries.back().map(|e| e.1.as_str()), Some(body));
        let html = render_component_html(&v);
        assert!(html.contains(body), "{html}");
    }

    #[test]
    fn 貼り付けた複数行の下書きは改行を保ち_貼り付けだけでは一覧が増えない() {
        // JUDGE-25: 貼り付けは input 経由の SetDraft で入る。値は加工されず、送信は Submit だけが起こす。
        for body in ["a\nb\nc\n", "x\ty\n\tz", "/help\n/list\n/quit"] {
            let mut v = HelloView::new();
            v.update(HelloAction::SetDraft(body.to_owned()));
            assert!(v.entries.is_empty(), "{body:?}");
            v.update(HelloAction::Submit);
            assert_eq!(v.entries.len(), 1);
            assert_eq!(v.entries.back().map(|e| e.1.as_str()), Some(body));
        }
    }

    #[test]
    fn 一覧は上限を超えると古い順に捨て_キーは重複しない() {
        let mut v = HelloView::new();
        v.update(HelloAction::SetDraft("a".to_owned()));
        for _ in 0..=MAX_LEARNER_ENTRIES {
            v.update(HelloAction::Submit);
        }
        assert_eq!(v.entries.len(), MAX_LEARNER_ENTRIES);
        assert_eq!(v.entries.front().map(|e| e.0), Some(1));
        let html = render_component_html(&v);
        assert!(!html.contains("data-key=\"e0\""), "{html}");
        assert!(html.contains("data-key=\"e256\""), "{html}");
    }

    #[test]
    fn 記法を含む本文は記法の文字のまま描かれ_要素にならない() {
        let mut v = HelloView::new();
        let body = "# 見出し\n[x](https://example.invalid/a) <b>太字</b> `code` **強調**";
        v.update(HelloAction::SetDraft(body.to_owned()));
        v.update(HelloAction::Submit);
        let html = render_component_html(&v);
        assert!(html.contains("# 見出し"), "{html}");
        assert!(html.contains("[x](https://example.invalid/a)"), "{html}");
        assert!(html.contains("&lt;b&gt;太字&lt;/b&gt;"), "{html}");
        for tag in ["<a ", "<img", "<h1", "<code", "<strong", "<b>"] {
            assert!(!html.contains(tag), "{tag}: {html}");
        }
    }

    fn count_of(html: &str, needle: &str) -> usize {
        html.matches(needle).count()
    }

    #[test]
    fn 入力欄なしでは入力欄_候補の一覧_送信を出さず停止と案内欄は残す() {
        let mut v = HelloView::new();
        v.set_input_field(InputField::Hidden);
        let out = render_component_html(&v);
        for id in ["draft-input", "candidate-list", "submit-input"] {
            assert_eq!(count_of(&out, &format!("data-testid=\"{id}\"")), 0, "{out}");
        }
        assert!(!out.contains("<textarea"), "{out}");
        assert_eq!(count_of(&out, "data-testid=\"stop-btn\""), 1, "{out}");
        assert_eq!(count_of(&out, "data-testid=\"input-notice\""), 1, "{out}");
        assert_eq!(count_of(&out, "data-testid=\"hello-root\""), 1, "{out}");
        assert!(out.contains("data-action-keydown"), "{out}");
        assert_eq!(crate::a11y::check_no_undefined(&v.view()), Ok(()));
    }

    #[test]
    fn 修飾キーの案内は推定した_os_の文言で_入力欄なしでは出ない() {
        let hint = |os: LearnerOs, hidden: bool| {
            let mut v = HelloView::new();
            v.set_learner_os(os);
            if hidden {
                v.set_input_field(InputField::Hidden);
            }
            assert!(v.dirty_fields().is_empty());
            render_component_html(&v)
        };
        let mac = hint(LearnerOs::Mac, false);
        assert!(mac.contains("貼り付け: Cmd+V"), "{mac}");
        let win = hint(LearnerOs::Windows, false);
        assert!(win.contains("貼り付け: Ctrl+V"), "{win}");
        let unknown = hint(LearnerOs::Unknown, false);
        assert!(unknown.contains("OS を選ぶと"), "{unknown}");
        assert!(
            !unknown.contains("Cmd") && !unknown.contains("Ctrl"),
            "{unknown}"
        );
        for out in [&mac, &win, &unknown] {
            assert_eq!(count_of(out, "data-testid=\"key-hint\""), 1, "{out}");
            assert!(out.contains("data-bind-text=\"key_hint\""), "{out}");
        }
        let hidden = hint(LearnerOs::Mac, true);
        assert_eq!(count_of(&hidden, "data-testid=\"key-hint\""), 0, "{hidden}");
        assert_eq!(count_of(&hidden, "data-testid=\"op-guide\""), 0, "{hidden}");
        assert_eq!(count_of(&mac, "data-testid=\"op-guide\""), 1, "{mac}");
        assert!(mac.contains("Cmd+C"), "{mac}");
        assert!(win.contains("Ctrl+C"), "{win}");
    }

    #[test]
    fn os_の選ぶ欄は_入力欄の下にだけ出し_selected_は推定に合う() {
        let render = |os: LearnerOs, hidden: bool| {
            let mut v = HelloView::new();
            v.set_learner_os(os);
            if hidden {
                v.set_input_field(InputField::Hidden);
            }
            render_component_html(&v)
        };
        for os in [LearnerOs::Mac, LearnerOs::Windows, LearnerOs::Unknown] {
            let out = render(os, false);
            assert_eq!(count_of(&out, "data-testid=\"os-select\""), 1, "{out}");
            assert_eq!(count_of(&out, "selected"), 1, "{out}");
        }
        assert_eq!(count_of(&render(LearnerOs::Mac, true), "<select"), 0);
        assert!(HelloView::decode_action("os", "windows").is_some());
        assert!(HelloView::decode_action("os", "Windows").is_none());
        assert!(HelloView::decode_action("os", "").is_none());
    }

    #[test]
    fn 既定では入力欄_候補の一覧_送信を出す() {
        let out = render_component_html(&HelloView::new());
        for id in ["draft-input", "candidate-list", "submit-input", "stop-btn"] {
            assert_eq!(count_of(&out, &format!("data-testid=\"{id}\"")), 1, "{out}");
        }
    }

    #[test]
    fn 入力欄は_label_for_で名前を持ち_入力欄なしでは出さない() {
        let out = render_component_html(&HelloView::new());
        assert_eq!(
            count_of(
                &out,
                "<label for=\"draft-input\" data-testid=\"draft-label\">コマンドや文の入力</label>"
            ),
            1,
            "{out}"
        );
        assert_eq!(count_of(&out, "<textarea id=\"draft-input\""), 1, "{out}");
        assert_eq!(count_of(&out, " id=\"draft-input\""), 1, "{out}");
        let mut v = HelloView::new();
        v.set_input_field(InputField::Hidden);
        assert_eq!(count_of(&render_component_html(&v), "draft-label"), 0);
    }

    #[test]
    fn 一覧に項目があっても_a11y_の未定義は無い() {
        let mut v = HelloView::new();
        v.update(HelloAction::SetDraft("a".to_owned()));
        v.update(HelloAction::Submit);
        assert_eq!(crate::a11y::check_no_undefined(&v.view()), Ok(()));
    }

    #[test]
    fn submit_は_payload_を無視して_submit_になる() {
        assert!(matches!(
            HelloView::decode_action("submit", "任意"),
            Some(HelloAction::Submit)
        ));
    }

    #[test]
    fn unknown_action_is_ignored() {
        assert!(HelloView::decode_action("click", "").is_none());
    }

    #[test]
    fn view_has_no_undefined_a11y_items() {
        // 枠の組み立て（TASK-517 1/2）はホストの view が担い、shell の check_complete は
        // `tests/shell_frame_host.rs` で通す。a11y の check_complete は、ライブの欄などの領域を TERM（TASK-450）が
        // 足すのを待つ（入力欄だけの部分的な画面では check_no_undefined にとどめる）。
        let view = HelloView::new().view();
        assert_eq!(crate::a11y::check_no_undefined(&view), Ok(()));
    }
}
