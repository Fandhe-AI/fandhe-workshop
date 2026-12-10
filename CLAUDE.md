# CLAUDE.md

Claude Code がこのリポジトリで作業するときの要約。人向けの詳しい説明（セットアップ・コマンド・CI・MCP）は
`README.md` に置き、ここでは重複させない。

## Overview

fandhe-workshop は、体験型教材を作成・実行する汎用 OSS エンジンの実装リポジトリ（public）。
教材作成者が章・Step・入力条件・状態変化・完了条件・ヒントをデータとして書くと、ブラウザの中で、ターミナル風の
操作に応じて成果物が変わる教材として動くことを目指す。エンジンは特定の教材の知識を持たない。

- 開発基盤は `Fandhe-AI/template-dev` から作成した。現時点の中身は Make・シェルスクリプト・lefthook・GitHub Actions
- Cargo ワークスペース（4 crate）を導入済み。pack crate は読み込み層と `fandhe-pack validate <pack-dir>`・`compile <pack-dir> [--chapters <id>,...]`・`compare <pack-dir-a> <pack-dir-b>`・`metrics <pack-dir>`・`vocab <pack-dir>`・`preview <pack-dir>`（関門の後に 127.0.0.1 で配信して URL を出す。同梱は feature `embed-web`。TASK-429）・`test <pack-dir>`（枠・終了コード・PASS／FAIL の行・集計・R-22／R-21 の行・入った Step の実体の行。最終行は後続）を実装済みで、他は骨格中心（2026-10-15 時点）。Rust のコーディング規約は `coding-rust.md`。エンジンの実装・Rust 向けの builder Agent は、タスクに沿って追加する
- 仕様は private の submodule `docs/spec`（`Fandhe-AI/fandhe-workshop-spec`）。取得手順は README の「仕様」

## Repository Structure

```text
.
├── CLAUDE.md                 # 本ファイル
├── AGENTS.md                 # レビュー観点集（ai-review が PR の base コミットから読む。P0〜P3）
├── README.md                 # 人向けの説明（構成・セットアップ・コマンド・CI・MCP）
├── Cargo.toml / Cargo.lock   # Cargo ワークスペース（仮想 manifest）と固定した依存の版
├── crates/                   # contract / core / pack / web の 4 crate（pack は compile・compare・metrics・vocab・validate まで実装済み）
├── template-workshop/        # 雛形の置き場（ライセンス表記と、第 2 教材の例 examples/review-request/ の要件の記録と、第 3 教材の例 examples/task-breakdown/ のビュー確認の記録・確認用パックと本体の教材パック（8 Step。TASK-763）と、packs/minimal-pack/（docs/examples/minimal-pack/ の写し。TASK-770）と、雛形に教材を足す試験の教材 examples/meeting-notes/（3 Step。#1188）。LIC-2・TASK-130・TASK-742。構成の定義は docs/template-layout.md。TASK-769）
├── testdata/                 # 試験データ（spec repo の写し。出所は testdata/README.md。整形ツールの対象外）
├── rust-toolchain.toml       # Rust の channel（stable に追従。版は固定しない）・component・wasm32 ターゲット
├── package.json / package-lock.json / .npmrc  # Node・Playwright の版の固定（ブラウザ試験用）
├── docs/toolchain.md         # 固定した版と前提の一か所の正（Rust は stable に追従。check-toolchain が一致を検査）
├── docs/dependency-inventory.md # 依存の棚卸しの手順と日付つきの結果の記録（BUILD-25・D-58。実行は make inventory-deps）
├── docs/measurement.md       # 測定の結果の様式（基点の 4 項目と比較の規則。実行は make measure）
├── docs/testing.md           # 性質テストと変異注入の手順・記録の様式（変異の定義は crates/*/tests/mutations/）
├── Makefile                  # scripts/ を呼ぶだけの薄い入口（make help で一覧）
├── lefthook.yml              # Git hooks 定義（pre-commit / commit-msg）
├── tools/                    # spec が置き場を指定したスクリプト（build-web.sh・check-deps.sh・check-delivery.sh・clean-room.sh・serve.mjs・inventory-deps.mjs・upstream-impact.mjs・build-l2.mjs・update-l2.mjs・pack-release/（配布物に入れる案内文）・l2/・browser/・measure/。規約・shellcheck は scripts/ と同じ）
├── scripts/
│   ├── lib.sh                # 共有ヘルパー（require_cmd / reject_args / log）
│   ├── help.sh / doctor.sh / setup.sh / check.sh
│   ├── test-keydown-control.sh # action-keydown を外した対照の検査（make test-keydown-control）
│   ├── test-chapter-key-control.sh # 鍵を修正前の固定の文字列にした対照の検査（make test-chapter-key-control）
│   ├── test-ime-composing-control.sh # 変換中の除外から Enter・Esc を外した対照の検査（make test-ime-composing-control。M3 はブラウザで生き残る記録の再現。判定は lib-ime-control.sh、回帰テストは test-lib-ime-control.sh）
│   ├── test-ime-sync-control.sh # 反映の変換中の除外を外した対照の検査（make test-ime-sync-control）
│   ├── check-mutation-defs.sh # 変異の定義の find の一意性と expect-fail の名前の実在の静的検査（make check に含む。回帰テストは test-check-mutation-defs.sh。共有は lib-mutations.sh）
│   ├── check-ignored-tests.sh # clean-room の無視してよい試験の一覧（ALLOWED_IGNORED）と crates/ の #[ignore] の現物の照合（make check に含む。回帰テストは test-check-ignored-tests.sh。#2045）
│   ├── check-right-pane-suite.sh # 右の画面の試験の束（tools/browser/suites/right-pane.txt）の定義の静的検査（make check に含む。TERM の網羅・ファイルの実在・test-browser.sh に載っていること・件数の基準との整合（R8）。回帰テストは test-check-right-pane-suite.sh。実行は test-right-pane.sh。TASK-458 1/3）
│   ├── check-build-inventory.sh # Cargo.lock の private な依存 0 件と経路の secret らしい語 0 件の棚卸し検査（回帰テストは test-check-build-inventory.sh）
│   ├── check-no-egress.sh    # 依存と配信物に通信・学習分析の手段と初回に持たない機能（EXT-1〜EXT-3）が無いことの検査（deps・dist。回帰テストは test-check-no-egress.sh）
│   ├── check-license.sh      # 全 crate の license と直下の 2 つのライセンスの本文と雛形の表記の検査（回帰テストは test-check-license.sh）
│   ├── check-mutations.sh    # 変異注入の検査（回帰テストは test-check-mutations.sh）
│   ├── check-choice-journey.sh # 入力欄のない教材の完走の道具を設定ファイルで流す入口（回帰テストは test-check-choice-journey.sh。TASK-748）
│   ├── check-keyboard-playthrough.sh # 教材パックの通し 1 本をキーボードだけで配信する設定の画面に流す入口（回帰テストは test-check-keyboard-playthrough.sh。TASK-92 2/2）
│   ├── check-second-pack.sh  # 第 2 教材の骨格・validate・test の検査（CI の rust-pack-checks が流す。回帰テストは test-check-second-pack.sh。TASK-102）
│   ├── check-third-pack.sh   # 3 本目の教材の validate・test の検査（CI の rust-pack-checks が流す。回帰テストは test-check-third-pack.sh。TASK-797）
│   ├── install-skills.sh     # デザイン系のスキル 6 件を固定した commit から取って .agents/skills/ に置く（回帰テストは test-install-skills.sh。#2277）
│   ├── check-sibling-free.sh # 兄弟の 03-poc/prototype と docs/spec の中身が無いことの検査（回帰テストは test-check-sibling-free.sh）
│   ├── check-toolchain.sh    # 固定ファイルと docs/toolchain.md の版の一致（Rust は channel が stable であること）の検査（回帰テストは test-check-toolchain.sh）
│   ├── check-workflow-secrets.sh # ci.yml が secret を参照しないことの検査（回帰テストは test-check-workflow-secrets.sh）
│   ├── build-pack-preview.sh # エンジンの配信物を同梱した fandhe-pack（preview が URL を出すビルド。feature embed-web）の作成（回帰テストは test-build-pack-preview.sh。TASK-429 2/3）
│   ├── gen-third-party-licenses.sh # fandhe-pack の配布物の THIRD-PARTY-LICENSES を Cargo.lock から決定的に作る（許容外の license で失敗。回帰テストは test-build-pack-release.sh。LIC-9・#1957）
│   ├── build-pack-release.sh # fandhe-pack の配布用の実行ファイルのビルド・アーキテクチャの検査・動的リンク先の検査（macOS は libSystem だけ）・Rust の無い PATH での煙試験（validate・test・preview）・梱包・展開した配布物での validate・test・sha256（回帰テストは test-build-pack-release.sh。TASK-415・TASK-416）
│   ├── check-fork-ci.sh      # fork が secret 無しで CI を通せる構成か（A〜C）と教材 repo の ENGINE_REV の正準の形（D。指定時のみ）をパーサ復号で検査（回帰テストは test-check-fork-ci.sh。ruby・jq・cargo が必要）
│   ├── check-template-layout.sh # 雛形が構成の定義（docs/template-layout.md）に適合することの検査（判定の多くは check-fork-ci に任せる。回帰テストは test-check-template-layout.sh。#1186）
│   ├── test-template-add-pack.sh # 雛形の写しの packs/ に教材を足して validate・test し、エンジンの差分 0 行を確かめる（遅い。#1188）
│   ├── test-template-update.sh # 雛形の更新手順（docs/template-update-procedure.md の 4 節）を見本の教材 repo で流す回帰テスト（#1207）
│   ├── check-template-engine.sh # 雛形の ENGINE_REV のエンジンで雛形の教材パックをビルド・教材テストする（遅い。回帰テストは test-check-template-engine.sh。#1196）
│   ├── build-template.sh     # 雛形の ENGINE_REV のエンジンでサブパスの下に置ける成果物を出す（遅い。共有は lib-template-engine.sh。回帰テストは test-build-template.sh、サブパスの試験は test-template-subpath.sh。#1190）
│   ├── check-template-docs.sh # 雛形からエンジン repo へのリンクが ENGINE_REV に固定されていることと、雛形の Markdown のリンク切れ 0 件の検査（必須の資料のリンクが表に載ることは crates/pack/tests/template_readme_docs.rs。回帰テストは test-check-template-docs.sh。#1200）
│   ├── ci-rust-toolchain.sh  # CI で有効な Rust toolchain が docs/toolchain.md の channel（stable）であることの照合
│   ├── check-frontend-bump.sh # 版上げ PR の受け入れ確認 (1)〜(5) の関門（detect・guard・counts・wasm-gzip。回帰テストは test-check-frontend-bump.sh。期待値は expected-test-counts.txt、更新は update-test-counts.sh）
│   ├── check-wasm-size.sh    # 配信する設定の WASM の gzip -9 が 1 MB 以下であることの関門（回帰テストは test-check-wasm-size.sh）
│   ├── check-first-paint-direct.sh # 初回表示の 3 秒の目安（超過は警告だけ。回帰テストは test-measure-result.sh の (i)。TASK-108 2/2）
│   ├── ci-changes.sh         # CI の test-hooks-macos の実行要否（出力 test-hooks-os。2026-12-08 から読み手なし）と、rust-test-part・rust-test・browser-test-shard・browser-test-results の試験の本体の step を省くか（skip の対象だけの PR）の判定（回帰テストは test-ci-changes.sh）
│   ├── merge-rust-test-parts.sh # Rust の試験の分割（CI の rust-test-part）の組のログをまとめ、組のそろい・crate の重なりと取りこぼしの無さ・失敗 0 件を確かめる（CI の rust-test。回帰テストは test-rust-test-parts.sh）
│   ├── merge-browser-shards.sh # ブラウザ試験の分割（CI の browser-test-shard の分割の本と単独の本）の結果をまとめ、割り当てとの一致・取りこぼしの無さ・失敗 0 件を確かめて TAP をまとめる（CI の browser-test-results。回帰テストは test-browser-shards.sh）
│   ├── ci-install-wasm-bindgen.sh / ci-fetch-miniserve.sh # CI 専用の固定版の取得（再試行つき）と SHA256 の照合（wasm-bindgen CLI・L2 の試験の miniserve）
│   └── hooks/                # lefthook から呼ばれるフックの実体と回帰テスト
├── .github/workflows/
│   ├── ci.yml                # changes / check / rust-lint / rust-test-part（2 本）/ rust-test / rust-pack-checks / browser-test-shard（分割 4 本と単独の 7 本）/ browser-test-results / browser-test / test-hooks / test-hooks-macos / pr-title / ci-complete
│   ├── clean-room.yml        # まっさらなコンテナの試験（make clean-room）を週 1 回と手動で流す（schedule・workflow_dispatch のみ・permissions {}・fork では skip・PR の必須チェックに入れない。#2040）
│   ├── mutations.yml         # 変異注入の検査（make check-mutations）を crate ごと（core・contract・pack・web）に週 1 回と手動で流す（schedule・workflow_dispatch のみ・permissions {}・fork では skip・PR の必須チェックに入れない。D-114。fork CI の検査は `check-fork-ci.sh` の C6。#2135）
│   ├── release.yml           # 作成者向けの実行ファイル（fandhe-pack）のビルド（workflow_dispatch のみ・macos-latest・Apple シリコン・artifact に残す・fork では skip・Release は作らず人が承認の後に手で作る。TASK-415 1/2・2/2）
│   ├── deploy.yml            # 配信の骨格（workflow_dispatch のみ・permissions {}・fork では skip・未実装で失敗。TASK-121 で実装）
│   ├── main-red-notify.yml   # main の CI が赤になったら Issue で知らせ、緑に戻ったら close（workflow_run のみ・permissions {}・ジョブは actions/contents read と issues write・fork では skip・PR の必須チェックに入れない）
│   ├── ai-review.yml         # codex・antigravity ほかによる PR 自動レビュー（ai-review-multi.yml を呼ぶ）
│   └── update-external.yml   # スキル・submodule の日次追従 PR
├── .claude/
│   ├── agents/<category>/    # Sub-agents（research / implement / testing / quality / docs。specialists は designer-* 6 件の相談役で、上流の `init-claude-specialist` で生成した）
│   ├── rules/                # ルール（一部は paths で読み込み条件を限定）
│   ├── settings.json         # 共有設定（SessionStart hook）
│   ├── skills/               # .agents/skills/ への symlink
│   └── workflows/            # implement-issue-tree.js（スキル側の実体への symlink）
├── .agents/skills/           # スキルの実体（skills-lock.json で管理する外部取得物。designer-* 6 件は追跡外で、make install-skills が置く）
├── skills-lock.json
├── .mcp.json                 # プロジェクト共有 MCP サーバー（Playwright MCP）
├── CONTRIBUTING.md           # 貢献ガイド（人向けの入口）
├── docs/glossary.md          # 用語集（章・Step・IR・語彙など）
├── docs/architecture.md      # 実装 repo の構成設計（crate の境界・依存の向き・型の置き場。版つきの契約）
├── docs/vocabulary/          # 語彙の文書（vocabulary.md が固定の契約、README.md が作成者向けの索引）
├── docs/l2-update-procedure.md # L2 の配布物の更新手順（site/ の差し替え 1 操作・引き継ぐもの・検査・限界。版 2。TASK-116・#1932）
├── docs/template-update-procedure.md # 雛形の更新を教材 repo に差分で取り込む手順書（取り込む範囲・衝突・教材テスト・履歴の理由の見方。版 2。手順の本体は test-template-update.sh が流す。TASK-785）
├── docs/upstream-bump-procedure.md # 参照元の版を上げる手順書（洗い出し・教材テスト・公開前の人の確認と記録・生成物を無検証で公開しない。版 1。TASK-182 2/2）
├── docs/history-build-procedure.md # 履歴の保存とビルドの手順書（エンジンの版を上げる運用・残す組・別の版のビルドと確かめ方・記録の様式。版 1。TASK-183 1/2）
├── docs/extension-point-procedure.md # 拡張点の追加の手続き（固定→実装→公開・診断コード・IR の同一の確認。版 1。TASK-189）
├── docs/engine-api.md        # 公開 API の契約の文書（core の型の一覧・世代の表・宛先の形・机上の照合の記録）
├── docs/l2-windows.md        # Windows 向けの L2 の配布物の作成と起動の手順（版 1。TASK-198）
├── docs/cli-guide.md         # 作成者向けのコマンドの使い方と出力の読み方（版 2。TASK-412・TASK-415）
├── docs/engine-zero-diff/    # 第 2 教材（`review-request/`）と第 3 教材（`task-breakdown/`。TASK-763 3/3）の追加でエンジンの差分が 0 行だった記録（固定した commit・測った HEAD・数える範囲・SHA-256 の一覧・機械可読な `record.txt`。TASK-752。SECOND-1・SECOND-20）
├── docs/second-pack-repro/   # 公開の資料だけで別の作者が書いた第 2 教材の写しと要件・資料の SHA-256・基準値・不足の記録（TASK-413 1/2・2/2。AUTHOR-12）
├── docs/examples/            # 最小の教材パックの例 2 つ（validate 0 件・test 全件合格。MANIFEST.sha256 つき。TASK-412）
├── docs/diagnostics.md       # 診断コード（E-*）の一覧（版 21。TASK-195・TASK-58・TASK-59・TASK-400・TASK-62・TASK-64・TASK-70・TASK-71・TASK-420・TASK-796）
├── docs/cli.md               # CLI の外部仕様（fandhe-pack のコマンド・引数・使い方・終了コード・診断 1 行・最終行・出し先・`compile`・`metrics`・`vocab` の出力・`test` の PASS／FAIL の行と集計。版 16（`preview` の関門と診断時の終了を追加）。TASK-399・TASK-407・TASK-402・TASK-408・TASK-409・TASK-67・TASK-403・TASK-404・TASK-405）
├── docs/history-format.md    # 履歴の形式の文書（版 1。包みの 7 欄・4 軸の版・追記だけで増える列）
├── docs/catalog-format.md    # 教材カタログ（一覧の項目の宣言）の形の文書（版 2。欄 10 個・始めるリンクの規則。TASK-586）
├── docs/template-layout.md    # 雛形の構成の定義（版 2。ディレクトリ・ENGINE_REV・CI のジョブの分離・成果物の形。適合の検査は check-template-layout.sh。TASK-769）
├── docs/pack-authoring.md    # 教材の作成者向けの文書（版と履歴・主版を上げる条件・pack.vocab の規約）
├── docs/publish-checks.md    # 公開前の確認の記録（LIC-12。確かめた版・日付・確かめた人。TASK-139）
├── docs/manual-checks/       # 人の確認表と記録の様式（実 IME の試験文 30 文・貼り付け・Tab の出入り・VoiceOver。#992 の進め方。TASK-19）
├── docs/known-gaps.md        # 既知の不足（忠実さの限界）の記録（H-3・H-6〜H-8・AUTHOR-13 など）
├── docs/decisions/           # 決定記録（日付つきの決定・根拠・当時の代替案。1 決定 1 ファイル。索引は README.md）
├── docs/schema-format-b.md   # 構造定義（形式 B）の欄・型・必須と YAML の注意書き・機械可読のスキーマを提供しない旨（版 2。TASK-411・TASK-418）
├── docs/operation-profile.md # 操作プロファイルと外観で選べるもの・外観 4 値の定義（版 1。TASK-411）
├── docs/views.md             # ビュー 7 種・左エリアの絞り込み・「指す」入力の宛先（版 1。TASK-411）
├── docs/spec/                # 仕様（private submodule。update = none）
└── _/                        # スキルが使うローカル状態（git 管理外。_/local-plans/ 等）
```

