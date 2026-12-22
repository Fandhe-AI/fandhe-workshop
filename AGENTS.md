# AGENTS.md

## 文書の位置づけ

本リポジトリ（fandhe-workshop）で作業するすべての AI エージェント・開発者、および ai-review（codex・antigravity ほか）による
PR 自動レビュー（`.github/workflows/ai-review.yml`。Fandhe-AI/actions の reusable workflow を呼び出す薄い wrapper）が
共通で用いる**レビュー観点集**である。ai-review の既定 prompt は、PR の base コミットにある本書をレビュー基準として
読み込む。本書の変更は、マージ後の次の PR から有効になる。

各観点の一次情報源は `CLAUDE.md`・`.claude/rules/`・`README.md`・各ファイル冒頭のコメントであり、本書は重複記載を
避けて要点と参照だけをまとめる。レビューの判定の基準と重さの正本は本書で、その範囲で本書と一次情報源が食い違う場合は
本書を正とする（ai-review が基準として読むのは base の本書のため）。作業の手順（コマンド・委譲・コミットや PR の作り方・
運用者が行う確認など）は、一次情報源を参照する。本書に無い基準の扱いは、次の節のとおり。

### ai-review が読めるもの・読めないもの

- 読める: PR の差分・変更ファイルの一覧・PR の head の作業ツリー・base の本書と `CLAUDE.md`・人が付けた未解決の
  レビュースレッド。`.claude/`・`.agents/` は作業ツリーから削除されるが、base の版は `git show <base>:<path>` で読める
- 読めない: PR 本文・issue・ai-review の指摘スレッドへの返信（返信は次の巡に渡らない）・`docs/spec/`（private の
  submodule で、取得されない）
- 本書に無い規約は、base の `.claude/rules/`・`CLAUDE.md` を `git show` で読んで根拠にしてよい。PR の側の版は根拠にしない
- 読めないものだけにある事柄は、判定の根拠にしない。判定に要る要点は、本書か repo の中の読める場所（`README.md`・
  `docs/`・試験ファイルとスクリプトの冒頭のコメント）に置く

本リポジトリは public である。中身は開発基盤（Make・シェルスクリプト・lefthook・GitHub Actions）・Claude Code の設定・
エンジンの実装（Cargo ワークスペースの 4 crate とブラウザ試験）である。

## 優先度の定義

| 優先度 | 意味 | 扱い |
| --- | --- | --- |
| P0 | 秘密情報の漏えい・脆弱性・検査やゲートの無効化に直結する | 修正必須。ai-review の集約（`ai-review / ai-review-gate`）が失敗し、マージできない |
| P1 | 設計原則・運用規約への違反。本文で重さの定まらない不具合の既定（下の「重さの当て方」） | 修正必須。P0 と同じく ai-review の集約（`ai-review / ai-review-gate`）が失敗し、マージできない |
| P2 | 提案。可読性・保守性・文書の追随の改善。本文で P2 と明記した項目と、下の「重さの当て方」の例外 | 任意。ジョブは失敗しない |
| P3 | 軽微な提案・スタイル | 任意。付けなくてよい |

- ai-review は P0・P1 の指摘が 1 件でもあるとジョブを失敗させる（`block-priorities` の既定。P0・P1 は対象から外せない）。
  したがって P1 は「見送ってよい推奨」ではなく、**マージ前に解消が必要な指摘**として付ける
- P0 と P1 の違いは影響の性質であり、マージ可否ではない。P0 は公開リポジトリでの実害（漏えい・未検査のマージ）に
  直結するもの、P1 は規約違反で放置すると基盤の一貫性が崩れるものと、重さの定まらない不具合に付ける
- 指摘が誤りだと判断した場合は、根拠が読み取れるようにコード・コメント・一次情報源を直して再レビューを受ける。
  ゲートの設定を弱めて通さない
- 好みの問題や、規約に根拠の無い改善案には P2 を付ける。ただし、次の P3 の条件を満たす提案は P3 にする
- P3 は、表記・整形・語の選び方など、読み手の理解と保守に影響しないスタイルだけの提案に限る。可読性・保守性に
  影響する提案や、上の好みの問題・規約に根拠の無い改善案のうち P3 の条件を満たさないものは P2 にする

