# 開発用 Makefile。
#
# Make は scripts/*.sh を呼ぶだけの薄い入口であり、処理の定義は scripts/ 側にのみ置く
# （各レシピは 1 行の呼び出しに限定し、ここでチェック内容を二重定義しない）。
# Make を使わない場合の同等コマンドは scripts/help.sh を参照。
#
# GNU Make 3.81（macOS 標準）で動作確認済み。3.82+ 専用機能（.ONESHELL・.RECIPEPREFIX 等）は使わない。
#
# 変更時は .claude/rules/makefile.md に従う。
#
# 使い方: `make help`（既定ターゲット）でターゲット一覧を表示する。
# 一覧は下記の `## ` コメントから生成されるため、`## ` の無いターゲットは表示されない。
# ターゲットを追加・改名・削除したら scripts/help.sh も同じ変更で更新すること。
#
# Rust 向けの lint / fmt / test / check-deps / check-dom-reads / check-mutations と、web の wasm ビルド（build-web）、L2 の配布物の作成（build-l2）・更新（update-l2）、ワークフローの secret 参照の検査、ビルド・試験の経路の棚卸し（check-build-inventory。CI 未組み込み）、教材固有の語の検査（check-generic-words。CI の browser-test が流す）、公開前の社内固有の情報・認証情報の照合（check-internal-info。CI 未組み込み）、依存の棚卸し（inventory-deps。通信が要る。CI 未組み込み）、影響する Step の洗い出しの回帰テスト（test-upstream-impact。CI 未組み込み）を持つ。
# 中身の無いターゲット（`@true` 等）は呼び出し元が終了コードを信用してしまうため置かない。

.DEFAULT_GOAL := help

.PHONY: help install-skills test-install-skills test-ci-changes test-ci-ensure-apt-sources test-ime-composing-control test-lib-ime-control check-engine-zero-diff test-check-engine-zero-diff check-second-pack test-check-second-pack check-second-pack-repro test-check-second-pack-repro check-third-pack test-check-third-pack doctor setup check test-hooks lint fmt test check-deps test-check-deps check-license test-check-license check-no-egress check-no-egress-dist test-check-no-egress check-testdata test-check-testdata check-sibling-free test-check-sibling-free check-mutation-defs test-check-mutation-defs check-grep-pipe test-check-grep-pipe check-ignored-tests test-check-ignored-tests check-right-pane-suite test-check-right-pane-suite test-right-pane check-dom-reads test-check-dom-reads check-toolchain test-check-toolchain check-workflow-secrets test-check-workflow-secrets check-fork-ci test-check-fork-ci check-template-layout test-check-template-layout check-template-engine test-check-template-engine test-template-update test-template-add-pack build-template test-build-template test-template-subpath check-template-docs test-check-template-docs test-template-build-test build-web test-build-web build-l2 test-build-l2 update-l2 test-update-l2 test-l2-run check-delivery test-check-delivery serve test-serve test-browser test-browser-shards test-rust-test-parts test-build-pack-bin build-pack-release test-build-pack-release build-pack-preview test-build-pack-preview check-choice-journey test-check-choice-journey check-keyboard-playthrough test-check-keyboard-playthrough test-keydown-control test-chapter-key-control test-ime-sync-control check-mutations test-check-mutations check-wasm-size test-check-wasm-size measure-wasm-size test-measure-wasm-size measure measure-history-size measure-log-items measure-pack-check-time measure-first-paint-direct check-first-paint-direct measure-ir-memory test-measure-ir-memory test-measure test-measure-result clean-room test-clean-room check-build-inventory test-check-build-inventory check-generic-words test-check-generic-words test-browser-durations check-internal-info check-internal-info-secrets test-check-internal-info inventory-deps test-inventory-deps test-upstream-impact check-frontend-bump test-check-frontend-bump update-test-counts

# 説明文の開始桁を揃えるため、1 パス目で最長のターゲット名の幅を求め、2 パス目で出力する
# （同じファイルを 2 回読む）。幅を固定しないので、長い名前を足しても再びずれない。
help: ## このヘルプを表示する（Make 非依存の一覧: scripts/help.sh）
	@awk 'BEGIN {FS = ":.*## "} NR == FNR {if ($$0 ~ /^[a-zA-Z0-9_-]+:.*## / && length($$1) > w) w = length($$1); next} /^[a-zA-Z0-9_-]+:.*## / {printf "  \033[36mmake %-" w "s\033[0m %s\n", $$1, $$2}' $(firstword $(MAKEFILE_LIST)) $(firstword $(MAKEFILE_LIST))

