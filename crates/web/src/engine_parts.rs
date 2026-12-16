//! 3 つの表示（右のログ・左の成果物・復習）と選択肢・承認のボタンの部品（TASK-347 2/2・TASK-445・TASK-447。FEND-2）。
//!
//! 呼び出し元は `host::EngineHost` で、[`standard_registry`] の登録簿を持って `view`・`bound_value` を振り分ける。
//! 部品はどれも `&HostModel` を読むだけで、状態を変える口を持たない。3 つの表示の内容は同じイベント列
//! （`Session::log()`）から core が導いた値（`Projection`・世界状態）だけで決まるため、3 つの表示は
//! 同じ列の別の見え方になる。選択肢の部品（`offers`）は `Session` の現在の Step と IR を読む（`tests/host_contract.rs` が増分と一括の一致を、
//! `tools/browser/three-views.test.mjs` が DOM での一致を確かめるのは 3 つの表示）。
//!
//! 仮のもの（持ち主が別にあるため、ここで確定しない）:
//! - `data-testid`（`part-log`・`part-artifact-view`・`part-review`）・束縛点の名前は、
//!   TASK-431・TASK-467・TASK-511 が決める。ログの行の型は TASK-431 に準拠済み（`log_lines`。TASK-434）で、
//!   識別子 `part-log*` だけが仮のまま残る（`log-list` の引き継ぎは TASK-517）。
//! - 親の一覧 `ul` の `data-testid`（`part-log-list`・`part-review-list`）も同じ持ち主の
//!   仮のものである。左の成果物の親は、ビューごとに `view-list`（`artifact_view::list_attrs`）で確定済みである。親要素の属性は、上流が dirty な更新のたびに `view()` の属性列へ同期し、無い属性を消す
//!   （FEND-15）ため、`view()` に書く。JS で後付けしない。
//! - 状態表示 `run-status` は `LogPart` の中の仮の位置に置く（選択肢の部品は `Offers` として別に登録した）。
//!   配置は TASK-517・TASK-438 が決める。Step の状態表示 `step-status`（TASK-435）も同じ位置に置く。
//! - 受講者の入力文字列は、ログの行（`log_lines`）が `learner_text::learner_part` の文字ノードで描く。
//!   入力欄の送信済み一覧は `learner_text::learner_line` で描く。
//! - ログと復習は、1 リストが約 1,000 項目を超えないよう古い側を要約行へ畳む（TASK-360 1/2。
//!   `list_policy::plan_fold`）。4,096 件の安全弁は残り、超えたら先頭の 4,095 件と状態の行（`data-list-limit`）に打ち切り、
//!   親の `data-bind-list` を保って全再描画を避ける（`list_policy::keyed_view_or_notice`。TASK-360 2/2）。
//!   左の成果物の行の組み立ては `product_rows` と各ビューの差し替え口が持つ（TASK-799）。行が目安を超えたら古い Step の行を要約へ畳む（`artifact_fold`。最新の Step の行は畳まない。TASK-484 1/2）。
//!
//! 経路・Step の ID は教材由来の信頼できない文字列である。属性値・文字ノードとして `render` の既定の
//! エスケープに通し、生 HTML の経路は使わない（SAFE-11）。

use std::collections::{BTreeMap, BTreeSet};

use fandhe_frontend_core::{bind_attr_token, bind_text, el, text, Node};
use fandhe_frontend_wasm_client::BoundValue;
use fandhe_workshop_contract::view_root::is_under;
use fandhe_workshop_core::event::Event;
use fandhe_workshop_core::input::Input;
use fandhe_workshop_core::projection::{Mark, MarkKind, ReviewItem};
use fandhe_workshop_core::step_status::StepStatus;
use fandhe_workshop_core::world::World;
use fandhe_workshop_core::Session;

use crate::a11y::{ChangeMark, TESTID_ATTR};
use crate::app_demo_view;
use crate::artifact_fold::fold_rows;
use crate::artifact_view::{
    declared_kinds, list_attrs, DeclaredView, Phase, ViewKind, ACTION_ATTR, PAYLOAD_ATTR,
    POINT_ACTION, VIEW_LIST_FIELDS,
};
use crate::card_view;
use crate::check_view;
use crate::diff_view;
use crate::document_view;
use crate::export_notice::{export_notice_text, EXPORT_NOTICE_FIELD};
use crate::file_tree_view;
use crate::host::HostModel;
use crate::left_phase::{phase_list, LEFT_FOCUS_ATTR, LEFT_PHASE_FIELD};
use crate::limit_notice::limit_notice;
pub use crate::list_policy::LIST_ERROR_ATTR;
use crate::list_policy::{
    fold_node, keyed_view_or_notice, plan_fold, FoldEntry, FoldKind, LIST_ITEMS_TARGET,
};
use crate::log_lines::{line_from_event, line_kind_from_event, line_node, ui_labels};
use crate::offers::OffersPart;
use crate::parts::{DisplayPart, FieldKind, PartField, PartKind, PartRegistry};
use crate::product_rows::{
    awaited_target_paths, current_target_paths, path_depth, ProductCtx, ProductItems,
    POINT_TARGET_ATTR, POINT_TARGET_CLASS, POINT_TARGET_TEXT,
};
use crate::profile::ViewTabs;
use crate::row_title::row_label;
use crate::run_status::run_status;
use crate::secret_notice::{
    secret_notice_text, ACTION_SECRET_DISCARD, ACTION_SECRET_KEEP, SECRET_CHOICE_FIELD,
    SECRET_CHOICE_TESTID, SECRET_DISCARD_LABEL, SECRET_DISCARD_TESTID, SECRET_KEEP_LABEL,
    SECRET_KEEP_TESTID, SECRET_NOTICE_FIELD,
};
use crate::stale_notice::{stale_notice_text, STALE_NOTICE_FIELD};
use crate::step_done::shows_done;
use crate::step_status::{last_achieved, next_hint, step_status};
use crate::task_tree;
use crate::terminal_area::{
    step_status_word, RUN_STATE_FIELD, RUN_STATUS_TESTID, STATE_ATTR, STEP_STATUS_TESTID,
};
use crate::view_only_notice::{view_only_notice_text, VIEW_ONLY_NOTICE_FIELD};
use crate::view_select::{
    declared_views, tab_kinds, view_label, ACTION_SELECT_VIEW, SELECTED_ATTR,
    VIEW_SELECT_BUTTON_TESTID, VIEW_SELECT_FIELD, VIEW_SELECT_TESTID,
};

