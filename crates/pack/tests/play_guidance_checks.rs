//! 案内レベルの確認 `guidance_checks`（#2710、AUTHOR-4）の結合試験。
//!
//! 判定の範囲
//! - 開始点の水準と、切り替えた水準で、出る本文とヒントが期待どおりなら合格し、集計に数える
//! - 外れたら不合格で、FAIL の行にどの確認のどの欄かが出る。本文のパスとヒントの ID は出さない
//! - 何も確かめない書き方・読めない形は、試験を流さず `E-PARSE` にする
//!
//! 限界: 実体は章の `main` だけ。画面に描かれた本文とヒントは見ない（`docs/known-gaps.md` の AUTHOR-7）。

mod common;

use std::fs;
use std::path::Path;
use std::process::Command;

use common::{copy_dir, Tmp};

/// st-1 に水準 B の本文と、水準 A だけのヒントを足した最小の教材に、合格する模範解答と `checks` を置いた一時パック。
fn pack(tag: &str, checks: &[&str]) -> Tmp {
    let t = Tmp::new(tag);
    copy_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/min-3step-pack-b"),
        &t.0,
    );
    let edit = |rel: &str, from: &str, to: &str| {
        let s = fs::read_to_string(t.0.join(rel)).expect("read");
        assert_eq!(s.matches(from).count(), 1, "{rel}: {from}");
        t.put(rel, s.replace(from, to).as_bytes());
    };
    let chapter = fs::read_dir(t.0.join("chapters"))
        .expect("read_dir")
        .next()
        .expect("one chapter")
        .expect("entry")
        .file_name()
        .into_string()
        .expect("utf-8");
    let body = "    body: \"st-1.md\"\n";
    edit(
        &format!("chapters/{chapter}/chapter.yaml"),
        body,
        &format!("{body}    body_levels: {{B: \"st-1.b.md\"}}\n"),
    );
    t.put(
        &format!("chapters/{chapter}/st-1.b.md"),
        "ノートを作ります。\n".as_bytes(),
    );
    let text = "    text: \"使うコマンドは make-note です。\"\n";
    edit(
        "workshop.yaml",
        text,
        &format!("{text}    levels: [\"A\"]\n"),
    );
    // 模範解答は、受付から処理の 5 段を進めて st-1 を達成し、st-2 で終わる。
    let mut steps = vec!["{cmd: \"/make-note first-note\", expect: accepted}"];
    steps.extend(["{tick: true, expect: progress}"; 5]);
    steps.push("{ui: \"v-files notes/draft\", expect: achieved}");
    let steps = steps.join(", ");
    let mut yaml = vec![
        "playthroughs:".to_string(),
        format!("  - {{id: pt-min, end: main/st-2, segments: [{{start: s-1, steps: [{steps}]}}]}}"),
        "guidance_checks:".to_string(),
    ];
    yaml.extend(checks.iter().map(|c| format!("  - {c}")));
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
fn met_guidance_checks_pass_and_are_counted() {
    let t = pack(
        "g2710-ok",
        &[
            "{id: g-a, start: s-1, step: main/st-1, expect_level: A, body: st-1.md, hints: [h-1-1, h-1-2, h-1-3]}",
            "{id: g-b, start: s-1, step: main/st-1, set_level: B, expect_level: B, body: st-1.b.md, hints: [h-1-1, h-1-3]}",
            // C の本文が無ければ B へ倒れる。
            "{id: g-c, start: s-1, step: main/st-1, set_level: C, body: st-1.b.md}",
            "{id: g-other, start: s-1, step: main/st-2, hints: [h-2-1]}",
        ],
    );
    let (code, out) = test_out(&t.0);
    assert_eq!(code, Some(0), "{out}");
    assert!(
        out.contains(
            &[
                "\nPASS g-a（案内レベル A、main/st-1）",
                "PASS g-b（案内レベル B、main/st-1）",
                "PASS g-c（案内レベル C、main/st-1）",
                "PASS g-other（案内レベル A、main/st-2）",
                "模範解答: ",
            ]
            .join("\n")
        ),
        "{out}"
    );
    assert!(
        out.contains("\n案内レベルの確認（本文・ヒント）: 4/4 が期待どおり\nR-22 "),
        "{out}"
    );
    assert!(!out.contains("判定していない定義"), "{out}");
}

