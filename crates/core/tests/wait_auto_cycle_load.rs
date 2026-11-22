//! 確認を省く `wait` の Step だけで戻る輪を、IR の読み込み（`load_ir`）で断る試験（#2219）。
//!
//! そのような輪は、語彙 v1 の EP-1（#2205）の意味では受講者の入力なしに進行が続いて止まらない。pack の
//! `validate` は同じスコープの `next` で閉じる輪を `E-STRUCTURE` で断る（#2209）が、`use` の出入りをまたぐ輪と
//! `compile` への結線は #2207 で揃える。読み込みで断れば `Session` が作られず、入力なしの進行は始まらない。
//! 承認を待つ Step を含む輪は今までどおり開ける（対照）。

use fandhe_workshop_core::{load_ir, IrLoadError};
use serde_json::{json, Value};

/// 確認を省く `wait` の Step（`processing` 2 件・理由つきの `confirm: none`）。
fn auto(uid: &str, next: &[&str]) -> Value {
    step(
        uid,
        next,
        json!({ "kind": "none", "reason": "進行だけを見せる" }),
    )
}

/// `confirm` を指定した `wait` の Step。
fn step(uid: &str, next: &[&str], confirm: Value) -> Value {
    json!({
        "uid": uid, "scope": "main", "unit": "u",
        "step": {
            "id": uid.trim_start_matches("main/"), "title": "t",
            "input": { "kind": "wait" },
            "processing": [{ "name": "a" }, { "name": "b", "effects": [] }],
            "confirm": confirm,
            "next": next.iter().map(|to| json!({ "to": to })).collect::<Vec<_>>(),
        }
    })
}

fn ir(nodes: Vec<Value>) -> Vec<u8> {
    let start = nodes[0]["uid"].clone();
    serde_json::to_vec(&json!({
        "format_version": 1,
        "pack": { "id": "p", "title": "t", "version": "0", "ir_format": 1, "guidance": "A" },
        "nodes": nodes,
        "starts": [{ "id": "s", "node": start }],
    }))
    .expect("json")
}

fn cycle_of(bytes: &[u8]) -> Option<String> {
    match load_ir(bytes) {
        Err(IrLoadError::AutoWaitCycle(u)) => Some(u),
        Err(e) => panic!("unexpected error: {e}"),
        Ok(_) => None,
    }
}

#[test]
fn two_step_cycle_is_rejected() {
    let bytes = ir(vec![
        auto("main/w1", &["main/w2"]),
        auto("main/w2", &["main/w1"]),
    ]);
    let e = load_ir(&bytes).expect_err("must be rejected");
    assert_eq!(e, IrLoadError::AutoWaitCycle("main/w1".to_owned()));
    // 画面に出す理由は固定のコードで、ID を含めない。
    assert_eq!(e.reason_code(), "malformed");
}

#[test]
fn self_loop_and_cycle_reached_by_chain_are_rejected() {
    assert!(cycle_of(&ir(vec![auto("main/w1", &["main/w1"])])).is_some());
    // `wait` の宣言は `kind` だけを読む。実行時に処理中を始める判定（#2207 の `transit::wait_busy`）と同じで、
    // `WaitSpec` が拒む余分な欄を持つ宣言も実行時は自動で進むので、輪に数える。
    let mut w1 = auto("main/w1", &["main/w1"]);
    w1["step"]["input"] = json!({ "kind": "wait", "extra": true });
    assert!(cycle_of(&ir(vec![w1])).is_some());
    // 通常の Step から入る輪も断る。
    let bytes = ir(vec![
        step("main/a", &["main/w1"], json!({ "kind": "approve" })),
        auto("main/w1", &["main/w2"]),
        auto("main/w2", &["main/w1"]),
    ]);
    assert!(cycle_of(&bytes).is_some());
}

/// `main/w1` → `use` の Step `main/u` → 呼び出し先 `m/w` → `final` の `exit_to` で `main/u` へ戻り → `main/w1`。
/// `m/end` は承認を待つ呼び出し先の Step。`edit` で `m/w` を変えて対照を作る。
fn module_round_trip(edit: impl FnOnce(&mut Value)) -> Vec<u8> {
    let mut callee = auto("m/w", &[]);
    callee["scope"] = json!("m");
    callee["step"]["final"] = json!(true);
    callee["exit_to"] = json!("main/u");
    edit(&mut callee);
    let mut end = step("m/end", &[], json!({ "kind": "approve" }));
    end["scope"] = json!("m");
    ir(vec![
        auto("main/w1", &["main/u"]),
        json!({
            "uid": "main/u", "scope": "main", "unit": "u", "enter": "m/w",
            "step": { "id": "u", "title": "t", "next": [{ "to": "main/w1" }] }
        }),
        callee,
        end,
    ])
}

