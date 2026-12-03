//! 復習を学習目標ごと・周ごとにまとめる `review_rounds` の試験（REVIEW-11、#1102）。
//!
//! - 判定の範囲: 行と周の並び、1 周に確認が複数あるときのまとめ方、触れていない確認、途中の開始で省略した確認、モジュールの中の確認の周
//! - 限界: 教材は `min-3step.json` の節点を写して組んだもので、`review_content` の結果も手で書く
//! - 範囲外: 画面・文言

use std::path::PathBuf;

use fandhe_workshop_contract::ir::{Instance, Ir};
use fandhe_workshop_contract::lo_check::{CheckMethod, FirstAnswer, LoCheckRecord, Reselection};
use fandhe_workshop_core::addr::StepUid;
use fandhe_workshop_core::load_ir;
use fandhe_workshop_core::review_content::ReviewStep;
use fandhe_workshop_core::review_rounds::review_rounds;
use serde_json::json;

/// `(uid, 章・モジュール, 学習目標, 確認の方式)` の並びから教材を作る。
fn ir(nodes: &[(&str, &str, &str, &str)], round_starts: &[&str]) -> Ir {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/engine-event-consistency/test-data/min-3step.json");
    let mut ir = load_ir(&std::fs::read(p).expect("read testdata")).expect("load ir");
    let base = ir.nodes.swap_remove(0);
    ir.nodes = nodes
        .iter()
        .map(|&(uid, unit, lo, kind)| {
            let mut n = base.clone();
            n.uid = uid.into();
            n.scope = uid.split_once('/').expect("scope").0.into();
            n.unit = unit.into();
            n.step.lo = [lo.to_owned()].into();
            n.step.confirm = Some(json!({ "kind": kind }));
            n
        })
        .collect();
    ir.pack.round_starts = round_starts.iter().map(|s| (*s).to_owned()).collect();
    ir.pack.lo_titles = [("LO-1".to_owned(), "変化を見つける".to_owned())].into();
    ir
}

/// 触れた Step。`mark` は花・丸・三角・点線の丸。
fn step(uid: &str, mark: char) -> ReviewStep {
    let (first_answer, reselection) = match mark {
        '花' => (FirstAnswer::Correct, Reselection::None),
        '丸' => (FirstAnswer::Wrong, Reselection::Correct),
        '角' => (FirstAnswer::Wrong, Reselection::NotCorrect),
        _ => (FirstAnswer::Unanswered, Reselection::None),
    };
    ReviewStep {
        step: StepUid(uid.into()),
        inputs: Vec::new(),
        changes: Vec::new(),
        check: Some(LoCheckRecord {
            step: uid.into(),
            lo: vec!["LO-1".into()],
            method: CheckMethod::Answer,
            first_answer,
            reselection,
            after_comparison: false,
            max_hint: 0,
        }),
    }
}

/// 行ごとの「名前 マーク（触れた Step の数）…」。確認の無い周は「空」、記録の無い周は「無」。
fn table(ir: &Ir, steps: &[ReviewStep]) -> Vec<String> {
    table_without(ir, steps, &[])
}

/// 途中の開始で `omitted` を省略した受講の [`table`]。
fn table_without(ir: &Ir, steps: &[ReviewStep], omitted: &[&str]) -> Vec<String> {
    use fandhe_workshop_core::lo_first_answer::FirstAnswerOutcome as O;
    review_rounds(ir, steps, |uid| omitted.contains(&uid.0.as_str()))
        .into_iter()
        .map(|row| {
            let cells = row.rounds.iter().map(|c| {
                c.as_ref().map_or("空".to_owned(), |c| {
                    let mark = match c.outcome {
                        Some(O::SelfReliant) => "花",
                        Some(O::Reselected { .. }) => "丸",
                        Some(O::NotCorrect) => "角",
                        Some(O::Unanswered) => "点",
                        None => "無",
                    };
                    format!("{mark}{}", c.steps.len())
                })
            });
            format!("{} {}", row.title, cells.collect::<Vec<_>>().join(" "))
        })
        .collect()
}