### 重さの当て方

誤りの重さは P1 を既定とし、P2 は下の例外に限る（オーナー判断: 2026-11-24。列挙の無い試験の追加の要求が既定の
判断で P1 になり、マージを止めていたため）。根拠は `docs/decisions/2026-11-24-review-weight-p1-default.md`。

- 重さは次の順で当てる
  - 先に: 本書の本文で P0・P1・P2 と明記した項目（観点 1〜3・「優先度の定義」の好みの問題の P2 など）と、
    「試験の判定の範囲と、検討中の仕様」の節（2026-11-22）を当てる
  - 次に: それで重さの定まらない不具合にだけ、P1 の既定と下の例外を当てる。例外に当たらない限り P1 にする
- P0 は今のまま変えない。P0 に当たるものは、例外の型に当たっても P0 にする
- データを黙って失う誤りは、起きる条件が稀でも、例外の型に当たっても P1 以上（P0 に当たれば P0）にする
- 観点 1〜3 で P0・P1 と書いた項目は、この当て方で削除も降格もしない
- 例外（試験の追加の要求）: 分岐・境界値ごとの試験が無いことを理由に試験の追加を求める指摘は P2 にする。既存の試験の
  削除・期待値の弱体化と、`scripts/hooks/` を変えたときに `scripts/hooks/test-hooks.sh` の回帰ケースが欠けていること
  （観点 2「Git hooks」）は、従来の重さのまま扱う。PR が足す・変える試験の判定の範囲の扱いは「試験の判定の範囲と、
  検討中の仕様」の節のとおりで、この例外で変えない

### 試験の判定の範囲と、検討中の仕様

「試験の判定がどこまで拾えるか」（検出の漏れ・判定の穴）の指摘は、次の規則で重要度を付ける（オーナー判断: 2026-11-22。
同じ種類の P1 が巡ごとに出続け、PR が収束しなかったため）。

- この節は、PR が足す・変える試験について、その判定が拾う範囲の指摘にだけ使う。本書の既存の P0・P1 の項目
  （検査やゲートの無効化、`scripts/hooks/test-hooks.sh` の検出ケースの削除・期待値の弱体化、セキュリティの観点など）に
  当たる指摘は、その項目が先に当たり、この節で下げない。既存の試験を変える PR で、変更の前の判定が検出していた回帰を
  変更の後に拾えなくする指摘も、この節で下げない（従来の重要度のまま）
- 試験の判定の範囲は、仕様の固定定義、PR が対応する issue の完了条件、試験が対象とする動作に適用される既存の契約
  （`docs/` の契約の文書・公開 API・既存の呼び出し元が保証する入力。試験側に個々の条件が明記されているかを問わない）までとする。
  その範囲の中で判定が誤る・素通りする指摘は、従来どおり P1 にする。原典を確かめた人がこの範囲で P1 と判断することは、
  写しの有無に左右されない
- ai-review は仕様（`docs/spec/`）と issue を読めない。ai-review が範囲を確かめる根拠は、repo の中で読める次の記述である。
  そのため、仕様の固定定義や issue の完了条件の要点は、出典の番号（仕様の項目の ID・`TASK-NNN`・`#NNNN`）つきで次へ写す
  - 試験ファイルの冒頭の、確かめること・限界・範囲外の記述（例: `tools/browser/shell-narrow-ch1.test.mjs` の冒頭）
  - `docs/testing.md` の該当する節の記録（目的・数え方・限界・範囲外）
- 写しは ai-review が根拠を確かめるための要件で、範囲を狭めない。ai-review は、写していない条件を範囲外と判断せず、
  範囲の記述が無い試験は、この節で下げない。写すのは公開してよい要点だけで、社内の事情・未公開の計画・private の URL は写さない
- その範囲を越える「仮に壊れたら見逃す」（上のどれにも無い場面や形での検出漏れ。検証の対象外の条件を足す提案）は P2 にする。
  ただし、P2 に下げるのは、範囲の記述がその場面を範囲外・限界として挙げている場合と、写した出典の条件のどれにも当たらない
  ことを範囲の記述から示せる場合に限る。写し漏れ（写した出典に、写していない条件が残りうること）は範囲外の根拠にならず、
  その場面は従来の重要度のまま扱う