/// 親の一覧の属性（FEND-15）。`keyed_view` へ渡す `view()` の属性列で、固定値だけにする。
const LOG_LIST_ATTRS: [(&str, &str); 1] = [("data-testid", "part-log-list")];
const REVIEW_LIST_ATTRS: [(&str, &str); 1] = [("data-testid", "part-review-list")];

const F_LOG: &[PartField] = &[
    PartField {
        name: "engine_log_rows",
        kind: FieldKind::KeyedList,
    },
    PartField {
        name: "engine_log_consumed",
        kind: FieldKind::Bound,
    },
    PartField {
        name: "run_status_word",
        kind: FieldKind::Bound,
    },
    PartField {
        name: RUN_STATE_FIELD,
        kind: FieldKind::Bound,
    },
    PartField {
        name: "step_status_word",
        kind: FieldKind::Bound,
    },
    // 末尾に足す（[2]..[4] は位置で参照している）。遷移の上限で止めた理由の通知欄（SAFE-34）。
    PartField {
        name: "log_notice",
        kind: FieldKind::Bound,
    },
    // 履歴の書き出しの案内の通知欄（SAVE-29・D-57。TASK-340）。末尾に足す（[2]..[6] は位置で参照している）。
    PartField {
        name: EXPORT_NOTICE_FIELD,
        kind: FieldKind::Bound,
    },
    // 秘密情報らしい文字列の警告の通知欄（SAFE-27・TASK-164 1/3）。末尾に足す（[2]..[7] は位置で参照している）。
    PartField {
        name: SECRET_NOTICE_FIELD,
        kind: FieldKind::Bound,
    },
    // 古いタブの「保存されていない」通知欄（SAVE-13・D-56。TASK-325）。末尾に足す（[2]..[7] は位置で参照している）。
    PartField {
        name: STALE_NOTICE_FIELD,
        kind: FieldKind::Bound,
    },
    // 秘密情報の警告の選択のボタンの一覧（SAFE-28・TASK-164 3/3）。末尾に足す（[2]..[9] は位置で参照している）。
    // 静的な子にせず keyed list に置くのは、警告の有無だけの更新で dirty な field を束縛点に解決するため（全再描画にしない）。
    PartField {
        name: SECRET_CHOICE_FIELD,
        kind: FieldKind::KeyedList,
    },
    // 表示だけで開いた履歴の理由の通知欄（VER-8・TASK-176 1/2）。末尾に足す（[2]..[10] は位置で参照している）。
    PartField {
        name: VIEW_ONLY_NOTICE_FIELD,
        kind: FieldKind::Bound,
    },
    // 確認待ちの次の一手（#2289）。末尾に足す（[2]..[11] は位置で参照している）。
    PartField {
        name: "step_next_hint",
        kind: FieldKind::Bound,
    },
];
/// 左の成果物の束縛点。ビューごとの keyed list 7 本・選択のボタンの list・世界状態の読み終えた長さ・前後の切り替えの list の 10 件。
const F_ARTIFACT: &[PartField] = &[
    VIEW_LIST_FIELDS[0],
    VIEW_LIST_FIELDS[1],
    VIEW_LIST_FIELDS[2],
    VIEW_LIST_FIELDS[3],
    VIEW_LIST_FIELDS[4],
    VIEW_LIST_FIELDS[5],
    VIEW_LIST_FIELDS[6],
    VIEW_SELECT_FIELD,
    PartField {
        name: "artifact_consumed",
        kind: FieldKind::Bound,
    },
    // 位置で引く field（`F_ARTIFACT_CONSUMED`）をずらさないよう末尾に足す。
    LEFT_PHASE_FIELD,
];
/// `F_ARTIFACT` の中の `artifact_consumed` の位置。
const F_ARTIFACT_CONSUMED: usize = 8;
const F_REVIEW: &[PartField] = &[
    PartField {
        name: "review_items",
        kind: FieldKind::KeyedList,
    },
    PartField {
        name: "review_consumed",
        kind: FieldKind::Bound,
    },
];

