//! 復習画面（REVIEW-13。#1096）。受講者が触れた Step ごとに、入力・左の変化・確認結果の 3 つの枠を並べる。
//! 途中の開始で省略した Step は、題と「省略」の 1 行にする（REVIEW-12。#1108）。
//!
//! 周の始まりを書いた教材では、その上に学習目標ごと・周ごとのマークの表を置く（REVIEW-11。#1102）。
//! 見るだけで開いた記録は、知らせをつけて同じ形で描く（[`view_only_review_screen`]。#1111）。
//! 今の教材でたどり直せない記録は、教材から引く文字を出さず、記録にある入力と左の変化だけを文字で描く（#2406）。
//! 呼び出し元は `host::EngineHost` だけで、開いた時点の `review_content` の結果を受けて描く。点数・合否は出さない。
//! 開く操作は、上部（[`ACTION_TOGGLE_REVIEW`]。`shell_frame::top_place_list`）と章の終わり（[`ACTION_REVIEW_CHAPTER`]。
//! `next_chapter::next_chapter_list`）に置く。開く画面は同じで、教材の画面は `static/app.css` が隠す。
//! 教材・受講者の文字列は未信頼の値なので、文字ノードにだけ入れる（SAFE-11）。

use std::collections::BTreeSet;

use fandhe_frontend_core::{el, text, Node};
use fandhe_workshop_contract::ir::Ir;
use fandhe_workshop_contract::left_pane::read_left_pane;
use fandhe_workshop_contract::lo_check::{CheckMethod, LoCheckRecord};
use fandhe_workshop_contract::storage::{encode_segment, DeliveryScope};
use fandhe_workshop_contract::view_root::is_under;
use fandhe_workshop_core::addr::StepUid;
use fandhe_workshop_core::event::Event;
use fandhe_workshop_core::history_replay::ReplayError;
use fandhe_workshop_core::input::Input;
use fandhe_workshop_core::instance::status_of;
use fandhe_workshop_core::lo_first_answer::{classify, FirstAnswerOutcome};
use fandhe_workshop_core::projection::ReviewChange;
use fandhe_workshop_core::review_content::{ReviewInput, ReviewStep};
use fandhe_workshop_core::review_rounds::{review_rounds, ReviewRound, ReviewRow};
use fandhe_workshop_core::world::{Element, World};
use fandhe_workshop_core::{step_status::StepStatus, Session, SessionState};

use crate::a11y::ChangeMark;
use crate::artifact_view::{declared_kinds, ViewKind};
use crate::engine_parts::view_items;
use crate::list_policy::keyed_view_or_notice;
use crate::log_lines::{ui_labels, UI_PREFIX};
use crate::parts::{FieldKind, PartField};
use crate::product_rows::{read_cell, ProductCtx, ProductItems};
use crate::terminal_area::decision_word;
use crate::top_position::top_position;
use crate::view_select::{default_view, step_views, view_root};

/// 復習画面の開閉の action の名前。payload は空だけを受ける。
pub const ACTION_TOGGLE_REVIEW: &str = "toggle-review";

/// 章の終わりから復習画面を開く action の名前。payload は空だけを受ける。
pub const ACTION_REVIEW_CHAPTER: &str = "review-chapter";

/// 章の終わりのボタンの `data-testid`（0 か 1 個）。
pub const REVIEW_CHAPTER_TESTID: &str = "review-chapter";

/// 章の終わりのボタンの文言。
pub const REVIEW_CHAPTER_LABEL: &str = "この章を振り返る";

/// 復習画面の keyed list の field。閉じている間は項目 0 件で描く。
pub const REVIEW_SCREEN_FIELD: PartField = PartField {
    name: "review_screen",
    kind: FieldKind::KeyedList,
};

/// 復習画面の `data-testid`。
pub const SCREEN_TESTID: &str = "review-screen";

/// Step 1 つの `data-testid`。
pub const STEP_TESTID: &str = "review-step";

/// 途中の開始で省略した Step 1 つの `data-testid`。
pub const OMITTED_TESTID: &str = "review-omitted";

