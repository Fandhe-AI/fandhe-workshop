# ツールチェーンの固定

```text
ツールチェーンの版: 8
決定日: 2026-12-07
状態: 固定
```

## 1. 位置づけ

- 本文書は、第三者や CI が同じ版でビルド・試験するために固定した道具の版と前提を、一か所にまとめる
- 固定した版の唯一の正は本文書の表（第 2 節）である。固定ファイルとの一致は `make check-toolchain`
  （`scripts/check-toolchain.sh`）が検査する
- 版を固定するだけで、CI への組み込みは TASK-33（`ci.yml` の `rust-lint`・`rust-test`。2026-11-30 から試験の本体は `rust-test-part` が流す。導入後の toolchain が stable であることは `scripts/ci-rust-toolchain.sh` が照合する）、ビルドスクリプトは TASK-27、ブラウザ試験は TASK-28、その CI への組み込み（`ci.yml` の `browser-test`。2026-11-30 から試験の本体は `browser-test-shard` が流す。wasm-bindgen CLI は SHA256 検証つきで導入し、Node は `engines.node` から読む）は TASK-79 が扱う
- 値は PoC-11（`third-party-build`）で動作を確かめたものに限る。ただし Rust は除く（次の項目）
- Rust の toolchain（rustc・cargo・clippy・rustfmt）は版を固定せず、`rust-toolchain.toml` の `channel = "stable"` で
  最新の stable に追従する（2026-11-28・オーナー判断。Fandhe-AI/actions の `docs/runner-policy.md`「6. Rust の版」）。新しい stable で CI が失敗したら、そのときに直す。
  依存クレートの版（`Cargo.toml` の `=` 指定・`Cargo.lock`）・その他の道具の版の固定は従来どおり

## 2. 固定した版

`scripts/check-toolchain.sh` は、次の表の「キー」と「値」の列を読む。表の形式を変えるときは、スクリプトと
`scripts/test-check-toolchain.sh` も同じ変更で直す。キーは 1 行ずつ、ちょうど 1 回だけ書く。

| キー | 値 | 固定するファイル | 確かめた記録 |
|---|---|---|---|
| `rust` | `stable` | `rust-toolchain.toml` の `channel` | 2026-11-28 から stable に追従（第 1 節）。PoC-11 は `rust:1.98` イメージで確かめた |
| `rust-target` | `wasm32-unknown-unknown` | `rust-toolchain.toml` の `targets` | PoC-11 |
| `wasm-bindgen` | `0.2.128` | `Cargo.toml` の `[workspace.dependencies]`・`Cargo.lock` | PoC-11 の試作の `Cargo.lock`、`_setup` F-1 |
| `node` | `>=24 <25` | `package.json` の `engines.node`（`.npmrc` の `engine-strict`） | PoC-11（Node 24.20.0・npm 11.19.0） |
| `playwright` | `1.63.0` | `package.json`・`package-lock.json` | PoC-11（`playwright:v1.63.0-noble` イメージ） |

- `wasm-bindgen` CLI は、`Cargo.lock` の `wasm-bindgen` と同じ版にする。版が違うと生成が失敗するか、壊れた glue になる
- `Cargo.toml` では `=0.2.128` と exact で書く。`Cargo.lock` なしの解決は 0.2.129 になり、CLI と食い違うため
  （PoC-11 `_setup` F-1）
- README の「前提」の表は、この表の写しである。`check-toolchain.sh` が値の一致を検査する
- 雛形の道具の版の一覧 `template-workshop/docs/toolchain.md` と `template-workshop/rust-toolchain.toml` も、この表の写しである。
  キー `chromium` には第 3 節の Chromium の版を書く。一致は `check-toolchain.sh --template`（`make check-template-layout`）が検査する
- `rust` の値は channel 名で、`stable` でなければ `check-toolchain.sh` が失敗する（表・README・`rust-toolchain.toml` が
  同じ具体的な版にそろっていても失敗にする）。CI で有効な toolchain が stable であることは `scripts/ci-rust-toolchain.sh` が確かめる
- `Cargo.lock` と `package-lock.json` はコミットする。ビルドは `--locked`、Node の依存の導入は `npm ci` で行う

### 試験だけで使う npm の依存

上の表の外で `package.json` の `devDependencies` に置く依存。`check-toolchain.sh` は版を照合しないが、
`package-lock.json` の登録先と integrity の検査（全項目）は受ける。`make check-no-egress` は `package.json` に
`dependencies` が無いことだけを見て、依存の中身は見ない。

| 依存 | 版 | 使う場所 | 承認 | 確かめた記録 |
| --- | --- | --- | --- | --- |
| `axe-core` | `4.11.0`（exact） | `tools/browser/axe-1280.test.mjs` の中だけ（配信物に入れない） | 2026-11-28。承認者: 利用者（リポジトリの管理者）。範囲: axe-core 4.11.0 の 1 つ・devDependencies・試験の中だけ | 下記（2026-11-28） |

