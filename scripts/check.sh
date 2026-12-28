#!/usr/bin/env bash
# 非破壊の静的チェック。ソース・設定は変更しない。
# - editorconfig-checker: .editorconfig の宣言（改行・インデント・末尾空白等）への準拠
# - shellcheck: scripts/ と tools/ 配下のシェルスクリプト
# - `… | grep -q` が無いこと: grep -q が先に終わると左が SIGPIPE（141）になり、pipefail の下で一致でも失敗になるため
# - check-testdata-refs.sh: repo の外（兄弟の 03-poc/・prototype/ 等）への相対参照が 0 件であること
#   （testdata/ は写したデータのため、editorconfig-checker と shellcheck の対象外）
# - check-mutation-defs.sh: 変異の定義の find が 1 回だけ現れ、expect-fail の名前が試験に実在すること（静的。cargo 不要）
# - check-ignored-tests.sh: clean-room の ALLOWED_IGNORED が crates/ の #[ignore] の現物と一致すること（静的。cargo・docker 不要）
# - check-right-pane-suite.sh: 右の画面の試験の束の定義の整合（TERM の網羅・ファイルの実在・CI で流れること。静的）
# ツールが無い場合は「未検査で成功」にせず失敗させる。
# 言語固有のチェック（fmt --check・lint・test 等）は派生リポジトリで追記する。
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"

reject_args "$(basename "$0")" "$@"
require_cmd editorconfig-checker
require_cmd shellcheck

cd "${ROOT_DIR}"

log "editorconfig-checker (exclusions: .editorconfig-checker.json)"
editorconfig-checker

log "shellcheck scripts/**/*.sh tools/**/*.sh template-workshop/.github/**/*.sh"
find scripts tools template-workshop/.github -type f -name "*.sh" -print0 | xargs -0 shellcheck

log "no pipe into grep -q (use grep -q ... <<<\"\${var}\")"
# 改行で分けたパイプ（行末の `|`・行頭の `|`）も見る。コメント行は見ない
# shellcheck disable=SC2016 # `$0` は awk の行で、シェルに展開させない
hits="$(find scripts tools template-workshop/.github -type f -name "*.sh" -print0 | LC_ALL=C xargs -0 awk '
  FNR == 1 { piped = 0 }
  /^[[:space:]]*(#|$)/ { next }
  {
    line = (piped ? "|" : "") $0
    if (line ~ /(^|[^|])\|[[:space:]]*([A-Z_]+=[^[:space:]]+[[:space:]]+)*grep[[:space:]]+(-[^[:space:]]+[[:space:]]+)*(-[a-zA-Z]*q|--quiet)/) print FILENAME ":" FNR ": " $0
    piped = line ~ /(^|[^|])\|[[:space:]]*\\?$/
  }')"
if [ -n "${hits}" ]; then
  printf 'error: pipe into grep -q can fail with SIGPIPE under pipefail\n%s\n' "${hits}" >&2
  exit 1
fi
"${DIR}/check-testdata-refs.sh"
"${DIR}/check-mutation-defs.sh"
"${DIR}/check-ignored-tests.sh"
"${DIR}/check-right-pane-suite.sh"
