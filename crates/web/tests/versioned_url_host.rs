//! 版つき URL で受講を続けられること（TASK-178 1/2。VER-9・VER-10・DLV-26）の native の試験。
//!
//! 版つき URL は「同じ配信の区間の下に置いた、旧版の配信物の凍結した写し」である。ここでは、その前提の 2 点を
//! ホストの層で固定する。(1) 旧版の URL と最新版の URL は履歴の鍵が一致し、別の先頭区間の URL とは一致しない（D-56）。
//! (2) 同じ履歴を、最新版のホストは表示だけ（保存しない）で開き、旧版のホストは変換なしで開いて続きを保存でき、
//! 続けた履歴を最新版が開いても表示だけのまま壊れない。(3) 最新版の復習画面は、旧版の URL へのリンクを
//! `content_major` で根に区間があるときだけ出す（REVIEW-8）。(4) リンクには旧版が無いときの結果を、リンクが無いときは
//! 続きを開ける版が無いことを案内する（#1115）。ブラウザでの往復は `tools/browser/versioned-url.test.mjs`。
//! 失敗の文には件数・真偽・固定のコードだけを出す（履歴の中身を出さない）。試験では `unwrap` を使ってよい。

use std::path::PathBuf;

use fandhe_frontend_interactive::Component;
use fandhe_frontend_wasm_full::render_component_html;
use fandhe_workshop_contract::load_reason::LoadReason;
use fandhe_workshop_contract::storage::{DeliveryScope, HistoryKey};
use fandhe_workshop_core::history_envelope::build_envelope;
use fandhe_workshop_core::history_export::export_bytes;
use fandhe_workshop_core::history_load::{parse_history_envelope, parse_history_json};
use fandhe_workshop_core::history_replay::replay_legacy;
use fandhe_workshop_core::{load_ir, Session, SessionState};
use fandhe_workshop_web::engine_parts::standard_registry;
use fandhe_workshop_web::history_export::ExportGate;
use fandhe_workshop_web::host::{BootKind, EngineHost, HostAction};
use fandhe_workshop_web::review_screen::{NO_OLD_VERSION_NOTE, OLD_VERSION_MISSING_NOTE};

fn testdata() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata")
}

/// `min-3step` の `pack.version` を変え、先頭以外の開始点 `s-2` を足した IR。同じ `pack.id`・開始点なので、
/// 履歴の鍵は版に依らない。
fn ir_json(version: &str) -> Vec<u8> {
    let bytes = std::fs::read(testdata().join("engine-event-consistency/test-data/min-3step.json"))
        .unwrap();
    let mut v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    v["pack"]["version"] = serde_json::json!(version);
    v["starts"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({"id": "s-2", "node": "main/st-1", "effects": []}));
    v["pack"]["vocab"] = serde_json::json!("1.2");
    serde_json::to_vec(&v).unwrap()
}

fn initial() -> SessionState {
    let v: serde_json::Value = serde_json::from_slice(
        &std::fs::read(testdata().join("contract/event-sequence.json")).unwrap(),
    )
    .unwrap();
    serde_json::from_value(v["initial"].clone()).unwrap()
}

fn host(version: &str) -> EngineHost {
    let ir = load_ir(&ir_json(version)).unwrap();
    EngineHost::with_session(Session::from_state(ir, initial()), standard_registry()).unwrap()
}

/// `version` の教材で書いた履歴（`ops` は空でない）。開始点は見本の記録のまま（先頭の開始点）。
fn history(version: &str) -> Vec<u8> {
    history_from(version, None)
}

/// `version` の教材で、開始点 `start`（`None` なら見本の記録の開始点）から書いた履歴。
fn history_from(version: &str, start: Option<&str>) -> Vec<u8> {
    let ir = load_ir(&ir_json(version)).unwrap();
    let sample = std::fs::read(testdata().join("contract/history/two-rounds.json")).unwrap();
    let env = parse_history_envelope(parse_history_json(&sample).unwrap()).unwrap();
    let (state, ops) = replay_legacy(&ir, initial(), &env.ops).unwrap();
    let built = build_envelope(&ir, start.unwrap_or(&env.start), ops, state).unwrap();
    export_bytes(&built).unwrap()
}

fn act(name: &str, payload: &str) -> HostAction {
    EngineHost::decode_action(name, payload).unwrap()
}

fn content_version(bytes: &[u8]) -> String {
    let v: serde_json::Value = serde_json::from_slice(bytes).unwrap();
    v["versions"]["content"].as_str().unwrap().to_owned()
}

fn op_count(bytes: &[u8]) -> usize {
    let v: serde_json::Value = serde_json::from_slice(bytes).unwrap();
    v["ops"].as_array().unwrap().len()
}

fn exported(h: &mut EngineHost) -> Vec<u8> {
    match h.export_live() {
        ExportGate::Ready(b) => b,
        _ => panic!("書き出しの関門が開かない"),
    }
}

#[test]
fn 旧版の_url_は最新版と同じ鍵で_別の先頭区間とは別の鍵() {
    let key = |p: &str| {
        HistoryKey::for_pack(DeliveryScope::from_pathname(p), "min-3step", "s-1").render()
    };
    assert_eq!(key("/repo/"), key("/repo/v1/"), "版つき URL が別の鍵");
    assert_eq!(key("/repo/"), key("/repo/v1/index.html"));
    assert_ne!(
        key("/repo/"),
        key("/repo-v1/"),
        "対照: 別の先頭区間が同じ鍵"
    );
    assert_ne!(key("/repo/"), key("/"), "対照: 根の配信が同じ鍵");
}

