//! 確認を省く `wait` の Step の輪を `validate` が断る試験（#2209。PR #2207 のレビューから）。
//!
//! `input: { kind: wait }`・`processing`・`confirm: none` の Step は、入ると処理中になり、最後の進行で受付・達成になって
//! 最初の無条件の `next` へ移る。そのような Step だけで戻る輪は、受講者の入力なしに進行が続いて止まらないため、
//! 輪に入る Step ごとに `E-STRUCTURE` を 1 件出す。輪の一部が入力を待つ Step なら出さない（対照）。
//! 試験では `unwrap` を使ってよい。

mod common;

use common::{Tmp, WORKSHOP};
use fandhe_workshop_pack::validate::validate_dir;
use fandhe_workshop_pack::DiagCode;

const CYCLE: &str = "wait steps with confirm none form a cycle without learner input";

fn wait_step(id: &str, next: &str, confirm: &str) -> String {
    format!(
        "  - {{id: {id}, title: {id}, next: [{{to: {next}}}], input: {{kind: wait}}, processing: [{{name: p-{id}, effects: []}}], confirm: {confirm}}}\n"
    )
}

/// 開始点 `s1` が `w1` を指す章。`steps` は Step の行。
fn pack(steps: &str) -> Tmp {
    let t = Tmp::new("wait-cycle");
    t.put("workshop.yaml", WORKSHOP.as_bytes());
    t.put(
        "chapters/c1/chapter.yaml",
        format!("id: c1\ntitle: C\nstarts: [{{id: s1, node: w1}}]\nsteps:\n{steps}").as_bytes(),
    );
    t
}

/// 輪の診断の項目（`step:<id>`）の一覧。
fn cycle_items(t: &Tmp) -> Vec<String> {
    validate_dir(&t.0)
        .iter()
        .filter(|d| d.code() == DiagCode::Structure && d.to_string().contains(CYCLE))
        .map(|d| {
            let s = d.to_string();
            ["w1", "w2"]
                .into_iter()
                .find(|id| s.contains(&format!("step:{id}")))
                .unwrap_or("?")
                .to_owned()
        })
        .collect()
}

const NONE: &str = "{kind: none, reason: r}";

#[test]
fn two_wait_steps_with_confirm_none_in_a_cycle_are_refused() {
    let t = pack(&format!(
        "{}{}",
        wait_step("w1", "w2", NONE),
        wait_step("w2", "w1", NONE)
    ));
    assert_eq!(cycle_items(&t), vec!["w1".to_owned(), "w2".to_owned()]);
}

#[test]
fn a_wait_step_with_confirm_none_that_returns_to_itself_is_refused() {
    let t = pack(&wait_step("w1", "w1", NONE));
    assert_eq!(cycle_items(&t), vec!["w1".to_owned()]);
}

#[test]
fn a_cycle_through_a_step_that_waits_for_input_is_not_refused() {
    // w2 は承認を待つ（受講者の入力で止まる）ので、輪でも止まる。
    let t = pack(&format!(
        "{}{}",
        wait_step("w1", "w2", NONE),
        wait_step("w2", "w1", "{kind: approve}")
    ));
    assert!(cycle_items(&t).is_empty());
}

#[test]
fn a_cycle_that_appears_after_module_argument_substitution_is_refused() {
    // モジュールの確認の種類が引数で決まる。`none` を渡した実体だけが、輪になる。
    let module = |c: &str| {
        let t = Tmp::new("wait-cycle-module");
        t.put("workshop.yaml", WORKSHOP.as_bytes());
        t.put(
            "chapters/c1/chapter.yaml",
            format!("id: c1\ntitle: C\nstarts: [{{id: s1, node: u1}}]\nsteps:\n  - {{id: u1, title: U, use: {{module: m, instance: i1, args: {{c: {c}}}}}, next: [{{to: z}}]}}\n  - {{id: z, title: Z, final: true}}\n").as_bytes(),
        );
        t.put(
            "modules/m/module.yaml",
            b"id: m\ntitle: M\nparams: {c: approve}\nsteps:\n  - {id: w1, title: W1, next: [{to: w2}], input: {kind: wait}, processing: [{name: p1, effects: []}], confirm: {kind: '${c}', reason: r}}\n  - {id: w2, title: W2, next: [{to: w1}], input: {kind: wait}, processing: [{name: p2, effects: []}], confirm: {kind: '${c}', reason: r}}\n",
        );
        t
    };
    assert_eq!(
        cycle_items(&module("none")),
        vec!["w1".to_owned(), "w2".to_owned()]
    );
    assert!(
        cycle_items(&module("approve")).is_empty(),
        "承認を待つ実体は輪でも止まる"
    );
}

