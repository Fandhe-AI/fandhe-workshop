//! 右のログの受付の行が、選択肢の ID でなく宣言の表示名を出すことの試験（#2515。PACK-23）。
//!
//! 判定の範囲: CH-0〜CH-3 の形の試験用 IR で模範の操作列を画面の操作（`choose`）で流し、ログの受付の行の本文が
//! (1) 入力の選択肢の表示名、(2) 確認待ちの答えの表示名、(3) 同じ ID でも Step ごとの表示名になり、ID を出さない。
//! 遷移の上限で確認待ちへ戻った後の再回答も確認の表示名で出し、書き出して開き直した後も同じ本文になる。
//! ログのある初期状態（`with_session`）から起動・復元・読み込みをしても、初期状態の分の表示名が残る（#2537）。
//! 宣言に無い ID の受付は ID のまま出す。
//! 限界: 実ブラウザの DOM は見ない。「直す」の対象はこの IR に表示名の宣言が無く ID に倒るため、範囲外。
//! `Session::from_state` だけで作ったログの受付（控えが無い）は ID に倒る（core の `Session::input_label`）。
//! 試験では `unwrap` を使ってよい。

#[path = "common/ch0_3_journey.rs"]
mod ch0_3_journey;

use std::path::PathBuf;

use ch0_3_journey::{journey, page, settle};
use fandhe_frontend_interactive::Component;
use fandhe_frontend_wasm_full::render_component_html;
use fandhe_workshop_contract::ir::{Ir, Step};
use fandhe_workshop_core::addr::StepUid;
use fandhe_workshop_core::event::Event;
use fandhe_workshop_core::input::{Input, Op};
use fandhe_workshop_core::session::SessionState;
use fandhe_workshop_core::step_status::StepStatus;
use fandhe_workshop_core::{load_ir, Session};
use fandhe_workshop_web::engine_parts::standard_registry;
use fandhe_workshop_web::history_export::ExportGate;
use fandhe_workshop_web::host::{EngineHost, HostAction, ImportOutcome};
use serde_json::json;

/// 模範の操作列の先頭 `n` 手を流したホスト。
fn played(n: usize) -> EngineHost {
    let mut h = page();
    for (mv, ..) in journey().into_iter().take(n) {
        mv.apply(&mut h);
        settle(&mut h);
    }
    h
}

/// ログの部品の範囲。
fn log(h: &EngineHost) -> String {
    let html = render_component_html(h);
    let start = html.find("data-testid=\"part-log\"").unwrap();
    let rest = &html[start..];
    rest[..rest.find("</section>").unwrap()].to_owned()
}

fn body(text: &str) -> String {
    format!("<span data-testid=\"line-body\">{text}</span>")
}

#[test]
fn 入力の選択肢と確認の答えは表示名で出し_id_を出さない() {
    // CH-0 の 7 手: 左・上（誤り）→ 右 → 行を指す → 読みました → 答えの誤り → 答えの正しい側。
    let log = log(&played(7));
    for name in ["左", "右", "読みました", "カードは 5 枚", "カードは 2 枚"] {
        assert!(log.contains(&body(name)), "{name} が無い: {log}");
    }
    for id in [
        "opt-left",
        "opt-right",
        "opt-read-a",
        "ans-a-ng",
        "ans-a-ok",
    ] {
        assert!(!log.contains(&body(id)), "ID {id} が本文に出た: {log}");
    }
}

#[test]
fn 同じ_id_は受け付けた_step_の表示名で出す() {
    // `opt-right` は st-0-1 で「右」、st-1-6 で「正しい選択肢」。右のログは画面の章の行だけを出す（#2656）ので、
    // それぞれの受付の直後に、その章のログで確かめる。
    let moves: Vec<String> = journey().iter().map(|(mv, ..)| format!("{mv:?}")).collect();
    let right = |m: &String| m == "Choose(\"opt-right\")";
    let first = moves.iter().position(right).unwrap();
    let last = moves.iter().rposition(right).unwrap();
    assert!(first < last);
    let log0 = log(&played(first + 1));
    assert!(log0.contains(&body("右")), "{log0}");
    let log1 = log(&played(last + 1));
    assert!(log1.contains(&body("正しい選択肢")), "{log1}");
    assert!(!log0.contains(&body("opt-right")) && !log1.contains(&body("opt-right")));
}