/// 見るだけで開いた記録の復習画面に出し続ける知らせ（#1111）。
pub const VIEW_ONLY_NOTICE: &str = "前の版の教材で作った記録です。見るだけで、続きはできません。";

/// 見るだけの記録の知らせに添える、旧版で続きを開くリンクの `data-testid`（REVIEW-8）。
pub const OLD_VERSION_TESTID: &str = "review-old-version";

/// 旧版で続きを開くリンクの文言。
pub const OLD_VERSION_LABEL: &str = "記録を作った版の教材で続きを開く";

/// 旧版の有無の案内の `data-testid`。リンクがあってもなくても 1 つ出す（#1115）。
pub const OLD_VERSION_NOTE_TESTID: &str = "review-version-note";

/// リンクに添える案内。旧版が残っているかはエンジンが確かめない（SAFE-33）ので、無いときの結果を先に伝える。
pub const OLD_VERSION_MISSING_NOTE: &str =
    "その版が残っていないときは開けず、この記録は見るだけになります。";

/// リンクを出さないときの案内。旧版が残るのは教材の主版を上げたときだけ（D-52）で、それ以外の理由・根の配信では続けられない。
pub const NO_OLD_VERSION_NOTE: &str = "この記録の続きを開ける版はありません。";

/// 今の教材でたどり直せない記録の復習画面で、Step の並びの前に出す断り（#2406）。
pub const RECORDED_NOTE: &str =
    "今の教材と中身が違うため、題と確認結果は出さず、記録にある入力と左の変化だけを出します。";

/// 今の教材でたどり直せない記録で、選んだ答え・対象の名前の代わりに出す文字。
const NO_NAME: &str = "名前は記録にありません";

/// 見るだけで開いた記録を、どう描くか（#2406）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Past {
    /// 今の教材でたどり直した結果が記録の写しと一致した。受講中と同じ形で描く。
    Replayed,
    /// たどり直せなかった。記録の写しのログだけから描く。
    Recorded,
}

/// 復習画面の CSS クラス。`static/app.css` の同名のクラスと一致させる。
pub const SCREEN_CLASS: &str = "sh-review";

/// 開いたときに見せ始める Step の CSS クラス（`scroll-initial-target`）。`static/app.css` の同名のクラスと一致させる。
pub const START_CLASS: &str = "sh-review-start";

/// 周ごとの表の `data-testid`。
pub const ROUNDS_TESTID: &str = "review-rounds";

/// 周の数の属性。`static/app.css` が列の数として読む。
pub const ROUNDS_ATTR: &str = "data-rounds";

/// 描く元（教材と、記録を適用し直した状態）。見るだけの記録では `Session` を作らない。
struct Source<'a> {
    ir: &'a Ir,
    state: &'a SessionState,
}

type Mark = (&'static str, &'static str);

/// 確認結果のマーク（CSS クラス・読み）。凡例もこの順に出す。絵は `static/app.css` の同名のクラスが描く。
const MARKS: [Mark; 4] = [
    ("sh-mark-flower", "1 回で正解"),
    ("sh-mark-circle", "選び直して正解"),
    ("sh-mark-triangle", "まだ"),
    ("sh-mark-dots", "未回答"),
];

/// 確認の結果のマーク。
fn mark_of(outcome: FirstAnswerOutcome) -> Mark {
    MARKS[match outcome {
        FirstAnswerOutcome::SelfReliant => 0,
        FirstAnswerOutcome::Reselected { .. } => 1,
        FirstAnswerOutcome::NotCorrect => 2,
        FirstAnswerOutcome::Unanswered => 3,
    }]
}

/// 確認結果 1 件。承認だけの Step は正誤を問わないので「確認なし」にする。
fn check_node(check: Option<&LoCheckRecord>) -> Node {
    let Some(c) = check.filter(|c| c.method != CheckMethod::Approve) else {
        return text("確認なし");
    };
    classify(c).map_or_else(|_| text("表示できません"), |o| mark_node(mark_of(o)))
}