#[test]
fn a_long_chain_without_a_cycle_is_not_refused() {
    // 確認を省く wait の Step が 2,000 段続いて終わる（輪ではない）。たどり済みの印で 1 回ずつ見る。
    let mut steps = String::new();
    for i in 1..=2000 {
        steps.push_str(&wait_step(&format!("w{i}"), &format!("w{}", i + 1), NONE));
    }
    steps.push_str("  - {id: w2001, title: end, final: true}\n");
    let t = pack(&steps);
    // 鎖の末尾まで読めていること（読み込み・展開の失敗で検査が空振りしていない）も、教材全体の診断 0 件で確かめる。
    // 時間は測らない（実行環境の負荷で揺れる）。たどり済みの印で各 Step を 1 回ずつ見ることはコードの形で保つ。
    let all = validate_dir(&t.0);
    assert!(all.is_empty(), "{all:?}");
}

#[test]
fn the_cycle_in_a_module_is_reported_in_the_module_file_even_if_a_chapter_has_the_same_id() {
    // 章とモジュールが同じ ID（c1）でも、モジュールの輪はモジュールのファイルに出す。
    let t = Tmp::new("wait-cycle-same-id");
    t.put("workshop.yaml", WORKSHOP.as_bytes());
    t.put(
        "chapters/c1/chapter.yaml",
        b"id: c1\ntitle: C\nstarts: [{id: s1, node: u1}]\nsteps:\n  - {id: u1, title: U, use: {module: c1, instance: i1}, next: [{to: z}]}\n  - {id: z, title: Z, final: true}\n",
    );
    t.put(
        "modules/c1/module.yaml",
        b"id: c1\ntitle: M\nsteps:\n  - {id: w1, title: W1, next: [{to: w1}], input: {kind: wait}, processing: [{name: p1, effects: []}], confirm: {kind: none, reason: r}}\n",
    );
    let hits: Vec<String> = validate_dir(&t.0)
        .iter()
        .filter(|d| d.to_string().contains(CYCLE))
        .map(ToString::to_string)
        .collect();
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert!(hits[0].contains("modules/c1/module.yaml"), "{hits:?}");
}

#[test]
fn a_cycle_across_chapters_is_left_to_the_chapter_range_check() {
    // 章をまたぐ next は E-REF-STEP で断られる。輪の検査は章をまたいでたどらず、輪の診断は出さない。
    let t = Tmp::new("wait-cycle-chapters");
    t.put("workshop.yaml", WORKSHOP.as_bytes());
    t.put(
        "chapters/c1/chapter.yaml",
        format!(
            "id: c1\ntitle: C1\nstarts: [{{id: s1, node: w1}}]\nsteps:\n{}",
            wait_step("w1", "w2", NONE)
        )
        .as_bytes(),
    );
    t.put(
        "chapters/c2/chapter.yaml",
        format!(
            "id: c2\ntitle: C2\nstarts: [{{id: s2, node: w2}}]\nsteps:\n{}",
            wait_step("w2", "w1", NONE)
        )
        .as_bytes(),
    );
    let d = validate_dir(&t.0);
    assert!(cycle_items(&t).is_empty(), "{d:?}");
    assert!(
        d.iter().any(|x| x.code() == DiagCode::RefStep),
        "章をまたぐ辺は E-REF-STEP: {d:?}"
    );
}

