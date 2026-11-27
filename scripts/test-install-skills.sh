#!/usr/bin/env bash
# scripts/install-skills.sh 自体の回帰テスト（`make test-install-skills` と CI の check から呼ばれる）。
# mktemp -d の下に偽の取得元（git repo）と --root を作って判定する。通信しない。作業ツリーは変えない。
# 出力は TAP 風。終了コード: 0 = 全 pass / 1 = 失敗あり。
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"

reject_args "$(basename "$0")" "$@"
require_cmd git
require_cmd jq
require_cmd shasum
require_cmd mktemp
require_cmd rm
require_cmd mkdir
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "${TMP_DIR}"' EXIT
INSTALL="${DIR}/install-skills.sh"
SKILLS=(designer-accessibility designer-interaction designer-typography designer-ux-research designer-ux-writing designer-web)

# 偽の取得元: 6 件とも SKILL.md（中身 "x\n"）。designer-web だけ references/a.md（中身 "a\n"）を足し、
# 並び順が大文字小文字を無視した順（references/ が SKILL.md より先）であることも判定に入れる。
SRC="${TMP_DIR}/src"
mkdir -p "${SRC}"
git -C "${SRC}" init --quiet
for name in "${SKILLS[@]}"; do
  mkdir -p "${SRC}/skills/${name}"
  printf 'x\n' >"${SRC}/skills/${name}/SKILL.md"
done
mkdir -p "${SRC}/skills/designer-web/references"
printf 'a\n' >"${SRC}/skills/designer-web/references/a.md"
git -C "${SRC}" add -A
git -C "${SRC}" -c user.name=t -c user.email=t@example.invalid commit --quiet -m init
PIN="$(git -C "${SRC}" rev-parse HEAD)"
plain="$(printf 'SKILL.mdx\n' | shasum -a 256 | awk '{print $1}')"
web="$(printf 'references/a.mda\nSKILL.mdx\n' | shasum -a 256 | awk '{print $1}')"

# make_root <dir> <designer-web の hash>: 6 件の computedHash を持つ skills-lock.json を置く
make_root() {
  mkdir -p "$1"
  jq -n --arg p "${plain}" --arg w "$2" '{version: 1, skills: {
    "designer-accessibility": {computedHash: $p}, "designer-interaction": {computedHash: $p},
    "designer-typography": {computedHash: $p}, "designer-ux-research": {computedHash: $p},
    "designer-ux-writing": {computedHash: $p}, "designer-web": {computedHash: $w}}}' >"$1/skills-lock.json"
}

passed=0
failed=0
# run_case <name> <expected-rc> <expected-stderr-substring or ""> <pin> <args...>
run_case() {
  local name="$1" want="$2" needle="$3" pin="$4" rc=0
  shift 4
  INSTALL_SKILLS_SOURCE="${SRC}" INSTALL_SKILLS_PIN="${pin}" \
    "${INSTALL}" "$@" >/dev/null 2>"${TMP_DIR}/err.txt" || rc=$?
  if [ "${rc}" = "${want}" ] && { [ -z "${needle}" ] || grep -q -- "${needle}" "${TMP_DIR}/err.txt"; }; then
    echo "ok - ${name} (exit ${rc})"
    passed=$((passed + 1))
  else
    echo "not ok - ${name} (exit ${rc}, want ${want})"
    sed 's/^/#   /' "${TMP_DIR}/err.txt"
    failed=$((failed + 1))
  fi
}
# check <name> <command...>: 置いた・置かなかったの事後条件
check() {
  local name="$1"
  shift
  if "$@"; then
    echo "ok - ${name}"
    passed=$((passed + 1))
  else
    echo "not ok - ${name}"
    failed=$((failed + 1))
  fi
}

make_root "${TMP_DIR}/good" "${web}"
run_case "hashes match: installs 6 skills" 0 "" "${PIN}" --root "${TMP_DIR}/good"
check "6 skills placed" test "$(find "${TMP_DIR}/good/.agents/skills" -name SKILL.md | wc -l | tr -d ' ')" = 6
check "nested file placed" test -f "${TMP_DIR}/good/.agents/skills/designer-web/references/a.md"
run_case "re-run replaces in place" 0 "" "${PIN}" --root "${TMP_DIR}/good"

make_root "${TMP_DIR}/bad" "${plain}"
run_case "lock mismatch: refuses" 1 "designer-web: computedHash" "${PIN}" --root "${TMP_DIR}/bad"
check "lock mismatch: nothing placed" test ! -e "${TMP_DIR}/bad/.agents"

make_root "${TMP_DIR}/short" "${web}"
run_case "short pin: refuses" 1 "full 40-char sha" "${PIN:0:7}" --root "${TMP_DIR}/short"
check "short pin: nothing placed" test ! -e "${TMP_DIR}/short/.agents"

run_case "unknown arg: usage" 2 "usage:" "${PIN}" --bogus
run_case "root without lock: usage" 2 "skills-lock.json not found" "${PIN}" --root "${TMP_DIR}"

echo "# passed=${passed} failed=${failed}"
[ "${failed}" -eq 0 ]
