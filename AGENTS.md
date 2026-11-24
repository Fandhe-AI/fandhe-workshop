# AGENTS.md

## 文書の位置づけ

本リポジトリ（fandhe-workshop）で作業するすべての AI エージェント・開発者、および ai-review（provider: codex）による
PR 自動レビュー（`.github/workflows/ai-review.yml`。Fandhe-AI/actions の reusable workflow を呼び出す薄い wrapper）が
共通で用いる**レビュー観点集**である。ai-review の既定 prompt は、PR の base コミットにある本書をレビュー基準として
読み込む。本書の変更は、マージ後の次の PR から有効になる。

各観点の一次情報源は `CLAUDE.md`・`.claude/rules/`・`README.md`・各ファイル冒頭のコメントであり、本書は重複記載を
避けて要点と参照だけをまとめる。本書と一次情報源が食い違う場合は、本書を正とする。

### ai-review が読めるもの・読めないもの

- 読める: PR の差分・変更ファイルの一覧・PR の head の作業ツリー・base の本書と `CLAUDE.md`・人が付けた未解決の
  レビュースレッド。`.claude/`・`.agents/` は作業ツリーから削除されるが、base の版は `git show <base>:<path>` で読める
- 読めない: PR 本文・issue・ai-review の指摘スレッドへの返信（返信は次の巡に渡らない）・`docs/spec/`（private の
  submodule で、取得されない）
- 本書に無い規約は、base の `.claude/rules/`・`CLAUDE.md` を `git show` で読んで根拠にしてよい。PR の側の版は根拠にしない
- 読めないものだけにある事柄は、判定の根拠にしない。判定に要る要点は、本書か repo の中の読める場所（`README.md`・
  `docs/`・試験ファイルとスクリプトの冒頭のコメント）に置く

本リポジトリは public で、現時点の中身は開発基盤（Make・シェルスクリプト・lefthook・GitHub Actions）と Claude Code の
設定に加え、Cargo ワークスペースの骨格（Rust）である。エンジンの実装コードは骨格のみのため、実装コードに関する観点は
実装が入るにつれて適用範囲が広がる。

## 優先度の定義

| 優先度 | 意味 | 扱い |
|---|---|---|
| P0 | 秘密情報の漏えい・脆弱性・検査やゲートの無効化に直結する | 修正必須。`codex / review` が失敗し、マージできない |
| P1 | 設計原則・運用規約への違反 | 修正必須。P0 と同じく `codex / review` が失敗し、マージできない |
| P2 | 提案。可読性・保守性・文書の追随の改善 | 任意。ジョブは失敗しない |

- ai-review は P0・P1 の指摘が 1 件でもあるとジョブを失敗させる（`block-priorities` の既定。P0・P1 は対象から外せない）。
  したがって P1 は「見送ってよい推奨」ではなく、**マージ前に解消が必要な指摘**として付ける
- P0 と P1 の違いは影響の性質であり、マージ可否ではない。P0 は公開リポジトリでの実害（漏えい・未検査のマージ）に
  直結するもの、P1 は規約違反で、放置すると基盤の一貫性が崩れるものに付ける
- 指摘が誤りだと判断した場合は、根拠が読み取れるようにコード・コメント・一次情報源を直して再レビューを受ける。
  ゲートの設定を弱めて通さない
- 好みの問題や、規約に根拠の無い改善案には P2 を付ける。ここに列挙の無い一般的な品質問題は、既定の重要度判断に従う

### 試験の判定の範囲と、検討中の仕様

「試験の判定がどこまで拾えるか」（検出の漏れ・判定の穴）の指摘は、次の規則で重要度を付ける（2026-11-22 の利用者の判断。
同じ種類の P1 が巡ごとに出続け、PR が収束しなかったため）。

