//! 製品の左エリアの行の組み立て（`product_rows`）の試験（TASK-799・D-100）。
//!
//! 3 つを確かめる。(1) `item_rows` の印が `artifact_rows` の印と行ごとに一致すること（通し。合成は無くなった行と空の経路）。
//! (2) 属性の読み方の仮置き（`read_cell`・`path_depth`）。(3) 7 種のビューそれぞれの `ArtifactPart::view` の HTML が、
//! `tests/data/product_view_html/<種類>.html` の期待値と一致すること。
//!
//! 後続の子（種類ごとの結線）は、自分の種類の期待値のファイルだけを意図して書き換える。
//! 期待値を書き出すときは環境変数 `PRODUCT_VIEW_PRINT=1` で標準出力に出した値を手で保存する（試験は作業ツリーを書き換えない）。
//! 試験では `unwrap` を使ってよい。

#[path = "common/ch0_3_journey.rs"]
mod ch0_3_journey;
#[path = "common/ch4_9_journey.rs"]
mod ch4_9_journey;

use std::fs;
use std::path::{Path, PathBuf};

use fandhe_frontend_wasm_full::render_component_html;
use fandhe_workshop_contract::ir::Ir;
use fandhe_workshop_core::input::Op;
use fandhe_workshop_core::projection::Mark;
use fandhe_workshop_core::world::World;
use fandhe_workshop_core::{load_ir, Session};
use fandhe_workshop_pack::compile::compile_dir;
use fandhe_workshop_web::a11y::ChangeMark;
use fandhe_workshop_web::artifact_rows::DeriveError;
use fandhe_workshop_web::artifact_view::{ArtifactViewError, Phase, RowKind, ViewKind};
use fandhe_workshop_web::engine_parts::{artifact_rows, standard_registry};
use fandhe_workshop_web::host::{EngineHost, HostAction};
use fandhe_workshop_web::parts::Component;
use fandhe_workshop_web::product_rows::{item_rows, path_depth, read_cell};

fn ir_of(dir: &Path) -> Ir {
    let bytes = compile_dir(dir).unwrap_or_else(|d| panic!("compile: {} 件の診断", d.len()));
    load_ir(&bytes).expect("load_ir")
}

fn approve(h: &mut EngineHost) {
    h.update(EngineHost::decode_action("decide", "approve").unwrap());
    let mut guard = 0;
    loop {
        h.update(HostAction::NextStep);
        let Some(addr) = h.next_tick() else { break };
        h.update(HostAction::Engine(Op::Tick(addr)));
        guard += 1;
        assert!(guard < 50, "進行が終わらない");
    }
}

/// 親の `section`（`part-artifact-view`）の html。
fn artifact_section(h: &EngineHost) -> String {
    let html = render_component_html(h);
    let start = html
        .find("<section data-testid=\"part-artifact-view\"")
        .expect("section の開始");
    let rest = &html[start..];
    let end = rest.find("</section>").expect("section の終了") + "</section>".len();
    rest[..end].to_owned()
}

fn kind_name(k: ViewKind) -> &'static str {
    k.as_str()
}

/// 7 種それぞれの、入った直後・1 回目の承認の後・2 回目の承認の後の html を `\n--- t<n> ---\n` でつないだもの。
fn actual_for(kind: ViewKind) -> String {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/product_view_pack");
    let ir = ir_of(&dir);
    let node = ir.starts[0].node.clone();
    let mut h =
        EngineHost::with_session(Session::entered_at(ir, &node), standard_registry()).unwrap();
    let mut out = String::new();
    for t in 0..3 {
        if t > 0 {
            approve(&mut h);
        }
        // Step の移動で選択は先頭のビューに戻るため、撮る前に毎回選び直す。
        h.update(HostAction::SelectView(kind));
        out.push_str(&format!("--- t{t} ---\n{}\n", artifact_section(&h)));
    }
    out
}

fn expected_path(kind: ViewKind) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data/product_view_html")
        .join(format!("{}.html", kind_name(kind)))
}

#[test]
fn seven_kinds_html_matches_expected() {
    let print = std::env::var("PRODUCT_VIEW_PRINT").is_ok();
    for kind in ViewKind::ALL {
        let actual = actual_for(kind);
        if print {
            println!("@@@ {}\n{actual}", kind_name(kind));
            continue;
        }
        let expected = fs::read_to_string(expected_path(kind)).unwrap_or_default();
        assert_eq!(
            actual.trim_end_matches('\n'),
            expected.trim_end_matches('\n'),
            "{} の html が期待値と違う",
            kind_name(kind)
        );
    }
}