#[test]
fn cycle_through_module_enter_and_exit_is_rejected() {
    assert!(cycle_of(&module_round_trip(|_| {})).is_some());
}

#[test]
fn module_exit_is_taken_only_without_next_and_from_final() {
    // 呼び出し先の無条件の `next` は `exit_to` より先に採る。`m/end` で止まるので輪にならない。
    let bytes = module_round_trip(|c| c["step"]["next"] = json!([{ "to": "m/end" }]));
    assert_eq!(cycle_of(&bytes), None);
    // `final` でない Step の `exit_to` はたどらない（`transit::after_achieved`）。
    let bytes = module_round_trip(|c| c["step"]["final"] = json!(false));
    assert_eq!(cycle_of(&bytes), None);
}

#[test]
fn use_step_with_auto_wait_fields_is_not_a_cycle_origin() {
    // `use` の Step に `wait`・`processing`・理由つきの `confirm: none` を併記しても、着くと呼び出し先へ移る
    // （`transit::land`）ので達成にならない。自分へ戻る `next` があっても、着地は承認を待つ `m/a` になる。
    let mut callee = step("m/a", &[], json!({ "kind": "approve" }));
    callee["scope"] = json!("m");
    let use_step = |next: &str| {
        let mut u = auto("main/u", &[next]);
        u["enter"] = json!("m/a");
        u
    };
    assert_eq!(
        cycle_of(&ir(vec![use_step("main/u"), callee.clone()])),
        None
    );
    // 着地は常に `use` でない Step なので、`use` の Step を数えても輪の有無は変わらない。数えると、先頭の `main/u`
    // から `main/w2` へ入って `main/w2` を輪の起点として返す。数えなければ、`main/w1` から見つけて `main/w1` を返す。
    let bytes = ir(vec![
        use_step("main/w2"),
        auto("main/w1", &["main/w2"]),
        auto("main/w2", &["main/w1"]),
        callee,
    ]);
    assert_eq!(cycle_of(&bytes).as_deref(), Some("main/w1"));
}

#[test]
fn cycle_with_approval_or_unreadable_skip_still_opens() {
    // 承認を待つ Step を含む輪は、受講者の承認で止まるので開ける。
    let bytes = ir(vec![
        auto("main/w1", &["main/w2"]),
        step("main/w2", &["main/w1"], json!({ "kind": "approve" })),
    ]);
    assert_eq!(cycle_of(&bytes), None);
    // 理由の無い省略は進行の完了で達成にならない（tick が止める）ので輪に数えない。
    let bytes = ir(vec![step(
        "main/w1",
        &["main/w1"],
        json!({ "kind": "none" }),
    )]);
    assert_eq!(cycle_of(&bytes), None);
    // 読めない進行の項目を持つ Step は、その進行で止まる（tick が止める）ので輪に数えない。
    let mut w2 = auto("main/w2", &["main/w1"]);
    w2["step"]["processing"][1] = json!({ "label": "b" });
    let bytes = ir(vec![auto("main/w1", &["main/w2"]), w2]);
    assert_eq!(cycle_of(&bytes), None);
    // 確認の省略が読めても、`wait` でない入力の Step と `processing` の無い Step は自動で進まない。
    let mut w2 = auto("main/w2", &["main/w1"]);
    w2["step"]["input"] = json!({ "kind": "text" });
    let bytes = ir(vec![auto("main/w1", &["main/w2"]), w2]);
    assert_eq!(cycle_of(&bytes), None);
    let mut w2 = auto("main/w2", &["main/w1"]);
    w2["step"]["processing"] = json!([]);
    let bytes = ir(vec![auto("main/w1", &["main/w2"]), w2]);
    assert_eq!(cycle_of(&bytes), None);
}