fn mark_node((class, word): Mark) -> Node {
    el(
        "span",
        vec![("class", "sh-review-mark")],
        vec![el("span", vec![("class", class)], vec![]), text(word)],
    )
}

/// 送った入力 1 件。選んだ答え・行の種類は読み上げにだけ出す。取り消し（Esc）は出さない。
/// `ids` が偽なら、表示名の無い選択肢・対象の ID を出さず [`NO_NAME`] にする（ID は今の教材と同じとは限らない）。
fn input_node(i: &ReviewInput, ui_label: Option<&str>, ids: bool) -> Option<Node> {
    let named = |id: &str| {
        i.label
            .clone()
            .unwrap_or_else(|| if ids { id } else { NO_NAME }.to_owned())
    };
    let (kind, words) = match &i.input {
        Input::Command(s) | Input::Text(s) => return Some(text(s.as_str())),
        Input::Choice(id) => ("選んだ答え: ", named(id)),
        Input::Ui { path, .. } => (UI_PREFIX, ui_label.unwrap_or(path).to_owned()),
        Input::Approval { decision, target } => {
            let word = decision_word(*decision);
            return Some(text(match target {
                Some(t) => format!("{word}（{}）", named(t)),
                None => word.to_owned(),
            }));
        }
        _ => return None,
    };
    let kind = el("span", vec![("class", "sh-review-name")], vec![text(kind)]);
    Some(el("span", vec![], vec![kind, text(words)]))
}

/// 変化 1 件の文字。状態・補足のうち変わった方を「前 → 後」で出す。
fn change_text(c: &ReviewChange) -> String {
    let before = read_cell(&c.path, c.before.as_ref());
    let after = read_cell(&c.path, c.after.as_ref());
    let label = if c.after.is_some() {
        &after.label
    } else {
        &before.label
    };
    let word = |s: &str| if s.is_empty() { "なし" } else { s }.to_owned();
    let diff = [
        (&before.state, &after.state),
        (&before.detail, &after.detail),
    ]
    .into_iter()
    .find(|(b, a)| b != a)
    .map(|(b, a)| format!("{} → {}", word(b), word(a)));
    let what = diff.unwrap_or_else(|| {
        match (&c.before, &c.after) {
            (None, _) => "追加",
            (_, None) => "削除",
            _ => "内容を変更",
        }
        .to_owned()
    });
    format!("{label}: {what}")
}

/// 左の変化の一覧に出す行（経路・要素・印）。
type ShownRow<'a> = (&'a str, &'a Element, Option<ChangeMark>);

/// 文書の本文を引く教材と、ビューの宣言 ID。
type BodySource<'a> = Option<(&'a Ir, &'a str)>;

/// 受講中の左のビューと同じ部品で行を描く。宛先の宣言 ID を渡さないので、指せる行にはならない。
fn view_rows(kind: ViewKind, body: BodySource<'_>, shown: &[ShownRow<'_>]) -> ProductItems {
    let world: World = shown
        .iter()
        .map(|&(path, e, _)| (path.to_owned(), e.clone()))
        .collect();
    let world_rows: Vec<_> = shown.iter().map(|r| (r.0.to_owned(), r.2)).collect();
    view_items(&ProductCtx {
        world: &world,
        world_rows: &world_rows,
        selected: kind,
        declared_id: None,
        body,
        pinned_paths: &BTreeSet::new(),
    })
}

/// ビュー `kind` で前と後の違いが見える変化か。アプリのデモは操作の部品を描くため対象にしない。
fn is_drawable(kind: ViewKind, body: BodySource<'_>, c: &ReviewChange) -> bool {
    let row = |e| view_rows(kind, body, &[(&c.path, e, None)]).rows;
    kind != ViewKind::AppDemo
        && !c.path.is_empty()
        && match (&c.before, &c.after) {
            (Some(b), Some(a)) => row(b) != row(a),
            (None, None) => false,
            _ => true,
        }
}