- この節で下げる根拠にする範囲・範囲外・限界・未確定の記述は、PR の base にあるもの（`git show <base>:<path>` で読める版）
  に限る。PR が足す・広げる記述は、その PR の中では下げる根拠にしない（マージの後の PR から根拠になる）。範囲外・限界の
  記述と、写した固定定義・完了条件・既存の契約が食い違う場合は、後者が優先し、従来の重要度のまま扱う
- 新しい試験の範囲・範囲外・限界の記述を下げる根拠にしたい場合は、その記述（出典の番号と照合した旨つき）を先の PR で
  base に入れ、試験を足す・変える PR はそれを根拠にする。先の PR を経ない記述しか無い試験の指摘は、従来の重要度のまま扱う
- 範囲外・限界・未確定の記述を下げる根拠にするのは、その記述が出典の番号を挙げ、出典の固定定義・完了条件と照合して
  範囲外・限界・未確定とした旨を書いている場合に限る。照合した旨の無い記述は、下げる根拠にしない
- 期待の結果が仕様で未確定の論点（検討中の項目の意味論）についての指摘は、1 件にまとめて P2 の「仕様への問い」にする。
  未確定であることが、範囲の記述か既存の契約に出典の番号つきで書かれている論点に限る。期待の結果が写されていないこと
  （写し漏れ）は、未確定の根拠にならない。Should の項目でも、上の範囲の記述が期待の結果を明示して採っている箇所は P1 にする。
  既存の契約が期待の結果を定めている場合は、仕様が検討中でも P1 が優先する
- プロダクトの動作の不具合（実際に起きる誤動作・データの損失・セキュリティ）は、この節の対象外で、従来どおり P0・P1 にする
- ai-review には指摘への返信が届かず、次の巡では同じ指摘が新しいスレッドで出る。P2 に下げる根拠は、返信ではなく
  上の範囲の記述（試験ファイルの冒頭・`docs/testing.md`）に書き、PR の base から読めるようにする。先の PR で記述を
  入れ、後の PR で試験だけを足す場合、記述は後の PR の差分に出ないが、base の版を `git show <base>:<path>` で読めれば
  足りる。根拠を示せない指摘は下げない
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
  削除・`continue-on-error` の追加）: **P0**。例外は、`test-hooks-macos` の `pull_request` のときの skipped の許容だけ
  （push で skipped を許容する形は P0）（オーナー判断: 2026-12-08。PR の CI は ubuntu だけにし、ubuntu 以外は main への push でだけ実行する）
- ジョブを追加したのに `ci-complete` の `needs` へ追加していない（未検査のままマージ可能になる）: **P0**
- PR の差分による試験の省略（`scripts/ci-changes.sh` の出力 `run`）の弱体化: 判定できない場合（差分の取得の失敗・
  grep の異常・symlink や submodule の変更・`pull_request` 以外のイベント・変更なし）を `run=false` に倒す、
  `SKIP_PATHS` を試験が読まないことの確認（`git grep` の結果と日付をスクリプトのコメントに書く）なしに広げる、
  `ALWAYS_PATHS` を狭める、`ci.yml` の `if: steps.paths.outputs.run != 'false'` を `== 'true'` 等の出力の欠落で省く側の
  条件に変える、省く step を試験の本体（`make test`・`make test-browser`）とその出力を読む step 以外へ広げる、
  HEAD が PR の merge commit であることの確認（`CI_SHA`・`CI_PR_HEAD_SHA`）を外す・緩める、
  `scripts/test-ci-changes.sh` の検出ケースの削除・期待値の弱体化: **P0**
- `--no-verify`・`LEFTHOOK=0` を使う手順・スクリプト・hook の追加: **P0**
- `ai-review.yml` の `skip-branch-prefixes` の拡大、接頭辞以外の条件によるレビューの skip の新設: **P0**
- `scripts/hooks/test-hooks.sh` の検出ケースの削除・期待値の弱体化: **P1**
- ツールが無い場合に未検査のまま成功させる変更（`require_cmd` の削除等）: **P1**

### GitHub Actions

