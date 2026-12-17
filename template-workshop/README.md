# template-workshop

教材 repo の雛形（仮称）の置き場です。
現時点ではライセンスの表記と、第 2 教材「レビューの頼み方」の例の置き場（[`examples/review-request/`](./examples/review-request/docs/requirements.md)。
要件の記録と、教材パックの骨格（Step は 8 つの正しい経路と、模範解答 2 通り。練習データと文書のビューの 5 行を含みます。誤答への応答は今後足します））を置いています。
第 3 教材「タスクの分解と進行管理」の例の置き場（[`examples/task-breakdown/`](./examples/task-breakdown/docs/requirements.md)）も用意しました。
タスクの木とカードの一覧のビューの動作を確かめた記録と確認用の小さな教材パック（`probes/views/`）に加え、本体の教材パック（1 章・8 Step。章立てと Step は同じ記録の 7 節）を置いています。
エンジンの差分が 0 行だったことの記録は `docs/engine-zero-diff/task-breakdown/`（リポジトリ直下の `docs/` にある `README.md`） にあります。
構成（直下に置くもの・エンジンの版の指定 `ENGINE_REV`・CI のジョブの分離・成果物の形）は、エンジン repo の `docs/template-layout.md`（リポジトリ直下の `docs/`。版 2）で定めています。
ビルド・教材テスト・閲覧に要る道具の版は [`docs/toolchain.md`](./docs/toolchain.md) にあり、Rust の版は `rust-toolchain.toml` で最新の stable に追従します。
`packs/minimal-pack/` は、エンジン repo の `docs/examples/minimal-pack/`（作成者向けの最小の教材パックの例）と同じ内容の写しです。
複製した直後に `fandhe-pack validate` が診断 0 件、`fandhe-pack test` が全件合格することと、例と一致することを、
エンジン repo の試験（`crates/pack/tests/examples_pack.rs` の `tmpl3_`）が確かめます。
上流（Claude Code・GitHub など）を参照しない教材では、演出と実際の挙動の対応表の文書を空のままにでき、置かなくてもかまいません。
対応表は教材パックに読み込まれず、`validate`・`test` の結果は変わりません（`crates/pack/tests/upstream_map_template.rs` の `tmpl15_`）。
試験データは repo の中で自己完結させます（[`testdata/README.md`](./testdata/README.md)）。CI と配信のワークフローは下の「CI と配信」にあります。

## エンジンの版

この雛形はエンジンのソースを含みません。`ENGINE_REV` に書いたエンジン repo の commit（40 桁）を、
CI のビルド・テストのジョブが取得して使います。
複製したときと、エンジンの版を上げるときの書き替え方、crates.io などで公開された版の指定へ移る手順は、
エンジン repo の `docs/template-layout.md` の 3.1 節にあります。
エンジンの版を上げるときに雛形の変更を差分で取り込む手順は、エンジン repo の `docs/template-update-procedure.md` にあります。

## CI と配信

- `.github/workflows/ci.yml`: pull request と main への push で、`ENGINE_REV` のエンジンから `fandhe-pack` をビルドし、
  `packs/` の教材パックごとに `validate` と `test` を流します。本体は `.github/scripts/build-test.sh` で、
  エンジンを repo の直下の `fandhe/` に置けば手元でも流せます。secret は使いません
- `.github/workflows/deploy.yml`: 配信のワークフローです。手動で起動したときだけ動きます。中身はまだ無く、失敗で止まります。
  全ジョブの `if: github.repository == 'Fandhe-AI/fandhe-workshop'` は、複製した repo では自分の repo 名（`<owner>/<repo>`）に
  替えてください。替えないと、複製した repo ではジョブが飛ばされます

## 作成者向けの資料

教材の書き方の資料は、エンジン repo の `docs/` にあります。エンジンの Rust のソースを読まなくても、次の資料で教材を書けます。
リンクは `ENGINE_REV` の commit に固定しているため、この雛形が使うエンジンの版と同じ内容が開きます。

