//! 公開の資料（`docs/examples/` の教材パック 2 つと `docs/cli-guide.md`）が、実行ファイルの出力と食い違わない
//! ことの結合試験（TASK-412、AUTHOR-12）。
//!
//! 作成者はエンジンのソースを読まずに、これらの資料と `fandhe-pack` だけで教材を書く。例が `validate` を通らない、
//! `test` で落ちる、手引きに写した出力が実際と違う、のいずれも資料として壊れているため、CI（`rust-test`）で守る。
//! 試験は fail-closed にする（試験 0 件・転記 0 件・許可リストの外の印は失敗）。文書から取り出した文字列は
//! シェルに渡さず、引数として 1 つずつ渡す。
//!
//! 末尾の `tmpl3_` の試験は、雛形（`template-workshop/`）の最小の教材パックを守る（TASK-770、TMPL-3）。
//! 判定の範囲: 雛形を一時ディレクトリへ複製した直後（`examples/` を除く。エンジンは雛形に無い）の `packs/*/` に、
//! この commit の `fandhe-pack` で `validate` が診断 0 件・`test` が全件合格すること。雛形の `packs/` の教材パックが
//! `docs/examples/` の同名の例とファイルの組・バイト単位で一致すること（ずれを検出することも確かめる）。
//! 限界・範囲外: `ENGINE_REV` の版のエンジンで通ることは `make check-template-engine`、雛形の構成（エンジンのソース・
//! リンクが無いこと）は `make check-template-layout` が見る。雛形の CI からの呼び出しは #1197 の範囲。
//!
//! `tmpl14_` は、雛形の教材パックの開始点の本文に「模擬」の表示と非公式表示の枠（`【非公式表示】`）があり、練習データを
//! 1 つ以上持つことを compile の IR で確かめる（TMPL-14）。【架空】の印は `validate` の `E-FICTIONAL-MARK` が見る。
//! 限界: 文面が適切かと、社内固有の語が 0 件であること（`make check-internal-info`。語の一覧は private）は見ない。

mod common;

#[path = "common/sha256.rs"]
mod sha256;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const PACKS: [&str; 2] = ["minimal-pack", "choice-only-pack"];

fn docs_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs")
}

fn examples_dir() -> PathBuf {
    docs_dir().join("examples")
}

/// 実行ファイルを引数 1 つずつで起動する。
fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_fandhe-pack"))
        .args(args)
        .output()
        .expect("run fandhe-pack")
}

fn pack_arg(name: &str) -> String {
    examples_dir().join(name).to_string_lossy().into_owned()
}

fn stdout(o: &Output) -> String {
    String::from_utf8(o.stdout.clone()).expect("utf-8 stdout")
}

/// `validate` が診断 0 件・終了コード 0 で、出力が `OK:` の 1 行だけであることを確かめる。
fn assert_validates(name: &str, pack: &str) {
    let o = run(&["validate", pack]);
    assert_eq!(o.status.code(), Some(0), "{name}: exit code");
    assert!(o.stderr.is_empty(), "{name}: stderr must be empty");
    let out = stdout(&o);
    assert_eq!(out.lines().count(), 1, "{name}: exactly one line: {out}");
    assert!(out.starts_with("OK: 診断 0 件（"), "{name}: {out}");
}

#[test]
fn author12_examples_validate_with_zero_diagnostics() {
    for name in PACKS {
        assert_validates(name, &pack_arg(name));
    }
}

/// `模範解答: N/N 完走` のような `<ラベル>: A/B ...` の行から A と B を取り出す。
fn ratio(out: &str, label: &str) -> (u32, u32) {
    let line = out
        .lines()
        .find(|l| l.starts_with(label))
        .unwrap_or_else(|| panic!("missing line {label}: {out}"));
    let rest = line[label.len()..].trim_start();
    let frac = rest.split_whitespace().next().expect("fraction");
    let (a, b) = frac.split_once('/').expect("a/b");
    (
        a.parse().expect("numerator"),
        b.parse().expect("denominator"),
    )
}

