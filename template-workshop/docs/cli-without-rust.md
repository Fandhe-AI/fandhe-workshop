# Rust を入れずに `fandhe-pack` を使う

教材の作成者が、Rust を入れていない端末で、配布された `fandhe-pack` の実行ファイルだけを使って教材パックを
検証（`validate`）・テスト（`test`）する手順です（TMPL-7）。

- 確かめた日: 2026-12-08
- 対象: Apple シリコンの macOS だけ（下の「確かめていない OS・CPU」）

## 配布物

作成者に Rust の導入は求めません。`fandhe-pack` は、OS・CPU ごとの実行ファイルとしてエンジン repo のリリースで
配ります（TASK-414 の決定）。`cargo install` は案内しません。配布物は署名・公証の無い tar.gz と、照合用の
`.sha256` です。tar.gz には、実行ファイル・案内文の `README.txt`・ライセンス文が入っています。

2026-12-08 の時点で、リリースはまだ公開していません。公開までは、Rust のある端末でエンジン repo の
`make build-pack-release` が作る同じ形の配布物（`dist/pack-release/` の 2 つのファイル）を受け取って使います。

## 手順

`<版>` は配布物のファイル名にある版に置き換えます。落とした 2 つのファイルは、教材 repo の外の同じディレクトリ
（例 `~/fandhe-pack`）に置きます。教材 repo の中に置くと、展開したファイルを誤って commit することがあります。

1. 照合します。`OK` と出れば一致です

    ```text
    cd ~/fandhe-pack
    shasum -a 256 -c fandhe-pack-<版>-aarch64-apple-darwin.tar.gz.sha256
    ```

2. 展開します

    ```text
    tar -xzf fandhe-pack-<版>-aarch64-apple-darwin.tar.gz
    ```

3. 実行ファイル 1 つの quarantine の属性を外します。実行ファイルには署名も公証も無いため、ブラウザで落とすと
    macOS が起動を止めることがあります。属性が無いときは `No such xattr` と出ますが、無害です

    ```text
    cd fandhe-pack-<版>-aarch64-apple-darwin
    xattr -d com.apple.quarantine fandhe-pack
    ```

4. 教材 repo のルートに移り、教材パックを検証します。最終行が `OK:` なら診断 0 件です

    ```text
    ~/fandhe-pack/fandhe-pack-<版>-aarch64-apple-darwin/fandhe-pack validate packs/minimal-pack
    ```

5. 教材テストを流します。終了コード 0 で、集計の行が全件合格を示せば通っています

    ```text
    ~/fandhe-pack/fandhe-pack-<版>-aarch64-apple-darwin/fandhe-pack test packs/minimal-pack
    ```

`packs/minimal-pack` は自分の教材パックのディレクトリ（`workshop.yaml` があるところ）に置き換えます。出力の読み方と
ふだんの流れは、`README.md` の「作成者向けの資料」の表にある「作成者向け CLI の使い方」にあります。

## 確かめた範囲

- Apple シリコンの macOS: 配布物の作成のたびに、エンジン repo の試験が、`cargo`・`rustc` を PATH から外した環境で
  `validate`・`test` を流し、実行ファイルの依存が OS 標準のライブラリ（`libSystem`）だけであることを確かめます
  （TASK-416）
- この文書の手順: 2026-12-08 に、Apple シリコンの macOS で、`cargo`・`rustc`・`~/.cargo/bin` を含まない PATH
  （`/usr/bin:/bin`）だけで 1〜5 を流し、雛形の `packs/minimal-pack` の `validate` が診断 0 件、`test` が全件合格
  （終了コード 0）になりました。quarantine の属性を付けた実行ファイルでも、手順 3 で属性が外れることを確かめました

## 確かめていない OS・CPU

次の OS・CPU は、配布物が無く、Rust を入れていない端末での確認もしていません（D-19）。確かめるまでは未確認として
扱ってください。確認（TASK-417）の結果が出たら、この節に追記します。

- Windows
- Intel の macOS
- x86_64 の Linux
