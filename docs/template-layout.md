# 雛形の構成の定義

```text
雛形の構成の定義の版: 1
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
| `ENGINE_REV` | ファイル | 必須 | エンジンの版の指定（3 節） | #1196（TASK-775）が差し替えの手順を書く |
| `.github/workflows/ci.yml` | ファイル | 必須 | ビルド・テストのジョブ（4 節） | #1197（TASK-776） |
| `.github/workflows/deploy.yml` | ファイル | 必須 | 配信のジョブ（4 節） | #1198（TASK-777）。D-143 により写すのは後 |
| `packs/` | ディレクトリ | 必須 | 教材パック（形式 B） | #1187（TASK-770） |
| `testdata/` | ディレクトリ | 必須 | 試験データ。repo の中で自己完結させる（D-140） | #1192（TASK-773） |
| `docs/` | ディレクトリ | 必須 | 教材 repo の文書（道具の版の一覧・対応表など） | #1192 ほか |
| `examples/` | ディレクトリ | 任意 | 第 2・第 3 教材の例（D-91）。エンジン repo の中だけで、複製する対象に含めない | 既存 |

- エンジンのソース（`crates/`・`Cargo.toml` など）は置かない。雛形はエンジンを複製せず、3 節の版で取得する
- 置くのは通常のファイル・ディレクトリだけで、シンボリックリンクを置かない（複製の先で別の物を指しうるため）
- `.github/workflows/` は、エンジン repo の中では GitHub が読まない（ワークフローとして動くのは repo 直下だけ）。
  雛形から作った教材 repo で動く

## 3. エンジンの版の指定

- `ENGINE_REV` に、エンジン repo の commit を 40 桁の小文字の 16 進で 1 行だけ書く（末尾の改行は 1 つまで。検査の D1）
- ビルド・テストのジョブは、この commit のエンジンを正準の 3 step で取得する（D2〜D4。形は
  `scripts/check-fork-ci.sh` の冒頭）。4 番目以降の step はエンジンの取得に触れない
- エンジン repo の中の雛形では、値は読まれない。複製したときに、複製の元にしたエンジンの commit に替える
- 将来の移り先（配布される `fandhe-pack` の実行ファイルの版、crates.io の版）へは、`ENGINE_REV` の中身を差し替える
  手順で移る（D-140）。移るときは本文書の版を上げる

## 4. CI のジョブの分離

| ファイル | 発火 | 権限 | 規則（検査の項目） |
| --- | --- | --- | --- |
| `ci.yml` | `pull_request`・`push` | 読み取りだけ | secret を参照しない（B1・B2）。action は `actions/*` の 40 桁 SHA 固定（B3）。environment を持たない（C1）。名前に `deploy` を含むジョブを置かない（C3）。submodule を取得しない（A5）。エンジンの取得は 3 節（D2〜D4） |
| `deploy.yml` | `workflow_dispatch` だけ | トップレベルは空 | 全ジョブが fork で飛ぶ guard（`if: github.repository == '<配信元>'`）を持つ（C2）。エンジン repo の `deploy.yml` と同じ形（D-143） |

- 項目の判定は `scripts/check-fork-ci.sh` に任せ、適合の検査は `--ci`・`--deploy`・`--pack-workflow`・`--engine-rev`
  を渡すだけにする（同じ検査を二重に書かない）
- runner は GitHub の標準のもの（`ubuntu-latest` など）を使い、`Fandhe-AI/actions` に任せない（D-140）
- 配信元の値は、版 1 では雛形を置いた repo（`Fandhe-AI/fandhe-workshop`）である。複製した repo での値の替え方と、
  検査が配信元を引数で受ける形は #1197（TASK-776）で決める

## 5. 成果物の形

ビルドの成果物は、サブパスの下に置ける静的ファイルの一式で、エンジンの `tools/build-web.sh` の出力（既定は
`dist/web`）と同じ形である（TMPL-11）。

| 項目 | 規則（検査の項目） |
| --- | --- |
| `index.html`・`app.js`・`app.css` | 必須（S1） |
| `wasm/*.wasm` | 1 つ以上（S1） |
| `ir/main.json` | 必須。`fandhe-pack compile` の出力（S1） |
| `index.html` の要素の `src`・`href` 属性 | すべて `./` で始まり、`../` を含まない（S2）。サブパスの名前に依らず解決させるため。コメント・`data-href`・`script` の中の文字は数えない |

- 静的な検査が見るのは上の表だけである。サブパスの下での実際の解決と直接リンクは、ブラウザの試験
  （delivery-subpath・delivery-bases・delivery-direct-links。DLV-1・DLV-2・DLV-7）が確かめる
- 試験用の口が無いことは `tools/check-delivery.sh`、通信の手段が無いことは `scripts/check-no-egress.sh` が確かめる
- 雛形のビルドが成果物を出すのは #1189（TASK-772）からである。それまでの検査は、`scripts/test-build-web.sh` が
  エンジンの配信物（教材 IR を compile して入れたもの）に `--dist` を渡して流す

## 6. 検査の限界

- 自分たちが書く構成の誤りを防ぐための検査であり、悪意ある変更を防ぐ境界ではない（`check-fork-ci.sh` と同じ）
- 中身の正しさ（教材パックが通ること・試験データが足りること・ビルドが通ること）は見ない。後続のタスクの試験が見る
- `index.html` 以外のファイル（`app.js`・WASM の glue）の参照の形は静的に見ない（5 節のブラウザの試験に任せる）
- 実際の fork での実行はしていない（D-29 の行わない確認）