/// `test` が終了コード 0 で、模範解答の完走（1 件以上）と誤入力の分類が全件合格であることを確かめる。
fn assert_passes_test(name: &str, pack: &str) {
    let o = run(&["test", pack]);
    let out = stdout(&o);
    assert_eq!(o.status.code(), Some(0), "{name}: exit code: {out}");
    assert!(o.stderr.is_empty(), "{name}: stderr must be empty");
    assert!(
        !out.lines().any(|l| l.starts_with("FAIL ")),
        "{name}: FAIL line: {out}"
    );
    assert!(
        !out.lines().any(|l| l.contains("E-")),
        "{name}: diagnostic line: {out}"
    );
    let (done, total) = ratio(&out, "模範解答:");
    assert!(
        total >= 1,
        "{name}: no playthrough ran (0 tests are not a pass)"
    );
    assert_eq!(done, total, "{name}: playthroughs");
    let (ok, all) = ratio(&out, "誤入力:");
    assert_eq!(ok, all, "{name}: error inputs");
}

#[test]
fn author12_examples_pass_test() {
    for name in PACKS {
        assert_passes_test(name, &pack_arg(name));
    }
}

#[test]
fn author12_examples_compile() {
    for name in PACKS {
        let o = run(&["compile", &pack_arg(name)]);
        assert_eq!(o.status.code(), Some(0), "{name}: exit code");
        assert!(o.stderr.is_empty(), "{name}: stderr must be empty");
        let out = stdout(&o);
        assert!(out.trim_start().starts_with('{'), "{name}: IR is JSON");
    }
}

#[test]
fn author12_examples_are_the_two_named_packs() {
    let mut dirs = BTreeSet::new();
    for e in std::fs::read_dir(examples_dir()).expect("read examples") {
        let e = e.expect("entry");
        if e.file_type().expect("type").is_dir() {
            dirs.insert(e.file_name().to_string_lossy().into_owned());
        }
    }
    let want: BTreeSet<String> = PACKS.iter().map(|s| s.to_string()).collect();
    assert_eq!(dirs, want);

    // 選択肢と画面操作だけで進む例は、コマンドも自然文も入力方式に持たない。
    let ir = stdout(&run(&["compile", &pack_arg("choice-only-pack")]));
    for banned in ["\"command\"", "\"text\""] {
        assert!(
            !ir.contains(&format!("\"kind\": {banned}")),
            "choice-only-pack must not use input.kind {banned}"
        );
    }
    let chapter = std::fs::read_to_string(
        examples_dir().join("choice-only-pack/chapters/c-pick/chapter.yaml"),
    )
    .expect("chapter.yaml");
    assert!(!chapter.contains("kind: command") && !chapter.contains("kind: text"));
}

/// 例の README の「`choice-only-pack` の扱い」節を返す。SECOND-17（D-92）の決定の反映が
/// 公開の資料から落ちないように、節と語の有無を下の試験が守る。
fn choice_section(md: &str) -> &str {
    let start = md
        .find("## `choice-only-pack` の扱い")
        .expect("choice-only-pack section");
    let rest = &md[start + 3..];
    let end = rest.find("\n## ").map_or(md.len(), |i| start + 3 + i);
    &md[start..end]
}

#[test]
fn second17_examples_readme_states_similarity_and_limit() {
    let md = std::fs::read_to_string(examples_dir().join("README.md")).expect("examples README");
    let sec = choice_section(&md);
    for w in [
        "D-92",
        "SECOND-17",
        "pack` の欄の並び",
        "reading",
        "hidden",
        "rj-",
        "defaults",
        "形式 B と語彙が決める部分",
        "否定できません",
    ] {
        assert!(sec.contains(w), "section must mention {w:?}");
    }
}

#[test]
fn second17_examples_mentions_resolve() {
    let root = docs_dir().join("..");
    let readme = std::fs::read_to_string(examples_dir().join("README.md")).expect("README");
    let guide = std::fs::read_to_string(docs_dir().join("cli-guide.md")).expect("cli-guide");
    for (md, in_examples) in [(&readme, true), (&guide, false)] {
        for (n, part) in md.split('`').enumerate() {
            if n % 2 == 0 || part.contains(['<', '>', '*', ' ']) || part.contains("..") {
                continue;
            }
            let repo = ["docs/", "crates/", "tools/", "scripts/"]
                .iter()
                .any(|p| part.starts_with(p));
            let ex = in_examples
                && (part.starts_with("minimal-pack/") || part.starts_with("choice-only-pack/"));
            if repo {
                assert!(root.join(part).exists(), "dangling mention: {part}");
            } else if ex {
                assert!(
                    examples_dir().join(part).exists(),
                    "dangling mention: {part}"
                );
            }
        }
    }
}

