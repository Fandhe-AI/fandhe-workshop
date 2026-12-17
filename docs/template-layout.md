# 雛形の構成の定義

```text
雛形の構成の定義の版: 2
決定日: 2026-12-07
状態: 固定（契約）
```

## 1. 位置づけと版

- 本文書は、外部向けの雛形（`template-workshop/`）の構成を、雛形の後続のタスクの担当が参照できるようにした定義である
  （TASK-769。対象ビヘイビアは TMPL-1・TMPL-9・TMPL-10・TMPL-11。前提の決定は D-140・D-143）
- 雛形はエンジン repo の中のディレクトリで、雛形の版はエンジン repo の commit と同じに揃う（TMPL-1）。雛形の版を別に付けない
- 適合の検査は `scripts/check-template-layout.sh`（`make check-template-layout`）。2 節・3 節・4 節の表と検査の
  定数・委譲先は同じ変更で直す。必須の項目・規則を変えるときは、仕様を先に直し、本文書の版を上げる
- 後続のタスクが中身を足すのは、2 節の「中身」の列にある場所だけである。直下に項目を足すときは版を上げる

## 2. ディレクトリの構成

雛形の直下に置くのは次の表の項目だけである（検査の L1・L2）。中身が未作成の場所は空のディレクトリ（`.gitkeep`）
か、失敗で止まる骨格にしておく。

| 項目 | 種類 | 必須 | 役割 | 中身 |
| --- | --- | --- | --- | --- |
| `README.md` | ファイル | 必須 | 雛形の案内・ライセンスの節 | 各タスクが追記する |
| `LICENSE-MIT`・`LICENSE-APACHE` | ファイル | 必須 | 雛形のライセンス本文（LIC-2） | 変えない（`make check-license` が照合する） |
| `ENGINE_REV` | ファイル | 必須 | エンジンの版の指定（3 節） | 差し替えの手順は 3.1 節（#1196） |
| `rust-toolchain.toml` | ファイル | 必須 | Rust の版の指定（stable に追従。2a 節） | エンジン repo の `rust-toolchain.toml` と同じ値 |
| `.github/workflows/ci.yml` | ファイル | 必須 | ビルド・テストのジョブ（4 節） | #1197（TASK-776）。エンジンを使う本体は `.github/scripts/build-test.sh` |
| `.github/workflows/deploy.yml` | ファイル | 必須 | 配信のジョブ（4 節） | #1198（TASK-777）。D-143 により写すのは後 |
| `packs/` | ディレクトリ | 必須 | 教材パック（形式 B） | #1187（TASK-770） |
| `testdata/` | ディレクトリ | 必須 | 試験データ。repo の中で自己完結させる（D-140） | #1192（TASK-773） |
| `docs/` | ディレクトリ | 必須 | 教材 repo の文書。道具の版の一覧 `docs/toolchain.md` は必須（2a 節） | #1192 ほか |
| `examples/` | ディレクトリ | 任意 | 第 2・第 3 教材の例（D-91）と、雛形に教材を足す試験の教材（`meeting-notes`。#1188）。エンジン repo の中だけで、複製する対象に含めない | 既存 |

- エンジンのソース（`crates/`・`Cargo.toml` など）は置かない。雛形はエンジンを複製せず、3 節の版で取得する。
  直下に限らず、どの階層の `Cargo.toml`・`Cargo.lock`・`*.rs`・`crates`・`rust-toolchain(.toml)` も認めない（検査の L3）。
  ただし直下の `rust-toolchain.toml`（2a 節の道具の版の指定）は除く
- 置くのは通常のファイル・ディレクトリだけで、シンボリックリンクを置かない（複製の先で別の物を指しうるため）
- `.github/workflows/` は、エンジン repo の中では GitHub が読まない（ワークフローとして動くのは repo 直下だけ）。
  雛形から作った教材 repo で動く

## 2a. 道具の版と外部の資源

- 道具の版の一覧 `docs/toolchain.md` は、エンジン repo の `docs/toolchain.md` の表の写しである（D-140）。キー `rust`・
  `rust-target`・`wasm-bindgen`・`node`・`playwright` の値はエンジンと同じで、`chromium` はエンジンの第 3 節に書いた
  Chromium の版と同じ。`rust-toolchain.toml` は channel が `stable` で、targets に `wasm32-unknown-unknown`、
  components に `rustfmt`・`clippy` を含む（検査の T。
  `scripts/check-toolchain.sh --template` に任せる）
- 雛形の中のファイルは、雛形の外（兄弟のディレクトリを含む）を相対参照しない。`.github/` の中は repo の直下からも
  解決する（検査の X。`scripts/check-testdata-refs.sh --template` に任せる。`examples/` は除く）
