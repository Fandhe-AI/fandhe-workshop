//! Step の題・`do`・本文（TASK-525 1/2。SHELL-7）の host の層の試験。
//!
//! 期待値は IR から試験の中で独自に引き（`step_body` を呼ばない）、画面の文字・要素と照らす。
//! 本文の木を持つ教材は、`tests/data/ch0_3/ir.json` の JSON に `body_doc` などを差し込んで作る
//! （元の IR は変えない）。ブラウザでの CSP あり・なしの確認は `tools/browser/step-body.test.mjs` の担当である。
//! 試験では `unwrap` を使ってよい。失敗の文面には教材由来の値を出さない。

use std::path::PathBuf;

use fandhe_frontend_core::Node;
use fandhe_frontend_interactive::DirtyTracked;
use fandhe_workshop_contract::guidance::GuidanceLevel;
use fandhe_workshop_contract::ir::Ir;
use fandhe_workshop_core::session::SessionState;
use fandhe_workshop_core::{load_ir, Session};
use fandhe_workshop_web::a11y;
use fandhe_workshop_web::engine_parts::standard_registry;
use fandhe_workshop_web::host::{EngineHost, HostAction};
use fandhe_workshop_web::parts::Component;
use fandhe_workshop_web::shell;
use fandhe_workshop_web::step_body::STEP_BODY_FIELD;
use serde_json::{json, Value};

const UID: &str = "main/st-1-3";

fn ir_json() -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/ch0_3/ir.json");
    serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap()
}

/// 本文の木は IR の形式 2 の欄なので、差し込んだ変種は形式 2 として読む。
fn load(v: &Value) -> Ir {
    let mut v = v.clone();
    v["format_version"] = json!(2);
    v["pack"]["ir_format"] = json!(2);
    let v = &v;
    load_ir(&serde_json::to_vec(v).unwrap()).unwrap()
}

fn state_at(uid: &str, level: GuidanceLevel) -> SessionState {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/contract/event-sequence.json");
    let s: Value = serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap();
    let text = serde_json::to_string(&s["initial"])
        .unwrap()
        .replace("\"main/st-1\"", &format!("\"{uid}\""));
    let mut st: SessionState = serde_json::from_str(&text).unwrap();
    st.run.guidance_level = level;
    st
}

fn host(ir: Ir, uid: &str, level: GuidanceLevel) -> EngineHost {
    EngineHost::with_session(
        Session::from_state(ir, state_at(uid, level)),
        standard_registry(),
    )
    .unwrap()
}

fn attr<'a>(n: &'a Node, name: &str) -> Option<&'a str> {
    match n {
        Node::Element { attrs, .. } => attrs
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str()),
        _ => None,
    }
}

fn kids(n: &Node) -> &[Node] {
    match n {
        Node::Element { children, .. } => children,
        _ => &[],
    }
}

fn find<'a>(n: &'a Node, testid: &str, out: &mut Vec<&'a Node>) {
    if attr(n, "data-testid") == Some(testid) {
        out.push(n);
    }
    for c in kids(n) {
        find(c, testid, out);
    }
}

fn only<'a>(n: &'a Node, testid: &str) -> Option<&'a Node> {
    let mut v = Vec::new();
    find(n, testid, &mut v);
    assert!(v.len() <= 1, "{testid} は多くて 1 個");
    v.pop()
}

fn text_of(n: &Node) -> String {
    match n {
        Node::Text(t) => t.clone(),
        _ => kids(n).iter().map(text_of).collect(),
    }
}

fn count_tag(n: &Node, tag: &str) -> usize {
    let own = matches!(n, Node::Element { tag: t, .. } if *t == tag) as usize;
    own + kids(n).iter().map(|c| count_tag(c, tag)).sum::<usize>()
}

fn raw_html(n: &Node) -> usize {
    let own = matches!(n, Node::RawHtml { .. }) as usize;
    own + kids(n).iter().map(raw_html).sum::<usize>()
}

fn assert_frame_ok(v: &Node) {
    assert_eq!(shell::check_no_undefined(v), Ok(()));
    assert_eq!(a11y::check_no_undefined(v), Ok(()));
}

fn doc(t: &str) -> Value {
    json!({"version":1,"blocks":[{"t":"paragraph","children":[{"t":"text","text":t}]}]})
}