- この節は、PR が足す・変える試験について、その判定が拾う範囲の指摘にだけ使う。本書の既存の P0・P1 の項目
  （検査やゲートの無効化、`scripts/hooks/test-hooks.sh` の検出ケースの削除・期待値の弱体化、セキュリティの観点など）に
  当たる指摘は、その項目が先に当たり、この節で下げない。既存の試験を変える PR で、変更の前の判定が検出していた回帰を
  変更の後に拾えなくする指摘も、この節で下げない（従来の重要度のまま）
- 試験の判定の範囲は、次のうち repo の中で読めるものまでとする。その範囲の中で判定が誤る・素通りする指摘は、従来どおり P1 にする
  - 試験ファイルの冒頭の、確かめること・限界・範囲外の記述（例: `tools/browser/shell-narrow-ch1.test.mjs` の冒頭）
  - `docs/testing.md` の該当する節の記録（目的・数え方・限界・範囲外）
  - 試験が対象とする動作に適用される既存の契約（`docs/` の契約の文書・公開 API・既存の呼び出し元が保証する入力。
    試験側に個々の条件が明記されているかを問わない）
- 仕様の固定定義や issue の完了条件を範囲の根拠にするときは、その要点を出典の番号（仕様の項目の ID・`TASK-NNN`・`#NNNN`）
  つきで、試験ファイルの冒頭か `docs/testing.md` に写す。写していない仕様・issue は範囲の根拠にならず、範囲の記述が
  無い試験は、この節で下げない。写すのは公開してよい要点だけで、社内の事情・未公開の計画・private の URL は写さない
- その範囲を越える「仮に壊れたら見逃す」（上のどれにも無い場面や形での検出漏れ。検証の対象外の条件を足す提案）は P2 にする。
  ただし、P2 に下げるのは、範囲の記述がその場面を範囲外・限界として挙げている場合と、写した出典の条件のどれにも当たらない
  ことを範囲の記述から示せる場合に限る。写し漏れ（写した出典に、写していない条件が残りうること）は範囲外の根拠にならず、
  その場面は従来の重要度のまま扱う。適用される固定定義と完了条件が範囲に漏れなく写されていることは、人のレビューで確かめる
- 上の範囲の記述と既存の契約のどちらにも期待の結果が無い論点（仕様で検討中の項目の意味論）についての指摘は、1 件に
  まとめて P2 の「仕様への問い」にする。Should の項目でも、上の範囲の記述が期待の結果を明示して採っている箇所は P1 にする。
  既存の契約が期待の結果を定めている場合は、仕様が検討中でも P1 が優先する
- プロダクトの動作の不具合（実際に起きる誤動作・データの損失・セキュリティ）は、この節の対象外で、従来どおり P0・P1 にする
- ai-review には指摘への返信が届かず、次の巡では同じ指摘が新しいスレッドで出る。P2 に下げる根拠は、返信ではなく
  上の範囲の記述（試験ファイルの冒頭・`docs/testing.md`）に書き、差分から読めるようにする。根拠を示せない指摘は下げない
- P2 に下げた指摘は捨てず、issue に残す（まとめて 1 件でよい）

## 観点 1: セキュリティ

一次情報源は `.claude/rules/security.md`・`.claude/rules/git-hooks.md`・`.claude/rules/github-actions.md`。

### 秘密情報

- トークン・鍵・パスワード・認証情報入り URL の、コード・設定・ルール・文書・テストへの混入: **P0**
- `.env` 系ファイルの追加（雛形の `.env.example` を除く）、`.gitignore` の `.env` 除外の削除: **P0**
- `.mcp.json`・`.claude/settings.json` への値の直書き（環境変数参照にしていない）: **P0**
- `.env.example` への実値らしき値の記載（キー名と空値・ダミー値以外）: **P1**
- 検出した秘密情報の値そのものを、ログ・エラー出力・PR 本文へ出す実装: **P0**

### 検査・ゲートの無効化（fail-open）

- `scripts/hooks/secret-scan.sh`・`scripts/hooks/commit-msg-check.sh` で、検査自体の失敗を「検出なし」として扱う変更
  （終了状態 2 以上の握りつぶし・`|| true`・冒頭の自己テストの削除・`LC_ALL=C` の削除・`git diff` の
  `--no-color --no-ext-diff --no-textconv` 等の削除）: **P0**
