//! ビューの `root`（経路の接頭辞）で左の成果物の行を絞ることの契約（PACK-55・D-153）。
//!
//! - 判定の範囲: 選ばれた種類のビューの `root` の下の行だけが出ること、引くビューの解決（Step の宣言 → `views` の
//!   ID の辞書順でその種類の最初 → 無ければ絞らない）、`root` を省いた・読めない宣言では今の表示のままであること
//! - 限界: 行の中身・印・指せるかは各ビューの試験（`*_product.rs`）が見る。復習画面は `review_screen_host.rs`
//! - 範囲外: 教材の検査（`E-PARSE`・`E-VIEW-ROOT-TARGET`）とブラウザでの見た目
//!
//! IR は `min-3step.json` にビューと各 Step の宣言を足し、契約の試料の操作列と選択 1 回で世界状態に 2 行を作る。試験では `unwrap` を使ってよい。

use std::path::PathBuf;

use fandhe_frontend_wasm_full::render_component_html;
use fandhe_workshop_core::input::Op;
use fandhe_workshop_core::session::SessionState;
use fandhe_workshop_core::{load_ir, Session};
use fandhe_workshop_web::artifact_view::ViewKind;
use fandhe_workshop_web::engine_parts::standard_registry;
use fandhe_workshop_web::host::{EngineHost, HostAction};
use fandhe_workshop_web::parts::Component;
use serde_json::{json, Value};

const NOTE: &str = "notes/draft";
const CARD: &str = "board/c1";

fn testdata(rel: &str) -> Vec<u8> {
    std::fs::read(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../testdata")
            .join(rel),
    )
    .unwrap()
}