#[test]
fn 最新版は表示だけで開き_保存しない() {
    let saved = history("1.0.0");
    let mut latest = host("2.0.0");
    assert_eq!(latest.boot(Some(&saved)), BootKind::NotOpened);
    assert_eq!(
        latest.model().view_only_reason(),
        Some(LoadReason::ContentMajor)
    );
    latest.update(act("draft", "/make-note first-note"));
    latest.update(act("submit", ""));
    assert!(
        latest.history_to_save().is_none(),
        "表示だけで保存の値が出た"
    );
    assert_eq!(
        exported(&mut latest),
        saved,
        "書き出しが読み込んだ履歴と違う"
    );
}

#[test]
fn 旧版は変換なしで開き_続きを旧版のまま追記して保存する() {
    let saved = history("1.0.0");
    let before_ops = op_count(&saved);
    let mut old = host("1.0.0");
    assert_ne!(
        old.boot(Some(&saved)),
        BootKind::NotOpened,
        "旧版が開かない"
    );
    assert_eq!(old.model().view_only_reason(), None);
    old.update(act("draft", "/make-note first-note"));
    old.update(act("submit", ""));
    assert!(old.history_to_save().is_some(), "続きの保存の値が出ない");
    let continued = exported(&mut old);
    assert_eq!(content_version(&continued), "1.0.0", "教材の版が旧版のまま");
    assert!(op_count(&continued) > before_ops, "ops が増えない");

    // 続けた履歴を最新版が開いても表示だけのままで、書き換えない。
    let mut latest = host("2.0.0");
    assert_eq!(latest.boot(Some(&continued)), BootKind::NotOpened);
    assert_eq!(
        latest.model().view_only_reason(),
        Some(LoadReason::ContentMajor)
    );
    assert_eq!(exported(&mut latest), continued);
}

/// 復習画面の旧版のリンクの `href`。無ければ `None`。
fn old_link(h: &EngineHost) -> Option<String> {
    let html = render_component_html(h);
    let at = html.find(r#"data-testid="review-old-version""#)?;
    let open = html[..at].rfind("<a ")?;
    let tag = &html[open..html[open..].find('>')? + open];
    let href = tag.split(r#"href=""#).nth(1)?;
    Some(href[..href.find('"')?].to_owned())
}

/// 復習画面の旧版の案内の文。無ければ `None`。
fn old_note(h: &EngineHost) -> Option<&'static str> {
    let html = render_component_html(h);
    let notes = [OLD_VERSION_MISSING_NOTE, NO_OLD_VERSION_NOTE];
    let found: Vec<_> = notes.into_iter().filter(|n| html.contains(n)).collect();
    assert!(found.len() <= 1, "案内が 2 つ出た");
    found.first().copied()
}

/// 先頭の開始点 `s-1` の記録でも `?start=` を付ける。主版を上げた旧版は先頭が違いうるため（SAVE-14・DLV-9）。
#[test]
fn 最新版の復習画面は旧版の_url_へのリンクを出す() {
    let saved = history("1.0.0");
    let mut latest = host("2.0.0");
    latest.set_delivery_scope(DeliveryScope::from_pathname("/repo/"));
    assert_eq!(latest.boot(Some(&saved)), BootKind::NotOpened);
    assert_eq!(old_link(&latest).as_deref(), Some("/repo/v1/?start=s-1"));
    assert_eq!(old_note(&latest), Some(OLD_VERSION_MISSING_NOTE));

    // 対照: 根へ置いた配信は旧版の写しと鍵が分かれるので出さない（D-56）。
    let mut root = host("2.0.0");
    root.set_delivery_scope(DeliveryScope::from_pathname("/"));
    assert_eq!(root.boot(Some(&saved)), BootKind::NotOpened);
    assert!(render_component_html(&root).contains(r#"data-mode="view_only""#));
    assert_eq!(old_link(&root), None, "根の配信で旧版のリンクが出た");
    assert_eq!(old_note(&root), Some(NO_OLD_VERSION_NOTE));

    // 対照: 記録の方が新しい主版なら旧版ではないので出さない。
    let mut older = host("1.0.0");
    older.set_delivery_scope(DeliveryScope::from_pathname("/repo/v1/"));
    assert_eq!(older.boot(Some(&history("2.0.0"))), BootKind::NotOpened);
    assert_eq!(
        older.model().view_only_reason(),
        Some(LoadReason::ContentMajor)
    );
    assert_eq!(old_link(&older), None, "新しい記録で旧版のリンクが出た");
    assert_eq!(old_note(&older), Some(NO_OLD_VERSION_NOTE));

    // 復習を閉じて開き直しても同じリンクが出る。
    latest.update(HostAction::ToggleReview);
    assert_eq!(old_link(&latest), None);
    assert_eq!(old_note(&latest), None);
    latest.update(HostAction::ToggleReview);
    assert_eq!(old_link(&latest).as_deref(), Some("/repo/v1/?start=s-1"));
}

/// 先頭以外の開始点から始めた記録は、旧版のリンクに `?start=` を引き継ぐ。履歴の鍵は開始点ごとに分かれる
/// （SAVE-14・DLV-9）ので、付けないと旧版が先頭の開始点で開き、記録の続きが戻らない。
#[test]
fn 先頭以外の開始点の記録は旧版のリンクに開始点を引き継ぐ() {
    let mut latest = host("2.0.0");
    latest.set_delivery_scope(DeliveryScope::from_pathname("/site/"));
    assert_eq!(
        latest.boot(Some(&history_from("1.0.0", Some("s-2")))),
        BootKind::NotOpened
    );
    assert_eq!(old_link(&latest).as_deref(), Some("/site/v1/?start=s-2"));
}
