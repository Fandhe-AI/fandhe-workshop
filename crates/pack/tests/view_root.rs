//! `views.<ID>.root`（ビューの経路の接頭辞。語彙 v1.12）の受け入れ試験（PACK-55・D-153、#2555）。
//!
//! - 判定の範囲: validate・compile の受け入れ、`root` の形の `E-PARSE`、宛先が `root` の外の `E-VIEW-ROOT-TARGET`
//!   （`left_pane` が既定でも出る・展開の後に決まる宛先・重ねない）、`pack.vocab` との照合、IR に値が載ること
//! - 限界: 宛先の判定は `ui_action`・`point_at` の `targets[]` だけで、`rules[].on.ui` は見ない（PACK-55 の範囲）
//! - 範囲外: 画面の絞り込み（web の試験。#2584）
//!
//! 試験では `unwrap` を使ってよい。

mod common;

use common::{Tmp, SECRET};
use fandhe_workshop_contract::ir::Ir;
use fandhe_workshop_pack::compile::compile_dir;
use fandhe_workshop_pack::validate::validate_dir;

const CHAPTER_FILE: &str = "chapters/c1/chapter.yaml";

/// ビュー `v1` に `root` を `v1_extra`（先頭に `, ` を含む）で足し、`v2` は絞らない。
fn workshop(vocab: &str, v1_extra: &str) -> String {
    format!(
        "pack: {{id: p, title: t, version: '0', ir_format: 1, guidance: A, vocab: \"{vocab}\"}}\nviews:\n  v1: {{kind: file_tree{v1_extra}}}\n  v2: {{kind: card_list}}\n"
    )
}

/// Step `a` に `a_extra` を足し、`b` で終わる章。
fn pack(vocab: &str, v1_extra: &str, a_extra: &str) -> Tmp {
    let t = Tmp::new("view-root");
    t.put("workshop.yaml", workshop(vocab, v1_extra).as_bytes());
    let chapter = format!(
        "id: c1\ntitle: C\nstarts: [{{id: s1, node: a}}]\nsteps:\n  - {{id: a, title: A, body: a.md, next: [{{to: b}}], on_enter: [{{put: {{path: src/x, attrs: {{k: v}}}}}}, {{put: {{path: board/c, attrs: {{k: v}}}}}}], {a_extra}}}\n  - {{id: b, title: B, final: true}}\n"
    );
    t.put(CHAPTER_FILE, chapter.as_bytes());
    t.put("chapters/c1/a.md", b"# a\n");
    t
}

fn ui(view: &str, path: &str) -> String {
    format!("input: {{kind: ui_action, targets: [{{view: {view}, path: {path}}}]}}, confirm: {{kind: none, reason: r}}")
}

fn point(view: &str, path: &str) -> String {
    format!("input: {{kind: approval}}, confirm: {{kind: point_at, targets: [{{view: {view}, path: {path}}}]}}")
}

/// validate と compile の診断の行。compile は IR を出さないことも確かめる。
fn both(t: &Tmp) -> (Vec<String>, Vec<String>) {
    let v = validate_dir(&t.0).iter().map(|d| d.to_string()).collect();
    let c = match compile_dir(&t.0) {
        Ok(_) => vec![],
        Err(d) => d.iter().map(|d| d.to_string()).collect(),
    };
    (v, c)
}

#[test]
fn root_passes_and_reaches_the_ir() {
    let t = pack("1.12", ", root: src/", &ui("v1", "src/x"));
    assert_eq!(both(&t), (vec![], vec![]));
    let ir: Ir = serde_json::from_slice(&compile_dir(&t.0).unwrap()).unwrap();
    assert_eq!(ir.views["v1"]["root"], "src/");
    assert!(ir.views["v2"].get("root").is_none());
}

#[test]
fn bad_roots_are_one_parse_error_without_the_value() {
    for bad in [
        "''",
        "/src/",
        "src",
        "'/'",
        "3",
        "null",
        "[src/]",
        &format!("'{SECRET}'"),
    ] {
        let t = pack("1.12", &format!(", root: {bad}"), &ui("v2", "src/x"));
        let (v, c) = both(&t);
        let want = "workshop.yaml: view:v1: E-PARSE: views.v1.root must";
        assert!(c.len() == 1 && c[0].starts_with(want), "{bad}: {c:?}");
        assert_eq!(
            v.iter().filter(|l| l.starts_with(want)).count(),
            1,
            "{bad}: {v:?}"
        );
        assert!(!c[0].contains(SECRET), "{}", c[0]);
    }
}