fn collect_files(dir: &Path, base: &Path, out: &mut BTreeSet<String>) {
    for e in std::fs::read_dir(dir).expect("read dir") {
        let e = e.expect("entry");
        let p = e.path();
        let ty = e.file_type().expect("type");
        if ty.is_dir() {
            collect_files(&p, base, out);
        } else if ty.is_file() {
            let rel = p
                .strip_prefix(base)
                .expect("prefix")
                .to_string_lossy()
                .into_owned();
            if rel != "MANIFEST.sha256" {
                out.insert(rel);
            }
        }
    }
}

#[test]
fn author12_examples_manifest_matches() {
    let base = examples_dir();
    let text = std::fs::read_to_string(base.join("MANIFEST.sha256")).expect("manifest");
    let mut listed = BTreeSet::new();
    for line in text.lines() {
        let (hash, path) = line.split_once("  ").expect("<hash>  <path>");
        assert_eq!(hash.len(), 64, "hash length: {line}");
        assert!(
            hash.bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
            "lowercase hex: {line}"
        );
        assert!(
            !path.is_empty() && !path.starts_with('/') && !path.split('/').any(|s| s == ".."),
            "relative path without ..: {line}"
        );
        let bytes = std::fs::read(base.join(path)).expect("listed file exists");
        assert_eq!(sha256::hex(&sha256::sha256(&bytes)), hash, "{path}");
        assert!(listed.insert(path.to_string()), "duplicate: {path}");
    }
    let mut actual = BTreeSet::new();
    collect_files(&base, &base, &mut actual);
    assert_eq!(listed, actual, "MANIFEST.sha256 must list every file");
}

/// 手引きの `<!-- cli-guide-run: <command> <pack-name> -->` の直後の text ブロックを集める。
fn transcripts(md: &str) -> Vec<(String, String, String)> {
    let lines: Vec<&str> = md.lines().collect();
    let mut found = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        let Some(rest) = l.strip_prefix("<!-- cli-guide-run:") else {
            continue;
        };
        let rest = rest.strip_suffix("-->").expect("marker closes").trim();
        let (cmd, name) = rest.split_once(' ').expect("<command> <pack-name>");
        assert!(
            ["validate", "test", "vocab", "metrics"].contains(&cmd),
            "command not allowed: {cmd}"
        );
        assert!(PACKS.contains(&name), "pack not allowed: {name}");
        assert_eq!(
            lines.get(i + 1).copied(),
            Some("```text"),
            "block after marker"
        );
        let mut body = String::new();
        let mut closed = false;
        for b in &lines[i + 2..] {
            if *b == "```" {
                closed = true;
                break;
            }
            body.push_str(b);
            body.push('\n');
        }
        assert!(closed, "block closes");
        found.push((cmd.to_string(), name.to_string(), body));
    }
    found
}

#[test]
fn author12_cli_guide_transcripts_match() {
    let md = std::fs::read_to_string(docs_dir().join("cli-guide.md")).expect("cli-guide.md");
    let all = transcripts(&md);
    assert!(!all.is_empty(), "no transcripts (fail-closed)");
    for (cmd, name, body) in all {
        let o = run(&[&cmd, &pack_arg(&name)]);
        assert_eq!(stdout(&o), body, "{cmd} {name}");
    }
}

fn template_dir() -> PathBuf {
    docs_dir().join("../template-workshop")
}

/// 雛形の `packs/` に置く教材パック。どれも `docs/examples/` の同名の例の写しである。
const TEMPLATE_PACKS: [&str; 1] = ["minimal-pack"];

