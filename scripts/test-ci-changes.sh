#!/usr/bin/env bash
# scripts/ci-changes.sh 自体の回帰テスト（`make test-ci-changes` と CI の check から呼ばれる）。
# mktemp -d の下に見本の repo（scripts/ に ci-changes.sh と lib.sh の写しを置く）を作り、base と HEAD の 2 commit で
# 出力（test-hooks-os・run・reason）を確かめる。作業ツリーは変えない。通信なし。
# 確かめること: skip の対象だけの PR だけが run=false になり、それ以外（コードを含む・always-run・symlink・submodule・
# 変更なし・差分を取れない・pull_request 以外のイベント・引用符つきの名前）はすべて run=true になること（fail-safe）。
# 出力は TAP 風。終了コード: 0 = 全 pass / 1 = 失敗あり。
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"

reject_args "$(basename "$0")" "$@"
require_cmd git
require_cmd mktemp
require_cmd rm
require_cmd mkdir
require_cmd ln
require_cmd cp
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "${TMP_DIR}"' EXIT
# 本 repo の作業ツリーで git を動かさないよう、一時ディレクトリへ移ってから見本を作る
cd "${TMP_DIR}"
# 利用者・システムの git の設定（core.quotePath・global な ignore 等）に結果が左右されないよう、見本の repo の設定だけで動かす
export GIT_CONFIG_GLOBAL=/dev/null
export GIT_CONFIG_NOSYSTEM=1

passed=0
failed=0
n=0

# git を作者・署名・フックの影響なしで動かす
g() {
  git -c user.name=test -c user.email=test@example.invalid -c commit.gpgsign=false -c core.hooksPath=/dev/null "$@"
}

# fresh: base の commit だけを持つ見本の repo を作り、そのパスを変数 r に入れる
# （コマンド置換の subshell で呼ぶと n の加算が失われ、同じ repo を使い回すため、呼び出し元の変数に直接入れる）
r=""
fresh() {
  n=$((n + 1))
  r="${TMP_DIR}/repo${n}"
  mkdir -p "${r}/scripts" "${r}/crates/core" "${r}/.claude/rules" "${r}/.agents/skills/x"
  cp "${DIR}/ci-changes.sh" "${DIR}/lib.sh" "${r}/scripts/"
  echo base >"${r}/crates/core/lib.rs"
  echo base >"${r}/.claude/rules/a.md"
  echo base >"${r}/.agents/skills/x/SKILL.md"
  echo base >"${r}/README.md"
  g -C "${r}" init -q
  g -C "${r}" add -A
  g -C "${r}" commit -q -m base
  assert_sample "${r}"
}

# assert_sample <dir>: 見本の repo の根であることを確かめる。外れたら本 repo を書き換えないよう誤用（2）で止める
assert_sample() {
  local top
  case "$1" in
    "${TMP_DIR}"/repo*) ;;
    *)
      echo "error: not a sample repo under the temporary directory: $1" >&2
      exit 2
      ;;
  esac
  top="$(g -C "$1" rev-parse --show-toplevel)" || exit 2
  if [ "$(cd "${top}" && pwd -P)" != "$(cd "$1" && pwd -P)" ]; then
    echo "error: sample repo is not a git top-level: $1" >&2
    exit 2
  fi
}

# commit_all <repo>: 作業ツリーの変更を HEAD の commit にする（利用者の global な ignore に左右されないよう -f で足す）
commit_all() {
  assert_sample "$1"
  g -C "$1" add -A -f
  g -C "$1" commit -q --allow-empty -m head
}

# run_case <name> <repo> <event> <want-run> <want-reason> [<want-os>]
run_case() {
  local name="$1" r="$2" ev="$3" want_run="$4" want_reason="$5" want_os="${6:-}" out rc=0
  out="${TMP_DIR}/out-${n}-$$.txt"
  : >"${out}"
  CI_EVENT_NAME="${ev}" GITHUB_OUTPUT="${out}" bash "${r}/scripts/ci-changes.sh" >/dev/null 2>"${TMP_DIR}/err.txt" || rc=$?
  if [ "${rc}" -eq 0 ] &&
    grep -qx "run=${want_run}" "${out}" &&
    grep -qx "reason=${want_reason}" "${out}" &&
    { [ -z "${want_os}" ] || grep -qxF "test-hooks-os=${want_os}" "${out}"; }; then
    echo "ok - ${name} (run=${want_run} reason=${want_reason})"
    passed=$((passed + 1))
  else
    echo "not ok - ${name} (expected run=${want_run} reason=${want_reason}${want_os:+ os=${want_os}}, exit ${rc}; got: $(tr '\n' ' ' <"${out}"))"
    failed=$((failed + 1))
  fi
}