doctor: ## 開発環境を診断する（読み取りのみ・何も導入しない）。直接: scripts/doctor.sh
	@scripts/doctor.sh

setup: ## Git hooks を有効化し .env を雛形から作成する（再実行可）。直接: scripts/setup.sh
	@scripts/setup.sh

check: ## editorconfig-checker + shellcheck + grep -q へのパイプが無いことの検査 + testdata の参照検査 + 変異の定義の静的検査 + clean-room の無視してよい試験の一覧の照合（ソースは変更しない）。直接: scripts/check.sh
	@scripts/check.sh

test-hooks: ## scripts/hooks/ のフックスクリプト自体の回帰テスト（bash + git のみ）。直接: scripts/hooks/test-hooks.sh
	@scripts/hooks/test-hooks.sh

lint: ## Rust の fmt check + clippy + web の wasm32 clippy + cargo doc（警告をエラー扱い。ソースは変更しない）。直接: scripts/lint.sh
	@scripts/lint.sh

fmt: ## Rust のソースを rustfmt で整形する（ソースを変更する）。直接: cargo fmt --all
	@cargo fmt --all

test: ## Rust の native 試験（web を含む全 crate）。直接: scripts/test.sh
	@scripts/test.sh

check-deps: ## crate 間の依存の向きを cargo metadata で検査する。直接: scripts/check-crate-deps.sh
	@scripts/check-crate-deps.sh

test-check-deps: ## 依存の向きの検査自体の回帰テスト。直接: scripts/test-check-crate-deps.sh
	@scripts/test-check-crate-deps.sh

check-license: ## 全 crate の license が MIT OR Apache-2.0 であることと、直下の 2 つのライセンスの本文を cargo metadata で検査する。直接: scripts/check-license.sh
	@scripts/check-license.sh

test-check-license: ## ライセンス表記の検査自体の回帰テスト。直接: scripts/test-check-license.sh
	@scripts/test-check-license.sh

check-no-egress: ## 依存（crate・web-sys の feature・npm）に通信・学習分析の手段が無いことと、初回に持たない機能（CLI の橋渡し・backend・提出・LLM）の crate が無いことを検査する（SAFE-16・EXT-1〜EXT-3）。直接: scripts/check-no-egress.sh deps
	@scripts/check-no-egress.sh deps

check-no-egress-dist: ## 配信物（dist/web。先に make build-web）に通信の手段と初回に持たない機能が無いことを検査する（SAFE-16・EXT-1〜EXT-3）。直接: scripts/check-no-egress.sh dist dist/web
	@scripts/check-no-egress.sh dist dist/web

test-check-no-egress: ## 通信の手段の検査自体の回帰テスト（ビルドなし）。直接: scripts/test-check-no-egress.sh
	@scripts/test-check-no-egress.sh

check-testdata: ## repo の外への相対参照が 0 件であることを検査する。直接: scripts/check-testdata-refs.sh
	@scripts/check-testdata-refs.sh

test-check-testdata: ## 参照の検査自体の回帰テスト。直接: scripts/test-check-testdata-refs.sh
	@scripts/test-check-testdata-refs.sh

check-sibling-free: ## 兄弟の 03-poc/prototype と docs/spec の中身が無いことを検査する（BUILD-14。spec 取得済みの手元では 1 になる）。直接: scripts/check-sibling-free.sh
	@scripts/check-sibling-free.sh

test-check-sibling-free: ## 兄弟なしの前提の検査自体の回帰テスト。直接: scripts/test-check-sibling-free.sh
	@scripts/test-check-sibling-free.sh

install-skills: ## デザイン系のスキル 6 件を固定した commit から取って .agents/skills に置く（通信する）。直接: scripts/install-skills.sh
	@scripts/install-skills.sh

test-install-skills: ## 上の取得スクリプト自体の回帰テスト（通信なし）。直接: scripts/test-install-skills.sh
	@scripts/test-install-skills.sh