fn title_of<'a>(s: &'a Source<'_>, uid: &'a str) -> &'a str {
    let node = s.ir.nodes.iter().find(|n| n.uid == uid);
    node.map_or(uid, |n| n.step.title.as_str())
}

/// 復習に並べる 1 件。途中の開始で省略し、その後も触れていない Step は、中身が `None`。
type Item<'a> = (&'a str, Option<&'a ReviewStep>);

/// 途中の開始で省略した Step か。
fn is_omitted(s: &Source<'_>, uid: &StepUid) -> bool {
    status_of(s.ir, &s.state.run, uid) == StepStatus::Skipped
}

/// `steps` に、省略した Step を本来の順（教材の順で次に来る Step の前）で足した並び（REVIEW-12）。
fn with_omitted<'a>(s: &'a Source<'_>, steps: &'a [ReviewStep]) -> Vec<Item<'a>> {
    let touched: BTreeSet<_> = steps.iter().map(|x| &x.step).collect();
    let nodes = &s.ir.nodes;
    let mut omitted = nodes
        .iter()
        .enumerate()
        .filter(|(_, n)| {
            let uid = StepUid(n.uid.clone());
            is_omitted(s, &uid) && !touched.contains(&uid)
        })
        .map(|(i, n)| (i, n.uid.as_str()))
        .peekable();
    let mut out = Vec::new();
    for x in steps {
        let at = nodes.iter().position(|n| n.uid == x.step.0);
        while let Some((_, uid)) = omitted.next_if(|&(i, _)| Some(i) < at) {
            out.push((uid, None));
        }
        out.push((x.step.0.as_str(), Some(x)));
    }
    out.extend(omitted.map(|(_, uid)| (uid, None)));
    out
}

/// 省略した Step の 1 行。確認結果のマークは付けない。
fn omitted_node(s: &Source<'_>, uid: &str, start: bool) -> Node {
    let word = el("small", vec![], vec![text("省略")]);
    el(
        "section",
        vec![
            ("data-testid", OMITTED_TESTID),
            ("class", if start { START_CLASS } else { "" }),
        ],
        vec![el("h3", vec![], vec![text(title_of(s, uid)), word])],
    )
}

/// 左の変化の枠の中身。変わった行だけを「前」「後」の順に並べ（前が無ければ見出しは付けない）、ビューで描けない変化は文字で続ける。
fn change_nodes(s: &Source<'_>, step: &ReviewStep) -> Vec<Node> {
    let pane = read_left_pane(s.ir.pack.left_pane.as_ref()).unwrap_or_default();
    let views = step_views(s.ir, &step.step);
    let declared = declared_kinds(&views);
    let kind = default_view(pane.view_tabs, &declared, s.ir);
    // `kind` は宣言の先頭の種類なので、本文も先頭の宣言から引く。宣言が無ければ、受講中と同じく本文は出ない。
    let body = declared.first().map(|&(_, id)| (s.ir, id));
    // 受講中の左と同じく、`root` の外の変化は行にも文字にも出さない（PACK-55）。
    let root = view_root(s.ir, &declared, kind);
    let (mut drawn, worded): (Vec<_>, Vec<_>) = step
        .changes
        .iter()
        .filter(|c| is_under(&c.path, root))
        .partition(|c| pane.world_list.is_shown() && is_drawable(kind, body, c));
    // 左のビューと同じ並び（経路の辞書順）にする。
    drawn.sort_by(|a, b| a.path.cmp(&b.path));
    let before: Vec<ShownRow<'_>> = drawn
        .iter()
        .filter_map(|c| Some((c.path.as_str(), c.before.as_ref()?, None)))
        .collect();
    let after: Vec<ShownRow<'_>> = drawn
        .iter()
        .filter_map(|c| {
            let mark = match (&c.before, &c.after) {
                (None, _) => ChangeMark::Add,
                (_, None) => ChangeMark::Remove,
                _ => ChangeMark::Change,
            };
            let shown = c.after.as_ref().or(c.before.as_ref())?;
            Some((c.path.as_str(), shown, Some(mark)))
        })
        .collect();
    let named = !before.is_empty();
    [("前", before), ("後", after)]
        .into_iter()
        .filter(|(_, shown)| !shown.is_empty())
        .map(|(name, shown)| {
            let items = view_rows(kind, body, &shown);
            let rows = items.rows.into_iter().map(|(_, _, node, _)| node).collect();
            let name = named.then(|| el("small", vec![], vec![text(name)]));
            let list = el("ul", items.list_attrs, rows);
            el("div", vec![], name.into_iter().chain([list]).collect())
        })
        .chain(worded.into_iter().map(|c| text(change_text(c))))
        .collect()
}