ubuntu='["ubuntu-latest"]'
both='["ubuntu-latest","macos-latest"]'

fresh
echo changed >>"${r}/.claude/rules/a.md"
echo changed >>"${r}/.agents/skills/x/SKILL.md"
printf '{}\n' >"${r}/skills-lock.json"
echo x >"${r}/CLAUDE.md"
echo x >"${r}/AGENTS.md"
commit_all "${r}"
run_case "skip paths only" "${r}" pull_request false skip-only "${ubuntu}"
run_case "skip paths only on push" "${r}" push true event "${both}"
run_case "skip paths only without event" "${r}" "" true event "${both}"

fresh
g -C "${r}" rm -q .claude/rules/a.md
commit_all "${r}"
run_case "deleting a skip path" "${r}" pull_request false skip-only

fresh
echo changed >>"${r}/.claude/rules/a.md"
echo changed >>"${r}/crates/core/lib.rs"
commit_all "${r}"
run_case "skip path with code" "${r}" pull_request true code "${ubuntu}"

fresh
echo changed >>"${r}/README.md"
commit_all "${r}"
run_case "README is not a skip path" "${r}" pull_request true code

fresh
mkdir -p "${r}/docs"
echo x >"${r}/docs/a.md"
commit_all "${r}"
run_case "docs is not a skip path" "${r}" pull_request true code

fresh
mkdir -p "${r}/sub"
echo x >"${r}/sub/CLAUDE.md"
echo x >"${r}/sub/AGENTS.md"
commit_all "${r}"
run_case "nested CLAUDE.md is not a skip path" "${r}" pull_request true code

fresh
echo x >"${r}/.claude-other"
commit_all "${r}"
run_case "prefix lookalike is not a skip path" "${r}" pull_request true code

fresh
mkdir -p "${r}/.claude/hooks"
echo x >"${r}/.claude/hooks/format.sh"
commit_all "${r}"
run_case "claude hooks always run" "${r}" pull_request true always-run

fresh
echo '{}' >"${r}/.claude/settings.json"
commit_all "${r}"
run_case "claude settings always run" "${r}" pull_request true always-run

fresh
echo '{}' >"${r}/.claude/settings.local.json"
commit_all "${r}"
run_case "claude local settings always run" "${r}" pull_request true always-run

fresh
ln -s a.md "${r}/.claude/rules/link.md"
commit_all "${r}"
run_case "adding a symlink under a skip path" "${r}" pull_request true special-mode

fresh
ln -s SKILL.md "${r}/.agents/skills/x/link.md"
commit_all "${r}"
g -C "${r}" rm -q .agents/skills/x/link.md
commit_all "${r}"
run_case "deleting a symlink under a skip path" "${r}" pull_request true special-mode

fresh
sub="$(g -C "${r}" rev-parse HEAD)"
g -C "${r}" update-index --add --cacheinfo "160000,${sub},.agents/vendored"
g -C "${r}" commit -q -m head
run_case "adding a submodule under a skip path" "${r}" pull_request true special-mode

fresh
echo x >"${r}/.claude/rules/日本語.md"
commit_all "${r}"
run_case "quoted (non-ASCII) name runs" "${r}" pull_request true code

fresh
commit_all "${r}"
run_case "no changes" "${r}" pull_request true empty "${both}"

fresh
run_case "no parent commit (diff fails)" "${r}" pull_request true diff-failed "${both}"

fresh
echo '# changed' >>"${r}/scripts/other.sh"
commit_all "${r}"
run_case "hook path change keeps macOS" "${r}" pull_request true code "${both}"

rc=0
bash "${DIR}/ci-changes.sh" --bogus >/dev/null 2>&1 || rc=$?
if [ "${rc}" -eq 2 ]; then
  echo "ok - unknown argument is a usage error (exit 2)"
  passed=$((passed + 1))
else
  echo "not ok - unknown argument is a usage error (expected exit 2, got ${rc})"
  failed=$((failed + 1))
fi

echo "passed: ${passed}, failed: ${failed}"
[ "${failed}" -eq 0 ]