test-ci-changes: ## CI の変更の判定（scripts/ci-changes.sh。macOS の要否と、試験の本体の step を省くか）自体の回帰テスト（見本の repo。通信なし）。直接: scripts/test-ci-changes.sh
	@scripts/test-ci-changes.sh

test-ci-ensure-apt-sources: ## CI の runner の空の apt の取得元の書き直し（scripts/ci-ensure-apt-sources.sh。#2610）自体の回帰テスト（偽のファイル。通信なし）。直接: scripts/test-ci-ensure-apt-sources.sh
	@scripts/test-ci-ensure-apt-sources.sh

check-mutation-defs: ## 変異の定義の find の一意性と expect-fail の名前の実在を静的に検査する（cargo 不要）。直接: scripts/check-mutation-defs.sh
	@scripts/check-mutation-defs.sh

test-check-mutation-defs: ## 上の静的検査自体の回帰テスト。直接: scripts/test-check-mutation-defs.sh
	@scripts/test-check-mutation-defs.sh

check-grep-pipe: ## シェルスクリプトに grep -q へのパイプが無いことを静的に検査する。直接: scripts/check-grep-pipe.sh
	@scripts/check-grep-pipe.sh

test-check-grep-pipe: ## 上の静的検査自体の回帰テスト。直接: scripts/test-check-grep-pipe.sh
	@scripts/test-check-grep-pipe.sh

check-ignored-tests: ## clean-room の無視してよい試験の一覧と #[ignore] の現物のずれを静的に検査する（cargo・docker 不要）。直接: scripts/check-ignored-tests.sh
	@scripts/check-ignored-tests.sh

test-check-ignored-tests: ## 上の静的検査自体の回帰テスト。直接: scripts/test-check-ignored-tests.sh
	@scripts/test-check-ignored-tests.sh

check-right-pane-suite: ## 右の画面の試験の束（tools/browser/suites/right-pane.txt）の定義を静的に検査する（cargo・node 不要）。直接: scripts/check-right-pane-suite.sh
	@scripts/check-right-pane-suite.sh

test-check-right-pane-suite: ## 上の静的検査自体の回帰テスト。直接: scripts/test-check-right-pane-suite.sh
	@scripts/test-check-right-pane-suite.sh

test-right-pane: ## 右の画面の試験の束だけを 1 つの回帰として流す（遅く、ブラウザを要し、CI・フックには入れない）。直接: scripts/test-right-pane.sh
	@scripts/test-right-pane.sh

check-dom-reads: ## web crate が DOM の値を読まないこと（例外は件数固定）を検査する。直接: tools/check-deps.sh
	@tools/check-deps.sh

test-check-dom-reads: ## DOM 読み取りの検査自体の回帰テスト。直接: scripts/test-check-dom-reads.sh
	@scripts/test-check-dom-reads.sh

check-frontend-bump: ## 版上げ PR の受け入れ確認 (4)(5) の関門（feature の明示と、版上げ PR で変えてはいけないファイル）を検査する。直接: scripts/check-frontend-bump.sh guard
	@scripts/check-frontend-bump.sh guard

test-check-frontend-bump: ## 版上げの受け入れ確認の関門自体の回帰テスト（模擬の版上げ）。直接: scripts/test-check-frontend-bump.sh
	@scripts/test-check-frontend-bump.sh

update-test-counts: ## 試験の件数の期待値（scripts/expected-test-counts.txt）を実測で書き直す（遅い。ブラウザ試験も流す）。直接: scripts/update-test-counts.sh
	@scripts/update-test-counts.sh

check-toolchain: ## 固定ファイルの版と docs/toolchain.md の一致（Rust は channel が stable であること）を検査する。直接: scripts/check-toolchain.sh
	@scripts/check-toolchain.sh

test-check-toolchain: ## ツールチェーンの一致の検査自体の回帰テスト。直接: scripts/test-check-toolchain.sh
	@scripts/test-check-toolchain.sh

check-workflow-secrets: ## ci.yml が secret を参照していないことを検査する。直接: scripts/check-workflow-secrets.sh
	@scripts/check-workflow-secrets.sh