/// 枠 1 つ。`lines` が空なら `empty` の文字を出す。
fn frame(name: &str, mut lines: Vec<Node>, empty: &str) -> Node {
    if lines.is_empty() {
        lines.push(text(empty));
    }
    let mut children = vec![el("dt", vec![], vec![text(name)])];
    children.extend(lines.into_iter().map(|n| el("dd", vec![], vec![n])));
    el("div", vec![], children)
}

/// Step の入力の枠の中身。画面操作の題は、記録（`state` のログ）の要素から引く。
fn input_nodes(state: &SessionState, step: &ReviewStep, ids: bool) -> Vec<Node> {
    let wanted: BTreeSet<u32> = step.inputs.iter().map(|i| i.event).collect();
    let labels = ui_labels(&state.log, &wanted);
    step.inputs
        .iter()
        .filter_map(|i| input_node(i, labels.get(&i.event).copied(), ids))
        .collect()
}

/// Step 1 つの題と 3 つの枠。
fn step_nodes(s: &Source<'_>, step: &ReviewStep) -> Vec<Node> {
    let inputs = input_nodes(s.state, step, true);
    let mut check = vec![check_node(step.check.as_ref())];
    if let Some(c) = step.check.as_ref().filter(|c| c.max_hint > 0) {
        let hint = format!("（ヒント {} 段）", c.max_hint);
        check.push(el("small", vec![], vec![text(hint)]));
    }
    let uid = step.step.0.as_str();
    let mut heading = vec![text(title_of(s, uid))];
    if let Some((_, p)) = top_position(s.ir, uid) {
        let position = format!("Step {} / {}", p.m(), p.k());
        heading.push(el("small", vec![], vec![text(position)]));
    }
    vec![
        el("h3", vec![], heading),
        el(
            "dl",
            vec![],
            vec![
                frame("入力", inputs, "入力なし"),
                frame("左の変化", change_nodes(s, step), "変化なし"),
                frame("確認結果", vec![el("span", vec![], check)], ""),
            ],
        ),
    ]
}

fn step_node(s: &Source<'_>, step: &ReviewStep, start: bool) -> Node {
    el(
        "section",
        vec![
            ("data-testid", STEP_TESTID),
            ("class", if start { START_CLASS } else { "" }),
        ],
        step_nodes(s, step),
    )
}

/// 表のマーク 1 つ。数える確認が無い周は「記録なし」の文字にする。受講者が触れた Step があれば、押すとその中身が行の下に開く。
fn round_node(s: &Source<'_>, steps: &[ReviewStep], name: &str, round: &ReviewRound) -> Node {
    let Some(outcome) = round.outcome else {
        let word = el("small", vec![], vec![text("記録なし")]);
        return el("span", vec![], vec![word]);
    };
    let (class, word) = mark_of(outcome);
    let name = format!("{name}、{word}");
    let mark = vec![
        el("span", vec![("class", "sh-review-name")], vec![text(name)]),
        el("span", vec![("class", class)], vec![]),
    ];
    if round.steps.is_empty() {
        return el("span", vec![], mark);
    }
    let body = steps
        .iter()
        .filter(|x| round.steps.contains(&x.step))
        .flat_map(|x| step_nodes(s, x))
        .collect();
    el(
        "details",
        vec![("name", ROUNDS_TESTID)],
        vec![el("summary", vec![], mark), el("div", vec![], body)],
    )
}