| 資料 | 分かること |
| --- | --- |
| [構造定義（形式 B）](https://github.com/Fandhe-AI/fandhe-workshop/blob/dc47b939bc9beacd1a216dcfad54f773041292ee/docs/schema-format-b.md) | `workshop.yaml` などの欄・型・必須と、YAML の注意 |
| [語彙（拡張点の一覧）](https://github.com/Fandhe-AI/fandhe-workshop/blob/dc47b939bc9beacd1a216dcfad54f773041292ee/docs/vocabulary/README.md) | `pack.vocab` の宣言と、名前つきの拡張点の索引 |
| [診断コード](https://github.com/Fandhe-AI/fandhe-workshop/blob/dc47b939bc9beacd1a216dcfad54f773041292ee/docs/diagnostics.md) | `fandhe-pack validate` が出す `E-*` の名前と出る条件 |
| [作成者向け CLI の使い方](https://github.com/Fandhe-AI/fandhe-workshop/blob/dc47b939bc9beacd1a216dcfad54f773041292ee/docs/cli-guide.md) | `fandhe-pack` の用意・ふだんの流れ・出力の読み方。画面で確かめる手順（`fandhe-pack preview`）もここにあります |
| [既知の不足（忠実さの限界）](https://github.com/Fandhe-AI/fandhe-workshop/blob/dc47b939bc9beacd1a216dcfad54f773041292ee/docs/known-gaps.md) | エンジンで表せないことと、回避の書き方 |
| [CLI の外部仕様](https://github.com/Fandhe-AI/fandhe-workshop/blob/dc47b939bc9beacd1a216dcfad54f773041292ee/docs/cli.md) | 命令・引数・終了コード・出力の形 |
| [教材の作成者向けの文書](https://github.com/Fandhe-AI/fandhe-workshop/blob/dc47b939bc9beacd1a216dcfad54f773041292ee/docs/pack-authoring.md) | 教材の版と保存済みの履歴、主版を上げる条件 |
| [操作プロファイルと外観](https://github.com/Fandhe-AI/fandhe-workshop/blob/dc47b939bc9beacd1a216dcfad54f773041292ee/docs/operation-profile.md) | 入力欄・コマンドの接頭辞・外観の選び方 |
| [ビュー](https://github.com/Fandhe-AI/fandhe-workshop/blob/dc47b939bc9beacd1a216dcfad54f773041292ee/docs/views.md) | 左エリアの成果物の見せ方（7 種）と絞り込み |
| [教材パックの例](https://github.com/Fandhe-AI/fandhe-workshop/blob/dc47b939bc9beacd1a216dcfad54f773041292ee/docs/examples/README.md) | 最小の教材パックの例と読む順 |
| [文書のビューの本文と、選んだ値の差し込み](./docs/fidelity-limits.md) | 本文を出す書き方（G-4）と、選んだ値を差し込めない限界・回避・諦める範囲（H-3） |
| [Rust を入れずに `fandhe-pack` を使う](./docs/cli-without-rust.md) | 配布された実行ファイルだけで `validate`・`test` を流す手順と、確かめていない OS・CPU |

`ENGINE_REV` を書き替えたら、エンジン repo へのリンクの commit も同じ値に替えてください。対象はこの表と `docs/` 内の資料など、
`examples/` を除く雛形の Markdown にあるリンクです。エンジン repo では、`make check-template-docs` が
リンクの commit と `ENGINE_REV` の一致、リンク先がその commit にあること、雛形の Markdown のリンク切れが 0 件であることを確かめます。

## 第三者によるビルドとテスト

第 2 教材の例は、エンジンと同じ repo の中にあります。公開された repo を取得するだけで、同じ場所でビルドと教材テストを再現できます。secret や private な依存は要りません。
まっさらなコンテナで確かめる手順は、ルートの `README.md` の「まっさらなコンテナでの試験（第三者の再現手順）」にあります（`tools/clean-room.sh run --only pack`）。
結果の記録は `docs/testing.md` の 5.452 です。

雛形から作った教材 repo を、secret なしのまっさらなコンテナでビルド・教材テスト・閲覧まで通した記録と、
所要時間・メモリ（2 GiB 以上）・道具の版・確かめていない範囲は [`docs/clean-room.md`](./docs/clean-room.md) にあります。

## 非公式表示

雛形の教材パック（`packs/minimal-pack/`）は、開始の Step の本文の冒頭に次の 2 つを既定で置いています。

- 「この画面は模擬です」の表示。教材の画面は模擬で、実際の製品の画面とは異なることを示します
- `【非公式表示】` の枠。教材が公式の教材ではないことを書く場所です。文面は作成者が決めます

枠の書き方の例は「本教材は ○○ の公式教材ではありません。画面は模擬で、実際の製品と異なります」です。○○ には、
教材が題材にする製品・サービスの名前を入れます。製品名・商標の表示は、公開の前にリポジトリの管理者が確かめてください。

練習データ（`fixtures/`）は、最初の空でない行に `【架空】` の印を付けます。印が無いと `fandhe-pack validate` が
`E-FICTIONAL-MARK` の診断を出します。練習データ・教材パック・CI の設定には、社内の runner の名前・private な repo の
名前・社内の手順・社内の人名・認証情報を書かないでください。エンジン repo では、`make check-internal-info` が
雛形（`template-workshop/`）の語を照合します。

## ライセンス

この雛形は、エンジンと同じ `MIT OR Apache-2.0` で配布します。
本文は同じディレクトリの [LICENSE-MIT](./LICENSE-MIT) と [LICENSE-APACHE](./LICENSE-APACHE) です。

雛形から教材 repo を作るときは、この 2 つのファイルとこの節を残してください。雛形から引き継いだ部分のライセンスの表記になります。

### 教材のライセンス

雛形から作る教材 repo のコード・文章・画像のライセンスは、作成者が決めます。雛形はどれも強制しません。決めたライセンスは、教材 repo の README に、コードと文章・画像を分けて書いてください。

迷ったときの既定の案は、Fandhe-AI の教材と同じ次の組み合わせです。

| 対象 | 既定の案 |
| --- | --- |
| コード（教材パックの設定・テスト・スクリプト） | `MIT OR Apache-2.0`（雛形と同じ。本文は上の 2 つのファイル） |
| 文章・画像・図 | CC BY 4.0（コードのライセンスとは分けて書く） |

既定の案を使うときは、次も決めて書いてください。

- 著作権者の表記（例: `<作成者または組織> / <教材 repo 名> contributors`）
- 画像・図は自作のものに限って CC BY 4.0 にし、第三者の素材は元のライセンスに従うこと
- CC BY 4.0 で許諾するのは文章・画像の著作物で、名前・ロゴなどの商標の使用は含まないこと