fn set_node(v: &mut Value, uid: &str, f: impl FnOnce(&mut Value)) {
    let n = v["nodes"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|n| n["uid"] == uid)
        .unwrap();
    f(n);
}

#[test]
fn 全_step_で題と_do_が_ir_のとおり出る() {
    let v = ir_json();
    let ir = load(&v);
    for n in v["nodes"].as_array().unwrap() {
        let uid = n["uid"].as_str().unwrap();
        if n["scope"] != "main" {
            continue;
        }
        let view = host(ir.clone(), uid, GuidanceLevel::A).view();
        assert_frame_ok(&view);
        let title = only(&view, "step-title").expect("題が出る");
        assert_eq!(text_of(title), n["step"]["title"].as_str().unwrap());
        let d = only(&view, "step-do").expect("do が出る");
        let want = n["step"]["do"].as_str().unwrap();
        assert_eq!(text_of(d), format!("いまやること{want}"));
        // この IR は本文の木を持たないので、本文の項目は出ない。
        assert!(only(&view, "step-body").is_none());
    }
}

#[test]
fn 章の最初の_step_でも題と_do_が出る() {
    let ir = load(&ir_json());
    assert!(!ir.starts.is_empty());
    for s in &ir.starts {
        let view = host(ir.clone(), &s.node, GuidanceLevel::A).view();
        assert!(only(&view, "step-title").is_some(), "開始点 {}", s.id);
        assert!(only(&view, "step-do").is_some(), "開始点 {}", s.id);
    }
}

#[test]
fn 本文は見出し_一覧_表の構造を保ち外部の画像は出ない() {
    let mut v = ir_json();
    let body = json!({"version":1,"blocks":[
        {"t":"heading","level":1,"children":[{"t":"text","text":"大"}]},
        {"t":"heading","level":2,"children":[{"t":"text","text":"小"}]},
        {"t":"list","ordered":false,"items":[
            [{"t":"paragraph","children":[{"t":"text","text":"a"}]}],
            [{"t":"paragraph","children":[{"t":"text","text":"b"}]}]]},
        {"t":"list","ordered":true,"items":[
            [{"t":"paragraph","children":[{"t":"text","text":"c"}]}]]},
        {"t":"table","head":[[{"t":"text","text":"x"}],[{"t":"text","text":"y"}],[{"t":"text","text":"z"}]],
            "rows":[[[{"t":"text","text":"1"}],[{"t":"text","text":"2"}],[{"t":"text","text":"3"}]]]},
        {"t":"code","lang":"sh","text":"ls"},
        {"t":"quote","children":[{"t":"paragraph","children":[{"t":"text","text":"q"}]}]},
        {"t":"paragraph","children":[
            {"t":"link","href":"https://example.com/","children":[{"t":"text","text":"L"}]},
            {"t":"image","src":"img/a.png","alt":"内"},
            {"t":"image","src":"https://evil.example/x.png","alt":"外"}]}
    ]});
    set_node(&mut v, UID, |n| n["body_doc"] = body);
    let view = host(load(&v), UID, GuidanceLevel::A).view();
    assert_frame_ok(&view);
    let b = only(&view, "step-body").expect("本文が出る");
    assert_eq!(attr(b, "data-body-level"), Some("A"));
    assert_eq!(count_tag(b, "h1"), 1);
    assert_eq!(count_tag(b, "h2"), 1);
    assert_eq!(count_tag(b, "ul"), 1);
    assert_eq!(count_tag(b, "ol"), 1);
    assert_eq!(count_tag(b, "li"), 3);
    assert_eq!(count_tag(b, "table"), 1);
    assert_eq!(count_tag(b, "th"), 3);
    assert_eq!(count_tag(b, "td"), 3);
    assert_eq!(count_tag(b, "a"), 1);
    // 同梱の画像だけが img になり、外部の画像は代替の文字になる。
    assert_eq!(count_tag(b, "img"), 1);
    assert!(text_of(b).contains('外'));
    assert_eq!(raw_html(&view), 0);
}