/// `views` を差し替え、`main/st-1` に `[v-b, v-c, v-a]`、`main/st-2` に `[v-z]` を宣言させ、`main/st-3` は宣言なし。
fn host_with(views: Value) -> EngineHost {
    let mut v: Value = serde_json::from_slice(&testdata(
        "engine-event-consistency/test-data/min-3step.json",
    ))
    .unwrap();
    v["views"] = views;
    let decl = [
        ("main/st-1", json!(["v-b", "v-c", "v-a"])),
        ("main/st-2", json!(["v-z"])),
        ("main/st-3", json!([])),
    ];
    for node in v["nodes"].as_array_mut().unwrap() {
        for (uid, views) in &decl {
            if node["uid"] == *uid {
                node["step"]["views"] = views.clone();
            }
        }
    }
    // `main/st-2` の `opt-memo` の規則が `board/c1` も置くようにする（処理中の進行が無く、tick を要らない）。
    v["nodes"][1]["step"]["rules"][0]["outcome"]["effects"]
        .as_array_mut()
        .unwrap()
        .push(json!({"put": {"path": CARD, "fixture": null, "attrs": {"title": "カード"}}}));
    let ir = load_ir(&serde_json::to_vec(&v).unwrap()).unwrap();
    let sample: Value = serde_json::from_slice(&testdata("contract/event-sequence.json")).unwrap();
    let state: SessionState = serde_json::from_value(sample["initial"].clone()).unwrap();
    let mut host =
        EngineHost::with_session(Session::from_state(ir, state), standard_registry()).unwrap();
    // 契約の試料の操作列で `notes/draft` を作り、`main/st-2` で `board/c1` を足してから `main/st-1` に戻る。
    let mut ops: Vec<Value> = sample["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["op"].clone())
        .collect();
    ops.extend([
        json!({"control": {"go_to": "main/st-2"}}),
        json!({"input": {"choice": "opt-memo"}}),
        json!({"control": {"go_to": "main/st-1"}}),
    ]);
    for op in ops {
        // 達成の後の「次へ」の待ちは入力を受けないので、先に解く。
        host.update(HostAction::NextStep);
        let op: Op = serde_json::from_value(op).unwrap();
        host.update(HostAction::Engine(op));
    }
    host.update(HostAction::NextStep);
    assert_eq!(
        host.model().world().keys().collect::<Vec<_>>(),
        [CARD, NOTE]
    );
    host
}

fn rooted() -> Value {
    json!({
        "v-a": {"kind": "file_tree", "root": "notes/"},
        "v-b": {"kind": "diff", "root": "board/"},
        "v-c": {"kind": "card_list", "root": "board/"},
        "v-z": {"kind": "file_tree", "root": "board/"},
    })
}

fn go(host: &mut EngineHost, uid: &str) {
    let op: Op = serde_json::from_value(json!({"control": {"go_to": uid}})).unwrap();
    host.update(HostAction::Engine(op));
}

/// 選ばれたビューの list に出た行の経路（出た順）。
fn shown_paths(host: &EngineHost, kind: ViewKind) -> Vec<String> {
    let html = render_component_html(host);
    let needle = format!("data-view=\"{}\"", kind.as_str());
    let at = html.find(&needle).unwrap();
    let end = at + html[at..].find('>').unwrap();
    // カードの中のタグ一覧も `<ul>` なので、入れ子の深さを数えて親の list の閉じタグまでを切る。
    let rest = &html[end + 1..];
    let (mut depth, mut i) = (1usize, 0usize);
    while depth > 0 {
        let open = rest[i..].find("<ul").map(|p| i + p);
        let close = i + rest[i..].find("</ul>").unwrap();
        match open {
            Some(o) if o < close => (depth, i) = (depth + 1, o + 3),
            _ => (depth, i) = (depth - 1, close + 5),
        }
    }
    let body = &rest[..i];
    body.split("data-path=\"")
        .skip(1)
        .map(|s| s.split('"').next().unwrap().to_owned())
        .collect()
}

fn both() -> Vec<String> {
    vec![CARD.to_owned(), NOTE.to_owned()]
}

#[test]
fn 選んだ種類のビューの_root_の下の行だけが出て_その種類のビューが無ければ全行を出す() {
    let mut host = host_with(rooted());
    assert_eq!(shown_paths(&host, ViewKind::Diff), [CARD]);
    host.update(HostAction::SelectView(ViewKind::FileTree));
    assert_eq!(shown_paths(&host, ViewKind::FileTree), [NOTE]);
    host.update(HostAction::SelectView(ViewKind::CardList));
    assert_eq!(shown_paths(&host, ViewKind::CardList), [CARD]);
    // 宣言にも `views` にも無い種類は絞らない。
    host.update(HostAction::SelectView(ViewKind::TaskTree));
    assert_eq!(shown_paths(&host, ViewKind::TaskTree), both());
}

#[test]
fn step_の宣言が辞書順より先で_宣言が無ければ辞書順でその種類の最初のビューを引く() {
    let mut host = host_with(rooted());
    go(&mut host, "main/st-2");
    assert_eq!(
        shown_paths(&host, ViewKind::FileTree),
        [CARD],
        "宣言した v-z が辞書順で先の v-a に勝つ"
    );
    go(&mut host, "main/st-3");
    assert_eq!(
        shown_paths(&host, ViewKind::FileTree),
        [NOTE],
        "宣言が無ければ辞書順で file_tree の最初の v-a"
    );
}

#[test]
fn root_を省いた教材と読めない_root_は今の表示のままである() {
    let plain = json!({
        "v-a": {"kind": "file_tree"},
        "v-b": {"kind": "diff"},
        "v-c": {"kind": "card_list"},
        "v-z": {"kind": "file_tree"},
    });
    let mut base = host_with(plain.clone());
    for kind in [ViewKind::FileTree, ViewKind::Diff, ViewKind::CardList] {
        base.update(HostAction::SelectView(kind));
        assert_eq!(shown_paths(&base, kind), both(), "{kind:?}");
    }
    let want: Vec<String> = ViewKind::ALL
        .into_iter()
        .map(|kind| {
            base.update(HostAction::SelectView(kind));
            render_component_html(&base)
        })
        .collect();
    for bad in [
        json!(""),
        json!("/notes/"),
        json!("notes"),
        json!(3),
        json!(null),
    ] {
        let mut views = plain.clone();
        for id in ["v-a", "v-b", "v-c", "v-z"] {
            views[id]["root"] = bad.clone();
        }
        let mut host = host_with(views);
        for (kind, want) in ViewKind::ALL.into_iter().zip(&want) {
            host.update(HostAction::SelectView(kind));
            assert_eq!(&render_component_html(&host), want, "{bad} {kind:?}");
        }
    }
}
