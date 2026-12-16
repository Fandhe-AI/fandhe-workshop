//! 押すのを待っている宛先の行の印 `data-point-target` と文字「押す行」（#2655）。
//!
//! 判定の範囲: 入力を待つ間は `input.targets` の行だけに属性と文字が 1 つずつ付き、宛先でない行は指せるまま印が無い。
//! 受け付けた後の確認を待つ間は `confirm.targets` の行に移り、確認の後（完了の表示・次の Step）と `targets` の無い
//! Step では 0 件。
//! 限界: HTML の文字列を見る。枠の色・輪の見た目と読み上げはブラウザで確かめる。処理中（`wait`）の Step は持たない。
//! 試験では `unwrap` を使ってよい。

use std::path::Path;

use fandhe_frontend_wasm_full::render_component_html;
use fandhe_workshop_core::input::Op;
use fandhe_workshop_core::{load_ir, Session};
use fandhe_workshop_pack::compile::compile_dir;
use fandhe_workshop_web::artifact_view::{PointTarget, RowId};
use fandhe_workshop_web::engine_parts::standard_registry;
use fandhe_workshop_web::host::{EngineHost, HostAction};
use fandhe_workshop_web::parts::Component;

fn host() -> EngineHost {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/point_target_pack");
    let bytes = compile_dir(&dir).unwrap_or_else(|d| panic!("compile: {} 件の診断", d.len()));
    let ir = load_ir(&bytes).unwrap();
    let id = ir.starts[0].id.clone();
    let (session, _) = Session::begun_at(ir, &id).unwrap();
    EngineHost::with_session(session, standard_registry()).unwrap()
}

/// 処理を終える。
fn settle(h: &mut EngineHost) {
    while let Some(addr) = h.next_tick() {
        h.update(HostAction::Engine(Op::Tick(addr)));
    }
}

/// 左の成果物の区画の `li` の開きタグごとに、(経路, 指せるか, 宛先の属性があるか)。
fn rows(h: &EngineHost) -> Vec<(String, bool, bool)> {
    let html = render_component_html(h);
    let start = html.find("data-testid=\"part-artifact-view\"").unwrap();
    let section = html[start..].split("</section>").next().unwrap();
    section
        .split("<li")
        .skip(1)
        .filter_map(|li| {
            let open = li.split('>').next().unwrap();
            let path = open.split("data-path=\"").nth(1)?.split('"').next()?;
            Some((
                path.to_owned(),
                open.contains("data-action=\"ui\""),
                open.contains("data-point-target=\"\""),
            ))
        })
        .collect()
}

/// 行 `path` を押して処理を終える。
fn press(h: &mut EngineHost, path: &str) {
    let payload = PointTarget::new("v-doc", RowId::new(path).unwrap())
        .unwrap()
        .encode_payload();
    h.update(EngineHost::decode_action("ui", &payload).unwrap());
    settle(h);
}

fn marks(h: &EngineHost) -> usize {
    render_component_html(h).matches(">押す行</span>").count()
}

#[test]
fn 入力を待つ間は宛先の行だけに印が付き_押した後と宛先の無い_step_では消える() {
    let mut h = host();
    assert_eq!(
        rows(&h),
        vec![
            ("doc/a.md".to_owned(), true, true),
            ("doc/b.md".to_owned(), true, false),
        ],
        "宛先の行だけに属性。宛先でない行も指せるまま"
    );
    assert_eq!(marks(&h), 1, "文字の印は宛先の行に 1 つ");

    press(&mut h, "doc/a.md");
    assert_eq!(
        rows(&h),
        vec![
            ("doc/a.md".to_owned(), true, false),
            ("doc/b.md".to_owned(), true, true),
        ],
        "確認を待つ間は confirm.targets の行に移る"
    );
    assert_eq!(marks(&h), 1);

    press(&mut h, "doc/b.md");
    assert!(
        rows(&h).iter().all(|r| !r.2),
        "確認の後は 0 件: {:?}",
        rows(&h)
    );
    assert_eq!(marks(&h), 0);

    h.update(HostAction::NextStep);
    settle(&mut h);
    let now = rows(&h);
    assert!(
        now.iter().any(|r| r.1),
        "次の Step でも行は指せる（空振りの防止）"
    );
    assert!(
        now.iter().all(|r| !r.2),
        "targets の無い Step では 0 件: {now:?}"
    );
    assert_eq!(marks(&h), 0);
}