- 追加は `npm install --save-dev --save-exact --ignore-scripts axe-core@4.11.0` で行った。再現の導入は第 4 節どおり `npm ci`（axe-core は install 系のスクリプトを持たない）
- 2026-11-28 の確認: 依存（推移依存を含む）は 0 件、install 系のスクリプトは無い。発行は 2025-10-09（発行者 Deque）。
  `axe.min.js` の SHA-256 が GitHub の `dequelabs/axe-core` の `v4.11.0` タグの `sri-history.json` の値と一致した（同梱の写しではなく GitHub から取得して比べた）。`npm audit` は 0 件。
  公開の情報で 2026-11-28 までに axe-core の侵害の報告は見つからなかった。似た名前の `axe-core-scanner`（悪性。公開停止）は使わない
- 版を上げるときは、同じ確認をやり直し、この表と承認の範囲を更新する。範囲の外へ広げる（配信物に入れる等）ときは改めて承認を取る

## 3. 前提

| 道具 | 扱い | 備考 |
|---|---|---|
| rustfmt・clippy | 必須 | `rust-toolchain.toml` の `components` で導入される |
| wasm-opt | 任意 | 配信物を小さくするときに使う |
| Chrome または Chromium | 固定しない | Playwright 1.63.0 が同梱する Chromium 153.0.8010.12 を使う。Linux arm64 には Chrome の安定版が無い（PoC-11 F-2）。Chrome の原本で流すときは `FANDHE_BROWSER_CHANNEL=chrome` を付ける。扱いは README の「Chrome の原本と Chromium の扱い」、記録は docs/testing.md 5.128 |
| jq | 必須。版は固定しない | 1.7 以上。macOS 同梱の 1.7.1 と 1.8 系で動く。1.7 の文法（オブジェクトの値の二項演算は括弧で囲む）の回帰は `make test-measure-result`（CI の `check` ジョブ）が見る |
| Python | 不要 | 試験用の配信は Node の `tools/serve.mjs`（TASK-28）が担う |

## 4. 導入手順

```text
rustup toolchain install stable --profile minimal   # 最新の stable にする（名前の指定が要る）
rustup toolchain install                      # rust-toolchain.toml を読む（channel・component・ターゲット）
cargo install wasm-bindgen-cli --version 0.2.128 --locked
npm ci                                        # package-lock.json の版を導入する
npx playwright install chromium
```

- 引数なしの `rustup toolchain install` は既存の stable を更新しない。手元の stable を最新にするときは、名前を指定した
  `rustup toolchain install stable` を流す（CI・`tools/clean-room.sh` も同じ順で導入する）
- 既に stable の toolchain がある場合は、`rustup target add wasm32-unknown-unknown --toolchain stable` で
  ターゲットを足す
- `make doctor` は、導入した版が本文書と一致するか（Rust は有効な toolchain が stable か）を読み取りだけで確かめる

## 5. 版を上げる手順

Rust には版を上げる手順が無い（第 1 節。stable に追従する）。新しい stable で clippy・試験が失敗したら、コードを直す
（依存クレートの版は変えない）。Rust 以外の道具は次の手順で上げる。

1. 固定ファイル（`Cargo.toml`・`Cargo.lock`・`package.json`・`package-lock.json`）、
    本文書の表、README の「前提」の表とセットアップの導入行、雛形の `template-workshop/docs/toolchain.md`、導入する CLI を、
    同じ PR で上げる
2. `make check-toolchain` と `make check-template-layout` を通す
3. wasm-bindgen を上げるときは、`web-sys`・`js-sys` の版を揃える。0.2.128 に対応するのは 0.3.105 で、
    0.3.106 は `wasm-bindgen =0.2.129` を要求する（TASK-26 への申し送り）

## 6. `package.json` をルートに置く決定

- `package.json` と `package-lock.json` はリポジトリのルートに置く。`npm ci` の入口を一つにするため
- TASK-28 の `tools/browser/` は、ルートの `node_modules` を解決できる。`docs/architecture.md` 第 12 節が
  委ねた置き場の決定は、これで答える

## 7. 変更履歴

| 版 | 日付 | 内容 | タスク |
|---|---|---|---|
| 1 | 2026-10-12 | 初版。Rust・wasm-bindgen・Node・Playwright の版を固定 | TASK-25 |
| 2 | 2026-10-14 | 試験用の配信を Node の `tools/serve.mjs` に確定（Python は不要）。固定する版は変えない | TASK-28 |
| 3 | 2026-10-18 | README の「前提」に値を写し、check-toolchain が一致を検査する。固定する版は変えない | TASK-90 |
| 4 | 2026-10-19 | Chrome の原本と Chromium で流す扱いを第 3 節に追記。固定する版は変えない | TASK-94 |
| 5 | 2026-10-27 | 第 3 節に jq の対応版を追記（測定の結果の組み立てが jq 1.7 で通ることの回帰検査を足した）。固定する版は変えない | #1822 |
| 6 | 2026-11-28 | 第 2 節に試験だけで使う npm の依存（axe-core 4.11.0）と承認の記録を追記 | #1021 |
| 7 | 2026-11-29 | Rust を版の固定から外し stable に追従する（`rust` の値を `stable` に。第 1 節・第 4 節・第 5 節を追随）。根拠は Fandhe-AI/actions の `docs/runner-policy.md`「6. Rust の版」（2026-11-28・オーナー判断） | — |
| 8 | 2026-12-07 | 雛形の道具の版の一覧（`template-workshop/docs/toolchain.md`）を本表の写しとし、`check-toolchain.sh --template` が照合する。固定する版は変えない | TASK-773 |