#[test]
fn unmet_guidance_checks_fail_and_name_the_field() {
    let cases = [
        (
            "{id: g1, start: s-1, step: main/st-1, set_level: B, expect_level: A}",
            "期待 A に対して結果は B（expect_level・案内レベル B、main/st-1）",
        ),
        (
            "{id: g2, start: s-1, step: main/st-typo, expect_level: A}",
            "期待 step に対して結果は unknown_step（step・案内レベル A、main/st-typo）",
        ),
        // 出力へ写せない実体 ID は省く。
        (
            "{id: g3, start: s-1, step: \"a\\nPASS x\", expect_level: A}",
            "期待 step に対して結果は unknown_step（step・案内レベル A）",
        ),
        (
            "{id: g4, start: s-1, step: main/st-1, set_level: B, body: st-1.md, hints: []}",
            "期待 body に対して結果は body_differs（body・案内レベル B、main/st-1）",
        ),
        (
            "{id: g5, start: s-1, step: main/st-1, body: なし}",
            "期待 body に対して結果は body_differs（body・案内レベル A、main/st-1）",
        ),
        (
            "{id: g6, start: s-1, step: main/st-1, set_level: B, hints: [h-1-1, h-1-2, h-1-3]}",
            "期待 hints に対して結果は hints_differs（hints の 2 件目・案内レベル B、main/st-1）",
        ),
        // 足りない並びも合格にしない。
        (
            "{id: g7, start: s-1, step: main/st-1, hints: [h-1-1, h-1-2]}",
            "期待 hints に対して結果は hints_differs（hints の 3 件目・案内レベル A、main/st-1）",
        ),
        (
            "{id: g8, start: s-typo, step: main/st-1, expect_level: A}",
            "期待 begin に対して結果は unknown_start",
        ),
    ];
    let t = pack("g2710-ng", &cases.map(|(c, _)| c));
    let (code, out) = test_out(&t.0);
    assert_eq!(code, Some(1), "{out}");
    for (n, (_, line)) in cases.iter().enumerate() {
        let id = n + 1;
        assert!(out.contains(&format!("\nFAIL g{id}: {line}\n")), "{out}");
        assert!(
            out.contains(&format!(
                "guidance_check:g{id}: E-PLAY-CATEGORY-MISMATCH: guidance check result differs"
            )),
            "{out}"
        );
    }
    assert!(out.contains("\n案内レベルの確認（本文・ヒント）: 0/8 が期待どおり\n"));
    assert!(!out.contains(".md") && !out.contains("h-1-"), "{out}");
}

#[test]
fn unreadable_guidance_checks_are_not_run() {
    for (tag, check) in [
        // 期待が 1 つも無いと、確かめずに合格することになる。
        (
            "g2710-parse-none",
            "{id: g, start: s-1, step: main/st-1, set_level: B}",
        ),
        (
            "g2710-parse-key",
            "{id: g, start: s-1, step: main/st-1, expect_level: A, SECRET: 1}",
        ),
        (
            "g2710-parse-level",
            "{id: g, start: s-1, step: main/st-1, expect_level: SECRET}",
        ),
    ] {
        let t = pack(tag, &[check]);
        let (code, out) = test_out(&t.0);
        assert_eq!(code, Some(1), "{out}");
        assert!(out.contains("guidance_check:g: E-PARSE"), "{tag}: {out}");
        assert!(!out.contains("PASS") && !out.contains("SECRET"), "{out}");
    }
}