#[test]
fn 題が_step_の最初の見出しで_題と同じ本文の先頭の見出しは描かない() {
    let mut v = ir_json();
    let title = v["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["uid"] == UID)
        .unwrap()["step"]["title"]
        .clone();
    let same = json!({"t":"heading","level":1,"children":[{"t":"text","text":title}]});
    let para = json!({"t":"paragraph","children":[{"t":"text","text":"本文"}]});
    // (本文, 見出しの数)。違う文字・リンク入り・先頭でない見出しは残す。
    for (blocks, heads) in [
        (json!([same, para]), 1),
        (
            json!([{"t":"heading","level":1,"children":[{"t":"text","text":"別の見出し"}]}]),
            2,
        ),
        (
            json!([{"t":"heading","level":1,"children":[
                {"t":"link","href":"a.html","children":[{"t":"text","text":title}]}]}]),
            2,
        ),
        (json!([para, same]), 2),
    ] {
        let mut v = ir_json();
        set_node(&mut v, UID, |n| {
            n["body_doc"] = json!({"version":1,"blocks":blocks})
        });
        let view = host(load(&v), UID, GuidanceLevel::A).view();
        assert_frame_ok(&view);
        let t = only(&view, "step-title").expect("題が出る");
        assert!(matches!(t, Node::Element { tag: "h1", .. }));
        assert_eq!(count_tag(only(&view, "step-text").unwrap(), "h1"), heads);
        // 達成して入った直後でない Step には知らせが出ない。
        assert!(only(&view, "step-achieved").is_none());
    }
    // 題と同じ見出しだけの本文では、空の「解説」を出さない。
    set_node(&mut v, UID, |n| {
        n["body_doc"] = json!({"version":1,"blocks":[same]})
    });
    let view = host(load(&v), UID, GuidanceLevel::A).view();
    assert!(only(&view, "step-more").is_none());
}

#[test]
fn 本文は解説に畳まれ_do_の無い_step_だけ最初から開く() {
    let mut v = ir_json();
    set_node(&mut v, UID, |n| n["body_doc"] = doc("本文"));
    let open = |v: &Value| {
        let view = host(load(v), UID, GuidanceLevel::A).view();
        let more = only(&view, "step-more").expect("解説");
        assert!(matches!(more, Node::Element { tag: "details", .. }));
        assert!(only(more, "step-body").is_some());
        attr(more, "open").is_some()
    };
    assert!(!open(&v));
    set_node(&mut v, UID, |n| {
        n["step"].as_object_mut().unwrap().remove("do");
    });
    assert!(open(&v));
}

/// `answer` の確認待ちの「いまやること」と「解説」（#2513）。
///
/// - 判定の範囲: 入力段・確認待ち（受付の直後・誤答の後）・次の Step に入った後の `do` の文字と「解説」の開閉、確認待ちに入るときの dirty
/// - 範囲外: `confirm.question` を書いた場合（`d150_` の試験の担当）、ブラウザでの見え方（`tools/browser/step-body.test.mjs` の担当）
#[test]
fn answer_の確認待ちでは_do_を問いの案内に替えて解説を開く() {
    use fandhe_workshop_core::input::{Input, Op};
    use fandhe_workshop_web::step_body::{ANSWER_DO, ANSWER_DO_BODY};

    const READ: &str = "main/st-0-2a";
    let choose = |h: &mut EngineHost, id: &str| {
        h.update(HostAction::Engine(Op::Input(Input::Choice(id.into()))));
    };
    let do_of = |h: &EngineHost| text_of(only(&h.view(), "step-do").expect("do が出る"));
    let opened = |h: &EngineHost| {
        let view = h.view();
        attr(only(&view, "step-more").expect("解説"), "open").is_some()
    };
    let ir_do = |v: &Value, uid: &str| {
        let n = v["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|n| n["uid"] == uid)
            .unwrap();
        format!("いまやること{}", n["step"]["do"].as_str().unwrap())
    };

    let mut v = ir_json();
    set_node(&mut v, READ, |n| n["body_doc"] = doc("カードは何枚ですか"));
    set_node(&mut v, "main/st-0-2b", |n| n["body_doc"] = doc("本文"));
    let mut h = host(load(&v), READ, GuidanceLevel::A);
    assert_eq!(do_of(&h), ir_do(&v, READ), "入力段は IR の do");
    assert!(!opened(&h), "入力段の解説は畳む");

    let _ = h.dirty_fields();
    choose(&mut h, "opt-read-a");
    assert!(
        h.dirty_fields().contains(&STEP_BODY_FIELD.name),
        "確認待ちに入ると描き直す"
    );
    assert_eq!(do_of(&h), format!("いまやること{ANSWER_DO_BODY}"));
    assert!(opened(&h), "確認待ちは解説を開く");

    choose(&mut h, "ans-a-ng");
    assert_eq!(
        do_of(&h),
        format!("いまやること{ANSWER_DO_BODY}"),
        "誤答の後も確認待ち"
    );

    choose(&mut h, "ans-a-ok");
    assert_eq!(
        do_of(&h),
        ir_do(&v, "main/st-0-2b"),
        "次の Step は IR の do"
    );
    assert!(!opened(&h));

    // 本文の無い Step では「解説」に触れない文にする。
    let v = ir_json();
    let mut h = host(load(&v), READ, GuidanceLevel::A);
    choose(&mut h, "opt-read-a");
    assert_eq!(do_of(&h), format!("いまやること{ANSWER_DO}"));
    assert!(only(&h.view(), "step-more").is_none());
}

/// `answer` の確かめの問い `confirm.question` が確認待ちの「いまやること」に出る（#2514・D-150）。
///
/// - 判定の範囲: 確認待ち（受付の直後・誤答の後）の `do` の文字と「解説」の開閉、問いの中の記号が要素にならず文字のノードとして出ること、
///   次の Step では問いを出さないこと
/// - 範囲外: 問いを省いた場合（上の試験）、ブラウザでの見え方
#[test]
fn d150_answer_の確認待ちでは問いの文を出す() {
    use fandhe_workshop_core::input::{Input, Op};

    const READ: &str = "main/st-0-2a";
    const Q: &str = "<b>カード</b>は何枚ですか";
    let choose = |h: &mut EngineHost, id: &str| {
        h.update(HostAction::Engine(Op::Input(Input::Choice(id.into()))));
    };
    let do_of = |h: &EngineHost| text_of(only(&h.view(), "step-do").expect("do が出る"));

    let mut v = ir_json();
    set_node(&mut v, READ, |n| {
        n["step"]["confirm"]["question"] = json!(Q);
        n["body_doc"] = doc("本文");
    });
    let mut h = host(load(&v), READ, GuidanceLevel::A);
    assert!(!do_of(&h).contains(Q), "入力段は IR の do");

    choose(&mut h, "opt-read-a");
    assert_eq!(do_of(&h), format!("いまやること{Q}"));
    let view = h.view();
    assert!(attr(only(&view, "step-more").expect("解説"), "open").is_some());
    assert_frame_ok(&view);

    choose(&mut h, "ans-a-ng");
    assert_eq!(do_of(&h), format!("いまやること{Q}"), "誤答の後も問い");

    choose(&mut h, "ans-a-ok");
    assert!(!do_of(&h).contains(Q), "次の Step は IR の do");
}

#[test]
fn 題と_do_の中の記号は文字のまま出る() {
    let mut v = ir_json();
    set_node(&mut v, UID, |n| {
        n["step"]["title"] = json!("<img src=x onerror=1>");
        n["step"]["do"] = json!("<script>1</script>");
    });
    let view = host(load(&v), UID, GuidanceLevel::A).view();
    assert_frame_ok(&view);
    assert_eq!(
        text_of(only(&view, "step-title").unwrap()),
        "<img src=x onerror=1>"
    );
    assert_eq!(count_tag(&view, "script"), 0);
    assert_eq!(raw_html(&view), 0);
}

fn levelled() -> Ir {
    let mut v = ir_json();
    set_node(&mut v, UID, |n| {
        n["body_doc"] = doc("本文A");
        n["body_levels_doc"] = json!({"B": doc("本文B"), "C": doc("本文C"), "A": doc("無視")});
        n["step"]["do"] = json!("doA");
        n["step"]["do_levels"] = json!({"B": "doB", "C": "doC"});
    });
    load(&v)
}

fn shown(h: &EngineHost) -> (String, Option<String>, String) {
    let view = h.view();
    let b = only(&view, "step-body").expect("本文");
    (
        text_of(b),
        attr(b, "data-body-level").map(str::to_owned),
        text_of(only(&view, "step-do").expect("do")),
    )
}

#[test]
fn 案内レベルに応じた本文と_do_が出て欠けた水準は濃い側へ倒れる() {
    let (t, l, d) = shown(&host(levelled(), UID, GuidanceLevel::C));
    assert_eq!(
        (t.as_str(), l.as_deref(), d.as_str()),
        ("本文C", Some("C"), "いまやることdoC")
    );
    let (t, l, d) = shown(&host(levelled(), UID, GuidanceLevel::B));
    assert_eq!(
        (t.as_str(), l.as_deref(), d.as_str()),
        ("本文B", Some("B"), "いまやることdoB")
    );
    let (t, l, d) = shown(&host(levelled(), UID, GuidanceLevel::A));
    assert_eq!(
        (t.as_str(), l.as_deref(), d.as_str()),
        ("本文A", Some("A"), "いまやることdoA")
    );

    // B が無いと B は A に倒れ、C だけが無いと C は B に倒れる。
    let mut v = ir_json();
    set_node(&mut v, UID, |n| {
        n["body_doc"] = doc("本文A");
        n["step"]["do"] = json!("doA");
        n["step"]["do_levels"] = json!({"B": "doB"});
    });
    let (t, l, d) = shown(&host(load(&v), UID, GuidanceLevel::B));
    assert_eq!(
        (t.as_str(), l.as_deref(), d.as_str()),
        ("本文A", Some("A"), "いまやることdoB")
    );
    let (t, l, d) = shown(&host(load(&v), UID, GuidanceLevel::C));
    assert_eq!(
        (t.as_str(), l.as_deref(), d.as_str()),
        ("本文A", Some("A"), "いまやることdoB")
    );
    set_node(&mut v, UID, |n| {
        n["body_levels_doc"] = json!({"B": doc("本文B")});
    });
    let (t, l, _) = shown(&host(load(&v), UID, GuidanceLevel::C));
    assert_eq!((t.as_str(), l.as_deref()), ("本文B", Some("B")));
}

#[test]
fn 表示が変わらない更新では_dirty_にならない() {
    let mut h = host(levelled(), UID, GuidanceLevel::A);
    let _ = h.dirty_fields();
    h.update(HostAction::SelectPane(a11y::PaneTab::ALL[0]));
    assert!(!h.dirty_fields().contains(&STEP_BODY_FIELD.name));
}

#[test]
fn 履歴を開くと_dirty_になり復元した_step_の題が出る() {
    use fandhe_workshop_core::history_envelope::build_envelope;
    use fandhe_workshop_core::history_export::export_bytes;
    use fandhe_workshop_web::host::ImportOutcome;

    let ir = load(&ir_json());
    let env = build_envelope(
        &ir,
        &ir.starts[0].id,
        vec![],
        state_at("main/st-1-4", GuidanceLevel::A),
    )
    .unwrap();
    let bytes = export_bytes(&env).unwrap();
    let mut h = host(ir.clone(), "main/st-1-4", GuidanceLevel::A);
    let _ = h.dirty_fields();
    let outcome = h.open_history(&bytes);
    assert!(
        !matches!(outcome, ImportOutcome::Refused(_)),
        "前提: 履歴が開く"
    );
    assert!(h.dirty_fields().contains(&STEP_BODY_FIELD.name));
    let want = ir
        .nodes
        .iter()
        .find(|n| n.uid == "main/st-1-4")
        .unwrap()
        .step
        .title
        .clone();
    assert_eq!(text_of(only(&h.view(), "step-title").unwrap()), want);
}

#[test]
fn 教材が無いホストは題を出さず枠の適合を保つ() {
    let v = EngineHost::new().view();
    assert_frame_ok(&v);
    assert!(only(&v, "step-title").is_none());
}

// --- 本文の「例」の「入力欄に入れる」ボタン（TERM-37。#997）。範囲と限界は docs/testing.md 5.581 ---

fn code(lang: Option<&str>, t: &str) -> Value {
    match lang {
        Some(l) => json!({"t":"code","lang":l,"text":t}),
        None => json!({"t":"code","text":t}),
    }
}

/// 例 2 つ（2 つ目はリストの中）と、言語名なし・別の言語名・空白だけの例を持つ教材。
fn with_examples() -> Value {
    let mut v = ir_json();
    set_node(&mut v, UID, |n| {
        n["body_doc"] = json!({"version":1,"blocks":[
            code(None, "印なし\n"),
            code(Some("text"), "別の言語名\n"),
            code(Some("input-example"), " \n"),
            code(Some("input-example"), "/one <b>\n2 行目\n"),
            {"t":"list","ordered":false,"items":[[code(Some("input-example"), "/two\n")]]},
        ]});
    });
    v
}

fn insert(payload: &str) -> HostAction {
    EngineHost::decode_action("insert-example", payload).unwrap()
}

fn insert_state(h: &EngineHost) -> Option<String> {
    let view = h.view();
    attr(only(&view, "step-text").unwrap(), "data-insert-state").map(str::to_owned)
}

fn buttons(h: &EngineHost) -> Vec<String> {
    let (view, mut out) = (h.view(), Vec::new());
    find(&view, "insert-example", &mut out);
    out.iter()
        .map(|b| attr(b, "data-payload").unwrap().to_owned())
        .collect()
}

#[test]
fn 例の横にだけボタンが出て_印の無い本文は変わらない() {
    let h = host(load(&with_examples()), UID, GuidanceLevel::A);
    assert_eq!(buttons(&h), ["0", "1"]);
    let view = h.view();
    let body = only(&view, "step-body").unwrap();
    assert_eq!(count_tag(body, "pre"), 5);
    assert_eq!(raw_html(body), 0);
    assert_eq!(insert_state(&h).as_deref(), Some("ready"));
    assert_frame_ok(&view);
    // 印の無い本文には、ボタンも状態の属性も出ない。
    let h = host(levelled(), UID, GuidanceLevel::A);
    assert!(buttons(&h).is_empty());
    assert_eq!(insert_state(&h), None);
}

#[test]
fn 押すと例が下書きに入るだけで送信せず_下書きがある間は置き換えない() {
    let mut h = host(load(&with_examples()), UID, GuidanceLevel::A);
    let log = h.model().session().unwrap().log().len();
    h.update(insert("9"));
    assert_eq!(h.draft(), "", "無い番号では何も入らない");
    h.update(insert("0"));
    assert_eq!(h.draft(), "/one <b>\n2 行目");
    assert!(h.dirty_fields().contains(&STEP_BODY_FIELD.name));
    assert_eq!(insert_state(&h).as_deref(), Some("blocked"));
    h.update(insert("1"));
    assert_eq!(h.draft(), "/one <b>\n2 行目", "下書きは置き換わらない");
    assert_eq!(h.model().session().unwrap().log().len(), log, "送信しない");
    h.update(EngineHost::decode_action("draft", "").unwrap());
    assert_eq!(insert_state(&h).as_deref(), Some("ready"));
    h.update(insert("1"));
    assert_eq!(h.draft(), "/two");
    for bad in ["", "01", "-1", "x", "/two"] {
        assert!(EngineHost::decode_action("insert-example", bad).is_none());
    }
}

#[test]
fn 例の無い本文では下書きが変わっても本文は_dirty_にならない() {
    let mut h = host(levelled(), UID, GuidanceLevel::A);
    let _ = h.dirty_fields();
    h.update(EngineHost::decode_action("draft", "x").unwrap());
    assert!(!h.dirty_fields().contains(&STEP_BODY_FIELD.name));
}

#[test]
fn 入力欄なしの教材と表示だけの間はボタンを出さず_押下も効かない() {
    use fandhe_workshop_core::history_envelope::build_envelope;
    use fandhe_workshop_core::history_export::export_bytes;
    use fandhe_workshop_web::host::ImportOutcome;

    let mut v = with_examples();
    v["pack"]["profile"] = json!({"input_field": "hidden"});
    let mut h = host(load(&v), UID, GuidanceLevel::A);
    assert!(buttons(&h).is_empty());
    h.update(insert("0"));
    assert_eq!(h.draft(), "");

    let mut other = with_examples();
    other["pack"]["version"] = json!("99.0.0");
    let other = load(&other);
    let env = build_envelope(
        &other,
        &other.starts[0].id,
        vec![],
        state_at(UID, GuidanceLevel::A),
    )
    .unwrap();
    let mut h = host(load(&with_examples()), UID, GuidanceLevel::A);
    let _ = h.dirty_fields();
    assert!(matches!(
        h.open_history(&export_bytes(&env).unwrap()),
        ImportOutcome::ViewOnly(_)
    ));
    assert!(h.dirty_fields().contains(&STEP_BODY_FIELD.name));
    assert!(buttons(&h).is_empty());
    h.update(insert("0"));
    assert_eq!(h.draft(), "");
}