/// 4 部品（ログ・成果物・復習・選択肢）を登録した標準の登録簿。field は固定で、入力欄の field（`HELLO_FIELDS`）とは衝突しない。
///
/// 登録の拒否は起きない構成だが、`expect` を避けるため、拒否されたら登録済みの分だけを返す（安全側。
/// 試験が 4 件の登録を固定する）。
pub fn standard_registry() -> PartRegistry<HostModel> {
    let mut r = PartRegistry::new();
    let parts: [Box<dyn DisplayPart<HostModel>>; 4] = [
        Box::new(LogPart),
        Box::new(ArtifactPart),
        Box::new(ReviewPart),
        Box::new(OffersPart),
    ];
    for p in parts {
        if r.register(p).is_err() {
            break;
        }
    }
    r
}

/// イベントの種類名。表示と試験の照合に使う固定の名前で、教材の値は含まない。
/// `Event` は `non_exhaustive` のため、足された種類は `other` に倒す。
pub fn event_kind_name(event: &Event) -> &'static str {
    match event {
        Event::Entered { .. } => "entered",
        Event::ModuleEntered { .. } => "module_entered",
        Event::ModuleExited { .. } => "module_exited",
        Event::InputReceived { .. } => "input_received",
        Event::Progress { .. } => "progress",
        Event::Judged { .. } => "judged",
        Event::Accepted { .. } => "accepted",
        Event::Achieved { .. } => "achieved",
        Event::Skipped { .. } => "skipped",
        Event::Transitioned { .. } => "transitioned",
        Event::ChapterCompleted { .. } => "chapter_completed",
        Event::Flag { .. } => "flag",
        Event::Changed { .. } => "changed",
        Event::Stopped { .. } => "stopped",
        Event::Moved { .. } => "moved",
        Event::CheckpointSaved { .. } => "checkpoint_saved",
        Event::Restored { .. } => "restored",
        Event::Begun { .. } => "begun",
        Event::HintOpened { .. } => "hint_opened",
        Event::Reloaded { .. } => "reloaded",
        Event::Refused { .. } => "refused",
        Event::Ignored { .. } => "ignored",
        Event::Warning { .. } => "warning",
        Event::TransitionLimitReached { .. } => "transition_limit_reached",
        _ => "other",
    }
}

/// 変化の印の種類を、見た目の印（A11Y-22）へ写す。未知の種類は印なし。
pub fn change_mark(kind: MarkKind) -> Option<ChangeMark> {
    match kind {
        MarkKind::Put => Some(ChangeMark::Add),
        MarkKind::Removed => Some(ChangeMark::Remove),
        MarkKind::AttrChanged => Some(ChangeMark::Change),
        _ => None,
    }
}

/// 左の成果物の行（経路の辞書順）。世界状態にある経路と、削除の印が付いた経路を合わせる。
/// 印は世界状態にある経路か削除のものだけを付ける。
pub fn artifact_rows(world: &World, marks: &[Mark]) -> Vec<(String, Option<ChangeMark>)> {
    let mut rows: BTreeMap<&str, Option<ChangeMark>> =
        world.keys().map(|p| (p.as_str(), None)).collect();
    for m in marks {
        let mark = change_mark(m.kind);
        if world.contains_key(&m.path) || m.kind == MarkKind::Removed {
            rows.insert(m.path.as_str(), mark);
        }
    }
    rows.into_iter().map(|(p, m)| (p.to_owned(), m)).collect()
}

/// 世界状態 `after` に、印 `Removed` の経路の要素を `before` から足した写し。行の印は `artifact_rows` が決め、ここは中身だけを補う。
fn with_removed(after: &World, before: &World, marks: &[Mark]) -> World {
    let mut out = after.clone();
    for m in marks.iter().filter(|m| m.kind == MarkKind::Removed) {
        if let Some(e) = before.get(&m.path) {
            out.entry(m.path.clone()).or_insert_with(|| e.clone());
        }
    }
    out
}

fn consumed_text(model: &HostModel) -> String {
    model.projection().consumed().to_string()
}

fn consumed_bound(field: &str, own: &str, model: &HostModel) -> Option<BoundValue> {
    (field == own).then(|| BoundValue::Text(consumed_text(model)))
}

/// 行の `li` に、試験が元のイベントへ辿るための属性（イベントの位置・Step）を足す。
/// 値は 10 進の数字と検証済みの `StepUid` だけで、`terminal_area` は必須の属性しか見ないため違反にならない。
fn with_trace(node: Node, event: u32, step: &str) -> Node {
    match node {
        Node::Element {
            tag,
            mut attrs,
            children,
        } => {
            attrs.push(("data-event".to_owned(), event.to_string()));
            attrs.push(("data-step".to_owned(), step.to_owned()));
            Node::Element {
                tag,
                attrs,
                children,
            }
        }
        other => other,
    }
}