- PR タイトル・ブランチ名・Issue 本文など利用者が決められる値を、`run:` へ `${{ }}` で直接展開する: **P0**
- `pull_request_target` の導入、fork PR のコードが self-hosted runner で動く経路の追加〔`gha-light-public` は PR の作成を `collaborators_only` にした repo に限る条件のもとで許可済みの別枠で、fork PR のコードを動かす経路を足すものではない〕: **P0**
- self-hosted runner の新規利用（`ai-review.yml` が呼ぶ reusable workflow の review ジョブ〔provider: codex・antigravity・local LLM〕は組織承認済みの既存の例外。別枠で、AI レビューの `preflight`・`post_feedback`・`ai-review-gate` を wrapper の `post-feedback-runner`・`gate-runner` に限って `gha-light-public` にすること〔2026-12-09〕と、軽量の job の `runs-on`（本 repo なら `gha-light-public`、fork ではホステッドに落ちる式の形のみ）〔2026-12-10〕も許可済み〔オーナー判断。GitHub ホステッドの同時実行の枠を空けるため。条件は `.claude/rules/github-actions.md` の「runner 方針」〕）: **P1**
- `permissions` の過剰な付与、ワークフローのトップレベル `permissions` の削除、`actions/checkout` の
  `persist-credentials: false` の削除: **P1**
- サードパーティ action のコミット SHA 固定の解除、ツール導入の版固定・SHA256 検証の削除: **P1**。Rust の toolchain
  （rustc・cargo・clippy・rustfmt）はこの版固定の対象外（下記の「Rust の版（stable に追従）」節）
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

### 教材データ・利用者入力・依存（言語によらない）

- 教材データ・利用者入力を、エスケープせずに HTML・シェル・クエリへ埋め込む: **P0**
- 教材データ中のパスで、意図した範囲の外を読み書きできる（パストラバーサル）: **P0**
- 教材データ・利用者入力から組み立てた URL を、宛先の制限なく取得する: **P1**
- 依存の版を固定していない・lockfile をコミットしていない: **P1**。Rust の toolchain は依存に含めない（下記の
  「Rust の版（stable に追従）」節）。依存クレートの版（`Cargo.toml` の `=` 指定・`Cargo.lock`）は従来どおり対象

## 観点 2: アーキテクチャ・設計整合

一次情報源は `CLAUDE.md`・`.claude/rules/makefile.md`・`git-hooks.md`・`github-actions.md`・`coding-shell.md`・
`rust-build-profile.md`。

### エンジンと教材の分離

- エンジンは特定の教材の知識を持たない。特定の教材の章・Step・文言・判定条件を、エンジン側にハードコードする: **P1**
- 仕様（`docs/spec/`。private の submodule）と食い違う実装を、理由の説明なしに入れる: **P1**。ai-review は仕様を
  読めないため、仕様そのものとは照合できない。`docs/` の契約の文書（`docs/architecture.md`・`docs/engine-api.md`・
  `docs/cli.md`・`docs/diagnostics.md` 等）や、試験ファイルの冒頭・`docs/testing.md` に写した仕様の要点と食い違う場合は、
  ai-review もこの項目で指摘する。照合は base と head の両方の版で行う。PR が契約の文書・写しから消した・変えた要件は、
  契約の変更として扱い、その根拠（仕様の項目の ID・`TASK-NNN`・`#NNNN` などの出典）が差分から読めない場合は、この項目で指摘する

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
  repo の外にあり ai-review から見えないため、ai-review が差分（ワークフローのコメント・`README.md` の「CI」節）で
  確かめるのは、必須チェックの登録の方針と変更の説明との文書上の整合までとする。ruleset の実設定（旧名が残って
  いないか等）は、運用者が `.claude/rules/github-actions.md` の「必須チェック」に従って確かめる。必須チェックの
  登録の方針は `README.md` の「CI」節
- キャッシュ方針への違反（PR からの保存・再帰 glob のキー・効果の実測なし）: **P1**。効果の実測は、キャッシュの step の
  直前（再利用ワークフローの `cache: true` などで step が呼び出し先にある場合は、呼び出すジョブの `uses:` の直前）の
  コメントに、復元秒数・依存のダウンロード件数・再ビルド数のキャッシュの前後の比較と、キャッシュなしとキャッシュが
  当たったとき（復元の時間を含む）のジョブの所要時間を同じ条件で比べた値があり、復元の時間を含めても効果が
  あると示されているかで判定する（PR 本文は ai-review から読めない）
