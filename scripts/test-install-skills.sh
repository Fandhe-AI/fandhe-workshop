#!/usr/bin/env bash
# scripts/install-skills.sh 自体の回帰テスト（`make test-install-skills` と CI の check から呼ばれる）。
# mktemp -d の下に偽の取得元（git repo）と --root を作って判定する。通信しない。作業ツリーは変えない。
# 範囲外: 実際の取得元と repo の skills-lock.json との照合（通信が要る。make install-skills で確かめる）。
# 出力は TAP 風。終了コード: 0 = 全 pass / 1 = 失敗あり。
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"

reject_args "$(basename "$0")" "$@"
require_cmd git
require_cmd jq
require_cmd mktemp
require_cmd rm
require_cmd mkdir
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "${TMP_DIR}"' EXIT
# git の hook などから起動されたときに、親の repo を指す環境変数を引き継いで本 repo を書き換えないようにする
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_PREFIX GIT_OBJECT_DIRECTORY \
  GIT_ALTERNATE_OBJECT_DIRECTORIES GIT_CONFIG_PARAMETERS GIT_CONFIG_COUNT
INSTALL="${DIR}/install-skills.sh"
SKILLS=(designer-accessibility designer-interaction designer-typography designer-ux-research designer-ux-writing designer-web)

# 期待の hash は skills CLI 1.12.2 の computeSkillFolderHash で下の中身から出した値（2026-12-28）。
# 被験側の計算を写して作り直さない。
plain=81c70399f2661dd9952d849e8cd8d056f6a8dba4238d9afc2e22eee062feae76 # SKILL.md だけ
web=995b71c9cb1a439817d282a963981cede0cd22ef661555c47fcc2e5f0dc21f3b   # designer-web の 1 つ目の commit
web2=9a930a444ca835d4232187cbbf3bdc2933aa110f30a23573ab373905635ec486  # designer-web の 2 つ目の commit

SRC="${TMP_DIR}/src"
mkdir -p "${SRC}"
git -C "${SRC}" init --quiet
git -C "${SRC}" config core.autocrlf false
src_commit() {
  git -C "${SRC}" add -A -f
  git -C "${SRC}" -c user.name=t -c user.email=t@example.invalid -c commit.gpgsign=false commit --quiet -m "$1"
  git -C "${SRC}" rev-parse HEAD
}
for name in "${SKILLS[@]}"; do
  mkdir -p "${SRC}/skills/${name}"
  printf 'x\n' >"${SRC}/skills/${name}/SKILL.md"
done
# designer-web: 下位のファイル（バイト順では SKILL.md が先）・空・末尾改行なし・非 ASCII と空白の名前・
# NUL を含む CRLF。metadata.json と __pycache__ は hash の対象外で、置かれないことも見る。
W="${SRC}/skills/designer-web"
mkdir -p "${W}/references" "${W}/__pycache__"
printf 'a\n' >"${W}/references/a.md"
: >"${W}/references/empty"
printf 'no newline' >"${W}/references/日本 語.md"
printf 'b\0\r\n' >"${W}/references/bin.dat"
printf '{}\n' >"${W}/references/metadata.json"
printf 'c\n' >"${W}/__pycache__/c.pyc"
C1="$(src_commit one)"
printf 'y\n' >"${W}/SKILL.md"
C2="$(src_commit two)"
printf 'x\r\n' >"${W}/references/crlf.md"
C_CRLF="$(src_commit crlf)"
rm "${W}/references/crlf.md"
ln -s ../SKILL.md "${W}/references/link.md"
C_LINK="$(src_commit link)"

# make_root <dir> [jq の式]: 6 件を C1 に固定した version 2 の lock を置き、式で 1 か所を崩す
make_root() {
  local names
  mkdir -p "$1"
  names="$(printf '%s\n' "${SKILLS[@]}")"
  jq -n --arg names "${names}" --arg c "${C1}" --arg p "${plain}" --arg w "${web}" '
    {version: 2, skills: ($names | split("\n") | map({key: ., value: {
      commit: $c, computedHash: (if . == "designer-web" then $w else $p end),
      skillPath: "skills/\(.)/SKILL.md", source: "Fandhe-AI/agent-specialist-skills",
      sourceType: "github"}}) | from_entries)}' |
    jq "${2:-.}" >"$1/skills-lock.json"
}