/// 状態表示（`run-status`。TASK-436）。語は文字ノード 1 つ、`data-state` は束縛点で更新する。
///
/// 値は `RunStatus` の固定の語だけで、教材や受講者の文字列を含まない。`data-state` を `aria-*` の束縛へ
/// 替えない（`a11y` の `bound-a11y-attribute` が禁じる。ライブの属性は TASK-366 の持ち分）。
/// 置き場所は仮で、画面の配置（TASK-517・TASK-438）が決めたら移す。
fn run_status_node(model: &HostModel) -> Node {
    let status = run_status(model.live_session());
    let token = bind_attr_token(STATE_ATTR, F_LOG[3].name);
    bind_text(
        "span",
        vec![
            ("data-testid", RUN_STATUS_TESTID),
            (STATE_ATTR, status.data_state()),
            ("data-bind-attr", token.as_str()),
        ],
        F_LOG[2].name,
        status.word(),
    )
}

/// Step の状態表示（`step-status`。TASK-435）の語。語なしは空の文字である。
/// 「次へ」で移った後は、前の Step の達成を出さない（いまの Step が達成したように読めるため。#2365）。
/// 完了の表示を出さない Step の達成は、ここでしか伝わらないため残す（TERM-31）。
fn step_status_text(model: &HostModel) -> &'static str {
    let status = if model.done().is_some() {
        Some(StepStatus::Achieved)
    } else {
        model.session().and_then(|s| {
            let told = last_achieved(s).is_some_and(|d| {
                s.state().run.current.as_ref() != Some(d) && shows_done(s.ir(), d)
            });
            step_status(Some(s)).filter(|st| *st != StepStatus::Achieved || !told)
        })
    };
    status.and_then(step_status_word).unwrap_or("")
}

/// Step の状態表示。語は文字ノード 1 つで、固定の 2 語か空だけを出す（教材・受講者の文字列は入らない）。
/// 属性は足さない（契約の語彙を増やさないため）。置き場所は `run-status` と同じく仮である。
fn step_status_node(model: &HostModel) -> Node {
    bind_text(
        "span",
        vec![("data-testid", STEP_STATUS_TESTID)],
        F_LOG[4].name,
        step_status_text(model),
    )
}

/// 右のログ。行にできるイベント 1 件が 1 行で、キーはイベントの位置（追記だけで安定する）。
/// 行の構造は `log_lines`（TASK-431 準拠）が持ち、行にしないイベントは飛ばす。
struct LogPart;

