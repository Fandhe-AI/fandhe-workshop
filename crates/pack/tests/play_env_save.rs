//! 教材テストの台本の入力の鍵 `env: save`（実行環境の保存。#2590）の結合試験。
//!
//! 判定の範囲: `env-action-pack`（保存を待つ `st-save` → 書き出しを待つ `st-export`）の写しに台本を置き、
//! `fandhe-pack test` とライブラリの `run_pack` で次を確かめる。
//! - 保存を待つ Step で `env: save` を送ると受付（`accepted`）になり、`confirm: none` の達成で次の Step へ移る
//! - 保存を待たない Step で送ると判定が出ず（`no_judgment`）、`accepted` を期待した通しは位置つきで不合格になる
//! - 誤入力の `pre` と `input` でも同じ鍵が使える
//! - `save` 以外の値は台本の読み取りで `E-PARSE` になり、試験を流さない
//!
//! 限界: 画面の保存のボタンを押すこと（ブラウザの通し）は確かめない。保存の上限での拒否は `play_run` の単体の試験が見る。
//! 試験では `unwrap` を使ってよい。

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

use common::{copy_dir, Tmp};
use fandhe_workshop_pack::play_run::{run_pack, Failure, Observed, Report, TestOutcome};
use fandhe_workshop_pack::{DiagCode, Diagnostic};

fn env_pack(tag: &str, script: &[&str]) -> Tmp {
    let t = Tmp::new(tag);
    copy_dir(
        &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/env-action-pack"),
        &t.0,
    );
    t.put("tests/playthrough.yaml", script.join("\n").as_bytes());
    t
}

fn ran(dir: &Path) -> Report {
    match run_pack(dir) {
        TestOutcome::Ran(r) => r,
        other => panic!("expected Ran: {other:?}"),
    }
}

fn cli_test(dir: &Path) -> (Option<i32>, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_fandhe-pack"))
        .arg("test")
        .arg(dir)
        .output()
        .unwrap();
    (
        o.status.code(),
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

const SAVE_THEN_EXPORT: [&str; 13] = [
    "playthroughs:",
    "  - id: pt-save",
    "    end: main/st-export",
    "    segments:",
    "      - start: s1",
    "        steps:",
    "          - {env: save, expect: accepted}",
    "error_inputs:",
    "  - id: e-save-input",
    "    start: s1",
    "    input: {env: save, expect: accepted}",
    "  - id: e-save-pre",
    "    start: s1",
];

#[test]
fn env_save_is_accepted_on_the_step_that_waits_for_save() {
    let mut script = SAVE_THEN_EXPORT.to_vec();
    script.extend([
        "    pre:",
        "      - {env: save, expect: accepted}",
        "    input: {choice: x, expect: \"rejected:not_in_this_step\"}",
    ]);
    let t = env_pack("p2590-save", &script);
    let rep = ran(&t.0);
    assert!(rep.all_passed(), "{rep:?}");
    let pt = &rep.playthroughs[0];
    assert_eq!((pt.inputs, pt.failure.clone()), (1, None));
    // 保存の受付は `confirm: none` の達成になり、確認を省くと明示した達成として 1 件数える。
    assert_eq!(
        (
            pt.tally.explicit_skip,
            pt.tally.confirmed,
            pt.tally.unconfirmed
        ),
        (1, 0, 0)
    );
    assert!(rep.entered.contains("main/st-export"), "{:?}", rep.entered);
    let (code, out, err) = cli_test(&t.0);
    assert_eq!(code, Some(0), "{out}");
    assert!(err.is_empty(), "{err}");
    assert_eq!(out.lines().next(), Some("PASS pt-save（入力 1 件）"));
}

#[test]
fn env_save_on_a_step_not_waiting_for_save_is_no_judgment() {
    let t = env_pack(
        "p2590-save-twice",
        &[
            "playthroughs:",
            "  - id: pt-save-twice",
            "    end: main/st-end",
            "    segments:",
            "      - start: s1",
            "        steps:",
            "          - {env: save, expect: accepted}",
            "          - {env: save, expect: accepted}",
        ],
    );
    let rep = ran(&t.0);
    assert!(!rep.all_passed());
    assert_eq!(
        rep.playthroughs[0].failure,
        Some(Failure::Mismatch {
            segment: 1,
            step: 2,
            expected: "accepted".to_string(),
            observed: Observed::NoJudgment,
        })
    );
    assert_eq!(cli_test(&t.0).0, Some(1));
}

#[test]
fn env_values_other_than_save_are_parse_errors() {
    for (n, value) in ["export", "true", "\"\""].into_iter().enumerate() {
        let step = format!("          - {{env: {value}, expect: accepted}}");
        let t = env_pack(
            &format!("p2590-env-bad-{n}"),
            &[
                "playthroughs:",
                "  - id: pt-bad",
                "    end: main/st-export",
                "    segments:",
                "      - start: s1",
                "        steps:",
                &step,
            ],
        );
        let TestOutcome::NotRun { diags, .. } = run_pack(&t.0) else {
            panic!("{value}: expected NotRun");
        };
        assert_eq!(
            diags,
            vec![Diagnostic::new(
                "tests/playthrough.yaml",
                "playthrough:pt-bad",
                DiagCode::Parse,
                "playthrough: segment 1: step 1: env must be save",
            )
            .unwrap()],
            "{value}"
        );
        assert_eq!(cli_test(&t.0).0, Some(1), "{value}");
    }
}
