//! 章末の `wait`・`confirm: none` の Step を最後の進行で達成した模範解答が `end: complete` を満たす試験（PR #2207 のレビューから）。
//!
//! 最後の `tick` は受付（`Accepted`）と達成（`Achieved`）を同時に返し、期待の語は `accepted` になる。
//! core が章の完了（`completed`）を結線するまでの経過措置（`docs/cli.md` 12.1 節）は、最後の入力で現在の Step が
//! 達成になったことでも `end: complete` を満たす。確かめないこと: `completed` の結線の後の挙動（後続）。
//! 試験では `unwrap` を使ってよい。

mod common;

use common::{Tmp, WORKSHOP};
use fandhe_workshop_pack::play_run::{run_pack, TestOutcome};

fn pack(expect: &str) -> Tmp {
    let t = Tmp::new("wait-end");
    t.put("workshop.yaml", WORKSHOP.as_bytes());
    t.put(
        "chapters/c1/chapter.yaml",
        b"id: c1\ntitle: C\nstarts: [{id: s1, node: w}]\nsteps:\n  - {id: w, title: W, final: true, input: {kind: wait}, processing: [{name: p1, effects: []}], confirm: {kind: none, reason: r}}\n",
    );
    t.put(
        "tests/playthrough.yaml",
        format!("playthroughs:\n  - id: pt\n    end: complete\n    segments:\n      - start: s1\n        steps:\n          - {{tick: true, expect: \"{expect}\"}}\n").as_bytes(),
    );
    t
}

fn failures(expect: &str) -> Vec<String> {
    match run_pack(&pack(expect).0) {
        TestOutcome::Ran(r) => r
            .playthroughs
            .iter()
            .filter_map(|c| c.failure.as_ref().map(|f| format!("{f:?}")))
            .collect(),
        other => panic!("expected Ran: {other:?}"),
    }
}

#[test]
fn wait_confirm_none_at_chapter_end_completes_on_last_tick() {
    assert_eq!(failures("accepted"), Vec::<String>::new());
}

#[test]
fn last_tick_is_not_observed_as_achieved() {
    assert_eq!(failures("achieved").len(), 1);
}
