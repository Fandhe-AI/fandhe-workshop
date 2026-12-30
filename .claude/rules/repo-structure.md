---
paths:
  - "Makefile"
  - "scripts/**"
  - "tools/**"
  - "lefthook.yml"
  - ".github/**"
  - ".claude/**"
  - "docs/**"
  - "template-workshop/**"
  - "testdata/**"
  - "README.md"
  - "CONTRIBUTING.md"
  - "CLAUDE.md"
  - "Cargo.toml"
  - "rust-toolchain.toml"
  - "package.json"
description: >
  リポジトリの構成の詳しい木（scripts/・tools/・docs/・.github/workflows/ などのファイルごとの役割）。
  CLAUDE.md には最上位の短い木だけを置き、ファイルごとの説明はここに置く。
---

# リポジトリの構成（詳細）

最上位の短い木は `CLAUDE.md` の「Repository Structure」にある。構成を変えたら、この木と `CLAUDE.md`・`README.md` の
「構成」も更新する。

```text
.
├── CLAUDE.md                 # Claude Code 向けの要約（毎回読む。この木の短い版を持つ）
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
│   ├── check-grep-pipe.sh    # シェルスクリプトに `… | grep -q` が無いことの静的検査（make check に含む。回帰テストは test-check-grep-pipe.sh）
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
│   ├── test-template-build-test.sh # 雛形の CI の本体（template-workshop/.github/scripts/build-test.sh）の回帰テスト（偽の cargo。呼び出し元の cwd に依らないこと・引数と cargo の無いときの拒否。#1197）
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
│   ├── ci-ensure-apt-sources.sh # CI の runner の ubuntu.sources が 0 バイトのときだけ書き直す（Chromium の導入の前。回帰テストは test-ci-ensure-apt-sources.sh。#2610）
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
├── docs/claude-md-details.md # `CLAUDE.md` から原文のまま移した詳細
├── docs/spec/                # 仕様（private submodule。update = none）
└── _/                        # スキルが使うローカル状態（git 管理外。_/local-plans/ 等）
```