## コマンド

| コマンド | 内容 |
|---|---|
| `make help` | ターゲット一覧 |
| `make doctor` | 開発環境の診断（読み取りのみ） |
| `make setup` | Git hooks の有効化と `.env` の作成（再実行可） |
| `make check` | editorconfig-checker + shellcheck + testdata の参照検査 + 変異の定義の静的検査 + clean-room の無視してよい試験の一覧の照合 + 右の画面の試験の束の定義の検査（ソースは変更しない） |
| `make test-hooks` | `scripts/hooks/` の回帰テスト |
| `make lint` | Rust の fmt check + clippy + web の wasm32 clippy + cargo doc（警告をエラー扱い。ソースは変更しない） |
| `make fmt` | Rust の整形（ソースを変更する） |
| `make test` | Rust の native 試験（web を含む全 crate。CI は `FANDHE_TEST_PART` で 2 組に分けて流す） |
| `make check-deps` | crate 間の依存の向きの検査（`cargo metadata` + jq） |
| `make test-check-deps` | 依存の向きの検査自体の回帰テスト |
| `make check-license` | 全 crate の `license` が `MIT OR Apache-2.0` で、直下に `LICENSE-MIT`・`LICENSE-APACHE` があり、`template-workshop/` に同じ本文の写しと表記があることの検査（`cargo metadata` + jq。LIC-1・TASK-129、LIC-2・TASK-130） |
| `make test-check-license` | ライセンス表記の検査自体の回帰テスト |
| `make check-no-egress` | 依存（crate・wasm32 の web-sys の feature・npm）に通信・学習分析の手段が無いことの検査（SAFE-16・EXT-1〜EXT-3。TASK-153。CI の rust-lint が流す） |
| `make check-no-egress-dist` | 配信物（`dist/web`。先に `make build-web`）に通信の手段が無いことの検査（`make test-build-web` が実ビルドにも流す） |
| `make test-check-no-egress` | 上の検査自体の回帰テスト（ビルドなし） |
| `make check-testdata` | repo の外への相対参照が 0 件であることの検査 |
| `make test-check-testdata` | 参照の検査自体の回帰テスト |
| `make check-sibling-free` | 兄弟の `03-poc/`・`prototype/` と `docs/spec` の中身が無いことの検査（BUILD-14。CI の `rust-test-part`・`rust-pack-checks`・`browser-test-shard`・`browser-test` が試験の前に流す。spec 取得済みの手元では 1 になる） |
| `make test-check-sibling-free` | 上の検査自体の回帰テスト（CI の `check` ジョブが流す） |
| `make install-skills` | デザイン系のスペシャリストスキル 6 件を固定した commit から取り、`skills-lock.json` の `computedHash` と照合して `.agents/skills/` に置く（`scripts/install-skills.sh`。通信する。#2277） |
| `make test-install-skills` | 上の取得スクリプト自体の回帰テスト（偽の取得元。通信なし。CI の `check` ジョブが流す） |
| `make test-ci-changes` | CI の変更の判定（`scripts/ci-changes.sh`）自体の回帰テスト（見本の repo。通信なし。CI の `check` ジョブが流す） |
| `make check-mutation-defs` | 変異の定義の `find` の一意性と `expect-fail` の名前の実在の静的検査（`make check` に含む。cargo 不要） |
| `make test-check-mutation-defs` | 上の静的検査自体の回帰テスト |
| `make check-ignored-tests` | clean-room の無視してよい試験の一覧（`tools/clean-room.sh` の `ALLOWED_IGNORED`）と `crates/` の `#[ignore]` の現物のずれの静的検査（`make check` に含む。cargo・docker 不要。#2045） |
| `make test-check-ignored-tests` | 上の静的検査自体の回帰テスト |
| `make check-right-pane-suite` | 右の画面の試験の束（`tools/browser/suites/right-pane.txt`）の定義の静的検査（`make check` に含む。cargo・node 不要。TASK-458） |
| `make test-check-right-pane-suite` | 上の静的検査自体の回帰テスト（CI の `check` ジョブが流す） |
| `make test-right-pane` | 右の画面の試験の束（TERM-1〜TERM-14・TERM-23 の画面の試験 11 件と部品の自己確認 4 件）だけを 1 つの回帰として流す（遅く、ブラウザを要し、CI・フックには入れない。件数の基準は `tools/browser/suites/right-pane-baseline.txt`（194 件。`docs/testing.md` 5.514）。置き換えの前後の比較は 5.515。定義は 5.513） |
| `make check-dom-reads` | web crate が DOM の値を読まないことの検査（`tools/check-deps.sh`。例外は件数固定。crate 間の依存は `make check-deps`） |
| `make test-check-dom-reads` | DOM 読み取りの検査自体の回帰テスト |
| `make check-frontend-bump` | 版上げ PR の受け入れ確認 (4)(5) の関門（feature の明示と、版上げ PR で変えてはいけないファイル。(2) の件数の照合は CI の rust-test・browser-test が、(3) の WASM の gzip +10% の判定は browser-test の wasm-gzip が行う） |
| `make test-check-frontend-bump` | 上の関門自体の回帰テスト（模擬の版上げ） |
| `make check-wasm-size` | 配信する設定の WASM の `gzip -9` が 1 MB（1,048,576 bytes）以下であることの関門（TASK-78 2/2。CI の `browser-test` が `SKIP_WASM_OPT=1` で流す。基点つきの値をログに残す。DLV-4 の `wasm-opt` 適用後の判定は `scripts/check-wasm-size.sh --require-wasm-opt` を手元で直接実行。TASK-107 2/2。遅い） |
| `make test-check-wasm-size` | 上の関門自体の回帰テスト（ビルドなし） |
| `make update-test-counts` | 試験の件数の期待値（`scripts/expected-test-counts.txt`）を実測で書き直す（遅い。ブラウザ試験も流す） |
| `make build-l2` | L2 の配布物（zip）を作る（`tools/build-l2.mjs`。`L2_SERVER` に miniserve が要る。zip の最上位に miniserve のライセンス文と告知を同梱する（TASK-137）。固定値は `tools/l2/miniserve.sha256`。`L2_PLATFORM=windows-x64` で Windows 向け（`docs/l2-windows.md`）） |
| `make test-build-l2` | 上の作成スクリプトの回帰テスト（合成の配信物。ビルドなし。CI の `browser-test` が流す） |
| `make update-l2` | 既存の L2 の配布物（`L2_ZIP`）の `site/` だけを新しい配信物に差し替えた zip を作る（`tools/update-l2.mjs`。`site/` 以外は引き継ぐ。Windows 向けの zip も扱う。TASK-116・#1932。手順は `docs/l2-update-procedure.md`） |
| `make test-update-l2` | 上の更新スクリプトの回帰テスト（合成の配信物。ビルドなし。CI の `browser-test` が流す） |
| `make test-l2-run` | L2 の配布物を Rust のない模擬環境（`PATH=/usr/bin:/bin`）で展開・起動し、ブラウザで CH-0〜CH-1 を 3 回完走し、待ち受けが 127.0.0.1 だけで他のアドレスから拒否されること・起動とマウントの時間の記録・L1（サブパス 2 名）と L2 の 3 配信先 × 3 回の 9 回で操作ごとの観察・`snapshot.json`・`history.json` がバイト単位で一致することの試験（`l1-l2-match`。DLV-15）と、凍結した IR と組の固定の入力列での比較・履歴の `ops` に揺れる欄が無いことの試験（`l1-l2-fixed`。TASK-114 2/2）と、同じ browser context で L1・L2 の 2 か所・別名 `localhost` の 3 サーバを同時に起動したオリジンの分離（保存が互いに見えず L1 の状態が残る）の試験（`l1-l2-origins`。DLV-16）も行う（`L2_SERVER` 必須。遅く、`make test-browser` には入れない。CI の `browser-test` が miniserve を固定値で照合してから流す。TASK-112 2/2・TASK-113・TASK-114 1/2・2/2・TASK-115。`docs/testing.md` 5.239・5.241b・5.242・5.245b・5.357） |
| `make serve` | `dist/web` をサブパスの下で gzip つきで配る（`tools/serve.mjs`） |
| `make test-serve` | 配信サーバの試験（`node:test`） |
| `make test-browser` | 前段で `fandhe-pack` の debug ビルドを行い `FANDHE_PACK_BIN` で渡す（TASK-91）。ブラウザ試験の共通ヘルパ（`tools/browser/`）・最小の画面・サブパス配信の構成要素と相対パスの参照の検査（delivery-subpath。DLV-1・DLV-2。TASK-106 1/3。取得資源が構成要素だけであること）・章への直接リンク 10 件のサブパス配信の試験（delivery-direct-links。DLV-1。TASK-106 2/3。query の 1 形で取得資源が構成要素だけ・警告 0 件）・配信する設定に開始点 10 件の IR を置いて直接リンク 10 件を開き、CSP の違反・CSP の警告・ページ内エラー・外部通信が 0 件で開始点の Step まで WASM が動き、CSP なしと要求の種類が一致し、`'wasm-unsafe-eval'` を外した写しでは mount が error になる試験（direct-link-csp。DLV-11。TASK-111 2/2。`docs/testing.md` 5.410）・名前の違うサブパス 2 か所とルート配信の検査（delivery-bases。DLV-2。TASK-106 3/3。同じ成果物で同じ判定が通りルート絶対・サブパス名固定の参照を対照で検出）・`.wasm` が `application/wasm`・gzip で届き MIME の警告 0 件・`instantiateStreaming` の成功とマウントを、誤った MIME の対照つきで確かめる試験（wasm-mime。DLV-3。TASK-107 1/2。`docs/testing.md` 5.354）・幅 1280px と 960px で成果物と操作の 2 領域が横に並び tablist が隠れ 959px では隠れない試験（shell-columns。SHELL-1。TASK-517 1/2。上に題、左に結果、右に入力の配置と、文字 200% で重なり・はみ出しが無いことと、幅 960px 未満の 1 列の配置も見る。#2365。`docs/testing.md` 5.592・5.593）・画面の枠の上部に「練習用」が全 Step・全幅・通知中・再読み込みの後も 1 個見えアクセシビリティツリーにも出る試験（shell-mock。SHELL-6・D-72。TASK-523。`docs/testing.md` 5.241）・`body: shown` の文書ビューの本文の限界（`body` 省略・`hidden`・`fixture` なし・文書以外のビューで区画 0 件、`.txt` は `pre > code`、`replace` の前後の印 0 件）を負の対照つきで固定する試験（doc-body-limits。ART-18。TASK-489 2/2。`docs/testing.md` 5.300。長い行の `pre`・表が行とページを横にはみ出させない観察と負の対照を含む。#2092。5.478）・app-demo-login（模擬ログインのデータで、アプリのデモ (a)・(b) のパスワード欄と文言が 0 件。名前の行を指すだけで進む。データと DOM の負の対照つき。ART-24。TASK-492。`docs/testing.md` 5.301）・view-scale（再描画の速さの測定が使う規模のデータの写しが generate.mjs の出力と一致し、12 組の前・後の項目数が期待値と一致し、測定のページ内の関数が 24 組で通る。測定は `tools/measure/view-redraw.sh`（束に入れない）。ART-4。TASK-485 1/3。`docs/testing.md` 5.316）・product-redraw（本体の画面で `?fixture=artifact-redraw-<n>` の固定データが件数どおりの指せる行を出し、再描画の測定のページ内の関数が 7 組で通る。測定は `tools/measure/product-redraw.sh`（束に入れない）。ART-26。TASK-485 2/3。`docs/testing.md` 5.318。形つきの固定データ `?fixture=artifact-redraw-shaped-<種類>-<件数>` は hunk・dir と file・入れ子・文書の本文などの行で件数・指せる行・形を確かめ、測り直しは `tools/measure/product-redraw-shaped.sh`。カード・チェックの行の種類と状態のバッジの文字の検査・文書の全行に本文を付けた参考の変種 `-document-200-body_all` は判定に入れず、形つきの CPU 4 倍の記録は `tools/measure/product-redraw-shaped-cpu4x.sh`。#2074・#2127。5.472・5.506）・上部に教材名と「章の ID　Step M / K」が出て Step を進めると M が 1 増え再読み込み・書き出し→読み込みの後も復元した位置が出る試験（shell-position。SHELL-8・D-72。TASK-524。`docs/testing.md` 5.242）・上部の保存とメニューの復帰のボタンの click だけで、保存 → 先へ進む → 復帰の後に左の成果物と右の位置が保存の時点に戻り、書き換えた payload が状態を変えない試験（checkpoint-restore。SHELL-13。TASK-529 1/2。`docs/testing.md` 5.266）・メニューのチェックポイントの一覧の各項目に保存の時点の章と Step の位置が出て、再読み込みの前後と書き出し→別のオリジンでの読み込みの前後で一覧が一致し、読み込んだ側で復帰できる試験（checkpoint-list。SHELL-13。TASK-529 2/2。`docs/testing.md` 5.267）・上部の「ヒントを開く」の click・キーで開いた段が 1 段ずつ出て文面が IR と一致し Step を移ると消える試験（hint-open。SHELL-14。TASK-530 1/2。`docs/testing.md` 5.392）・Step の題・do・本文が構造を保って出て、20 Step の DOM が IR と一致し親の要素が残る試験（step-body。SHELL-7。TASK-525 1/2。`docs/testing.md` 5.265）・`pack.left_pane` の 6 通り（`world_list` 2 値 × `view_tabs` 3 値）でボタン・選択の親の `hidden`・一覧の項目数が設定どおりになり、宣言外の選択が `declared`・`hidden` で無視され、Step の移動で先頭のビューに戻り、`views` を宣言しない Step では `view_tabs` の値ごとに規則どおりの既定のビューが出る試験（left-pane。PACK-22・ART-25。TASK-481 1/2・TASK-496。`docs/testing.md` 5.302・5.595）・4 つの外観で変化の印の記号と文字が残り見えていることを、`data-theme` つきの要素に置いた代役の部品と製品の画面で確かめ、印を隠す規則を足す負の対照を含む試験（theme-marks。PACK-21。TASK-481 2/2。`docs/testing.md` 5.303）・文字と背景のコントラスト比を `getComputedStyle` から計算し、左のビューの変種 (b) × 外観 4 値と CH-0〜CH-3 の 20 Step・枠の通知で WCAG 2.2 の AA を満たし、組が色の組の一覧に載り、`<style>`・`style` 属性が 0 件である試験（contrast。計算器の自己確認つき。A11Y-24・ART-20。TASK-390・TASK-490。`docs/testing.md` 5.551）・doc-body（文書ビューで `body: shown` の教材の承認のたびに行の練習データの本文が出て同じ行のまま替わり、`body` を外した対照では出ない。CSP あり・なしで計数 0。ART-18。TASK-489 1/2。`docs/testing.md` 5.299）・形式 B の試験用教材を `compile` し、その出力を `IR_FILE` に渡した配信する設定の画面をサブパスの下で配り、DOM だけの観察で CH-0〜CH-3 の 20 Step を最後まで通して、各章の最初の Step に「いまやること」と本文が出て配信元以外への通信・ページ内エラーが 0 件の試験（author-preview。AUTHOR-21。TASK-427 1/2。`docs/testing.md` 5.292。章の開始点への直接リンクは同じ試験の E。TASK-427 2/2。5.298）・choice-journey（入力欄のない教材 `docs/examples/choice-only-pack` を実クリックで完走させ、`data-theme`・文字の大きさ・行間・行の数・入力の領域などの画面の値と通信・エラーの件数を測る道具 `tools/browser/choice-journey.mjs` の試験。そのままの例は画面が開始点の `effects` を適用せず `world_list: hidden` で行も無いため最後の Step で止まり、完走は派生版で確かめる。SECOND-4・SECOND-7。TASK-748 1/2。`docs/testing.md` 5.436）・preview-command（`fandhe-pack preview` の URL を開き、診断ありで配られず 1 で終わること・20 Step の通し・文章を直して実行し直すと新しい URL の画面に直した文が出ることを、同梱つきの実行ファイル（`FANDHE_PACK_PREVIEW_BIN`）で確かめる試験。CSP ありだけ。AUTHOR-22。TASK-429 3/3。`docs/testing.md` 5.428）・query-inert（配信する設定を試験用クエリ 7 種で開いても画面・取得資源・保存先・再読み込みの後がクエリなしと一致する試験。CSP あり・なし。SHELL-35。TASK-547 2/3。`docs/testing.md` 5.405）・delivery-ports（配信する設定の CH-0〜CH-3 の 20 Step の入った直後・確認待ちの全時点で、移動ボタン・隠し要素 4 種・試験用の口が 0 件で、試験用クエリ 7 種を付けた通しがクエリなしと一致し、試験の設定の対照では口がある。配信物の観察を `tools/check-delivery.sh` の項目ごとの合否と突き合わせる。wasm-opt 未適用では `debug_` のバイトの項目だけが FAIL。SHELL-35。TASK-547 3/3。`docs/testing.md` 5.407）・dev-leftovers（配信する設定の 20 Step の全時点で「Hello」の文字が無く、受け付けた入力の数の欄 3 つが `hidden` で見えず読み上げに出ず数字のまま。`hidden` を外す・Hello を差し込む負の対照つき。SHELL-35。#2081。`docs/testing.md` 5.475）・left-row-layout（実教材の通しの全時点で、文書の行の題・状態が幅 1280px・960px・800px・360px で語の途中で折れず補足が同じ行の列になり、長い題・状態でもはみ出さず、カードの先頭に黒丸だけの行が出ず印の無い行の空の印の行が無い。規則を 1 つずつ外す負の対照つき。#2087。`docs/testing.md` 5.476）・版つき URL の試験（versioned-url。1 つの配信元に `/repo/`（最新版）・`/repo/v1/`（旧版の写し）・`/repo-v1/`（対照）を並べ、旧版で進めた履歴を最新版は表示だけで開いて保存先を変えず、最新版の復習画面のリンクで旧版に移ると続きが出て旧版の教材の版のまま保存され、先頭区間が違う形では履歴が見えない。旧版の写しを消すとリンクは 404 で、表示だけのまま案内が出る。VER-9・VER-10・DLV-26・REVIEW-8。TASK-178 1/2・#1114・#1115。`docs/testing.md` 5.379・5.604・5.606）・delivery-keys（同じオリジンの `/alpha/`・`/beta/`・根で同じ教材を開いても履歴が混ざらず、戻ると各配信先の続きが出て、保存の鍵の形が変わらない。SAVE-15。#925。`docs/testing.md` 5.580）・shell-narrow（幅 360px で枠の部品が欠けず、24px 未満の操作対象が 0 件。SHELL-3。TASK-518 1/2。`docs/testing.md` 5.498）・top-bar-fold（幅 1280px・360px で「…」のメニューに復習・履歴・OS の選択・チェックポイントの一覧が並び、Esc と外側のクリックで閉じ、書き出し・読み込みが閉じた折りたたみの中にあり、「最初からやり直す」（削除）は畳みの外の直後に見えて、ヒントの数とボタンの文字の縦がそろい、360px で Step に入っても画面が動かず題が見える。#2293・#2294。`docs/testing.md` 5.556）・right-pane-order（右の区画が入力と送信・結果（状態とログ）の 2 群の順に並び、停止と早送りが処理中だけ見えて Tab が送信 → 停止 → 早送りの順に届き、終わって消えるボタンにフォーカスがあれば入力欄へ移り、キーの説明が 1 キー 1 項目の一覧で貼り付けの案内が 1 か所だけ。見えているボタンのうち送信だけが塗りの主の操作の見た目で、焦点の輪が黒で見える。#2295・#2297・#2296・#2365。`docs/testing.md` 5.557・5.558・5.585）・step-done（章の途中の達成で「完了」と「次へ」が出て、「次へ」で次の Step の本文へ移り、フォーカスが右の主操作へ移る。#2365。`docs/testing.md` 5.587）・shell-narrow-ch1（幅 320・360・959・960・1280px × `prefers-reduced-motion` 2 通りで CH-1 を `s-1-1` から模範解答で通し、模範解答の対象 21 個が Playwright の 3 秒上限・再試行なしのクリック（入力欄は trial）で通り、横スクロールと 24px 未満の操作対象が 0 件。320px は 2026-11-30 の決定で範囲に入れた。SHELL-3・SHELL-4・A11Y-4。TASK-518 2/2・TASK-368 2/2・TASK-519・TASK-521。`docs/testing.md` 5.532・5.553・5.554・5.572）・axe-1280（配信する設定の CH-0〜CH-3 の形の 20 Step を幅 1280px で通し、46 回の axe-core 4.11.0 の検査で違反が全影響度で 0 件。`color-contrast` の incomplete は合否に使わない。道具の自己確認つき。A11Y-1。TASK-367 1/2。`docs/testing.md` 5.555。同じ 46 回の結果から左のエリアの項目を取り出し、アプリのデモを含む 7 種のビューで tablist の誤り・24px 未満の操作対象・重大と深刻が 0 件。360px も同じ。ART-10。TASK-483。5.560）・axe-360（同じ 46 の時点を幅 360px で通し、各時点で「入力」「結果」の両ペインを検査して違反が全影響度で 0 件。隠れたペインを見落とさない自己確認つき。A11Y-2。TASK-367 2/2。`docs/testing.md` 5.559）・幅 959px と 360px で tablist の切り替え（クリック・矢印・Home・End・Esc がちょうど 1 回）と境目を確かめる試験（shell-tabs。SHELL-1・A11Y-5。TASK-517 2/2）・959px・960px の冷えた起動と両方向の境目・tablist と tab の名前と AX ツリーの形・Tab で辿り着く／960px で届かない・中身のある画面でのキー切り替えとキーボードだけの CH-1・検出器の対照の試験（shell-boundary。A11Y-5。TASK-369。`docs/testing.md` 5.304）・1280px・960px・959px・360px で CH-0 から CH-1 の 6 Step を通す試験（shell-widths。SHELL-1。TASK-517 2/2）・CH-0 から CH-3 の 20 Step を 1280px と 360px で最後まで通し、左右の取り付け点・Step の題と do・上部の位置・「次の章へ進む」での章の移動と、幅をまたぐ最終の世界状態の一致を確かめる通しの試験の骨格（shell-journey。SHELL-1・SHELL-7・SHELL-8・SHELL-10。TASK-548 1/2。`docs/testing.md` 5.269。途中にチェックポイントの保存→復帰・再読み込み・書き出し→別のオリジンでの読み込み・保存の失敗の表示を挟み、前後で同じ Step・世界状態になることも確かめる。TASK-548 2/2。5.270）・keydown の属性の試験・Esc が 10 場面（処理中か否か × フォーカスなし・root の外のボタン・入力欄・root の中のボタン・main の外の部品）でちょうど 1 回届く esc-once の試験（FEND-6・FEND-8。TASK-353）・Enter の送信・Shift+Enter の改行・複数行の送信の試験・貼り付け（改行の保持・自動送信 0 件・合成の paste）の試験・IME の模擬（CDP）と入力欄の層 3 の試験・試験文 30 文 × 下書き 3 通りの行列と誤送信 0・送信漏れ 0・変換中の Esc での停止 0 の集計（ime-sentences。JUDGE-14・JUDGE-16。TASK-276 2/3。`docs/testing.md` 5.485）・ime-screen（本体の画面で同じ 30 文を流し、右のログ・状態表示・Step の状態・世代で、変換中の Enter でログが増えず確定後の Enter で受付が 1 件、変換中の Esc でログ・世代・状態表示が変わらない。試験の設定と配信設定。CDP の模擬。TERM-3・TERM-6。TASK-439。`docs/testing.md` 5.511）・live-attrs（ログが増える 101 回の観察で通知欄・領域のラベル・ビューの選択の属性が最初の時点と同じで、log-list がライブリージョンの外。DOM・文書全体・AX の 3 つの写しと負の対照つき。A11Y-7。TASK-371。`docs/testing.md` 5.495）・live-response（CH-1 の通しで、応答の束ごとに読み上げ用の欄 `live-response` の更新がちょうど 1 回で、received・progress だけの束では 0 回。2 つの欄の属性と AX ツリーつき。負の対照つき。CSP あり・なし。A11Y-6。TASK-370 1/2。`docs/testing.md` 5.521。左の画面の変化の要約の欄 `live-left` が、左が変わった Step で「「題」: 左の画面が N 件変わりました」に更新され、変わらない Step では更新されないことも同じ試験で固定する。A11Y-8。TASK-370 2/2。5.522）・ime-defer（変換中の入力の延期と確定値が 1 回だけ届く経路。変換中は状態の下書きと履歴の `ops` が変わらず配送 0 回・欄への書き込み 0 回、確定で配送ちょうど 1 回。CDP の模擬。FEND-10。TASK-355 1/2。`docs/testing.md` 5.487）・ime-reload-flood（ログの追加中の消失 0 件・変換中の補完は適用されず確定した文字が残る S-M2・変換中の送信の書き戻しで欄を書かない S-M2b・焦点を失っても印が残らない B-1・B-2・変換中の再読み込み R-6。CDP の模擬。変異 M2 の検出は `make test-ime-sync-control`。FEND-10。TASK-355 2/2。`docs/testing.md` 5.488）・tab-exit（IR を同梱した配信する設定の `?start=s-1-1` で、空欄・候補なし・完全一致・unsupported だけ・Esc で閉じた後は 1 回の Tab で、補完の直後は 2 回目の Tab で入力欄から出て、前の要素から Tab で入れる試験。CSP あり・なし。罠の対照つき。共通の部品 `tab-focus.mjs` は `tab-focus.test.mjs` で自己確認。退出の判定 `exitProblems` と一巡の歩行 `walkCycle` もここに集約。#2124。5.504。A11Y-16・JUDGE-19。TASK-373 1/2。`docs/testing.md` 5.496）・export-draft（書き出しに未送信の下書きが入ることと案内の口 `exportIncludesUnsentDraft` の一致を D-1〜D-4 で固定する試験。CSP あり・なし。SAVE-18。TASK-329。`docs/testing.md` 5.499。保存を挟んで消した下書きが `ops` に残ると欄が空でも口が真で、送った下書きは偽の D-5 を含む。D-111。5.500）・tab-trap（同じ画面で、送信ボタンからの Shift+Tab と一覧が開いた欄からの Shift+Tab は補完も preventDefault もされず 1 つ前へ移り、欄が最初の操作対象なら body へ出て、body からの Tab・Shift+Tab の一巡と全開始点で罠が 0 件の試験。CSP あり・なし。罠の対照つき。K-02・K-04・K-15。A11Y-16・JUDGE-19。TASK-373 2/2。`docs/testing.md` 5.497）・tab-parts（選択肢・承認のボタンなど右のエリアの部品がそろった画面で、空欄・文字あり・一覧が開いた欄の Tab・Shift+Tab の結果と body への退出・一巡・変換中の Tab。罠の対照つき。K-01〜K-08・K-15。TASK-451。`docs/testing.md` 5.512）・draft-sync（更新の後に状態の下書きを `<textarea>` へ反映する 4 場面（送信後の空化・拒否の後の保持と全選択と表示だけの間の巻き戻し・上限の切り捨て・再読み込みでの復元）で欄の値＝状態の下書きで、変換中は書かない。先頭が改行の下書きも mount の直後に戻る。負の対照つき。CDP の模擬。FEND-11。TASK-356 1/2・2/2。`docs/testing.md` 5.489・5.490）・draft-reload（再読み込みで未送信の下書きが 1 文字も変わらず戻る。文字の種類 8 通りを落ち着いた後と入力の直後で、貼り付けた複数行・拒否の後・送信の後に打った下書きも。保存の遅延の前の再読み込みは pagehide の書き込みで戻り、pagehide を止めた対照では戻らない。試験の設定と配信する設定（口なし）。CSP あり・なし。SAVE-23。TASK-328 2/3。`docs/testing.md` 5.519）・draft-reload-ime（変換中の再読み込みで、変換中の文字列が下書きに入らず確定済みだけが戻る。SAVE-23 の下書きの種類 5 通り・途中への変換・確定の後の変換・拒否が欄に残った後の変換・保存の遅延の前（pagehide だけの経路）・タブを閉じて開き直す変種を、確定させた読みが戻る対照つきで。試験の設定と配信する設定（口なし）。CDP の模擬。CSP あり・なし。SAVE-23。TASK-328 3/3。`docs/testing.md` 5.520）・保存済みの履歴が無い場合と未操作の再読み込みで新しく始まる試験（SAVE-3・SAVE-28）・保存・復元・書き出し・版の層 3 の試験・枠の書き出し（ダウンロードのリンク）と読み込み（ファイル入力）の操作を画面の操作だけで通す試験（history-ops。SHELL-15。TASK-531 1/2。`docs/testing.md` 5.234）・受講の途中の履歴を別のオリジンで読み込むと同じ状態・画面になり、続きの操作の結果と書き出しのバイト列が一致する試験（history-continue。SHELL-15。TASK-531 2/2。`docs/testing.md` 5.244）・版の違う履歴 15 件の判定と写しの一致の試験（VER-2）・表示だけで開いた履歴の理由が出て操作が状態・ログを変えない試験（view-only。VER-8。TASK-176 1/2）・表示だけで開いた履歴に 4 種の操作を送っても保存先の値が変わらず書き出しが読み込んだ履歴とバイト単位で同一の試験（view-only-storage。SAVE-25。TASK-335。`docs/testing.md` 5.231）・表示だけの 5 件で通知が出て操作が何も変えず、ほかの版を探す要求が 0 件で、開く履歴の対照を含む試験（view-only-fallback。リンクと旧版が無いときの案内の出し分けも見る。VER-9・VER-10。TASK-178 2/2・#1115。`docs/testing.md` 5.381・5.606）・開かない履歴の理由が枠の通知欄に出て状態・保存先が変わらず起動時の復元では閉じられない通知が出る試験（refused-history。VER-8。TASK-176 2/2）・起動時に壊れた履歴 7 通りを保存先に置いて起動すると corrupt-history の通知が理由つきで 1 件出て新しい状態で始まり、操作・「捨てて始める」の押下でも保存先がバイト単位で変わらない試験（boot-corrupt-history。壊れた履歴の通知と保存の停止、「捨てて始める」の押下で今の鍵だけが消えて新しく始まり保存が再開する。SAVE-21・SHELL-17。TASK-333 1/2・2/2。`docs/testing.md` 5.389・5.390）・起動時に壊れた履歴の案内を配信する設定の画面で確かめる試験（boot-corrupt-notice。試験用の口なしで壊れた履歴 5 通りを localStorage に置いて開き、理由の文と案内の文と「捨てて始める」のボタンが見え、操作・再読み込みで保存先がバイト単位で変わらない。1/2 は押さず、2/2 は押した後に今の鍵だけが消え次の操作から保存が再開し再読み込みで復元される。SHELL-17。TASK-533 1/2・2/2。`docs/testing.md` 5.396・5.397）・delete-confirm（配信する設定で「最初からやり直す」（保存した履歴の削除。D-148）を押すと確認の通知が 1 件出て、対象と「書き出し済みのファイルは消えません」を示し、確認の前に保存先が変わらない。SHELL-38。TASK-539 1/2。`docs/testing.md` 5.401）・delete-outcome（配信する設定の画面で、途中・章の終わり・復習中の 3 場面を CSP あり・なしで通し、「やめる」は保存先・位置・ログ・復習の一覧が不変で再読み込みでも復元され、「削除する」はこの教材の鍵だけが両方の保存先で 0 件になり最初の Step から始まり再読み込みでも同じで、別の教材・別の配信先・読めない鍵・履歴でない鍵は不変、削除と「やめる」の区間で通信 0 件の試験。SHELL-38・SAVE-32・SAFE-16。TASK-539 2/2。`docs/testing.md` 5.406）・壊れた履歴 7 種（SAVE-20 の B-1〜B-7）が固定の理由コードで開かれず、通知が出て状態・保存先・通知欄の外の画面が変わらず、基準の履歴は開く試験（broken-histories。SAVE-20・SHELL-16。TASK-332 1/2。`docs/testing.md` 5.386）・`ops` の 22 か所の書き換えが拒否（replay_mismatch 21 件）か同一値（1 件）のどちらかで、誤った状態で開いたものが 0 件の試験（ops-rewrites。CSP あり・なし。入力は native の `emit_ops_rewrites_for_browser` が書き出す。SAVE-20。TASK-332 2/2。`docs/testing.md` 5.387）・`ops` の件数の上限 20,000 件で、上限ちょうどの実操作の履歴は開き、1 件多い・10 倍は too_many_ops が 1 秒以内に出て状態・保存先が変わらず、保存先の 19,990 件は再読み込みから 1 秒以内に開く試験（ops-limit。SAFE-19・SAFE-41。TASK-156。`docs/testing.md` 5.374）・変換して開いた履歴で枠の通知欄に通知が 1 件出て閉じると消え、変換なし・表示だけでは出ない試験（version-notice。SHELL-20。TASK-535 1/2。変換して開いた後の操作の保存が開いた側の新しい版で書かれる。TASK-535 2/2）・章 A を進めて保存した後に章 B の直接リンクを開いても A の履歴が消えず通知が出ず、A に戻ると続きが出る試験（direct-link-roundtrip。DLV-8。TASK-110 2/2。`docs/testing.md` 5.206）・`?ir=` の値で読み込み先・要求が変わらず配信元の別の JSON を取得せず、`start` は `starts` と完全一致で断る試験（ir-location。SAFE-33・D-68。TASK-168。`docs/testing.md` 5.223）・Chrome 以外・旧版の Chrome で案内が 1 件出て閉じられ再読み込みでも再表示されない試験（browser-notice。SHELL-30・D-74。TASK-544。`docs/testing.md` 5.246）・入力方式ごとの入力の口の切り替えの試験（TERM-23）・入力欄なしの教材の表示の試験（PACK-20）・CH-0〜CH-3 の形の 20 Step の通しと CH-1 のキーボードだけの完走の試験（TERM-23）・`st-1-4`・`st-2-7` を含む 20 Step の全場面で選択肢のボタンに ID の文字が出る件数が 0 で、`label` を外した対照（`?fixture=ch0-3-nolabel`）では検出する試験（choice-labels。TERM-25。TASK-446。`docs/testing.md` 5.271）・読むだけ・確認だけの Step が 1 択＋確認の回答で操作 2 回（余計な操作 1 回）になることを CSP あり・なし×マウス・キーボードで固定し、誤答を挟む対照で数え方を確かめる試験（read-only-step。TERM-30・PACK-35・D-69。TASK-449。`docs/testing.md` 5.348）・誤答の拒否文が前後の切り替えを案内し、拒否の後に比較のビューも「前」の表示も自動では開かず、選び直せることを負の対照つきで固定する試験（wrong-answer-compare。ART-19・D-69。TASK-488。`docs/testing.md` 5.429）・left-phase（左の成果物の操作の前と後の切り替えが、変化の印がある間だけ出て、要素を置き換えず、キーボードだけで切り替えられ、幅 360px・1280px ではみ出さない。ART-2。#2390。`docs/testing.md` 5.583）・ch1-keyboard（試験の設定の `?fixture=ch0-3-chapters&start=s-1-1` で、CH-1 の 6 Step を Tab・Enter・Space・Shift+Enter・Esc と文字だけで達成まで通し、確認の 4 Step で受付の時点では未達成・確認のキーで達成が 1 増えることと、マウス・監視・禁止のキー・raw-trigger が 0 であることを確かめる。確認を省く・実クリックの負の対照つき。A11Y-17。TASK-374 1/2。`docs/testing.md` 5.516。K2 は同じ完走に拒否の後の入力の保持・処理中の Esc での停止と送り直し・チェックポイントの保存→誤答→復帰を含め、Tab の回数（総数・Step ごと）を CSP あり・なしの一致で記録する。TASK-374 2/2。`docs/testing.md` 5.517）・キーボードだけの自動操作の部品（`tools/browser/keyboard-only.mjs`。Tab・Enter・Space・Shift+Enter・Esc と文字だけの制限つきキーボード・ドライバ側の監視・ページ内のマウスと禁止のキーの計数）を、20 Step と CH-4〜CH-9 の形の 17 Step の通しでマウス・禁止のキー 0 件を負の対照つきで確かめる試験（keyboard-only。全周の通しは 2/2。BUILD-17。TASK-92 1/2。`docs/testing.md` 5.507）・「次の章へ進む」だけで CH-0 から CH-3 まで章をまたいで通す試験（next-chapter。SHELL-10・INTRO-3。TASK-526 2/2。`docs/testing.md` 5.227）・1 周目の終わりの履歴を読み込み欄から開き、「次の章へ進む」の実クリックで 2 周目を新しい根で始め、書き出しで世界状態の一致・閉じた根の保持・`ops` の追記を確かめる試験（round-handoff。MOD-19・MOD-5・MOD-8。TASK-254 2/2。入力は native の `emit_round_handoff_for_browser` が書き出す。`docs/testing.md` 5.343）・CH-3 を最後に使う絞った IR（範囲外の章のノードは残し開始点だけ除く）で CH-3 の完了後に範囲外の章へ入る操作が 0 件で、範囲外の `?start=` は断られ、開始点を足した対照では出る試験（out-of-range-chapter。SHELL-12・D-67。TASK-527。`docs/testing.md` 5.228）・章の飛ばし・選択の部品が全時点で 0 件で章をまたぐ操作は「次の章へ進む」の 0 か 1 個だけの試験（chapter-select-absent。SHELL-11・D-73。TASK-528。`docs/testing.md` 5.240）・未信頼の値（HTML・スクリプト・`javascript:` の形）の表示の試験の骨格と負の対照（view-escape。文書を除く 6 ビュー × 2 変種 × 前後の 24 通りが CSP あり・なしで違反 0・計数 0、不活性の文書の `innerHTML` で危険な要素がちょうど 3 件、表示した文字の `innerHTML` への入れ直しが検出される。ART-6。TASK-482 1/2・2/2。`docs/testing.md` 5.288・5.289）・ログが 1,000 項目を超える入力で 1 リストが 1,000 項目以下に畳まれ親が同じ要素のままである試験（list-fold。FEND-22。TASK-360 1/2）・artifact-limit（左の成果物の 4,095・4,096・4,097 項目と、境目をまたぐ入力と、古い側の畳みで、状態の行と root の非置換を確かめる試験。ART-14・FEND-22。TASK-484 2/2。`docs/testing.md` 5.295）・log-limit（右のログの元の行が 4,097 件を超える入力でも 1,000 項目に畳まれ、`data-list-error`・`data-list-limit` が 0 件で全再描画が起きない試験。TERM-35・FEND-22。TASK-454 2/2。`docs/testing.md` 5.350）・巡回する IR と長い連鎖の遷移 1,000 回の上限の試験（transition-limit。SAFE-23・SAFE-34・SAFE-35。TASK-160 1/3・2/3・3/3。止めた後は操作の前の Step に戻る）・root の全置換が 0 回で参照を保持した 18 要素の同一性と入力欄のフォーカス・入力途中の値が保たれる試験と、全再描画（`rerender`）を起こすと保持した 6 要素が 0 件しか残らずフォーカスが失われる負の対照（element-identity。FEND-3。B-7・B-7n。TASK-348 2/3・3/3）・秘密情報らしい 10 形の入力で保存の直前に形の名前だけの警告が出て保存先へ書かれず、対照 6 件では出ない試験（secret-warning。SAFE-27・SAFE-29。TASK-164 1/3。`docs/testing.md` 5.181）・警告の間は IndexedDB を含む保存先が変わらず履歴の書き出しの関門が止まり、警告のまま閉じて開き直しても保存先に書かれない試験（secret-hold。SAFE-27・SAFE-28・SAFE-44。TASK-164 2/3。`docs/testing.md` 5.182）・警告の「このまま保存する」で保存されて書き出しが通り、「この入力を残さない」で保存先・入力欄・画面に値が残らない試験（secret-choice。SAFE-28。TASK-164 3/3。`docs/testing.md` 5.183）・structure-xss（構造定義の欄と ID への注入。SAFE-2・TASK-145 1/2。`docs/testing.md` 5.366。IR の組み立ては e2-ir の試験）・practice-data-xss（練習データへの注入 50 件。`put` のパスが左の成果物の行と指した受付のログに文字として出て、属性の値は画面に出ない経路の固定。CSP あり・なし。SAFE-3。TASK-145 2/2。`docs/testing.md` 5.367。IR の組み立ては e3-ir の試験）・input-field-xss（入力欄からの注入 49 件 × 3 通り。配信する設定の本物の入力欄から送り、CSP あり・なしで実行・通信・危険な要素 0 件・ログに文字として出る。SAFE-5。TASK-147 1/2。`docs/testing.md` 5.368）・history-xss（履歴ファイルへの注入 14 件 × 3 変種 × 2 経路の履歴が断られ、実行・通信・文面への出現が 0 件。配信する設定・CSP あり・なし。変種の作り方は e4-history。SAFE-4。TASK-146 1/2。`docs/testing.md` 5.398）・history-regular（入力欄から送った E4 の 14 件が自動保存・再読み込みの復元・書き出したファイルの読み込みの後も受付の行に文字として出て、実行・通信・危険な要素が 0 件。配信する設定・CSP あり・なし。SAFE-4。TASK-146 2/2。`docs/testing.md` 5.400）・url-xss（URL のクエリとハッシュからの注入 61 回。配信する設定・CSP あり・なし。SAFE-7。TASK-147 2/2。`docs/testing.md` 5.370）・receptor-safety（受け口を有効にしても SAFE-5・SAFE-7 の入力と外部通信の計数が変わらないことの無効・有効の差分。試験の設定の `?receptor=probe`。EXT-10・D-53。TASK-191 2/2。`docs/testing.md` 5.383）・iframe-embed（別の起源・別のサイト・同じ起源の親の `iframe` に入れると `data-mounted` が `framed` で操作要素・教材の部品・wasm・IR の要求・保存先が 0 件、`sandbox` の `iframe` でも操作要素が 0 件、関門を常に真にした対照では動く試験。SAFE-32・DLV-12。TASK-167 2/2。`docs/testing.md` 5.413）・egress-count（受講者の入力・履歴を外部へ送らないことの通信の計数。試験の設定と配信する設定の 20 Step に保存・復帰・書き出し・再読み込み・別オリジンでの読み込みを挟み、通信の API の呼び出し・WebSocket・Worker・配信元への GET 以外・許可外のパスの全区分が CSP あり・なしで 0 件で、10 種の試みで各区分がちょうど 1 増える対照つき。SAFE-16。TASK-153。`docs/testing.md` 5.371。ヒントの使用回数の G3 と、配信する設定の画面の押下でヒントを 3 段開き上限を超えて押す G4 を含む。TASK-530 2/2。5.393）・hint-open（上部のヒントを 1 段ずつ開く操作と、上限を超える押下で段が増えず使用回数が開いた段数のまま履歴に残る場面 G・H。SHELL-14・GUIDE-17。TASK-530。`docs/testing.md` 5.392・5.393）・review-screen（20 Step の通しの後、1280px・360px で復習画面に Step ごとの 3 つの枠が並び、教材に戻れる。#1096。受講者の文字列が文字のまま出て、通信の試みと提出する操作が 0 件。#1097。左の変化が前・後の行で並ぶ。#1099。再読み込み・復帰・別のオリジンでの読み込みの前後で復習が一致する。#1120・#1121。`docs/testing.md` 5.579）・fast-forward-toggle（右の区画 `shell-fast-forward` の早送りの入・切が「早送り: 入」「早送り: 切」の文字で出て click・キーで切り替わり、入の間の処理中だけ「早送り中」が出て、入と切で状態と書き出しの `ops` が一致し、処理中の切→入で残りがすぐ終わり `ignored` が増えない。試験の設定と配信する設定。CSP あり・なし。SHELL-24・SHELL-27。TASK-540 1/2。`docs/testing.md` 5.526。`normal_speed` の Step ではボタンが出ず文言「この場面は通常の速さです」が出て入のままでも 1 件ずつ進み、切り替えにフォーカスを置いたまま固定の Step に入っても Esc で止まる。SHELL-26。#1043 2/2。5.528。教材の `pack.fast_forward` で初期値が入・切に決まり、切り替えても保存先が変わらず読み込み直すと初期値に戻る。SHELL-25・SESS-3。#1045。5.529）・free-text-egress（自然文を送っても通信の試みが全区分 0 件で、自己確認の観点が応答の行に出る。注記を外した対照・外部への fetch の対照つき。EXT-3・SAFE-16。TASK-185 2/2。`docs/testing.md` 5.382）・CSP の meta の配置と内容の検査（csp-placement。SAFE-13。TASK-151 1/2）・インラインを使わない画面の検査（inline-free。配信・試験の両設定の index.html・app.css に script・style 属性・on* 属性・data: と外部の取得が無く、実物の加工の対照で不合格になる。SAFE-15。TASK-151 2/2）・画面を開いて操作したときの CSP あり・なしの計数（csp-runs。最小の画面・最小教材と CH-1 の誘導・試験用の教材の全 Step の移動・表示部品 14 通り・CH-4〜CH-9 の形の 17 Step の通し（試験の設定・配信する設定。章ごとの外部通信 0。TASK-674 2/2。`docs/testing.md` 5.285）・CH-0〜CH-3 の形の 20 Step の通し（同。TASK-152。5.321）で通信・違反・コンソールの CSP 警告・エラーが 0 件、要求の種類が同じ。SAFE-13。TASK-151 2/2。`docs/testing.md` 5.180）・対照の自己確認（SAFE-8。CSP あり・なし）・安全性の観察の記録（safety-observe。BUILD-4。観察値は assert せず diagnostic に残す）・変更から履歴が保存先へ書き込まれるまでの遅延の測定（save-latency。localStorage・IndexedDB × 小さい・大きい履歴の 4 条件で p95 が 1 秒以内。SAVE-7。TASK-318。`docs/testing.md` 5.169。測定は `make measure` の束には入れていない）・10MB に近い履歴で秘密情報の検査を含む保存が変更から 1 秒以内に収まることの測定（secret-scan-time。IndexedDB・plain と dense の 2 条件と、中ほどに検出に掛かる値を置く対照。SAFE-31。TASK-166。`docs/testing.md` 5.186。測定は `make measure` の束には入れていない）・delete-history-scenes（受講の途中・章の終わり・復習中の代役の 3 場面で、削除の「やめる」が両方の保存先の鍵と値・状態を変えず、「削除する」はこの教材の鍵だけを消し、どちらも通信の API の呼び出しが 0 件の試験。試験の設定の口だけ。SAVE-32・SAFE-16。TASK-341 2/2。`docs/testing.md` 5.391）・同じ教材の別の章を順に開いても履歴が混ざらない試験（chapter-keys。SAVE-14・DLV-8。TASK-326 1/2）・版・内容を変えた教材でも同じ鍵で履歴が開け読めない IR で保存先が変わらない試験（key-stability。SAVE-14・DLV-8。TASK-326 2/2。`docs/testing.md` 5.173）・開始点を指す直接リンク `?start=` の試験（direct-link-start。試験の設定で開始点 3 件の教材を指定なし・各開始点・一致しない値 10 形で開く。一致でその節点で開き開始点ごとに履歴の鍵が分かれ、不一致は値を出さず保存先を変えず断る。DLV-9・SAFE-33。TASK-109 1/2。`docs/testing.md` 5.199）・開始点を増やしても配信物の IR が 1 つのまま写しで増えず、同じ IR のどの開始点から開いても履歴の内容のハッシュが同じ試験（start-count-invariance。旧方式の写しと開始点ごとの別 IR の対照つき。DLV-9。TASK-109 2/2。`docs/testing.md` 5.201）・直接リンク 10 件が新しい文脈でその章の開始点で開き再読み込みの後・1 操作して受付済みにした後の再読み込みでも同じ状態になる試験（direct-link-reload。開始点 10 件の教材 `?fixture=ch0-3-links`。DLV-7。TASK-110 1/2。`docs/testing.md` 5.204）・保存領域が失われたときの案内の試験（保存領域を消した・保存できない状態でも新しく始まり、最初の操作と章の終わりで書き出しの案内が出る。SAVE-29。TASK-340）・上限に近い下書きの途中へ超過の貼り付けをしても貼った分だけが切られ後ろの既存の文字とキャレットの位置が保たれる試験（JUDGE-24・D-60。TASK-283。`docs/testing.md` 5.189）・問い返しの後に入力欄が空になり、全選択せずに続けて打った入力が順序違いの拒否になって未知のコマンドにならない試験（clarify-draft。JUDGE-27・TERM-22。TASK-284 1/2。`docs/testing.md` 5.198）・拒否の後に下書きの全体が選択状態になり、全選択せずに打った文字で置き換わり連結されない試験（reject-draft-select。JUDGE-27・TERM-22。TASK-284 2/2。`docs/testing.md` 5.200）・問い返し・拒否の後の下書きが連結されないことを画面の行と欄の値だけで確かめ、AI 代理の道具と同じ操作の経路と連結を見分ける対照を含む試験（draft-no-concat-screen。JUDGE-27・TERM-22。TASK-444。`docs/testing.md` 5.272）・操作要素の `data-payload` を 13 値に書き換えて click しても、実行 0・外部通信 0・形の合わない値は状態を変えず、タブが落ちない試験（data-payload-tamper。SAFE-6。TASK-148 1/2。`docs/testing.md` 5.369。`submit-input` の `data-action` を `raw`・`debug`・`unknown`・`__proto__` に書き換えた click・Enter でも何も起きず、click の総数が 377 回以上の照合も同じ試験。TASK-148 2/2。5.372。開いた直後・幅 959px の tablist・章の終わり・承認・枠の通知の場面を、IR を同梱した配信する設定でも試験用の口を使わず画面の操作だけで進めて CSP あり・なしで流し、それぞれ click が 377 回以上で、画面だけの判定が素通りでないことの対照つき。#1937。5.431）・保存済みの履歴の削除（試験の設定の口で要求→確定。教材の ID を持つ鍵だけが localStorage・IndexedDB から消え、別の教材・別の配信先の鍵は不変で、再読み込みで新しく始まり、確認待ちの前の確定は何も消さない試験。delete-history。SAVE-32・SHELL-38。TASK-341 1/2。`docs/testing.md` 5.388）・旧いエンジンが新しい教材を理由つきで断り保存済みの履歴が書き換わらない試験（VER-13。TASK-181 2/2。`docs/testing.md` 5.140。Playwright。`npm ci` と `npx playwright install chromium` が前提。`FANDHE_BROWSER_CHANNEL=chrome` で Chrome の原本（記録は `docs/testing.md` 5.128）。CI は `browser-test` ジョブが Chromium で流す）・構造の合わない巨大な配列・文字列・連想配列を含む IR と履歴が理由つき（`malformed`・`missing_version`）で断られタブが落ちず、100,000 要素・文字の形の合うものは開く試験（shape-mismatch。SAFE-24。TASK-161。`docs/testing.md` 5.375）・教材 IR を読めないとき（上限超え・不正・IR なし）に教材を出さず枠の通知欄の `pack-unloadable` 項目だけが出て、巡回する IR は断らない読み替えを固定する試験（ir-unloadable。SHELL-31。TASK-545。`docs/testing.md` 5.402。404 は本文より先に判定して理由を `not_found`「教材が見つかりません」にし、200 の不正な本文の `not_json` と分ける。SHELL-32・TASK-546。5.403）・IR の大きさの上限の境界の試験（ir-size-limit。配信する設定の画面で上限ちょうどは読め、+1 バイトと 10 倍は「ファイルが上限の大きさを超えています」の理由つきで断り、取得の終わりから 1 秒未満・タブが落ちない。SAFE-17・SAFE-45。TASK-154。`docs/testing.md` 5.373）・同梱の IR が無い配信物をクエリなしで開く試験（ir-absent-open。印つきで `ir/main.json` が無いと `not_found` の通知が 1 件出て教材が 0 件、印の無いビルドは `ir/main.json` を取得せず通知の有無は観察だけ。BUILD-11。TASK-82 2/2。`docs/testing.md` 5.411）・断った後に保存済みの履歴と画面が書き換わらない試験（refusal-keeps-saved。履歴・起動時の IR・起動後の IR・保存先からの起動の 4 経路で、保存先の全体・状態・画面が変わらず入力の番兵が出ない。SAFE-40。TASK-169。`docs/testing.md` 5.378）・`prefers-reduced-motion: reduce` の文脈で処理中の Step の段階の行・progress 要素が 0 件で、進行（ticks）・結果の行・状態の語は通常どおりの試験（reduced-motion。A11Y-11・EVT-19。TASK-372 1/2。`docs/testing.md` 5.305。`no-preference` で処理中に中間の段階が見え、両方の文脈でアニメーション・`transition`・`@keyframes`・文字の逐次表示が 0 件で負の対照つき。TASK-372 2/2。5.306）・L2 の完走試験が使う DOM だけの観察の較正（l2-journey-calibrate。試験の設定の `stateJson` と各 Step で一致。TASK-112 2/2。`docs/testing.md` 5.239）・`reduce` の ST-1.5 で段階の行が 0 件・停止の意味が `no-preference` と同じ・設定は読み込み時に 1 回だけ読み開いたままの切り替えに追随せず開き直すと反映される試験（reduced-motion-st15。A11Y-12・A11Y-13・A11Y-29・D-82。TASK-378 1/2。`docs/testing.md` 5.307）・`reduce` でも Step の題・do・本文（補いの文面）と、チェックポイントの復帰・差し戻し→再承認の結果が `no-preference` と同じになる試験（reduced-motion-lo3。教材内に動きの設定が無いことは native の `a11y12_`。A11Y-12・A11Y-13・INTRO-20。TASK-378 2/2。`docs/testing.md` 5.310） |
| `make build-pack-release` | `fandhe-pack` の配布用の実行ファイル（既定 `aarch64-apple-darwin`）をビルドし、検査・動的リンク先の検査・煙試験・梱包・展開した配布物での `validate`／`test`（`dist/pack-release` の tar.gz と `.sha256`。起動の案内文 `tools/pack-release/README.txt` と依存のライセンス文 `THIRD-PARTY-LICENSES` を同梱）まで行う（`scripts/build-pack-release.sh`。署名なし。release.yml が macOS の runner で流す。TASK-415） |
| `make build-pack-preview` | エンジンの配信物を同梱した `fandhe-pack`（`preview` が動くビルド）を作り、実行ファイルのパスを出す（`scripts/build-pack-preview.sh`。TASK-429 2/3） |
| `make test-build-pack-preview` | 上の作成スクリプトの回帰テスト（誤用の拒否。ビルドなし） |
| `make check-choice-journey` | 入力欄のない教材の完走の道具を設定ファイル（`tools/browser/choice-journey/*.json`。教材固有の値の置き場）で流し、期待と照合する（`CHOICE_JOURNEY_CONFIG=<path>` で 1 本に絞る。`scripts/check-choice-journey.sh`。遅く、ブラウザを要する。CI の `browser-test` が流す。記録は `docs/testing.md` 5.437。TASK-748） |
| `make test-check-choice-journey` | 上の入口の回帰テスト（誤用の拒否・偽の node。ビルドなし。CI の `check` ジョブが流す） |
| `make check-keyboard-playthrough PACK=<dir> PLAYTHROUGH=<id>` | 教材パックの通し 1 本を、validate → compile → 配信する設定のビルド → 通しの JSON（`crates/pack/tests/playthrough_emit.rs`）の後、Tab・Enter・Space・Shift+Enter・Esc と文字だけで最後まで画面に流し、期待の一致・マウス 0 を確かめる（`scripts/check-keyboard-playthrough.sh`。引数は必須で既定値なし。遅く、ブラウザを要する。自己確認は `keyboard-playthrough.test.mjs`（`make test-browser`）。記録は `docs/testing.md` 5.508。TASK-92 2/2） |
| `make test-check-keyboard-playthrough` | 上の入口の回帰テスト（誤用の拒否。ビルドなし。CI の `check` ジョブが流す） |
| `make test-build-pack-release` | 上の作成スクリプトの回帰テスト（偽の実行ファイル。ビルドなし。CI の `check` ジョブが流す） |
| `make test-build-pack-bin` | `fandhe-pack` の前提バイナリの解決が `CARGO_TARGET_DIR` に追従することの回帰テスト（遅く、CI・フックには入れない） |
| `make test-chapter-key-control` | 鍵を修正前の固定の文字列にした写しで、章の試験（`chapter-keys`）が「先の章の履歴が出た」理由で失敗することの対照（遅く、CI・フックには入れない） |
| `make test-ime-composing-control` | 変換中の除外から Enter（M1）・Esc（M3）を外した写しで `ime-sentences` を流し、M1 が印 `IME-MIS-SEND` つきで失敗し M3 が記録どおり生き残ることの対照（遅く、CI・フックには入れない。#2123。`docs/testing.md` 5.503） |
| `make test-lib-ime-control` | 上の対照の判定と定義の解決の回帰テスト（ビルドなし。CI の `check` ジョブが流す） |
| `make test-ime-sync-control` | 反映の変換中の除外（`glue.rs` の `sync_draft` の先頭）を外した写しで、`ime-reload-flood` の試験が印 `IME-COMPOSING-LOST` つきで失敗することの対照（変異 M2。遅く、CI・フックには入れない。TASK-355 2/2） |
| `make test-keydown-control` | `action-keydown` を外した写しで keydown の試験が正しい理由で失敗することの対照（遅く、CI・フックには入れない） |
| `make check-toolchain` | 固定ファイルの版・README の「前提」の表と `docs/toolchain.md` の一致の検査（Rust は channel が `stable` であること） |
| `make test-check-toolchain` | ツールチェーンの一致の検査自体の回帰テスト |
| `make check-workflow-secrets` | `ci.yml` が secret を参照していないことの検査 |
| `make test-check-workflow-secrets` | secret 参照の検査自体の回帰テスト |
| `make check-fork-ci` | fork が secret 無しで CI を通せる構成かの検査（A〜C。D は教材 repo 用で `--pack-workflow` と `--engine-rev` の指定時のみ。パーサで復号して判定。ruby・jq・cargo が必要） |
| `make test-check-fork-ci` | fork CI 検査自体の回帰テスト |
| `make check-template-layout` | 雛形（`template-workshop/`）が構成の定義（`docs/template-layout.md` 版 2）に適合することの検査（ディレクトリ・`ENGINE_REV` の形・ジョブの分離・runner は `check-fork-ci`、道具の版の一覧は `check-toolchain.sh --template`、雛形の外への参照は `check-testdata-refs.sh --template` に任せる。成果物の形は `--dist` で `make test-build-web` が流す。CI の `check` が流す。#1186） |
| `make test-check-template-layout` | 上の検査自体の回帰テスト（崩した写し。CI の `check` が流す） |
| `make check-template-engine` | 雛形の `ENGINE_REV` の commit を手元の git から取り出して `fandhe-pack` をビルドし、雛形の教材パック（`packs/*/`・`examples/*/`）に `validate`・`test` を流し、`pack.vocab` の宣言があることを確かめる（R4。無いと語彙の版の一致の検査が働かない。TMPL-16）。`packs/` は兄弟の無い一時ディレクトリの写しで流す（#1193。差し替えの手順は `docs/template-layout.md` の 3.1 節。遅く、CI・フックには入れない。#1196） |
| `make test-check-template-engine` | 上の検査がビルドの前に止まる拒否（L1・D1・L3・R1・R2）の回帰テスト（ビルドなし。CI の `check` が流す） |
| `make build-template` | 雛形の `ENGINE_REV` の commit のエンジンで `packs/` の教材パック（ちょうど 1 つ）を `validate`・`compile` し、その commit の `tools/build-web.sh`（配信する設定）で教材 IR を同梱した、サブパスの下に置ける成果物を `dist/template-web` に出す（`--out` で変更。最後に `check-template-layout --dist`。遅く、CI・フックには入れない。#1190） |
| `make test-build-template` | 上のビルドがビルドの前に止まる拒否（L1・R1・R2 の 0 個と 2 個・誤用）の回帰テスト（ビルドなし。CI の `check` が流す） |
| `make test-template-subpath` | 雛形の成果物を名前の違う 2 つのサブパスで開き、資源がすべてその下で解決し、教材 IR が読まれ、エラー・外部通信が 0 件で、IR の開始点すべての直接リンク（`?start=`）が開始点の Step の題・入力待ちの状態・位置で開き WASM が読まれるブラウザ試験（ルート絶対の参照と、開始点を足した写しの負の対照つき。遅く、CI・フックには入れない。#1190・#1191） |
| `make test-template-add-pack` | 雛形の写し（兄弟の無い一時ディレクトリ）の `packs/` に教材 `template-workshop/examples/meeting-notes` を足し、`ENGINE_REV` のエンジンで `validate`・`test` を流し（`check-template-engine.sh`）、教材の追加の窓でエンジンの crate の差分が 0 行であることを確かめる（`check-engine-zero-diff.sh`。遅く、CI・フックには入れない。#1188） |
| `make test-template-update` | 雛形の更新手順（`docs/template-update-procedure.md` の 4 節）を文書から取り出し、旧い版の雛形から作った見本の教材 repo で流す回帰テスト（取り込み・衝突・未取得の commit。ビルドなし。CI の `check` が流す。#1207） |
| `make check-template-docs` | 雛形のエンジン repo へのリンクが `ENGINE_REV` の commit に固定され、リンク先がその commit にあり、エンジンのソースを指さず、雛形の Markdown の相対リンクの切れが 0 件であることの検査（`ENGINE_REV` の commit が手元の git に要る。CI の `check` が先に fetch して流す。TMPL-6。必須の資料のリンクが表に載ることは `crates/pack/tests/template_readme_docs.rs` が見る。#1200） |
| `make test-check-template-docs` | 上の検査自体の回帰テスト（崩した写し。CI の `check` が流す） |
| `make build-web` | web を wasm にビルドして `dist/web` に配る一式を作る（`TEST_HOOKS=1` で試験の設定） |
| `make test-build-web` | `build-web` の受入基準（配信物に試験用の口が無い・compile した IR が配信する設定の `ir/main.json` に入る等）を実ビルドで検査する。CI の `browser-test` が流す |
| `make check-delivery` | 配信物（`dist/web`。先に `make build-web`）に試験用の口が無いことの検査（`tools/check-delivery.sh`。`--control <試験の設定の dist>` で対照つき。CI では browser-test の `make test-build-web` が流す。TASK-82） |
| `make test-check-delivery` | 配信検査自体の回帰テスト（実ビルドを行うため遅い） |
| `make check-mutations` | 変異注入の検査（誤りを入れると対応する試験が失敗することの確認。遅く、PR の CI・フックには入れない。週 1 回と手動は `mutations.yml` が crate ごとに流す） |
| `make test-check-mutations` | 変異注入の検査自体の回帰テスト |
| `make measure-wasm-size` | WASM の `gzip -9` の大きさを基点つきで測り JSON を出す（様式は `docs/measurement.md`） |
| `make measure-history-size` | 2 周分の履歴（書き出しの包み）の大きさと `Changed` の割合を基点つきで測り JSON を出す（様式は `docs/measurement.md` §4a。`make measure` の束には入れない。TASK-216） |
| `make measure-first-paint-direct` | IR つきの直接リンク（`?start=s-1-1`）で操作できるまでの初回表示を基点つきで 10 回測り JSON を出す（様式と基準端末 A での手順は `docs/measurement.md` §4・§8。3 秒超は終了コード 3。`make measure` の束には入れない。`FANDHE_BROWSER_CHANNEL=chrome` で Chrome の原本。TASK-108） |
| `make check-first-paint-direct` | 上の測定で中央値・最大とも 3 秒以内かを見る CI の目安（超過は `::warning::` の注記だけで 0。測定の失敗・形の不正は 1。CI の `browser-test` が流す。判定の回帰テストは `make test-measure-result` の (i)。`docs/measurement.md` §9。TASK-108 2/2） |
| `make measure-log-items` | 2 周分の通しでの右のログの項目数（最大）を基点つきで測り JSON を出す（様式は `docs/measurement.md` §4b。`make measure` の束には入れない。TASK-454 1/2） |
| `make measure-ir-memory` | 巨大な文字列の IR（1,990 万文字の `pack.title`・ヒントの本文と普通の IR）を配信する設定で開いたときの renderer の RSS の最大値と crash の件数を基点つきで測り JSON を出す（様式は `docs/measurement.md` §4c。crash があれば JSON を出して終了コード 3。`FANDHE_BROWSER_CHANNEL=chrome` で Chrome の原本。`make measure` の束には入れない。TASK-163 1/2） |
| `make test-measure-ir-memory` | 上の測定の様式と fail-closed の回帰テスト（速く、ビルドなし） |
| `make test-measure-wasm-size` | 測定の様式の検証と実ビルドの回帰テスト（遅く、CI・フックには入れない） |
| `make check-generic-words` | エンジンの crate のコードに教材固有の語（語彙の付録 A）が無いことの検査（`tools/check-generic-words.mjs`。CI の `browser-test` が回帰テストとともに流す。#2034） |
| `make test-check-generic-words` | 教材固有の語の検査自体の回帰テスト |
| `make test-rust-test-parts` | Rust の試験の分割（`scripts/test.sh` の `FANDHE_TEST_PART`）と分割の結果のまとめ（`scripts/merge-rust-test-parts.sh`。CI の `rust-test` が呼ぶ）の回帰テスト（cargo の見本。ビルドなし。CI の `check` ジョブが流す） |
| `make test-browser-shards` | ブラウザ試験の分割の割り当て（`scripts/test-browser.sh` の `FANDHE_TEST_SHARD`。重みは `tools/browser/shard-weights.txt`。単独の本は `FANDHE_TEST_SOLO`）と分割の結果のまとめ（`scripts/merge-browser-shards.sh`。CI の `browser-test-results` が呼ぶ）の回帰テスト（ビルド・ブラウザなし。CI の `check` ジョブが流す） |
| `make test-browser-durations` | ブラウザ試験の所要時間の集計（`tools/browser-durations.mjs`。junit から試験ファイルごとの合計を出す。CI の `browser-test` が流す。#2037）の回帰テスト |
| `make check-second-pack` | 第 2 教材の骨格（`template-workshop/examples/review-request/`）の設定値・文書のビューの 5 行・Step 8 つと模範解答 2 通りの行の変化・誤答の 8 場面の規則・誤入力と文面の確認（TASK-746 2/2）・IR のバイト一致・形式 B・学習目標（TASK-747）（TASK-746）・使った拡張点の照合と掲示板教材の写しとの比較（TASK-753。`docs/testing.md` 5.453）・基準値・AR-12 の読みの記録と設定値の一致・AR-8 の読みの記録と属性の形のままであること（ar8-reading。TASK-755）・診断の試験（`scripts/check-second-pack.sh`。TASK-745・TASK-756。`E-PROFILE-NO-INPUT` は compile で確かめる。CI の `rust-pack-checks` が流す。TASK-102。cargo が要る。TASK-743） |
| `make test-check-second-pack` | 上の試験自体の回帰テスト（変異を入れた写し。やや遅い。診断コードつきの変異 4 件。CI の `rust-pack-checks` が流す） |
| `make check-second-pack-repro` | 公開の資料だけで別の作者が書いた第 2 教材の写し（`docs/second-pack-repro/`）の validate・test・設定値・件数の検査（`scripts/check-second-pack-repro.sh`。TASK-413 1/2。記録は `docs/testing.md` 5.449・5.451・5.464。CI の `rust-pack-checks` が回帰テストとともに流す（#2034）。cargo が要る） |
| `make test-check-second-pack-repro` | 上の検査自体の回帰テスト（変異を入れた写し。やや遅い） |
| `make check-third-pack` | 3 本目の教材（`template-workshop/examples/task-breakdown/`）の validate の診断 0 件・test の全件合格・R-22／R-21 の 0 の検査（`scripts/check-third-pack.sh`。TASK-797・D-98。CI の `rust-pack-checks` が流す。cargo が要る。記録は `docs/testing.md` 5.460） |
| `make test-check-third-pack` | 上の検査自体の回帰テスト（壊した写し 6 通り。CI の `rust-pack-checks` が流す） |
| `make check-engine-zero-diff` | 第 2・第 3 教材の追加でエンジン（`crates/`・`Cargo.toml`・`Cargo.lock`）の差分が 0 行であることを、`docs/engine-zero-diff/*/record.txt`（`base`・`head`・`pack`）の再現で確かめる（`scripts/check-engine-zero-diff.sh`。既定の head は記録の測った HEAD。`--head <rev>` でいまの rev を測る。`--record <dir>` で 1 件に絞る。README の表との食い違いは `record-readme` が FAIL。cargo・通信なし。CI 未組み込み。記録は `docs/engine-zero-diff/review-request/`・`task-breakdown/`、`docs/testing.md` 5.450・5.459・5.467。TASK-752・#2038） |
| `make test-check-engine-zero-diff` | 上の検査自体の回帰テスト（見本の repo。CI の `check` ジョブが流す） |
| `make check-internal-info WORDS=<一覧のパス>` | 社内固有の語（private の spec repo の一覧。`tools/check-internal-info.mjs`）と認証情報の形の公開前の照合（CI 未組み込み。語の一覧は本 repo に置かない。記録は `docs/publish-checks.md`） |
| `make check-internal-info-secrets` | 認証情報の形だけの照合（語の照合は行わない。CI 未組み込み） |
| `make test-check-internal-info` | 上の照合自体の回帰テスト |
| `make inventory-deps` | `Cargo.lock` の依存の取り下げ・所有者の数を crates.io で調べる（`tools/inventory-deps.mjs`。通信が要り数分かかる。CI 未組み込み。手順と記録は `docs/dependency-inventory.md`） |
| `make test-inventory-deps` | 依存の棚卸し自体の回帰テスト（通信なし） |
| `make test-upstream-impact` | 影響する Step の洗い出し道具（`tools/upstream-impact.mjs`。TASK-182）の回帰テスト（通信なし。CI 未組み込み） |
| `make measure` | 3 つの測定（WASM の gzip・初回表示・再描画）を基点つきで流し、束の JSON を出す（遅く、ブラウザを要する） |
| `make test-measure` | 一括測定の束の検証・fail-closed・実行の回帰テスト（遅く、ブラウザを要し、CI・フックには入れない） |
| `make clean-room` | まっさらなコンテナ（公開イメージ・認証情報なし・tar だけを渡す）で `cargo test --locked` と `--workspace` を流し、失敗 0 件・許容外の無視 0 件を判定する。第 2 教材の `fandhe-pack` のビルド・`validate`・基準の IR との一致・`test` の区間（`pack`）も流す（`tools/clean-room.sh`。`run --only pack` で第 2 教材だけ。BUILD-1。TASK-77 1/2。SECOND-18・TASK-754。遅く、docker と通信が要る。PR の CI には入れず、`clean-room.yml` が週 1 回と手動で流す。記録は `docs/testing.md` 5.355・5.452） |
| `make test-clean-room` | 上の判定自体の回帰テスト（docker なし。CI の `check` ジョブが流す） |
| `make check-build-inventory` | `Cargo.lock` の private な依存 0 件とビルド・試験の経路の secret らしい語の参照 0 件の棚卸し検査（通信なし。CI 未組み込み。TASK-77 2/2。記録は `docs/testing.md` 5.358） |
| `make test-check-build-inventory` | 上の検査自体の回帰テスト（見本の repo。CI の `check` ジョブが流す） |
| `make test-measure-result` | 測定の結果の組み立て（`measure_result_json`）が jq 1.7 の文法でも通ることの回帰テスト（速く、ビルドなし。CI の `check` ジョブが流す。#1822） |

