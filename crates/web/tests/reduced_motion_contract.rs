//! 動きの抑制（`prefers-reduced-motion: reduce`）で段階の行を省くことの適合の試験（TASK-372 1/2。A11Y-11・EVT-19）。
//! 省くのは描画だけで、進行のイベント列・状態は動きを抑えない場合と同じであること、状態の語は変わらないことを確かめる。
//! 試験では `unwrap` を使ってよい。

use std::path::PathBuf;

use fandhe_frontend_core::Node;
use fandhe_frontend_interactive::Component;
use fandhe_workshop_core::addr::{Generation, StepUid, TickAddr};
use fandhe_workshop_core::input::{Input, Op};
use fandhe_workshop_core::session::SessionState;
use fandhe_workshop_core::{load_ir, Session};
use fandhe_workshop_web::engine_parts::standard_registry;
use fandhe_workshop_web::host::{EngineHost, HostAction};
use fandhe_workshop_web::log_lines::LogLine;
use fandhe_workshop_web::motion::shows_line;
use fandhe_workshop_web::run_status::run_status;
use fandhe_workshop_web::terminal_area::RunStatus;

const TOTAL_TICKS: u32 = 5;

fn begun_host(reduced: bool) -> EngineHost {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata");
    let bytes =
        std::fs::read(root.join("engine-event-consistency/test-data/min-3step.json")).unwrap();
    let sample: serde_json::Value =
        serde_json::from_slice(&std::fs::read(root.join("contract/event-sequence.json")).unwrap())
            .unwrap();
    let state: SessionState = serde_json::from_value(sample["initial"].clone()).unwrap();
    let session = Session::from_state(load_ir(&bytes).unwrap(), state);
    let mut host = EngineHost::with_session(session, standard_registry()).unwrap();
    host.set_reduced_motion(reduced);
    host
}

fn make_note() -> HostAction {
    HostAction::Engine(Op::Input(Input::Command(
        "/make-note first-note".to_owned(),
    )))
}

fn tick(index: u32) -> HostAction {
    HostAction::Engine(Op::Tick(TickAddr {
        generation: Generation(1),
        step: StepUid::parse("main/st-1").unwrap(),
        index,
        started: 0,
    }))
}

fn count_kind(n: &Node, kind: &str) -> usize {
    match n {
        Node::Element {
            attrs, children, ..
        } => {
            let own = attrs.iter().any(|(k, v)| k == "data-kind" && v == kind) as usize;
            own + children.iter().map(|c| count_kind(c, kind)).sum::<usize>()
        }
        _ => 0,
    }
}

/// 入力から最後の進行まで流し、各時点の段階の行の件数を返す。
fn run_all(host: &mut EngineHost) -> Vec<usize> {
    let mut seen = Vec::new();
    host.update(make_note());
    seen.push(count_kind(&host.view(), "progress"));
    for i in 0..TOTAL_TICKS {
        host.update(tick(i));
        seen.push(count_kind(&host.view(), "progress"));
    }
    seen
}

#[test]
fn shows_line_の表は_reduce_のとき段階だけを省く() {
    let progress = LogLine::Progress {
        stage: "s".to_owned(),
        index: 0,
        total: 5,
    };
    let others = [
        LogLine::Response {
            body: "b".to_owned(),
            next_action: None,
        },
        LogLine::Stopped,
        LogLine::Reloaded,
        LogLine::Limit { landings: 1 },
    ];
    assert!(!shows_line(true, &progress));
    assert!(shows_line(false, &progress));
    for l in &others {
        assert!(shows_line(true, l));
        assert!(shows_line(false, l));
    }
}

#[test]
fn reduce_では段階の行が_0_件で_結果の行は出る() {
    let mut host = begun_host(true);
    let seen = run_all(&mut host);
    assert!(seen.iter().all(|n| *n == 0), "{seen:?}");
    assert!(count_kind(&host.view(), "received") >= 1);
}

#[test]
fn 通常では段階の行が_5_件になる_対照() {
    let mut host = begun_host(false);
    let seen = run_all(&mut host);
    assert_eq!(seen.last(), Some(&(TOTAL_TICKS as usize)), "{seen:?}");
}

#[test]
fn reduce_でもイベント列と状態は通常と同じ() {
    let mut a = begun_host(false);
    let mut b = begun_host(true);
    run_all(&mut a);
    run_all(&mut b);
    let (sa, sb) = (a.model().session().unwrap(), b.model().session().unwrap());
    assert_eq!(format!("{:?}", sa.log()), format!("{:?}", sb.log()));
    assert_eq!(format!("{:?}", sa.state()), format!("{:?}", sb.state()));
}