test-check-workflow-secrets: ## secret 参照の検査自体の回帰テスト。直接: scripts/test-check-workflow-secrets.sh
	@scripts/test-check-workflow-secrets.sh

check-fork-ci: ## fork が secret 無しでも CI を通せる構成であることをパーサで検査する（A〜C。D は --pack-workflow 指定時のみ。ruby・jq・cargo が必要）。直接: scripts/check-fork-ci.sh
	@scripts/check-fork-ci.sh

test-check-fork-ci: ## fork CI 検査自体の回帰テスト。直接: scripts/test-check-fork-ci.sh
	@scripts/test-check-fork-ci.sh

check-template-layout: ## 雛形（template-workshop/）が構成の定義（docs/template-layout.md 版 2）に適合することの検査（ENGINE_REV の形・ジョブの分離・runner は check-fork-ci、道具の版は check-toolchain、外への参照は check-testdata-refs に任せる。ruby・python3・jq が必要。#1186）。直接: scripts/check-template-layout.sh [--template <dir>] [--dist <dir>]
	@scripts/check-template-layout.sh

test-check-template-layout: ## 上の検査自体の回帰テスト（崩した写し。CI の check）。直接: scripts/test-check-template-layout.sh
	@scripts/test-check-template-layout.sh

check-template-engine: ## 雛形の ENGINE_REV の commit のエンジンで fandhe-pack をビルドし、雛形の教材パックに validate・test を流す（packs/ は兄弟の無い一時ディレクトリの写しで流す。遅い。CI・フックには入れない。#1196）。直接: scripts/check-template-engine.sh [--template <dir>]
	@scripts/check-template-engine.sh

test-check-template-engine: ## 上の検査がビルドの前に止まる拒否と、偽の cargo で packs/ を写しで流すことの回帰テスト（ビルドなし。CI の check）
	@scripts/test-check-template-engine.sh

build-template: ## 雛形の ENGINE_REV のエンジンで packs/ の教材パックを compile し、サブパスの下に置ける成果物を dist/template-web に出す（遅い。#1190）。直接: scripts/build-template.sh [--template <dir>] [--out <dir>]
	@scripts/build-template.sh

test-build-template: ## 上のビルドがビルドの前に止まる拒否の回帰テスト（ビルドなし。CI の check）
	@scripts/test-build-template.sh

test-template-subpath: ## 雛形の成果物の資源が名前の違う 2 つのサブパスの下で解決し、直接リンクで章の開始点へ入れることのブラウザ試験（遅い。CI・フックには入れない。#1190・#1191）
	@scripts/test-template-subpath.sh

test-template-update: ## 雛形の更新手順（docs/template-update-procedure.md の 4 節）を見本の教材 repo で流す回帰テスト（ビルドなし。CI の check。#1207）
	@scripts/test-template-update.sh

test-template-add-pack: ## 雛形の写しの packs/ に教材 meeting-notes を足して ENGINE_REV のエンジンで validate・test し、教材の追加の窓でエンジンの差分が 0 行であることを確かめる（遅い。CI・フックには入れない。#1188）
	@scripts/test-template-add-pack.sh

check-template-docs: ## 雛形からエンジン repo へのリンクが ENGINE_REV の commit に固定され、雛形の Markdown のリンク切れが 0 件であることの検査（必須の資料のリンクが表に載ることは crates/pack/tests/template_readme_docs.rs が見る。ENGINE_REV の commit が手元に要る。CI の check。#1200）。直接: scripts/check-template-docs.sh [--template <dir>]
	@scripts/check-template-docs.sh

test-check-template-docs: ## 上の検査自体の回帰テスト（崩した写し。CI の check）
	@scripts/test-check-template-docs.sh

test-template-build-test: ## 雛形の CI の本体（template-workshop/.github/scripts/build-test.sh）が呼び出し元の cwd に依らず同じ結果になることと、引数・cargo の無い・教材パックの無いときの拒否の回帰テスト（偽の cargo。ビルドなし。#1197）
	@scripts/test-template-build-test.sh

build-web: ## web を wasm にビルドして dist/web に配る一式を作る（TEST_HOOKS=1 は試験用）。直接: tools/build-web.sh
	@tools/build-web.sh

