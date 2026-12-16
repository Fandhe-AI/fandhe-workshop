//! Step の題・「いまやること」（`do`）・本文を画面に出す部品（TASK-525 1/2。SHELL-7）。
//!
//! 呼び出し元は `host::EngineHost` の `view`（描画）と `update`（前後の比較で dirty を積む）だけである。
//! 現在の節点の題・`do`・本文の木を IR と実行の状態から導き、registry の外の keyed list として描く。
//!
//! - 案内レベルは `RunState.guidance_level` を使い、`core::body_level::select_body`（本文）と
//!   `core::text_fill::step_do_at`（`do`）が同じ「C → B → A」の倒れを持つ。ここでは規則を二重に持たない。
//! - 本文は `doc_view::render_doc` だけを通す。リンク・画像の許可、深さの上限、木の版の検査はそちらが持つ（SAFE-9・SAFE-10）。
//! - 題・`do` は教材由来の信頼できない値で、文字ノードにだけ入れる（`RawHtml` は使わない）。属性値は固定の値と
//!   閉じた集合の水準の文字だけで、項目のキーも uid と水準から作る。
//! - `shell-` で始まる識別子は shell 契約の閉じた一覧が持つため使わない（契約は Step の題・本文・`do` を管轄外とする）。
//!   `role`・`aria-*` も付けない（a11y 契約の閉じた一覧を増やさない）。
//! - 節点が無い・現在の Step が無いときは何も出さない（fail-closed）。
//! - 題は見出し（`h1`）にする。本文は「解説」に畳まれ、畳んだ間は本文の見出しが読み上げから外れるため。教材の本文は
//!   `# 題` で始まることが多く、同じ題が 2 回続かないよう、題と同じ先頭の見出しは描かない（#2292）。
//! - 本文は `details`（「解説」）に畳む。`do` が無い Step では、本文だけが手がかりなので最初から開く。ホストは開閉の状態を
//!   持たない。受講者が開いたら次の Step でも開いて出すのは `static/app.js` が受け持つ（#2659）。
//! - 達成の後に止まる Step では、「いまやること」の場所に完了の表示と「次へ」を出す（`step_done`）。止まらない Step
//!   （読むだけの Step）を達成して次に入った直後だけは、題の前に「Step M を達成しました」を出す（#2291）。
//! - 確認が `answer` の Step の確認待ち（選択肢のボタンが出ている間。`offers::answer_offers`）は、入力段の `do` を出し続けると
//!   ボタンとずれるため、「いまやること」を確かめの問い `confirm.question` に替え、「解説」を開く（#2513・D-150）。
//!   問いを省いた教材では固定の文（[`ANSWER_DO_BODY`]・[`ANSWER_DO`]）を出す。
//! - 本文のコードブロックに言語名 [`EXAMPLE_LANG`] を付けたものは「例」で、横に「入力欄に入れる」ボタンを置く（TERM-37。
//!   D-127）。payload は例の番号だけで、入れる文字は押下の時点の本文から引く（[`example_text`]）。下書きがある間は
//!   `disabled` にせず（押した直後にフォーカスを失わないため）、親の [`INSERT_STATE_ATTR`] と CSS で押せない見た目と理由を出す。
//! - 「例」でないコードブロックの下には「コピー」ボタン（[`COPY_TESTID`]）を置く（#2661）。押下は `static/app.js` が委譲で受け、
//!   ボタンの前の `pre` の文字をクリップボードへ書く。ここは action を持たず、状態も変えない。

use fandhe_frontend_core::{el, text, Node};
use fandhe_workshop_contract::doc::Doc;
use fandhe_workshop_contract::guidance::GuidanceLevel;
use fandhe_workshop_core::addr::StepUid;
use fandhe_workshop_core::body_level::select_body;
use fandhe_workshop_core::text_fill::step_do_at;
use fandhe_workshop_core::Session;

use crate::artifact_view::{ACTION_ATTR, PAYLOAD_ATTR};
use crate::list_policy::keyed_view_or_notice;
use crate::parts::{FieldKind, PartField};
use crate::step_done::{done_node, shows_done};
use crate::top_position::top_position;

/// 題・`do`・本文の keyed list の field。Step か水準が変わると `host::EngineHost` がこの名前を dirty に積む。
pub const STEP_BODY_FIELD: PartField = PartField {
    name: "step_body",
    kind: FieldKind::KeyedList,
};