#[test]
fn reduce_でも状態の語は待機中_処理中_待機中と遷移する() {
    let mut host = begun_host(true);
    assert_eq!(run_status(host.model().session()), RunStatus::Idle);
    host.update(make_note());
    assert_eq!(run_status(host.model().session()), RunStatus::Busy);
    for i in 0..TOTAL_TICKS {
        host.update(tick(i));
    }
    assert_eq!(run_status(host.model().session()), RunStatus::Idle);
}

// 静的な CSS の検査。ブラウザ試験（tools/browser/reduced-motion.test.mjs）と同じ判定を native でも持つのは、
// 変異注入（A11Y11-2・A11Y11-3）がブラウザなしで検出できるようにするため（A11Y-11。TASK-372 2/2）。
// コメントを除き小文字にしてから、`keyframes`（前置き付きを含む）と `animation`・`transition` 系のプロパティ名を数える。
fn motion_declarations(css: &str) -> usize {
    let mut plain = String::new();
    let mut rest = css;
    while let Some(start) = rest.find("/*") {
        plain.push_str(&rest[..start]);
        rest = match rest[start..].find("*/") {
            Some(end) => &rest[start + end + 2..],
            None => "",
        };
    }
    plain.push_str(rest);
    let lower = plain.to_lowercase();
    let keyframes = lower.matches("keyframes").count();
    let props = lower
        .split(['{', '}', ';'])
        .map(|d| {
            d.trim()
                .trim_start_matches("-webkit-")
                .trim_start_matches("-moz-")
        })
        .filter(|d| {
            let name = d.split(':').next().unwrap_or("").trim();
            d.contains(':') && (name.starts_with("animation") || name.starts_with("transition"))
        })
        .count();
    keyframes + props
}

#[test]
fn app_css_には動きの宣言が_0_件() {
    let css = include_str!("../static/app.css");
    assert_eq!(motion_declarations(css), 0);
}

#[test]
fn 動きの宣言の検出は注入を見つける_自己確認() {
    assert_eq!(
        motion_declarations("/* transition: x 1s; */ .a { color: red; }"),
        0
    );
    assert_eq!(motion_declarations(".a { transition: opacity 0.2s; }"), 1);
    assert_eq!(motion_declarations(".a { -webkit-animation-name: x; }"), 1);
    assert_eq!(motion_declarations("@keyframes k { from { top: 0; } }"), 1);
    assert_eq!(
        motion_declarations("@media (x) { .a { animation: k 1s; } }"),
        1
    );
}

/// 動きの設定の問い合わせ（`matchMedia` に渡す式の中の語）。
const MOTION_QUERY: &str = "prefers-reduced-motion";

/// 幅の問い合わせの呼び出しの形（#2214。変化に追随するのが決定で、A11Y-12 の対象外）。`app.js` の書き方と完全一致させる。
const WIDE_QUERY_CALL: &str = "matchMedia(\"(min-width: 960px)\")";

/// `app.js` が動きの設定を読み込み時に 1 回だけ読む形を損なう記述の一覧（A11Y-12・D-82。既知の不足 H-12）。
/// 動きの設定の問い合わせ（[`MOTION_QUERY`]）が 1 回でなければ、またはそれと同じ行の `change` の購読・`addListener(`・
/// `onchange` があれば、開いたままの切り替えに追随しうるため数える。ブラウザ試験
/// （`reduced-motion-st15.test.mjs` の E）が実際の画面で確かめる内容の、ソース側の固定である。
/// 別の問い合わせ（幅 960px 以上か。#2214。変化に追随するのが決定）の `matchMedia` と `change` の購読は数えない。
fn follow_up_hazards(js: &str) -> Vec<String> {
    let mut found = Vec::new();
    let calls = js.matches(MOTION_QUERY).count();
    if calls != 1 {
        found.push(format!("{MOTION_QUERY} の出現が {calls} 回（1 回のはず）"));
    }
    // 呼び出しの単位でも数える。問い合わせの式を定数に置いて `matchMedia` を 2 回呼ぶ形も、幅の問い合わせ
    // （[`WIDE_QUERY_CALL`]）を除いた `matchMedia` の呼び出しが 1 回でないことで見つける。
    let other_calls = js.matches("matchMedia").count() - js.matches(WIDE_QUERY_CALL).count();
    if other_calls != 1 {
        found.push(format!(
            "幅の問い合わせを除いた matchMedia の呼び出しが {other_calls} 回（1 回のはず）"
        ));
    }
    for needle in [".addListener(", "onchange", "MediaQueryListEvent"] {
        if js.contains(needle) {
            found.push(format!("change の購読: {needle}"));
        }
    }
    // 同じ行で動きの設定と change を扱う購読。ファイル入力の change（document の購読）・幅の購読とは区別する。
    // 変数へ受けてから別の行で購読する書き方は検出できない（近似。ブラウザ試験の E が実際の挙動で補う）。
    // 式を定数に分けると購読の行に MOTION_QUERY が出ないため、幅の問い合わせの行を除いた matchMedia と change の同居も数える。
    for line in js.lines() {
        if line.contains(MOTION_QUERY) && line.contains("change") {
            found.push(format!("動きの設定と change が同じ行: {}", line.trim()));
        } else if line.contains("matchMedia")
            && !line.contains(WIDE_QUERY_CALL)
            && line.contains("change")
        {
            found.push(format!("matchMedia と change が同じ行: {}", line.trim()));
        }
    }
    found
}