/// st-2 を「受付の `opt-memo` は『メモ』、確認の `opt-memo` は『メモが増えた』」にし、達成の次を自分へ入り続ける
/// `main/u-self` にした IR。確認への正答が遷移の上限に達し、確認待ちへ戻る。
fn limit_ir() -> Ir {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
        "../../testdata/untrusted-input-safety/test-data-addendum-3/cycle-ir/cycle-enter-self.json",
    );
    let mut ir = load_ir(&std::fs::read(p).unwrap()).unwrap();
    let n = ir.nodes.iter_mut().find(|n| n.uid == "main/st-2").unwrap();
    let mut v = serde_json::to_value(&n.step).unwrap();
    v["confirm"] = json!({ "kind": "answer", "on_wrong": "rj-decline", "options": [
        { "id": "opt-memo", "label": "メモが増えた", "correct": true },
        { "id": "opt-todo", "label": "何も変わらない", "correct": false }
    ]});
    v["next"] = json!([{ "to": "main/u-self", "when": null }]);
    n.step = serde_json::from_value::<Step>(v).unwrap();
    ir
}

fn limit_host() -> EngineHost {
    EngineHost::with_session(Session::from_state(limit_ir(), st2()), standard_registry()).unwrap()
}

/// st-2 に入った状態。
fn st2() -> SessionState {
    let uid = StepUid("main/st-2".to_owned());
    let mut state = SessionState::default();
    state.run.current = Some(uid.clone());
    state
        .run
        .slices
        .entry(uid.root())
        .or_default()
        .status
        .insert(uid, StepStatus::Entered);
    state
}

/// ログの受付の行の本文（表示名）を順に返す。
fn bodies(h: &EngineHost) -> Vec<String> {
    let log = log(h);
    log.split("<span data-testid=\"line-body\">")
        .skip(1)
        .map(|r| r[..r.find("</span>").unwrap()].to_owned())
        .collect()
}

#[test]
fn 上限で確認待ちへ戻った後の再回答は確認の表示名で出す() {
    let mut h = limit_host();
    for _ in 0..3 {
        h.update(HostAction::Engine(Op::Input(Input::Choice(
            "opt-memo".to_owned(),
        ))));
    }
    let s = h.model().session().unwrap();
    assert!(
        s.log()
            .iter()
            .any(|e| matches!(e, Event::TransitionLimitReached { .. })),
        "前提: 上限に達する"
    );
    let want = ["メモ", "メモが増えた", "メモが増えた"];
    let got = bodies(&h);
    let got: Vec<&str> = got
        .iter()
        .map(String::as_str)
        .filter(|b| want.contains(b))
        .collect();
    assert_eq!(got, want, "{}", log(&h));

    // 書き出して別のホストで開き直しても、同じ本文になる（`ops` を適用し直して作り直す）。
    let ExportGate::Ready(bytes) = h.export_live() else {
        panic!("前提: 書き出せる");
    };
    let mut opened = limit_host();
    let outcome = opened.open_history(&bytes);
    assert!(
        matches!(outcome, ImportOutcome::Open),
        "前提: 履歴が開く {outcome:?}"
    );
    assert_eq!(bodies(&opened), bodies(&h));
}

fn memo() -> Op {
    Op::Input(Input::Choice("opt-memo".to_owned()))
}

/// 受付を 1 件適用した実行環境（ログのある初期状態）から作ったホスト。試験用の画面の口（`fixture`）と同じ形。
fn preapplied_host() -> EngineHost {
    let mut s = Session::from_state(limit_ir(), st2());
    s.apply(memo());
    EngineHost::with_session(s, standard_registry()).unwrap()
}

#[test]
fn ログのある初期状態から起動しても表示名が残る() {
    let mut h = preapplied_host();
    h.boot(None);
    assert_eq!(bodies(&h), ["メモ"], "{}", log(&h));
    h.update(HostAction::Engine(memo()));
    let after = bodies(&h);
    assert_eq!(after.first().map(String::as_str), Some("メモ"));
    assert!(after.iter().any(|b| b == "メモが増えた"), "{}", log(&h));

    // 保存した履歴から復元しても、読み込んでも、初期状態の分と適用し直した分の両方が表示名で出る。
    let ExportGate::Ready(bytes) = h.export_live() else {
        panic!("前提: 書き出せる");
    };
    let mut restored = preapplied_host();
    restored.boot(Some(&bytes));
    // 復元は再読み込みの行を末尾に足す。
    assert_eq!(
        bodies(&restored)[..after.len()],
        after[..],
        "{}",
        log(&restored)
    );
    let mut opened = preapplied_host();
    opened.boot(None);
    assert!(matches!(opened.open_history(&bytes), ImportOutcome::Open));
    assert_eq!(bodies(&opened), after, "{}", log(&opened));
}

#[test]
fn 宣言に無い_id_の受付は_id_のまま出す() {
    let mut h = limit_host();
    h.update(HostAction::Engine(Op::Input(Input::Choice(
        "opt-none".to_owned(),
    ))));
    assert!(log(&h).contains(&body("opt-none")), "{}", log(&h));
}