- secret・submodule・action の固定・runner は 4 節の規則で見る。有料の契約（AI のサービスなど）を使わないことは
  静的には見ない（6 節）

## 3. エンジンの版の指定

- `ENGINE_REV` に、エンジン repo の commit を 40 桁の小文字の 16 進で 1 行だけ書く（末尾の改行は 1 つまで。検査の D1）
- ビルド・テストのジョブは、この commit のエンジンを正準の 3 step で取得する（D2〜D4。形は
  `scripts/check-fork-ci.sh` の冒頭）。4 番目以降の step はエンジンの取得に触れない
- エンジン repo の中では、`make check-template-engine`（`scripts/check-template-engine.sh`）がこの値を読む。
  その commit を手元の git から取り出して `fandhe-pack` をビルドし、雛形の教材パック（`packs/*/`・`examples/*/`）に
  `validate`・`test` を流す。commit が手元に無い・教材パックが無い・診断や不合格がある・`pack.vocab` を宣言しない
  （省くと `validate` の語彙の版の一致の検査 `E-VOCAB-MISMATCH` が働かない。R4。TMPL-16）、のどれでも 1 で終わる
- `packs/` は、`examples/` を除いた雛形の写し（複製する範囲）を兄弟の無い一時ディレクトリに置いて流す。雛形の外
  （兄弟のディレクトリ・エンジン repo の `testdata/` など）に頼るパックはここで落ちる（D-140。#1193）。`examples/` は
  エンジン repo の中だけの例のため、その場で流す
- 将来の移り先（配布される `fandhe-pack` の実行ファイルの版、crates.io の版）へは、`ENGINE_REV` の中身を差し替える
  手順（3.1 節）で移る（D-140）

### 3.1 差し替えの手順

`ENGINE_REV` の中身を変える場面は 3 つある。どの場面も、変えた後に CI の `build + test` のジョブが通ることで確かめる。

| 場面 | 手順 |
| --- | --- |
| 雛形から教材 repo を複製した | 複製の元にしたエンジン repo の commit（`git rev-parse HEAD` の 40 桁）に書き替える |
| 教材 repo がエンジンの版を上げる | 上げる先の commit に書き替える。エンジン repo の手元で `make check-template-engine` を流すと、その版で雛形の教材パックが通るかを先に確かめられる |
| エンジンが crates.io か配布の実行ファイルで出た後に、版の指定へ移る | 下の 4 段で移る |

`ENGINE_REV` を替えたら、雛形の README から作成者向けの資料へのリンクの commit も同じ値に替える。
`make check-template-docs` が、リンクの commit と `ENGINE_REV` の一致を確かめる（#1200）。

版の指定へ移る 4 段は次のとおり。1 本の PR で行い、途中の状態を main に残さない。

1. `ENGINE_REV` の中身を、commit の 40 桁から公開された版（例: `0.1.0`）に替える。commit と版の対応は、エンジン repo の
    タグとリリースの記録で確かめる
2. `ci.yml` の正準の 3 step（エンジンの取得）を、その版の `fandhe-pack` を取得する step に替える。取得物の照合
    （`cargo install --locked` の lockfile、または配布物の `.sha256`）を同じ step に入れる
3. エンジン repo の `scripts/check-fork-ci.sh` の D1〜D4 と `scripts/check-template-layout.sh` を、版の形と新しい取得の
    step に合わせて直す。検査を直す変更はエンジン repo で先にマージし、教材 repo はその commit 以降の検査で確かめる
4. 本文書の版を上げ、3 節の形と本節を新しい指定に合わせて書き直す

## 4. CI のジョブの分離

| ファイル | 発火 | 権限 | 規則（検査の項目） |
| --- | --- | --- | --- |
| `ci.yml` | `pull_request`・`push` | 読み取りだけ | secret を参照しない（B1・B2）。action は `actions/*` の 40 桁 SHA 固定（B3）。environment を持たない（C1）。名前に `deploy` を含むジョブを置かない（C3）。submodule を取得しない（A5）。runs-on は GitHub の標準の runner のラベル 1 つ（A6）。エンジンの取得は 3 節（D2〜D4） |
| `deploy.yml` | `workflow_dispatch` だけ | トップレベルは空 | 全ジョブが fork で飛ぶ guard（`if: github.repository == '<配信元>'`）を持つ（C2）。runs-on は ci.yml と同じ（A6）。エンジン repo の `deploy.yml` と同じ形（D-143） |

- 項目の判定は `scripts/check-fork-ci.sh` に任せ、適合の検査は `--template-ci`・`--deploy`・`--pack-workflow`・`--engine-rev`
  を渡すだけにする（同じ検査を二重に書かない）