- `ci.yml` の `ci-complete` の弱体化（`needs` からのジョブの除外・`skipped` を許容する条件の拡大・`if: always()` の
  削除・`continue-on-error` の追加）: **P0**
- ジョブを追加したのに `ci-complete` の `needs` へ追加していない（未検査のままマージ可能になる）: **P0**
- `--no-verify`・`LEFTHOOK=0` を使う手順・スクリプト・hook の追加: **P0**
- `ai-review.yml` の `skip-branch-prefixes` の拡大、接頭辞以外の条件によるレビューの skip の新設: **P0**
- `scripts/hooks/test-hooks.sh` の検出ケースの削除・期待値の弱体化: **P1**
- ツールが無い場合に未検査のまま成功させる変更（`require_cmd` の削除等）: **P1**

### GitHub Actions

- PR タイトル・ブランチ名・Issue 本文など利用者が決められる値を、`run:` へ `${{ }}` で直接展開する: **P0**
- `pull_request_target` の導入、fork PR のコードが self-hosted runner で動く経路の追加: **P0**
- self-hosted runner の新規利用（`ai-review.yml` の `codex / review` は既存の例外）: **P1**
- `permissions` の過剰な付与、ワークフローのトップレベル `permissions` の削除、`actions/checkout` の
  `persist-credentials: false` の削除: **P1**
- サードパーティ action のコミット SHA 固定の解除、ツール導入の版固定・SHA256 検証の削除: **P1**
- `npx` で実行するパッケージの版を exact で固定していない（`.mcp.json` 等）: **P1**

### シェル

- 利用者が決められる値・外部から取得した文字列を、`eval` やクォート無しの展開でコマンドに渡す: **P0**
- 上記に当たらない未クォートの変数展開・`eval` の使用: **P1**

### エンジンの実装（Rust）

一次情報源は `.claude/rules/coding-rust.md`。教材データは、エンジンから見て信頼できない入力として扱う。

- `unsafe` を理由（`// SAFETY:`）なしで書く、`#![forbid(unsafe_code)]` を外す: **P1**
- `#[allow(...)]` を `reason` なしで書く、crate 単位の広い抑止を足す、`[lints] workspace = true` を外す・
  ルートの `[workspace.lints]` を弱める: **P1**
- 本番コードの `unwrap()` / `expect()` / `panic!` で、教材データ・利用者入力の不正を異常終了にする: **P1**
- 教材データの読み込み失敗を握りつぶす（エラーに何が不正かを含めない・`Result` を捨てる）: **P1**
- crate 間の依存の向き（`docs/architecture.md`）に反する依存の追加、`make check-deps` の検査の弱体化: **P1**
- `core` に特定の教材の知識・実行環境（ブラウザ・ファイル I/O）への依存を持ち込む: **P1**
- 公開 API に `///` が無い、crate の入口に `//!` が無い: **P2**

- 教材データ・利用者入力を、エスケープせずに HTML・シェル・クエリへ埋め込む: **P0**
- 教材データ中のパスで、意図した範囲の外を読み書きできる（パストラバーサル）: **P0**
- 教材データ・利用者入力から組み立てた URL を、宛先の制限なく取得する: **P1**
- 依存の版を固定していない・lockfile をコミットしていない: **P1**

## 観点 2: アーキテクチャ・設計整合

一次情報源は `CLAUDE.md`・`.claude/rules/makefile.md`・`git-hooks.md`・`github-actions.md`・`coding-shell.md`・
`rust-build-profile.md`。

### エンジンと教材の分離