#[test]
fn targets_outside_the_root_stop_regardless_of_left_pane() {
    let want = format!("{CHAPTER_FILE}: step:a: E-VIEW-ROOT-TARGET: target path");
    for a in [ui("v1", "board/c"), point("v1", "board/c")] {
        let (v, c) = both(&pack("1.12", ", root: src/", &a));
        assert!(c.len() == 1 && c[0].starts_with(&want), "{a}: {c:?}");
        assert_eq!(v, c, "{a}");
    }
    // 接頭辞は区切りまで一致する必要がある。絞らないビューの宛先は見ない。
    let (_, c) = both(&pack("1.12", ", root: sr/", &ui("v1", "src/x")));
    assert!(c.iter().any(|l| l.contains("E-VIEW-ROOT-TARGET")), "{c:?}");
    assert_eq!(
        both(&pack("1.12", ", root: src/", &ui("v2", "board/c"))),
        (vec![], vec![])
    );
    // 章では引数を差し込まないので、`${` はただの文字。保留せず、文字のまま `root` と比べる。
    for a in [ui("v1", "'board/${x}'"), point("v1", "'board/${x}'")] {
        let (v, c) = both(&pack("1.12", ", root: src/", &a));
        assert!(c.len() == 1 && c[0].starts_with(&want), "{a}: {c:?}");
        assert_eq!(v, c, "{a}");
    }
}

#[test]
fn root_needs_vocab_1_12() {
    let (v, _) = both(&pack("1.11", ", root: src/", &ui("v1", "src/x")));
    assert!(
        v.iter()
            .any(|l| l.contains("E-VOCAB-MISMATCH") && l.contains("views.root")),
        "{v:?}"
    );
    // `root` を書かなければ、古い宣言のままで通る。
    assert_eq!(
        both(&pack("1.11", "", &ui("v1", "board/c"))),
        (vec![], vec![])
    );
}

/// 章の Step `u` が、モジュール `m1`（Step `ma`、`ma_extra` を足す）を引数 `p` つきで呼ぶ。
fn module_pack(arg: &str, ma_extra: &str) -> Tmp {
    let t = Tmp::new("view-root-mod");
    t.put("workshop.yaml", workshop("1.12", ", root: src/").as_bytes());
    let chapter = format!(
        "id: c1\ntitle: C\nstarts: [{{id: s1, node: u}}]\nsteps:\n  - {{id: u, title: U, use: {{module: m1, instance: i1, args: {{p: {arg}}}}}, next: [{{to: b}}]}}\n  - {{id: b, title: B, final: true}}\n"
    );
    t.put(CHAPTER_FILE, chapter.as_bytes());
    let module = format!(
        "id: m1\ntitle: M\nparams: {{p: src/x}}\nsteps:\n  - {{id: ma, title: MA, final: true, on_enter: [{{put: {{path: '${{p}}', attrs: {{k: v}}}}}}], {ma_extra}}}\n"
    );
    t.put("modules/m1/module.yaml", module.as_bytes());
    t
}

#[test]
fn module_targets_are_checked_after_expansion_once() {
    let want = "modules/m1/module.yaml: step:ma: E-VIEW-ROOT-TARGET";
    // 引数で決まる宛先: `root` の下なら通り、外なら展開の後に止まる。
    let by_arg = ui("v1", "'${p}'");
    assert_eq!(both(&module_pack("src/x", &by_arg)), (vec![], vec![]));
    // 固定の宛先: 展開の前と後の両方が見るが、1 件にまとめる。
    for (arg, body) in [("board/c", by_arg.clone()), ("src/x", ui("v1", "board/c"))] {
        let (v, c) = both(&module_pack(arg, &body));
        let pick = |x: &[String]| x.iter().filter(|l| l.starts_with(want)).count();
        assert_eq!((pick(&v), pick(&c)), (1, 1), "{arg}: {v:?} {c:?}");
    }
    // 置換は 1 回だけなので、差し込んだ値の `${` は展開の後も残る。それでも `root` の下かを見る。
    let (v, c) = both(&module_pack("'board/${x}'", &by_arg));
    let pick = |x: &[String]| x.iter().filter(|l| l.starts_with(want)).count();
    assert_eq!((pick(&v), pick(&c)), (1, 1), "{v:?} {c:?}");
}
