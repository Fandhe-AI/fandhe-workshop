//! 模範解答の `asserts` で「Step の実体が達成」を名指しする確かめ（#2709、AUTHOR-4）の結合試験。
//!
//! 判定の範囲
//! - 満たす台本は合格。満たさない台本は不合格で、FAIL の行に外れた確かめの位置と実体 ID が出る
//! - 教材に無い実体・判定しない条件・読めない形は合格にしない
//!
//! 限界: 実体は章の `main` だけ。モジュールの実体の状態の持ち主は core の試験が確かめる。
//! 範囲外: `text_checks`（`play_text_checks.rs`）・`guidance_checks`（`test_command.rs` が未対応のままを確かめる）。

mod common;

use std::path::Path;
use std::process::Command;

use common::{copy_dir, Tmp};

use fandhe_workshop_pack::play_run::{run_pack, TestOutcome};
use fandhe_workshop_pack::play_script::Unsupported;

const ST1: &str = "{scope: main, cond: {step: {step: st-1, state: achieved}}, expect: true}";
const ST2_NOT: &str = "{scope: main, cond: {step: {step: st-2, state: achieved}}, expect: false}";

/// 最小の教材の st-1 を達成して st-2 で終わる模範解答に、`asserts` を足した一時パック。
fn pack(tag: &str, asserts: &str) -> Tmp {
    let t = Tmp::new(tag);
    copy_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/min-3step-pack-b"),
        &t.0,
    );
    let mut yaml = vec![
        "playthroughs:".to_string(),
        "  - id: pt-min".to_string(),
        "    end: main/st-2".to_string(),
        format!("    asserts: {asserts}"),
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
    t.put(
        "tests/playthrough.yaml",
        (yaml.join("\n") + "\n").as_bytes(),
    );
    t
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

#[test]
fn met_asserts_pass() {
    for (tag, asserts) in [
        ("a2709-ok", format!("[{ST1}, {ST2_NOT}]")),
        ("a2709-empty", "[]".to_string()),
    ] {
        let t = pack(tag, &asserts);
        let (code, out) = test_out(&t.0);
        assert_eq!(code, Some(0), "{out}");
        assert!(out.starts_with("PASS pt-min（入力 7 件）\n"), "{out}");
        assert!(!out.contains("判定していない定義"), "{out}");
    }
}

#[test]
fn unmet_asserts_fail_and_name_the_step() {
    let step = |s: &str, e: bool| {
        format!("{{scope: main, cond: {{step: {{step: {s}, state: achieved}}}}, expect: {e}}}")
    };
    for (tag, second, line) in [
        (
            "a2709-ng-true",
            step("st-2", true),
            "期待 achieved に対して結果は not_achieved（asserts の 2 件目・main/st-2）",
        ),
        (
            "a2709-ng-false",
            step("st-1", false),
            "期待 not_achieved に対して結果は achieved（asserts の 2 件目・main/st-1）",
        ),
        // 教材に無い実体は、達成でないことを期待していても合格にしない。
        (
            "a2709-ng-unknown",
            step("st-typo", false),
            "期待 not_achieved に対して結果は unknown_step（asserts の 2 件目・main/st-typo）",
        ),
        // 出力へ写せない名前は位置だけを出す。
        (
            "a2709-ng-unsafe",
            step("\"a\\nPASS x\"", true),
            "期待 achieved に対して結果は unknown_step（asserts の 2 件目）",
        ),
    ] {
        let t = pack(tag, &format!("[{ST1}, {second}]"));
        let (code, out) = test_out(&t.0);
        assert_eq!(code, Some(1), "{out}");
        assert!(
            out.starts_with(&format!("FAIL pt-min: {line}\n模範解答: 0/1 完走\n")),
            "{out}"
        );
        assert!(
            out.contains("playthrough:pt-min: E-PLAY-INCOMPLETE"),
            "{out}"
        );
    }
}

#[test]
fn unjudged_or_unreadable_asserts_never_pass() {
    // 語彙にはあるが判定しない条件。判定できる確かめが満たされていても合格にしない。
    let t = pack(
        "a2709-unjudged",
        &format!("[{ST1}, {{scope: main, cond: {{world_has: notes/draft}}, expect: true}}]"),
    );
    let (code, out) = test_out(&t.0);
    assert_eq!(code, Some(1));
    assert!(out.contains("\n判定していない定義: asserts（"), "{out}");
    match run_pack(&t.0) {
        TestOutcome::Ran(r) => assert_eq!(r.unsupported, vec![Unsupported::Asserts]),
        other => panic!("expected Ran: {other:?}"),
    }
    // 読めない形は試験を流さない。
    let t = pack("a2709-parse", "[main/st-1]");
    let (code, out) = test_out(&t.0);
    assert_eq!(code, Some(1));
    assert!(
        out.contains("playthrough:pt-min: E-PARSE: playthrough: assert 1: must be a table"),
        "{out}"
    );
    assert!(matches!(run_pack(&t.0), TestOutcome::NotRun { .. }));
}