test-build-web: ## build-web の受入基準（配信物に試験用の口が無い等）を実ビルドで検査する。直接: scripts/test-build-web.sh
	@scripts/test-build-web.sh

build-l2: ## L2 の配布物（zip）を作る。L2_SERVER に miniserve の実行ファイルが要る（先に make build-web。L2_PLATFORM=windows-x64 で Windows 向け）。直接: node tools/build-l2.mjs
	@node tools/build-l2.mjs

test-build-l2: ## build-l2 の回帰テスト（合成の配信物。ビルド・通信なし）。直接: scripts/test-build-l2.sh
	@scripts/test-build-l2.sh

update-l2: ## 既存の L2 の配布物の site/ だけを新しい配信物に差し替えた zip を作る（TASK-116）。L2_ZIP が要る（先に make build-web）。手順: docs/l2-update-procedure.md。直接: node tools/update-l2.mjs
	@node tools/update-l2.mjs

test-update-l2: ## update-l2 の回帰テスト（合成の配信物。ビルド・通信なし）。直接: scripts/test-update-l2.sh
	@scripts/test-update-l2.sh

test-l2-run: ## L2 の配布物を Rust のない模擬環境（PATH=/usr/bin:/bin）で展開・起動し、ブラウザで CH-0〜CH-1 を 3 回完走し、待ち受けが 127.0.0.1 だけで他のアドレスから拒否されること・起動とマウントの時間・L1 と L2 の 3 配信先 × 3 回の 9 回で観察・snapshot・history が一致すること（DLV-15）と、凍結した IR と組の固定の入力列での比較・履歴の ops に揺れる欄が無いこと（TASK-114 2/2）・L1 と L2 の 2 か所と別名 localhost のオリジンの分離（DLV-16。TASK-115）・update-l2 で更新した zip の模擬環境での起動（TASK-116）を確かめる（L2_SERVER 必須。遅く、CI の browser-test のみ）。直接: scripts/test-l2-run.sh
	@scripts/test-l2-run.sh

check-delivery: ## 配信物（dist/web。先に make build-web）に試験用の口が無いことを検査する。直接: tools/check-delivery.sh [--control <試験の設定の dist>] [<dist>]
	@tools/check-delivery.sh

test-check-delivery: ## 配信検査自体の回帰テスト（実ビルドを行うため遅い）。直接: scripts/test-check-delivery.sh
	@scripts/test-check-delivery.sh

serve: ## dist/web をサブパスの下で gzip つきで配る（引数は直接渡す）。直接: node tools/serve.mjs
	@node tools/serve.mjs

test-serve: ## 配信サーバ（tools/serve.mjs）の試験（node:test）。直接: scripts/test-serve.sh
	@scripts/test-serve.sh

check-generic-words: ## エンジンの crate のコードに教材固有の語（付録 A）が無いことを検査する（CI の browser-test が流す）。直接: node tools/check-generic-words.mjs
	@node tools/check-generic-words.mjs

check-second-pack: ## 第 2 教材の骨格の設定値・Step 群と模範解答・誤答の 8 場面の規則・誤入力と文面の確認（TASK-746 2/2）・IR のバイト一致・形式 B・学習目標（TASK-747）・使った拡張点の照合と掲示板教材の写しとの比較（TASK-753）・基準値・診断の試験（CI の rust-pack-checks が流す。cargo・jq・ruby が要る）。直接: scripts/check-second-pack.sh [--pack <dir>] [--board-pack <dir>] [--vocab-doc <path>]
	@scripts/check-second-pack.sh

test-check-second-pack: ## 上の試験自体の回帰テスト（変異を入れた写し。本物の fandhe-pack を使うためやや遅い。CI の rust-pack-checks が流す）。直接: scripts/test-check-second-pack.sh
	@scripts/test-check-second-pack.sh

check-engine-zero-diff: ## 第 2・第 3 教材の記録（docs/engine-zero-diff/*/record.txt の固定した commit と測った HEAD）を再現し、エンジン（crates/・Cargo.toml・Cargo.lock）の差分が 0 行であることを確かめる（TASK-752・#2038。CI 未組み込み。通信・cargo なし）。いまの rev は --head <rev> で明示。直接: scripts/check-engine-zero-diff.sh [--record <dir>] [--head <rev>]
	@scripts/check-engine-zero-diff.sh