/// 学習目標を行、周を列にした表（REVIEW-11）。
fn rounds_table(s: &Source<'_>, steps: &[ReviewStep], rows: &[ReviewRow]) -> Node {
    let rounds = rows.first().map_or(0, |r| r.rounds.len());
    let mut head = vec![el("td", vec![], vec![])];
    head.extend((1..=rounds).map(|n| {
        let unit = el("span", vec![], vec![text(" 周目")]);
        el(
            "th",
            vec![("scope", "col")],
            vec![text(n.to_string()), unit],
        )
    }));
    let body = rows.iter().map(|row| {
        let title = text(row.title.as_str());
        let mut cells = vec![el("th", vec![("scope", "row")], vec![title])];
        cells.extend(row.rounds.iter().zip(1..).map(|(round, n)| {
            let name = format!("{}、{n} 周目", row.title);
            let cell = round.as_ref().map_or_else(
                || el("span", vec![], vec![]),
                |round| round_node(s, steps, &name, round),
            );
            el("td", vec![], vec![cell])
        }));
        el("tr", vec![], cells)
    });
    el(
        "table",
        vec![
            ("data-testid", ROUNDS_TESTID),
            (ROUNDS_ATTR, &rounds.to_string()),
        ],
        vec![
            el("thead", vec![], vec![el("tr", vec![], head)]),
            el("tbody", vec![], body.collect()),
        ],
    )
}

/// 記録の始まりの Step。ログの先頭の開始で決まる。
fn began_at<'a>(s: &Source<'a>) -> Option<&'a str> {
    let Some(Event::Begun { start, .. }) = s.state.log.first() else {
        return None;
    };
    let start = s.ir.starts.iter().find(|x| &x.id == start)?;
    Some(&start.node)
}

/// 記録の始まりより前に章があるか。
fn lacks_earlier_chapters(ir: &Ir, began: &str) -> bool {
    let first = ir.nodes.iter().find(|n| n.scope == "main");
    top_position(ir, began).is_some_and(|(c, _)| first.is_some_and(|n| n.unit != c))
}

/// 教材の中の順。章の Step から `uid` まで、呼び出しの Step をたどった位置の列で、展開した Step も比べられる。
fn order_of<'a>(ir: &'a Ir, mut uid: &'a str) -> Option<Vec<usize>> {
    let mut order = Vec::new();
    // たどる回数の上限。循環する IR でも止まる。
    for _ in 0..=ir.instances.len() {
        let (i, node) = ir.nodes.iter().enumerate().find(|(_, n)| n.uid == uid)?;
        order.insert(0, i);
        if node.scope == "main" {
            return Some(order);
        }
        let instance = ir.instances.iter().find(|x| x.id == node.scope)?;
        uid = instance.caller.as_deref()?;
    }
    None
}

/// 今の章の最初の項目の位置。
fn chapter_start(s: &Source<'_>, items: &[Item<'_>]) -> Option<usize> {
    let chapter = |uid: &str| top_position(s.ir, uid).map(|(c, _)| c);
    let now = chapter(&s.state.run.current.as_ref()?.0)?;
    items
        .iter()
        .position(|(uid, _)| chapter(uid).as_ref() == Some(&now))
}

/// 復習画面。`content` が `None`（閉じている）なら項目 0 件の入れ物だけを描く。
/// `from_chapter_end` なら、今の章の最初の Step が見える位置から始める。
pub fn review_screen(
    session: Option<&Session>,
    content: Option<&Result<Vec<ReviewStep>, ReplayError>>,
    from_chapter_end: bool,
) -> Node {
    let mut items = Vec::new();
    if let (Some(s), Some(content)) = (session, content) {
        let s = &Source {
            ir: s.ir(),
            state: s.state(),
        };
        items.push(body_item(match content {
            Ok(steps) if steps.is_empty() => {
                message("まだ振り返る Step がありません。教材に戻って進めてください。")
            }
            Ok(steps) => step_list(s, steps, from_chapter_end),
            Err(_) => message("復習を表示できませんでした。"),
        }));
    }
    screen(items)
}