/// 親の区画の `data-testid`。
pub const STEP_TEXT_TESTID: &str = "step-text";
/// 題の `data-testid`。
pub const STEP_TITLE_TESTID: &str = "step-title";
/// `do` の `data-testid`。
pub const STEP_DO_TESTID: &str = "step-do";
/// 本文の `data-testid`。
pub const STEP_BODY_TESTID: &str = "step-body";
/// 達成の知らせの `data-testid`。
pub const STEP_ACHIEVED_TESTID: &str = "step-achieved";
/// 本文の版の水準の写しの属性名。値は `A`・`B`・`C` のどれかだけ。
pub const BODY_LEVEL_ATTR: &str = "data-body-level";
/// 「例」のコードブロックの言語名（教材の書き方は `docs/pack-authoring.md`）。
pub const EXAMPLE_LANG: &str = "input-example";
/// 「入力欄に入れる」の action 名。payload は例の番号（0 始まりの正規形の 10 進）だけ。
pub const ACTION_INSERT_EXAMPLE: &str = "insert-example";
/// 「入力欄に入れる」の文言。
pub const INSERT_LABEL: &str = "入力欄に入れる";
/// 下書きがある間に出す、押せない理由の文。
pub const INSERT_REASON: &str = "入力欄に書きかけの文字があるため、入れられません";
/// 「入力欄に入れる」の `data-testid`。
pub const INSERT_TESTID: &str = "insert-example";
/// 押せない理由の `data-testid`。
pub const INSERT_REASON_TESTID: &str = "insert-example-reason";
/// 例とボタンの入れ物の CSS クラス。
pub const EXAMPLE_CLASS: &str = "sh-example";
/// ボタンが使えるかの写しの属性名。値は `ready`・`blocked` のどちらかだけで、例の無い本文では付けない。
pub const INSERT_STATE_ATTR: &str = "data-insert-state";
/// 「コピー」ボタンの `data-testid`。`static/app.js` がこの値で押下を受ける。
pub const COPY_TESTID: &str = "code-copy";
/// 「コピー」ボタンの文言。
pub const COPY_LABEL: &str = "コピー";
/// コードブロックと「コピー」ボタンの入れ物の CSS クラス。
pub const CODE_CLASS: &str = "sh-code";
/// `do` の前に付ける固定の見出し。
pub const DO_LABEL: &str = "いまやること";
/// `answer` の確認待ちで、本文（「解説」）がある Step の「いまやること」。
pub const ANSWER_DO_BODY: &str = "「解説」の問いを読み、選択肢から答えを 1 つ選びます";
/// `answer` の確認待ちで、本文の無い Step の「いまやること」。
pub const ANSWER_DO: &str = "確かめの問いに、選択肢から答えを 1 つ選びます";

/// 親の区画の CSS クラス。`static/app.css` の同名のクラスと一致させる。
pub const STEP_CLASS: &str = "sh-step";
/// 題の CSS クラス。
pub const TITLE_CLASS: &str = "sh-step-title";
/// 本文を畳む `details` の `data-testid`。
pub const STEP_MORE_TESTID: &str = "step-more";
/// 「解説」を開いている間だけ出す続きの文字に付ける CSS クラス（「解説を閉じる」になる）。
pub const MORE_CLOSE_CLASS: &str = "sh-more-close";
/// 達成の知らせの CSS クラス。
pub const ACHIEVED_CLASS: &str = "sh-achieved";
/// `do` の見出しの CSS クラス。
pub const DO_LABEL_CLASS: &str = "sh-do-label";

/// 画面に出す Step の文字と本文の木。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepText<'a> {
    /// 節点の uid（項目のキーに使う）。
    pub uid: &'a str,
    /// 完了の表示の間か。`do` の代わりに「完了」と「次へ」を出す。
    pub done: bool,
    /// 要求した案内レベル。
    pub level: GuidanceLevel,
    /// 前の Step を達成して入った直後の知らせ（[`achieved_notice`]）。
    pub achieved: Option<String>,
    /// 題。
    pub title: &'a str,
    /// 水準に応じた `do`。
    pub do_text: Option<&'a str>,
    /// `answer` の確認待ちか。`do` の代わりに問い（無ければ固定の文）を出し、「解説」を開く。
    pub answering: bool,
    /// `answer` の確かめの問い。確認待ちの間だけ使う。
    pub question: Option<&'a str>,
    /// 水準に応じた本文の木と、実際に見つかった版の水準。
    pub body: Option<(GuidanceLevel, &'a Doc)>,
}