fn marks_match(world: &World, marks: &[Mark]) -> (usize, usize, usize) {
    let ar = artifact_rows(world, marks);
    let rows = item_rows(world, &ar, |_| RowKind::Task).unwrap();
    assert_eq!(rows.len(), ar.len());
    let (mut add, mut change, mut none) = (0, 0, 0);
    for (row, (path, mark)) in rows.iter().zip(ar.iter()) {
        assert_eq!(row.id().as_str(), path.as_str());
        assert_eq!(row.shown(Phase::After).unwrap().mark, *mark, "{path}");
        match mark {
            Some(ChangeMark::Add) => add += 1,
            Some(ChangeMark::Change) => change += 1,
            Some(_) => {}
            None => none += 1,
        }
    }
    (add, change, none)
}

fn check_host(h: &EngineHost, total: &mut (usize, usize, usize)) {
    let m = h.model();
    let t = marks_match(m.world(), m.projection().marks());
    total.0 += t.0;
    total.1 += t.1;
    total.2 += t.2;
}

#[test]
fn journey_marks_match_artifact_rows() {
    let mut total = (0, 0, 0);
    let mut h = ch0_3_journey::page();
    check_host(&h, &mut total);
    for (mv, _, _, _) in ch0_3_journey::journey() {
        mv.apply(&mut h);
        ch0_3_journey::settle(&mut h);
        check_host(&h, &mut total);
    }
    let mut h = ch4_9_journey::page();
    check_host(&h, &mut total);
    for (mv, _, _, _) in ch4_9_journey::journey() {
        mv.apply(&mut h);
        ch4_9_journey::settle(&mut h);
        check_host(&h, &mut total);
    }
    assert!(total.0 > 0 && total.2 > 0, "{total:?}");
}

/// 試験の設定の教材（ch0_3）のカードが、題を経路で、状態を語彙外の印「◇」で出さない（#2519）。
/// 判定の範囲: 通しの各時点で左がカードのビューのとき。限界: 文字の読みやすさは見ない。
#[test]
fn ch0_3_cards_show_title_and_vocab_state() {
    const CARD_STATES: [&str; 4] = ["draft", "open", "merged", "closed"];
    let check = |h: &EngineHost, at: &str| {
        let m = h.model();
        if m.selected_view() != ViewKind::CardList {
            return 0;
        }
        let html = artifact_section(h);
        assert!(!html.contains("◇"), "{at}: 語彙外の印が出た\n{html}");
        let mut cards = 0;
        for (path, _) in artifact_rows(m.world(), m.projection().marks()) {
            let cell = read_cell(&path, m.world().get(&path));
            assert_ne!(cell.label, path, "{at}: {path} の題が経路のまま");
            assert!(
                CARD_STATES.contains(&cell.state.as_str()),
                "{at}: {path} の状態 {}",
                cell.state
            );
            cards += 1;
        }
        cards
    };
    let mut h = ch0_3_journey::page();
    let mut seen = check(&h, "開始");
    for (i, (mv, _, _, _)) in ch0_3_journey::journey().into_iter().enumerate() {
        mv.apply(&mut h);
        ch0_3_journey::settle(&mut h);
        seen += check(&h, &format!("{} 手目の後", i + 1));
    }
    assert!(seen > 0, "カードを 1 枚も見ていない");
}

#[test]
fn read_cell_rules() {
    assert_eq!(path_depth("a"), 0);
    assert_eq!(path_depth("a/b/c"), 2);
    assert_eq!(path_depth(&"/".repeat(300)), 255);
    let c = read_cell("a/b", None);
    assert_eq!(c.label, "a/b");
    assert!(c.detail.is_empty() && c.state.is_empty() && c.tags.is_empty());
}