- `timeout-minutes` の無いジョブ、PR との二重実行になる発火条件（全ブランチへの `push`）: **P1**

### シェルスクリプト

- macOS 標準の bash 3.2 で動かない書き方（`mapfile`・連想配列・`${var,,}`・空配列の `"${arr[@]}"` 等）: **P1**
- `#!/usr/bin/env bash` と `set -euo pipefail` の欠落、`scripts/lib.sh` の `reject_args`・`require_cmd` を使わない
  新規スクリプト: **P1**
- 理由の書かれていない `# shellcheck disable`、ファイル単位・リポジトリ単位の抑止の追加: **P1**
- `skills-lock.json` に `source` が `Fandhe-AI/` のリポジトリとして載っている `.agents/skills/**` の取得物には、上のうち
  `reject_args`・`require_cmd` を使わないことと、ファイル単位の抑止を **P2** とする（オーナー判断: 2026-12-22。上流の版を
  そのまま使い、本リポジトリの PR では中身を直せないため。根拠は `docs/decisions/2026-12-22-vendored-skills-style.md`）。必要なツールが
  無いのに確かめずに成功させること、`set -euo pipefail` の欠落、bash 3.2 で動かない書き方は、取得物でも従来の重さのまま

### 編集しないパス

- `.agents/skills/**`・`.claude/skills/**` の手編集（`skills-lock.json` の更新を伴わない変更）: **P1**
- `docs/spec/` の参照先を、理由の説明なしに変える・`update = none` を外す: **P1**

### Claude Code の設定

- Agent の `model:` に、`CLAUDE.md` の model 配分表に無い alias を書く: **P1**
- 調査・レビュー・検証用の Agent（`explorer`・`reference-researcher`・`reviewer`・`security-auditor`・`test-runner`）へ
  `Edit`・`Write` を与える: **P1**
- 特定のパスにしか関係しないルールを、`paths:` を付けずに常時読み込みにする: **P2**

### Rust のビルド設定

- `.claude/rules/rust-build-profile.md` に反する変更（ルートの `Cargo.toml` に dev プロファイルが無い・ビルド設定を
  変えたのに CI キャッシュのキーへの影響を確認していない）: **P1**

## 観点 3: 再利用・アセット化

本リポジトリの開発基盤は `Fandhe-AI/template-dev` から作成しており、エンジンは教材から独立した汎用 OSS として
配布する。どちらも「他へ持ち出せること」を前提に確認する。

- スクリプトに、リポジトリ名・絶対パス・個人の環境に依存する値をハードコードする（`scripts/lib.sh` の `ROOT_DIR` を
  使わず cwd に依存する実装を含む）: **P1**
- 教材データの形式（スキーマ）を変える変更で、仕様・文書・サンプルの更新が伴っていない: **P1**
- エンジンの汎用部分と、教材ごとに差し替える拡張点が分かれていない: **P2**
- 版・SHA256 などの値を複数箇所に重ねて定義する（`ci.yml` の `env` のような単一の宣言点を崩す）: **P2**
- テンプレートへ還元できる汎用的な改善に、本リポジトリ固有の事情を混ぜている: **P2**
- 構成・コマンド・CI・ルール・Agent を変えたのに、`README.md`・`CLAUDE.md`・`scripts/help.sh` が追随していない: **P2**
- ファイル冒頭のコメントに、役割・呼び出し元・終了コードが無い（`.claude/rules/code-comment-style.md`）: **P2**

## リポジトリ固有の観点

- **Conventional Commits（日本語）**: コミット件名・PR タイトルは `<type>[(<scope>)][!]: <日本語の要約>`
  （`.claude/rules/conventional-commits.md`）。形式は CI が検証するため、指摘するのは type の選び方と
  1 コミット 1 目的の逸脱に限る: **P2**
- **日本語スタイル**: 文書・コメントは日本語、スクリプトのエラー・usage の出力は英語
  （`.claude/rules/japanese-style.md`）。相対的な日付（「昨日」等）を文書に残さない: **P2**。`skills-lock.json` に `source` が
  `Fandhe-AI/` のリポジトリとして載っている `.agents/skills/**` の取得物には当てない（オーナー判断: 2026-12-22。
  上流の版をそのまま使うため）