/// 画面の Step（完了の表示の間は達成した Step `done`、それ以外は現在の Step）の題・`do`・本文を導く。
/// 節点が無い・現在の Step が無いときは `None`。
pub fn step_text<'a>(s: &'a Session, done: Option<&'a StepUid>) -> Option<StepText<'a>> {
    let (ir, state) = (s.ir(), s.state());
    let uid = &done.or(state.run.current.as_ref())?.0;
    let node = ir.nodes.iter().find(|n| &n.uid == uid)?;
    let level = state.run.guidance_level;
    Some(StepText {
        uid: node.uid.as_str(),
        done: done.is_some(),
        level,
        achieved: achieved_notice(s).filter(|_| done.is_none()),
        title: node.step.title.as_str(),
        do_text: step_do_at(&node.step, level),
        answering: done.is_none() && !crate::offers::answer_offers(s).is_empty(),
        // 確認待ちなら `answer_offers` が `AnswerSpec::check` を通しており、問いは空白だけでない文字列か無い。
        question: node
            .step
            .confirm
            .as_ref()
            .and_then(|c| c.get("question"))
            .and_then(|q| q.as_str()),
        body: select_body(node, level).map(|b| (b.level, b.doc)),
    })
}

/// 前の Step を達成して今の Step に入った直後の知らせ。達成した Step が今の Step と同じ（最後の Step など。右の
/// 「達成」が示す）・完了の表示が伝えた（[`shows_done`]）・導けないときは `None`。同じ章で位置が違えば
/// 「Step M を達成しました」、モジュールの中など位置で見分けられないときは題で「「題」を達成しました」とする。
pub fn achieved_notice(s: &Session) -> Option<String> {
    let ir = s.ir();
    let done = crate::step_status::last_achieved(s)?;
    let current = s.state().run.current.as_ref()?;
    if done == current || shows_done(ir, done) {
        return None;
    }
    let here = top_position(ir, &current.0);
    match top_position(ir, &done.0) {
        Some((c, p))
            if here
                .as_ref()
                .is_some_and(|(hc, hp)| *hc == c && hp.m() != p.m()) =>
        {
            Some(format!("Step {} を達成しました", p.m()))
        }
        _ => {
            let node = ir.nodes.iter().find(|n| n.uid == done.0)?;
            Some(format!("「{}」を達成しました", node.step.title))
        }
    }
}

/// 表示を決める値（[`StepTextKey`]）。現在の節点が無ければ `None`。前後で比べて dirty を積むのに使う。
/// 完了の表示の出し入れは呼び出し側が見る。
/// 表示はこれらと IR だけで決まり、IR の差し替えは `install_recorded` が全体を dirty にする。
pub fn step_text_key(s: &Session) -> Option<StepTextKey> {
    let state = s.state();
    let uid = state.run.current.as_ref()?;
    Some(StepTextKey {
        uid: uid.0.clone(),
        level: state.run.guidance_level,
        achieved: achieved_notice(s),
        answering: !crate::offers::answer_offers(s).is_empty(),
    })
}

/// [`step_text_key`] の値。呼び出し側は等値の比較だけに使う。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepTextKey {
    /// 現在の節点の uid。
    pub uid: String,
    /// 案内レベル。
    pub level: GuidanceLevel,
    /// 達成の知らせ（[`achieved_notice`]）。
    pub achieved: Option<String>,
    /// `answer` の確認待ちか（回答の選択肢が出ているか）。
    pub answering: bool,
}

/// 描いたコードブロックが「例」なら、入力欄に入れる文字を返す。末尾の改行は落とす。空白だけのものは例にしない。
fn example_of(n: &Node) -> Option<String> {
    let Node::Element {
        tag: "pre",
        children,
        ..
    } = n
    else {
        return None;
    };
    let [Node::Element {
        attrs, children, ..
    }] = children.as_slice()
    else {
        return None;
    };
    let class = crate::doc_view::lang_class(EXAMPLE_LANG)?;
    if !attrs.iter().any(|(k, v)| k == "class" && *v == class) {
        return None;
    }
    let [Node::Text(t)] = children.as_slice() else {
        return None;
    };
    (!t.trim().is_empty()).then(|| t.trim_end_matches('\n').to_owned())
}