test-check-engine-zero-diff: ## 上の検査自体の回帰テスト（見本の repo。CI の check）。直接: scripts/test-check-engine-zero-diff.sh
	@scripts/test-check-engine-zero-diff.sh

check-second-pack-repro: ## 公開の資料だけで作者が書いた第 2 教材の写し（docs/second-pack-repro）の validate・test・設定値・件数・IR のバイト一致の検査（TASK-413 1/2・2/2。CI の rust-pack-checks が流す。cargo が要る）。直接: scripts/check-second-pack-repro.sh [--pack <dir>]
	@scripts/check-second-pack-repro.sh

test-check-second-pack-repro: ## 上の検査自体の回帰テスト（変異を入れた写し。本物の fandhe-pack を使うためやや遅い）。直接: scripts/test-check-second-pack-repro.sh
	@scripts/test-check-second-pack-repro.sh

check-third-pack: ## 3 本目の教材（template-workshop/examples/task-breakdown）の validate の診断 0 件・test の全件合格・R-22／R-21 の 0 の検査（TASK-797。CI の rust-pack-checks。cargo が要る）。直接: scripts/check-third-pack.sh [--pack <dir>]
	@scripts/check-third-pack.sh

test-check-third-pack: ## 上の検査自体の回帰テスト（壊した写し。本物の fandhe-pack を使う。CI の rust-pack-checks）。直接: scripts/test-check-third-pack.sh
	@scripts/test-check-third-pack.sh

test-check-generic-words: ## 教材固有の語の検査自体の回帰テスト（node:test）。直接: scripts/test-check-generic-words.sh
	@scripts/test-check-generic-words.sh

test-browser-durations: ## ブラウザ試験の所要時間の集計の回帰テスト（node:test）。直接: scripts/test-browser-durations.sh
	@scripts/test-browser-durations.sh

# WORDS は環境変数 FANDHE_TERM_LIST としてシェルの値で渡す（Make の展開でコマンド文字列へ入れない）。private の spec repo の語の一覧のパス。空なら語の照合を黙って飛ばさず、tools 側が 2 で止める。
check-internal-info: ## 社内固有の語（WORDS=<一覧のパス>）と認証情報の形を照合する（CI 未組み込み）。直接: node tools/check-internal-info.mjs --list <file>
	@FANDHE_TERM_LIST="$$WORDS" node tools/check-internal-info.mjs

check-internal-info-secrets: ## 認証情報の形だけを照合する（語の照合は行わない。CI 未組み込み）。直接: node tools/check-internal-info.mjs --secrets-only
	@node tools/check-internal-info.mjs --secrets-only

test-check-internal-info: ## 公開前の照合自体の回帰テスト（node:test）。直接: scripts/test-check-internal-info.sh
	@scripts/test-check-internal-info.sh

test-browser: ## 共通ヘルパで最小の画面をサブパス配信し、対照の自己確認も行うブラウザ試験（Playwright）。直接: scripts/test-browser.sh
	@scripts/test-browser.sh

test-browser-shards: ## ブラウザ試験の分割の割り当てと分割の結果のまとめの回帰テスト（ビルドなし。CI の check）。直接: scripts/test-browser-shards.sh
	@scripts/test-browser-shards.sh

test-rust-test-parts: ## Rust の試験の分割（scripts/test.sh の FANDHE_TEST_PART）と分割の結果のまとめの回帰テスト（cargo の見本。ビルドなし。CI の check）。直接: scripts/test-rust-test-parts.sh
	@scripts/test-rust-test-parts.sh

test-build-pack-bin: ## fandhe-pack の前提バイナリの解決が CARGO_TARGET_DIR に追従することの回帰テスト（遅い）。直接: scripts/test-build-pack-bin.sh
	@scripts/test-build-pack-bin.sh

build-pack-release: ## fandhe-pack の配布用の実行ファイル（既定 aarch64-apple-darwin）をビルドし、検査・動的リンク先の検査（macOS は libSystem だけ）・煙試験・梱包（依存のライセンス文 THIRD-PARTY-LICENSES 同梱）・展開した配布物での validate・test・sha256 まで行う。直接: scripts/build-pack-release.sh
	@scripts/build-pack-release.sh

