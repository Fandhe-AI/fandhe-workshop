//! 教材カタログの形（TASK-586、`catalog_format` 2）の適合試験（INDEX-3・INDEX-11 の項目の宣言の水準）。
//!
//! 確かめること: `tests/data/catalog_2/sample.json` が通ること、必須の欄を 1 つ欠いた宣言・未知の欄・規則に反する値が
//! 拒否されること、`docs/catalog-format.md` の欄の表とサンプルの欄が一致すること。
//! 範囲外: 一覧の画面の表示（TASK-588）とリンク先の実在（INDEX-16）。
//! サンプルの書き換えは契約の変更で、`CATALOG_FORMAT` の版上げの判断が要る。試験では `unwrap` を使ってよい。

use std::collections::BTreeSet;
use std::path::Path;

use fandhe_workshop_contract::catalog::*;
use serde_json::Value;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn sample() -> Value {
    let p = root().join("tests/data/catalog_2/sample.json");
    serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
}

fn check(v: &Value) -> Result<Catalog, CatalogError> {
    parse_catalog(&v.to_string())
}

/// サンプルを `f` で書き換えた宣言の結果。
fn with(f: impl FnOnce(&mut Value)) -> Result<Catalog, CatalogError> {
    let mut v = sample();
    f(&mut v);
    check(&v)
}

/// サンプルの全オブジェクトの欄の名前（上位・項目・周）。
fn keys(v: &Value, out: &mut BTreeSet<String>) {
    match v {
        Value::Object(m) => {
            for (k, x) in m {
                out.insert(k.clone());
                keys(x, out);
            }
        }
        Value::Array(a) => a.iter().for_each(|x| keys(x, out)),
        _ => {}
    }
}

#[test]
fn version_is_two() {
    assert_eq!(CATALOG_FORMAT, 2);
}

#[test]
fn sample_passes_and_roundtrips() {
    let v = sample();
    let c = check(&v).unwrap();
    assert_eq!(serde_json::to_value(&c).unwrap(), v);
}

#[test]
fn missing_any_required_field_is_rejected() {
    // 上位・項目・周のどの欄を欠いても拒否する（欄はすべて必須）。
    let mut n = 0;
    for at in ["", "/packs/0", "/packs/0/rounds/0"] {
        let fields: Vec<String> = sample()
            .pointer(at)
            .unwrap()
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect();
        for k in fields {
            let r = with(|v| {
                let o = v.pointer_mut(at).unwrap().as_object_mut().unwrap();
                o.remove(&k);
            });
            assert_eq!(r, Err(CatalogError::Malformed), "{at}/{k}");
            n += 1;
        }
    }
    assert_eq!(n, 2 + 6 + 2);
}

#[test]
fn unknown_field_is_rejected() {
    for at in ["", "/packs/0", "/packs/0/rounds/0"] {
        let r = with(|v| {
            let o = v.pointer_mut(at).unwrap().as_object_mut().unwrap();
            o.insert("kind".into(), Value::from("x"));
        });
        assert_eq!(r, Err(CatalogError::Malformed), "{at}");
    }
}

#[test]
fn rule_violations_are_rejected() {
    use CatalogError::*;
    let cases: Vec<(&str, Value, CatalogError)> = vec![
        ("/catalog_format", 1.into(), UnsupportedFormat),
        ("/catalog_format", 3.into(), UnsupportedFormat),
        ("/packs", Value::Array(vec![]), EmptyList),
        ("/packs/0/rounds", Value::Array(vec![]), EmptyList),
        (
            "/packs/0/rounds/0/chapters",
            Value::Array(vec![]),
            EmptyList,
        ),
        ("/packs/0/environments", Value::Array(vec![]), EmptyList),
        ("/packs/0/title", " ".into(), EmptyText),
        ("/packs/0/summary", "".into(), EmptyText),
        ("/packs/0/environments/0", "".into(), EmptyText),
        ("/packs/0/rounds/1/chapters/0", "".into(), EmptyText),
        ("/packs/0/rounds/0/estimated_minutes", 0.into(), ZeroMinutes),
        (
            "/packs/0/rounds/1/chapters/0",
            "ch-0".into(),
            DuplicateChapter,
        ),
        ("/packs/0/start_url", "".into(), NotRelativeUrl),
        ("/packs/0/start_url", "/repo/".into(), NotRelativeUrl),
        (
            "/packs/0/start_url",
            "//example.com/".into(),
            NotRelativeUrl,
        ),
        (
            "/packs/0/start_url",
            "https://example.com/".into(),
            NotRelativeUrl,
        ),
        (
            "/packs/0/start_url",
            "javascript:void(0)".into(),
            NotRelativeUrl,
        ),
        ("/packs/0/start_url", "\\\\host\\x".into(), NotRelativeUrl),
        ("/packs/0/start_url", "./a b/".into(), NotRelativeUrl),
        ("/packs/0/version", "1.0".into(), BadVersion),
        ("/packs/0/version", "01.0.0".into(), BadVersion),
        ("/packs/0/version", "v1.0.0".into(), BadVersion),
    ];
    for (at, val, want) in cases {
        let r = with(|v| *v.pointer_mut(at).unwrap() = val.clone());
        assert_eq!(r, Err(want), "{at} = {val}");
    }
}

#[test]
fn dot_dot_segments_are_rejected() {
    // 一覧のページのサブパスより上を指す形。`%2e` は URL の解析で `.` と同じに扱われる。
    let bad = [
        "../",
        "../other/",
        "./a/../../x/",
        "a/..",
        "a/..?start=s-0-1",
        "a/..#top",
        "..\\x/",
        "a\\..\\..\\x",
        ".%2e/",
        "%2E./",
        "%2e%2E/x/",
    ];
    for s in bad {
        let r = with(|v| v["packs"][0]["start_url"] = s.into());
        assert_eq!(r, Err(CatalogError::NotRelativeUrl), "{s}");
    }
}

#[test]
fn dot_and_names_with_dots_are_accepted() {
    let ok = [
        ".", "./", "./a/./b/", "a..b/", "...", "v1.2.3/", "a/?x=..", "a/#..", "%2e/",
    ];
    for s in ok {
        let r = with(|v| v["packs"][0]["start_url"] = s.into());
        assert!(r.is_ok(), "{s}: {r:?}");
    }
}

#[test]
fn error_text_does_not_embed_input() {
    let r = with(|v| v["packs"][0]["start_url"] = "javascript:alert(1)".into());
    assert!(!r.unwrap_err().to_string().contains("alert"));
}

#[test]
fn doc_field_table_matches_sample() {
    // docs/catalog-format.md の「欄」の表の 1 列目（`名前`）を集め、サンプルの欄の集合と比べる。
    let doc = std::fs::read_to_string(root().join("../../docs/catalog-format.md")).unwrap();
    let in_doc: BTreeSet<String> = doc
        .lines()
        .filter_map(|l| l.strip_prefix("| `"))
        .filter_map(|l| l.split('`').next())
        .map(str::to_owned)
        .collect();
    let mut in_sample = BTreeSet::new();
    keys(&sample(), &mut in_sample);
    assert_eq!(in_doc, in_sample);
}
