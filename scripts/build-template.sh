#!/usr/bin/env bash
# 雛形のビルド: ENGINE_REV の commit のエンジンで雛形の教材パックを compile し、サブパスの下に置ける成果物
# （ページ・WASM・CSS・教材 IR）を出す（`make build-template`。#1190。成果物の形は docs/template-layout.md の 5 節）。
#
# 流れ: 構成の検査 → commit が手元にあること（R1）→ packs/ の教材パックがちょうど 1 つ（R2）→ fandhe-pack のビルド
#   → validate・compile → その commit の tools/build-web.sh（配信する設定）で IR を同梱 → 成果物の形の検査（--dist）
# 遅い（エンジンと wasm のビルド）ため CI・フックには入れない。サブパスの下での解決は make test-template-subpath。
#
# 使い方: scripts/build-template.sh [--template <dir>] [--out <dir>]
#   --out の既定は dist/template-web（作り直す）。それ以外は存在しないか空のディレクトリに限る（build-web.sh が拒否する）
# 終了コード: 0 = 成功 / 1 = 違反・診断あり / 2 = 誤用、またはビルドを完了できない。成果物の root を標準出力に 1 行出す。
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"
# shellcheck source=./lib-template-engine.sh
source "${DIR}/lib-template-engine.sh"
for c in git tar cargo jq find; do
  require_cmd "${c}" || exit 2
done

TEMPLATE="${ROOT_DIR}/template-workshop"
DEFAULT_OUT="${ROOT_DIR}/dist/template-web"
OUT="${DEFAULT_OUT}"
while [ "$#" -gt 0 ]; do
  case "$1:${2:-}" in
    --template:?*) TEMPLATE="$2" ;;
    --out:?*) OUT="$2" ;;
    *)
      echo "usage: $(basename "$0") [--template <dir>] [--out <dir>]" >&2
      exit 2
      ;;
  esac
  shift 2
done
# build-web.sh はエンジンの root で動くため、相対の指定を呼び出し元の cwd 基準の絶対パスにしておく
case "${OUT}" in
  /*) ;;
  *) OUT="${PWD}/${OUT}" ;;
esac
# 既定の出力先は消して作り直すため、dist/ が symlink などでリポの中の dist/ 以外を指すなら外を消さずに拒否する
# （build-web.sh の出力先の守りより前に消すので、ここで守る）
guard_default_out() {
  local root_real dist_real=""
  [ "${OUT}" = "${DEFAULT_OUT}" ] || return 0
  [ -e "${ROOT_DIR}/dist" ] || [ -L "${ROOT_DIR}/dist" ] || return 0
  root_real="$(cd "${ROOT_DIR}" && pwd -P)"
  dist_real="$(cd "${ROOT_DIR}/dist" 2>/dev/null && pwd -P)" || dist_real=""
  if [ "${dist_real}" != "${root_real}/dist" ]; then
    echo "error: refusing to remove ${DEFAULT_OUT}: dist/ does not resolve to ${root_real}/dist" >&2
    exit 2
  fi
}
guard_default_out

rc=0
"${DIR}/check-template-layout.sh" --template "${TEMPLATE}" >&2 || rc=$?
[ "${rc}" -eq 0 ] || exit "${rc}"
template_engine_require_rev "${TEMPLATE}"

# 成果物の IR は 1 つ（ir/main.json）なので教材パックも 1 つに限る。複数を配る形は決まってから足す
PACKS="$(find "${TEMPLATE}/packs" -mindepth 2 -maxdepth 2 -type f -name workshop.yaml)" || {
  echo "error: cannot list packs under ${TEMPLATE}/packs" >&2
  exit 2
}
if [ -z "${PACKS}" ] || [ "$(printf '%s\n' "${PACKS}" | wc -l | tr -d ' ')" != "1" ]; then
  echo "error: ${TEMPLATE}/packs:R2 exactly one pack (packs/*/workshop.yaml) is required to build" >&2
  exit 1
fi
PACK="$(dirname "${PACKS}")"

WORK=""
cleanup() {
  if [ -n "${WORK}" ] && [ -d "${WORK}" ]; then
    rm -rf "${WORK}"
  fi
}
trap cleanup EXIT
WORK="$(mktemp -d)"
template_engine_build "${TEMPLATE}" "${WORK}"

for cmd in validate compile; do
  rc=0
  "${PACK_BIN}" "${cmd}" "${PACK}" >"${WORK}/${cmd}.out" || rc=$?
  case "${rc}" in
    0) ;;
    1)
      echo "error: ${PACK}:R3 fandhe-pack ${cmd} reported diagnostics" >&2
      exit 1
      ;;
    *)
      echo "error: fandhe-pack ${cmd} ${PACK} could not complete (exit ${rc})" >&2
      exit 2
      ;;
  esac
done

# 既定の出力先だけは作り直す。利用者が指定した場所は消さない
guard_default_out
[ "${OUT}" != "${DEFAULT_OUT}" ] || rm -rf "${DEFAULT_OUT}"
mkdir -p "$(dirname "${OUT}")"
# 配信する設定（TEST_HOOKS は空）。ENGINE_REV の版の build-web.sh を使い、手元の版とずらさない
rc=0
(cd "${ENGINE_DIR}" && TEST_HOOKS='' IR_FILE="${WORK}/compile.out" OUT_DIR="${OUT}" \
  CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-${ROOT_DIR}/target}" tools/build-web.sh release) >&2 || rc=$?
if [ "${rc}" -ne 0 ]; then
  echo "error: tools/build-web.sh at ENGINE_REV failed (exit ${rc})" >&2
  exit 2
fi

"${DIR}/check-template-layout.sh" --template "${TEMPLATE}" --dist "${OUT}" >&2
OUT_REAL="$(cd "${OUT}" && pwd -P)"
log "built the template at ${OUT_REAL}"
printf '%s\n' "${OUT_REAL}"