変更後は `make check` を通す。Rust を変えたら `make lint`・`make test`・`make check-deps` も通す。版の固定ファイルを変えたら `make check-toolchain` も通す。

## 委譲方針（必読）

main のコンテキストは、対話・計画・判断のために残す。調査と実装は subagent へ委譲し、結論だけを受け取る。
詳細は `.claude/rules/delegation.md`（調査・設計）と `.claude/rules/delegation-impl.md`（作成・編集）。

### main の役割

- ユーザーの意図の確認・計画の作成・承認の取得
- subagent への依頼と、結果の統合・検証
- コミット・PR 作成など、承認が要る操作の実行
- 1 ファイル・数行で済む修正は、main が直接行ってよい

### パスベース切り替え表

| パス | 調査 | 実装 | 適用ルール |
|---|---|---|---|
| `Makefile`・`scripts/*.sh` | `explorer` | `infra-builder` | `makefile.md`・`coding-shell.md` |
| `lefthook.yml`・`scripts/hooks/**` | `explorer` | `infra-builder` | `git-hooks.md`・`coding-shell.md` |
| `.github/workflows/**` | `explorer` | `infra-builder` | `github-actions.md` |
| `.claude/rules/**`・`.claude/agents/**`・`.claude/settings.json`・`.mcp.json` | `explorer` | `dotclaude-author` | `delegation.md`・`security.md` |
| `README.md`・`CONTRIBUTING.md`・`CLAUDE.md`・`docs/architecture.md`・`docs/glossary.md` | `explorer` | `docs-writer` | `japanese-style.md` |
| `Cargo.toml`・`**/*.rs` | `explorer` | 未定義（着手時に `update-claude` で builder を追加） | `coding-rust.md`・`rust-build-profile.md` |
| 外部仕様の確認 | `reference-researcher` | — | `.claude/skills/` のリファレンススキル |
| `.agents/skills/**`・`.claude/skills/**` | — | 編集しない（`contribute-skill` で upstream へ） | — |
| `docs/spec/**` | `explorer` | 編集しない（spec リポジトリ側で変更） | — |