/// 退避の経路（`path_rows`）に入る状態。世界状態に空の経路 `""` の行があると `item_rows` が `Err` になり、
/// 各ビューの `product_items` が退避する。空の経路は教材の効果では作れないため、ログに `changed` を置いた
/// 状態を `Session::from_state` に渡して作る（本体の挙動は変えない）。
fn fallback_host(kind: ViewKind) -> EngineHost {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/product_view_pack");
    let ir = ir_of(&dir);
    let node = ir.starts[0].node.clone();
    let mut state = serde_json::to_value(Session::entered_at(ir.clone(), &node).state()).unwrap();
    let step = node.clone();
    let log: Vec<serde_json::Value> = ["", "notes/a"]
        .iter()
        .map(|path| {
            serde_json::json!({"changed": {
                "at": {"generation": 1, "step": step},
                "path": path,
                "before": null,
                "after": {"fixture": null, "attrs": {}},
                "cause": "input",
            }})
        })
        .collect();
    state["log"] = serde_json::Value::Array(log);
    let state = serde_json::from_value(state).unwrap();
    let mut h =
        EngineHost::with_session(Session::from_state(ir, state), standard_registry()).unwrap();
    h.update(HostAction::SelectView(kind));
    h
}

/// 退避の経路の行も、宣言 ID の宛先を持つ行には指せる属性 4 つが付く（`target.as_ref()` の欠落を検出する）。
/// 退避の形は本線の部品と違い、`data-kind` が無く子が経路の `span` 1 つだけになる。文書は退避しないので対象外。
/// 空の経路の行は `RowId` にできず宛先が無いので、表示だけで 4 属性を持たない。期待値は手で数えた件数。
#[test]
fn fallback_rows_carry_pointing_attributes() {
    let kinds = [
        ViewKind::FileTree,
        ViewKind::CardList,
        ViewKind::CheckList,
        ViewKind::Diff,
        ViewKind::TaskTree,
        ViewKind::AppDemo,
    ];
    for kind in kinds {
        let h = fallback_host(kind);
        let html = artifact_section(&h);
        let at = html
            .find(&format!("data-view=\"{}\"", kind_name(kind)))
            .unwrap();
        let open = html[..at].rfind("<ul").unwrap();
        let close = at + html[at..].find("</ul>").unwrap();
        let body = &html[open..close];
        let name = kind_name(kind);
        assert_eq!(body.matches("data-path=").count(), 2, "{name}");
        assert_eq!(body.matches("data-kind=").count(), 0, "{name}: 退避の形");
        assert_eq!(body.matches("data-path=\"\"").count(), 1, "{name}");
        assert_eq!(body.matches("data-row=\"notes/a\"").count(), 1, "{name}");
        assert_eq!(body.matches("data-row=").count(), 1, "{name}");
        assert_eq!(body.matches("data-action=\"ui\"").count(), 1, "{name}");
        assert_eq!(body.matches("data-payload=").count(), 1, "{name}");
        assert_eq!(body.matches("tabindex=\"0\"").count(), 1, "{name}");
    }
}

#[test]
fn item_rows_synthetic_removed_row() {
    let rows = item_rows(
        &World::new(),
        &[("gone/x".to_owned(), Some(ChangeMark::Remove))],
        |_| RowKind::Task,
    )
    .unwrap();
    assert_eq!(rows.len(), 1);
    let row = &rows[0];
    assert_eq!(row.id().as_str(), "gone/x");
    assert_eq!(row.depth(), path_depth("gone/x"));
    assert_eq!(row.kind(), RowKind::Task);
    assert!(row.after().is_none());
    let before = row.before().unwrap();
    assert_eq!(before.label, "gone/x");
    assert!(before.detail.is_empty() && before.state.is_empty() && before.tags.is_empty());
    let after = row.shown(Phase::After).unwrap();
    assert_eq!(after.mark, Some(ChangeMark::Remove));
    assert_eq!(after.content.label, "gone/x");
    assert_eq!(row.shown(Phase::Before).unwrap().mark, None);
}

#[test]
fn item_rows_synthetic_empty_path_is_err() {
    let cases: [Vec<(String, Option<ChangeMark>)>; 4] = [
        vec![(String::new(), None)],
        vec![(String::new(), Some(ChangeMark::Add))],
        vec![(String::new(), Some(ChangeMark::Remove))],
        vec![(String::new(), None), ("notes/a".to_owned(), None)],
    ];
    for world_rows in cases {
        let err = item_rows(&World::new(), &world_rows, |_| RowKind::Task).unwrap_err();
        assert_eq!(err, DeriveError::Row(ArtifactViewError::EmptyRowId));
    }
    let dup = [("a".to_owned(), None), ("a".to_owned(), None)];
    assert_eq!(
        item_rows(&World::new(), &dup, |_| RowKind::Task).unwrap_err(),
        DeriveError::Row(ArtifactViewError::DuplicateRowId)
    );
}