#[test]
fn conditional_edge_and_finite_chain_are_not_cycles() {
    // 自動の次は最初の無条件の辺だけ。条件つきの辺でしか閉じない輪は断らない。
    let mut w2 = auto("main/w2", &[]);
    w2["step"]["next"] = json!([
        { "to": "main/w1", "when": { "flag": "x" } },
        { "to": "main/end" },
    ]);
    let end = step("main/end", &[], json!({ "kind": "approve" }));
    let bytes = ir(vec![auto("main/w1", &["main/w2"]), w2, end.clone()]);
    assert_eq!(cycle_of(&bytes), None);
    // `when: null` は無条件として数える。
    let mut w2 = auto("main/w2", &[]);
    w2["step"]["next"] = json!([{ "to": "main/w1", "when": null }]);
    let bytes = ir(vec![auto("main/w1", &["main/w2"]), w2]);
    assert!(cycle_of(&bytes).is_some());
    // 先頭の条件つきの辺を飛ばし、その次の無条件の辺で閉じる輪は断る。
    let mut w2 = auto("main/w2", &[]);
    w2["step"]["next"] = json!([
        { "to": "main/end", "when": { "flag": "x" } },
        { "to": "main/w1" },
    ]);
    let bytes = ir(vec![auto("main/w1", &["main/w2"]), w2, end.clone()]);
    assert!(cycle_of(&bytes).is_some());
    // 無条件の辺が複数あれば先頭だけを採る。2 本目でしか閉じない輪は断らない。
    let end = step("main/end", &[], json!({ "kind": "approve" }));
    let bytes = ir(vec![
        auto("main/w1", &["main/w2"]),
        auto("main/w2", &["main/end", "main/w1"]),
        end.clone(),
    ]);
    assert_eq!(cycle_of(&bytes), None);
    // 長い鎖は終われば断らない。
    let n = 2_000;
    let mut nodes: Vec<Value> = (0..n)
        .map(|i| auto(&format!("main/w{i}"), &[&format!("main/w{}", i + 1)]))
        .collect();
    let mut last = end;
    last["uid"] = json!(format!("main/w{n}"));
    nodes.push(last);
    assert_eq!(cycle_of(&ir(nodes)), None);
}

/// `main/w1` → `main/u0` → `enter` で `main/u1` … `main/u{k-1}` → `main/w1`。1 回の達成の後の着地は 1 + k 回。
fn enter_chain(k: usize) -> Vec<u8> {
    let mut nodes = vec![auto("main/w1", &["main/u0"])];
    for i in 0..k {
        let to = if i + 1 == k {
            "main/w1".to_owned()
        } else {
            format!("main/u{}", i + 1)
        };
        nodes.push(json!({
            "uid": format!("main/u{i}"), "scope": "main", "unit": "u", "enter": to,
            "step": { "id": format!("u{i}"), "title": "t" }
        }));
    }
    ir(nodes)
}

/// `main/w1` → `main/a`（`enter` で `m/w`）。`m/w` は `final` で `exit_to` が `main/a`、`main/a` の `next` から
/// `main/u0` … `main/u{k-1}` を `enter` でたどって `main/w1` へ。`m/w` の達成の後の着地は戻り 1 回 + 1 + k 回。
fn exit_chain(k: usize) -> Vec<u8> {
    let mut callee = auto("m/w", &[]);
    callee["scope"] = json!("m");
    callee["step"]["final"] = json!(true);
    callee["exit_to"] = json!("main/a");
    let mut nodes = vec![
        auto("main/w1", &["main/a"]),
        json!({
            "uid": "main/a", "scope": "main", "unit": "u", "enter": "m/w",
            "step": { "id": "a", "title": "t", "next": [{ "to": "main/u0" }] }
        }),
        callee,
    ];
    for i in 0..k {
        let to = if i + 1 == k {
            "main/w1".to_owned()
        } else {
            format!("main/u{}", i + 1)
        };
        nodes.push(json!({
            "uid": format!("main/u{i}"), "scope": "main", "unit": "u", "enter": to,
            "step": { "id": format!("u{i}"), "title": "t" }
        }));
    }
    ir(nodes)
}

/// `main/w1` → `main/a`（`enter` で `m/b`）→ `m/b`（`enter` で `n/w`）。`n/w` は `final` で `exit_to` が `m/b`、
/// `m/b` も `final` で `next` が無く `exit_to` が `main/a`。`main/a` の `next` から `main/u0` … `main/u{k-1}` を
/// `enter` でたどって `main/w1` へ。`n/w` の達成の後の着地は戻り 2 回 + 1 + k 回。
fn nested_exit_chain(k: usize) -> Vec<u8> {
    let mut callee = auto("n/w", &[]);
    callee["scope"] = json!("n");
    callee["step"]["final"] = json!(true);
    callee["exit_to"] = json!("m/b");
    let mut nodes = vec![
        auto("main/w1", &["main/a"]),
        json!({
            "uid": "main/a", "scope": "main", "unit": "u", "enter": "m/b",
            "step": { "id": "a", "title": "t", "next": [{ "to": "main/u0" }] }
        }),
        json!({
            "uid": "m/b", "scope": "m", "unit": "u", "enter": "n/w", "exit_to": "main/a",
            "step": { "id": "b", "title": "t", "final": true }
        }),
        callee,
    ];
    for i in 0..k {
        let to = if i + 1 == k {
            "main/w1".to_owned()
        } else {
            format!("main/u{}", i + 1)
        };
        nodes.push(json!({
            "uid": format!("main/u{i}"), "scope": "main", "unit": "u", "enter": to,
            "step": { "id": format!("u{i}"), "title": "t" }
        }));
    }
    ir(nodes)
}