- エンジンは特定の教材の知識を持たない。特定の教材の章・Step・文言・判定条件を、エンジン側にハードコードする: **P1**
- `docs/` の契約の文書（`docs/architecture.md`・`docs/engine-api.md`・`docs/cli.md`・`docs/diagnostics.md` 等）や、
  試験ファイルの冒頭・`docs/testing.md` に写した仕様の要点と食い違う実装を、理由の説明なしに入れる: **P1**。
  仕様（`docs/spec/`。private の submodule）そのものとの照合は ai-review では行えず、人のレビューで確かめる。差分が仕様の
  項目の ID を挙げる、または仕様に定めのある動作を変える PR は、人のレビューで仕様と照合する。人が写していない仕様との
  食い違いを見つけた場合も、P1 と同じく、説明か修正をマージ前に求める

### 入口は複数でも、処理の定義は一つ

- `Makefile` のレシピに複数行のシェル・`if` / `for`・ロジックを書く（`scripts/*.sh` の 1 行呼び出しにしていない）: **P1**
- 中身の無いターゲット（`@true` 等）の追加: **P1**
- 同じ検査を CI・lefthook・Makefile に重ねて定義する（CI が `make <target>` / `scripts/*.sh` を呼ばず独自に実装する）: **P1**
- GNU Make 3.82 以降でしか動かない機能（`.ONESHELL`・`.RECIPEPREFIX` 等）の使用: **P1**

### ターゲットの契約

- `check` がソース・設定を変更する、`doctor` が導入・修復を行う、`setup` が既存の `.env` を上書きする、
  `test-hooks` が作業ツリーを変更する: **P1**
- 既存のターゲット名・引数・終了コードを、呼び出し元（`ci.yml`・`lefthook.yml`・README）を更新せずに変える: **P1**

### Git hooks

- テスト・ビルド・リポジトリ全体の lint など、staged 限定で 1 秒未満に収まらない検査をフックへ追加する: **P1**
- `pre-commit` の `parallel: true` の解除、`{staged_files}`・`glob`・`exclude` による対象の絞り込みの削除: **P1**
- `scripts/hooks/` を変更したのに、`scripts/hooks/test-hooks.sh` に回帰ケースを追加していない: **P1**

### CI

- 既存ワークフローへのジョブ追加で済む内容に、新しいワークフローを追加する: **P1**
- 必須チェックを含むワークフローに、ワークフロー単位の `paths` / `paths-ignore` を付ける
  （未実行のチェックが pending のまま残り、マージできなくなる）: **P1**
- ジョブの `name:` の変更・ジョブの追加と削除を、ruleset の必須チェックとの整合に触れずに行う: **P1**。ruleset は
  repo の外にあり ai-review から見えないため、整合は差分（ワークフローのコメント・`README.md` の「CI」節）から判定する。
  必須チェックの登録の方針は `README.md` の「CI」節
- キャッシュ方針への違反（PR からの保存・再帰 glob のキー・効果の実測なし）: **P1**。実測の結果は、キャッシュの step の
  直前のコメントに書かれているかで判定する（PR 本文は ai-review から読めない）
- `timeout-minutes` の無いジョブ、PR との二重実行になる発火条件（全ブランチへの `push`）: **P1**

### シェルスクリプト

- macOS 標準の bash 3.2 で動かない書き方（`mapfile`・連想配列・`${var,,}`・空配列の `"${arr[@]}"` 等）: **P1**
- `#!/usr/bin/env bash` と `set -euo pipefail` の欠落、`scripts/lib.sh` の `reject_args`・`require_cmd` を使わない
  新規スクリプト: **P1**
- 理由の書かれていない `# shellcheck disable`、ファイル単位・リポジトリ単位の抑止の追加: **P1**

### 編集しないパス

- `.agents/skills/**`・`.claude/skills/**` の手編集（`skills-lock.json` の更新を伴わない変更）: **P1**
- `docs/spec/` の参照先を、理由の説明なしに変える・`update = none` を外す: **P1**

### Claude Code の設定

- Agent の `model:` に、`CLAUDE.md` の model 配分表に無い alias を書く: **P1**
- 調査・レビュー・検証用の Agent（`explorer`・`reference-researcher`・`reviewer`・`security-auditor`・`test-runner`）へ
  `Edit`・`Write` を与える: **P1**