passed=0
failed=0
# run_case <name> <expected-rc> <expected-stderr-substring or ""> <args...>
run_case() {
  local name="$1" want="$2" needle="$3" rc=0
  shift 3
  INSTALL_SKILLS_SOURCE="${CASE_SOURCE:-${SRC}}" "${INSTALL}" "$@" >/dev/null 2>"${TMP_DIR}/err.txt" || rc=$?
  if [ "${rc}" = "${want}" ] && { [ -z "${needle}" ] || grep -qF -- "${needle}" "${TMP_DIR}/err.txt"; }; then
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
# refuses <name> <expected-stderr-substring> <jq の式>: 崩した lock では終了コード 1 で、何も置かない
refuses() {
  local root
  root="$(mktemp -d "${TMP_DIR}/root.XXXXXX")"
  make_root "${root}" "$3"
  run_case "$1: refuses" 1 "$2" --root "${root}"
  check "$1: nothing placed" test ! -e "${root}/.agents"
}

GOOD="${TMP_DIR}/good"
placed="${GOOD}/.agents/skills/designer-web"
make_root "${GOOD}"
run_case "hashes match: installs 6 skills" 0 "" --root "${GOOD}"
check "6 skills placed" test "$(find "${GOOD}/.agents/skills" -name SKILL.md | wc -l | tr -d ' ')" = 6
check "nested file placed" test -f "${placed}/references/a.md"
check "placed bytes match the source" cmp -s "${placed}/references/bin.dat" <(printf 'b\0\r\n')
check "metadata.json not placed" test ! -e "${placed}/references/metadata.json"
check "__pycache__ not placed" test ! -e "${placed}/__pycache__"
mkdir -p "${placed}" # 上の導入が失敗しても、後続の判定まで進める
printf 'edited\n' >"${placed}/SKILL.md"
printf 'extra\n' >"${placed}/extra.md"
run_case "re-run replaces in place" 0 "" --root "${GOOD}"
check "re-run: local edit reverted" grep -qx x "${placed}/SKILL.md"
check "re-run: extra file removed" test ! -e "${placed}/extra.md"

make_root "${TMP_DIR}/percommit" ".skills[\"designer-web\"] |= (.commit = \"${C2}\" | .computedHash = \"${web2}\")"
run_case "per-skill commit: installs" 0 "" --root "${TMP_DIR}/percommit"
check "per-skill commit: newer content placed" grep -qx y "${TMP_DIR}/percommit/.agents/skills/designer-web/SKILL.md"

refuses "lock mismatch" "designer-web: computedHash" ".skills[\"designer-web\"].computedHash = \"${plain}\""
refuses "commit and hash disagree" "designer-web: computedHash" ".skills[\"designer-web\"].commit = \"${C2}\""
refuses "short commit" "full 40-char sha" ".skills[\"designer-web\"].commit = \"${C1:0:7}\""
refuses "ref name as commit" "full 40-char sha" '.skills["designer-web"].commit = "HEAD"'
refuses "missing commit" "full 40-char sha" 'del(.skills["designer-web"].commit)'
refuses "unknown commit" "is not available" '.skills["designer-web"].commit = "0000000000000000000000000000000000000000"'
refuses "version 1 lock" "must be version 2" '.version = 1'
refuses "non-object skills" "must be version 2" '.skills = []'
refuses "non-object entry" "must be version 2" '.skills["designer-web"] = "x"'
refuses "empty hash" "computedHash in skills-lock.json is missing" '.skills["designer-web"].computedHash = ""'
refuses "missing entry" "designer-web: commit" 'del(.skills["designer-web"])'
refuses "other source" "unexpected source" '.skills["designer-web"].source = "example/other"'
refuses "other skillPath" "unexpected source" '.skills["designer-web"].skillPath = "skills/x/SKILL.md"'
refuses "CRLF text" "CRLF line endings" ".skills[\"designer-web\"].commit = \"${C_CRLF}\""
refuses "symlink in skill" "symlink or special file" ".skills[\"designer-web\"].commit = \"${C_LINK}\""
CASE_SOURCE="${TMP_DIR}/no-such-repo"
refuses "unreachable source" "failed to fetch" '.'
unset CASE_SOURCE

run_case "unknown arg: usage" 2 "usage:" --bogus
run_case "root without lock: usage" 2 "skills-lock.json not found" --root "${TMP_DIR}"

echo "# passed=${passed} failed=${failed}"
[ "${failed}" -eq 0 ]
