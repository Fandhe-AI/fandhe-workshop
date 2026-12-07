#!/usr/bin/env bash
# scripts/check-template-engine.sh の回帰テスト（`make test-check-template-engine`。CI の check ジョブが流す。#1196）。
#
# 確かめること: 誤用の拒否（2）と、エンジンのビルドの前に止まる拒否（1）が狙った項目の名前つきで出ること。
# ENGINE_REV が無い（L1）・形が崩れた（D1）・エンジンのソースを含む（L3）・commit が手元に無い（R1）・教材パックが無い（R2）。
# 合格の経路はエンジンのビルドが要るため流さない（`make check-template-engine` を手元で流す）。
# 終了コード: 0 = 全件期待どおり / 1 = 期待と違う件がある
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"
reject_args "$(basename "$0")" "$@"

SCRIPT="${DIR}/check-template-engine.sh"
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

fresh; rm "${T}/ENGINE_REV"
expect "ENGINE_REV is missing" 1 ":L1" --template "${T}"
fresh; printf 'v0.1.0\n' >"${T}/ENGINE_REV"
expect "ENGINE_REV is a version, not a commit" 1 ":D1" --template "${T}"
fresh; mkdir -p "${T}/packs/p/src"; : >"${T}/packs/p/src/lib.rs"
expect "the template contains engine source" 1 ":L3" --template "${T}"
fresh; printf '%040d\n' 0 >"${T}/ENGINE_REV"
expect "ENGINE_REV names a commit that is not here" 1 ":R1" --template "${T}"
fresh; rm -r "${T}/packs"; mkdir "${T}/packs"
expect "the template has no pack" 1 ":R2" --template "${T}"

if [ "${FAILS}" -ne 0 ]; then
  echo "error: ${FAILS} case(s) failed" >&2
  exit 1
fi
echo "ok: all cases passed" >&2
