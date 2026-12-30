#!/usr/bin/env bash
# シェルスクリプトに `… | grep -q` が無いことの静的な検査。
#
# なぜ要るか: grep -q が先に終わると左が SIGPIPE（141）になり、pipefail の下で一致でも失敗になる
#   （.claude/rules/coding-shell.md）。直し方は `grep -q … <<<"${var}"`。
#
# 呼び出し元: scripts/check.sh（make check）、make check-grep-pipe。回帰テストは scripts/test-check-grep-pipe.sh。
# 対象: scripts/・tools/・template-workshop/.github/ 配下の全 .sh。
#   改行で分けたパイプ（行末の `|`・行頭の `|`）も見る。コメント行は見ない。
#
# 終了コード: 0 = 無し / 1 = 有り（該当行を標準エラーに出す） / 2 = 誤用。
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"

reject_args "$(basename "$0")" "$@"
require_cmd find
require_cmd xargs
require_cmd awk
cd "${ROOT_DIR}"

log "no pipe into grep -q (use grep -q ... <<<\"\${var}\")"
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
