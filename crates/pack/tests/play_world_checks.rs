//! 教材テストの通しの途中で世界状態（行の有無・属性）を確かめる `world:` の欄（#2562）の結合試験。
//!
//! 確かめること（#2562 の完了の条件）
//! - 入力の後に、行の有無（`has`・`lacks`）と属性の値（`attrs`）を確かめられ、合っていれば合格のまま
//! - 外れたら不合格になり、FAIL の行に区間と入力の番号と、外れた確かめの種類と位置が出る。経路・値は写さない
//! - 誤入力の `pre` の入力にも書け、外れたら `事前の入力 M` の注記になる
//!
//! 範囲外: 画面の表示。判定は core の条件の評価（`world_has`・`world_attr`）に任せ、ここでは再検証しない。

mod common;

use std::path::Path;
use std::process::Command;

use common::{copy_dir, Tmp};

use fandhe_workshop_pack::play_run::{run_pack, Failure, Report, TestOutcome};
use fandhe_workshop_pack::play_script::WorldCheckKind;

/// 最小の教材（`/make-note` で `notes/draft` を `state: created` で置き、進行で `saved` まで進む）に、
/// 1 つ目の入力の `world` と 誤入力の `pre` の `world` を差し込んだ一時パック。
fn pack(tag: &str, first: &str, pre: &str) -> Tmp {
    let t = Tmp::new(tag);
    copy_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/min-3step-pack-b"),
        &t.0,
    );
    let first =
        format!("          - {{cmd: \"/make-note first-note\", expect: accepted, world: {first}}}");
    let pre = format!("      - {{cmd: \"/make-note first-note\", expect: accepted, world: {pre}}}");
    let tick = "          - {tick: true, expect: progress}";
    let last = "          - {ui: \"v-files notes/draft\", expect: achieved, world: {attrs: [{path: notes/draft, attr: state, eq: saved}]}}";
    let yaml = [
        "playthroughs:",
        "  - id: pt-min",
        "    end: main/st-2",
        "    segments:",
        "      - start: s-1",
        "        steps:",
        &first,
        tick,
        tick,
        tick,
        tick,
        tick,
        last,
        "error_inputs:",
        "  - id: e-busy",
        "    start: s-1",
        "    pre:",
        &pre,
        "    input: {cmd: \"/make-note again\", expect: \"rejected:busy\"}",
    ]
    .join("\n");
    t.put("tests/playthrough.yaml", yaml.as_bytes());
    t
}

fn ran(dir: &Path) -> Report {
    match run_pack(dir) {
        TestOutcome::Ran(r) => r,
        other => panic!("expected Ran: {other:?}"),
    }
}

fn test_out(dir: &Path) -> (Option<i32>, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_fandhe-pack"))
        .arg("test")
        .arg(dir)
        .output()
        .expect("run fandhe-pack");
    (
        o.status.code(),
        String::from_utf8_lossy(&o.stdout).into_owned(),
    )
}

const OK: &str =
    "{has: [notes/draft], lacks: [notes/other], attrs: [{path: notes/draft, attr: state, eq: created}]}";

#[test]
fn issue2562_matching_world_checks_pass() {
    let t = pack("w2562-ok", OK, OK);
    let rep = ran(&t.0);
    assert!(rep.all_passed(), "{rep:?}");
    assert_eq!(test_out(&t.0).0, Some(0));
}

#[test]
fn issue2562_wrong_world_checks_fail_with_position() {
    for (first, kind, nth, line) in [
        (
            "{has: [notes/draft, notes/other]}",
            WorldCheckKind::Has,
            2,
            "FAIL pt-min: 期待 world_has に対して結果は world_lacks（区間 1 の入力 1・has の 2 件目）",
        ),
        (
            "{lacks: [notes/draft]}",
            WorldCheckKind::Lacks,
            1,
            "FAIL pt-min: 期待 world_lacks に対して結果は world_has（区間 1 の入力 1・lacks の 1 件目）",
        ),
        (
            "{attrs: [{path: notes/draft, attr: state, eq: SECRET-V}]}",
            WorldCheckKind::Attr,
            1,
            "FAIL pt-min: 期待 world_attr に対して結果は world_attr_differs（区間 1 の入力 1・attrs の 1 件目）",
        ),
    ] {
        let t = pack("w2562-ng", first, OK);
        let rep = ran(&t.0);
        assert_eq!(
            rep.playthroughs[0].failure,
            Some(Failure::World {
                segment: 1,
                step: 1,
                kind,
                nth
            }),
            "{first}"
        );
        assert!(rep.error_inputs[0].passed(), "{first}");
        let (code, out) = test_out(&t.0);
        assert_eq!(code, Some(1), "{out}");
        assert!(out.lines().any(|l| l == line), "{out}");
        assert!(!out.contains("SECRET-V") && !out.contains("notes/"), "{out}");
    }
}

#[test]
fn issue2562_pre_world_check_fails_as_pre_input() {
    let t = pack("w2562-pre", OK, "{lacks: [notes/draft]}");
    let rep = ran(&t.0);
    assert!(rep.playthroughs[0].passed());
    assert_eq!(
        rep.error_inputs[0].failure,
        Some(Failure::World {
            segment: 0,
            step: 1,
            kind: WorldCheckKind::Lacks,
            nth: 1
        })
    );
    let (code, out) = test_out(&t.0);
    assert_eq!(code, Some(1));
    assert!(
        out.contains("FAIL e-busy: 期待 world_lacks に対して結果は world_has（事前の入力 1・lacks の 1 件目）"),
        "{out}"
    );
}
