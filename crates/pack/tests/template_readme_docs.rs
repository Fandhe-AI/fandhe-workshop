//! 雛形の README の「作成者向けの資料」の表に、必須の資料へのリンクが表示される形で載っていることの試験（#2495）。
//!
//! 判定の範囲: README を pulldown-cmark（表の拡張あり）で読み、節「作成者向けの資料」の中の表のセルにある `Link` の
//! 行き先が、必須の資料の URL（`ENGINE_REV` の commit に固定）と完全一致するかを見る。コード表記・字下げのコード・
//! フェンス・HTML（コメントや `a` 要素を含む）の中は `Link` にならず、画像は `Image` なので数えない。参照定義だけで
//! 使われない URL も `Link` にならない。リンクの中に読者に見える文字（空白だけでない `Text`・`Code`。画像の代替の
//! 文字は除く）が無いもの（`[](URL)`・`[ ](URL)`・画像だけのリンク）も数えない。
//! 限界: 幅の無い文字（U+200B など）だけのリンクは数える。表の列・行の意味は見ない。リンク先が commit にあることは
//! `scripts/check-template-docs.sh` の N4 が見る。
//! 必須の資料の一覧の正はこのファイルの [`REQUIRED`]。出典は #1200（TASK-779・TMPL-6。置き場は TASK-767 の
//! 決定）の 5 種で、検査にしたのが #2495。

use std::fs;
use std::ops::Range;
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

/// 節 [`SECTION`] の表のセルにある、見える文字を持つ `Link` の行き先。
fn table_links(md: &str) -> Vec<String> {
    let mut out = Vec::new();
    // 開いているリンクの行き先・見える文字の有無と、開いている画像の深さ。
    let (mut link, mut visible, mut image) = (None::<String>, false, 0u32);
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
                link = Some(dest_url.into_string());
                visible = false;
            }
            Event::Start(Tag::Image { .. }) => image += 1,
            Event::End(TagEnd::Image) => image -= 1,
            Event::Text(t) | Event::Code(t) if link.is_some() && image == 0 => {
                visible |= !t.trim().is_empty();
            }
            Event::End(TagEnd::Link) => {
                if let Some(dest) = link.take().filter(|_| visible) {
                    out.push(dest);
                }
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

/// 節 [`SECTION`] の中の最初の表の、README の中の範囲（pulldown-cmark の範囲。最後の行の改行を含む）。
fn section_table(md: &str) -> Option<Range<usize>> {
    let (mut in_section, mut heading, mut heading_text) =
        (false, None::<HeadingLevel>, String::new());
    for (ev, range) in Parser::new_ext(md, Options::ENABLE_TABLES).into_offset_iter() {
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
            Event::Start(Tag::Table(_)) if in_section => return Some(range),
            _ => {}
        }
    }
    None
}

/// 表の範囲の中で、`url` へのリンク `[...](url)` の範囲と、それを含む行の範囲。
fn link_in_table(
    md: &str,
    table: &Range<usize>,
    u: &str,
) -> Result<(Range<usize>, Range<usize>), String> {
    let t = &md[table.clone()];
    let close = t
        .find(&format!("]({u})"))
        .ok_or_else(|| format!("節「{SECTION}」の表に {u} へのリンクが無い"))?;
    let open = t[..close]
        .rfind('[')
        .ok_or_else(|| format!("{u} のリンクの `[` が表の中に無い"))?;
    let row_start = t[..open].rfind('\n').map_or(0, |i| i + 1);
    let row_end = t[close..].find('\n').map_or(t.len(), |i| close + i + 1);
    let base = table.start;
    Ok((
        base + open..base + close + u.len() + 3,
        base + row_start..base + row_end,
    ))
}

/// 必須の資料の行を 1 つずつ書き替えると、その資料だけが欠けたと判定される。
/// 書き替える場所は節「作成者向けの資料」の表の範囲の中だけから探す。
#[test]
fn rewritten_links_are_not_counted() {
    let md = template("README.md");
    let rev = template("ENGINE_REV");
    let rev = rev.trim();
    assert_eq!(
        missing(&md, rev),
        Vec::<&str>::new(),
        "元の README で欠けている"
    );
    let heading = format!("## {SECTION}\n");
    let table = section_table(&md).unwrap_or_else(|| panic!("節「{SECTION}」に表が無い"));
    for path in REQUIRED {
        let u = url(rev, path);
        let (link, row) = link_in_table(&md, &table, &u).unwrap_or_else(|e| panic!("{e}"));
        let link = &md[link];
        let without_row = format!("{}{}", &md[..row.start], &md[row.end..]);
        let moved =
            |block: &str| without_row.replacen(&heading, &format!("{heading}\n{block}\n"), 1);
        let in_table = |new: String| {
            format!(
                "{}{}{}",
                &md[..table.start],
                md[table.clone()].replacen(link, &new, 1),
                &md[table.end..]
            )
        };
        let cases = [
            ("code", in_table(format!("`{link}`"))),
            ("image", in_table(format!("!{link}"))),
            ("inline-comment", in_table(format!("<!-- {link} -->"))),
            ("empty-text", in_table(format!("[]({u})"))),
            ("blank-text", in_table(format!("[ ]({u})"))),
            ("image-only", in_table(format!("[![x](img.png)]({u})"))),
            ("html-a", in_table(format!("<a href=\"{u}\">x</a>"))),
            (
                "table-comment",
                format!(
                    "{}<!--\n{}-->\n{}",
                    &md[..table.start],
                    &md[table.clone()],
                    &md[table.end..]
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