test-build-pack-release: ## 上の作成スクリプトの回帰テスト（偽の実行ファイル。ビルドなし）。直接: scripts/test-build-pack-release.sh
	@scripts/test-build-pack-release.sh

build-pack-preview: ## エンジンの配信物を同梱した fandhe-pack（preview が動くビルド）を作り、実行ファイルのパスを出す。直接: scripts/build-pack-preview.sh
	@scripts/build-pack-preview.sh

test-build-pack-preview: ## 上の作成スクリプトの回帰テスト（誤用の拒否。ビルドなし）。直接: scripts/test-build-pack-preview.sh
	@scripts/test-build-pack-preview.sh

check-choice-journey: ## 入力欄のない教材の完走の道具を設定ファイルで流す（既定は tools/browser/choice-journey/*.json 全件。1 本に絞る: CHOICE_JOURNEY_CONFIG=<path>。遅く、ブラウザを要する）。直接: scripts/check-choice-journey.sh [--config <file>]
	@scripts/check-choice-journey.sh $${CHOICE_JOURNEY_CONFIG:+--config "$${CHOICE_JOURNEY_CONFIG}"}

test-check-choice-journey: ## 上の入口の回帰テスト（誤用の拒否・偽の node。ビルドなし）。直接: scripts/test-check-choice-journey.sh
	@scripts/test-check-choice-journey.sh

check-keyboard-playthrough: ## 教材パックの通し 1 本をキーボードだけで画面に流す（PACK=<教材の dir> PLAYTHROUGH=<通しの ID> は必須。遅く、ブラウザを要する。TASK-92 2/2）。直接: scripts/check-keyboard-playthrough.sh <pack-dir> <id>
	@scripts/check-keyboard-playthrough.sh "$${PACK:?set PACK=<pack-dir>}" "$${PLAYTHROUGH:?set PLAYTHROUGH=<playthrough-id>}"

test-check-keyboard-playthrough: ## 上の入口の回帰テスト（誤用の拒否。ビルドなし）。直接: scripts/test-check-keyboard-playthrough.sh
	@scripts/test-check-keyboard-playthrough.sh

test-keydown-control: ## action-keydown を外した写しで keydown の試験が正しい理由で失敗することの対照（遅い）。直接: scripts/test-keydown-control.sh
	@scripts/test-keydown-control.sh

test-chapter-key-control: ## 鍵を修正前の固定の文字列にした写しで章の試験が正しい理由で失敗することの対照（遅い）。直接: scripts/test-chapter-key-control.sh
	@scripts/test-chapter-key-control.sh

test-ime-composing-control: ## 変換中の除外から Enter・Esc を外した写し（M1・M3）で ime-sentences を流し、M1 が誤送信の印つきで失敗し M3 が記録どおり生き残ることの対照（遅い）。直接: scripts/test-ime-composing-control.sh
	@scripts/test-ime-composing-control.sh

test-lib-ime-control: ## 上の対照の判定と定義の解決の回帰テスト（ビルドなし）。直接: scripts/test-lib-ime-control.sh
	@scripts/test-lib-ime-control.sh

test-ime-sync-control: ## 反映の変換中の除外を外した写しで IME の試験が正しい理由で失敗することの対照（遅い）。直接: scripts/test-ime-sync-control.sh
	@scripts/test-ime-sync-control.sh

check-mutations: ## 変異注入の検査（誤りを入れると対応する試験が失敗することの確認。遅い）。直接: scripts/check-mutations.sh
	@scripts/check-mutations.sh

test-check-mutations: ## 変異注入の検査自体の回帰テスト。直接: scripts/test-check-mutations.sh
	@scripts/test-check-mutations.sh

check-wasm-size: ## 配信する設定の WASM の gzip -9 が 1 MB 以下であることの関門（CI の browser-test。遅い）。直接: scripts/check-wasm-size.sh
	@scripts/check-wasm-size.sh

test-check-wasm-size: ## 大きさの関門自体の回帰テスト（ビルドなし）。直接: scripts/test-check-wasm-size.sh
	@scripts/test-check-wasm-size.sh

measure-wasm-size: ## WASM の gzip -9 の大きさを基点つきで測り JSON を出す。直接: tools/measure/wasm-size.sh
	@tools/measure/wasm-size.sh

