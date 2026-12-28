//! 文面の確認 `text_checks`（#2710、AUTHOR-4）の結合試験。
//!
//! 判定の範囲
//! - 結果・文面の ID・差し込みの後の文面・次の行動が期待どおりなら合格し、集計と入力の総数に数える
//! - 外れたら不合格で、FAIL の行にどの確認のどの欄かが出る。文面と入力の値は出さない
//! - 文面を確かめない書き方・読めない形は、試験を流さず `E-PARSE` にする
//!
//! 限界: 差し込みの枠は `step_title`・`remaining`・`total` だけ。枠ごとの差し込みは `text_fill.rs` が確かめる。
//! 範囲外: `guidance_checks`（`test_command.rs` が未対応のままを確かめる）。

mod common;

use std::fs;
use std::path::Path;
use std::process::Command;

use common::{copy_dir, Tmp};

/// 処理中の拒否に差し込みの枠を置いた最小の教材に、合格する模範解答と `text_checks` を足した一時パック。
fn pack(tag: &str, checks: &[String]) -> Tmp {
    let t = Tmp::new(tag);
    copy_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/min-3step-pack-b"),
        &t.0,
    );
    let ws = fs::read_to_string(t.0.join("workshop.yaml")).expect("read");
    let filled = ws
        .replace("いまは処理中です。", "「{{step_title}}」を処理中です。")
        .replace(
            "終わるまで待ちます。終わると、次の入力を受け付けます。",
            "あと {{remaining}} 回（全 {{total}} 回）で終わります。",
        );
    assert!(filled.contains("{{step_title}}") && filled.contains("{{remaining}}"));
    t.put("workshop.yaml", filled.as_bytes());
    let mut yaml = vec![
        "playthroughs:".to_string(),
        "  - id: pt-min".to_string(),
        "    end: main/st-2".to_string(),
        "    segments:".to_string(),
        "      - start: s-1".to_string(),
        "        steps:".to_string(),
        "          - {cmd: \"/make-note first-note\", expect: accepted}".to_string(),
    ];
    yaml.extend(vec![
        "          - {tick: true, expect: progress}".to_string();
        5
    ]);
    yaml.push("          - {ui: \"v-files notes/draft\", expect: achieved}".to_string());
    yaml.push("text_checks:".to_string());
    yaml.extend(checks.iter().map(|c| format!("  - {c}")));
    t.put(
        "tests/playthrough.yaml",
        (yaml.join("\n") + "\n").as_bytes(),
    );
    t
}

/// 受付の後に 1 回進めた処理中に、同じコマンドを送る確認。`want` は `input` の期待の欄。
fn busy(id: &str, want: &str) -> String {
    let cmd = "cmd: \"/make-note first-note\"";
    let pre = format!("[{{{cmd}, expect: accepted}}, {{tick: true, expect: progress}}]");
    format!("{{id: {id}, start: s-1, pre: {pre}, input: {{{cmd}, {want}}}}}")
}

fn test_out(dir: &Path) -> (Option<i32>, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_fandhe-pack"))
        .arg("test")
        .arg(dir)
        .output()
        .expect("run fandhe-pack");
    assert!(o.stderr.is_empty());
    (
        o.status.code(),
        String::from_utf8_lossy(&o.stdout).into_owned(),
    )
}

const ID: &str = "expect_rejection: rj-default-busy";
const MESSAGE: &str = "expect_message: \"「ノートを作る」を処理中です。\"";
const NEXT: &str = "expect_next_action: \"あと 4 回（全 5 回）で終わります。\"";

#[test]
fn met_text_checks_pass_and_are_counted() {
    let t = pack(
        "t2710-ok",
        &[
            busy(
                "tc-all",
                &format!("expect: \"rejected:busy\", {ID}, {MESSAGE}, {NEXT}"),
            ),
            busy("tc-one", &format!("expect: \"rejected:busy\", {NEXT}")),
        ],
    );
    let (code, out) = test_out(&t.0);
    assert_eq!(code, Some(0), "{out}");
    assert!(
        out.starts_with(
            &[
                "PASS pt-min（入力 7 件）",
                "PASS tc-all → rejected:busy",
                "PASS tc-one → rejected:busy",
                "模範解答: 1/1 完走",
                "誤入力: 0/0 が期待どおりの結果",
                "入力の総数: 13",
                "文面の確認（解説・差し込み）: 2/2 が期待どおり",
                "R-22 ",
            ]
            .join("\n")
        ),
        "{out}"
    );
    assert!(!out.contains("判定していない定義"), "{out}");
}

#[test]
fn unmet_text_checks_fail_and_name_the_field() {
    let rejected = "expect: \"rejected:busy\"";
    for (tag, check, line) in [
        (
            "t2710-ng-id",
            busy("tc", &format!("{rejected}, expect_rejection: rj-decline, {MESSAGE}")),
            "期待 text_id に対して結果は text_id_differs（expect_rejection・rj-default-busy）",
        ),
        // 差し込みの前の文面を書いても合わない。
        (
            "t2710-ng-message",
            busy("tc", &format!("{rejected}, {ID}, expect_message: \"「{{{{step_title}}}}」を処理中です。\"")),
            "期待 message に対して結果は message_differs（expect_message・rj-default-busy）",
        ),
        (
            "t2710-ng-next",
            busy("tc", &format!("{rejected}, {MESSAGE}, expect_next_action: \"SECRET\"")),
            "期待 next_action に対して結果は next_action_differs（expect_next_action・rj-default-busy）",
        ),
        // 結果の違いは、文面より先に出す。
        (
            "t2710-ng-result",
            busy("tc", "expect: \"rejected:missing_arg\", expect_message: \"SECRET\""),
            "期待 rejected:missing_arg に対して結果は rejected:busy",
        ),
        // 文面を返さない受付では、文面の期待を満たしたことにしない。
        (
            "t2710-ng-none",
            "{id: tc, start: s-1, input: {cmd: \"/make-note first-note\", expect: accepted, expect_message: \"\"}}".to_string(),
            "期待 message に対して結果は no_text（expect_message）",
        ),
    ] {
        let t = pack(tag, &[check]);
        let (code, out) = test_out(&t.0);
        assert_eq!(code, Some(1), "{out}");
        assert!(out.contains(&format!("\nFAIL tc: {line}\n")), "{tag}: {out}");
        assert!(out.contains("\n文面の確認（解説・差し込み）: 0/1 が期待どおり\n"), "{out}");
        assert!(out.contains("text_check:tc: E-PLAY-CATEGORY-MISMATCH"), "{out}");
        assert!(!out.contains("SECRET") && !out.contains("処理中です"), "{out}");
    }
}

#[test]
fn unreadable_text_checks_are_not_run() {
    for (tag, check) in [
        // 文面の期待が 1 つも無いと、確かめずに合格することになる。
        ("t2710-parse-none", busy("tc", "expect: \"rejected:busy\"")),
        (
            "t2710-parse-key",
            busy("tc", &format!("expect: \"rejected:busy\", {ID}, SECRET: 1")),
        ),
        (
            "t2710-parse-type",
            busy("tc", "expect: \"rejected:busy\", expect_message: [SECRET]"),
        ),
    ] {
        let t = pack(tag, &[check]);
        let (code, out) = test_out(&t.0);
        assert_eq!(code, Some(1), "{out}");
        assert!(out.contains("text_check:tc: E-PARSE"), "{tag}: {out}");
        assert!(!out.contains("PASS") && !out.contains("SECRET"), "{out}");
    }
}
