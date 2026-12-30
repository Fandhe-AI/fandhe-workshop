#!/usr/bin/env bash
# Make を介さない操作一覧。`make help` は Makefile の `## ` コメントから
# 機械的に生成されるのに対し、本ファイルは手動で保守する一覧であり、
# 両者を自動で同期する仕組みは無い。Makefile のターゲットを追加・改名・
# 削除したら同じ変更で本ファイルも更新すること。
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"

reject_args "$(basename "$0")" "$@"

cat <<'EOF'
このリポジトリの操作と、Make を使わずに直接実行する方法:

  help                         scripts/help.sh                         この一覧を表示する
  doctor                       scripts/doctor.sh                       開発環境を診断する（読み取りのみ。何も導入・修復しない）
  setup                        scripts/setup.sh                        Git hooks 有効化と .env 雛形の配置（再実行しても安全）
  check                        scripts/check.sh                        editorconfig-checker + shellcheck + grep -q へのパイプが無いことの検査 + testdata の参照検査（ソースは変更しない）
  test-hooks                   scripts/hooks/test-hooks.sh             フックスクリプト自体の回帰テスト（bash + git のみ）
  lint                         scripts/lint.sh                         Rust の fmt check + clippy + web の wasm32 clippy + cargo doc（警告をエラー扱い。ソースは変更しない）
  fmt                          cargo fmt --all                         Rust のソースを rustfmt で整形する（ソースを変更する）
  test                         scripts/test.sh                         Rust の native 試験（web を含む全 crate）
  check-deps                   scripts/check-crate-deps.sh             crate 間の依存の向きを cargo metadata で検査する
  test-check-deps              scripts/test-check-crate-deps.sh        依存の向きの検査自体の回帰テスト
  check-license                scripts/check-license.sh                全 crate の license が MIT OR Apache-2.0 で、直下に 2 つのライセンスの本文があることを検査する
  test-check-license           scripts/test-check-license.sh           ライセンス表記の検査自体の回帰テスト
  check-no-egress              scripts/check-no-egress.sh              依存に通信・学習分析の手段（crate・web-sys の feature・npm の依存）と初回に持たない機能（EXT-1〜EXT-3）が無いことを検査する
  check-no-egress-dist         scripts/check-no-egress.sh              配信物（先に make build-web）に通信の手段と初回に持たない機能が無いことを検査する
  test-check-no-egress         scripts/test-check-no-egress.sh         通信の手段の検査自体の回帰テスト（ビルドなし）
  check-testdata               scripts/check-testdata-refs.sh          repo の外への相対参照が 0 件であることを検査する
  test-check-testdata          scripts/test-check-testdata-refs.sh     参照の検査自体の回帰テスト
  check-sibling-free           scripts/check-sibling-free.sh           兄弟の 03-poc/prototype と docs/spec の中身が無いことを検査する（BUILD-14。CI 用）
  test-check-sibling-free      scripts/test-check-sibling-free.sh      兄弟なしの前提の検査自体の回帰テスト
  install-skills               scripts/install-skills.sh               デザイン系のスキル 6 件を固定した commit から取って .agents/skills に置く（通信する）
  test-install-skills          scripts/test-install-skills.sh          上の取得スクリプト自体の回帰テスト（通信なし）
  test-ci-changes              scripts/test-ci-changes.sh              CI の変更の判定（ci-changes.sh）自体の回帰テスト（通信なし）
  test-ci-ensure-apt-sources   scripts/test-ci-ensure-apt-sources.sh   CI の空の apt の取得元の書き直し（ci-ensure-apt-sources.sh）自体の回帰テスト（通信なし）
  check-mutation-defs          scripts/check-mutation-defs.sh          変異の定義の find の一意性と expect-fail の名前の実在を静的に検査する
  test-check-mutation-defs     scripts/test-check-mutation-defs.sh     変異の定義の静的検査自体の回帰テスト
  check-grep-pipe              scripts/check-grep-pipe.sh              シェルスクリプトに grep -q へのパイプが無いことを静的に検査する
  test-check-grep-pipe         scripts/test-check-grep-pipe.sh         上の静的検査自体の回帰テスト
  check-ignored-tests          scripts/check-ignored-tests.sh          clean-room の無視してよい試験の一覧と #[ignore] の現物のずれを静的に検査する
  test-check-ignored-tests     scripts/test-check-ignored-tests.sh     上の静的検査自体の回帰テスト
  check-right-pane-suite       scripts/check-right-pane-suite.sh       右の画面の試験の束の定義を静的に検査する
  test-check-right-pane-suite  scripts/test-check-right-pane-suite.sh  上の静的検査自体の回帰テスト
  test-right-pane              scripts/test-right-pane.sh              右の画面の試験の束を 1 つの回帰として流す（遅い。ブラウザが要る）
  check-dom-reads              tools/check-deps.sh                     web crate が DOM の値を読まないこと（例外は件数固定）を検査する
  test-check-dom-reads         scripts/test-check-dom-reads.sh         DOM 読み取りの検査自体の回帰テスト
  check-frontend-bump          scripts/check-frontend-bump.sh          版上げ PR の受け入れ確認 (4)(5) の関門（feature の明示・変えてはいけないファイル）を検査する（(3) は CI の wasm-gzip）
  test-check-frontend-bump     scripts/test-check-frontend-bump.sh     版上げの受け入れ確認の関門自体の回帰テスト（模擬の版上げ）
  update-test-counts           scripts/update-test-counts.sh           試験の件数の期待値を実測で書き直す（遅い。ブラウザ試験も流す）
  check-toolchain              scripts/check-toolchain.sh              固定ファイルの版と docs/toolchain.md の一致（Rust は channel が stable）を検査する
  test-check-toolchain         scripts/test-check-toolchain.sh         ツールチェーンの一致の検査自体の回帰テスト
  check-workflow-secrets       scripts/check-workflow-secrets.sh       ci.yml が secret を参照していないことを検査する
  test-check-workflow-secrets  scripts/test-check-workflow-secrets.sh  secret 参照の検査自体の回帰テスト
  check-fork-ci                scripts/check-fork-ci.sh                fork が secret 無しでも CI を通せる構成であることをパーサで検査する（A〜C。D は教材 repo 用で指定時のみ）
  test-check-fork-ci           scripts/test-check-fork-ci.sh           fork CI 検査自体の回帰テスト
  check-template-layout        scripts/check-template-layout.sh        雛形が構成の定義（docs/template-layout.md 版 2）に適合することを検査する（#1186）
  test-check-template-layout   scripts/test-check-template-layout.sh   雛形の構成の検査自体の回帰テスト
  check-template-engine        scripts/check-template-engine.sh        雛形の ENGINE_REV のエンジンで教材パックをビルド・教材テストする（遅い。#1196）
  test-check-template-engine   scripts/test-check-template-engine.sh   上の検査の拒否の回帰テスト（ビルドなし）
  build-template               scripts/build-template.sh               雛形の ENGINE_REV のエンジンでサブパスの下に置ける成果物を dist/template-web に出す（遅い。#1190）
  test-build-template          scripts/test-build-template.sh          上のビルドの拒否の回帰テスト（ビルドなし）
  test-template-subpath        scripts/test-template-subpath.sh        雛形の成果物のサブパスでの解決と直接リンクのブラウザ試験（遅い）
  test-template-update         scripts/test-template-update.sh         雛形の更新手順を見本の教材 repo で流す回帰テスト（#1207）
  test-template-add-pack       scripts/test-template-add-pack.sh       雛形に教材を足して validate・test し、エンジンの差分 0 行を確かめる（遅い。#1188）
  check-template-docs          scripts/check-template-docs.sh          雛形のリンクの commit の固定とリンク切れ 0 件を検査する（#1200）
  test-check-template-docs     scripts/test-check-template-docs.sh     雛形のリンクの検査自体の回帰テスト
  test-template-build-test     scripts/test-template-build-test.sh     雛形の CI の本体の回帰テスト（偽の cargo。#1197）
  build-web                    tools/build-web.sh                      web を wasm にビルドして dist/web に配る一式を作る（TEST_HOOKS=1 は試験用）
  test-build-web               scripts/test-build-web.sh               build-web の受入基準を実ビルドで検査する
  build-l2                     tools/build-l2.mjs                      L2 の配布物（zip）を作る（L2_SERVER に miniserve が要る。先に make build-web。L2_PLATFORM=windows-x64 で Windows 向け）
  test-build-l2                scripts/test-build-l2.sh                build-l2 の回帰テスト（合成の配信物。ビルドなし）
  update-l2                    tools/update-l2.mjs                     既存の L2 の配布物（L2_ZIP）の site/ だけを新しい配信物に差し替えた zip を作る（先に make build-web。手順は docs/l2-update-procedure.md。TASK-116）
  test-update-l2               scripts/test-update-l2.sh               update-l2 の回帰テスト（合成の配信物。ビルド・通信なし）
  test-l2-run                  scripts/test-l2-run.sh                  L2 の配布物を Rust のない模擬環境で展開・起動し、ブラウザで CH-0〜CH-1 を 3 回完走し、待ち受けが 127.0.0.1 だけであることと起動の時間・L1 と L2 の 9 回の結果の一致（DLV-15）、固定の入力列での比較と履歴の ops に揺れる欄が無いこと（TASK-114 2/2）・L1 と L2 の 2 か所と別名 localhost のオリジンの分離（DLV-16。TASK-115）も確かめる（L2_SERVER 必須。遅い）
  check-delivery               tools/check-delivery.sh                 配信物（先に make build-web）に試験用の口が無いことを検査する（--control は直接実行）
  test-check-delivery          scripts/test-check-delivery.sh          配信検査自体の回帰テスト（実ビルドを行うため遅い）
  serve                        node tools/serve.mjs                    dist/web をサブパスの下で gzip つきで配る（--dir --base --port --no-gzip --gzip-level）
  test-serve                   scripts/test-serve.sh                   配信サーバ（tools/serve.mjs）の試験（node:test）
  check-generic-words          tools/check-generic-words.mjs           エンジンの crate のコードに教材固有の語（語彙の付録 A）が無いことを検査する（CI の browser-test が流す）
  test-check-generic-words     scripts/test-check-generic-words.sh     教材固有の語の検査自体の回帰テスト
  test-browser-durations       scripts/test-browser-durations.sh       ブラウザ試験の所要時間の集計の回帰テスト
  check-second-pack            scripts/check-second-pack.sh            第 2 教材の骨格の設定値・Step 群と模範解答・誤答の 8 場面の規則・誤入力と文面の確認（TASK-746 2/2）・IR のバイト一致・形式 B・学習目標（TASK-747）・使った拡張点の照合と掲示板教材の写しとの比較（TASK-753）・基準値・診断の試験（CI の rust-pack-checks が流す。cargo・jq・ruby が要る）
  test-check-second-pack       scripts/test-check-second-pack.sh       上の試験自体の回帰テスト（変異を入れた写し。やや遅い。CI の rust-pack-checks が流す）
  check-second-pack-repro      scripts/check-second-pack-repro.sh      公開の資料だけで作者が書いた第 2 教材の写し（docs/second-pack-repro）の validate・test・設定値・件数・IR のバイト一致の検査（TASK-413 1/2・2/2。CI の rust-pack-checks が流す。cargo が要る）
  test-check-second-pack-repro scripts/test-check-second-pack-repro.sh 上の検査自体の回帰テスト（変異を入れた写し。やや遅い）
  check-third-pack             scripts/check-third-pack.sh             3 本目の教材（task-breakdown）の validate の診断 0 件・test の全件合格・R-22／R-21 の 0 の検査（TASK-797。CI の rust-pack-checks。cargo が要る）
  test-check-third-pack        scripts/test-check-third-pack.sh        上の検査自体の回帰テスト（壊した写し。CI の rust-pack-checks）
  check-engine-zero-diff       scripts/check-engine-zero-diff.sh       第 2・第 3 教材の記録（record.txt の測った HEAD）を再現しエンジンの差分が 0 行かを確認。--head <rev> でいまの rev を測る（TASK-752・#2038。CI 未組み込み）
  test-check-engine-zero-diff  scripts/test-check-engine-zero-diff.sh  上の検査自体の回帰テスト（見本の repo）
  check-internal-info          tools/check-internal-info.mjs           社内固有の語（WORDS=<一覧のパス>）と認証情報の形を照合する（CI 未組み込み）
  check-internal-info-secrets  tools/check-internal-info.mjs           認証情報の形だけを照合する（語の照合は行わない。CI 未組み込み）
  test-check-internal-info     scripts/test-check-internal-info.sh     公開前の照合自体の回帰テスト
  inventory-deps               tools/inventory-deps.mjs                Cargo.lock の依存の取り下げ・所有者の数を調べる（通信が要り数分かかる。CI 未組み込み）
  test-inventory-deps          scripts/test-inventory-deps.sh          依存の棚卸し自体の回帰テスト（通信なし）
  test-upstream-impact         scripts/test-upstream-impact.sh         影響する Step の洗い出し道具の回帰テスト（通信なし。CI 未組み込み）
  test-browser                 scripts/test-browser.sh                 ブラウザ試験（Playwright の共通ヘルパ + 最小の画面 + keydown + 対照の自己確認。FANDHE_BROWSER_CHANNEL=chrome で原本）
  test-browser-shards          scripts/test-browser-shards.sh          ブラウザ試験の分割の割り当てと分割の結果のまとめの回帰テスト（ビルドなし）
  test-rust-test-parts         scripts/test-rust-test-parts.sh         Rust の試験の分割と分割の結果のまとめの回帰テスト（cargo の見本。ビルドなし）
  test-build-pack-bin          scripts/test-build-pack-bin.sh          fandhe-pack の前提バイナリの解決が CARGO_TARGET_DIR に追従することの回帰テスト（遅い）
  build-pack-release           scripts/build-pack-release.sh           fandhe-pack の配布用の実行ファイルをビルドし、アーキテクチャの検査・動的リンク先の検査（macOS は libSystem だけ）・煙試験・梱包（依存のライセンス文 THIRD-PARTY-LICENSES 同梱）・展開した配布物での validate・test・sha256 まで行う（既定 aarch64-apple-darwin）
  test-build-pack-release      scripts/test-build-pack-release.sh      配布用の実行ファイルの作成スクリプトの回帰テスト（偽の実行ファイル。ビルドなし）
  build-pack-preview           scripts/build-pack-preview.sh           エンジンの配信物を同梱した fandhe-pack（preview が動くビルド）を作り、実行ファイルのパスを出す
  test-build-pack-preview      scripts/test-build-pack-preview.sh      上の作成スクリプトの回帰テスト（誤用の拒否。ビルドなし）
  check-choice-journey         scripts/check-choice-journey.sh         入力欄のない教材の完走の道具を設定ファイルで流す（CHOICE_JOURNEY_CONFIG=<path> で 1 本に絞る。遅い）
  test-check-choice-journey    scripts/test-check-choice-journey.sh    上の入口の回帰テスト（誤用の拒否・偽の node。ビルドなし）
  check-keyboard-playthrough   scripts/check-keyboard-playthrough.sh   教材の通し 1 本をキーボードだけで流す（PACK=<dir> PLAYTHROUGH=<id> 必須。遅い）
  test-check-keyboard-playthrough scripts/test-check-keyboard-playthrough.sh 上の入口の回帰テスト（誤用の拒否。ビルドなし）
  test-keydown-control         scripts/test-keydown-control.sh         action-keydown を外した写しで keydown の試験が正しい理由で失敗することの対照（遅い）
  test-chapter-key-control     scripts/test-chapter-key-control.sh     鍵を修正前の固定の文字列にした写しで章の試験が正しい理由で失敗することの対照（遅い）
  test-ime-sync-control        scripts/test-ime-sync-control.sh        反映の変換中の除外を外した写しで IME の試験が正しい理由で失敗することの対照（遅い）
  test-ime-composing-control   scripts/test-ime-composing-control.sh   変換中の除外から Enter・Esc を外した写し（M1・M3）で ime-sentences を流し、M1 が誤送信の印つきで失敗し M3 が記録どおり生き残ることの対照（遅い）
  test-lib-ime-control         scripts/test-lib-ime-control.sh         上の対照の判定と定義の解決の回帰テスト（ビルドなし）
  check-mutations              scripts/check-mutations.sh             変異注入の検査（誤りを入れると対応する試験が失敗することの確認。遅い）
  test-check-mutations         scripts/test-check-mutations.sh         変異注入の検査自体の回帰テスト
  check-wasm-size              scripts/check-wasm-size.sh              配信する設定の WASM の gzip -9 が 1 MB 以下であることの関門（遅い。CI の browser-test）
  test-check-wasm-size         scripts/test-check-wasm-size.sh         大きさの関門自体の回帰テスト（ビルドなし）
  measure-wasm-size            tools/measure/wasm-size.sh              WASM の gzip -9 の大きさを基点つきで測り JSON を出す
  test-measure-wasm-size       scripts/test-measure-wasm-size.sh       wasm-size の様式検証と実ビルドの回帰テスト（遅い）
  measure                      tools/measure/all.sh                    3 つの測定（WASM の gzip・初回表示・再描画）を基点つきで流し JSON を出す（遅い・要ブラウザ）
  measure-history-size         tools/measure/history-size.sh           2 周分の履歴の大きさと Changed の割合を基点つきで測り JSON を出す
  measure-log-items            tools/measure/log-items.sh              2 周分の通しでの右のログの項目数（最大）を基点つきで測り JSON を出す
  measure-pack-check-time      tools/measure/pack-check-time.sh        合成した大きな教材パックで validate・test の時間を基点つきで測り JSON を出す
  measure-ir-memory            tools/measure/ir-memory.sh              巨大な文字列の IR を開いたときの renderer の RSS の最大値と crash の件数を基点つきで測り JSON を出す
  test-measure-ir-memory       scripts/test-measure-ir-memory.sh       上の測定の様式と fail-closed の回帰テスト（速い・ビルドなし）
  measure-first-paint-direct   tools/measure/first-paint-direct.sh     IR つきの直接リンクで操作できるまでの初回表示を 10 回測り JSON を出す（3 秒超は終了コード 3。遅い・要ブラウザ）
  check-first-paint-direct     scripts/check-first-paint-direct.sh     初回表示の 3 秒の目安（超過は警告だけで 0。遅い・要ブラウザ。CI の browser-test）
  test-measure                 scripts/test-measure.sh                一括測定の様式検証と実行の回帰テスト（遅い・要ブラウザ）
  test-measure-result          scripts/test-measure-result.sh          測定の結果の組み立てが jq 1.7 の文法でも通ることの確認（速い・ビルドなし）
  clean-room                   tools/clean-room.sh                     まっさらなコンテナで cargo test（既定と --workspace）を流して判定する（遅い・docker と通信が要る。PR の CI には入れない。clean-room.yml が週 1 回と手動で流す）
  test-clean-room              scripts/test-clean-room.sh              まっさらなコンテナの試験の判定自体の回帰テスト（docker なし）
  check-build-inventory        scripts/check-build-inventory.sh        ビルド・試験の経路の棚卸し（private な依存 0 件・secret らしい語 0 件。通信なし。CI 未組み込み）
  test-check-build-inventory   scripts/test-check-build-inventory.sh   上の棚卸し検査自体の回帰テスト（見本の repo）

Git hooks（lefthook.yml から呼ばれる。直接実行も可）:

  scripts/hooks/secret-scan.sh          staged 差分の簡易シークレット検知
  scripts/hooks/commit-msg-check.sh F   コミットメッセージ F の Conventional Commits 検証

`make <target>` は上記と同じコマンドを呼ぶだけの薄い入口であり、
処理の定義は scripts/ 側にのみ存在する。
EOF