実装後は `test-runner`（検証）→ `reviewer`（レビュー）→ `security-auditor`（PR 作成前）の順に委譲する。

### model 配分表

| 用途 | model tier | alias |
|---|---|---|
| 複雑な横断判断・アーキテクチャ設計 | 最上位 tier | `opus` |
| 調査・生成・実装・レビュー | 標準 tier | `sonnet` |
| 機械的な集計・検査の実行・ドキュメント更新 | 軽量 tier | `haiku` |

Agent の `model:` には、この表の alias だけを書く。最上位 tier は、大規模な設計や複数領域にまたがる判断に限って使う。

## Sub-agents

定義は `.claude/agents/<category>/<name>.md`。

| カテゴリ | subagent_type | model | 役割 |
|---|---|---|---|
| research | `explorer` | `sonnet` | コードベース横断の調査（読み取り専用） |
| research | `reference-researcher` | `sonnet` | 外部仕様・リファレンススキルの調査（読み取り専用） |
| implement | `infra-builder` | `sonnet` | Makefile・scripts・lefthook・GitHub Actions の実装 |
| implement | `dotclaude-author` | `sonnet` | `.claude/rules`・`.claude/agents`・`settings.json`・`.mcp.json` の作成・編集 |
| testing | `test-runner` | `haiku` | `make check`・`make test-hooks` の実行と結果の要約 |
| quality | `reviewer` | `sonnet` | 差分のレビュー（読み取り専用） |
| quality | `security-auditor` | `sonnet` | 秘密情報・インジェクション・CI の権限と供給網の監査（読み取り専用） |
| docs | `docs-writer` | `haiku` | `README.md`・`CLAUDE.md` の更新 |
| specialists | `designer-*`（6 件） | `sonnet` | デザイン系の相談役（読み取りと Web 検索だけ）。一覧は下の「Specialist Agents」 |