- **計測値の日付**: 時間予算・棚卸し結果などの計測値を、計測日なしで書く・変える: **P2**
- **スコープ外の混入**: PR の目的と無関係な修正を混ぜる（`.claude/rules/out-of-scope-tracking.md`）: **P2**

## 運用上の注記

- `.editorconfig` への準拠・shellcheck の警告・コミット件名と PR タイトルの形式・フックスクリプトの回帰テストは、
  既存の CI（`ci.yml`）が機械判定する。本レビューで重ねて指摘しなくてよい
- 本書の基準を弱める変更（P0・P1 の項目の削除・降格）は、それ自体を P1 として指摘し、一次情報源
  （`.claude/rules/` 等）の変更と整合しているかを確認する
- `update-external.yml` が作る日次の同期 PR（ブランチ名が `chore/skills-update-`・`chore/submodule-update-` で始まる）は、
  上流の取り込みそのものでありこの PR では直せないため、ai-review の対象から外している
- エンジンに実装言語を追加する PR では、コーディング規約（`.claude/rules/coding-<lang>.md`）の追加と同時に、
  本書の「エンジンの実装」の項目を、その言語・構成に合わせて具体化する（Rust は `coding-rust.md` と本書で実施済み）

## オーナー判断（日付・PR）

本リポジトリの開発の方針を決める役割（オーナー。開発者で、利用者または上司）が決めた事項。base に入ったものだけを
根拠にする。本書の中で判断の理由を書くときは「（オーナー判断: YYYY-MM-DD。理由 1 文）」の形にし、ここにも 1 行足す。

- 2026-11-22（#2216）: 試験の判定の範囲を越える検出漏れと、仕様で未確定の論点の指摘を P2 にする。検出漏れを P2 に
  するのは、base にある範囲の記述（出典の番号と、出典と照合した旨つき）から、その場面が範囲外・限界と示せる場合に
  限る。未確定の論点を P2 にするのは、未確定であることが base にある範囲の記述か既存の契約に出典の番号つきで
  書かれている場合に限る。既存の契約や写した固定定義・完了条件が期待の結果を定めていれば、P1 が優先する（「試験の
  判定の範囲と、検討中の仕様」）
- 2026-11-24（#2226）: 判定の根拠を ai-review が読める場所に限り、レビューの判定の基準と重さについて本書と一次情報源が
  食い違う場合は本書を正とする（冒頭「文書の位置づけ」「ai-review が読めるもの・読めないもの」）
- 2026-11-24（#2230）: 本書で判断の理由を書くときは「（オーナー判断: YYYY-MM-DD。理由 1 文）」の形にし、この一覧に
  日付と PR を残す（本節）
- 2026-11-24（#2232）: 誤りの重さは P1 を既定とし、P2 は次の例外に限る。重さは次の順で当てる。まず、本書の本文で
  P0・P1・P2 と明記した項目（観点 1〜3・「優先度の定義」の好みの問題の P2 など）と「試験の判定の範囲と、検討中の
  仕様」の節を当てる。それで重さの定まらない不具合にだけ、P1 の既定と下の例外を当てる。P0 は今のまま変えず、P0 に
  当たるものは例外の型に当たっても P0 にする。データを黙って失う誤りは、起きる条件が稀でも、下の例外の型に当たっても
  P1 以上（P0 に当たれば P0）にする。観点 1〜3 で P0・P1 と書いた項目は削除も降格もしない。本文の表・各項目への写しは
  後の PR で行い、写すまでの間もこの判断で重さを決める。根拠は `docs/decisions/2026-11-24-review-weight-p1-default.md`
  - 例外: 試験の追加の要求（分岐・境界値ごとの試験が無い）は P2。既存の試験の削除・期待値の弱体化と、`scripts/hooks/`
    を変えたときの `scripts/hooks/test-hooks.sh` の回帰ケースの欠落は、従来の重さ。PR が足す・変える試験の判定の範囲は
    「試験の判定の範囲と、検討中の仕様」の節のとおりで、この例外で変えない