/// 旧版の URL の形（D-152）。`/<配信の根>/v<主版>/` で、根は配信の区間（D-56）と同じ先頭 1 区間。
///
/// - 戻り値: 記録の主版が開いた教材の主版より小さく、根に区間があるときだけ `Some`。主版を上げたときだけ
///   旧版が残る（D-52）ので、主版が同じ・新しい記録と、根へ置いた配信（鍵が旧版の写しと分かれる）には出さない
/// - `start`: 記録の開始点。常に `?start=` で渡す（[`encode_segment`] で符号化）。履歴の鍵は開始点ごとに分かれ
///   （SAVE-14・DLV-9）、旧版の先頭の開始点は今の IR から分からないので、先頭と同じでも省かない
/// - 根の区間に `/`・`\\`・`?`・`#`・制御文字があれば `None`。同じ配信元の中の `/<根>/v<主版>/` 以外のパスにしない
///
/// 版が残っているかは確かめない（ほかの版を探す要求を出さない。SAFE-33・D-68）。
pub fn old_version_href(
    scope: &DeliveryScope,
    record_major: u32,
    opening_major: u32,
    start: &str,
) -> Option<String> {
    let root = scope.segment().filter(|r| {
        !r.chars()
            .any(|c| matches!(c, '/' | '\\' | '?' | '#') || c.is_control())
    })?;
    (record_major < opening_major)
        .then(|| format!("/{root}/v{record_major}/?start={}", encode_segment(start)))
}

/// 見るだけで開いた記録の復習画面（#1111）。知らせはスクロールの外に置き、閉じる操作を持たない。
/// `past` は、描き方と、記録を今の教材でたどり直した状態（たどり直せなければ記録の写し）と中身。記録を読めなければ `None`。
/// `old` は旧版の URL（[`old_version_href`]）で、あれば知らせの後ろに続きを開くリンクを置く（REVIEW-8）。
/// リンクの有無にかかわらず、旧版が無いときの案内を 1 つ添える（#1115）。
pub fn view_only_review_screen(
    ir: &Ir,
    past: Option<(Past, &SessionState, &[ReviewStep])>,
    old: Option<&str>,
) -> Node {
    let mut words = vec![text(VIEW_ONLY_NOTICE)];
    if let Some(href) = old {
        words.push(text(" "));
        words.push(el(
            "a",
            vec![("href", href), ("data-testid", OLD_VERSION_TESTID)],
            vec![text(OLD_VERSION_LABEL)],
        ));
    }
    let note = if old.is_some() {
        OLD_VERSION_MISSING_NOTE
    } else {
        NO_OLD_VERSION_NOTE
    };
    words.push(text(" "));
    words.push(el(
        "span",
        vec![("data-testid", OLD_VERSION_NOTE_TESTID)],
        vec![text(note)],
    ));
    let notice = el("p", vec![("data-mode", "view_only")], words);
    let body = match past {
        Some((_, _, [])) => message("振り返る Step がありません。"),
        Some((Past::Replayed, state, steps)) => step_list(&Source { ir, state }, steps, false),
        Some((Past::Recorded, state, steps)) => recorded_list(state, steps),
        None => message("今の教材では、この記録の中身を表示できません。"),
    };
    screen(vec![("notice".to_owned(), notice), body_item(body)])
}

/// たどり直せない記録の Step の並び。題・選択肢の名前・確認の結果は今の教材から引くと違う中身になりうるので出さず、
/// 記録の写しにある入力と左の変化だけを、触れた順の番号つきで出す。左の変化はビューの宣言を引かず文字にする。
fn recorded_list(state: &SessionState, steps: &[ReviewStep]) -> Vec<Node> {
    let mut body = message(RECORDED_NOTE);
    body.extend(steps.iter().zip(1..).map(|(step, n): (_, u32)| {
        let changes = step.changes.iter().map(|c| text(change_text(c))).collect();
        let heading = text(format!("記録の {n} 番目の Step"));
        el(
            "section",
            vec![("data-testid", STEP_TESTID)],
            vec![
                el("h3", vec![], vec![heading]),
                el(
                    "dl",
                    vec![],
                    vec![
                        frame("入力", input_nodes(state, step, false), "入力なし"),
                        frame("左の変化", changes, "変化なし"),
                    ],
                ),
            ],
        )
    }));
    body
}