/// 2 つのディレクトリの間で、片方にしか無いファイルと中身の違うファイルの相対パスを返す（空なら一致）。
fn tree_mismatches(a: &Path, b: &Path) -> Vec<String> {
    let (mut fa, mut fb) = (BTreeSet::new(), BTreeSet::new());
    collect_files(a, a, &mut fa);
    collect_files(b, b, &mut fb);
    let mut out = Vec::new();
    for rel in fa.union(&fb) {
        let same = fa.contains(rel)
            && fb.contains(rel)
            && std::fs::read(a.join(rel)).expect("read")
                == std::fs::read(b.join(rel)).expect("read");
        if !same {
            out.push(rel.clone());
        }
    }
    out
}

/// ディレクトリ直下の項目の名前を返す。
fn entries(dir: &Path) -> BTreeSet<String> {
    std::fs::read_dir(dir)
        .expect("read dir")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .collect()
}

#[test]
fn tmpl3_template_packs_match_examples() {
    let packs = template_dir().join("packs");
    let want: BTreeSet<String> = TEMPLATE_PACKS.iter().map(|s| s.to_string()).collect();
    assert_eq!(
        entries(&packs),
        want,
        "template packs/ must hold only the copied examples"
    );
    for name in TEMPLATE_PACKS {
        let got = tree_mismatches(&packs.join(name), &examples_dir().join(name));
        assert!(
            got.is_empty(),
            "{name}: differs from docs/examples: {got:?}"
        );
    }
}