エンジンの実装に対応する builder（`rust-builder` 等）と `e2e-runner` は未定義。実装着手時に追加する。

## Specialist Agents

デザイン系のスペシャリスト skill（「スペシャリストスキル」節）を 1 agent 1 skill で包んだ相談役。定義は
`.claude/agents/specialists/<name>.md` で、上流の `init-claude-specialist`（「スペシャリストスキル」節）で生成した。起動時に
frontmatter の `skills` で対応 skill の本文を読み込み、専門領域の質問・相談に答える。`tools` は
`Read`・`Glob`・`Grep`・`WebFetch`・`WebSearch` だけで、編集はしない。main が直接答えず委譲する規約は
`.claude/rules/specialist-delegation.md`。

skill の実体は `make install-skills` で `.agents/skills/` に置く。流す前は `.claude/skills/designer-*` が切れた
symlink のため、sub-agent は skill を読み込めず、一般論で答えずに止まる。

| subagent_type | model | effort | 対応 skill | 相談領域 |
|---|---|---|---|---|
| `designer-ux-research` | `sonnet` | `low` | `designer-ux-research` | ユーザビリティテスト・インタビュー・ヒューリスティック評価 |
| `designer-interaction` | `sonnet` | `low` | `designer-interaction` | 操作感・動き・`prefers-reduced-motion` |
| `designer-web` | `sonnet` | `low` | `designer-web` | 見た目の方向性・色と書体・構図 |
| `designer-typography` | `sonnet` | `low` | `designer-typography` | 和文の組版・行長と行送り |
| `designer-ux-writing` | `sonnet` | `low` | `designer-ux-writing` | 画面の文言 |
| `designer-accessibility` | `sonnet` | `low` | `designer-accessibility` | WCAG 2.2 の監査・キーボードとスクリーンリーダー |