- 2026-12-08（#2509）: PR の CI は ubuntu だけにし、macOS・Windows は main への push でだけ実行する（public repo で macOS の
  待ちによりマージできない PR が多数出たため）。`test-hooks-macos` は PR では起動せず、`ci-complete` は `pull_request` のときだけ
  その skipped を許容する。PR で macOS 固有の検証が 0 になることは受容する。`ci.yml` の main への push の実行は取り消さない
- 2026-12-09（#2542）: AI レビューの `preflight`・`post_feedback`・`ai-review-gate` は、wrapper の `post-feedback-runner`・`gate-runner` に限って `gha-light-public`（資格情報を持たない public 専用の軽量なセルフホストランナー）にしてよい。ai-review の review ジョブの provider 専用 runner の例外とは別枠で、その範囲を広げない（GitHub ホステッドの同時実行の枠を空けるため）。条件は `.claude/rules/github-actions.md` の「runner 方針」
- 2026-12-10（#2586）: 軽量の job（条件は Fandhe-AI/actions の `docs/runner-policy.md` §3）は `runs-on` を「本 repo なら `gha-light-public`、それ以外は `ubuntu-latest`」の式の形で書いてよい（fork の CI が待ち続けないため）。上の AI レビューの gate などの別枠を、軽量の job の `runs-on` にも広げたもので、review ジョブの provider 専用 runner の例外とは別枠のまま。この式の形だけで、`gha-light-public` の直書き・`self-hosted`・配列は不可。本 repo の `ci.yml` に限って `scripts/check-fork-ci.sh` の A6 が許す（外部向けの雛形の `ci.yml` は許さない）。条件は `.claude/rules/github-actions.md` の「runner 方針」
- 2026-12-22（#2694）: 取得物のスキル（`skills-lock.json` に `source` が `Fandhe-AI/` のリポジトリとして載っている
  `.agents/skills/**`）では、`scripts/lib.sh` の `reject_args`・`require_cmd` を使わないことと、ファイル単位の
  `# shellcheck disable` を P2 とし、日本語スタイルは当てない。観点 1 と、データを失う誤り・終わらない処理・失敗を成功として扱う誤りなどは従来の
  重さのまま。根拠は `docs/decisions/2026-12-22-vendored-skills-style.md`

## Fandhe-AI/actions の参照方式（`@latest`）

`Fandhe-AI/actions`（組織内の上流リポジトリ）の reusable workflow は、可変タグ `@latest` で参照する
（`.claude/rules/github-actions.md` のジョブ追加チェックリスト）。本書の「コミット SHA 固定」の観点は
**サードパーティの action にだけ**適用し、`Fandhe-AI/actions` への `@latest` 参照を指摘しない。

## Rust の版（stable に追従）

Rust の toolchain（rustc・cargo・clippy・rustfmt）は固定の対象外とする（2026-11-28・オーナー判断。Fandhe-AI/actions の `docs/runner-policy.md`「6. Rust の版」）。
`rust-toolchain.toml` は `channel = "stable"` にし、具体的な版に固定せず最新の stable に追従する。新しい stable で
CI が失敗したら、そのときにこのリポジトリ側を直す。

- 本書の「ツール導入の版固定・SHA256 検証」「依存の版を固定していない」の観点は Rust の toolchain に適用しない。
  `rust-toolchain.toml` の `channel = "stable"`、ワークフローやコンテナが `stable` を名前で導入すること
  （`rustup toolchain install stable`）、版なしのタグ（`rust:1-<Debian の世代>`）に digest を添えたイメージ、
  導入された toolchain が stable であることの照合（具体的な版との照合ではない）を指摘しない
- `docs/toolchain.md` の第 1 節（値は PoC-11 で確かめたものに限る）・第 2 節の固定の表、`README.md` の「前提」の表も、
  Rust の版についてはこの方針が優先する。表の `rust` の値が `stable` であることを、契約の変更・仕様との食い違いとして
  指摘しない
- 依存クレートの固定（`Cargo.toml` の `=` 指定・`Cargo.lock`）、サードパーティ action のコミット SHA 固定、その他の
  CLI ツール（wasm-bindgen CLI・editorconfig-checker・shellcheck 等）の版・SHA256 固定、コンテナイメージの digest
  固定は従来どおり対象とする
