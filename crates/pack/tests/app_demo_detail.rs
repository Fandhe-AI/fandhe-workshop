//! アプリのデモで補足を描かない種類への `detail` を `validate` が `E-STRUCTURE` で知らせる試験（#2558）。
//!
//! - 判定の範囲: `docs/examples/minimal-pack` の写しの開始点・Step に `put` を 1 件足し、`validate` の診断を見る
//! - 対照: 補足を描く種類（`item`）にした写しと、例のままのパックで、診断が 0 件のまま
//! - 範囲外: `set_attr` で足す `detail`（`app_demo_check` の doc の限界）
//! - 一覧の一致: `NO_DETAIL_KINDS` と診断の文面・`docs/diagnostics.md` の注の目印の行が同じ種類を同じ順に挙げる
//! - 限界: 文書は目印の行（`DOC_MARKER`）だけを、診断の文面は `for kind ` の後ろの文の終わりまでだけを読む（#2633）

mod common;

use std::fs;
use std::path::Path;

use common::{copy_dir, Tmp};

use fandhe_workshop_pack::app_demo_check::{APP_DEMO_DETAIL_HIDDEN, NO_DETAIL_KINDS};
use fandhe_workshop_pack::validate::validate_dir;
use fandhe_workshop_pack::DiagCode;

const CHAPTER: &str = "chapters/c-mini/chapter.yaml";
const ORIGINAL: &str = "      - put: { path: shelf/a.dat, fixture: fx-item }\n";
const OUTCOME: &str = "outcome: { kind: accept }\n";

/// 例の写しの章の文字列 `from` を `to` に替えたパックを作る。
fn pack_with(tag: &str, from: &str, to: &str) -> Tmp {
    let t = Tmp::new(tag);
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/examples/minimal-pack");
    copy_dir(&src, &t.0);
    let path = t.0.join(CHAPTER);
    let text = fs::read_to_string(&path).expect("read chapter");
    assert!(text.contains(from), "anchor not found: {from}");
    fs::write(&path, text.replacen(from, to, 1)).expect("write chapter");
    t
}

fn put_line(kind: &str) -> String {
    format!("      - put: {{ path: app/01, attrs: {{ kind: {kind}, title: T, detail: D }} }}\n")
}

#[test]
fn detail_on_button_in_start_is_reported() {
    let t = pack_with(
        "app-demo-start",
        ORIGINAL,
        &format!("{ORIGINAL}{}", put_line("button")),
    );
    let d = validate_dir(&t.0);
    assert_eq!(d.len(), 1, "{d:?}");
    assert_eq!(d[0].code(), DiagCode::Structure);
    assert_eq!(d[0].item(), "start:s1");
    assert_eq!(d[0].message(), APP_DEMO_DETAIL_HIDDEN);
}

#[test]
fn detail_on_heading_in_rule_is_reported_once_per_step() {
    let effects = format!(
        "outcome:\n          kind: accept\n          effects:\n{0}{0}",
        put_line("heading").replace("      - ", "            - ")
    );
    let t = pack_with("app-demo-rule", OUTCOME, &effects);
    let d = validate_dir(&t.0);
    assert_eq!(d.len(), 1, "{d:?}");
    assert_eq!(d[0].item(), "step:st-hello");
    assert_eq!(d[0].message(), APP_DEMO_DETAIL_HIDDEN);
}

#[test]
fn detail_on_item_and_text_and_the_example_pack_are_not_reported() {
    let t = pack_with(
        "app-demo-item",
        ORIGINAL,
        &format!("{ORIGINAL}{}{}", put_line("item"), put_line("text")),
    );
    assert!(validate_dir(&t.0).is_empty());
    let same = pack_with("app-demo-none", ORIGINAL, ORIGINAL);
    assert!(validate_dir(&same.0).is_empty());
}

/// 目印の行の頭。`docs/diagnostics.md` の注に 1 行だけ置き、言い回しが変わっても一覧をこの行から読む（#2633）。
const DOC_MARKER: &str = "`NO_DETAIL_KINDS`: ";
/// 診断の文面で一覧の直前に置く語。一覧は文の終わりまで続く（`app_demo_check.rs` の `APP_DEMO_DETAIL_HIDDEN`）。
const MESSAGE_MARKER: &str = "for kind ";

#[test]
fn message_and_doc_list_the_same_kinds_as_the_constant() {
    // 診断の文面は `for kind ` の後ろから文の終わりまでを一覧とし、「a, b or c」を分けて定数と完全に比べる。
    let Some((_, listed)) = APP_DEMO_DETAIL_HIDDEN.split_once(MESSAGE_MARKER) else {
        panic!(
            "marker not found: APP_DEMO_DETAIL_HIDDEN has no {MESSAGE_MARKER:?} before the kinds"
        );
    };
    let from_message: Vec<&str> = match listed.rsplit_once(" or ") {
        Some((head, last)) => head.split(", ").chain([last]).collect(),
        None => vec![listed],
    };
    assert_eq!(
        from_message, NO_DETAIL_KINDS,
        "list mismatch: the kinds after {MESSAGE_MARKER:?} in APP_DEMO_DETAIL_HIDDEN differ from NO_DETAIL_KINDS"
    );

    let doc =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/diagnostics.md"))
            .expect("read diagnostics.md");
    let marked: Vec<&str> = doc
        .lines()
        .filter_map(|l| l.trim_start().strip_prefix(DOC_MARKER))
        .collect();
    let [line] = marked[..] else {
        panic!(
            "marker not found: docs/diagnostics.md needs one line starting with {DOC_MARKER:?}, found {}",
            marked.len()
        );
    };
    let from_doc: Vec<&str> = line
        .split('・')
        .map(|k| k.trim().trim_matches('`'))
        .collect();
    assert_eq!(
        from_doc, NO_DETAIL_KINDS,
        "list mismatch: the marker line in docs/diagnostics.md differs from NO_DETAIL_KINDS"
    );
}