test-measure-wasm-size: ## wasm-size の様式検証と実ビルドの回帰テスト（遅い）。直接: scripts/test-measure-wasm-size.sh
	@scripts/test-measure-wasm-size.sh

measure: ## 3 つの測定（WASM の gzip・初回表示・再描画）を基点つきで流し JSON を出す（遅い・要ブラウザ）。直接: tools/measure/all.sh
	@tools/measure/all.sh

measure-history-size: ## 2 周分の履歴の大きさと Changed の割合を基点つきで測り JSON を出す（TASK-216）。直接: tools/measure/history-size.sh
	@tools/measure/history-size.sh

measure-log-items: ## 2 周分の通しでの右のログの項目数（最大）を基点つきで測り JSON を出す（TASK-454）。直接: tools/measure/log-items.sh
	@tools/measure/log-items.sh

measure-pack-check-time: ## 合成した大きな教材パックで validate・test の時間を基点つきで測り JSON を出す（TASK-426）。直接: tools/measure/pack-check-time.sh
	@tools/measure/pack-check-time.sh

measure-ir-memory: ## 巨大な文字列の IR を開いたときの renderer の RSS の最大値と crash の件数を基点つきで測り JSON を出す（TASK-163）。直接: tools/measure/ir-memory.sh
	@tools/measure/ir-memory.sh

test-measure-ir-memory: ## 上の測定の様式と fail-closed の回帰テスト（速い・ビルドなし）。直接: scripts/test-measure-ir-memory.sh
	@scripts/test-measure-ir-memory.sh

measure-first-paint-direct: ## 初回表示（IR つきの直接リンクで操作できるまで）を基点つきで 10 回測り JSON を出す。3 秒超は終了コード 3（遅い・要ブラウザ。TASK-108）。直接: tools/measure/first-paint-direct.sh
	@tools/measure/first-paint-direct.sh

check-first-paint-direct: ## 初回表示の 3 秒の目安（超過は警告だけで 0。CI の browser-test。遅い・要ブラウザ。TASK-108 2/2）。直接: scripts/check-first-paint-direct.sh
	@scripts/check-first-paint-direct.sh

test-measure: ## 一括測定の様式検証と実行の回帰テスト（遅い・要ブラウザ）。直接: scripts/test-measure.sh
	@scripts/test-measure.sh

test-measure-result: ## 測定の結果の組み立てが jq 1.7 の文法でも通ることを確かめる（速い・ビルドなし）。直接: scripts/test-measure-result.sh
	@scripts/test-measure-result.sh

clean-room: ## まっさらなコンテナ（公開イメージ・認証情報なし）で cargo test を既定と --workspace で流して判定する（遅い・docker と通信が要る。PR の CI には入れない。clean-room.yml が週 1 回と手動で流す）。直接: tools/clean-room.sh
	@tools/clean-room.sh

test-clean-room: ## まっさらなコンテナの試験の判定自体の回帰テスト（docker なし。CI の check）。直接: scripts/test-clean-room.sh
	@scripts/test-clean-room.sh

check-build-inventory: ## ビルド・試験の経路の棚卸し（Cargo.lock の private な依存 0 件・secret らしい語の参照 0 件）。通信なし。CI 未組み込み。直接: scripts/check-build-inventory.sh
	@scripts/check-build-inventory.sh

test-check-build-inventory: ## 上の棚卸し検査自体の回帰テスト（見本の repo。CI の check）。直接: scripts/test-check-build-inventory.sh
	@scripts/test-check-build-inventory.sh

inventory-deps: ## Cargo.lock の依存の取り下げ・所有者の数を crates.io で調べる（通信が要り数分かかる。CI 未組み込み）。直接: node tools/inventory-deps.mjs
	@node tools/inventory-deps.mjs

test-inventory-deps: ## 依存の棚卸し自体の回帰テスト（node:test。通信なし）。直接: scripts/test-inventory-deps.sh
	@scripts/test-inventory-deps.sh

test-upstream-impact: ## 影響する Step の洗い出し道具の回帰テスト（node:test。通信なし）。道具は直接: node tools/upstream-impact.mjs --help
	@scripts/test-upstream-impact.sh
