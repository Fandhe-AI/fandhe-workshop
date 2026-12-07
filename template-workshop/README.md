# template-workshop

教材 repo の雛形（仮称）の置き場です。現時点ではライセンスの表記と、第 2 教材「レビューの頼み方」の例の置き場（[`examples/review-request/`](./examples/review-request/docs/requirements.md)。要件の記録と、教材パックの骨格（Step は 8 つの正しい経路と、模範解答 2 通り。練習データと文書のビューの 5 行を含みます。誤答への応答は今後足します））を置いています。第 3 教材「タスクの分解と進行管理」の例の置き場（[`examples/task-breakdown/`](./examples/task-breakdown/docs/requirements.md)）も用意しました。タスクの木とカードの一覧のビューの動作を確かめた記録と確認用の小さな教材パック（`probes/views/`）に加え、本体の教材パック（1 章・8 Step。章立てと Step は同じ記録の 7 節）を置いています。エンジンの差分が 0 行だったことの記録は `docs/engine-zero-diff/task-breakdown/`（リポジトリ直下の `docs/` にある `README.md`） にあります。構成（直下に置くもの・エンジンの版の指定 `ENGINE_REV`・CI のジョブの分離・成果物の形）は、エンジン repo の `docs/template-layout.md`（リポジトリ直下の `docs/`。版 2）で定めています。ビルド・教材テスト・閲覧に要る道具の版は [`docs/toolchain.md`](./docs/toolchain.md) にあり、Rust の版は `rust-toolchain.toml` で最新の stable に追従します。`packs/minimal-pack/` は、エンジン repo の `docs/examples/minimal-pack/`（作成者向けの最小の教材パックの例）と同じ内容の写しです。複製した直後に `fandhe-pack validate` が診断 0 件、`fandhe-pack test` が全件合格することと、例と一致することを、エンジン repo の試験（`crates/pack/tests/examples_pack.rs` の `tmpl3_`）が確かめます。上流（Claude Code・GitHub など）を参照しない教材では、演出と実際の挙動の対応表の文書を空のままにでき、置かなくてもかまいません。対応表は教材パックに読み込まれず、`validate`・`test` の結果は変わりません（`crates/pack/tests/upstream_map_template.rs` の `tmpl15_`）。`testdata/` はまだ空で、`.github/workflows/` の 2 つは失敗で止まる骨格です。中身は後続の作業で足します。

## エンジンの版

この雛形はエンジンのソースを含みません。`ENGINE_REV` に書いたエンジン repo の commit（40 桁）を、
CI のビルド・テストのジョブが取得して使います（ジョブの中身は後続の作業で足します）。
複製したときと、エンジンの版を上げるときの書き替え方、crates.io などで公開された版の指定へ移る手順は、
エンジン repo の `docs/template-layout.md` の 3.1 節にあります。

## 第三者によるビルドとテスト

第 2 教材の例は、エンジンと同じ repo の中にあります。公開された repo を取得するだけで、同じ場所でビルドと教材テストを再現できます。secret や private な依存は要りません。まっさらなコンテナで確かめる手順は、ルートの `README.md` の「まっさらなコンテナでの試験（第三者の再現手順）」にあります（`tools/clean-room.sh run --only pack`）。結果の記録は `docs/testing.md` の 5.452 です。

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

この雛形は、エンジンと同じ `MIT OR Apache-2.0` で配布します。本文は同じディレクトリの [LICENSE-MIT](./LICENSE-MIT) と [LICENSE-APACHE](./LICENSE-APACHE) です。

雛形から教材 repo を作るときは、この 2 つのファイルとこの節を残してください。教材 repo の著作権者の表記と教材のライセンスの案内は、雛形の整備の中で別に扱います。
