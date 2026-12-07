# 道具の版の一覧

```text
道具の版の一覧の版: 1
決定日: 2026-12-07
状態: 固定
```

## 1. 位置づけ

- 本文書は、雛形から作った教材 repo をビルド・教材テスト・閲覧するのに要る道具の版の一覧である
- 値はエンジン repo の `docs/toolchain.md`（ツールチェーンの固定）の写しである。エンジンと同じ版の道具で
  エンジンをビルドするため、値を独自に変えない。エンジンの版（`ENGINE_REV`）を差し替えたときは、その commit の
  `docs/toolchain.md` に合わせて直す
- Rust は版を固定せず、`rust-toolchain.toml` の `channel = "stable"` で最新の stable に追従する（エンジン repo と同じ）
- エンジン repo の中では、本文書とエンジンの `docs/toolchain.md` の一致を `make check-template-layout` が検査する

## 2. 道具の版

| キー | 値 | 固定するもの | 備考 |
| --- | --- | --- | --- |
| `rust` | `stable` | `rust-toolchain.toml` の `channel` | 版は固定しない（第 1 節） |
| `rust-target` | `wasm32-unknown-unknown` | `rust-toolchain.toml` の `targets` | 画面を WASM にビルドする |
| `wasm-bindgen` | `0.2.128` | `cargo install wasm-bindgen-cli --version 0.2.128 --locked` | エンジンの `Cargo.lock` の `wasm-bindgen` と同じ版にする。違うと生成が失敗する |
| `jq` | `>=1.7` | 導入する jq の版 | エンジンの `tools/build-web.sh` が使う。版は固定しない（エンジンの `docs/toolchain.md` の第 3 節と同じ）。1.7 で確かめた |
| `node` | `>=24 <25` | 導入する Node の版 | ブラウザの試験で使う |
| `playwright` | `1.63.0` | 導入する Playwright の版（exact） | ブラウザの試験で使う |
| `chromium` | `153.0.8010.12` | `playwright` の版で決まる（`npx playwright install chromium`） | 試験はこの Chromium で流す |

- Chrome の原本は版を固定しない。閲覧は最新の安定版の Chrome で行う。Linux arm64 には Chrome の安定版が無いため、
  その環境では上の Chromium で確かめる
- `rustfmt`・`clippy` は `rust-toolchain.toml` の `components` で入る

## 3. 外部の資源に頼らない構成

ビルド・教材テスト・閲覧は、次のものを使わずにできる。

| 使わないもの | 構成 |
| --- | --- |
| secret | `.github/workflows/ci.yml` は secret を参照しない |
| private repo | エンジンは公開の `Fandhe-AI/fandhe-workshop` を `ENGINE_REV` の commit で取得する。submodule は使わない |
| 社内 runner | runner は GitHub の標準のもの（`ubuntu-latest` など）だけを使う |
| 有料の契約 | 道具はすべて無料で入手できる。AI のサービスは使わない |
| repo の外のファイル | 試験データは `testdata/` に置き、repo の外（兄弟のディレクトリなど）を参照しない |

エンジン repo の中では、上の構成を `make check-template-layout` が静的に検査する（secret・submodule・action の固定・
runner・repo の外への相対参照）。

## 4. 導入手順

```text
rustup toolchain install stable --profile minimal
rustup toolchain install                      # rust-toolchain.toml を読む（component・ターゲット）
cargo install wasm-bindgen-cli --version 0.2.128 --locked
npx playwright@1.63.0 install chromium
```