/// 本文の「例」の横にボタンを置き、入れる文字を番号の順に `found` へ積む。描画と押下の両方がここを通り、番号がずれない。
fn place_insert_buttons(nodes: &mut [Node], found: &mut Vec<String>) {
    for n in nodes {
        if let Some(t) = example_of(n) {
            let payload = found.len().to_string();
            found.push(t);
            let code = n.clone();
            *n = el(
                "div",
                vec![("class", EXAMPLE_CLASS)],
                vec![
                    code,
                    el(
                        "button",
                        vec![
                            ("type", "button"),
                            ("data-testid", INSERT_TESTID),
                            (ACTION_ATTR, ACTION_INSERT_EXAMPLE),
                            (PAYLOAD_ATTR, payload.as_str()),
                        ],
                        vec![text(INSERT_LABEL)],
                    ),
                    el(
                        "span",
                        vec![("data-testid", INSERT_REASON_TESTID)],
                        vec![text(INSERT_REASON)],
                    ),
                ],
            );
        } else if let Node::Element { children, .. } = n {
            place_insert_buttons(children, found);
        }
    }
}

/// 「例」でないコードブロックの下に「コピー」ボタンを置く。「例」は [`place_insert_buttons`] に任せ、触らない。
fn place_copy_buttons(nodes: &mut [Node]) {
    for n in nodes {
        match n {
            Node::Element { tag: "pre", .. } if example_of(n).is_none() => {
                let code = n.clone();
                *n = el(
                    "div",
                    vec![("class", CODE_CLASS)],
                    vec![
                        code,
                        el(
                            "button",
                            vec![("type", "button"), ("data-testid", COPY_TESTID)],
                            vec![text(COPY_LABEL)],
                        ),
                    ],
                );
            }
            Node::Element { tag: "pre", .. } => {}
            Node::Element { children, .. } => place_copy_buttons(children),
            _ => {}
        }
    }
}

/// 今の Step の本文の `index` 番目の「例」の文字。無ければ `None`（fail-closed）。
pub fn example_text(s: &Session, index: usize) -> Option<String> {
    let mut body = crate::doc_view::render_doc(step_text(s, None)?.body?.1);
    let mut found = Vec::new();
    place_insert_buttons(&mut body, &mut found);
    found.into_iter().nth(index)
}

/// 本文の先頭が題と同じ文字の見出しなら外す。リンクなどを含む見出しは残す。
fn drop_same_title(body: &mut Vec<Node>, title: &str) {
    if let Some(Node::Element {
        tag: "h1" | "h2" | "h3" | "h4" | "h5" | "h6",
        children,
        ..
    }) = body.first()
    {
        if matches!(children.as_slice(), [Node::Text(t)] if t.trim() == title.trim()) {
            body.remove(0);
        }
    }
}

/// 本文を「解説」に畳む。`open` は最初から開くか。
fn fold(body: Node, open: bool) -> Node {
    let mut attrs = vec![("data-testid", STEP_MORE_TESTID)];
    if open {
        attrs.push(("open", ""));
    }
    let close = el(
        "span",
        vec![("class", MORE_CLOSE_CLASS)],
        vec![text("を閉じる")],
    );
    el(
        "details",
        attrs,
        vec![el("summary", vec![], vec![text("解説"), close]), body],
    )
}

