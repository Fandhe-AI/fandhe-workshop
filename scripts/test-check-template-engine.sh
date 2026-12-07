#!/usr/bin/env bash
# scripts/check-template-engine.sh の回帰テスト（`make test-check-template-engine`。CI の check ジョブが流す。#1196）。
#
# 確かめること: 誤用の拒否（2）と、エンジンのビルドの前に止まる拒否（1）が狙った項目の名前つきで出ること。
# ENGINE_REV が無い（L1）・形が崩れた（D1）・エンジンのソースを含む（L3）・commit が手元に無い（R1）・教材パックが無い（R2）。
# 合格の経路は、偽の cargo（偽の fandhe-pack を出す）で流れだけを確かめる。packs/ が雛形の外（兄弟の無い一時
# ディレクトリの写し）で流れること（#1193）と、パックの不合格が R3 で 1 になり診断の行が出ること、pack.vocab の
# 無い IR が R4 で 1 になること（TMPL-16）。本物のエンジンでの合格は `make check-template-engine` を手元で流す。
# E-VOCAB-MISMATCH が雛形の写しで実際に出ることは crates/pack/tests/examples_pack.rs の tmpl16_ が見る。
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

# 偽の cargo は、偽の fandhe-pack を成果物として出す。偽の fandhe-pack は渡されたパスと、写しの親の項目の数を記録し、
# FAKE_RC で終わる（${2} は パック → 雛形 → 写しの親 の順に上る）。compile は IR を出し、FAKE_VOCAB=0 なら
# pack.vocab を欠く。不合格では診断の行を 1 つ出す
BIN="${WORK}/bin"
mkdir "${BIN}"
cat >"${BIN}/fandhe-pack" <<'FAKE'
#!/usr/bin/env bash
if [ "$1" = compile ]; then
  if [ "${FAKE_VOCAB:-1}" = 1 ]; then echo '{"pack":{"vocab":"1.0"}}'; else echo '{"pack":{}}'; fi
  exit 0
fi
parent="$(dirname "$(dirname "$(dirname "$2")")")"
printf '%s %s %s\n' "$1" "$2" "$(ls -A "${parent}" | wc -l | tr -d ' ')" >>"${FAKE_LOG}"
[ "${FAKE_RC:-0}" = 0 ] || echo "workshop.yaml: pack:vocab: E-VOCAB-MISMATCH: fake"
exit "${FAKE_RC:-0}"
FAKE
cat >"${BIN}/cargo" <<FAKE
#!/usr/bin/env bash
printf '%s\n' '{"reason":"compiler-artifact","target":{"name":"fandhe-pack"},"executable":"${BIN}/fandhe-pack"}'
FAKE
chmod +x "${BIN}/fandhe-pack" "${BIN}/cargo"

# run_fake <FAKE_RC>: 偽の道具で流し、終了コードを RC、出力を OUT、記録を LOG に入れる
RC=0
OUT=""
LOG=""
run_fake() {
  LOG="${WORK}/fake-${N}.log"
  : >"${LOG}"
  RC=0
  OUT="$(PATH="${BIN}:${PATH}" FAKE_LOG="${LOG}" FAKE_RC="$1" FAKE_VOCAB="${2:-1}" "${SCRIPT}" --template "${T}" 2>&1)" || RC=$?
}

fresh; run_fake 0
name="packs are tested in an isolated copy of the template"
if [ "${RC}" -ne 0 ]; then
  ng "${name} (exit ${RC}, expected 0)"
elif ! grep -q '^validate .*/packs/minimal-pack ' "${LOG}" || ! grep -q '^test .*/packs/minimal-pack ' "${LOG}"; then
  ng "${name} (validate and test were not run on packs/minimal-pack)"
elif grep -qF " ${T}/" "${LOG}"; then
  ng "${name} (a pack was run in place, not in a copy)"
elif grep -qv ' 1$' "${LOG}"; then
  ng "${name} (the copy has a sibling)"
elif ! printf '%s\n' "${OUT}" | grep -qF "PASS test packs/minimal-pack"; then
  ng "${name} (the report does not name the pack inside the template)"
else
  ok "${name}"
fi

fresh; run_fake 1
name="a failing pack exits 1"
if [ "${RC}" -ne 1 ]; then
  ng "${name} (exit ${RC}, expected 1)"
elif ! printf '%s\n' "${OUT}" | grep -qF "${T}/packs/minimal-pack:R3"; then
  ng "${name} (no R3 on the pack inside the template)"
elif ! printf '%s\n' "${OUT}" | grep -qF "E-VOCAB-MISMATCH: fake"; then
  ng "${name} (the diagnostic line of fandhe-pack is not shown)"
else
  ok "${name}"
fi

fresh; run_fake 0 0
name="a pack without pack.vocab exits 1"
if [ "${RC}" -ne 1 ]; then
  ng "${name} (exit ${RC}, expected 1)"
elif ! printf '%s\n' "${OUT}" | grep -qF "${T}/packs/minimal-pack/workshop.yaml:R4"; then
  ng "${name} (no R4 on the pack inside the template)"
else
  ok "${name}"
fi

if [ "${FAILS}" -ne 0 ]; then
  echo "error: ${FAILS} case(s) failed" >&2
  exit 1
fi
echo "ok: all cases passed" >&2