/// ずれの対照: 写しに加える変更と、検出されるはずの相対パスの組。
type Drift = (&'static str, fn(&Path));

#[test]
fn tmpl3_pack_drift_is_detected() {
    let src = examples_dir().join("minimal-pack");
    let edits: [Drift; 3] = [
        ("chapters/c-mini/chapter.yaml", |d| {
            let p = d.join("chapters/c-mini/chapter.yaml");
            let mut b = std::fs::read(&p).expect("read");
            b.push(b'\n');
            std::fs::write(p, b).expect("write");
        }),
        ("fixtures/item.txt", |d| {
            std::fs::remove_file(d.join("fixtures/item.txt")).expect("remove");
        }),
        ("extra.md", |d| {
            std::fs::write(d.join("extra.md"), "x\n").expect("write")
        }),
    ];
    for (rel, edit) in edits {
        let t = common::Tmp::new("tmpl3-drift");
        common::copy_dir(&src, &t.0);
        assert!(
            tree_mismatches(&t.0, &src).is_empty(),
            "a plain copy must match"
        );
        edit(&t.0);
        assert_eq!(
            tree_mismatches(&t.0, &src),
            [rel],
            "{rel}: drift must be reported"
        );
    }
}

#[test]
fn tmpl3_copied_template_validates_and_tests() {
    // 作成者が雛形を複製する場面を写す。examples/ はエンジン repo の中だけのもので、複製する対象に含めない。
    let t = common::Tmp::new("tmpl3-copy");
    for name in entries(&template_dir()) {
        if name == "examples" {
            continue;
        }
        let (src, dst) = (template_dir().join(&name), t.0.join(&name));
        if src.is_dir() {
            common::copy_dir(&src, &dst);
        } else {
            std::fs::copy(&src, &dst).expect("copy");
        }
    }
    let packs: Vec<String> = entries(&t.0.join("packs"))
        .into_iter()
        .filter(|n| t.0.join("packs").join(n).join("workshop.yaml").is_file())
        .collect();
    assert_eq!(
        packs, TEMPLATE_PACKS,
        "packs with workshop.yaml (0 packs are not a pass)"
    );
    for name in &packs {
        let p = t.0.join("packs").join(name).to_string_lossy().into_owned();
        assert_validates(name, &p);
        assert_passes_test(name, &p);
    }
}

/// `tmpl16_`: 雛形の教材パックの写しで、宣言より新しい語彙を使うと教材テスト（`validate`・`test`）が
/// `E-VOCAB-MISMATCH` で落ちる（TMPL-16）。検査の中身は `vocab_declaration.rs`（TASK-59）が持つ。ここでは雛形が
/// `pack.vocab` を宣言しており、複製した教材 repo で検査が働くことだけを見る。宣言の無い教材は検査されない
/// （`make check-template-engine` の R4 が拒否する）。
#[test]
fn tmpl16_vocab_mismatch_fails_the_pack_test() {
    let t = common::Tmp::new("tmpl16-vocab");
    common::copy_dir(&template_dir().join("packs/minimal-pack"), &t.0);
    let y = t.0.join("workshop.yaml");
    let src = std::fs::read_to_string(&y).expect("read");
    let declared = "vocab: \"1.0\" }";
    assert!(
        src.contains(declared),
        "the template pack declares vocab 1.0"
    );
    // pack.fast_forward は語彙 1.9。宣言 1.0 のままで使う
    std::fs::write(
        &y,
        src.replace(declared, "vocab: \"1.0\", fast_forward: true }"),
    )
    .expect("write");
    let p = t.0.to_string_lossy().into_owned();
    for cmd in ["validate", "test"] {
        let o = run(&[cmd, &p]);
        assert_eq!(o.status.code(), Some(1), "{cmd}: exit code");
        assert!(
            stdout(&o).contains("E-VOCAB-MISMATCH"),
            "{cmd}: {}",
            stdout(&o)
        );
    }
}

/// 開始点ごとに、開始の Step の本文（compile の `body_doc`）の文字を連ねたものを返す。
fn start_body_texts(pack: &Path) -> (Vec<String>, usize) {
    let o = run(&["compile", &pack.to_string_lossy()]);
    assert!(o.status.success(), "compile {}", pack.display());
    let ir: serde_json::Value = serde_json::from_slice(&o.stdout).expect("ir json");
    fn texts(v: &serde_json::Value, out: &mut String) {
        match v {
            serde_json::Value::Object(m) => {
                if let Some(serde_json::Value::String(t)) = m.get("text") {
                    out.push_str(t);
                }
                m.values().for_each(|c| texts(c, out));
            }
            serde_json::Value::Array(a) => a.iter().for_each(|c| texts(c, out)),
            _ => {}
        }
    }
    let nodes = ir["nodes"].as_array().expect("nodes");
    let starts = ir["starts"].as_array().expect("starts");
    let bodies = starts
        .iter()
        .map(|s| {
            let n = nodes
                .iter()
                .find(|n| n["uid"] == s["node"])
                .expect("start node");
            let mut out = String::new();
            texts(&n["body_doc"], &mut out);
            out
        })
        .collect();
    let fixtures = ir["fixtures"].as_object().map_or(0, |m| m.len());
    (bodies, fixtures)
}

/// 本文が「模擬」の表示と非公式表示の枠を持たないときの理由を返す（空なら合格）。
fn tmpl14_missing(body: &str) -> Vec<&'static str> {
    [("mock", "模擬"), ("unofficial frame", "【非公式表示】")]
        .into_iter()
        .filter(|(_, w)| !body.contains(w))
        .map(|(name, _)| name)
        .collect()
}

#[test]
fn tmpl14_template_packs_show_mock_and_unofficial_frame() {
    for name in TEMPLATE_PACKS {
        let (bodies, fixtures) = start_body_texts(&template_dir().join("packs").join(name));
        assert!(!bodies.is_empty(), "{name}: no starts (fail-closed)");
        for b in &bodies {
            assert!(
                tmpl14_missing(b).is_empty(),
                "{name}: {:?}",
                tmpl14_missing(b)
            );
        }
        // 練習データが 0 件だと E-FICTIONAL-MARK の検査が空回りする。
        assert!(fixtures > 0, "{name}: no fixtures");
    }
    let readme = std::fs::read_to_string(template_dir().join("README.md")).expect("README");
    assert!(
        readme.contains("\n## 非公式表示\n"),
        "README lacks the section"
    );
}

#[test]
fn tmpl14_missing_notice_is_detected() {
    let t = common::Tmp::new("tmpl14-drop");
    common::copy_dir(&template_dir().join("packs/minimal-pack"), &t.0);
    std::fs::write(t.0.join("chapters/c-mini/st-hello.md"), "本文\n").expect("write");
    let (bodies, _) = start_body_texts(&t.0);
    assert_eq!(tmpl14_missing(&bodies[0]), ["mock", "unofficial frame"]);
}
