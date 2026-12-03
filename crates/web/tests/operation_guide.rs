//! 操作プロファイルの説明（`op-guide`）への修飾キーの表示の試験（TASK-392 1/2、A11Y-25・D-48・D-79）。
//!
//! 説明の項目が OS ごとに `modifier_label` の語と一致すること、キーごとに 1 項目で貼り付けの案内が 1 か所だけであること
//! （#2295）、ホストの入口・選ぶ欄から束縛値と描画へ届くこと、推定できない OS で Cmd・Ctrl を出さないこと、
//! `role`・`aria` を持たないことを確かめる。
//! 画面での確認は `tools/browser/op-guide.test.mjs`。呼び出し元は CI の `make test` のみである。

use fandhe_frontend_interactive::DirtyTracked;
use fandhe_frontend_wasm_client::{BindingSource, BoundValue};
use fandhe_frontend_wasm_full::render_component_html;
use fandhe_workshop_core::learner_os::LearnerOs;
use fandhe_workshop_web::host::EngineHost;
use fandhe_workshop_web::modifier_key::{
    copy_key_hint, modifier_label, operation_guide, paste_key_hint, KEY_SEP_CLASS, OPERATION_KEYS,
};
use fandhe_workshop_web::parts::Component;

fn copy_of(host: &EngineHost) -> String {
    match host.bound_value("copy_hint") {
        Some(BoundValue::Text(t)) => t,
        other => panic!("copy_hint is not text: {other:?}"),
    }
}

fn choose(host: &mut EngineHost, value: &str) {
    if let Some(a) = EngineHost::decode_action("os", value) {
        host.update(a);
    }
}

/// タグを除いた文字（`textContent` の代わり）。属性値に `>` を含まない描画だけを相手にする。
fn strip_tags(html: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in html.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(c),
            _ => {}
        }
    }
    out
}

/// 描画の `op-guide` の一覧（`<ul ...>...</ul>`）を切り出す。
fn guide_html(html: &str) -> &str {
    let start = html.find("data-testid=\"op-guide\"").expect("op-guide");
    let open = html[..start].rfind('<').expect("open tag");
    let close = html[open..].find("</ul>").expect("close ul") + open;
    &html[open..close]
}

#[test]
fn 説明の項目は_os_ごとの修飾キーの語と一致し_もう一方の語を含まない() {
    for (os, other) in [(LearnerOs::Mac, "Ctrl"), (LearnerOs::Windows, "Cmd")] {
        let g = operation_guide(os).concat();
        let label = modifier_label(os).expect("label");
        assert!(g.contains(&format!("{label}+C")), "{g}");
        assert!(g.contains(&format!("{label}+V")), "{g}");
        assert!(!g.contains(other), "{g}");
        assert!(!g.contains('\u{2318}'), "記号は使わない: {g}");
    }
    let unknown = operation_guide(LearnerOs::Unknown).concat();
    assert!(
        !unknown.contains("Cmd") && !unknown.contains("Ctrl"),
        "{unknown}"
    );
    for os in [LearnerOs::Mac, LearnerOs::Windows, LearnerOs::Unknown] {
        let g = operation_guide(os).concat();
        for word in ["Enter", "Shift+Enter", "Tab", "Esc"] {
            assert!(g.contains(word), "{g}");
        }
    }
}

#[test]
fn 説明はキーごとに_1_項目で_貼り付けの案内は_1_か所だけ() {
    for os in [LearnerOs::Mac, LearnerOs::Windows, LearnerOs::Unknown] {
        let items = operation_guide(os);
        assert_eq!(items[..4], OPERATION_KEYS, "{os:?}");
        assert_eq!(items[4], copy_key_hint(os), "{os:?}");
        assert_eq!(items[5], paste_key_hint(os), "{os:?}");
        let g = items.concat();
        assert_eq!(g.matches("貼り付け").count(), 1, "{g}");
        assert!(g.matches("コピー").count() <= 1, "{g}");
        // キーの項目は「キー: 働き」の形で、1 項目に 1 つのキーだけを書く。
        for (key, item) in ["Enter", "Shift+Enter", "Tab", "Esc"]
            .iter()
            .zip(OPERATION_KEYS)
        {
            assert!(item.starts_with(&format!("{key}: ")), "{item}");
        }
    }
    assert_eq!(copy_key_hint(LearnerOs::Mac), "コピー: Cmd+C");
    assert_eq!(copy_key_hint(LearnerOs::Windows), "コピー: Ctrl+C");
    assert_eq!(copy_key_hint(LearnerOs::Unknown), "");
}

