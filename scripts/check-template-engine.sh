#!/usr/bin/env bash
# 雛形の ENGINE_REV の commit のエンジンで、雛形の教材パックのビルドと教材テストが通ることの検査
# （`make check-template-engine`。#1196。差し替えの手順は docs/template-layout.md の 3 節）。
#
# 流れ: 構成の検査（check-template-layout.sh。ENGINE_REV の形・エンジンのソースが無いこと）→ commit が手元の git に
#   あること（R1）→ 教材パックが 1 つ以上あること（R2）→ その commit を git archive で取り出して fandhe-pack をビルド
#   → 各パックに validate と test（R3）。教材パックは packs/*/ と examples/*/ の workshop.yaml を持つディレクトリ
# 遅い（エンジンのビルド）ため CI・フックには入れない。R1・R2 までの拒否は回帰テストが確かめる。
#
# 使い方: scripts/check-template-engine.sh [--template <dir>]（既定は template-workshop）
# 終了コード: 0 = 合格 / 1 = 違反あり / 2 = 誤用、または検査を完了できない（fail-closed）。
# 回帰テスト: scripts/test-check-template-engine.sh
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"
for c in git tar cargo jq find; do
  require_cmd "${c}" || exit 2
done

TEMPLATE="${ROOT_DIR}/template-workshop"
case "$#:${1:-}" in
  0:) ;;
  2:--template) TEMPLATE="$2" ;;
  *)
    echo "usage: $(basename "$0") [--template <dir>]" >&2
    exit 2
    ;;
esac

rc=0
"${DIR}/check-template-layout.sh" --template "${TEMPLATE}" || rc=$?
[ "${rc}" -eq 0 ] || exit "${rc}"

# 形は D1 で確かめ済み（40 桁の小文字の 16 進と、末尾の改行 1 つまで）
REV="$(cat "${TEMPLATE}/ENGINE_REV")"
if ! git -C "${ROOT_DIR}" cat-file -e "${REV}^{commit}" 2>/dev/null; then
  echo "error: ${TEMPLATE}/ENGINE_REV:R1 the commit is not in this repository (fetch it, or fix ENGINE_REV)" >&2
  exit 1
fi

# packs は L1 で在ることを確かめ済み。examples は任意の項目
ROOTS=("${TEMPLATE}/packs")
[ ! -d "${TEMPLATE}/examples" ] || ROOTS+=("${TEMPLATE}/examples")
PACKS="$(find "${ROOTS[@]}" -mindepth 2 -maxdepth 2 -type f -name workshop.yaml)" || {
  echo "error: cannot list packs under ${TEMPLATE} (check incomplete)" >&2
  exit 2
}
if [ -z "${PACKS}" ]; then
  echo "error: ${TEMPLATE}:R2 no pack (packs/*/workshop.yaml or examples/*/workshop.yaml) to test" >&2
  exit 1
fi

WORK=""
cleanup() {
  if [ -n "${WORK}" ] && [ -d "${WORK}" ]; then
    rm -rf "${WORK}"
  fi
}
trap cleanup EXIT
WORK="$(mktemp -d)"
mkdir "${WORK}/engine"
git -C "${ROOT_DIR}" archive --format=tar "${REV}" >"${WORK}/engine.tar"
tar -xf "${WORK}/engine.tar" -C "${WORK}/engine"

log "building fandhe-pack at ${REV}"
# 依存の再ビルドを避けるため、target は手元の既定と共有する。cargo は中身の違う同名の crate を区別する
messages="$(cd "${WORK}/engine" && CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-${ROOT_DIR}/target}" \
  cargo build --locked -p fandhe-workshop-pack --bin fandhe-pack --message-format=json-render-diagnostics)" || {
  echo "error: could not build fandhe-pack at ENGINE_REV" >&2
  exit 2
}
BIN="$(printf '%s\n' "${messages}" | jq -r 'select(.reason == "compiler-artifact" and .target.name == "fandhe-pack" and .executable != null) | .executable')"
if [ -z "${BIN}" ] || [ "$(printf '%s\n' "${BIN}" | wc -l | tr -d ' ')" != "1" ] || [ ! -x "${BIN}" ]; then
  echo "error: could not resolve a single fandhe-pack executable from cargo output" >&2
  exit 2
fi

FAILS=0
while IFS= read -r f; do
  p="$(dirname "${f}")"
  for cmd in validate test; do
    rc=0
    "${BIN}" "${cmd}" "${p}" >/dev/null || rc=$?
    case "${rc}" in
      0) echo "PASS ${cmd} ${p#"${TEMPLATE}"/}" ;;
      1)
        echo "error: ${p}:R3 fandhe-pack ${cmd} reported diagnostics or failures" >&2
        FAILS=$((FAILS + 1))
        ;;
      *)
        echo "error: fandhe-pack ${cmd} ${p} could not complete (exit ${rc})" >&2
        exit 2
        ;;
    esac
  done
done <<<"${PACKS}"

if [ "${FAILS}" -ne 0 ]; then
  echo "error: ${FAILS} failure(s) with the engine at ENGINE_REV" >&2
  exit 1
fi
echo "ok: the template builds and tests with the engine at ENGINE_REV" >&2