impl DisplayPart<HostModel> for LogPart {
    fn kind(&self) -> PartKind {
        PartKind::Log
    }
    fn fields(&self) -> &'static [PartField] {
        F_LOG
    }
    fn view(&self, model: &HostModel) -> Node {
        let events = model.session().map(|s| s.log()).unwrap_or(&[]);
        // 画面の Step と別の章の行は出さない（#2656）。記録（`ops`）と書き出しには残る。
        // 章は上部の位置と同じく `top_position` で導き、画面の章か行の章が導けないときは絞らない。
        let chapter_of = |uid: &str| {
            model
                .session()
                .and_then(|s| crate::top_position::top_position(s.ir(), uid))
                .map(|(c, _)| c)
        };
        let here = model.screen_step().and_then(|u| chapter_of(&u.0));
        let mut chapters: BTreeMap<&str, Option<String>> = BTreeMap::new();
        // 表示される行の参照だけを先に集め、(世代, Step) が同じ連続の範囲をグループにする。
        // 畳まれる行は `LogLine`（文字列の複製）もノードも作らない。種類の判定は `line_kind_from_event` が行う。
        let shown: Vec<_> = model
            .projection()
            .log()
            .iter()
            .filter(|row| {
                let Some(here) = here.as_deref() else {
                    return true;
                };
                let step = row.at.step.0.as_str();
                chapters
                    .entry(step)
                    .or_insert_with(|| chapter_of(step))
                    .as_deref()
                    .is_none_or(|c| c == here)
            })
            .filter(|row| {
                events.get(row.event as usize).is_some_and(|e| {
                    // 動きの抑制のときは段階の行を出さない（A11Y-11）。畳みと要約の行数も絞った後の列で数える。
                    line_kind_from_event(e, model.judged_text(row.event))
                        .is_some_and(|k| crate::motion::shows_kind(model.reduced_motion(), k))
                })
            })
            .collect();
        let mut starts: Vec<usize> = Vec::new();
        for (i, row) in shown.iter().enumerate() {
            let same = i
                .checked_sub(1)
                .and_then(|p| shown.get(p))
                .is_some_and(|prev| prev.at == row.at);
            if !same {
                starts.push(i);
            }
        }
        let bounds = |g: usize| {
            let from = starts.get(g).copied().unwrap_or(shown.len());
            let to = starts.get(g + 1).copied().unwrap_or(shown.len());
            (from, to)
        };
        let lens: Vec<usize> = (0..starts.len())
            .map(|g| {
                let (from, to) = bounds(g);
                to - from
            })
            .collect();
        // 画面操作の受付の行は、内部の ID でなく押した行の題で出す（#2287）。
        let ui_rows: BTreeSet<u32> = shown
            .iter()
            .filter(|row| {
                matches!(
                    events.get(row.event as usize),
                    Some(Event::InputReceived {
                        input: Input::Ui { .. },
                        ..
                    })
                )
            })
            .map(|row| row.event)
            .collect();
        let labels = ui_labels(events, &ui_rows);
        let data_row = |i: usize| {
            let row = shown.get(i)?;
            let text = labels
                .get(&row.event)
                .copied()
                // 選択肢・「直す」の対象の受付の行は、ID でなく宣言の表示名で出す（#2515）。
                .or_else(|| model.session().and_then(|s| s.input_label(row.event)))
                .or_else(|| model.judged_text(row.event));
            let line = line_from_event(events.get(row.event as usize)?, text)?;
            let node = line_node(row.at.generation.0, &line)?;
            Some((
                format!("r{}", row.event),
                with_trace(node, row.event, row.at.step.0.as_str()),
            ))
        };
        let mut items: Vec<(String, Node)> = Vec::new();
        for entry in plan_fold(&lens, LIST_ITEMS_TARGET) {
            match entry {
                FoldEntry::Rows { group, skip } => {
                    let (from, to) = bounds(group);
                    items.extend((from.saturating_add(skip)..to).filter_map(data_row));
                }
                FoldEntry::Summary { group, rows } => {
                    if let Some(row) = shown.get(bounds(group).0) {
                        items.push((
                            format!("s{}", row.event),
                            fold_node(FoldKind::Step, 1, rows, Some(row.at.step.0.as_str()), false),
                        ));
                    }
                }
                FoldEntry::Older { groups, rows } => items.push((
                    "fold-older".to_owned(),
                    fold_node(FoldKind::Older, groups, rows, None, false),
                )),
                FoldEntry::Head { rows, .. } => items.push((
                    "fold-head".to_owned(),
                    fold_node(FoldKind::Head, 1, rows, None, false),
                )),
            }
        }
        let list = keyed_view_or_notice("ul", LOG_LIST_ATTRS.to_vec(), &F_LOG[0], items);
        el(
            "section",
            vec![("data-testid", "part-log")],
            vec![
                run_status_node(model),
                step_status_node(model),
                // 確認待ちの次の一手（#2289）。識別子は付けない（右のエリアの識別子は契約の閉じた一覧）。
                bind_text(
                    "span",
                    vec![("class", "step-next")],
                    F_LOG[11].name,
                    next_hint(model.live_session()),
                ),
                // 広い幅では、ログが伸びても入力欄を動かさないよう、この入れ物の中だけをスクロールさせる。
                // キーボードでスクロールできるよう、フォーカスを受ける。狭い幅では箱を作らず（CSS）、フォーカスも受けない。
                el(
                    "div",
                    vec![("class", "sh-log"), ("tabindex", "0")],
                    vec![list],
                ),
                // 遷移の上限で止めた理由の通知欄（SAFE-34）。`role` は静的に書き、束縛しない（A11Y-7）。
                bind_text(
                    "p",
                    vec![("data-testid", "log-notice"), ("role", "status")],
                    F_LOG[5].name,
                    limit_notice(model.session()).as_str(),
                ),
                // 履歴を保存できなかったことの表示はここに置かない。枠の通知欄 `shell-notice` の `save-failed` 項目が出す（SHELL-18。TASK-534 1/2）。
                // 履歴の書き出しの案内（SAVE-29）。配置は仮で、TASK-534 が決める。
                bind_text(
                    "p",
                    vec![("data-testid", "export-notice"), ("role", "status")],
                    F_LOG[6].name,
                    export_notice_text(model.export_hint()),
                ),
                // 秘密情報らしい文字列の警告（SAFE-27）。形の名前だけを出す。配置は仮で、TASK-534 が決める。
                bind_text(
                    "p",
                    vec![("data-testid", "secret-notice"), ("role", "status")],
                    F_LOG[7].name,
                    secret_notice_text(model.secret_warning()).as_str(),
                ),
                // 警告の選択のボタン（SAFE-28）。警告があるときだけ 2 つ出す。配置と文言は仮で、TASK-534 が決める。
                secret_choice_list(model),
                // 古いタブの通知（SAVE-13）。保存失敗の `save-notice` とは別の欄で、一度出たら消えない。配置は仮。
                bind_text(
                    "p",
                    vec![("data-testid", "stale-notice"), ("role", "status")],
                    F_LOG[8].name,
                    stale_notice_text(model.stale_tab()),
                ),
                // 表示だけで開いた履歴の理由（VER-8）。固定の文言と理由のコードだけで、履歴の値を含めない。配置は仮。
                bind_text(
                    "p",
                    vec![("data-testid", "view-only-notice"), ("role", "status")],
                    F_LOG[10].name,
                    view_only_notice_text(model.view_only_reason()).as_str(),
                ),
                bind_text(
                    "span",
                    vec![("data-testid", "part-log-consumed"), ("hidden", "")],
                    F_LOG[1].name,
                    consumed_text(model),
                ),
            ],
        )
    }
    fn bound_value(&self, field: &str, model: &HostModel) -> Option<BoundValue> {
        let status = run_status(model.live_session());
        match field {
            f if f == F_LOG[2].name => Some(BoundValue::Text(status.word().to_owned())),
            f if f == F_LOG[3].name => Some(BoundValue::Text(status.data_state().to_owned())),
            f if f == F_LOG[4].name => Some(BoundValue::Text(step_status_text(model).to_owned())),
            f if f == F_LOG[5].name => Some(BoundValue::Text(limit_notice(model.session()))),
            f if f == F_LOG[6].name => Some(BoundValue::Text(
                export_notice_text(model.export_hint()).to_owned(),
            )),
            f if f == F_LOG[8].name => Some(BoundValue::Text(
                stale_notice_text(model.stale_tab()).to_owned(),
            )),
            f if f == F_LOG[10].name => Some(BoundValue::Text(view_only_notice_text(
                model.view_only_reason(),
            ))),
            f if f == F_LOG[7].name => {
                Some(BoundValue::Text(secret_notice_text(model.secret_warning())))
            }
            f if f == F_LOG[11].name => {
                Some(BoundValue::Text(next_hint(model.live_session()).to_owned()))
            }
            _ => consumed_bound(field, F_LOG[1].name, model),
        }
    }
}