- 特定のパスにしか関係しないルールを、`paths:` を付けずに常時読み込みにする: **P2**

### Rust の導入時

- `.claude/rules/rust-build-profile.md` に反する導入（ルートの `Cargo.toml` に dev プロファイルが無い・ビルド設定を
  変えたのに CI キャッシュのキーへの影響を確認していない）: **P1**

## 観点 3: 再利用・アセット化

本リポジトリの開発基盤は `Fandhe-AI/template-dev` から作成しており、エンジンは教材から独立した汎用 OSS として
配布する。どちらも「他へ持ち出せること」を前提に確認する。

- スクリプトに、リポジトリ名・絶対パス・個人の環境に依存する値をハードコードする（`scripts/lib.sh` の `ROOT_DIR` を
  使わず cwd に依存する実装を含む）: **P1**
- 教材データの形式（スキーマ）を変える変更で、仕様・文書・サンプルの更新が伴っていない: **P1**
- エンジンの汎用部分と、教材ごとに差し替える拡張点が分かれていない（導入後に適用）: **P2**
- 版・SHA256 などの値を複数箇所に重ねて定義する（`ci.yml` の `env` のような単一の宣言点を崩す）: **P2**
- テンプレートへ還元できる汎用的な改善に、本リポジトリ固有の事情を混ぜている: **P2**
- 構成・コマンド・CI・ルール・Agent を変えたのに、`README.md`・`CLAUDE.md`・`scripts/help.sh` が追随していない: **P2**
- ファイル冒頭のコメントに、役割・呼び出し元・終了コードが無い（`.claude/rules/code-comment-style.md`）: **P2**

## リポジトリ固有の観点

- **Conventional Commits（日本語）**: コミット件名・PR タイトルは `<type>[(<scope>)][!]: <日本語の要約>`
  （`.claude/rules/conventional-commits.md`）。形式は CI が検証するため、指摘するのは type の選び方と
  1 コミット 1 目的の逸脱に限る: **P2**
- **日本語スタイル**: 文書・コメントは日本語、スクリプトのエラー・usage の出力は英語
  （`.claude/rules/japanese-style.md`）。相対的な日付（「昨日」等）を文書に残さない: **P2**
- **計測値の日付**: 時間予算・棚卸し結果などの計測値を、計測日なしで書く・変える: **P2**
- **スコープ外の混入**: PR の目的と無関係な修正を混ぜる（`.claude/rules/out-of-scope-tracking.md`）: **P2**

## 運用上の注記

- `.editorconfig` への準拠・shellcheck の警告・コミット件名と PR タイトルの形式・フックスクリプトの回帰テストは、
  既存の CI（`ci.yml`）が機械判定する。本レビューで重ねて指摘しなくてよい
- 本書の基準を弱める変更（P0・P1 の項目の削除・降格）は、それ自体を P1 として指摘し、一次情報源
  （`.claude/rules/` 等）の変更と整合しているかを確認する
- `update-external.yml` が作る日次の同期 PR（ブランチ名が `chore/skills-update-`・`chore/submodule-update-` で始まる）は、
  上流の取り込みそのものでありこの PR では直せないため、ai-review の対象から外している
- エンジンの実装言語を導入する PR では、コーディング規約（`.claude/rules/coding-<lang>.md`）の追加と同時に、
  本書の「エンジンの実装」の項目を、その言語・構成に合わせて具体化する（Rust は `coding-rust.md` と本書で実施済み）

## Fandhe-AI/actions の参照方式（`@latest`）

`Fandhe-AI/actions`（組織内の上流リポジトリ）の reusable workflow は、可変タグ `@latest` で参照する
（`.claude/rules/github-actions.md` のジョブ追加チェックリスト）。本書の「コミット SHA 固定」の観点は
**サードパーティの action にだけ**適用し、`Fandhe-AI/actions` への `@latest` 参照を指摘しない。
