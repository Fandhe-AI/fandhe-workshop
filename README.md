# fandhe-workshop

体験型教材を作成・実行する汎用 OSS エンジンの実装リポジトリです。
教材作成者が章・Step・入力条件・状態変化・完了条件・ヒントをデータとして書くと、
ブラウザの中で、ターミナル風の操作に応じて成果物（ファイル・差分・Issue・PR／CI の状態など）が変わる教材として動くことを目指します。
エンジンは特定の教材の知識を持たず、教材は別のリポジトリで作成します。

開発基盤は [Fandhe-AI/template-dev](https://github.com/Fandhe-AI/template-dev) から作成しています。
言語固有の設定・実装は、実装着手の指示後にタスクに沿って追加します。

## 概要

教材作成者が書いたデータ（教材パック）を、ビルド時に IR へコンパイルし、実行時はエンジン（中核）が IR だけを読んで動かす 3 層の構成です。

| 層 | 内容 |
|---|---|
| 教材パック | 章・Step・入力条件・状態変化・完了条件・ヒントを、Markdown と構造定義で書いたもの |
| IR | 教材パックをビルド時に検証・コンパイルして作る JSON。実行時に読まれるのはこれだけ |
| エンジン（中核） | IR を読み、ターミナル風の操作に応じて成果物の状態を進める。特定の教材の知識を持たない |

用語は [用語集](./docs/glossary.md) にまとめています。
2026-10-15 時点では、Cargo ワークスペースの 4 crate のうち pack crate に、教材パックの読み込み層と `fandhe-pack compile <pack-dir>`・`compare <pack-dir-a> <pack-dir-b>`・`metrics <pack-dir>` を実装済みです（TASK-39）。エンジン（core）の実行側と web はまだ骨格です。このリポジトリには開発基盤・構成設計（[docs/architecture.md](./docs/architecture.md)）・ワークスペースがあります。

## 仮称の一覧

次の名前はすべて仮称です。確定した名前に変えるときは、この表と [docs/architecture.md](./docs/architecture.md) を同じ変更で直します。

| 対象 | 仮称 | 状態（2026-10-12 時点） |
|---|---|---|
| エンジンのリポジトリ | `fandhe-workshop` | 本リポジトリ。public で作成済み。製品名は未確定 |
| 教材のリポジトリ | `fandhe-tutorials` | 未確認（GitHub から参照できなかった。作成済みかどうかは不明） |
| 外部向けの雛形 | `template-workshop` | 初回は本リポジトリ内のディレクトリに置く方針。現時点ではライセンス表記（TASK-130）と、第 2 教材の例 `examples/review-request/` の要件の記録（TASK-742）と、第 3 教材の例 `examples/task-breakdown/` のビュー確認の記録・確認用パックと本体の教材パック（8 Step。TASK-763）を置いた。構成は [docs/template-layout.md](./docs/template-layout.md)（版 2）で定め、`ENGINE_REV`・`rust-toolchain.toml`・道具の版の一覧 `docs/toolchain.md`・ワークフローの骨格・空の `testdata/` を置いた。`packs/` には最小の教材パックの例の写し `minimal-pack/` を置いた（TASK-770）（[docs/architecture.md](./docs/architecture.md) の第 8 節）。独立リポジトリにする時期は未定 |
| crate（4 つ） | `fandhe-workshop-contract`・`fandhe-workshop-core`・`fandhe-workshop-pack`・`fandhe-workshop-web` | `crates/` 配下。pack に読み込み層と `compile`・`compare`・`metrics`・`vocab` を実装済みで、他は骨格中心（2026-10-15 時点）。役割は [docs/architecture.md](./docs/architecture.md) の第 3 節 |
| 作成者向け CLI | `fandhe-pack` | pack crate に置く。`compile <pack-dir> [--chapters <id>,...]`（IR の JSON を標準出力へ書く。`--chapters` で章の範囲を絞る）・`compare <pack-dir-a> <pack-dir-b>`（IR のバイト一致を判定する）・`preview <pack-dir>`（関門を通す。診断があれば配らず 1 で終わる。配信は後続）・`metrics <pack-dir>`（ファイルごとの行数・実効行数・バイト数・入れ子の深さを CSV で出す）・`vocab <pack-dir>`（拡張点を使った Step の数え上げ）を実装済み。外部仕様は `docs/cli.md` |

## 仕様（`docs/spec`）

仕様・フェーズ文書は private リポジトリ `Fandhe-AI/fandhe-workshop-spec` を `docs/spec` に
submodule として置いています（閲覧には権限が必要です）。

認証の無い環境での clone が失敗しないよう `.gitmodules` で `update = none` を指定しているため、
`git clone --recurse-submodules` や `git submodule update --init` では取得されません。
spec リポジトリへの読み取り権限がある環境で、次のように明示的に取得します。

```bash
git -c submodule.docs/spec.update=checkout submodule update --init docs/spec
```

参照の更新は `update-external.yml` が日次で PR を作成します（後述の「CI」）。

## ライセンス

MIT OR Apache-2.0 のデュアルライセンスです（[LICENSE-MIT](./LICENSE-MIT) / [LICENSE-APACHE](./LICENSE-APACHE)）。
見出しの書体 Zen Kaku Gothic New だけは SIL Open Font License 1.1 です（本文は [OFL.txt](./crates/web/static/fonts/OFL.txt)）。

全 crate の `license` が `MIT OR Apache-2.0` であることと、直下に 2 つの本文があることは `make check-license` が機械で確かめます。雛形（`template-workshop/`）も同じライセンスで、本文の写しと README の表記がそろい、雛形から作った repo に引き継がれることも同じ検査で確かめます。

## 構成

| パス | 役割 |
|---|---|
| `.agents/skills/`・`.claude/skills/` | エージェント用スキル（`skills-lock.json` で管理する外部取得物。`.claude/skills/` は `.agents/skills/` への symlink） |
| `.claude/rules/` | Claude Code のルール（`git-hooks.md`: `lefthook.yml`・`scripts/hooks/` 編集時のみ読み込まれる、フックの時間予算と CI との役割分担、`makefile.md`: `Makefile`・`scripts/*.sh` 編集時のみ読み込まれる、薄い入口の方針とターゲット追加手順、`github-actions.md`: `.github/workflows/` 編集時のみ読み込まれる、runner 方針・Rust の toolchain（stable に追従）・必須チェック・発火条件・ジョブ追加チェックリスト・キャッシュ方針、`rust-build-profile.md`: `Cargo.toml`・`.cargo/`・`rust-toolchain.toml` 編集時のみ読み込まれる、Rust 導入時の dev プロファイル・`target/` の掃除・CI キャッシュへの影響・toolchain の版（stable に追従）。このほか、委譲・セキュリティ・日本語スタイル・Conventional Commits・スコープ外の追跡・PR の切り方・context 予算・シェルと Rust（`coding-rust.md`: `**/*.rs`・`**/Cargo.toml` 編集時のみ読み込まれる）のコーディング規約・コメント規約・worktree 運用（`worktree.md`）の共通ルールがあり、一覧と読み込み条件は `CLAUDE.md` の「Rules」に記載） |
| `CLAUDE.md` | Claude Code 向けの要約（構成・委譲方針・model 配分・Sub-agents／Rules／Skills の一覧） |
| `docs/claude-md-details.md` | `CLAUDE.md` から原文のまま移した詳細（スキルの一覧・hooks。常時は読み込まれない） |
| `AGENTS.md` | AI エージェントと PR 自動レビュー（ai-review）が共通で使うレビュー観点集（セキュリティ・設計整合・再利用の 3 観点と優先度 P0 / P1 / P2）。PR の base コミットの内容が基準になるため、変更はマージ後の次の PR から有効 |
| `.claude/agents/` | Claude Code の Sub-agents 定義（`research` / `implement` / `testing` / `quality` / `docs` のカテゴリ別と、デザイン系の相談役 `specialists`。一覧は `CLAUDE.md` の「Sub-agents」「Specialist Agents」） |
| `.claude/settings.json` | Claude Code のプロジェクト共有設定（SessionStart hook のリマインダー。個人設定は git 管理外の `.claude/settings.local.json`） |
| `.claude/workflows/` | `implement-issue-tree` の workflow 定義（スキル側の実体への相対 symlink） |
| `Cargo.toml`・`Cargo.lock` | Cargo ワークスペース（仮想 manifest。lint の設定・dev プロファイル・release プロファイルを持つ）と、固定した依存の版 |
| `crates/` | 4 crate（`contract`・`core`・`pack`・`web`）の骨格。`default-members` は `web` を含まない |
| `testdata/` | 試験データの置き場。spec repo の試験データを出所付きで写したもの（出所・規則は `testdata/README.md`）。整形ツールの対象外 |
| `rust-toolchain.toml`・`package.json`・`package-lock.json`・`.npmrc` | ツールチェーンの指定（Rust は stable に追従。Node・Playwright は版の固定。値の正は `docs/toolchain.md`） |
| `Makefile` | `scripts/` を呼ぶだけの薄い入口（`make help` で一覧） |
| `scripts/` | 処理の実体（`help` / `doctor` / `setup` / `check` / `lint` / `test` / `check-crate-deps` / `test-check-crate-deps` / `check-testdata-refs` / `test-check-testdata-refs` / `check-mutation-defs` / `check-grep-pipe` / `test-check-grep-pipe` / `check-ignored-tests` / `test-check-ignored-tests` / `check-right-pane-suite` / `test-check-right-pane-suite` / `test-right-pane` / `test-check-mutation-defs` / `test-check-dom-reads` / `test-check-delivery` / `check-toolchain` / `test-check-toolchain` / `check-workflow-secrets` / `test-check-workflow-secrets` / `check-fork-ci` / `test-check-fork-ci` / `check-template-layout` / `test-check-template-layout` / `check-template-engine` / `test-check-template-engine` / `build-template` / `test-build-template` / `test-template-subpath` / `test-template-update` / `check-template-docs` / `test-check-template-docs` / `test-template-build-test` / `test-template-add-pack` / `build-pack-release` / `test-build-pack-release` / `build-pack-preview` / `test-build-pack-preview` / `ci-rust-toolchain` / `check-mutations` / `test-check-mutations` / `test-check-generic-words` / `check-second-pack` / `test-check-second-pack` / `test-inventory-deps`）。Make なしでも直接実行できる |
| `tools/` | spec が置き場を指定したスクリプト（`build-web.sh`・`check-deps.sh`・`serve.mjs`・`inventory-deps.mjs`・`upstream-impact.mjs`・`build-l2.mjs`・`update-l2.mjs`・`l2/`・`measure/`）。規約と shellcheck は `scripts/` と同じ |
| `scripts/hooks/` | lefthook から呼ばれる Git hooks の実体 |
| `lefthook.yml` | Git hooks 定義（pre-commit / commit-msg） |
| `.editorconfig`・`.editorconfig-checker.json` | 文字コード・改行・インデントの宣言と、その検査の除外設定（ライセンス本文は除外） |
| `.shellcheckrc` | shellcheck が `source` 先（`scripts/lib.sh`）を追って検査するための設定 |
| `.envrc`・`.env.example` | direnv による `.env` の読み込みと、その雛形 |
| `.mcp.json` | Claude Code のプロジェクト共有 MCP サーバー定義（Playwright MCP。後述の「MCP サーバー」） |
| `CONTRIBUTING.md` | 貢献ガイド（開発の流れ・検査・コミット規約・セキュリティ・ライセンス） |
| `docs/glossary.md` | 用語集（章・Step・IR・語彙など） |
| `docs/architecture.md` | 実装 repo の構成設計（版 1）。crate の境界・依存の向き・公開 API の型の置き場・feature・試験データと雛形の置き場を固定する契約。crate 名は仮称 |
| `docs/testing.md` | 性質テストと変異注入の手順、変異注入の記録の様式。変異の定義は `crates/*/tests/mutations/`、検査は `make check-mutations` |
| `docs/dependency-inventory.md` | 依存の棚卸しの手順と日付つきの結果の記録（BUILD-25・D-58）。実行は `make inventory-deps` |
| `docs/measurement.md` | 測定の結果の様式（版 1）。基点の 4 項目と、基点の違う値を比べない規則。実行は `make measure`（大きさのみは `make measure-wasm-size`） |
| `docs/toolchain.md` | ツールチェーンの固定（版 7。Rust は stable に追従）。固定した版と前提の一か所の正。固定ファイルとの一致は `make check-toolchain` が検査する |
| `docs/vocabulary/vocabulary.md` | 語彙の文書（版 13）。語彙 v1〜v1.12 の語ごとの版・名前つき拡張点 EP-1〜EP-13・版と拡張点の対応表・固有の語の一覧を固定する契約。文書と pack crate の表（`crates/pack/src/vocab.rs`）の一致は `crates/pack/tests/vocabulary_terms.rs`、汎用名の検査は `crates/pack/tests/vocabulary_extension_points.rs` |
| `docs/l2-update-procedure.md` | L2 の配布物の更新手順（版 2）。`site/` の差し替え 1 操作・引き継ぐもの・検査・限界 |
| `docs/template-update-procedure.md` | 雛形の更新を教材 repo に差分で取り込む手順書（版 2）。取り込む範囲・衝突の直し方・教材テスト（語彙の版の一致の検査が働く条件を含む）・保存済みの履歴の理由の見方を固定する（TASK-785） |
| `docs/upstream-bump-procedure.md` | 参照元の版を上げる手順書（版 1）。洗い出し・教材テスト・公開前の人の確認と記録・AI の生成物を無検証で公開しないことを固定する（TASK-182 2/2） |
| `docs/history-build-procedure.md` | 履歴の保存とビルドの手順書（版 1）。挙動を変えたらエンジンの版を上げる運用・版ごとに残す組・別の版のビルドと確かめ方・記録の様式（TASK-183 1/2） |
| `docs/extension-point-procedure.md` | 拡張点の追加の手続きの文書（版 1）。汎用であることの説明・語彙の文書の固定・診断コードの追加・公開の一覧への追記・既存の教材パックが同じ IR になることの確認を固定する。実行時の登録の仕組みは作らない（D-53）。形の検査は `crates/pack/tests/extension_point_procedure_doc.rs` |
| `docs/engine-api.md` | 公開 API の契約の文書（版 1）。core の型の一覧・世代の変わり方の表（EVT-6）・宛先の形（EVT-8）・机上の照合の記録。冒頭の契約の版と世代の表は `crates/core/tests/engine_api_doc.rs` が型と照合する |
| `docs/cli-guide.md` | 作成者向けのコマンドの使い方と出力の読み方（版 2）。出力の転記は `crates/pack/tests/examples_pack.rs` が実行結果と照合する（TASK-412） |
| `docs/examples/` | 最小の教材パックの例 2 つ（コマンドで進む例・選択肢と画面操作だけで進む例）と `MANIFEST.sha256`。`validate` 0 件・`test` 全件合格を `examples_pack.rs` が CI で検査する（TASK-412。AUTHOR-12） |
| `docs/diagnostics.md` | 診断コードの一覧（版 27。作成者向けの早見表は 8 節。一覧の正）。04 の PACK-2〜PACK-55 に現れるコードと実装で足した `E-REF-ELEMENT`・`E-VOCAB-MISMATCH`・`E-SECRET-SHAPE`・`E-FICTIONAL-MARK`・`E-VIEW-KIND-UNKNOWN`・`E-VIEW-ROOT-TARGET` の 38 件の名前・出る条件・出所・区分を固定する契約。`E-LIMIT-*` は参照のみ。実装との一致は `crates/pack/tests/diagnostics_doc.rs` が CI で検査する（TASK-400） |
| `docs/cli.md` | CLI の外部仕様（版 16）。`fandhe-pack` のバイナリ名・コマンド 7 つ（`preview` は関門と診断時の終了まで。配信は後続）と引数の形・使い方・終了コード 0/1/2・診断 1 行・項目の書式・最終行（`OK:`・`NG:`）・診断の出し先・`compile` の出力（`-o`・末尾・バイト単位の決定性）・`metrics` の出力・`vocab` の出力（表・集計行。TASK-399・TASK-407・TASK-402・TASK-408・TASK-409）。文書との一致は `crates/pack/tests/cli_contract_doc.rs`、実行ファイルの挙動は `crates/pack/tests/cli_contract.rs` が検査する |
| `docs/history-format.md` | 履歴の形式の文書（版 1）。包みの 7 欄・4 軸の版・追記だけで増える列（EXT-5・D-53）。冒頭の版と欄の並びは `crates/contract/tests/history_format_doc.rs` が型と照合する |
| `docs/catalog-format.md` | 教材カタログ（教材一覧に載せる項目の宣言）の形の文書（版 2。TASK-586）。正は `crates/contract/src/catalog.rs`（`CATALOG_FORMAT` 2）。欄の表とサンプルの一致は `crates/contract/tests/catalog_contract.rs` が照合する |
| `docs/template-layout.md` | 外部向けの雛形（`template-workshop/`）の構成の定義（版 2。直下に置くもの・`ENGINE_REV`・CI のジョブの分離・成果物の形。TASK-769）。適合は `make check-template-layout` が確かめる |
| `docs/pack-authoring.md` | 教材の作成者向けの文書。版と保存済みの履歴（本文だけの修正は `content_hash` を変えず、主版の上げ忘れは履歴の版の判定に現れない）。主版を上げる条件と `pack.vocab` の書き方の規約（検査は採らず作成者の規約。D-52）。根拠の試験は `crates/core/tests/version_record.rs`・`crates/contract/tests/fixed_histories.rs` |
| `docs/manual-checks/` | 人の確認表と記録の様式（条件 7）。日本語入力の試験文 30 文・他のアプリからの貼り付け・Tab の出入りとキーボードだけの完走・VoiceOver の確認の項目と、確かめた版・日付・確かめた人・結果の欄。TASK-93（#992）の進め方は `task-93-runbook.md`。利用者自身の確認は人の評価に数えない（D-34）。TASK-19 |
| `docs/known-gaps.md` | 既知の不足（忠実さの限界）。受講者が選んだ値を差し込めないこと（H-3）と属性を書き換える回避に加え、PoC の記録の H-6・H-7・H-8・AUTHOR-13 の今の状態を記録する。確かめていない ID は明記する。根拠の試験は `crates/pack/tests/chosen_value_gap.rs` ほか |
| `docs/decisions/` | 決定記録。日付つきの決定・根拠・当時の代替案を 1 決定 1 ファイルで置く（索引は `docs/decisions/README.md`）。現行の基準の正本は `AGENTS.md` などの本文 |
| `docs/schema-format-b.md` | 構造定義（形式 B）の文書（版 2）。`workshop.yaml`・`chapter.yaml`・`module.yaml`・`tests/playthrough.yaml` の欄・型・必須・既定と、`{{...}}` を引用符で囲む注意書き（AUTHOR-13。試験は `crates/pack/tests/format_b.rs` の `author13_`）。末尾に机上の照合の記録 |
| `docs/vocabulary/README.md` | 語彙の資料の索引（版 1）。EP-1〜EP-13 の書き方の資料と作成者への注意の道案内。語と版の正は `docs/vocabulary/vocabulary.md` |
| `docs/operation-profile.md` | 操作プロファイル（接頭辞・入力欄）と外観で選べるもの・選べないもの、外観 4 値の定義（版 1）。外観ごとの見た目が画面に未反映であることも記録する |
| `docs/views.md` | ビュー 7 種・要素の属性・`pack.left_pane` の効き方・「指す」入力の宛先・表示件数の上限（版 1）。製品の画面への結線の進み具合を記録する |
| `docs/spec/` | 仕様・フェーズ文書（private の submodule。前述の「仕様」） |
| `.gitmodules` | submodule 定義（`docs/spec` を `update = none` で登録） |
| `LICENSE-MIT`・`LICENSE-APACHE` | ライセンス（前述の「ライセンス」） |
| `.github/workflows/` | CI・AI PR レビュー・外部ソース自動追従（後述の「CI」） |

## 前提

### エンジンのビルドの前提

固定した版の正は [docs/toolchain.md](./docs/toolchain.md) の第 2 節の表です。次の表はその写しで、第三者がこの節だけを読んで同じ版を揃えられるようにしています。写しとの一致は `make check-toolchain` が検査します（CI の `check` ジョブでも流れます）。

| キー | 値 | 固定するファイル | 備考 |
|---|---|---|---|
| `rust` | `stable` | `rust-toolchain.toml` の `channel` | 版は固定せず最新の stable に追従します（docs/toolchain.md の第 1 節）。rustfmt・clippy も導入されます。`target/` の掃除手順は「セットアップ」に書いています |
| `rust-target` | `wasm32-unknown-unknown` | `rust-toolchain.toml` の `targets` | ブラウザ向けのビルドと、`make lint` の wasm32 向け clippy に使います |
| `wasm-bindgen` | `0.2.128` | `Cargo.toml`・`Cargo.lock` | CLI は `Cargo.lock` の版と同じにします |
| `node` | `>=24 <25` | `package.json` の `engines.node`・`.npmrc` の `engine-strict` | 24 系を使います |
| `playwright` | `1.63.0` | `package.json`・`package-lock.json` | ブラウザテストに使います |

固定しない前提は次のとおりです。

| 項目 | 内容 |
|---|---|
| Chrome または Chromium | 固定しません。Playwright 1.63.0 が同梱する Chromium を使います。Google Chrome の原本で流すときは `FANDHE_BROWSER_CHANNEL=chrome` を付けます（理由は docs/toolchain.md の第 3 節、扱いは「Chrome の原本と Chromium の扱い」） |
| 試験データの置き場所 | 2 つ以上の crate が使うデータは `testdata/`（出所は `testdata/README.md`）、1 つの crate だけが使う小さな入力はその crate の `tests/` に置きます（[docs/architecture.md](./docs/architecture.md) の第 8 節）。repo の外を参照しないことは `make check-testdata` が検査します |
| Python | 不要です。試験用の配信は Node の `tools/serve.mjs` が担います |
| wasm-opt | 任意です（`SKIP_WASM_OPT=1` で省けます） |

### 必要なツール

| ツール | 用途 | 必須 |
|---|---|---|
| [GNU Make](https://www.gnu.org/software/make/) 3.81+ | `make` 入口 | ✓ |
| [lefthook](https://lefthook.dev/) | Git hooks | ✓ |
| [editorconfig-checker](https://github.com/editorconfig-checker/editorconfig-checker) | `.editorconfig` 準拠チェック | ✓ |
| [ShellCheck](https://www.shellcheck.net/) | シェルスクリプトの lint | ✓ |
| [rustup](https://rustup.rs/) 経由の [Rust](https://www.rust-lang.org/)（cargo・rustfmt・clippy・`wasm32` ターゲット） | `make lint`・`make test`・`make fmt`。`rust-toolchain.toml` を自動で読む | ✓ |
| [jq](https://jqlang.github.io/jq/) | `make check-deps`（crate 間の依存の向きの検査）・`tools/measure/*.sh`（`make measure`）。1.7 以上（macOS 同梱で可） | ✓ |
| [direnv](https://direnv.net/) | `.env` の自動読み込み | 任意 |
| wasm-bindgen CLI（`Cargo.lock` と同じ版） | `make build-web`・`make test-browser`。native のビルド・試験だけなら不要 | 任意（wasm のビルドには必須） |
| [Node.js](https://nodejs.org/) 24 系（`npm`・`npx`） | ブラウザテスト（Playwright）と Playwright MCP の起動（後述の「MCP サーバー」） | 任意 |

macOS（Homebrew）の例:

```bash
brew install lefthook editorconfig-checker shellcheck direnv
```

`make doctor` で導入状況を確認できます（読み取りのみで、何も導入・変更しません）。

## セットアップ

```bash
make doctor   # 必要なツールが揃っているか確認する
rustup toolchain install stable --profile minimal   # 最新の stable にする（引数なしの install は既存の stable を更新しない）
rustup toolchain install   # rust-toolchain.toml の channel・component・ターゲットを導入する
cargo install wasm-bindgen-cli --version 0.2.128 --locked   # wasm のビルドとブラウザテストを使う場合のみ
npm ci        # ブラウザテストを使う場合のみ。package-lock.json の版を導入する
npx playwright install chromium   # ブラウザテストを使う場合のみ。同梱の Chromium を導入する
make setup    # Git hooks を有効化し、.env が無ければ .env.example から作成する
direnv allow  # direnv を使う場合のみ。.envrc の読み込みを許可する
```

`make setup` は何度実行しても安全です（既存の `.env` は上書きしません）。

`target/` は放置すると数十 GB になります。14 日以上使っていないビルド成果物は
`cargo sweep --time 14` で削除してください（導入: `cargo install cargo-sweep`）。
worktree はそれぞれ別の `target/` を持つため、不要になった worktree は `git worktree remove` で
`target/` ごと消し、残している worktree は `cargo sweep -r --time 14 .claude/worktrees` でまとめて掃除します。

## ビルドとテスト

流す順は、native のビルド、native のテスト、wasm32 のビルド、ブラウザテストです。ただし `make test-browser` は前提のバイナリ（`fandhe-pack`）と web を自分でビルドするため、先に `make test` を流す必要はありません。現在できる検査は `make check`・`make test-hooks`・`make lint`・`make test`・`make check-deps`・`make test-check-deps`・`make check-dom-reads`・`make test-check-dom-reads` です。内容は次の「コマンド」の表を参照してください。

Cargo ワークスペースは導入済みです。pack crate は `compile <pack-dir>`・`compare`・`metrics`・`vocab`・`validate` を実装済みで、現在の制約は、`use` によるモジュール展開をしない・`test` が最終行をまだ出さない（枠・終了コード・PASS と FAIL の行・集計の 3 行・R-22／R-21 の行・入った Step の実体の行は実装済み）ことです。それ以外の crate は骨格です。wasm32 のビルドとブラウザテストの手順は、後続のタスクで書きます。

### ビルド

ネイティブのビルドは `cargo build --locked` です（`default-members` の contract・core・pack だけを対象にします）。web を含めるときは `--workspace` を付けます。wasm32 向けのビルドは後述します。

### native のテスト

- `make test`（`cargo test --locked --workspace`）: web を含む全 crate の native 試験を流します。CI は `rust-test-part` ジョブが `FANDHE_TEST_PART` で crate を 2 組（`fandhe-workshop-core` と、それ以外の全 crate）に分けて 2 本の runner で流し、`rust-test` ジョブが組のそろいと取りこぼしの無さを確かめます（2026-11-30）。web の native 試験は PoC-11 当時は 33 件で、2026-10-19 時点（`b27ca0b`）は 795 件です（`cargo test --locked -p fandhe-workshop-web -- --list` の件数）
- `cargo test --locked`: `default-members` だけを流します（web は含みません）
- `make lint`: `cargo fmt --check`・clippy（警告をエラー扱い）・web の wasm32 向け clippy（feature なしと `test-hooks` の 2 通り）・`cargo doc`（警告をエラー扱い。native と web の wasm32 向け）を流します。ソースは変更しません
- `make fmt`: rustfmt で整形します（ソースを変更します）
- `make check-deps`: crate 間の依存の向きを `cargo metadata` で検査します。`make test-check-deps` は、その検査自体の回帰テストです
- `make check-mutations`: 変異注入の検査です。作業ツリーは書き換えず、一時コピーに誤りを 1 つ入れて試験が失敗することを確かめます（手順と記録の様式は [docs/testing.md](./docs/testing.md)）。遅いため `make check`・フック・PR の CI には含めません（週 1 回と手動は `mutations.yml` が crate ごとに流します）。`make test-check-mutations` は、その検査自体の回帰テストです
- `make check-dom-reads`: web crate のソースが DOM の値を読む API（`.value()`・`get_attribute`・`text_content` 等）を呼ばないことを `tools/check-deps.sh` で検査します。例外（`glue.rs` の `field.value()`）は件数を固定し、増減すると失敗します。crate 間の依存の向きを見る `make check-deps` とは別の検査です。`make test-check-dom-reads` は、その検査自体の回帰テストです
- `make check-testdata`: repo の外（兄弟の `03-poc/`・`prototype/` など）への相対参照が 0 件であることを検査します（`make check` にも含まれます）。`make test-check-testdata` は、その検査自体の回帰テストです
- `make check-mutation-defs`: 変異の定義の `find` が 1 回だけ現れ、`expect-fail` の名前が試験に実在することを静的に検査します（`make check` にも含まれます）。`make test-check-mutation-defs` は、その検査自体の回帰テストです
- `make check-ignored-tests`: `tools/clean-room.sh` の無視してよい試験の一覧が `crates/` の `#[ignore]` の現物と一致することを静的に検査します（`make check` にも含まれます）。`make test-check-ignored-tests` は、その検査自体の回帰テストです
- `make test-right-pane`: 右の画面の試験の束（`tools/browser/suites/right-pane.txt`。TERM-1〜TERM-14・TERM-23。TASK-458）だけを 1 つの回帰として流します。遅く、ブラウザが要ります。件数の基準は `tools/browser/suites/right-pane-baseline.txt`（194 件。`docs/testing.md` 5.514）に記録しています。置き換えの前後の比較は 5.515 に記録しています。束の定義と基準の整合は `make check-right-pane-suite`（`make check` にも含まれます）が静的に検査し、`make test-check-right-pane-suite` はその検査自体の回帰テストです

### wasm32 のビルド

```bash
make build-web                  # 配信の設定（既定は release）。出力は dist/web
TEST_HOOKS=1 make build-web     # 試験の設定。出力は dist/web-test
make serve                      # dist/web をサブパスの下で配る
make check-delivery             # 配信物に試験用の口が無いことを確かめる
```

wasm-bindgen CLI の版が `Cargo.lock` と違うと、ビルドは止まります。詳しい環境変数は `tools/build-web.sh` の冒頭のコメントを参照してください。

### ブラウザテスト

共通ヘルパ（`tools/browser/harness.mjs`）は、ブラウザの起動・通信の計数・CSP 違反の計数・ページ内エラーの収集を担います。安全性の試験（TASK-143）向けに、記録用の関数（`__poc7_hit`）の呼び出し・ダイアログ・ポップアップ・タブの異常終了の計数、画面の走査（危険な要素・`on*` 属性・`style` 属性・http(s) 以外の URL・外部 http(s)）、CSP の meta だけを除いた一時の写しでの配信（CSP なし）も担います。計数のキー名は `safetyCounts()` が返す固定のもので、後続の安全性の試験がそのまま使います。変換中の入力は、CDP による IME の模擬のヘルパ（`tools/browser/ime.mjs`。シミュレーターであり実 IME ではありません）で作ります。

```bash
npm ci                              # package-lock.json の版を導入する
npx playwright install chromium     # 同梱の Chromium を導入する
make test-browser                   # fandhe-pack（debug）と web（配信設定と試験の設定）をビルドし、試験を流す
```

前提のバイナリ `fandhe-pack` の debug ビルドは `make test-browser` が先に行い（`scripts/build-pack-bin.sh`）、位置を環境変数 `FANDHE_PACK_BIN` で試験へ渡します。位置は cargo の出力から解決するため、`CARGO_TARGET_DIR` を変えても止まりません。CI は既定でない target で流し、毎回これを確かめます。`node --test` で試験を直接流すときは、`FANDHE_PACK_BIN`（と `FANDHE_WEB_DIR`・`FANDHE_WEB_TEST_DIR`）を自分で設定してください。未設定は `FANDHE_PACK_BIN` を名指すエラーで失敗します。`preview` の URL を開く試験（`preview-command`）は、同梱つきの実行ファイルを `FANDHE_PACK_PREVIEW_BIN` で受け、未設定は同様に失敗します（`make test-browser` が `scripts/build-pack-preview.sh` で作って渡します）。`npm ci`・`npx playwright install chromium`・wasm-bindgen CLI は、従来どおり自分で用意する前提です。手元で位置の解決だけを確かめるには `make test-build-pack-bin` を使います（遅いため CI には入れていません）。

CI（`ci.yml` の `browser-test-shard` ジョブ、チェック名 `browser test (Chromium, shard <k>/4)`・`browser test (Chromium, solo <k>)`）は、同じ `make test-browser` を同梱の Chromium（`FANDHE_BROWSER_CHANNEL` なし）で、11 本の runner に分けて流します（分割の 4 本は `FANDHE_TEST_SHARD=<k>/4`、1 ファイルずつ単独で流す 7 本は `FANDHE_TEST_SOLO=<k>/7`。下の「CI での分割」）。pass／fail 型の試験（`tools/browser/*.test.mjs` の全件。PoC-1・2・6 と語彙の結線に当たる試験を含む）と、最小の画面の試験（`smoke-hello`。web は先に一度だけビルドし、試験自体はビルドし直さない）、サブパス配信の構成要素と相対パスの参照の試験（`delivery-subpath`。DLV-1・DLV-2。TASK-106 1/3）、章への直接リンク 10 件のサブパス配信の試験（`delivery-direct-links`。DLV-1。TASK-106 2/3）、配信する設定に開始点 10 件の IR を置いて直接リンク 10 件を CSP の meta の下で開く試験（`direct-link-csp`。DLV-11。TASK-111 2/2。`docs/testing.md` 5.410）、名前の違うサブパス 2 か所とルート配信の試験（`delivery-bases`。DLV-2。TASK-106 3/3）・`wasm-mime`（`.wasm` の MIME・ストリーミングの compile。DLV-3。TASK-107 1/2）・2 列の骨格の試験（`shell-columns`。SHELL-1。TASK-517 1/2）・幅 960px 未満のタブの切り替えの試験（`shell-tabs`。SHELL-1・A11Y-5。TASK-517 2/2）・4 つの幅で CH-1 の 6 Step を通す試験（`shell-narrow（幅 360px で枠の部品が欠けない）・shell-widths`。SHELL-1。TASK-517 2/2）・幅 360・959・960・1280px と動きの設定 2 通りで CH-1 を模範解答で通し操作の欠けを数える試験（`shell-narrow-ch1`。SHELL-3・A11Y-4。TASK-518 2/2・TASK-368 2/2）・上部の「…」のメニューと履歴の折りたたみ、幅 360px で Step に入っても画面が動かないことの試験（`top-bar-fold`。#2293・#2294。`docs/testing.md` 5.556）・右の区画の 2 群の並び・Tab の順・停止と早送りが処理中だけ見えること・送信だけが主の操作の見た目（塗り）であることの試験（`right-pane-order`。#2295・#2297・#2296。`docs/testing.md` 5.557・5.558）・配信する設定の CH-0〜CH-3 の形の 20 Step を幅 1280px で通し、46 回の axe-core の検査で違反が 0 件の試験（`axe-1280`。A11Y-1。TASK-367 1/2。`docs/testing.md` 5.555）・axe-360（同じ 46 の時点を幅 360px で通し、各時点で「入力」「結果」の両ペインを検査して違反が全影響度で 0 件。隠れたペインを見落とさない自己確認つき。A11Y-2。TASK-367 2/2。`docs/testing.md` 5.559）・両幅の同じ 46 回の結果から左のエリアの項目を取り出し、tablist の誤り・24px 未満の操作対象・重大と深刻が 0 件であることの確かめ（`axe-1280`・`axe-360`。ART-10。TASK-483。`docs/testing.md` 5.560）・CH-0 から CH-3 の 20 Step を 1280px と 360px で最後まで通す通しの試験の骨格（`shell-journey`。SHELL-1・SHELL-7・SHELL-8・SHELL-10。TASK-548 1/2。途中にチェックポイント・再読み込み・書き出し→読み込み・保存の失敗を挟む。TASK-548 2/2）、信頼できない入力への安全性の観察の記録（`safety-observe`。観察値は assert せず CI のログに残し、完走して終了コード 0 になることが関門）が対象です。1 本でも失敗すればジョブが失敗し、`ci-complete` が CI 全体を失敗にします。ジョブの手順は次のとおりで、手元でも同じ順で再現できます。

1. 最新の stable の Rust と、SHA256 を検証した wasm-bindgen CLI（`docs/toolchain.md`）を導入する
2. Node.js 24 系を導入する（版は `package.json` の `engines`）
3. `npm ci`
4. `npx playwright install --with-deps chromium`（CI の Ubuntu では OS の依存も入れる）
5. `make test-browser`（CI は `FANDHE_TEST_SHARD=<k>/4` か `FANDHE_TEST_SOLO=<k>/7` を付けて 1 本だけを流します）

失敗したときは、ジョブのログの node:test の出力で、失敗した試験ファイルと検査名を確認します。

CI での分割（2026-11-30）: 1 本の runner で流すと約 37 分かかり（2026-11-29 の main の run 46284672495）、PR の待ち時間の最長経路だったため、
`browser-test-shard` の 4 本に分けています。流す試験ファイルの列は `scripts/test-browser.sh` の `FILES` の 1 か所だけで、各本への割り当ては
その列と `tools/browser/shard-weights.txt`（ファイルごとの実測の秒数。釣り合わせにだけ使います）から決まります。
`node --test` は試験ファイルを名前の順に起動するため、割り当ては各本をその順に 3 並列で流したときの見込みの実時間で
釣り合わせます（`scripts/test-browser.sh` の `SHARD_MODEL_WORKERS`。`docs/testing.md` 5.567）。
`scripts/test-browser.sh` の `SOLO_FILES` の 7 本は、分割から外して 1 本ずつ専用の runner で単独で流します（`FANDHE_TEST_SOLO=<k>/7`。
チェック名 `browser test (Chromium, solo <k>)`。`docs/testing.md` 5.573・5.574）。6 本は中の試験が直列で数百秒かかる重いファイルで、分割に入れると
そのファイルの秒が分割の実時間の下限になります。うち `data-payload-tamper` は、CSP あり・なしの各側を場面の 2 つの組（base・delivery）の
ファイルに分けて 4 本で流します（1 つの側の 1 ファイルでも単独の本が PR の待ち時間の最長だったため）。
残りの 1 本（`ops-limit`）は 1 秒の時間の判定が runner の負荷に弱いため、ほかのファイルと並べません。
`browser-test-results`（チェック名 `browser test results (Chromium)`）が、分割と単独の各本の流した列が割り当てと一致し、和が全体の列と一致すること・
試験の失敗が 0 件であることを `scripts/merge-browser-shards.sh` で確かめ、まとめた TAP で版上げ PR の件数の照合を行います。
choice-journey・配信物の検査・L2 の試験・WASM の大きさの関門・初回表示の目安は `browser-test`（チェック名 `browser test (Chromium)`）が並べて流します。
手元で 1 本分だけを流すときは `FANDHE_TEST_SHARD=2/4 make test-browser`（単独の本は `FANDHE_TEST_SOLO=1/7 make test-browser`）、割り当てだけを見るときは `FANDHE_TEST_SHARD=2/4 FANDHE_TEST_LIST_ONLY=1 scripts/test-browser.sh` とします。

既定は Playwright 同梱の Chromium です。Google Chrome の原本で流すときは `FANDHE_BROWSER_CHANNEL=chrome make test-browser` とします（値は `chromium` か `chrome` だけです。Chrome が無い場合は Chromium へ切り替えず失敗します）。

### Chrome の原本と Chromium の扱い（BUILD-20）

ブラウザテストの原本は、Google Chrome の最新の安定版で流します（D-9）。同梱の Chromium は写しです。どちらで流したかは、node:test の診断の行 `browser: channel=... version=...`（`harness.test.mjs`）で分かります。不具合を報告するときは、この channel と版を添えてください。

| 環境 | 流し方 | 結果の位置づけ |
|---|---|---|
| x86_64 の Linux（Chrome の安定版を導入済み） | `FANDHE_BROWSER_CHANNEL=chrome make test-browser` | 原本。2026-10-19 に全件合格を確かめた（記録は `docs/testing.md` 5.128） |
| Linux Arm64 など、Chrome の安定版が無い環境 | 変数を付けずに `make test-browser`（同梱の Chromium） | 参考の確認。`npx playwright install chrome` は `not supported on Linux Arm64` で失敗する |
| macOS など上記以外 | 未確認 | 確かめていないため、位置づけを決めていません |
| CI（`browser test (Chromium)`） | 同梱の Chromium | 関門。原本は CI では流していません（関門にするかは人間の判断待ちです） |

- Chrome の導入は `npx playwright install chrome` です（Ubuntu・Debian の x86_64 だけ。root が要り、既存の `google-chrome` を最新の安定版に入れ替えます）。Google の公式の導入手順でもかまいません
- `chrome` を指定して Chrome が無いときは、Chromium へ切り替えずに起動の失敗で止まります（fail-closed）。値は `chromium` か `chrome` だけで、それ以外は終了コード 2 です
- 原本は、Playwright の版を上げたときと公開（リリース）の前に流し直し、記録を更新する提案です（未承認）

## コマンド

| コマンド | 直接実行 | 内容 |
|---|---|---|
| `make help` | `scripts/help.sh` | 操作の一覧を表示する |
| `make doctor` | `scripts/doctor.sh` | 開発環境を診断する |
| `make setup` | `scripts/setup.sh` | Git hooks 有効化と `.env` 雛形の配置 |
| `make check` | `scripts/check.sh` | editorconfig-checker + shellcheck + `… \| grep -q` が無いことの検査 + testdata の参照検査（ソースは変更しない） |
| `make test-hooks` | `scripts/hooks/test-hooks.sh` | フックスクリプト自体の回帰テスト（一時 git リポジトリで検出・許可ケースを検証。bash + git のみ） |
| `make lint` | `scripts/lint.sh` | Rust の fmt check + clippy + web の wasm32 向け clippy + cargo doc（警告をエラー扱い。ソースは変更しない） |
| `make fmt` | `cargo fmt --all` | Rust のソースを rustfmt で整形する（ソースを変更する） |
| `make test` | `scripts/test.sh` | Rust の native 試験（web を含む全 crate） |
| `make check-deps` | `scripts/check-crate-deps.sh` | crate 間の依存の向きを `cargo metadata` で検査する |
| `make test-check-deps` | `scripts/test-check-crate-deps.sh` | 依存の向きの検査自体の回帰テスト |
| `make check-license` | `scripts/check-license.sh` | 全 crate の `license` が `MIT OR Apache-2.0` で、直下に 2 つのライセンスの本文があること、雛形に同じ本文の写しと表記があることの検査 |
| `make test-check-license` | `scripts/test-check-license.sh` | ライセンス表記の検査自体の回帰テスト |
| `make check-no-egress` | `scripts/check-no-egress.sh deps` | 依存に通信・学習分析の手段が無いことの検査と初回に持たない機能（CLI の橋渡し・backend・提出・LLM）の検査（SAFE-16・EXT-1〜EXT-3） |
| `make check-no-egress-dist` | `scripts/check-no-egress.sh dist dist/web` | 配信物（先に `make build-web`）に通信の手段と初回に持たない機能が無いことの検査（EXT-1〜EXT-3） |
| `make test-check-no-egress` | `scripts/test-check-no-egress.sh` | 上の検査自体の回帰テスト（ビルドなし） |
| `make check-testdata` | `scripts/check-testdata-refs.sh` | repo の外への相対参照が 0 件であることの検査 |
| `make test-check-testdata` | `scripts/test-check-testdata-refs.sh` | 参照の検査自体の回帰テスト |
| `make check-sibling-free` | `scripts/check-sibling-free.sh` | 兄弟の `03-poc/`・`prototype/` と `docs/spec` の中身が無いことの検査（BUILD-14。CI の `rust-test-part`・`rust-pack-checks`・`browser-test-shard`・`browser-test` が試験の前に流す。`docs/spec` を取得済みの手元では 1 になる） |
| `make test-check-sibling-free` | `scripts/test-check-sibling-free.sh` | 上の検査自体の回帰テスト（CI の `check` ジョブが流す） |
| `make install-skills` | `scripts/install-skills.sh` | デザイン系のスペシャリストスキル 6 件を固定した commit から取り、`skills-lock.json` の `computedHash` と照合して `.agents/skills/` に置く（通信する。#2277） |
| `make test-install-skills` | `scripts/test-install-skills.sh` | 上の取得スクリプト自体の回帰テスト（偽の取得元。通信なし。CI の `check` ジョブが流す） |
| `make test-ci-changes` | `scripts/test-ci-changes.sh` | CI の変更の判定（`scripts/ci-changes.sh`。macOS のフックの回帰テストの要否〔2026-12-08 から読み手なし〕と、`rust-test-part`・`rust-test`・`browser-test-shard`・`browser-test-results` の試験の本体の step を省くか）自体の回帰テスト（見本の repo。通信なし。CI の `check` ジョブが流す） |
| `make test-ci-ensure-apt-sources` | `scripts/test-ci-ensure-apt-sources.sh` | CI の runner の空の apt の取得元の書き直し（`scripts/ci-ensure-apt-sources.sh`。`browser-test-shard`・`browser-test` が Chromium の導入の前に呼ぶ。#2610）自体の回帰テスト（偽のファイル。通信なし。CI の `check` ジョブが流す） |
| `make check-mutation-defs` | `scripts/check-mutation-defs.sh` | 変異の定義の find の一意性と expect-fail の名前の実在の静的検査（`make check` に含む） |
| `make test-check-mutation-defs` | `scripts/test-check-mutation-defs.sh` | 上の静的検査自体の回帰テスト |
| `make check-grep-pipe` | `scripts/check-grep-pipe.sh` | シェルスクリプトに `… \| grep -q` が無いことの静的検査（`make check` に含む） |
| `make test-check-grep-pipe` | `scripts/test-check-grep-pipe.sh` | 上の静的検査自体の回帰テスト |
| `make check-ignored-tests` | `scripts/check-ignored-tests.sh` | clean-room の無視してよい試験の一覧と `crates/` の `#[ignore]` の現物のずれの静的検査（`make check` に含む） |
| `make test-check-ignored-tests` | `scripts/test-check-ignored-tests.sh` | 上の静的検査自体の回帰テスト |
| `make check-right-pane-suite` | `scripts/check-right-pane-suite.sh` | 右の画面の試験の束の定義の静的検査（`make check` に含む。TASK-458） |
| `make test-check-right-pane-suite` | `scripts/test-check-right-pane-suite.sh` | 上の静的検査自体の回帰テスト |
| `make test-right-pane` | `scripts/test-right-pane.sh` | 右の画面の試験の束だけを流す回帰（遅く、ブラウザを要する。CI・フックには入れない） |
| `make check-dom-reads` | `tools/check-deps.sh` | web crate が DOM の値を読まないこと（例外は件数固定）の検査 |
| `make test-check-dom-reads` | `scripts/test-check-dom-reads.sh` | DOM 読み取りの検査自体の回帰テスト |
| `make check-frontend-bump` | `scripts/check-frontend-bump.sh guard` | 版上げ PR の受け入れ確認 (4)(5)（FEND-17・D-63）の関門。`wasm-full` の `default-features = false` と `action-keydown` の明示を `cargo metadata` で確かめ、`CI_EVENT_NAME=pull_request` の版上げ PR では期待値・`tools/check-deps.sh`・`tools/build-web.sh`・関門自体が base と同じことを求める。(3) の WASM の gzip +10% は CI の `browser-test` が `wasm-gzip` で判定する |
| `make test-check-frontend-bump` | `scripts/test-check-frontend-bump.sh` | 上の関門自体の回帰テスト（一時の repo での模擬の版上げ） |
| `make check-wasm-size` | `scripts/check-wasm-size.sh` | 配信する設定の WASM の `gzip -9` が 1,048,576 bytes（1 MB。DLV-27）以下であることの関門（TASK-78 2/2）。`tools/measure/wasm-size.sh` で測り、基点（commit・`wasm-opt` の有無・設定）つきの JSON をログに残す。CI の `browser-test` が `SKIP_WASM_OPT=1` で流す。DLV-4（`wasm-opt` 適用後）は `scripts/check-wasm-size.sh --require-wasm-opt` を手元で直接実行する（TASK-107 2/2）。遅い |
| `make test-check-wasm-size` | `scripts/test-check-wasm-size.sh` | 上の関門自体の回帰テスト（ビルドなし） |
| `make update-test-counts` | `scripts/update-test-counts.sh` | 試験の件数の期待値 `scripts/expected-test-counts.txt` を実測で書き直す（遅い。ブラウザ試験も流す。版を上げる前に別の PR で行う） |
| `make check-toolchain` | `scripts/check-toolchain.sh` | 固定ファイルの版と `docs/toolchain.md` の一致、README の「前提」の表との一致を検査する（Rust は channel が `stable` であること） |
| `make test-check-toolchain` | `scripts/test-check-toolchain.sh` | ツールチェーンの一致の検査自体の回帰テスト |
| `make check-workflow-secrets` | `scripts/check-workflow-secrets.sh` | `ci.yml` が secret を参照していないことを検査する |
| `make test-check-workflow-secrets` | `scripts/test-check-workflow-secrets.sh` | secret 参照の検査自体の回帰テスト |
| `make check-fork-ci` | `scripts/check-fork-ci.sh` | fork が secret 無しでも CI を通せる構成であることを、パーサで復号した値で検査する（A〜C。教材 repo 向けの D は `--pack-workflow` と `--engine-rev` を渡したときだけ。`ruby`・`jq`・`cargo` が必要） |
| `make test-check-fork-ci` | `scripts/test-check-fork-ci.sh` | fork CI 検査自体の回帰テスト |
| `make check-template-layout` | `scripts/check-template-layout.sh` | 雛形（`template-workshop/`）が構成の定義（[docs/template-layout.md](./docs/template-layout.md) 版 2）に適合することを検査する（ディレクトリ・`ENGINE_REV` の形・ビルド・テストと配信のジョブの分離・runner。項目の判定は `check-fork-ci` に任せる。道具の版の一覧は `check-toolchain`、雛形の外への参照は `check-testdata` に任せる。成果物の形は `--dist` で、`make test-build-web` が実ビルドに流す。`ruby`・`python3`・`jq` が必要） |
| `make test-check-template-layout` | `scripts/test-check-template-layout.sh` | 雛形の構成の検査自体の回帰テスト（崩した写し） |
| `make check-template-engine` | `scripts/check-template-engine.sh` | 雛形の `ENGINE_REV` の commit のエンジンで `fandhe-pack` をビルドし、雛形の教材パックに `validate`・`test` を流し（不合格では診断の行を出す）、`pack.vocab` の宣言があることを確かめる（無いと語彙の版の一致の検査が働かない。TMPL-16）。`packs/` は `examples/` を除いた雛形の写しを兄弟の無い一時ディレクトリに置いて流し、雛形の外に頼るパックを落とす（#1193。差し替えの手順は [docs/template-layout.md](./docs/template-layout.md) の 3.1 節。遅く、CI・フックには入れない。`cargo`・`jq`・`git` が必要） |
| `make test-check-template-engine` | `scripts/test-check-template-engine.sh` | 上の検査がビルドの前に止まる拒否（`ENGINE_REV` が無い・形が崩れた・エンジンのソースを含む・commit が手元に無い・教材パックが無い）と、偽の `cargo` で `packs/` が写しで流れること・不合格が 1 になり診断の行が出ること・`pack.vocab` の無いパックが 1 になることの回帰テスト（ビルドなし） |
| `make build-template` | `scripts/build-template.sh` | 雛形の `ENGINE_REV` の commit のエンジンで `packs/` の教材パックを `compile` し、サブパスの下に置ける成果物（ページ・WASM・CSS・教材 IR）を `dist/template-web` に出す（`--out <dir>` で出し先を変える。成果物の形は [docs/template-layout.md](./docs/template-layout.md) の 5 節。遅く、CI・フックには入れない） |
| `make test-build-template` | `scripts/test-build-template.sh` | 上のビルドがビルドの前に止まる拒否（構成の違反・commit が手元に無い・教材パックが 0 個か 2 個）の回帰テスト（ビルドなし） |
| `make test-template-subpath` | `scripts/test-template-subpath.sh` | 雛形の成果物を名前の違う 2 つのサブパスで開き、資源がすべてその下で解決し、教材 IR が読まれ、直接リンク（`?start=`）で章の開始点へ入れることのブラウザ試験（遅く、ブラウザを要し、CI・フックには入れない） |
| `make test-template-add-pack` | `scripts/test-template-add-pack.sh` | 雛形の写し（兄弟の無い一時ディレクトリ）の `packs/` に教材 `template-workshop/examples/meeting-notes` を足し、`ENGINE_REV` のエンジンで `validate` の診断 0 件・`test` の全件合格を確かめ、教材の追加の窓でエンジンの crate の差分が 0 行であることを `check-engine-zero-diff.sh` で確かめる（遅い。CI・フックには入れない。記録は教材の `docs/record.md`。#1188） |
| `make test-template-update` | `scripts/test-template-update.sh` | 雛形の更新手順（[docs/template-update-procedure.md](./docs/template-update-procedure.md) の 4 節）を文書から取り出し、旧い版の雛形から作った見本の教材 repo で流して、取り込み・衝突・未取得の commit の扱いを確かめる回帰テスト（ビルドなし。CI の `check` が流す。#1207） |
| `make check-template-docs` | `scripts/check-template-docs.sh` | 雛形からエンジン repo へのリンクが `ENGINE_REV` の commit に固定され、雛形の Markdown のリンク切れが 0 件であることを検査する（必須の資料のリンクが表に載ることは `crates/pack/tests/template_readme_docs.rs` が見る。`ENGINE_REV` の commit が手元に要る。#1200） |
| `make test-check-template-docs` | `scripts/test-check-template-docs.sh` | 雛形のリンクの検査自体の回帰テスト（崩した写し） |
| `make test-template-build-test` | `scripts/test-template-build-test.sh` | 雛形の CI の本体（`template-workshop/.github/scripts/build-test.sh`）が呼び出し元のディレクトリに依らず同じ結果になることと、引数・`cargo` の無い・教材パックの無いときの拒否の回帰テスト（偽の `cargo`。ビルドなし） |
| `make serve` | `node tools/serve.mjs` | `dist/web` をサブパス（既定 `/subpath/`、`--base` で任意の名前）の下で gzip つきで配る。例: `make build-web` の後に `node tools/serve.mjs --base /my-site/` を実行し、`http://127.0.0.1:8765/my-site/` を開く |
| `make check-generic-words` | `tools/check-generic-words.mjs` | エンジンの crate のコードに教材固有の語（語彙の付録 A）が無いことの検査（CI の `browser-test` が回帰テストとともに流します。#2034） |
| `make test-check-generic-words` | `scripts/test-check-generic-words.sh` | 教材固有の語の検査自体の回帰テスト |
| `make test-browser-durations` | `scripts/test-browser-durations.sh` | ブラウザ試験の所要時間の集計（`tools/browser-durations.mjs`）の回帰テスト |
| `make test-rust-test-parts` | `scripts/test-rust-test-parts.sh` | Rust の試験の分割（`scripts/test.sh` の `FANDHE_TEST_PART`）と、分割の結果のまとめ（`scripts/merge-rust-test-parts.sh`）の回帰テスト（cargo の見本を使い、ビルドしない。CI の `check` ジョブが流す） |
| `make test-browser-shards` | `scripts/test-browser-shards.sh` | ブラウザ試験の分割の割り当て（`scripts/test-browser.sh` の `FANDHE_TEST_SHARD` と、単独の本の `FANDHE_TEST_SOLO`）と、分割の結果のまとめ（`scripts/merge-browser-shards.sh`）の回帰テスト（ビルド・ブラウザなし。CI の `check` ジョブが流す） |
| `make check-second-pack` | `scripts/check-second-pack.sh` | 第 2 教材の骨格の設定値・文書のビューの 5 行・Step 群と模範解答の照合・誤答の 8 場面の規則・誤入力と文面の確認（TASK-746 2/2）・IR のバイト一致・形式 B・学習目標（TASK-747）・使った拡張点の照合と掲示板教材の写しとの比較（TASK-753。`--board-pack`・`--vocab-doc` で差し替え）・AR-12 の読みの記録と設定値の一致・診断の試験（CI の `rust-pack-checks` が流す。TASK-102。`cargo`・`jq`・`ruby` が要る） |
| `make test-check-second-pack` | `scripts/test-check-second-pack.sh` | 上の試験自体の回帰テスト（変異を入れた写し。CI の `rust-pack-checks` が流す） |
| `make check-second-pack-repro` | `scripts/check-second-pack-repro.sh` | 公開の資料だけで別の作者が書いた第 2 教材の写し（`docs/second-pack-repro/`）の validate・test・設定値・件数・IR のバイト一致の検査（TASK-413 1/2・2/2。CI の `rust-pack-checks` が流す。cargo が要る） |
| `make test-check-second-pack-repro` | `scripts/test-check-second-pack-repro.sh` | 上の検査自体の回帰テスト（変異を入れた写し） |
| `make check-third-pack` | `scripts/check-third-pack.sh` | 3 本目の教材（`template-workshop/examples/task-breakdown/`）の validate の診断 0 件・test の全件合格・R-22／R-21 の 0 の検査（TASK-797。CI の `rust-pack-checks` が流す。cargo が要る） |
| `make test-check-third-pack` | `scripts/test-check-third-pack.sh` | 上の検査自体の回帰テスト（壊した写し。CI の `rust-pack-checks` が流す） |
| `make check-engine-zero-diff` | `scripts/check-engine-zero-diff.sh` | 第 2・第 3 教材の追加でエンジンの差分が 0 行であることを、各記録の `record.txt`（固定した commit・測った HEAD・パック）を再現して確かめます（記録は `docs/engine-zero-diff/review-request/` と `task-breakdown/`。CI 未組み込み）。いまの rev を測るときは `--head <rev>` で明示します。`--record <dir>` で 1 件に絞れます |
| `make test-check-engine-zero-diff` | `scripts/test-check-engine-zero-diff.sh` | 上の検査自体の回帰テスト（見本の repo） |
| `make check-internal-info WORDS=<一覧のパス>` | `tools/check-internal-info.mjs` | 社内固有の語（private の spec repo の一覧）と認証情報の形の公開前の照合（CI 未組み込み。記録は `docs/publish-checks.md`） |
| `make check-internal-info-secrets` | `tools/check-internal-info.mjs` | 認証情報の形だけの照合（語の照合は行わない。CI 未組み込み） |
| `make test-check-internal-info` | `scripts/test-check-internal-info.sh` | 上の照合自体の回帰テスト |
| `make inventory-deps` | `tools/inventory-deps.mjs` | `Cargo.lock` の依存の取り下げ・所有者の数を crates.io で調べる（通信が要り数分かかる。CI 未組み込み。手順と記録は `docs/dependency-inventory.md`） |
| `make test-inventory-deps` | `scripts/test-inventory-deps.sh` | 依存の棚卸し自体の回帰テスト（通信なし） |
| `make test-upstream-impact` | `scripts/test-upstream-impact.sh` | 影響する Step の洗い出し道具（`tools/upstream-impact.mjs`。TASK-182）の回帰テスト（通信なし。CI 未組み込み。道具は `node tools/upstream-impact.mjs --help`） |
| `make test-serve` | `scripts/test-serve.sh` | 配信サーバの試験（Node の `node:test`） |
| `make test-browser` | `scripts/test-browser.sh` | 前段で `fandhe-pack` の debug ビルドを行い `FANDHE_PACK_BIN` で渡す（BUILD-16。TASK-91）。共通ヘルパ（`tools/browser/`）の試験・安全性の計数の対照と、配信設定の web をサブパス配信した最小の画面の試験・対照を挿入した自己確認（SAFE-8。CSP あり・なし）、巡回する IR 3 本が遷移 1,000 回で止まり警告が 1 件だけ残ること・巡回しない長い連鎖が 1,000 回ちょうどなら通り 1,001 回で止まることの試験（`transition-limit`。SAFE-23。TASK-160 1/3）と、止めたときに専用の見出しの行・通知欄の理由が出て着地が行に並ばないことの試験（SAFE-34。TASK-160 2/3）、止めた後は操作の前の Step に戻り次の入力が受け付けられることの試験（SAFE-35。TASK-160 3/3）、root の全置換が 0 回で参照をログが 1,000 項目を超える入力で 1 リストが 1,000 項目以下に畳まれ親が同じ要素のままである試験（list-fold。FEND-22。TASK-360 1/2）・artifact-limit（左の成果物の 4,095・4,096・4,097 項目と、境目をまたぐ入力と、古い側の畳みで、状態の行と root の非置換を確かめる試験。ART-14・FEND-22。TASK-484 2/2。`docs/testing.md` 5.295）・log-limit（右のログの元の行が 4,097 件を超える入力でも 1,000 項目に畳まれ、`data-list-error`・`data-list-limit` が 0 件で全再描画が起きない試験。TERM-35・FEND-22。TASK-454 2/2。`docs/testing.md` 5.350）・保持した 18 要素の同一性と入力欄のフォーカス・入力途中の値が保たれる試験と、全再描画（`rerender`）を起こすと保持した 6 要素が 0 件しか残らずフォーカスが失われる負の対照（element-identity。FEND-3。B-7・B-7n。TASK-348 2/3・3/3）、egress-count（受講者の入力・履歴を外部へ送らないことの通信の計数。試験の設定と配信する設定の 20 Step に保存・復帰・書き出し・再読み込み・別オリジンでの読み込みを挟み、通信の API の呼び出し・WebSocket・Worker・配信元への GET 以外・許可外のパスの全区分が CSP あり・なしで 0 件で、10 種の試みで各区分がちょうど 1 増える対照つき。SAFE-16。TASK-153。`docs/testing.md` 5.371）、自然文の送信の通信と自己確認の観点の試験（free-text-egress。自然文を送っても通信の試みが全区分 0 件で、自己確認の観点が応答の行に出る。注記を外した対照・外部への fetch の対照つき。EXT-3・SAFE-16。TASK-185 2/2。`docs/testing.md` 5.382）、配信する `index.html` の CSP の meta が charset の直後にあり内容が仕様と一致することの検査（`csp-placement`。両設定。SAFE-13。TASK-151 1/2）、配信・試験の両設定の `index.html`・`app.css` がインラインの script・`style` 属性・`on*` 属性・`data:` と外部の取得を使わず実物の加工の対照で不合格になることの検査（`inline-free`。SAFE-15。TASK-151 2/2）、最小の画面・最小教材と CH-1 の誘導・試験用の教材の全 Step の移動・表示部品 14 通り・CH-4〜CH-9 の形の 17 Step の通し（試験の設定・配信する設定。章ごとの外部通信 0。TASK-674 2/2。`docs/testing.md` 5.285）・CH-0〜CH-3 の形の 20 Step の通し（同。TASK-152。5.321）を CSP あり・なしで流して通信・違反・コンソールの CSP 警告・エラーが 0 件で要求の種類が同じことの試験（`csp-runs`。SAFE-13。TASK-151 2/2）、信頼できない入力への安全性の観察の記録（`safety-observe`。BUILD-4。観察値は assert せず診断の行に残し、完走して終了コード 0 になることを確かめる）、試験の設定（`TEST_HOOKS=1`）の web で keydown の属性が届くことの試験、Esc が 10 場面（処理中か否か × フォーカスなし・root の外のボタン・入力欄・root の中のボタン・main の外の部品）でちょうど 1 回届く esc-once の試験（FEND-6・FEND-8。TASK-353）、配信設定の web で Enter の送信が送信ボタンの click と同じ記録になることと、Shift+Enter の改行・複数行の送信の試験、貼り付け（改行の保持・自動送信 0 件・合成の paste が止められないこと）の試験、上限の案内文と貼り付けの観察（TERM-15・TERM-19。PoC-2 の写しの試料・案内欄の位置・候補が開かないこと）の試験、CDP による IME の模擬のヘルパの自己確認と、入力欄と IME の層 3 の試験・試験文 30 文 × 下書き 3 通りの行列と誤送信 0・送信漏れ 0・変換中の Esc での停止 0 の集計（ime-sentences。JUDGE-14・JUDGE-16。TASK-276 2/3。`docs/testing.md` 5.485）・ime-screen（本体の画面で同じ 30 文を流し、右のログ・状態表示・Step の状態・世代で、変換中の Enter でログが増えず確定後の Enter で受付が 1 件、変換中の Esc でログ・世代・状態表示が変わらない。試験の設定と配信設定。CDP の模擬。TERM-3・TERM-6。TASK-439。`docs/testing.md` 5.511）・ime-defer（変換中の入力の延期と確定値が 1 回だけ届く経路。変換中は状態の下書きと履歴の `ops` が変わらず配送 0 回・欄への書き込み 0 回、確定で配送ちょうど 1 回。CDP の模擬。FEND-10。TASK-355 1/2。`docs/testing.md` 5.487）・ime-reload-flood（ログの追加中の消失 0 件・変換中の補完は適用されず確定した文字が残る S-M2・変換中の送信の書き戻しで欄を書かない S-M2b・焦点を失っても印が残らない B-1・B-2・変換中の再読み込み R-6。CDP の模擬。変異 M2 の検出は `make test-ime-sync-control`。FEND-10。TASK-355 2/2。`docs/testing.md` 5.488）と、更新の後に状態の下書きを textarea へ反映する 4 場面（送信後の空化・拒否後の保持と全選択・上限の切り捨て・再読み込みでの復元）と変換中は書かないことの試験（draft-sync。先頭が改行の下書きも mount の直後に戻る。FEND-11。TASK-356 1/2・2/2。`docs/testing.md` 5.489・5.490）、再読み込みで未送信の下書きが 1 文字も変わらず戻り保存の遅延の前でも pagehide で戻る試験（draft-reload。SAVE-23。TASK-328 2/3。`docs/testing.md` 5.519）・変換中の再読み込みで変換中の文字列が下書きに入らず確定済みだけが戻る試験（draft-reload-ime。SAVE-23。TASK-328 3/3。`docs/testing.md` 5.520）（TASK-86 1/2。変換中の誤送信 0 件・確定後の送信漏れ 0 件）と、保存済みの履歴が無い場合と未操作の再読み込みで新しく始まり世代が上がらない試験（TASK-319 1/3。操作後は復元される対照つき）、保存・復元・書き出し・版の層 3 の試験（TASK-86 2/2。往復・読み込み後の保存と復帰・版の判定・壊れた履歴の拒否）・枠の書き出し（ダウンロードのリンク）と読み込み（ファイル入力）の操作を画面の操作だけで通す試験（history-ops。SHELL-15。TASK-531 1/2）・受講の途中の履歴を別のオリジンで読み込むと同じ状態・画面になり、続きの操作の結果と書き出しのバイト列が一致する試験（history-continue。SHELL-15。TASK-531 2/2。`docs/testing.md` 5.244）・変換して開いた履歴で枠の通知欄に通知が 1 件出て閉じると消え、変換なし・表示だけでは出ない試験（SHELL-20。TASK-535 1/2。変換して開いた後の操作の保存が開いた側の新しい版で書かれる。TASK-535 2/2）・版の違う履歴 15 件を開き、種類・理由・軸が期待の表と合い、開く 7 件は写しが一致し、開かない 8 件は差し替えが 0 回である試験（VER-2。TASK-175 2/2）、Esc の画面の結果の試験（TASK-441 1/2・2/2。処理中は候補が開いていても停止して候補も閉じ、処理中でなく候補が開いていれば閉じるだけ、どちらでもなければ取り消しの入力で、受け付けない Step では拒否の行と次の行動が出る）、入力方式ごとに選択肢・承認のボタンが切り替わり画面操作の Step が左の行のクリックで受け付けられる試験（TERM-23。TASK-450 1/3）、入力欄なしの教材で入力欄・送信・補完の候補・OS の選択が 0 件になり、停止と選択肢・画面操作・承認・確認は出て最後まで進む試験（PACK-20。TASK-450 2/3）、CH-0〜CH-3 の形の 20 Step を 1 つのページで最後まで進め、CH-1 をキーボードだけで完走する試験（TERM-23。TASK-450 3/3）・`st-1-4`・`st-2-7` を含む 20 Step の全場面で選択肢のボタンに ID の文字が出る件数が 0 で、`label` を外した対照では検出する試験（choice-labels。TERM-25。TASK-446。`docs/testing.md` 5.271）・読むだけ・確認だけの Step が 1 択＋確認の回答で操作 2 回（余計な操作 1 回）になることを CSP あり・なし×マウス・キーボードで固定し、誤答を挟む対照で数え方を確かめる試験（read-only-step。TERM-30・PACK-35・D-69。TASK-449。`docs/testing.md` 5.348）・キーボードだけの自動操作の部品（`tools/browser/keyboard-only.mjs`。Tab・Enter・Space・Shift+Enter・Esc と文字だけの制限つきキーボード・ドライバ側の監視・ページ内のマウスと禁止のキーの計数）を、20 Step と CH-4〜CH-9 の形の 17 Step の通しでマウス・禁止のキー 0 件を負の対照つきで確かめる試験（keyboard-only。全周の通しは 2/2。BUILD-17。TASK-92 1/2。`docs/testing.md` 5.507）・キーボードだけで CH-1 の 6 Step を達成まで通し、確認の 4 Step で確認のキーで達成が 1 増えることと、マウス・監視・禁止のキー・raw-trigger が 0 であることを、確認を省く・実クリックの負の対照つきで確かめる試験（ch1-keyboard。A11Y-17。TASK-374 1/2。`docs/testing.md` 5.516。K2 は同じ完走に拒否の後の入力の保持・処理中の Esc での停止と送り直し・チェックポイントの保存→誤答→復帰を含め、Tab の回数（総数・Step ごと）を CSP あり・なしの一致で記録する。TASK-374 2/2。`docs/testing.md` 5.517）・「次の章へ進む」だけで CH-0 から CH-3 まで章をまたいで通す試験（next-chapter。SHELL-10・INTRO-3。TASK-526 2/2。`docs/testing.md` 5.227）・1 周目の終わりの履歴を読み込み欄から開き、「次の章へ進む」の実クリックで 2 周目を新しい根で始め、書き出しで世界状態の一致・閉じた根の保持・`ops` の追記を確かめる試験（round-handoff。MOD-19・MOD-5・MOD-8。TASK-254 2/2。入力は native の `emit_round_handoff_for_browser` が書き出す。`docs/testing.md` 5.343）・CH-3 を最後に使う絞った IR（範囲外の章のノードは残し開始点だけ除く）で CH-3 の完了後に範囲外の章へ入る操作が 0 件で、範囲外の `?start=` は断られ、開始点を足した対照では出る試験（out-of-range-chapter。SHELL-12・D-67。TASK-527。`docs/testing.md` 5.228）・章の飛ばし・選択の部品が全時点で 0 件で章をまたぐ操作は「次の章へ進む」の 0 か 1 個だけの試験（chapter-select-absent。SHELL-11・D-73。TASK-528。`docs/testing.md` 5.240）・未信頼の値（HTML・スクリプト・`javascript:` の形）の表示の試験の骨格と負の対照（view-escape。文書を除く 6 ビュー × 2 変種 × 前後の 24 通りが CSP あり・なしで違反 0・計数 0、不活性の文書の `innerHTML` で危険な要素がちょうど 3 件、表示した文字の `innerHTML` への入れ直しが検出される。ART-6。TASK-482 1/2・2/2。`docs/testing.md` 5.288・5.289）、旧いエンジンが新しい教材（IR）を理由つきで断り、保存済みの履歴が書き換わらない試験（VER-13。TASK-181 2/2）（Playwright）。CI では `browser-test` ジョブが流します・L2 の完走試験が使う DOM だけの観察の較正（l2-journey-calibrate。試験の設定の `stateJson` と各 Step で一致。TASK-112 2/2。`docs/testing.md` 5.239） |
| `make build-pack-release` | `scripts/build-pack-release.sh` | `fandhe-pack` の配布用の実行ファイル（既定 `aarch64-apple-darwin`）をビルドし、アーキテクチャの検査・動的リンク先の検査（macOS は `libSystem` だけを許し、他は失敗。TASK-416）・Rust の無い PATH での `validate`／`test`／`preview` の煙試験・梱包（`README.txt` の案内文と、依存のライセンス文 `THIRD-PARTY-LICENSES`（`scripts/gen-third-party-licenses.sh` が `Cargo.lock` から作る。LIC-9）つきの tar.gz と `.sha256`）を作る前に、展開した配布物の `validate`／`test` を repo の外の cwd で確かめる（`dist/pack-release`。署名・公証はしない。TASK-415） |
| `make build-pack-preview` | `scripts/build-pack-preview.sh` | エンジンの配信物を同梱した `fandhe-pack`（`preview` が URL を出すビルド。cargo の feature `embed-web`）を作り、実行ファイルのパスを出す。配信物に試験用の口・通信の手段が無いことを確かめてからビルドする（wasm-bindgen CLI が要る。TASK-429 2/3） |
| `make test-build-pack-preview` | `scripts/test-build-pack-preview.sh` | 上の作成スクリプトの回帰テスト（誤用の拒否。ビルドなし） |
| `make check-choice-journey` | `scripts/check-choice-journey.sh` | 入力欄のない教材の完走の道具を設定ファイル（`tools/browser/choice-journey/*.json`）で流す。`CHOICE_JOURNEY_CONFIG=<path>` で 1 本に絞る（遅く、ブラウザを要する。CI の `browser-test` が流す。TASK-748） |
| `make test-check-choice-journey` | `scripts/test-check-choice-journey.sh` | 上の入口の回帰テスト（誤用の拒否・偽の node。ビルドなし。CI の `check` ジョブが流す） |
| `make check-keyboard-playthrough PACK=<dir> PLAYTHROUGH=<id>` | `scripts/check-keyboard-playthrough.sh` | 教材パックの通し 1 本をキーボードだけで画面に流し、期待の一致とマウス 0 を確かめる（引数は必須。遅く、ブラウザを要する。記録は `docs/testing.md` 5.508） |
| `make test-check-keyboard-playthrough` | `scripts/test-check-keyboard-playthrough.sh` | 上の入口の回帰テスト（誤用の拒否。ビルドなし） |
| `make test-build-pack-release` | `scripts/test-build-pack-release.sh` | 上の作成スクリプトの回帰テスト（偽の実行ファイル。ビルドなし。CI の `check` ジョブが流す） |
| `make test-build-pack-bin` | `scripts/test-build-pack-bin.sh` | `fandhe-pack` の前提バイナリの解決が `CARGO_TARGET_DIR` の別置きと既定の両方で動くことの回帰テスト（遅く、CI・フックには入れない） |
| `make test-chapter-key-control` | `scripts/test-chapter-key-control.sh` | 鍵を修正前の固定の文字列にした写しで、章の試験（`chapter-keys`）が「先の章の履歴が出た」理由で失敗することの対照。依存を冷えた状態からビルドするため遅く、CI・フックには入れません |
| `make test-ime-composing-control` | `scripts/test-ime-composing-control.sh` | 変換中の除外から Enter（M1）・Esc（M3）を外した写しで `ime-sentences` を流し、M1 が印 `IME-MIS-SEND` と誤送信の件数つきで失敗し、M3 が記録どおり（上流の除外のため）生き残ることの対照（遅く、CI・フックには入れない。#2123。`docs/testing.md` 5.503） |
| `make test-lib-ime-control` | `scripts/test-lib-ime-control.sh` | 上の対照の判定と定義の解決の回帰テスト（ビルドなし。CI の `check` ジョブが流す） |
| `make test-ime-sync-control` | `scripts/test-ime-sync-control.sh` | 反映の変換中の除外（`glue.rs` の `sync_draft` の先頭）を外した写しで、`ime-reload-flood` の試験が印 `IME-COMPOSING-LOST` つきで失敗することの対照（変異 M2。遅く、CI・フックには入れない。TASK-355 2/2） |
| `make test-keydown-control` | `scripts/test-keydown-control.sh` | `action-keydown` を外した写しで keydown の試験が「キーが届かない」理由で失敗することの対照。依存を冷えた状態からビルドするため遅く、CI・フックには入れません |
| `make build-web` | `tools/build-web.sh` | web を wasm にビルドして `dist/web` に配る一式を作る（`TEST_HOOKS=1` で試験の設定、`IR_FILE` で IR を同梱） |
| `make test-build-web` | `scripts/test-build-web.sh` | `build-web` の受入基準（compile した IR が配信する設定に入ることを含む）を実ビルドで検査する |
| `make build-l2` | `tools/build-l2.mjs` | L2 の配布物（`fandhe-workshop-l2/{start.sh, miniserve, site/, README.txt, LICENSE-miniserve.txt, THIRD-PARTY-NOTICES.txt}` の zip）を `dist/l2` に作る。`L2_SERVER` に miniserve 0.35.0 の実行ファイルが要り、`tools/l2/miniserve.sha256` の固定値と照合する。`L2_SITE`（既定 `dist/web`）・`L2_OUT`・`L2_PLATFORM`（`macos-arm64` 既定・`linux-x64`・`windows-x64`。Windows 向けは `start.cmd`・`miniserve.exe`。手順は `docs/l2-windows.md`） |
| `make test-build-l2` | `scripts/test-build-l2.sh` | `build-l2` の回帰テスト（合成の配信物。`unzip` と node が要る） |
| `make update-l2` | `tools/update-l2.mjs` | 既存の L2 の配布物（`L2_ZIP`）の `site/` だけを新しい配信物に差し替えた zip を `dist/l2` に作る（`site/` 以外は旧 zip から引き継ぐ。Windows 向けの zip（`start.cmd`・`miniserve.exe`）も扱う。`L2_SERVER` は要らない）。手順は [`docs/l2-update-procedure.md`](docs/l2-update-procedure.md) |
| `make test-update-l2` | `scripts/test-update-l2.sh` | `update-l2` の回帰テスト（合成の配信物。`unzip` と node が要る） |
| `make test-l2-run` | `scripts/test-l2-run.sh` | L2 の配布物を Rust のない模擬環境（`PATH=/usr/bin:/bin`）で展開・起動し、Chromium で CH-0〜CH-1 を 3 回完走し、待ち受けが 127.0.0.1 だけで他のアドレスから拒否されること・起動とマウントの時間（記録のみ）、L1（サブパス 2 名）と L2 の 3 配信先 × 3 回の 9 回で操作ごとの観察・`snapshot.json`・`history.json` がバイト単位で一致すること、凍結した IR と組の固定の入力列（`crates/web/tests/data/fixed_sequence_ch0_1/`）での比較と履歴の `ops` に揺れる欄が無いことと、同じブラウザの文脈で L1・L2 の 2 か所・別名 `localhost` のオリジンが分離していて保存が互いに見えないこと（DLV-16）と、`update-l2` で別の IR に更新した zip の模擬環境での起動（TASK-116）も確かめる。`L2_SERVER`（miniserve 0.35.0 の実行ファイル）が必須で、web の release ビルドを含むため遅い。`npm ci` と `npx playwright install chromium` が前提（`docs/testing.md` 5.239・5.241b・5.243・5.245b・5.357） |
| `make check-delivery` | `tools/check-delivery.sh` | 配信物（`dist/web`。先に `make build-web`）に試験用の口が無いことの検査。試験の設定との対照は直接 `tools/check-delivery.sh --control dist/web-test dist/web`。CI では browser-test の `make test-build-web` が流す |
| `make test-check-delivery` | `scripts/test-check-delivery.sh` | 配信検査自体の回帰テスト（実ビルドを行うため遅い） |
| `make check-mutations` | `scripts/check-mutations.sh` | 変異注入の検査（誤りを入れると対応する試験が失敗することの確認。遅く、PR の CI・フックには入れない。週 1 回と手動は `mutations.yml` が crate ごとに流す） |
| `make test-check-mutations` | `scripts/test-check-mutations.sh` | 変異注入の検査自体の回帰テスト |
| `make measure-wasm-size` | `tools/measure/wasm-size.sh` | WASM の `gzip -9` の大きさを基点つきで測り、JSON を標準出力へ出す（様式は [docs/measurement.md](./docs/measurement.md)） |
| `make measure-history-size` | `tools/measure/history-size.sh` | 2 周分の履歴の大きさと `Changed` の割合を基点つきで測り、JSON を標準出力へ出す（様式は `docs/measurement.md` §4a。`make measure` の束には入れない） |
| `make measure-first-paint-direct` | `tools/measure/first-paint-direct.sh` | IR を同梱した配信する設定で、`?start=` の直接リンクを開いて操作できるまでを 10 回測り、JSON を出します。3 秒を超えると終了コード 3 です（様式と手順は `docs/measurement.md`。`make measure` の束には入れません。`FANDHE_BROWSER_CHANNEL=chrome` で Chrome の原本） |
| `make check-first-paint-direct` | `scripts/check-first-paint-direct.sh` | 上の測定で、中央値・最大とも 3 秒以内かを見る CI の目安です（TASK-108 2/2）。超えても失敗にせず、警告の注記を出して成功で終わります。測定の失敗は失敗です（`docs/measurement.md` §9。CI の `browser-test` が流します） |
| `make measure-log-items` | `tools/measure/log-items.sh` | 2 周分の通しでの右のログの項目数（最大）を基点つきで測り、JSON を出します（様式は `docs/measurement.md` 4b。`make measure` の束には入れません） |
| `make measure-pack-check-time` | `tools/measure/pack-check-time.sh` | 合成した大きな教材パックで `fandhe-pack validate`・`test` の時間を基点つきで測り、JSON を出します（様式は `docs/measurement.md` 4d。`make measure` の束には入れません） |
| `make measure-ir-memory` | `tools/measure/ir-memory.sh` | 巨大な文字列の IR を開いたときの renderer の RSS の最大値と crash の件数を基点つきで測り、JSON を出します（様式は `docs/measurement.md` 4c。crash があれば JSON を出して終了コード 3 です。`make measure` の束には入れていません） |
| `make test-measure-ir-memory` | `scripts/test-measure-ir-memory.sh` | 上の測定の様式と fail-closed の回帰テストです（ビルドなし） |
| `make test-measure-wasm-size` | `scripts/test-measure-wasm-size.sh` | 結果の様式の検証と実ビルドの回帰テスト（遅く、CI・フックには入れない） |
| `make measure` | `tools/measure/all.sh` | 3 つの測定（WASM の `gzip -9`・初回表示・再描画）を基点つきで流し、束の JSON を標準出力へ出す。要 `npm ci` と `npx playwright install chromium`（様式は [docs/measurement.md](./docs/measurement.md)） |
| `make test-measure` | `scripts/test-measure.sh` | 束の検証・fail-closed・一括実行の回帰テスト（遅く、ブラウザを要し、CI・フックには入れない） |
| `make test-measure-result` | `scripts/test-measure-result.sh` | 測定の結果の組み立てと基点の収集の回帰テスト（jq 1.7 の文法でも通ることを含む。速く、ビルドなし。CI の `check` ジョブが流す） |
| `make clean-room` | `tools/clean-room.sh` | まっさらなコンテナ（公開イメージ・認証情報なし）で `cargo test --locked` と `cargo test --locked --workspace` を流し、失敗 0 件・許容外の無視 0 件を判定する。第 2 教材（`template-workshop/examples/review-request/`）の `fandhe-pack` のビルド・`validate`・基準の IR との一致・`test` も流す（`--only pack` なら第 2 教材だけ。遅く、docker と通信が要り、CI には入れない） |
| `make test-clean-room` | `scripts/test-clean-room.sh` | 上の判定自体の回帰テスト（docker なし。CI の `check` ジョブが流す） |
| `make check-build-inventory` | `scripts/check-build-inventory.sh` | `Cargo.lock` の private な依存 0 件と、ビルド・試験の経路の secret らしい語の参照 0 件を確かめ、件数を記録として出す（通信なし。手で流し、CI には入れない。記録は `docs/testing.md` 5.358） |
| `make test-check-build-inventory` | `scripts/test-check-build-inventory.sh` | 上の検査自体の回帰テスト（見本の repo。CI の `check` ジョブが流す） |

### まっさらなコンテナでの試験（第三者の再現手順）

認証情報・ホームの設定・環境変数を持たない公開イメージの中で、公開の依存だけで試験が通ることを確かめます。

- 前提: `docker`（`CONTAINER_RUNTIME=podman` で podman）と通信。メモリは 3 GiB 以上を用意してください
  （VM の中で動かすときは、VM に割り当てる量です）。
  2〜8 GiB での測定の結果と 3 GiB にした理由は `docs/testing.md` の 5.355 にあります
- 実行: `make clean-room`（既定の `HEAD` を引数なしで流します。`make` はオプションを転送しないため、対象やログの置き場を変えるときは `tools/clean-room.sh run --ref <rev> --out-dir <dir>` を直接実行します）
- メモリの測定: `tools/clean-room.sh run --memory 2g` のように上限を付けると、swap なしで流し、区間ごとの最大のメモリも表示します
- 定期実行: `clean-room.yml` が週 1 回と手動（`workflow_dispatch`）で流します。PR の必須チェックではありません
- 対象は `git archive` したコミット済みの内容だけです。未コミットの変更と `docs/spec`（private）の中身は入りません
- 所要は `cargo test` の 2 回の実行で 10 分前後です（2026-10-28 の実測は 592 秒）。
  GitHub の runner（`ubuntu-latest`）では、第 2 教材の確認も含めて 21〜29 分です（2026-12-03 の実測）。
  結果の記録は `docs/testing.md` の 5.355 にあります
- 既定の実行は、第 2 教材（`template-workshop/examples/review-request/`）の確認も 3 つ目の区間として行います。`fandhe-pack` のビルド、`validate`（診断 0 件）、`compile` の出力と基準の IR（`tests/ir.json`）のバイト一致、`test`（全件合格）の 4 段です。第 2 教材はエンジンの repo の中にあるため、第三者はこの repo を取得するだけで同じ場所でビルドとテストを再現できます（SECOND-18）
- 第 2 教材だけを流すときは `tools/clean-room.sh run --only pack [--ref <rev>] [--out-dir <dir>]` を直接実行します。所要は数十秒で、記録は `docs/testing.md` の 5.452 にあります
- 必要なものは `cargo test` の区間と同じです。ホストに `git`・`docker`（または `podman`）・`awk`・`grep`・`sha256sum` か `shasum` と通信が要ります。コンテナの中に `jq`・`node` は不要で、secret や private な依存も要りません。第 2 教材の全項目の検査（`make check-second-pack`）は `jq` と `ruby` を使うため、コンテナではなくホストで流します

## Git hooks

`make setup` 後、以下が自動実行されます。

- **pre-commit**
  - 簡易シークレット検知（`.env` 系ファイルの追加、トークン形式・秘密鍵・認証情報入り URL・ハードコード値）。
    保守的なヒューリスティックであり、網羅的なスキャナの代替ではありません
  - staged ファイルの editorconfig-checker
  - staged の `*.sh` に対する shellcheck
- **commit-msg**: [Conventional Commits](https://www.conventionalcommits.org/ja/) 形式の検証
  （`<type>[(<scope>)][!]: <要約>`、type は `feat` `fix` `docs` `style` `refactor` `perf` `test` `build` `ci` `chore` `revert`）

hooks に引っかかった場合は原因を修正してから再コミットしてください。`--no-verify` によるバイパスは行いません。

開発速度を落とさないため、hooks には staged ファイル限定で一瞬で終わる検査と、コミット単位でしか意味がない検査
（シークレット検知・コミットメッセージ）だけを置きます。テスト・ビルド・全体 lint など重い処理や CI と重複する検査は
CI（`.github/workflows/ci.yml`）で行います。時間予算（pre-commit 合計 1 秒未満）と判断手順は `.claude/rules/git-hooks.md` に定義しています。

フックスクリプト（`scripts/hooks/*.sh`）自体のテストもフックには置かず、CI の `test-hooks`・`test-hooks-macos` ジョブ（`make test-hooks`）で
Linux について実行し、macOS（標準の bash 3.2 を含む）は `main` への push でだけ実行します（PR では macOS を走らせません）。`scripts/hooks/` を変更したらローカルでも `make test-hooks` を実行してください。

## CI

| ワークフロー | 内容 |
|---|---|
| `ci.yml` | `check`: ローカル・hooks と同じ `make check` を実行する（editorconfig-checker / shellcheck はバージョン固定 + SHA256 検証で導入）。あわせて `make check-toolchain`・`make check-workflow-secrets`・`make check-fork-ci`（と各回帰テスト）も流す（`check-fork-ci` のために stable の Rust toolchain も導入する）。`rust-lint`: `make lint`・`make check-deps`・`make test-check-deps`・`make check-dom-reads`・`make test-check-dom-reads`（`rust-toolchain.toml` の版を rustup で導入し、導入された版を `scripts/ci-rust-toolchain.sh` で照合する）。`rust-test-part`: `make test`（`scripts/test.sh`）がネイティブのビルドと試験を兼ね、`FANDHE_TEST_PART` で crate を 2 組（`core`・`others`）に分けて 2 本の matrix で流す（組のログを artifact に残す）。`rust-test`: 2 組のログをまとめ、組のそろい・crate の重なりと取りこぼしの無さ・失敗 0 件を確かめ、版上げ PR の件数の照合を行う（`scripts/merge-rust-test-parts.sh`。`needs: rust-test-part`。チェック名 `rust build + test (--workspace)` は変えていない）。`rust-pack-checks`: 教材の関門（`make check-third-pack`・`make check-second-pack`・`make check-second-pack-repro` と各回帰テスト）を、PR の待ち時間を縮めるため `rust-test` と並べて流す（2026-11-30 に `rust-test` から分けた。差分による省略はしない）。Rust のジョブはキャッシュを使わない（効果を実測してから足す）。`changes`: 変更ファイルから、フックの回帰テストを macOS でも実行するかを決める（`scripts/ci-changes.sh`。PR でフック関連の変更が無ければ ubuntu のみ、push・判定不能時は macOS も含める）。`rust-test-part`・`rust-test`・`browser-test-shard`・`browser-test-results` も同じスクリプトを自分の step で呼び、変更が skip の対象（`.agents/`・`.claude/`〔`hooks/` と `settings*.json` を除く〕・`skills-lock.json`・ルートの `CLAUDE.md`・`AGENTS.md`。試験が読まないパス）だけの PR では、試験の本体（`make test`・`make test-browser`）とその出力を読む step（件数の照合・所要時間の集計・分割の結果の保存とまとめ）だけを省く。ジョブは success で報告され、必須チェックは変わらない。main への push・判定不能・symlink の変更は常に全体を流す（`make test-ci-changes` が判定を回帰テストする）。`pull_request` は main へ向けた PR だけで動く。`test-hooks`: フックスクリプト自体の回帰テスト（`make test-hooks`。常に実行する。runner は本 repo では org の軽量ランナー〔`gha-light-public`〕で、fork ではホステッドの `ubuntu-latest`。`changes`・`rust-test`・`browser-test-results`・`pr-title`・`ci-complete`・`main-red-notify.yml` の `notify` も同じ。式の形は `ci.yml` 冒頭のコメント）。`test-hooks-macos`: 同じテストの macOS 版（macos-latest。標準の bash 3.2 でも実行する）。`changes` の結果で不要な場合は macOS ランナーを起動せず、チェックは skipped として報告される。`browser-test-shard`: `make test-browser`（pass／fail 型の試験と `smoke-hello`）を同梱の Chromium で、`FANDHE_TEST_SHARD` の分割 4 本と `FANDHE_TEST_SOLO` の単独の 7 本の matrix に分けて流す（TASK-79。Node・Playwright の導入を含み、キャッシュは使わない。流した列と TAP を artifact に残す）。`browser-test-results`: 11 本の結果をまとめ、割り当てとの一致・取りこぼしの無さ・失敗 0 件を確かめ、版上げ PR の件数の照合を行う（`scripts/merge-browser-shards.sh`。`needs: browser-test-shard`）。`browser-test`: 教材固有の語の検査・choice-journey・`make test-build-web`・L2 の試験（miniserve は試験より前の step で固定版を取得し SHA256 を照合する）・WASM の大きさと増加の関門・初回表示の目安を、`browser-test-shard` と並べて流す。`pr-title`: PR タイトルを commit-msg フックと同じスクリプトで検証する（squash merge でコミット件名になるため）。`ci-complete`: 全ジョブ結果の集約（`test-hooks-macos` の skipped は、`changes` の結果と一致する場合だけ許容する） |
| `clean-room.yml` | まっさらなコンテナの試験（`make clean-room`）を週 1 回（`schedule`）と手動（`workflow_dispatch`）で流す（#2040）。`ubuntu-latest`、トップレベルの `permissions` は `{}`、ジョブは `contents: read` だけで、secret を参照しない。fork では skip される。ログを workflow artifact（保持 14 日）に残す。PR に報告されないため必須チェックには入れない |
| `mutations.yml` | 変異注入の検査（`scripts/check-mutations.sh`。D-114）を週 1 回（`schedule`。土曜 17:37 UTC）と手動（`workflow_dispatch`）で流す。crate ごと（core・contract・pack・web）の matrix で、各ジョブの定義は `crates/<crate>/tests/mutations/*.mutation`。`ubuntu-latest`、トップレベルの `permissions` は `{}`、ジョブは `contents: read` だけで、secret を参照しない。fork では skip される。記録の表を step summary と workflow artifact（保持 30 日）に残す。1 件の定義の誤りでその crate の実行は止まる（終了コード 2）。PR に報告されないため必須チェックには入れない |
| `release.yml` | 作成者向けの実行ファイル（`fandhe-pack`）のビルド（TASK-415 1/2）。`workflow_dispatch` だけで動き、トップレベルの `permissions` は `{}`、ジョブは `contents: read` だけ。fork では skip される。`macos-latest`（Apple シリコン）で `make build-pack-release` を流し、tar.gz と `.sha256` を workflow artifact（保持 14 日）に残す。Release は作らず、署名・公証もしない。署名の無い実行ファイルの起動の案内文は tar.gz に `README.txt` として同梱し（TASK-415 2/2）、Release はユーザーが公開前の確認の承認の後に手で draft として作る（`docs/publish-checks.md`）。PR に報告されないため必須チェックには入れない |
| `deploy.yml` | 配信の骨格（TASK-33）。`workflow_dispatch` だけで動き、`permissions: {}`。fork では skip される（`github.repository` が本 repo のときだけ動く）。中身は未実装で、実行すると失敗して止まる（TASK-121 で作る）。secret を参照するビルド・試験を `ci.yml` に置かないため、配信は PR の起点を持たない別ワークフローに分けている |
| `main-red-notify.yml` | main の CI（`ci.yml` の `CI`）が success 以外で終わったら Issue で知らせ、緑に戻ったら close する（Fandhe-AI/actions の `main-red-issue@latest`）。判定は main への push の最新の run で行い、新しい push に置き換えられた run は通知しない。`workflow_run`（`completed`・`branches: [main]`）だけで動き、トップレベルの `permissions` は `{}`、ジョブは `actions: read`・`contents: read`・`issues: write` だけ。checkout をせず、secret を参照しない。fork では skip される。`ci.yml` のジョブにせず別ワークフローにしている理由: action が `workflow_run` の起点を前提とする。`ci.yml` は `Fandhe-AI/*` の参照とジョブの書き込み権限を持てない（`check-fork-ci` の B3・C1。PR で動くワークフローに `issues: write` を置かない）。`ci.yml` のジョブは PR の HEAD に skipped として報告され、必須チェックと `ci-complete` の skipped の許容が増える。run の中のジョブは、取り消された run・置き換えられた run の結果を見届けられない。チェックは既定ブランチの commit にだけ付き PR に報告されないため、必須チェックには入れない |
| `ai-review.yml` | Fandhe-AI/actions の `ai-review-multi.yml`（codex・antigravity ほか）による PR 自動レビュー。必須チェックは集約ジョブ `ai-review / ai-review-gate` の 1 本だけで、provider ごとのチェックは必須に入れない。日次同期 PR（`chore/skills-update-`・`chore/submodule-update-`）は対象外 |
| `update-external.yml` | エージェントスキル（`skills-lock.json`）と submodule（`.gitmodules`）の日次自動追従 PR。secrets は org の `SUBMODULE_PAT` を使う（`SKILLS_PAT` 未登録時は共通側が `SUBMODULE_PAT` へフォールバック）。作成する PR には `dependencies` / `automated` ラベルが付く |

- `fandhe-frontend` の版上げ PR は、受け入れ確認 (1)〜(5) を CI で確かめます。判断・事前の PR・外れたときの対処は `docs/testing.md` の 6.6.2 にあります（TASK-363）
- `main` は ruleset `main-protection` で保護しています（2026-10-11 適用）。直接 push はできず、変更はすべて PR を経由します。
  マージ方式は squash のみで、必須チェックがすべて成功し、レビュースレッドがすべて解決済みであることが条件です（承認数は 0）
- ruleset の必須チェック（required status checks）には、PR の HEAD に報告される全チェック（`ci.yml` の全ジョブ・ai-review の集約ジョブ `ai-review / ai-review-gate`）を登録しています。ai-review の provider ごとのチェック（`ai-review / codex / *` 等）だけは必須に入れず、`implement-issue-tree` の `coveredChecks` で gate が代表するチェックとして宣言します。
  `implement-issue-tree` の自動マージは、必須に無いチェックが HEAD に 1 件でもある場合と、必須のチェックが HEAD に報告されない場合に辞退するためです。
  方針の詳細は `.claude/rules/github-actions.md` の「必須チェック」、ruleset・マージ設定の導入は `setup-repo-guards` スキルの手順に従います
- 2026-10-14 に、`rust lint (fmt + clippy + check-deps)` と `rust build + test (--workspace)` の 2 件（発行元は github-actions）を必須チェックに加え、合計 12 件にしました。`deploy.yml` の `deploy` は PR に報告されないため、必須に入れません。詳細は `.claude/rules/github-actions.md` の「必須チェック」です
- 2026-10-18 に、`browser test (Chromium)`（発行元は github-actions）を必須チェックに加え、合計 13 件にしました
- ブラウザ試験の分割（2026-11-30）で、`browser test (Chromium, shard 1/4)`〜`browser test (Chromium, shard 4/4)` の 4 件と `browser test results (Chromium)` の 1 件（発行元は github-actions）を足しました。必須チェックへの登録は、この変更のマージの直後の 2026-11-30 に行い、合計 18 件にしました（マージ前に足すと、古い `ci.yml` の open PR が「Expected」のまま残るため）。`browser test (Chromium)` の名前は変えていません
- 教材の関門の分離（2026-11-30）で、`rust pack checks (check-*-pack)` の 1 件（発行元は github-actions）を足しました。必須チェックへの登録は、この変更のマージの直後の 2026-11-30 に行い、合計 19 件にしました（マージ前に足すと、古い `ci.yml` の open PR が「Expected」のまま残るため）。`rust build + test (--workspace)` の名前は変えていません
- Rust の試験の分割（2026-11-30）で、`rust test (core)`・`rust test (others)` の 2 件（発行元は github-actions）を足しました。必須チェックへの登録は、この変更のマージの直後の 2026-11-30 に行い、合計 21 件にしました。`rust build + test (--workspace)` の名前は変えず、2 組の結果のまとめと件数の照合を受け持ちます
- ブラウザ試験の単独の本（2026-11-30）で、`browser test (Chromium, solo 1)`〜`browser test (Chromium, solo 5)` の 5 件（発行元は github-actions）を足しました。同じ `browser-test-shard` ジョブの matrix の行で、`ci-complete` の `needs` は変わりません。必須チェックへの登録は、この変更のマージの後、main の run で 5 件とも成功してから 2026-11-30 に行い、合計 26 件にしました（マージ前に足すと、古い `ci.yml` の open PR が「Expected」のまま残るため）。`browser test (Chromium, shard <k>/4)` の名前は変えていません
- `data-payload-tamper` の場面の 2 組への分割（2026-12-01。#2353）で、`browser test (Chromium, solo 6)`・`browser test (Chromium, solo 7)` の 2 件（発行元は github-actions）を足しました。同じ `browser-test-shard` ジョブの matrix の行で、`ci-complete` の `needs` は変わりません。必須チェックへの登録は、この変更のマージの後、main の run で 2 件とも成功してから 2026-12-01 に行い、合計 28 件にしました。既存の `solo 1`〜`solo 5` の名前は変えていません
- 条件付きのジョブは、ジョブ単位の `if:` で制御し、不要な場合もチェック自体は skipped として報告させます（例: `test-hooks-macos`）
- CI のジョブを追加・改名・削除したら、`ci-complete` の `needs` と ruleset の必須チェックを同じタイミングで更新します

### fork の CI

第三者が fork して secret を設定せずに CI を流しても、ビルドと試験が通る構成を保ちます。`make check-fork-ci` が、
次の 3 点（A〜C）を静的に検査します。教材 repo 向けの D は、`--pack-workflow` と `--engine-rev` を渡したときだけ動きます。YAML は Psych（ruby 標準）でノード木にし、Cargo の依存元は `cargo metadata --locked`、
`package-lock.json` は `jq`、`.gitmodules` は git 自身の設定パーサで復号し、字句ではなく復号した値で判定します。

- A: private な依存が 0 件で、submodule を取得しない
- B: `ci.yml` からの secret の参照が 0 件で、`uses` は許可した所有者の 40 桁 SHA 固定だけ
- C: `ci.yml` のトップレベルの `permissions` が読み取り専用で、配信（`deploy.yml`）と実行ファイルの配布（`release.yml`。C4）とまっさらなコンテナの試験（`clean-room.yml`。C5。`schedule` と `workflow_dispatch` だけで動き、secret を参照しない）と変異注入の検査（`mutations.yml`。C6。同じ規則）は別ワークフローに切り離され、fork では skip される
- D: 教材 repo の workflow が、固定したエンジンの版（`ENGINE_REV`。C-14）でエンジンを取得する。`ENGINE_REV` は 40 桁の小文字の 16 進を 1 行だけ持つ（D1）。workflow には、次の正準の 3 step で始まるジョブが 1 つ以上必要で（D2・D3）、4 番目以降の step は `actions/checkout`・`git` の語・エンジンの repo・`ENGINE_REV`・エンジンの置き場に触れてはならない（D4）

D の正準の 3 step は、次の 1 つだけです。形が外れたものは拒否します。

1. この repo の `actions/checkout`（40 桁 SHA 固定、`persist-credentials: false` だけを指定する）
2. `ENGINE_REV` を読んで出力する 1 行の step（`id` と `run: echo "rev=$(cat ENGINE_REV)" >> "$GITHUB_OUTPUT"` だけを持つ）
3. 2 の出力を `ref` にしたエンジンの `actions/checkout`（`repository`・`ref`・`path`・`persist-credentials: false` だけを指定する）

`git clone` や `cargo install --git` による取得は、正準に含めず一律に拒否します。シェルの意味は解釈せず、復号した値の許可リストで判定します。エンジンは教材 repo 自身のビルド定義（`Cargo.toml` の path 依存・Makefile）から使う前提です。

検査の限界は次のとおりです（2026-10-19 時点）。

- 自分たちが書く構成の誤りを防ぐための検査であり、悪意ある変更を防ぐ境界ではありません
- `run` の中のシェルの意味は解釈しません（`submodule` の語の有無だけを見ます。難読化・変数での組み立て・`eval` は見抜けません）
- `run` から呼ぶスクリプト（`scripts/*.sh`・`make` のターゲット）の中身は解釈しません
- runner・利用者の環境の設定（`~/.npmrc`・`$CARGO_HOME/config.toml`・global の git 設定）は対象外です
- D はエンジンに触れないジョブを検査しません。文字列を組み立てた URL・action の内部の動き・artifact の受け渡しも見抜けません。TMPL-9 で案 B を採る場合の作り直しは TASK-765 の範囲です
- A6（runner のラベル）は、本 repo の `ci.yml`（`--ci`）に限って、軽量の job 用の public 専用ランナーを、`${{ github.repository == 'Fandhe-AI/fandhe-workshop' && 'gha-light-public' || 'ubuntu-latest' }}` の式の形のときだけ許します（2026-12-10 承認。条件は Fandhe-AI/actions の `docs/runner-policy.md` §3）。fork・派生ではホステッドに落ちるため、fork の CI は待ち続けません。`gha-light-public` の直書きは許しません。job が軽量かどうかは確かめません。外部向けの雛形の `ci.yml`（`--template-ci`）は式の形も許しません
- 実際の fork での実行は行っていません。D は試験の見本でだけ確かめており、実際の教材 repo（TASK-36）への適用もしていません（D-29 の行わない確認。2026-10-19 時点）。第 2 教材の置き場所での確認（TASK-754）も、まっさらなコンテナでの実行と構成の静的な検査までで、fork での実行は行っていません（2026-11-03 時点）

## MCP サーバー

`.mcp.json` に、Claude Code のプロジェクト共有 MCP サーバーを定義しています。

| サーバー | 内容 |
|---|---|
| `playwright` | [Playwright MCP](https://github.com/microsoft/playwright-mcp)（`@playwright/mcp`、版は `.mcp.json` で固定）。エージェントがブラウザを操作して画面を確認する。`npx` で起動するため Node.js が必要 |

- ブラウザは Playwright の chromium を使います。未導入の場合は `npx -y playwright install chromium` などで導入します
- ブラウザのプロファイルは `_/playwright/profile`、スクリーンショット等の出力は `_/playwright/output` に置かれます（`_/` は git 管理外）
- 初回は Claude Code がプロジェクトの MCP サーバーを使うかどうかの承認を求めます

サーバーを追加する場合、API キー等は値を直接書かず `"${EXAMPLE_API_KEY:-}"` のように環境変数参照とし、実値は `.env`（direnv 経由）に置く。

## 環境変数

- 雛形は `.env.example`（キー名と空値・ダミー値のみ）、実値は `.env`（git 管理外）に置きます
- direnv を導入している場合、`.envrc` が `.env` をシェルへ読み込みます
- 個人用の追加設定は `.envrc.local`（git 管理外）に置けます

## 派生リポジトリでの拡張

1. **言語固有のコマンド**: `scripts/` に処理（例: `scripts/verify.sh`）を追加し、`Makefile` に 1 行で呼ぶターゲットと `## ` コメントを足し、`scripts/help.sh` の一覧も更新する（中身の無いターゲット `@true` 等は置かない）
2. **`make check` の拡張**: `scripts/check.sh` に fmt チェック・lint 等を追記する（自動修正は別ターゲットに分ける）
3. **hooks の追加**: `.claude/rules/git-hooks.md` の時間予算と判断手順に従う。staged 限定で 1 秒未満の検査のみ `lefthook.yml` に job を追加し（実体が長くなる場合は `scripts/hooks/` へ切り出す）、テスト・ビルド等は `ci.yml` にジョブを追加して `ci-complete` の `needs` と ruleset の必須チェックにも加える
4. **EditorConfig**: 言語ごとのセクション（例: `[*.rs] indent_size = 4`）を `.editorconfig` に追加する
5. **`.gitignore`**: ビルド成果物（`/target`・`/dist`・`node_modules/` 等）を追加する
6. **Rust の導入**: `.claude/rules/rust-build-profile.md` に従い、ルートの `Cargo.toml` に依存クレートの debuginfo を行番号のみにする dev プロファイルを入れ、README のセットアップ節に `cargo sweep` による `target/` の掃除手順を書く。ビルド設定（`[profile]`・`RUSTFLAGS`・`CARGO_PROFILE_*` 等）を変えるときは CI キャッシュのキーへの影響を確認する（`.claude/rules/github-actions.md` の「キャッシュ方針」）

## 貢献

貢献の流れは [CONTRIBUTING.md](./CONTRIBUTING.md)、用語は [用語集](./docs/glossary.md) を参照してください。
