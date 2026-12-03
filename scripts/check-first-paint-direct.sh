#!/usr/bin/env bash
# 初回表示（IR つきの直接リンクで操作できるまで。DLV-5）の 3 秒を見る CI の目安（TASK-108 2/2。make check-first-paint-direct・
# CI の browser-test から呼ばれる）。必須の関門ではない: 3 秒を超えても失敗にせず、GitHub Actions の警告の注記を出して 0 で終わる。
# 共有の runner は回線の絞りと CPU の揺れが基準端末 A と違い、超過が変更の退行とは限らないため（docs/measurement.md §9）。
#
# 使い方: scripts/check-first-paint-direct.sh [--result <json-file>]
#   引数なし: tools/measure/first-paint-direct.sh で 10 回測り、その結果を判定する。SKIP_WASM_OPT は呼び出し元の値を渡す。
#   --result: 測定せず、渡された結果 JSON だけを判定する（回帰テスト scripts/test-measure-result.sh 用。CI は渡さない）。
# 判定は tools/measure/lib.sh の measure_first_paint_direct_verdict（中央値・最大とも 3,000,000 us 以内。値から計算し直す）。
#
# 出力: 標準出力に判定に使った JSON。標準エラーに 1 行の要約と、超過時は ::warning:: の注記。
# 終了コード: 0 = 3 秒以内、または超過（警告だけ） / 1 = 測定の失敗か、結果の形の不正（目安でも fail-closed） / 2 = 誤用。
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"
# shellcheck source=../tools/measure/lib.sh
source "${ROOT_DIR}/tools/measure/lib.sh"

require_cmd jq
require_cmd mktemp
require_cmd rm

usage() {
  echo "usage: $(basename "$0") [--result <json-file>]" >&2
  exit 2
}
RESULT_FILE=""
if [ "$#" -gt 0 ]; then
  if [ "$#" -ne 2 ] || [ "$1" != "--result" ]; then usage; fi
  RESULT_FILE="$2"
fi

TMP="$(mktemp -d "${TMPDIR:-/tmp}/fandhe-check-first-paint.XXXXXX")"
trap 'rm -rf "${TMP}"' EXIT

if [ -z "${RESULT_FILE}" ]; then
  RESULT_FILE="${TMP}/result.json"
  RC=0
  "${ROOT_DIR}/tools/measure/first-paint-direct.sh" >"${RESULT_FILE}" || RC=$?
  # 3 は「測れたが超過」で JSON がある。それ以外の非 0 は測定の失敗。
  if [ "${RC}" -ne 0 ] && [ "${RC}" -ne 3 ]; then
    echo "error: first-paint-direct measurement failed (exit ${RC})" >&2
    exit 1
  fi
fi

VERDICT=0
measure_first_paint_direct_verdict "${RESULT_FILE}" || VERDICT=$?
if [ "${VERDICT}" -ne 0 ] && [ "${VERDICT}" -ne 3 ]; then exit 1; fi

cat "${RESULT_FILE}"
SUMMARY="$(jq -r '"operable median \(.measurements[] | select(.name == "first_paint_direct_operable_median") | .value / 1000) ms / max \(.measurements[] | select(.name == "first_paint_direct_operable_max") | .value / 1000) ms (guide 3000 ms) / commit \(.baseline.commit.sha) / wasm-opt applied: \(.baseline.wasm_opt.applied)"' "${RESULT_FILE}")"
if [ "${VERDICT}" -eq 3 ]; then
  # 目安の超過。失敗にしない（必須にするかは人が決める。docs/measurement.md §9）。
  # title にカンマを入れない（GitHub Actions が属性の区切りとして読み、題が途中で切れる）。
  echo "::warning title=first paint over 3 s (guide only)::${SUMMARY}" >&2
else
  log "first paint within 3 s: ${SUMMARY}"
fi