- runner は GitHub の標準のもの（`ubuntu-latest` など）を使い、`Fandhe-AI/actions` に任せない（D-140）
- ci.yml の 4 番目以降の step はエンジンの path に触れられない（D4）。エンジンで `fandhe-pack` をビルドし `packs/*/` に
  `validate`・`test` を流す処理は、雛形の `.github/scripts/build-test.sh` に置き、ci.yml はそれを呼ぶだけにする。
  教材パックが 0 個・診断・不合格のどれでも 1 で終わる（空のまま緑にしない）
- 配信元の値は、雛形を置いた repo（`Fandhe-AI/fandhe-workshop`）である。複製した repo では、作成者が `deploy.yml` の
  guard の値を自分の repo 名に替える（雛形の README に書く）。検査は配信元を引数で受けず、本 repo の固定値で見る。
  検査はエンジン repo の中の雛形にだけ流し、複製した repo では流さないため（#1197）

## 5. 成果物の形

ビルドの成果物は、サブパスの下に置ける静的ファイルの一式で、エンジンの `tools/build-web.sh` の出力（既定は
`dist/web`）と同じ形である（TMPL-11）。

| 項目 | 規則（検査の項目） |
| --- | --- |
| `index.html`・`app.js`・`app.css` | 必須（S1） |
| `wasm/*.wasm` | 1 つ以上（S1） |
| `ir/main.json` | 必須。`fandhe-pack compile` の出力（S1） |
| `index.html` の要素の `src`・`href` 属性 | すべて `./` で始まり、`../` を含まない（S2）。`./..`・`%2e%2e`・`\` で書いた上の階層も含まない。サブパスの名前に依らず解決させるため。コメント・`data-href`・`script` の中の文字は数えない |

- 静的な検査が見るのは上の表だけである。サブパスの下での実際の解決と直接リンクは、ブラウザの試験
  （delivery-subpath・delivery-bases・delivery-direct-links。DLV-1・DLV-2・DLV-7）が確かめる
- 試験用の口が無いことは `tools/check-delivery.sh`、通信の手段が無いことは `scripts/check-no-egress.sh` が確かめる
- 雛形のビルドは `scripts/build-template.sh`（`make build-template`）。`ENGINE_REV` の commit のエンジンで `packs/` の
  教材パック（ちょうど 1 つ）を `validate`・`compile` し、その commit の `tools/build-web.sh`（配信する設定）で
  `ir/main.json` を同梱して出し、最後に `--dist` で上の表を確かめる（#1190）。エンジンの配信物への `--dist` は
  引き続き `scripts/test-build-web.sh` が流す
- 雛形の成果物の資源が名前の違う 2 つのサブパスの下で解決することは、`make test-template-subpath`
  （`tools/browser/template-subpath.test.mjs`）が確かめる。同じ試験が、教材 IR の開始点すべての直接リンク（`?start=`）で開始点の Step の題・入力待ちの状態・位置で
  開き、WASM が読まれることも確かめる（#1191）

## 6. 検査の限界

- 自分たちが書く構成の誤りを防ぐための検査であり、悪意ある変更を防ぐ境界ではない（`check-fork-ci.sh` と同じ）
- 中身の正しさ（教材パックが通ること・試験データが足りること・ビルドが通ること）は見ない。後続のタスクの試験が見る
- 道具の版は文書の表の値だけを見る。手元・CI に入った道具の版は見ない。有料の契約を使わないこと、`run` の中で
  文字列を組み立てた参照（`../` を変数で作るなど）は見抜けない
- `index.html` 以外のファイル（`app.js`・WASM の glue）の参照の形は静的に見ない（5 節のブラウザの試験に任せる）
- 実際の fork での実行はしていない（D-29 の行わない確認）
- `.github/scripts/build-test.sh` の中身は D4 の対象外である（`check-fork-ci.sh` は `run` から呼ぶスクリプトを解釈しない）。
  エンジンを `ENGINE_REV` 以外の版で取り直さないことは、レビューで見る
- L3 は名前だけを見る。名前を変えたエンジンの写し（拡張子を変えた Rust のファイルなど）は見抜けない
- `make check-template-engine`・`make build-template`・`make test-template-subpath` は遅い（エンジンのビルド）ため
  CI では流さない。CI はビルドの前に止まる拒否だけを回帰テスト（`make test-check-template-engine`・
  `make test-build-template`）で確かめる

## 7. 変更履歴

| 版 | 日付 | 内容 | タスク |
| --- | --- | --- | --- |
| 1 | 2026-12-07 | 初版 | TASK-769 |
| 2 | 2026-12-07 | 直下に `rust-toolchain.toml`、`docs/` に道具の版の一覧 `docs/toolchain.md` を必須で足す。2a 節（検査の T・X）と runner の規則（A6）を足す | TASK-773 |