## Rules

定義は `.claude/rules/*.md`。「読み込み」が「常時」のものは毎セッション読み込まれ、それ以外は該当パスの編集時のみ
読み込まれる。

| ファイル | 読み込み | 内容 |
|---|---|---|
| `delegation.md` | 常時 | 調査・設計フェーズの委譲原則・パスベース切り替え・編集しないパス |
| `delegation-impl.md` | 常時 | 作成・編集フェーズの委譲マッピング・実装後の流れ |
| `security.md` | 常時 | 秘密情報の混入防止・インジェクション・供給網・OWASP Top 10 |
| `japanese-style.md` | 常時 | 日本語の文体・表記 |
| `conventional-commits.md` | 常時 | コミット件名・PR タイトルの形式と検証の仕組み |
| `out-of-scope-tracking.md` | 常時 | スコープ外の事項を Issue に記録する流れ |
| `specialist-delegation.md` | 常時 | デザイン系の専門領域の相談を、該当する specialists の sub-agent へ委譲する対応表と起動判断 |
| `pr-scope.md` | 常時 | PR の大きさの目安（レビュアーが一度で判断できる大きさ）・分け方 |
| `coding-shell.md` | `**/*.sh`・`.shellcheckrc` | bash 3.2 互換・クォート・エラー処理・shellcheck |
| `coding-rust.md` | `**/*.rs`・`**/Cargo.toml` | workspace lint・unsafe と `#[allow]` の理由・エラー処理・依存の版固定と向き・検証コマンド |
| `code-comment-style.md` | `**/*.sh`・`Makefile`・`lefthook.yml`・`.github/workflows/**`・`**/*.rs`・`**/*.toml` | コメントに残す内容とファイル種別ごとの形式 |
| `makefile.md` | `Makefile`・`scripts/*.sh` | 薄い入口の方針・ターゲット追加手順・スクリプトの規約 |
| `git-hooks.md` | `lefthook.yml`・`lefthook-local.yml`・`scripts/hooks/**` | フックの時間予算・CI との役割分担・fail-closed |
| `github-actions.md` | `.github/workflows/**` | runner 方針・Rust の toolchain（stable に追従）・必須チェック・発火条件・キャッシュ方針 |
| `rust-build-profile.md` | `Cargo.toml`・`**/Cargo.toml`・`.cargo/**`・`rust-toolchain`・`rust-toolchain.toml` | Rust 導入時の dev プロファイル・`target/` の掃除・CI キャッシュへの影響・toolchain の版（stable に追従） |

