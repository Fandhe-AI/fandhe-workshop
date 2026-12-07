//! 教材カタログ（教材一覧に載せる項目の宣言）の形の契約（TASK-586、`catalog_format` 1）。
//!
//! 一覧は手で書く（D-132）。一覧サイト・一覧の必須項目の確認・外部向けの雛形が同じ形を前提にできるよう、
//! 欄と検査の規則をここに置く。欄・境界（定義しないもの）の説明は `docs/catalog-format.md`。
//!
//! - 欄は INDEX-3 の 6 項目と INDEX-11 の版（最新版だけ。D-136）。すべて必須で、未知の欄は拒否する
//! - 値は教材 repo の作成者が書く未信頼の値。型は保持するだけで、HTML へのエスケープは表示する側が持つ
//! - エラーの文面は入力値を埋め込まない
//!
//! 欄・規則を変える場合は、先に spec を直し、[`CATALOG_FORMAT`] を上げる。

use core::fmt;

use serde::{Deserialize, Serialize};

use crate::history_version::Version3;

/// この契約の版。欄・規則を変えたら上げる。宣言の `catalog_format` と一致しなければ拒否する。
///
/// 最初の配布より前の締め直しは版を上げない。2026-12-07 に `..` のセグメントを断る規則を版 1 に入れた（#2462）。
pub const CATALOG_FORMAT: u32 = 1;

/// カタログ全体。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Catalog {
    /// 形の版。[`CATALOG_FORMAT`] と同じ値だけを受ける。
    pub catalog_format: u32,
    /// 一覧に載せる教材。1 件以上。
    pub packs: Vec<CatalogEntry>,
}

/// 一覧の 1 項目（教材 1 件）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CatalogEntry {
    /// 題名。
    pub title: String,
    /// 学べること（概要）。
    pub summary: String,
    /// 章の構成。周ごとに、公開した章と目安の所要時間を持つ。1 件以上。
    pub rounds: Vec<Round>,
    /// 使える環境。1 件以上。
    pub environments: Vec<String>,
    /// 始めるリンク。一覧のページからの相対パス。
    pub start_url: String,
    /// 一覧に載せる版（最新版。`主.副.修`）。
    pub version: String,
}

/// 1 周分の章の構成。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Round {
    /// 公開した章の ID。1 件以上。項目の中で重複しない。
    pub chapters: Vec<String>,
    /// 目安の所要時間（分。通常の速さの提案値）。1 以上。
    pub estimated_minutes: u32,
}

/// 宣言を拒否した理由。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatalogError {
    /// JSON として読めない、必須の欄が欠ける、未知の欄がある、型が合わない。
    Malformed,
    /// `catalog_format` が [`CATALOG_FORMAT`] と違う。
    UnsupportedFormat,
    /// 一覧・周・章・使える環境のどれかが 0 件。
    EmptyList,
    /// 文字列の欄が空か、空白だけ。
    EmptyText,
    /// 目安の所要時間が 0。
    ZeroMinutes,
    /// 同じ項目の中で章の ID が重複する。
    DuplicateChapter,
    /// 始めるリンクが相対パスでない（`/`・`\` 始まり、`:` を含む、空白・制御文字を含む、`..` のセグメントを含む）。
    NotRelativeUrl,
    /// 版が `主.副.修` の正規の表記でない。
    BadVersion,
}

impl fmt::Display for CatalogError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            CatalogError::Malformed => "catalog is malformed",
            CatalogError::UnsupportedFormat => "unsupported catalog_format",
            CatalogError::EmptyList => "list must not be empty",
            CatalogError::EmptyText => "text must not be empty",
            CatalogError::ZeroMinutes => "estimated_minutes must be at least 1",
            CatalogError::DuplicateChapter => "duplicate chapter id",
            CatalogError::NotRelativeUrl => "start_url must be a relative path",
            CatalogError::BadVersion => "version must be major.minor.patch",
        };
        f.write_str(s)
    }
}

impl std::error::Error for CatalogError {}

/// 宣言の JSON を読み、[`Catalog::validate`] まで通ったものだけを返す。
pub fn parse_catalog(src: &str) -> Result<Catalog, CatalogError> {
    let c: Catalog = serde_json::from_str(src).map_err(|_| CatalogError::Malformed)?;
    c.validate()?;
    Ok(c)
}

impl Catalog {
    /// 型だけでは表せない規則を確かめる。
    pub fn validate(&self) -> Result<(), CatalogError> {
        if self.catalog_format != CATALOG_FORMAT {
            return Err(CatalogError::UnsupportedFormat);
        }
        non_empty(&self.packs)?;
        self.packs.iter().try_for_each(CatalogEntry::validate)
    }
}

impl CatalogEntry {
    fn validate(&self) -> Result<(), CatalogError> {
        text(&self.title)?;
        text(&self.summary)?;
        non_empty(&self.rounds)?;
        let mut seen = std::collections::BTreeSet::new();
        for r in &self.rounds {
            non_empty(&r.chapters)?;
            if r.estimated_minutes == 0 {
                return Err(CatalogError::ZeroMinutes);
            }
            for ch in &r.chapters {
                text(ch)?;
                if !seen.insert(ch.as_str()) {
                    return Err(CatalogError::DuplicateChapter);
                }
            }
        }
        non_empty(&self.environments)?;
        self.environments.iter().try_for_each(|e| text(e))?;
        relative_url(&self.start_url)?;
        Version3::parse(&self.version).ok_or(CatalogError::BadVersion)?;
        Ok(())
    }
}

fn non_empty<T>(v: &[T]) -> Result<(), CatalogError> {
    if v.is_empty() {
        Err(CatalogError::EmptyList)
    } else {
        Ok(())
    }
}

fn text(s: &str) -> Result<(), CatalogError> {
    if s.trim().is_empty() {
        Err(CatalogError::EmptyText)
    } else {
        Ok(())
    }
}

// `:` を含むものを一律に断り、`javascript:` などのスキームと外部の配信元を通さない（INDEX-15 の配信元以外への通信 0）。
// `..` のセグメントを断り、リンク先を一覧のページのサブパスの下に閉じる。
fn relative_url(s: &str) -> Result<(), CatalogError> {
    let bad = s.is_empty()
        || s.starts_with('/')
        || s.starts_with('\\')
        || s.chars()
            .any(|c| c == ':' || c.is_whitespace() || c.is_control())
        || has_dot_dot_segment(s);
    if bad {
        Err(CatalogError::NotRelativeUrl)
    } else {
        Ok(())
    }
}

// URL の解析（WHATWG）と同じく、`?`・`#` より前を `/`・`\` で割り、`..` と `%2e` を使った同じ意味の形を探す。
fn has_dot_dot_segment(s: &str) -> bool {
    let path = s.split(['?', '#']).next().unwrap_or_default();
    path.split(['/', '\\']).any(|seg| {
        matches!(
            seg.to_ascii_lowercase().as_str(),
            ".." | ".%2e" | "%2e." | "%2e%2e"
        )
    })
}