#[test]
fn app_js_は動きの設定を読み込み時に_1_回だけ読み変化に追随しない() {
    let js = include_str!("../static/app.js");
    assert_eq!(follow_up_hazards(js), Vec::<String>::new());
    let read = js.find(MOTION_QUERY).expect("動きの設定の読み取りがある");
    let mount = js
        .find("mount_app(\"app\"")
        .expect("mount_app の呼び出しがある");
    assert!(read < mount, "設定の読み取りは mount_app の呼び出しより前");
}

#[test]
fn 追随の検出は注入を見つける_自己確認() {
    assert_eq!(
        follow_up_hazards("const a = 1;").len(),
        2,
        "出現も呼び出しも 0 回"
    );
    let once = "const m = window.matchMedia('(prefers-reduced-motion: reduce)');";
    assert!(follow_up_hazards(once).is_empty());
    let sub = "const m = window.matchMedia('(prefers-reduced-motion: reduce)'); m.addEventListener(\"change\", f);\ndocument.addEventListener(\"change\", g);";
    assert_eq!(follow_up_hazards(sub).len(), 1);
    assert_eq!(
        follow_up_hazards(
            "matchMedia('(prefers-reduced-motion: reduce)').addListener(f);\nm.onchange = f;"
        )
        .len(),
        2
    );
    assert_eq!(
        follow_up_hazards(
            "matchMedia('(prefers-reduced-motion: reduce)'); matchMedia('(prefers-reduced-motion: no-preference)');"
        )
        .len(),
        2
    );
    // 式を定数に置いて 2 回呼ぶ形（出現の数では 1 回に見える）も、呼び出しの数で見つける。
    let shared = "const Q = '(prefers-reduced-motion: reduce)';\nconst a = window.matchMedia(Q);\nconst b = window.matchMedia(Q);";
    assert_eq!(follow_up_hazards(shared).len(), 1);
    // 式を定数に分け、同じ行で読んで購読する形も見つける。
    let split = "const Q = '(prefers-reduced-motion: reduce)';\nconst m = window.matchMedia(Q); m.addEventListener(\"change\", f);";
    assert_eq!(follow_up_hazards(split).len(), 1);
    // 幅の問い合わせ（#2214）は別の行で変化を購読しても数えない。
    let wide = format!("{once}\nconst w = window.matchMedia(\"(min-width: 960px)\");\nw.addEventListener(\"change\", (ev) => set_wide(ev.matches));");
    assert!(follow_up_hazards(&wide).is_empty());
}

/// 教材内に動きの設定は置かない（A11Y-12・D-82）。IR に動きの欄を足すと、旧いエンジンが読めない未来の IR（`?fixture=future-ir-field`）
/// と同じ未知の欄の拒否に乗って読み込みが断られる。新しい拒否の経路は足していない。対照は元の IR が読めること。
#[test]
fn ir_に動きの欄を足すと読み込みが断られる() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/engine-event-consistency/test-data/min-3step.json");
    let base: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let encode = |v: &serde_json::Value| serde_json::to_vec(v).unwrap();
    assert!(load_ir(&encode(&base)).is_ok(), "対照の IR は読める");

    let mut on_pack = base.clone();
    on_pack["pack"]["reduced_motion"] = serde_json::json!(true);
    let mut on_pack_str = base.clone();
    on_pack_str["pack"]["motion"] = serde_json::json!("reduce");
    let mut on_step = base.clone();
    on_step["nodes"][0]["step"]["motion"] = serde_json::json!("reduce");
    for (place, v) in [
        ("pack.reduced_motion", on_pack),
        ("pack.motion", on_pack_str),
        ("step.motion", on_step),
    ] {
        assert!(load_ir(&encode(&v)).is_err(), "{place} が拒否されない");
    }
}