#[test]
fn landings_over_the_transition_limit_are_not_cycle_edges() {
    // 実行時は 1 回の達成の後の着地を 1,000 回まで通し、1,001 回目で止めて操作の前へ戻す（SAFE-23・SAFE-35）。
    assert!(cycle_of(&enter_chain(999)).is_some(), "1,000 landings");
    assert_eq!(cycle_of(&enter_chain(1_000)), None, "1,001 landings");
    // 呼び出し元への戻り（`exit_to`）も 1 回と数える。
    assert!(
        cycle_of(&exit_chain(998)).is_some(),
        "1,000 landings with exit"
    );
    assert_eq!(cycle_of(&exit_chain(999)), None, "1,001 landings with exit");
    // 戻り先も `final` で無条件の `next` が無ければ、さらに `exit_to` で戻り、戻りごとに 1 回と数える。
    assert!(
        cycle_of(&nested_exit_chain(997)).is_some(),
        "1,000 landings with two exits"
    );
    assert_eq!(
        cycle_of(&nested_exit_chain(998)),
        None,
        "1,001 landings with two exits"
    );
}

#[test]
fn unresolvable_enter_or_exit_loops_terminate_and_open() {
    // `enter` 同士・`exit_to` 同士が互いを指す IR も参照は解ける。実行時は遷移の上限で止まるので輪に数えず、
    // 読み込みは経路の再訪で打ち切って終わる。
    let bytes = ir(vec![
        auto("main/w1", &["main/a"]),
        json!({
            "uid": "main/a", "scope": "main", "unit": "u", "enter": "main/b",
            "step": { "id": "a", "title": "t" }
        }),
        json!({
            "uid": "main/b", "scope": "main", "unit": "u", "enter": "main/a",
            "step": { "id": "b", "title": "t" }
        }),
    ]);
    assert_eq!(cycle_of(&bytes), None);
    let mut callee = auto("m/w", &[]);
    callee["scope"] = json!("m");
    callee["step"]["final"] = json!(true);
    callee["exit_to"] = json!("main/p");
    let back = |uid: &str, to: &str| {
        let mut n = step(uid, &[], json!({ "kind": "approve" }));
        n["step"]["final"] = json!(true);
        n["exit_to"] = json!(to);
        n
    };
    let bytes = ir(vec![
        callee,
        back("main/p", "main/q"),
        back("main/q", "main/p"),
    ]);
    assert_eq!(cycle_of(&bytes), None);
}

#[test]
fn many_waits_merging_into_a_non_auto_step_open() {
    // 多くの `wait` が、自動で進まない同じ Step（読めない `on_achieved` の省略）に合流しても開ける。
    let n = 3_000;
    let mut nodes: Vec<Value> = (0..n)
        .map(|i| auto(&format!("main/w{i}"), &["main/merge"]))
        .collect();
    let mut merge = auto("main/merge", &["main/w0"]);
    merge["step"]["on_achieved"] = json!([{ "set": "x" }, "unreadable"]);
    nodes.push(merge);
    assert_eq!(cycle_of(&ir(nodes)), None);
}

#[test]
fn many_waits_sharing_one_module_path_are_resolved() {
    // 多くの `wait` が同じ `use` の経路を共有しても、輪の有無は同じに決まる（経路は節点ごとに 1 回だけ解く）。
    let n = 3_000;
    let mut nodes: Vec<Value> = (0..n)
        .map(|i| auto(&format!("main/w{i}"), &["main/u0"]))
        .collect();
    for i in 0..n {
        let to = if i + 1 == n {
            "main/end".to_owned()
        } else {
            format!("main/u{}", i + 1)
        };
        nodes.push(json!({
            "uid": format!("main/u{i}"), "scope": "main", "unit": "u", "enter": to,
            "step": { "id": format!("u{i}"), "title": "t" }
        }));
    }
    nodes.push(step("main/end", &[], json!({ "kind": "approve" })));
    assert_eq!(cycle_of(&ir(nodes.clone())), None);
    // 経路の途中（`main/u499`）から最初の `wait` へ戻すと、着地 501 回の輪になる。
    nodes[n + 499]["enter"] = json!("main/w0");
    assert!(cycle_of(&ir(nodes.clone())).is_some());
    // 経路の終わり（着地 3,001 回）から戻すと、上限を超えるので辺に数えない。
    nodes[n + 499]["enter"] = json!("main/u500");
    nodes[2 * n - 1]["enter"] = json!("main/w0");
    assert_eq!(cycle_of(&ir(nodes)), None);
}