/// 警告の選択のボタンの一覧（SAFE-28）。警告が無いときは空の一覧（`hidden`）。文字・属性値は閉じた集合の固定値だけ（SAFE-11）。
fn secret_choice_list(model: &HostModel) -> Node {
    let button = |key: &str, testid: &'static str, action: &'static str, label: &'static str| {
        (
            key.to_owned(),
            el(
                "li",
                vec![],
                vec![el(
                    "button",
                    vec![
                        ("type", "button"),
                        (TESTID_ATTR, testid),
                        (ACTION_ATTR, action),
                    ],
                    vec![text(label)],
                )],
            ),
        )
    };
    let (attrs, items) = if model.secret_warning().is_empty() {
        (
            vec![(TESTID_ATTR, SECRET_CHOICE_TESTID), ("hidden", "")],
            Vec::new(),
        )
    } else {
        (
            vec![(TESTID_ATTR, SECRET_CHOICE_TESTID)],
            vec![
                button(
                    "keep",
                    SECRET_KEEP_TESTID,
                    ACTION_SECRET_KEEP,
                    SECRET_KEEP_LABEL,
                ),
                button(
                    "discard",
                    SECRET_DISCARD_TESTID,
                    ACTION_SECRET_DISCARD,
                    SECRET_DISCARD_LABEL,
                ),
            ],
        )
    };
    keyed_view_or_notice("ul", attrs, &F_LOG[LOG_SECRET_CHOICE], items)
}

/// `F_LOG` の中の `secret_choice` の位置。
const LOG_SECRET_CHOICE: usize = 9;

/// ビューの種類ごとの差し替え口（各 `*_view.rs` の `product_items`）へ振り分ける。左の成果物と復習画面が呼ぶ。
/// 振り分けはここ 1 か所だけにする。種類が増えたらコンパイルで気づけるよう `_` の腕は置かない。
pub(crate) fn view_items(ctx: &ProductCtx<'_>) -> ProductItems {
    match ctx.selected {
        ViewKind::FileTree => file_tree_view::product_items(ctx),
        ViewKind::Document => document_view::product_items(ctx),
        ViewKind::Diff => diff_view::product_items(ctx),
        ViewKind::TaskTree => task_tree::product_items(ctx),
        ViewKind::CardList => card_view::product_items(ctx),
        ViewKind::CheckList => check_view::product_items(ctx),
        ViewKind::AppDemo => app_demo_view::product_items(ctx),
    }
}

/// 左の成果物。選ばれたビューの行の組み立ては [`view_items`] が振り分ける。
/// 親の一覧・畳み・選択のボタンはここで持つ。経路の行の組み立ては `product_rows`、文書の本文は `document_view` にある。
struct ArtifactPart;