#[test]
fn ホストへ渡した_os_が束縛値と描画に届き_dirty_は立たない() {
    for os in [LearnerOs::Mac, LearnerOs::Windows, LearnerOs::Unknown] {
        let mut host = EngineHost::new();
        host.set_learner_os(os);
        assert_eq!(copy_of(&host), copy_key_hint(os));
        assert!(host.dirty_fields().is_empty(), "{os:?}");
        let html = render_component_html(&host);
        let guide = guide_html(&html);
        assert!(guide.starts_with("<ul"), "{guide}");
        assert!(guide.contains("data-bind-text=\"copy_hint\""), "{guide}");
        assert!(guide.contains("data-bind-text=\"key_hint\""), "{guide}");
        assert!(guide.contains("data-testid=\"key-hint\""), "{guide}");
        assert_eq!(guide.matches("<li").count(), 6, "{guide}");
        // 項目の文字（タグを除いたもの）は「キー: 働き」のまま。4 つの操作のキーは `kbd` の粒で、区切りの「:」は
        // 見た目からだけ隠す（#2277。読み上げと textContent は変えない）。
        let plain = strip_tags(guide);
        for item in operation_guide(os).iter().filter(|i| !i.is_empty()) {
            assert!(plain.contains(item), "{item}\n{guide}");
        }
        for (key, item) in ["Enter", "Shift+Enter", "Tab", "Esc"]
            .iter()
            .zip(OPERATION_KEYS)
        {
            let rest = &item[key.len() + 2..];
            let li =
                format!("<li><kbd>{key}</kbd><span class=\"{KEY_SEP_CLASS}\">:</span> {rest}</li>");
            assert!(guide.contains(&li), "{li}\n{guide}");
        }
        assert_eq!(guide.matches("<kbd>").count(), 4, "{guide}");
        // 貼り付けの案内は説明の中の 1 か所だけ（入力の群に重ねて出さない。#2295）。
        assert_eq!(
            html.matches("data-testid=\"key-hint\"").count(),
            1,
            "{html}"
        );
    }
}

#[test]
fn 選ぶと説明が切り替わり_同じ値と不正な値は何も変えない() {
    let mut host = EngineHost::new();
    host.set_learner_os(LearnerOs::Unknown);
    choose(&mut host, "windows");
    assert_eq!(host.dirty_fields(), ["key_hint", "copy_hint"]);
    assert_eq!(copy_of(&host), copy_key_hint(LearnerOs::Windows));
    choose(&mut host, "mac");
    assert_eq!(host.dirty_fields(), ["key_hint", "copy_hint"]);
    assert_eq!(copy_of(&host), copy_key_hint(LearnerOs::Mac));
    let _ = host.dirty_fields();
    choose(&mut host, "mac");
    choose(&mut host, "linux");
    assert!(host.dirty_fields().is_empty());
    assert_eq!(copy_of(&host), copy_key_hint(LearnerOs::Mac));
}

#[test]
fn 説明の要素は_role_と_aria_を持たず_選ぶ欄は_label_の中にある() {
    let mut host = EngineHost::new();
    host.set_learner_os(LearnerOs::Mac);
    let html = render_component_html(&host);
    let start = html.find("data-testid=\"op-guide\"").expect("op-guide");
    let open = html[..start].rfind('<').expect("open tag");
    let close = html[start..].find('>').expect("close tag") + start;
    let tag = &html[open..close];
    assert!(!tag.contains("role=") && !tag.contains("aria-"), "{tag}");
    let sel = html.find("data-testid=\"os-select\"").expect("os-select");
    let label_open = html[..sel].rfind("<label").expect("label");
    assert!(!html[label_open..sel].contains("</label>"), "{html}");
    assert!(html[label_open..sel].contains("キーの表示"), "{html}");
}