fn message(words: &str) -> Vec<Node> {
    vec![el("p", vec![], vec![text(words)])]
}

/// 周ごとの表・凡例と、Step の枠の並び。
fn step_list(s: &Source<'_>, steps: &[ReviewStep], from_chapter_end: bool) -> Vec<Node> {
    let mut body = Vec::new();
    let began = began_at(s);
    if began.is_some_and(|b| lacks_earlier_chapters(s.ir, b)) {
        body.push(el("p", vec![], vec![text("これより前の記録はありません")]));
    }
    let legend = el(
        "p",
        vec![("class", "sh-review-legend")],
        MARKS.into_iter().map(mark_node).collect(),
    );
    let began = began.and_then(|b| order_of(s.ir, b));
    let before_began = |uid: &str| {
        let order = order_of(s.ir, uid);
        order.zip(began.as_ref()).is_some_and(|(o, b)| o < *b)
    };
    let rows = review_rounds(s.ir, steps, |uid| {
        is_omitted(s, uid) || before_began(&uid.0)
    });
    body.push(if rows.is_empty() {
        legend
    } else {
        let table = rounds_table(s, steps, &rows);
        el(
            "div",
            vec![("class", "sh-review-rounds")],
            vec![table, legend],
        )
    });
    let items = with_omitted(s, steps);
    let start = from_chapter_end.then(|| chapter_start(s, &items)).flatten();
    body.extend(items.iter().enumerate().map(|(i, &(uid, step))| {
        let start = start == Some(i);
        step.map_or_else(
            || omitted_node(s, uid, start),
            |step| step_node(s, step, start),
        )
    }));
    body
}

/// 復習の中身の項目。この項目がスクロールの入れ物になる。キーボードでも送れるように Tab で入れる。
fn body_item(content: Vec<Node>) -> (String, Node) {
    let mut body = vec![el("h2", vec![], vec![text("復習")])];
    body.extend(content);
    let body = el("div", vec![("tabindex", "0")], body);
    ("body".to_owned(), body)
}

fn screen(items: Vec<(String, Node)>) -> Node {
    keyed_view_or_notice(
        "div",
        vec![("data-testid", SCREEN_TESTID), ("class", SCREEN_CLASS)],
        &REVIEW_SCREEN_FIELD,
        items,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_version_href_needs_an_older_major_and_a_root_segment() {
        let site = DeliveryScope::from_pathname("/site/v3/index.html");
        assert_eq!(
            old_version_href(&site, 1, 2, "s-1").as_deref(),
            Some("/site/v1/?start=s-1")
        );
        assert_eq!(old_version_href(&site, 2, 2, "s-1"), None);
        assert_eq!(old_version_href(&site, 3, 2, "s-1"), None);
        assert_eq!(old_version_href(&DeliveryScope::root(), 1, 2, "s-1"), None);
    }

    #[test]
    fn old_version_href_carries_the_start_encoded() {
        let site = DeliveryScope::from_pathname("/site/");
        assert_eq!(
            old_version_href(&site, 1, 2, "a&b=c d#").as_deref(),
            Some("/site/v1/?start=a%26b%3Dc%20d%23")
        );
    }

    #[test]
    fn old_version_href_refuses_a_root_that_leaves_the_path() {
        for root in ["a\\b", "a?b", "a#b", "a\u{7f}b", "a\nb"] {
            let scope = DeliveryScope::from_pathname(&format!("/{root}/"));
            assert_eq!(scope.segment(), Some(root));
            assert_eq!(old_version_href(&scope, 1, 2, "s-1"), None, "{root:?}");
        }
    }
}
