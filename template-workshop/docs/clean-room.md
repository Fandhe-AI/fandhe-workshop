# まっさらなコンテナでの確認と所要時間・メモリ

```text
測った日: 2026-12-07
測ったエンジンの版: ENGINE_REV の commit（dc47b939bc9beacd1a216dcfad54f773041292ee）
```

## 1. 位置づけ

- 雛形から作った教材 repo を、secret なしのまっさらなコンテナでビルド・教材テスト・閲覧まで通し、所要時間と
  メモリと道具の版を記録した案内です（TMPL-8。TASK-774）
- 道具の版の決まりは [`toolchain.md`](./toolchain.md) にあります。ここに書く版は、測った日に実際に入った版です
- 数字は第 2 節の環境での 1 回の実測です。CPU・コア数・通信の速さが違えば変わります

## 2. 結果

### 2.1 実測した環境

| 項目 | 値 |
| --- | --- |
| ホスト | Apple M5（arm64）の Mac |
| コンテナの実行環境 | Docker Engine 29.8.2（OrbStack の VM。カーネル 7.2） |
| VM に割り当てた量 | CPU 10 コア・メモリ 15.7 GiB |
| イメージ | `docker.io/library/rust:1-trixie`（digest で固定。エンジン repo の `tools/clean-room.sh` と同じ） |
| コンテナに渡したもの | 雛形の写し（`git archive`）と手順のスクリプトだけ。環境変数・bind mount・認証情報は渡していない |

### 2.2 所要時間とメモリ

メモリの上限なしで流した結果です。メモリは 0.5 秒ごとに見たコンテナの匿名メモリの最大で、短い山は見落とします。

| 段 | 内容 | 所要（秒） | メモリの最大（MiB） |
| --- | --- | ---: | ---: |
| 1 | `jq` の導入（`apt-get`） | 2 | 64 |
| 2 | Rust の stable と `rust-toolchain.toml` の component・ターゲットの導入 | 15 | 505 |
| 3 | エンジンの取得（公開の repo を `ENGINE_REV` の commit で） | 2 | 25 |
| 4 | `wasm-bindgen-cli` の導入（`cargo install`） | 20 | 1,915 |
| 5 | `fandhe-pack` のビルド | 6 | 433 |
| 6 | `validate`・`test`・`compile`（`packs/minimal-pack/`） | 0 | 1 |
| 7 | 画面のビルド（エンジンの `tools/build-web.sh release`。教材 IR を同梱） | 15 | 896 |
| 8 | Node の導入（公式の tarball。`SHASUMS256.txt` で照合） | 3 | 65 |
| 9 | Playwright と Chromium の導入（`npx playwright install --with-deps chromium`） | 32 | 371 |
| 10 | 閲覧（サブパス `/my-workshop/` で配り、Chromium で開く） | 2 | 153 |
| 計 | | 98 | — |

- 教材テストは模範解答 1/1 完走・誤入力 3/3 が期待どおり、`validate` は診断 0 件でした
- 閲覧では、画面のマウントが成功し（`data-mounted="true"`）、教材の題が出て、ページ内のエラーと配信元以外への
  要求が 0 件でした
- 成果物は 5.2 MB で、WASM は gzip -9 で 610,356 bytes でした（`wasm-opt` は未適用。イメージに無いため）

### 2.3 最小のメモリ

| コンテナのメモリの上限（swap なし） | 結果 |
| --- | --- |
| 上限なし | 通る（cgroup の最大は 3,367 MiB。捨てられるファイルのキャッシュを含む） |
| 2 GiB | 通る（97 秒） |
| 1 GiB | 通らない。段 4 の `wasm-bindgen-cli` のコンパイルがメモリ不足で止められた（SIGKILL） |

- メモリは 2 GiB 以上を用意してください（VM の中で動かすときは、VM に割り当てる量です）
- エンジン repo 自体の試験（`cargo test`）は 3 GiB 以上が要ります（エンジン repo の README の「まっさらなコンテナでの
  試験」）。雛形から作った repo では全体の試験を流さないため、要る量が少なくなります

### 2.4 入った道具の版

| 道具 | 版 |
| --- | --- |
| rustc・cargo | 1.100.1（stable。測った日の最新） |
| wasm-bindgen | 0.2.128 |
| jq | 1.7（Debian trixie の版） |
| Node | 24.23.0 |
| Playwright | 1.63.0 |
| Chromium | 153.0.8010.12（Playwright 1.63.0 の版） |
| git | 2.47.3（イメージの版） |

- `jq` は [`toolchain.md`](./toolchain.md) の表にありませんが、エンジンの `tools/build-web.sh` が使います。
  公開の Rust のイメージには入っていないため、導入が要ります

## 3. 手順

コンテナの中で、雛形から作った repo の root（`ENGINE_REV` のある場所）を作業場所にして順に流します。

```bash
apt-get update && apt-get install -y jq
rustup toolchain install stable --profile minimal
rustup toolchain install                       # rust-toolchain.toml を読む
git clone https://github.com/Fandhe-AI/fandhe-workshop.git ../engine
git -C ../engine checkout "$(cat ENGINE_REV)"
cargo install wasm-bindgen-cli --version 0.2.128 --locked
REPO="$PWD"
cd ../engine
cargo build --locked -p fandhe-workshop-pack --bin fandhe-pack
target/debug/fandhe-pack validate "$REPO/packs/minimal-pack"
target/debug/fandhe-pack test "$REPO/packs/minimal-pack"
target/debug/fandhe-pack compile "$REPO/packs/minimal-pack" > ../ir.json
TEST_HOOKS='' IR_FILE="$PWD/../ir.json" OUT_DIR="$PWD/../site" tools/build-web.sh release
# Node 24 を導入した後
node tools/serve.mjs --dir ../site --base /my-workshop/   # http://127.0.0.1:8765/my-workshop/ を開く
```

- 閲覧の確認には Playwright 1.63.0 の Chromium を使いました（`npm i playwright@1.63.0` の後に
  `npx playwright install --with-deps chromium`）
- エンジン repo の中では、同じ流れ（成果物の形の検査つき）を `make build-template` が行います

## 4. 確かめていない範囲

| 範囲 | 理由 |
| --- | --- |
| Google Chrome の原本での閲覧 | Linux arm64 には Chrome の安定版が無いため、コンテナでは Chromium で確かめた。原本での確認は Apple シリコンの macOS などで行う |
| fork した repo での CI の実行 | D-29 により行わない確認。`.github/workflows/` は失敗で止まる骨格のままで、コンテナでも流していない |
| x86_64 の環境 | arm64 だけで測った |
| GitHub の runner（`ubuntu-latest`）での所要時間 | 測っていない。第 2 節の数字はそのまま当てはまらない |
| `wasm-opt` を適用した成果物 | イメージに `wasm-opt` が無いため適用していない |
| 通信の無い環境 | crates.io・GitHub・nodejs.org・Debian のミラー・Playwright の配布元から取得する |
| 教材の通しの操作 | 閲覧は開いた直後の画面だけを見た。Step の通しは `fandhe-pack test` が見る |