impl DisplayPart<HostModel> for ArtifactPart {
    fn kind(&self) -> PartKind {
        PartKind::ArtifactView
    }
    fn fields(&self) -> &'static [PartField] {
        F_ARTIFACT
    }
    fn view(&self, model: &HostModel) -> Node {
        let selected = model.selected_view();
        // 指せる行の宛先に使う宣言 ID。core は `spec.targets[].view` と完全一致で照合するため、種類の綴りではなく
        // 教材が宣言した ID を使う。宣言が無い（既定のビュー）なら `None` で、全行を表示だけにする。
        let views = model
            .session()
            .map(|s| declared_views(s, model.screen_step()))
            .unwrap_or_default();
        let declared = declared_kinds(&views);
        let declared_id: Option<String> = declared
            .iter()
            .find(|(k, _)| *k == selected)
            .map(|(_, id)| (*id).to_owned());
        // 選ばれた種類のビューの `root` の下の行だけを出す（PACK-55）。`None` は絞らない。
        let root = model.left_root();
        // 今の Step が指す対象の経路。畳みの対象から外す（畳むと古い経路を指せず Step を達成できない）。
        let pinned_paths: BTreeSet<String> = declared_id
            .as_deref()
            .zip(model.session())
            .map(|(id, s)| current_target_paths(s, id))
            .unwrap_or_default();
        // 「前」（#2390）は印が付く前の世界状態を印なしで描く。宣言 ID を渡さないので、どの行も指せない。
        let phase = model.left_phase();
        let before = (phase == Some(Phase::Before)).then(|| model.left_world_before());
        let (world, marks) = before
            .as_ref()
            .map_or((model.left_world(), model.left_marks()), |w| (w, &[][..]));
        // `world_list: hidden` では世界状態の行を作らない（PACK-22・TASK-481 1/2）。7 本の list は項目 0 件になる。
        let world_rows = if model.left_pane().world_list.is_shown() {
            let mut rows = artifact_rows(world, marks);
            rows.retain(|(p, _)| is_under(p, root));
            rows
        } else {
            Vec::new()
        };
        // 「後」で消した行の題・状態は、「前」と同じ出所の要素から読む（後の世界状態には無い）。
        let filled = (before.is_none() && marks.iter().any(|m| m.kind == MarkKind::Removed))
            .then(|| with_removed(world, &model.left_world_before(), marks));
        // 動きを抑える設定で処理中の間は、処理の前の値を描く（`left_world`。EVT-19）。
        let ctx = ProductCtx {
            world: filled.as_ref().unwrap_or(world),
            world_rows: &world_rows,
            selected,
            declared_id: declared_id
                .as_deref()
                .filter(|_| before.is_none() && model.done().is_none()),
            body: model.session().map(Session::ir).zip(declared_id.as_deref()),
            pinned_paths: &pinned_paths,
        };
        let ProductItems {
            mut rows,
            list_attrs: mut selected_attrs,
        } = view_items(&ctx);
        // 今回の操作で変わった行に寄せ先の印を付ける（#2556）。「前」の行には付けない。
        if before.is_none() {
            let focus = model.left_focus();
            for (path, _, node, _) in &mut rows {
                if let (true, Node::Element { attrs, .. }) = (focus.contains(path.as_str()), node) {
                    attrs.push((LEFT_FOCUS_ATTR.to_owned(), String::new()));
                }
            }
        }
        // 押すのを待っている宛先の行に、属性と文字の印を足す（#2655）。指せる行（`ctx.declared_id` がある間）だけ。
        let awaited = ctx
            .declared_id
            .zip(model.live_session())
            .map(|(id, s)| awaited_target_paths(s, id))
            .unwrap_or_default();
        for (path, _, node, _) in &mut rows {
            let Node::Element {
                attrs, children, ..
            } = node
            else {
                continue;
            };
            let pointable = attrs
                .iter()
                .any(|(k, v)| k == ACTION_ATTR && v == POINT_ACTION);
            if pointable && awaited.contains(path.as_str()) {
                attrs.push((POINT_TARGET_ATTR.to_owned(), String::new()));
                children.push(el(
                    "span",
                    vec![("class", POINT_TARGET_CLASS)],
                    vec![text(POINT_TARGET_TEXT)],
                ));
            }
        }
        // 「前」に無い深さ 0 の行が「後」にあることを、字下げを決める app.css に伝える（#2430）。
        if before.is_some()
            && model
                .left_world()
                .keys()
                .any(|p| path_depth(p) == 0 && is_under(p, root))
        {
            selected_attrs.push(("data-after-root", ""));
        }
        // 目安を超えたときだけ、古い Step の行を要約 1 行へ畳む（TASK-484 1/2。D-46）。
        let log = model.session().map_or(&[][..], |s| {
            let l = s.log();
            l.get(..model.left_log_len()).unwrap_or(l)
        });
        let items: Vec<(String, Node)> = fold_rows(log, rows);
        // 選択のボタン。出す種類は `view_tabs` が決める（ART-12・PACK-22）。静的な子にせず keyed list に置くのは、
        // 選択だけの更新で dirty な field を束縛点に解決するため（上流は解決できないと全再描画にする）。
        let buttons = model.session().map_or_else(Vec::new, |s| {
            let views = declared_views(s, model.screen_step());
            select_buttons(&views, selected, model.left_pane().view_tabs)
        });
        let select_attrs = if buttons.is_empty() {
            vec![(TESTID_ATTR, VIEW_SELECT_TESTID), ("hidden", "")]
        } else {
            vec![(TESTID_ATTR, VIEW_SELECT_TESTID)]
        };
        let select_list = keyed_view_or_notice("ul", select_attrs, &VIEW_SELECT_FIELD, buttons);
        // 行は選ばれたビューの list だけに入れ、他の 6 本は空で hidden にする。
        let mut children = vec![select_list];
        let mut rows = Some(items);
        for kind in ViewKind::ALL {
            let is_selected = kind == selected;
            let view_rows = if is_selected {
                rows.take().unwrap_or_default()
            } else {
                Vec::new()
            };
            // 上限超過は、元の行を `keyed_view_or_notice` が先頭だけに打ち切り状態の行で知らせる（FEND-22・D-46）。
            // 件数以外の `Err` は通知の行と `data-list-error` に倒す。どちらも `data-bind-list` は保つ。
            let list = keyed_view_or_notice(
                "ul",
                if is_selected {
                    selected_attrs.clone()
                } else {
                    list_attrs(kind, is_selected)
                },
                &kind.list_part_field(),
                view_rows,
            );
            children.push(list);
        }
        children.push(phase_list(phase));
        // 試験が textContent で読むための欄。受講者には見せず読み上げからも外すため hidden を付ける（#2081）。
        // 外すと delivery_ports の試験と SHELL35-7〜9 の変異が検出する。
        children.push(bind_text(
            "span",
            vec![("data-testid", "part-artifact-consumed"), ("hidden", "")],
            F_ARTIFACT[F_ARTIFACT_CONSUMED].name,
            model.world_consumed().to_string(),
        ));
        el(
            "section",
            vec![("data-testid", "part-artifact-view")],
            children,
        )
    }
    fn bound_value(&self, field: &str, model: &HostModel) -> Option<BoundValue> {
        // 世界状態の導出が読み終えたログの長さ。ログ・復習の値（Projection の consumed）と一致する。
        (field == F_ARTIFACT[F_ARTIFACT_CONSUMED].name)
            .then(|| BoundValue::Text(model.world_consumed().to_string()))
    }
}

