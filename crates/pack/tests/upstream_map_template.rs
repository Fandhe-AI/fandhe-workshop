//! 上流を参照しない教材で対応表を空にできることの固定（TASK-784、TMPL-15・UMAP-4・D-70）。
//!
//! 決定（D-70）は「対応表を語彙の欄にせず、教材 repo の読み込まれない別の文書に置く」である。欄を持たない決定なので、
//! 本試験は読み込まれない文書での代用が失敗にならないことを、雛形の最小の教材パック（`packs/minimal-pack`）と
//! 第 2 教材（`examples/review-request`）の写しで確かめる。
//!
//! 判定の範囲: 教材パックの中の `docs/` に対応表の文書を置かない・空・ヘッダだけ・参照版の commit を書いた行つき、
//! のどれでも `validate` が診断 0 件、`test` が終了コード 0、`compile` の IR が置かない場合とバイト単位で同じで、
//! 文書の値が IR と `validate`・`test` の出力に写らないこと。教材パックの中に置く形は、雛形が定める置き場（教材 repo の
//! 直下の `docs/`。`docs/template-layout.md`）より厳しい場面で、外に置く場合はエンジンが読む範囲に入らない。
//! 限界・範囲外: 対応表と Step ID の突き合わせは教材 repo の教材テストと `tools/upstream-impact.mjs` の担当
//! （`upstream_map_gap.rs` の `pack46_`）。`ENGINE_REV` の版のエンジンで通ることは `make check-template-engine` が見る。
//! 試験では `unwrap` を使ってよい。

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

use common::{copy_dir, Tmp};
use fandhe_workshop_pack::compile::compile_dir;
use fandhe_workshop_pack::validate::validate_dir;
use fandhe_workshop_pack::vocab_report::report_dir;

const MAP_PATH: &str = "docs/upstream-map.csv";
const SENTINEL: &str = "TMPL15-SENTINEL";
const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

fn template(rel: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../template-workshop")
        .join(rel)
}

/// 上流を参照しない教材 2 つ（雛形の最小の教材パックと第 2 教材）。
fn packs() -> [(&'static str, PathBuf); 2] {
    [
        ("minimal-pack", template("packs/minimal-pack")),
        ("review-request", template("examples/review-request")),
    ]
}

/// 参照する教材の行: `vocab` の表の最初の Step に、参照名と参照版の commit を書く。
fn referencing_map(pack: &Path) -> String {
    let table = report_dir(pack).unwrap();
    let row = table
        .lines()
        .skip(1)
        .find(|l| !l.starts_with('#') && l.split(',').count() == 4)
        .expect("at least one step row");
    let mut cols = row.split(',');
    let (scope, step) = (cols.next().unwrap(), cols.next().unwrap());
    format!("scope,step,ref,commit,lines\n{scope},{step},upstream-a,{COMMIT},{SENTINEL}\n")
}

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_fandhe-pack"))
}

#[test]
fn tmpl15_upstream_map_document_does_not_affect_packs() {
    for (name, src) in packs() {
        assert!(src.join("workshop.yaml").is_file(), "{name}: pack missing");
        let base = compile_dir(&src).unwrap();
        let variants = [
            ("absent", None),
            ("empty", Some(String::new())),
            ("header-only", Some("scope,step,ref\n".to_string())),
            ("referencing", Some(referencing_map(&src))),
        ];
        for (label, map) in variants {
            let t = Tmp::new("tmpl15");
            copy_dir(&src, &t.0);
            if let Some(body) = &map {
                t.put(MAP_PATH, body.as_bytes());
            }
            assert!(validate_dir(&t.0).is_empty(), "{name}/{label}: diagnostics");
            let ir = compile_dir(&t.0).unwrap();
            assert!(ir == base, "{name}/{label}: IR differs");
            for cmd in ["validate", "test"] {
                let o = bin().arg(cmd).arg(&t.0).output().unwrap();
                assert_eq!(o.status.code(), Some(0), "{name}/{label}: {cmd} exit");
                for s in [&o.stdout, &o.stderr] {
                    assert!(
                        !String::from_utf8_lossy(s).contains(SENTINEL),
                        "{name}/{label}: {cmd}"
                    );
                }
            }
            assert!(
                !String::from_utf8_lossy(&ir).contains(SENTINEL),
                "{name}/{label}: IR"
            );
        }
    }
}

/// 対照: 参照する教材の文書が実際に置かれ、番兵を含むこと（置き忘れで素通りしない）。
#[test]
fn tmpl15_referencing_map_holds_commit_and_sentinel() {
    for (name, src) in packs() {
        let map = referencing_map(&src);
        assert_eq!(map.lines().count(), 2, "{name}");
        assert!(map.contains(COMMIT) && map.contains(SENTINEL), "{name}");
        let t = Tmp::new("tmpl15-ctl");
        copy_dir(&src, &t.0);
        t.put(MAP_PATH, map.as_bytes());
        assert_eq!(std::fs::read_to_string(t.0.join(MAP_PATH)).unwrap(), map);
    }
}
