//! 教材テストの名前つきの前段 `pre_sets` と、誤入力の `pre_ref`（#2663）の結合試験。
//!
//! 判定の範囲: `min-3step-pack-b` の写しに台本を置き、`fandhe-pack test`・`validate` とライブラリの `run_pack` で次を確かめる。
//! - 同じ `pre_ref` を引く誤入力 2 件が、前段をくり返さずに合格する（前段が流れたことは、st-2 でしか受け付けない入力で見る）
//! - `pre_ref` と `pre` を併記すると、`pre_sets` の列の後に `pre` を流す
//! - `pre_sets` に無い名前・文字列でない `pre_ref`・併記の列でない `pre` は、読み込みの `E-PARSE` で止まり、名前を写さない
//!
//! 限界: `text_checks` の `pre_ref` は展開するが、`text_checks` 自体を `test` が判定しないため結果は見ない。
//! 試験では `unwrap` を使ってよい。

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

use common::{copy_dir, Tmp};
use fandhe_workshop_pack::play_run::{run_pack, TestOutcome};

/// st-1 から st-2 へ進める入力列（`test_entered_steps.rs` の `to_st2` と同じ）。
const TO_ST2: [&str; 7] = [
    "{cmd: \"/make-note first-note\", expect: accepted}",
    "{tick: true, expect: progress}",
    "{tick: true, expect: progress}",
    "{tick: true, expect: progress}",
    "{tick: true, expect: progress}",
    "{tick: true, expect: progress}",
    "{ui: \"v-files notes/draft\", expect: achieved}",
];

/// 模範解答（st-2 まで）と `pre_sets.to-st2` に、末尾の `error_inputs` の行を足した台本の写しを作る。
fn pack_with(tag: &str, error_inputs: &[&str]) -> Tmp {
    let t = Tmp::new(tag);
    copy_dir(
        &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/min-3step-pack-b"),
        &t.0,
    );
    let mut y = String::from(
        "playthroughs:\n  - id: pt-min\n    end: main/st-2\n    segments:\n      - start: s-1\n        steps:\n",
    );
    for s in TO_ST2 {
        y += &format!("          - {s}\n");
    }
    y += "pre_sets:\n  to-st2:\n";
    for s in TO_ST2 {
        y += &format!("    - {s}\n");
    }
    y += "error_inputs:\n";
    for l in error_inputs {
        y += &format!("{l}\n");
    }
    t.put("tests/playthrough.yaml", y.as_bytes());
    t
}

fn cli(cmd: &str, dir: &Path) -> (Option<i32>, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_fandhe-pack"))
        .arg(cmd)
        .arg(dir)
        .output()
        .unwrap();
    assert!(
        o.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&o.stderr)
    );
    (
        o.status.code(),
        String::from_utf8_lossy(&o.stdout).into_owned(),
    )
}

#[test]
fn error_inputs_share_one_named_pre() {
    let t = pack_with(
        "p2663-share",
        &[
            // st-2 の選択肢は、前段を流さず st-1 で送ると受け付けない（下の e-no-pre）。
            "  - {id: e1, start: s-1, pre_ref: to-st2, input: {choice: opt-memo, expect: accepted}}",
            "  - {id: e2, start: s-1, pre_ref: to-st2, input: {cmd: /nothing, expect: \"rejected:unknown_command\"}}",
            "  - {id: e-no-pre, start: s-1, input: {choice: opt-memo, expect: \"rejected:not_in_this_step\"}}",
        ],
    );
    let TestOutcome::Ran(rep) = run_pack(&t.0) else {
        panic!("expected Ran")
    };
    assert!(rep.all_passed(), "{rep:?}");
    let (code, out) = cli("test", &t.0);
    assert_eq!(code, Some(0), "{out}");
    assert!(out.contains("誤入力: 3/3 が期待どおりの結果"), "{out}");
}

#[test]
fn own_pre_runs_after_the_named_pre() {
    let t = pack_with(
        "p2663-append",
        &[
            "  - id: e-st3",
            "    start: s-1",
            "    pre_ref: to-st2",
            // 順が逆なら、st-1 で選択肢を送る最初の `pre` が受け付けられず不合格になる。
            "    pre: [{choice: opt-memo, expect: accepted}]",
            "    input: {choice: opt-memo, expect: \"rejected:not_in_this_step\"}",
        ],
    );
    let (code, out) = cli("test", &t.0);
    assert_eq!(code, Some(0), "{out}");
}

#[test]
fn unknown_or_non_string_pre_ref_is_a_parse_error_without_the_name() {
    let t = pack_with(
        "p2663-bad",
        &[
            "  - {id: e-unknown, start: s-1, pre_ref: secretname, input: {cmd: /nothing, expect: \"rejected:unknown_command\"}}",
            "  - {id: e-list, start: s-1, pre_ref: [to-st2], input: {cmd: /nothing, expect: \"rejected:unknown_command\"}}",
            "  - {id: e-pre, start: s-1, pre_ref: to-st2, pre: 1, input: {cmd: /nothing, expect: \"rejected:unknown_command\"}}",
        ],
    );
    for cmd in ["validate", "test"] {
        let (code, out) = cli(cmd, &t.0);
        assert_eq!(code, Some(1), "{cmd}: {out}");
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(
            lines[..3],
            [
                "tests/playthrough.yaml: error_input:e-unknown: E-PARSE: pre_ref must name an entry of pre_sets",
                "tests/playthrough.yaml: error_input:e-list: E-PARSE: pre_ref must be a string",
                "tests/playthrough.yaml: error_input:e-pre: E-PARSE: pre must be a list",
            ],
            "{cmd}: {out}"
        );
        assert!(!out.contains("secretname"), "{cmd}: {out}");
    }
}
