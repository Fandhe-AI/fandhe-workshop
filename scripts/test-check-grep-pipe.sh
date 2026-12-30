#!/usr/bin/env bash
# scripts/check-grep-pipe.sh 自体の回帰テスト（`make test-check-grep-pipe` から呼ばれる。CI の check ジョブも流す）。
#
# 判定の範囲: 落とす見本・通す見本を 1 つずつ疑似 repo に置き、終了コードと名指しされる行を確かめる。
# 限界: 走査は字句の照合で、ここに無い書き方（`|&`・変数に入れた grep など）を見つけることは確かめない。
# 落とす見本の grep は ${G}・${Q} から組み立てる（字面で書くと、この試験のファイル自体が検査に掛かるため）。
# 作業ツリーは変えない。出力は TAP 風。終了コード: 0 = 全 pass / 1 = 失敗あり。
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"

reject_args "$(basename "$0")" "$@"
require_cmd rm
require_cmd mktemp
require_cmd cp
require_cmd grep

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "${TMP_DIR}"' EXIT

passed=0
failed=0

# expect <name> <expected> <actual>
expect() {
  if [ "$2" = "$3" ]; then
    echo "ok - $1"
    passed=$((passed + 1))
  else
    echo "not ok - $1 (expected $2, got $3)"
    failed=$((failed + 1))
  fi
}

REPO="${TMP_DIR}/repo"
mkdir -p "${REPO}/scripts" "${REPO}/tools/sub" "${REPO}/template-workshop/.github"
cp "${DIR}/check-grep-pipe.sh" "${DIR}/lib.sh" "${REPO}/scripts/"

# run_check <args...>: 疑似 repo の検査を流し、終了コードを RC に入れる。
run_check() {
  RC=0
  "${REPO}/scripts/check-grep-pipe.sh" "$@" >/dev/null 2>"${TMP_DIR}/stderr.txt" || RC=$?
}

SAMPLE="tools/sub/sample.sh"

# rejects <name> <line> <text>: 見本が終了コード 1 になり、<line> 行目が名指しされること。
rejects() {
  printf '%s\n' "$3" >"${REPO}/${SAMPLE}"
  run_check
  expect "reject: $1" 1 "${RC}"
  local named=no
  if grep -Fq -- "${SAMPLE}:$2: " "${TMP_DIR}/stderr.txt"; then named=yes; fi
  expect "reject: $1: line $2 reported" yes "${named}"
}

# accepts <name> <text>: 見本が終了コード 0 になること。
accepts() {
  printf '%s\n' "$2" >"${REPO}/${SAMPLE}"
  run_check
  expect "accept: $1" 0 "${RC}"
}

G='grep'
Q="${G} -q"

rejects "one-line pipe" 1 "cat f | ${Q} x"
rejects "no spaces around pipe" 1 "cat f|${Q} x"
rejects "pipe at end of line" 2 $'cat f |\n'"  ${Q} x"
rejects "pipe and backslash at end of line" 2 $'cat f | \\\n'"  ${Q} x"
rejects "comment between pipe and grep" 3 $'cat f |\n  # memo\n'"  ${Q} x"
rejects "pipe at start of line" 2 $'cat f \\\n'"  | ${Q} x"
rejects "tab separated" 1 $'cat f\t|\tgrep\t-q\tx'
rejects "--quiet" 1 "cat f | ${G} --quiet x"
rejects "combined short options" 1 "cat f | ${G} -Fq x"
rejects "option before -q" 1 "cat f | ${G} -F -q x"
rejects "variable assignment before grep" 1 "cat f | LC_ALL=C ${Q} x"

accepts "|| grep -q" "false || ${Q} x f"
accepts "|| at end of line" $'false ||\n'"  ${Q} x f"
accepts "comment line" "# cat f | ${Q} x"
accepts "here string" "${Q} x <<<\"\${v}\""
accepts "grep -c" "cat f | grep -c x"

# 行末の `|` で終わるファイルの状態を、次のファイルの 1 行目へ持ち越さないこと。find の順序に依らないよう、2 つを同じ中身にする。
printf '%s\ncat f |\n' "${Q} x f" >"${REPO}/tools/sub/a.sh"
cp "${REPO}/tools/sub/a.sh" "${REPO}/tools/sub/b.sh"
accepts "pipe state does not leak into the next file" ":"
rm -f "${REPO}/tools/sub/a.sh" "${REPO}/tools/sub/b.sh"

# 走査する置き場（tools/ は上の見本で確かめている）と、対象外の拡張子。
for f in scripts/x.sh template-workshop/.github/x.sh; do
  printf '%s\n' "cat f | ${Q} x" >"${REPO}/${f}"
  run_check
  expect "scanned: ${f}" 1 "${RC}"
  rm -f "${REPO}/${f}"
done
printf '%s\n' "cat f | ${Q} x" >"${REPO}/tools/x.txt"
run_check
expect "not scanned: tools/x.txt" 0 "${RC}"

run_check unexpected-arg
expect "unknown argument" 2 "${RC}"

echo "1..$((passed + failed))"
echo "# passed: ${passed}, failed: ${failed}"
[ "${failed}" -eq 0 ]
