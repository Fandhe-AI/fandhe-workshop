#!/usr/bin/env bash
# scripts/build-template.sh の回帰テスト（`make test-build-template`。CI の check ジョブが流す。#1190）。
#
# 確かめること: 誤用の拒否（2）と、エンジンのビルドの前に止まる拒否（1）が狙った項目の名前つきで出ること。
# 既定の出力先の親 dist/ が外を指す symlink のとき、外を消さずに拒否すること（scripts/ だけを写した偽の root で流す）。
# 構成の違反（L1）・commit が手元に無い（R1）・packs/ の教材パックが 0 個か 2 個（R2）。
# 合格の経路はエンジンと wasm のビルドが要るため流さない（`make test-template-subpath` を手元で流す）。
# 終了コード: 0 = 全件期待どおり / 1 = 期待と違う件がある
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"
reject_args "$(basename "$0")" "$@"

SCRIPT="${DIR}/build-template.sh"
SRC="${ROOT_DIR}/template-workshop"
for c in git tar grep mkdir rm; do
  require_cmd "${c}" || exit 1
done

WORK="$(mktemp -d)"
trap 'rm -rf "${WORK}"' EXIT

FAILS=0
ok() { echo "ok: $1"; }
ng() {
  echo "not ok: $1" >&2
  FAILS=$((FAILS + 1))
}

# expect <名前> <期待の終了コード> <出力に要る語（無ければ空）> <引数...>
expect() {
  local name="$1" want="$2" word="$3" rc=0 out
  shift 3
  out="$("${SCRIPT}" "$@" 2>&1)" || rc=$?
  if [ "${rc}" -ne "${want}" ]; then
    ng "${name} (exit ${rc}, expected ${want})"
  elif [ -n "${word}" ] && ! printf '%s\n' "${out}" | grep -qF -- "${word}"; then
    ng "${name} (no ${word} in the output)"
  elif printf '%s\n' "${out}" | grep -qF "building fandhe-pack"; then
    ng "${name} (reached the build)"
  else
    ok "${name}"
  fi
}

N=0
# fresh: examples を除いた雛形の写しを作り、ENGINE_REV を手元に必ずある HEAD にする。パスは T に入る
T=""
fresh() {
  N=$((N + 1))
  T="${WORK}/t${N}"
  mkdir "${T}"
  (cd "${SRC}" && tar cf - --exclude ./examples .) | (cd "${T}" && tar xf -)
  git -C "${ROOT_DIR}" rev-parse HEAD >"${T}/ENGINE_REV"
}

expect "unknown argument exits 2" 2 "" --bogus
expect "--template without a value exits 2" 2 "" --template
expect "a missing template directory exits 2" 2 "" --template "${WORK}/none"

expect "--out without a value exits 2" 2 "" --out
fresh; rm "${T}/ENGINE_REV"
expect "ENGINE_REV is missing" 1 ":L1" --template "${T}" --out "${WORK}/out"
fresh; printf '%040d\n' 0 >"${T}/ENGINE_REV"
expect "ENGINE_REV names a commit that is not here" 1 ":R1" --template "${T}" --out "${WORK}/out"
fresh; rm -r "${T}/packs"; mkdir "${T}/packs"
expect "the template has no pack" 1 ":R2" --template "${T}" --out "${WORK}/out"
fresh; cp -R "${T}/packs/minimal-pack" "${T}/packs/second"
expect "the template has two packs" 1 ":R2" --template "${T}" --out "${WORK}/out"
if [ -e "${WORK}/out" ]; then
  ng "a rejected build left ${WORK}/out"
fi

# dist/ が外のディレクトリを指す symlink: 既定の出力先（dist/template-web）を作り直す rm -rf で外を消さない
FAKE="${WORK}/fake-root"
mkdir -p "${FAKE}/scripts" "${WORK}/outside/template-web"
cp "${DIR}/lib.sh" "${DIR}/lib-template-engine.sh" "${SCRIPT}" "${FAKE}/scripts/"
touch "${WORK}/outside/template-web/keep"
ln -s "${WORK}/outside" "${FAKE}/dist"
rc=0
out="$("${FAKE}/scripts/build-template.sh" --template "${WORK}/none" 2>&1)" || rc=$?
if [ ! -e "${WORK}/outside/template-web/keep" ]; then
  ng "dist/ symlinked outside: the outside template-web was removed"
elif [ "${rc}" -ne 2 ] || ! printf '%s\n' "${out}" | grep -qF "refusing to remove"; then
  ng "dist/ symlinked outside is refused before anything (exit ${rc})"
else
  ok "dist/ symlinked outside is refused and the outside is kept"
fi

if [ "${FAILS}" -ne 0 ]; then
  echo "error: ${FAILS} case(s) failed" >&2
  exit 1
fi
echo "ok: all cases passed" >&2