#[test]
fn a_step_with_use_is_not_taken_as_a_wait_step_in_a_cycle() {
    // `use` を持つ Step は入るとモジュールへ移る。`wait`・`processing`・`confirm: none`・自分への `next` を併記しても
    // 輪の診断は出さない（併記の誤りは `use` の Step の検査が別に出す）。
    let t = Tmp::new("wait-cycle-use");
    t.put("workshop.yaml", WORKSHOP.as_bytes());
    t.put(
        "chapters/c1/chapter.yaml",
        b"id: c1\ntitle: C\nstarts: [{id: s1, node: w1}]\nsteps:\n  - {id: w1, title: U, use: {module: m, instance: i1}, next: [{to: w1}], input: {kind: wait}, processing: [{name: p1, effects: []}], confirm: {kind: none, reason: r}}\n",
    );
    t.put(
        "modules/m/module.yaml",
        b"id: m\ntitle: M\nsteps:\n  - {id: e, title: E, final: true}\n",
    );
    let all = validate_dir(&t.0);
    assert!(
        !all.iter().any(|d| d.to_string().contains(CYCLE)),
        "{all:?}"
    );
    assert!(!all.is_empty(), "併記の誤りは別の診断で断る");
}

#[test]
fn a_cycle_across_two_chapter_files_with_the_same_id_is_not_reported() {
    // 別々の章のファイルが同じ ID（c1）を宣言しても、章は定義元のファイルで見分ける。章をまたぐ輪の診断は出さない。
    let t = Tmp::new("wait-cycle-same-chapter-id");
    t.put("workshop.yaml", WORKSHOP.as_bytes());
    for (dir, me, other, start) in [("a", "w1", "w2", "s1"), ("b", "w2", "w1", "s2")] {
        t.put(
            &format!("chapters/{dir}/chapter.yaml"),
            format!(
                "id: c1\ntitle: C\nstarts: [{{id: {start}, node: {me}}}]\nsteps:\n{}",
                wait_step(me, other, NONE)
            )
            .as_bytes(),
        );
    }
    let d = validate_dir(&t.0);
    assert!(cycle_items(&t).is_empty(), "{d:?}");
    assert!(!d.is_empty(), "同じ ID・章をまたぐ辺は別の診断で断る");
}

#[test]
fn the_cycle_is_reported_in_the_file_that_defines_the_expanded_step() {
    // 同じ ID のモジュールが 2 つのファイルにあり、展開されるのは後の定義。輪の診断は展開した定義のファイルに出す。
    let t = Tmp::new("wait-cycle-dup-module");
    t.put("workshop.yaml", WORKSHOP.as_bytes());
    t.put(
        "chapters/c1/chapter.yaml",
        b"id: c1\ntitle: C\nstarts: [{id: s1, node: u1}]\nsteps:\n  - {id: u1, title: U, use: {module: m, instance: i1}, next: [{to: z}]}\n  - {id: z, title: Z, final: true}\n",
    );
    t.put(
        "modules/a/module.yaml",
        b"id: m\ntitle: M\nsteps:\n  - {id: e, title: E, final: true}\n",
    );
    t.put(
        "modules/b/module.yaml",
        b"id: m\ntitle: M\nsteps:\n  - {id: w1, title: W1, next: [{to: w1}], input: {kind: wait}, processing: [{name: p1, effects: []}], confirm: {kind: none, reason: r}}\n",
    );
    let hits: Vec<String> = validate_dir(&t.0)
        .iter()
        .filter(|d| d.to_string().contains(CYCLE))
        .map(ToString::to_string)
        .collect();
    assert!(!hits.is_empty(), "展開した後の定義の輪を見つける");
    assert!(
        hits.iter().all(|h| h.contains("modules/b/module.yaml")),
        "{hits:?}"
    );
}

/// `next` を指定した確認を省く `wait` の Step（`w1`）と、終わりの Step（`e`）。
fn wait_step_with_next(next: &str) -> String {
    format!(
        "  - {{id: w1, title: w1, next: [{next}], input: {{kind: wait}}, processing: [{{name: p-w1, effects: []}}], confirm: {NONE}}}\n  - {{id: e, title: E, final: true}}\n"
    )
}

#[test]
fn the_first_unconditional_next_after_a_conditional_one_closes_the_cycle() {
    // 条件つきの辺は飛ばし、その後の最初の無条件の辺（`when: null` を含む）を採る（`transit::after_achieved` と同じ）。
    let t = pack(&wait_step_with_next(
        "{to: e, when: {flag: f}}, {to: w1, when: null}",
    ));
    assert_eq!(cycle_items(&t), vec!["w1".to_owned()]);
}