#[test]
fn rows_are_learning_goals_and_columns_are_the_touched_rounds() {
    let nodes = [
        ("main/a1", "ch-1", "LO-2", "answer"),
        ("main/a2", "ch-1", "LO-1", "point_at"),
        ("main/a3", "ch-1", "LO-9", "approve"),
        ("main/b1", "ch-2", "LO-1", "answer"),
        ("main/c1", "ch-3", "LO-1", "answer"),
        ("main/c2", "ch-3", "LO-3", "answer"),
    ];
    let pack = ir(&nodes, &["ch-2", "ch-3"]);
    let one = [step("main/a2", '角')];
    assert_eq!(table(&pack, &one), ["LO-2 点0", "変化を見つける 角1"]);
    let two = [step("main/a2", '角'), step("main/b1", '丸')];
    assert_eq!(
        table(&pack, &two),
        ["LO-2 点0 空", "変化を見つける 角1 丸1"],
        "触れていない 3 周目と、そこにしか無い学習目標は出ない"
    );
    assert!(table(&pack, &[]).is_empty());
    assert!(table(&ir(&nodes, &[]), &two).is_empty());
}

#[test]
fn several_checks_in_one_round_become_one_mark() {
    let nodes = [
        ("main/a1", "ch-1", "LO-1", "answer"),
        ("main/a2", "ch-1b", "LO-1", "answer"),
    ];
    let pack = ir(&nodes, &["ch-2"]);
    for (marks, want) in [
        ("花花", "花2"),
        ("花丸", "丸2"),
        ("丸花", "丸2"),
        ("花角", "角2"),
        ("花点", "角2"),
        ("点点", "点2"),
        ("花", "角1"),
    ] {
        let steps: Vec<_> = ["main/a1", "main/a2"]
            .into_iter()
            .zip(marks.chars())
            .map(|(uid, m)| step(uid, m))
            .collect();
        assert_eq!(
            table(&pack, &steps),
            [format!("変化を見つける {want}")],
            "{marks}"
        );
    }
}

/// 途中から始めた受講では、触れていない周と、省略した確認を結果に数えない（#2399）。
#[test]
fn rounds_and_checks_skipped_by_a_midway_start_are_not_counted() {
    let nodes = [
        ("main/a1", "ch-1", "LO-1", "answer"),
        ("main/b1", "ch-2", "LO-1", "answer"),
        ("main/b2", "ch-2", "LO-1", "answer"),
        ("main/b3", "ch-2", "LO-1", "answer"),
    ];
    let pack = ir(&nodes, &["ch-2"]);
    let (b2, b3) = (step("main/b2", '花'), step("main/b3", '花'));
    for (steps, want) in [
        (vec![b2.clone(), b3.clone()], "無0 花2"),
        (vec![b2.clone()], "無0 角1"),
        (vec![step("main/b1", '丸'), b2, b3], "無0 丸3"),
    ] {
        assert_eq!(
            table_without(&pack, &steps, &["main/b1"]),
            [format!("変化を見つける {want}")]
        );
    }
}

#[test]
fn a_check_in_a_module_belongs_to_the_round_that_called_it() {
    let nodes = [
        ("main/a1", "ch-1", "", "none"),
        ("main/b1", "ch-2", "", "none"),
        ("m-1/x", "mod", "LO-1", "answer"),
        ("m-2/x", "mod", "LO-1", "answer"),
    ];
    let mut pack = ir(&nodes, &["ch-2"]);
    pack.instances = [("m-1", "main/a1"), ("m-2", "main/b1")]
        .map(|(id, caller)| Instance {
            id: id.into(),
            module: Some("mod".into()),
            args: std::collections::BTreeMap::new(),
            caller: Some(caller.into()),
        })
        .into();
    let steps = [step("m-1/x", '丸'), step("m-2/x", '花')];
    assert_eq!(table(&pack, &steps), ["変化を見つける 丸1 花1"]);
}
