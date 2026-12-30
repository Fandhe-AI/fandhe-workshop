---
paths:
  - "Makefile"
  - "scripts/**"
  - "tools/*"
  - "tools/l2/**"
  - "tools/measure/**"
  - "tools/pack-release/**"
  - "tools/browser/choice-journey*.mjs"
  - "tools/browser/choice-journey/**"
  - "tools/browser/keyboard-playthrough*.mjs"
  - "tools/browser/suites/**"
  - "tools/browser/shard-weights.txt"
  - "lefthook.yml"
  - ".github/workflows/**"
  - "docs/testing.md"
  - "docs/measurement.md"
  - "docs/toolchain.md"
  - "template-workshop/**"
  - "package.json"
  - "crates/web/**"
description: >
  make ターゲットの全一覧（検査・試験・ビルド・測定・雛形・配信物の各ターゲットの内容と、CI・フックで流すか）。
  CLAUDE.md には毎回使う基本のコマンドだけを置き、全一覧はここに置く。
  `make test-browser` のブラウザ試験の一覧は make-targets-browser.md・make-targets-browser-2.md に置く。
---

# make ターゲットの一覧

基本のコマンドと変更後に通す検査は `CLAUDE.md` の「コマンド」にある。人向けの説明は `README.md` の「コマンド」。
ターゲットを足す・変えるときは `makefile.md` の手順に従い、この表と `README.md` の表も更新する。
`make test-browser` の行のブラウザ試験の一覧は `make-targets-browser.md`（前半）・`make-targets-browser-2.md`（後半）にある（`tools/browser/**`・`scripts/test-browser.sh`・`docs/testing.md` を触ると読み込まれる）。ブラウザ試験を足す・変えるときはそちらを読む（新しい試験は後半の末尾に足す）。

| コマンド | 内容 |
| --- | --- |
| `make help` | ターゲット一覧 |
| `make doctor` | 開発環境の診断（読み取りのみ） |
| `make setup` | Git hooks の有効化と `.env` の作成（再実行可） |
| `make check` | editorconfig-checker + shellcheck + `… \| grep -q` が無いことの検査 + testdata の参照検査 + 変異の定義の静的検査 + clean-room の無視してよい試験の一覧の照合 + 右の画面の試験の束の定義の検査（ソースは変更しない） |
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
| `make test-ci-ensure-apt-sources` | CI の runner の空の apt の取得元の書き直し（`scripts/ci-ensure-apt-sources.sh`。#2610）自体の回帰テスト（偽のファイル。通信なし。CI の `check` ジョブが流す） |
| `make check-mutation-defs` | 変異の定義の `find` の一意性と `expect-fail` の名前の実在の静的検査（`make check` に含む。cargo 不要） |
| `make test-check-mutation-defs` | 上の静的検査自体の回帰テスト |
| `make check-grep-pipe` | シェルスクリプトに `… \| grep -q` が無いことの静的検査（`make check` に含む） |
| `make test-check-grep-pipe` | 上の静的検査自体の回帰テスト（CI の `check` ジョブが流す） |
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
| `make test-browser` | 前段で `fandhe-pack` の debug ビルドを行い `FANDHE_PACK_BIN` で渡す（TASK-91）。ブラウザ試験の一覧は `.claude/rules/make-targets-browser.md`（前半）と `.claude/rules/make-targets-browser-2.md`（後半）を読む |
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
| `make test-template-build-test` | 雛形の CI の本体（`template-workshop/.github/scripts/build-test.sh`）が、repo の直下から呼んでも別のディレクトリから呼んでも同じ結果になることと、引数・`cargo` の無い・教材パックの無いときの拒否の回帰テスト（偽の `cargo`。ビルドなし。#1197） |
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
| `make measure-pack-check-time` | 合成した大きな教材パック（最小の例の章を `PACK_CHAPTERS` 個に複製）で `fandhe-pack validate`・`test` の時間を基点つきで測り JSON を出す（様式は `docs/measurement.md` §4d。基準は D-164 で未定のため判定しない。`make measure` の束には入れない。TASK-426） |
| `make measure-ir-memory` | 巨大な文字列の IR（1,990 万文字の `pack.title`・ヒントの本文と普通の IR）を配信する設定で開いたときの renderer の RSS の最大値と crash の件数を基点つきで測り JSON を出す（様式は `docs/measurement.md` §4c。crash があれば JSON を出して終了コード 3。`FANDHE_BROWSER_CHANNEL=chrome` で Chrome の原本。`make measure` の束には入れない。TASK-163 1/2） |
| `make test-measure-ir-memory` | 上の測定の様式と fail-closed の回帰テスト（速く、ビルドなし） |
| `make test-measure-wasm-size` | 測定の様式の検証と実ビルドの回帰テスト（遅く、CI・フックには入れない） |
| `make check-generic-words` | エンジンの crate のコードに教材固有の語（語彙の付録 A）が無いことの検査（`tools/check-generic-words.mjs`。CI の `browser-test` が回帰テストとともに流す。#2034） |
| `make test-check-generic-words` | 教材固有の語の検査自体の回帰テスト |
| `make test-rust-test-parts` | Rust の試験の分割（`scripts/test.sh` の `FANDHE_TEST_PART`）と分割の結果のまとめ（`scripts/merge-rust-test-parts.sh`。CI の `rust-test` が呼ぶ）の回帰テスト（cargo の見本。ビルドなし。CI の `check` ジョブが流す） |
| `make test-browser-shards` | ブラウザ試験の分割の割り当て（`scripts/test-browser.sh` の `FANDHE_TEST_SHARD`。重みは `tools/browser/shard-weights.txt`。単独の本は `FANDHE_TEST_SOLO`）と分割の結果のまとめ（`scripts/merge-browser-shards.sh`。CI の `browser-test-results` が呼ぶ）の回帰テスト（ビルド・ブラウザなし。CI の `check` ジョブが流す） |
| `make test-browser-durations` | ブラウザ試験の所要時間の集計（`tools/browser-durations.mjs`。junit から試験ファイルごとの合計を出す。CI の `browser-test` が流す。#2037）の回帰テスト |
| `make check-second-pack` | 第 2 教材の骨格（`template-workshop/examples/review-request/`）の設定値・文書のビューの 5 行・Step 8 つと模範解答 2 通りの行の変化・誤答の 8 場面の規則・誤入力と文面の確認（TASK-746 2/2）・IR のバイト一致・形式 B・学習目標（TASK-747）（TASK-746）・使った拡張点の照合と掲示板教材の写しとの比較（TASK-753。`docs/testing.md` 5.453）・基準値・AR-12 の読みの記録と設定値の一致・AR-8 の読みの記録と属性の形のままであること（ar8-reading。TASK-755）・診断の試験（`scripts/check-second-pack.sh`。TASK-745・TASK-756。`E-PROFILE-NO-INPUT` は compile で確かめる。CI の `rust-pack-checks` が流す。TASK-102。`cargo`・`jq`・`ruby` が要る。TASK-743） |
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