#[test]
fn a_cycle_only_through_a_conditional_or_a_later_unconditional_next_is_not_refused() {
    // 輪を閉じるのが条件つきの辺か、最初の無条件の辺より後の無条件の辺だけなら、自動の次は `e` なので出さない。
    let t = pack(&wait_step_with_next(
        "{to: w1, when: {flag: f}}, {to: e}, {to: w1}",
    ));
    assert!(cycle_items(&t).is_empty());
}

#[test]
fn a_cycle_through_a_module_call_and_return_is_refused() {
    // 章の w1 → use の u（モジュール m の mw に入る）→ mw は final なので達成で u へ戻り、u の next で w1 へ戻る。
    // core の着地の規則（`use` は呼び出し先へ、`final` は呼び出し元へ）と同じに出入りをたどり、両方の wait を輪として出す。
    let t = Tmp::new("wait-cycle-module");
    t.put("workshop.yaml", WORKSHOP.as_bytes());
    t.put(
        "chapters/c1/chapter.yaml",
        format!(
            "id: c1\ntitle: C\nstarts: [{{id: s1, node: w1}}]\nsteps:\n{}  - {{id: u, title: U, use: {{module: m, instance: i1}}, next: [{{to: w1}}]}}\n",
            wait_step("w1", "u", NONE)
        )
        .as_bytes(),
    );
    t.put(
        "modules/m/module.yaml",
        format!("id: m\ntitle: M\nsteps:\n  - {{id: mw, title: MW, final: true, input: {{kind: wait}}, processing: [{{name: p-mw, effects: []}}], confirm: {NONE}}}\n").as_bytes(),
    );
    let all = validate_dir(&t.0);
    let cyc: Vec<String> = all
        .iter()
        .filter(|d| d.to_string().contains(CYCLE))
        .map(ToString::to_string)
        .collect();
    assert_eq!(cyc.len(), 2, "{all:?}");
    assert!(
        cyc.iter()
            .any(|d| d.contains("chapters/c1/chapter.yaml") && d.contains("step:w1")),
        "{cyc:?}"
    );
    assert!(
        cyc.iter()
            .any(|d| d.contains("modules/m/module.yaml") && d.contains("step:mw")),
        "{cyc:?}"
    );
}

#[test]
fn a_module_call_that_ends_in_a_step_waiting_for_input_is_not_refused() {
    // 対照: モジュールの最後の Step が承認を待つなら、出入りをたどっても輪にならない（同じ形で輪を出す上の試験と対）。
    let t = Tmp::new("wait-cycle-module-ok");
    t.put("workshop.yaml", WORKSHOP.as_bytes());
    t.put(
        "chapters/c1/chapter.yaml",
        format!(
            "id: c1\ntitle: C\nstarts: [{{id: s1, node: w1}}]\nsteps:\n{}  - {{id: u, title: U, use: {{module: m, instance: i1}}, next: [{{to: w1}}]}}\n",
            wait_step("w1", "u", NONE)
        )
        .as_bytes(),
    );
    t.put(
        "modules/m/module.yaml",
        b"id: m\ntitle: M\nsteps:\n  - {id: mw, title: MW, final: true, input: {kind: wait}, processing: [{name: p-mw, effects: []}], confirm: {kind: approve}}\n",
    );
    let all = validate_dir(&t.0);
    assert!(
        !all.iter().any(|d| d.to_string().contains(CYCLE)),
        "{all:?}"
    );
}

#[test]
fn compile_refuses_the_same_cycle_and_emits_no_ir() {
    // `compile` も同じ検査で断り、IR を出さない（受講者の入力なしに進行が続く教材を配らない）。対照: 輪の一部が承認を待てば通る。
    let t = pack(&format!(
        "{}{}",
        wait_step("w1", "w2", NONE),
        wait_step("w2", "w1", NONE)
    ));
    let err = fandhe_workshop_pack::compile::compile_dir(&t.0).expect_err("輪は IR にしない");
    assert!(err.iter().any(|d| d.to_string().contains(CYCLE)), "{err:?}");
    let ok = pack(&format!(
        "{}{}",
        wait_step("w1", "w2", NONE),
        wait_step("w2", "w1", "{kind: approve}")
    ));
    if let Err(d) = fandhe_workshop_pack::compile::compile_dir(&ok.0) {
        assert!(!d.iter().any(|x| x.to_string().contains(CYCLE)), "{d:?}");
    }
}
