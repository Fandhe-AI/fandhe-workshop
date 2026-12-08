//! 雛形の README の「作成者向けの資料」の表に、必須の資料へのリンクが表示される形で載っていることの試験（#2495）。
//!
//! 判定の範囲: README を pulldown-cmark（表の拡張あり）で読み、節「作成者向けの資料」の中の表のセルにある `Link` の
//! 行き先が、必須の資料の URL（`ENGINE_REV` の commit に固定）と完全一致するかを見る。コード表記・字下げのコード・
//! フェンス・HTML（コメントを含む）の中は `Link` にならず、画像は `Image` なので数えない。
//! 限界: リンクの文字が空でも数える。表の列・行の意味は見ない。リンク先が commit にあることは
//! `scripts/check-template-docs.sh` の N4 が見る。
//! 必須の資料の一覧の正はこのファイルの [`REQUIRED`]。

use std::fs;
use std::path::Path;

use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};

/// 必須の資料（エンジン repo の中のパス）。
const REQUIRED: [&str; 5] = [
    "docs/schema-format-b.md",
    "docs/vocabulary/README.md",
    "docs/diagnostics.md",
    "docs/cli-guide.md",
    "docs/known-gaps.md",
];
const SECTION: &str = "作成者向けの資料";

fn template(rel: &str) -> String {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../template-workshop")
            .join(rel),
    )
    .unwrap()
}

fn url(rev: &str, path: &str) -> String {
    format!("https://github.com/Fandhe-AI/fandhe-workshop/blob/{rev}/{path}")
}

/// 節 [`SECTION`] の表のセルにある `Link` の行き先。
fn table_links(md: &str) -> Vec<String> {
    let mut out = Vec::new();
    let (mut in_section, mut heading, mut heading_text) =
        (false, None::<HeadingLevel>, String::new());
    let mut cell = 0u32;
    for ev in Parser::new_ext(md, Options::ENABLE_TABLES) {
        match ev {
            Event::Start(Tag::Heading { level, .. }) => {
                heading = Some(level);
                heading_text.clear();
            }
            Event::Text(t) | Event::Code(t) if heading.is_some() => heading_text.push_str(&t),
            Event::End(TagEnd::Heading(level)) => {
                if level <= HeadingLevel::H2 {
                    in_section = heading_text.trim() == SECTION;
                }
                heading = None;
            }
            Event::Start(Tag::TableCell) => cell += 1,
            Event::End(TagEnd::TableCell) => cell -= 1,
            Event::Start(Tag::Link { dest_url, .. }) if in_section && cell > 0 => {
                out.push(dest_url.into_string());
            }
            _ => {}
        }
    }
    out
}

/// 表に載っていない必須の資料のパス。
fn missing(md: &str, rev: &str) -> Vec<&'static str> {
    let links = table_links(md);
    REQUIRED
        .into_iter()
        .filter(|p| !links.contains(&url(rev, p)))
        .collect()
}

#[test]
fn readme_links_required_docs_in_table() {
    let rev = template("ENGINE_REV");
    let rev = rev.trim();
    assert_eq!(missing(&template("README.md"), rev), Vec::<&str>::new());
}

/// 必須の資料の行を 1 つずつ書き替えると、その資料だけが欠けたと判定される。
#[test]
fn rewritten_links_are_not_counted() {
    let md = template("README.md");
    let rev = template("ENGINE_REV");
    let rev = rev.trim();
    let heading = format!("## {SECTION}\n");
    let table_start = md.find("\n| 資料").unwrap() + 1;
    let table_end = table_start + md[table_start..].find("\n\n").unwrap() + 1;
    for path in REQUIRED {
        let u = url(rev, path);
        let start = md.find(&format!("]({u})")).unwrap();
        let open = md[..start].rfind('[').unwrap();
        let link = &md[open..start + u.len() + 3];
        let row_start = md[..open].rfind('\n').unwrap() + 1;
        let row_end = row_start + md[row_start..].find('\n').unwrap() + 1;
        let without_row = format!("{}{}", &md[..row_start], &md[row_end..]);
        let moved =
            |block: &str| without_row.replacen(&heading, &format!("{heading}\n{block}\n"), 1);
        let cases = [
            ("code", md.replacen(link, &format!("`{link}`"), 1)),
            ("image", md.replacen(link, &format!("!{link}"), 1)),
            (
                "inline-comment",
                md.replacen(link, &format!("<!-- {link} -->"), 1),
            ),
            (
                "table-comment",
                format!(
                    "{}<!--\n{}-->\n{}",
                    &md[..table_start],
                    &md[table_start..table_end],
                    &md[table_end..]
                ),
            ),
            ("indented", moved(&format!("    {link}\n"))),
            ("fence", moved(&format!("```text\n{link}\n```\n"))),
            ("body", moved(&format!("{link}\n"))),
        ];
        for (name, rewritten) in cases {
            assert_ne!(rewritten, md, "{name}: {path} の書き替えが効いていない");
            let m = missing(&rewritten, rev);
            assert!(m.contains(&path), "{name}: {path} が欠けたと判定されない");
            if name != "table-comment" {
                assert_eq!(m, vec![path], "{name}: {path} 以外も欠けた");
            }
        }
    }
}