/// 選択のボタンの項目。出す種類は `view_tabs` が決める（`view_select::tab_kinds`）。文字・属性値は閉じた集合の固定値だけ（SAFE-11）。
fn select_buttons(
    views: &[DeclaredView],
    selected: ViewKind,
    tabs: ViewTabs,
) -> Vec<(String, Node)> {
    let declared = declared_kinds(views);
    tab_kinds(tabs, &declared)
        .iter()
        .map(|kind| {
            let flag = if *kind == selected { "true" } else { "false" };
            let button = el(
                "button",
                vec![
                    ("type", "button"),
                    (TESTID_ATTR, VIEW_SELECT_BUTTON_TESTID),
                    (ACTION_ATTR, ACTION_SELECT_VIEW),
                    (PAYLOAD_ATTR, kind.as_str()),
                    (SELECTED_ATTR, flag),
                ],
                vec![text(view_label(*kind))],
            );
            (
                format!("t{}", kind.as_str()),
                el("li", vec![], vec![button]),
            )
        })
        .collect()
}

/// 復習。Step 単位の項目で、達成・省略と変化の数・経路を出す。
struct ReviewPart;

impl DisplayPart<HostModel> for ReviewPart {
    fn kind(&self) -> PartKind {
        PartKind::Review
    }
    fn fields(&self) -> &'static [PartField] {
        F_REVIEW
    }
    fn view(&self, model: &HostModel) -> Node {
        // 復習の項目 1 件を 1 グループ（長さ 1）として畳む。キーは全体の位置のまま（残る項目の要素を保つ）。
        let all = model.projection().review();
        let lens = vec![1usize; all.len()];
        let mut items: Vec<(String, Node)> = Vec::new();
        for entry in plan_fold(&lens, LIST_ITEMS_TARGET) {
            match entry {
                FoldEntry::Older { groups, rows } => items.push((
                    "fold-older".to_owned(),
                    fold_node(FoldKind::Older, groups, rows, None, true),
                )),
                FoldEntry::Rows { group, .. } => {
                    if let Some(item) = all.get(group) {
                        items.push(review_row(group, item));
                    }
                }
                // 長さ 1 のグループだけなので要約・先頭の畳みは起きない。
                FoldEntry::Summary { .. } | FoldEntry::Head { .. } => {}
            }
        }
        let list = keyed_view_or_notice("ul", REVIEW_LIST_ATTRS.to_vec(), &F_REVIEW[0], items);
        el(
            "section",
            vec![("data-testid", "part-review")],
            vec![
                el(
                    "h2",
                    vec![("data-testid", REVIEW_HEADING_TESTID)],
                    vec![text(REVIEW_HEADING)],
                ),
                list,
                bind_text(
                    "span",
                    vec![("data-testid", "part-review-consumed"), ("hidden", "")],
                    F_REVIEW[1].name,
                    consumed_text(model),
                ),
            ],
        )
    }
    fn bound_value(&self, field: &str, model: &HostModel) -> Option<BoundValue> {
        consumed_bound(field, F_REVIEW[1].name, model)
    }
}

/// 復習の一覧の見出し（#2288）。教材・受講者の値は含めない固定の文言で、変えるときはこの定数だけを直す。
pub const REVIEW_HEADING: &str = "Step ごとに変わったもの";

/// 復習の一覧の見出しの `data-testid`。
pub const REVIEW_HEADING_TESTID: &str = "part-review-heading";

/// 復習の変化 1 件の `span` に付ける経路の属性。画面には題を出し、経路は属性にだけ残す（試験の照合用）。
pub const REVIEW_PATH_ATTR: &str = "data-change-path";

/// 復習の変化の題の区切り。
const REVIEW_SEPARATOR: &str = "、";

/// 復習の項目 1 件の行。キーは全体での位置（`v{i}`）。
///
/// 変化 1 件を `span` 1 つにし、経路でなく題を出す（#2288）。題は変化の後の要素から、消えた変化は前の要素から
/// `row_title::row_label` で引く（左の行と同じ規則）。
fn review_row(i: usize, item: &ReviewItem) -> (String, Node) {
    let count = item.changes.len().to_string();
    let mut paths: Vec<Node> = Vec::new();
    for (k, c) in item.changes.iter().enumerate() {
        if k > 0 {
            paths.push(text(REVIEW_SEPARATOR));
        }
        let label = row_label(&c.path, c.after.as_ref().or(c.before.as_ref()));
        paths.push(el(
            "span",
            vec![(REVIEW_PATH_ATTR, c.path.as_str())],
            vec![text(label)],
        ));
    }
    let node = el(
        "li",
        vec![
            ("data-step", item.step.0.as_str()),
            (
                "data-achieved",
                if item.achieved { "true" } else { "false" },
            ),
            ("data-skipped", if item.skipped { "true" } else { "false" }),
            ("data-change-count", count.as_str()),
        ],
        paths,
    );
    (format!("v{i}"), node)
}