## Current Skills

`skills-lock.json` で管理する外部取得物（実体は `.agents/skills/`）。直接編集せず、更新は `update-external.yml`
の日次 PR に任せる。

### 作業スキル（`Fandhe-AI/agent-cli-skills`・16 件）

| 用途 | スキル |
|---|---|
| 計画 | `create-plan` |
| Issue | `create-issue`・`create-issue-tree`・`update-issue-tree` |
| 実装 | `implement-issue`・`implement-issue-tree` |
| レビュー | `implement-review`・`implement-review-pr` |
| コミット・PR | `create-commit`・`create-pr` |
| ドキュメント・コメント | `update-docs`・`comment-code` |
| `.claude/` 体系・リポジトリ設定 | `init-claude`・`update-claude`・`setup-repo-guards` |
| スキルの upstream への貢献 | `contribute-skill` |

### リファレンススキル（`Fandhe-AI/agent-reference-skills`・10 件）

`rust`・`fandhe-frontend`・`playwright`・`make`・`lefthook`・`github-docs`・`editorconfig`・`commitlint`・
`anthropic-claude-code`・`openai-codex`

### スペシャリストスキル（`Fandhe-AI/agent-specialist-skills`・6 件）

画面の使い勝手と見た目の見直し（#2277）に使う、デザイン系の相談役。物理製品・ロゴ・グラフ・WebGL・管理画面・
各社のデザインシステム向けの `designer-*` は、この教材の画面に当たらないため入れていない。