/// 題・`do`・本文を描く keyed list。親は常に描き、項目の出し入れだけで表す（要素の同一性。FEND-3）。
/// `insert` は「入力欄に入れる」ボタンが使えるか。`None`（入力欄なし・表示だけ）ではボタンを出さない。
pub fn step_text_list(t: Option<&StepText<'_>>, insert: Option<bool>) -> Node {
    let mut items: Vec<(String, Node)> = Vec::new();
    let mut attrs = vec![("data-testid", STEP_TEXT_TESTID), ("class", STEP_CLASS)];
    if let Some(t) = t {
        let lv = t.level.as_str();
        if let Some(a) = &t.achieved {
            items.push((
                format!("achieved:{}:{a}", t.uid),
                el(
                    "p",
                    vec![
                        ("data-testid", STEP_ACHIEVED_TESTID),
                        ("class", ACHIEVED_CLASS),
                    ],
                    vec![text(a)],
                ),
            ));
        }
        items.push((
            format!("title:{}", t.uid),
            el(
                "h1",
                vec![("data-testid", STEP_TITLE_TESTID), ("class", TITLE_CLASS)],
                vec![text(t.title)],
            ),
        ));
        // 本文は先に描く。描いて空なら「解説」は出ないので、確認待ちの案内も本文なしの文にする。
        let body = t.body.and_then(|(found, doc)| {
            let mut body = crate::doc_view::render_doc(doc);
            drop_same_title(&mut body, t.title);
            place_copy_buttons(&mut body);
            if let Some(ready) = insert {
                let mut examples = Vec::new();
                place_insert_buttons(&mut body, &mut examples);
                if !examples.is_empty() {
                    attrs.push((INSERT_STATE_ATTR, if ready { "ready" } else { "blocked" }));
                }
            }
            (!body.is_empty()).then_some((found, body))
        });
        // 確認待ちの間は項目のキーを変え、`do` と「解説」を作り直す（開いた状態で出すため）。
        let phase = if t.answering { ":answer" } else { "" };
        let answer_do = match (t.question, &body) {
            (Some(q), _) => q,
            (None, Some(_)) => ANSWER_DO_BODY,
            (None, None) => ANSWER_DO,
        };
        let do_text = if t.answering {
            Some(answer_do)
        } else {
            t.do_text
        };
        if let Some(d) = do_text.filter(|_| !t.done) {
            items.push((
                format!("do:{}:{lv}{phase}", t.uid),
                el(
                    "p",
                    vec![("data-testid", STEP_DO_TESTID)],
                    vec![
                        el(
                            "span",
                            vec![("class", DO_LABEL_CLASS)],
                            vec![text(DO_LABEL)],
                        ),
                        el("span", vec![], vec![text(d)]),
                    ],
                ),
            ));
        }
        // 完了の表示は `do` と同じ場所（題の下・「解説」の前）に置き、「次へ」を操作の領域の近くに見せる（#2516）。
        if t.done {
            items.push((format!("done:{}", t.uid), done_node()));
        }
        if let Some((found, body)) = body {
            let attrs = vec![
                ("data-testid", STEP_BODY_TESTID),
                (BODY_LEVEL_ATTR, found.as_str()),
            ];
            items.push((
                format!("body:{}:{lv}{phase}", t.uid),
                fold(el("div", attrs, body), t.do_text.is_none() || t.answering),
            ));
        }
    }
    keyed_view_or_notice("section", attrs, &STEP_BODY_FIELD, items)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kids(n: &Node) -> &[Node] {
        match n {
            Node::Element { children, .. } => children,
            _ => &[],
        }
    }

    #[test]
    fn empty_has_parent_without_items() {
        let n = step_text_list(None, Some(true));
        assert!(kids(&n).is_empty());
        assert_eq!(crate::shell::check_no_undefined(&n), Ok(()));
        assert_eq!(crate::a11y::check_no_undefined(&n), Ok(()));
    }

    #[test]
    fn omits_missing_do_and_body_and_keeps_markup_as_text() {
        let t = StepText {
            uid: "main/s",
            level: GuidanceLevel::A,
            achieved: None,
            title: "<b>題</b>",
            do_text: None,
            answering: false,
            question: None,
            body: None,
            done: false,
        };
        let n = step_text_list(Some(&t), Some(true));
        assert_eq!(kids(&n).len(), 1);
        let h = &kids(&n)[0];
        assert!(matches!(&kids(h)[0], Node::Text(s) if s == "<b>題</b>"));
        assert_eq!(crate::shell::check_no_undefined(&n), Ok(()));
        assert_eq!(crate::a11y::check_no_undefined(&n), Ok(()));
    }

    /// 描くと空になる本文（空の木・題と同じ見出しだけ）では「解説」が出ないので、確認待ちの案内は本文なしの文にする。
    #[test]
    fn answering_with_body_rendered_empty_uses_no_body_guide() {
        use fandhe_workshop_contract::doc::{Block, Inline, TREE_VERSION};
        let empty = Doc {
            version: TREE_VERSION,
            blocks: vec![],
        };
        let same_title = Doc {
            version: TREE_VERSION,
            blocks: vec![Block::Heading {
                level: 2,
                children: vec![Inline::Text {
                    text: "題".to_owned(),
                }],
            }],
        };
        let question = Doc {
            version: TREE_VERSION,
            blocks: vec![Block::Paragraph {
                children: vec![Inline::Text {
                    text: "問い".to_owned(),
                }],
            }],
        };
        let shown = |doc: &Doc| {
            let t = StepText {
                uid: "main/s",
                level: GuidanceLevel::A,
                achieved: None,
                title: "題",
                do_text: Some("入力の段の do"),
                answering: true,
                question: None,
                body: Some((GuidanceLevel::A, doc)),
                done: false,
            };
            let html = fandhe_frontend_core::render(&step_text_list(Some(&t), Some(true)));
            (
                html.contains(ANSWER_DO_BODY),
                html.contains(ANSWER_DO),
                html.contains(STEP_BODY_TESTID),
            )
        };
        assert_eq!(shown(&empty), (false, true, false));
        assert_eq!(shown(&same_title), (false, true, false));
        assert_eq!(shown(&question), (true, false, true));
    }

    /// 問いがあれば、本文の有無によらず確認待ちの「いまやること」は問いの文だけになり、「解説」は開いたまま。
    /// 確認待ちでなければ問いは出さない。
    #[test]
    fn d150_question_replaces_the_fixed_guide() {
        use fandhe_workshop_contract::doc::{Block, Inline, TREE_VERSION};
        let doc = Doc {
            version: TREE_VERSION,
            blocks: vec![Block::Paragraph {
                children: vec![Inline::Text {
                    text: "本文".to_owned(),
                }],
            }],
        };
        let html = |answering: bool, body: Option<(GuidanceLevel, &Doc)>| {
            let t = StepText {
                uid: "main/s",
                level: GuidanceLevel::A,
                achieved: None,
                title: "題",
                do_text: Some("入力の段の do"),
                answering,
                question: Some("<b>問い</b>はどれ？"),
                body,
                done: false,
            };
            fandhe_frontend_core::render(&step_text_list(Some(&t), Some(true)))
        };
        let q = "&lt;b&gt;問い&lt;/b&gt;はどれ？";
        for body in [None, Some((GuidanceLevel::A, &doc))] {
            let h = html(true, body);
            assert!(h.contains(q), "{h}");
            assert!(!h.contains(ANSWER_DO_BODY) && !h.contains(ANSWER_DO), "{h}");
            assert!(!h.contains("入力の段の do") && !h.contains("<b>"), "{h}");
        }
        let open = format!("<details data-testid=\"{STEP_MORE_TESTID}\" open");
        assert!(html(true, Some((GuidanceLevel::A, &doc))).contains(&open));
        let h = html(false, Some((GuidanceLevel::A, &doc)));
        assert!(h.contains("入力の段の do") && !h.contains("問い"), "{h}");
    }

    /// 「例」でないコードブロック（一覧の中も）の下にだけ「コピー」ボタンが付き、「例」には付かない（#2661）。
    #[test]
    fn copy_button_under_plain_code_only() {
        use fandhe_workshop_contract::doc::{Block, TREE_VERSION};
        let code = |lang: Option<&str>| Block::Code {
            lang: lang.map(str::to_owned),
            text: "a < b\n".to_owned(),
        };
        let doc = Doc {
            version: TREE_VERSION,
            blocks: vec![
                code(None),
                Block::List {
                    ordered: true,
                    items: vec![vec![code(Some("js"))]],
                },
                code(Some(EXAMPLE_LANG)),
            ],
        };
        let t = StepText {
            uid: "main/s",
            level: GuidanceLevel::A,
            achieved: None,
            title: "題",
            do_text: None,
            answering: false,
            question: None,
            body: Some((GuidanceLevel::A, &doc)),
            done: false,
        };
        for insert in [Some(true), None] {
            let n = step_text_list(Some(&t), insert);
            let html = fandhe_frontend_core::render(&n);
            let copy = format!(
                "<button type=\"button\" data-testid=\"{COPY_TESTID}\">{COPY_LABEL}</button>"
            );
            assert_eq!(html.matches(&copy).count(), 2, "{html}");
            assert_eq!(
                html.matches(&format!("class=\"{CODE_CLASS}\"")).count(),
                2,
                "{html}"
            );
            assert_eq!(crate::shell::check_no_undefined(&n), Ok(()));
            assert_eq!(crate::a11y::check_no_undefined(&n), Ok(()));
        }
    }
}