`designer-*` の 6 件は中身が大きいため repo に入れていない（`.gitignore` で追跡外）。使う前に最初に
`scripts/install-skills.sh`（`make install-skills`）を流す。固定した commit から取り、`skills-lock.json` の
`computedHash` と一致したときだけ `.agents/skills/` に置く。流す前の `.claude/skills/designer-*` は切れた symlink
になり、対応する sub-agent（「Specialist Agents」）も skill を読み込めない。

相談役（`.claude/agents/specialists/`）と `.claude/rules/specialist-delegation.md` は、上流の
`init-claude-specialist`（agent-specialist-skills の `a911e1a`）で生成した。生成に一度使うだけなので repo には入れていない。
入れる `designer-*` を変えて作り直すときは、`make install-skills` の後に上流を固定した commit で一時的に取り込んで流し、
取り込んだものは commit しない。

| 観点 | スキル |
| --- | --- |
| ユーザビリティ・ヒューリスティック評価 | `designer-ux-research` |
| 操作感・動き・`prefers-reduced-motion` | `designer-interaction` |
| 見た目の方向性・色と書体・構図 | `designer-web` |
| 和文の組版・行長と行送り | `designer-typography` |
| 画面の文言 | `designer-ux-writing` |
| WCAG 2.2 の監査・キーボードとスクリーンリーダー | `designer-accessibility` |

## Conventions

- **言語**: ユーザーとのやりとり・ドキュメント・コメントは日本語（`japanese-style.md`）
- **Conventional Commits**: コミット件名と PR タイトルは `<type>[(<scope>)][!]: <要約>`（`conventional-commits.md`）
- **フックを回避しない**: `--no-verify`・`LEFTHOOK=0` は使わない。拒否されたら原因を直す
- **承認フロー**: `implement-issue` は計画（`_/local-plans/`）の承認後に実装する。コミット・push・PR・Issue の
  作成は、ユーザーが依頼した場合に行う
- **セキュリティ**: PR 作成前にセキュリティレビューを行い、問題があれば PR を作らない（`security.md`）。
  `.env` は読まない・出力しない
- **二重定義をしない**: 処理の実体は `scripts/` に置き、Makefile・lefthook・CI からはそれを呼ぶ
- **スコープ**: 依頼の範囲外で見つけた問題は直さず、Issue に記録する（`out-of-scope-tracking.md`）
- **検証**: 変更後は `make check` を通す。`scripts/hooks/` を変更したら `make test-hooks` も通す
- **ドキュメントの同期**: 構成・コマンド・CI・ルール・Agent を変えたら、`README.md` と本ファイルの表も更新する

## hooks（settings.json）

| hook | 内容 |
|---|---|
| SessionStart | 日本語・委譲・Conventional Commits・フック回避の禁止・計画承認・`.env` を読まないことのリマインダーを表示する |
| PostToolUse | 設定していない。整形ツール（shfmt 等）を採用しておらず、検査は `make check` と Git hooks が行う |

言語のフォーマッタ（rustfmt 等）を導入したら、PostToolUse の自動整形を検討する。個人用の設定は
`.claude/settings.local.json`（git 管理外）に置く。

## implement-issue-tree の前提

- `gh` CLI が認証済みであること（`gh auth status`）
- `.claude/workflows/implement-issue-tree.js` は、スキル側の実体
  （`../skills/implement-issue-tree/scripts/implement-issue-tree.js`）への相対 symlink。コピーに置き換えない
  （スキルの更新が届かなくなる）
- 一時 worktree は `.claude/worktrees/`、ツリーの状態は `_/issue-trees/` に置かれる（どちらも git 管理外）
- 自動マージ（`autoMerge: true`）は、ruleset `main-protection` が PR HEAD の全チェックを必須にしていることを前提に
  成立する（`.claude/rules/github-actions.md` の「必須チェック」）。起動時は外部 App のチェックを `externalChecks` で宣言する（現在は外部 App が無いため `[]`）。
  ai-review の provider 別チェックだけは必須に入れず、`coveredChecks` の宣言も足す（宣言の全文・条件・根拠は同じ節の 1 か所にだけ書く）

    ```json
    { "parent": 42, "repo": "Fandhe-AI/fandhe-workshop", "autoMerge": true,
      "externalChecks": [] }
    ```

- CI のジョブを追加・改名・削除すると、必須チェックと HEAD のチェックがずれて自動マージが辞退する。ruleset を同じ
  タイミングで更新する

## main ブランチの保護

- `main` へ直接 push はできない（ruleset `main-protection`）。変更は必ずブランチを切り、PR を経由する
- マージは squash のみ。必須チェック 26 件の成功と、レビュースレッドの解決が条件（承認数は 0）
- ruleset・リポジトリ設定の内容は `.claude/rules/github-actions.md`、変更手順は `setup-repo-guards` スキル
