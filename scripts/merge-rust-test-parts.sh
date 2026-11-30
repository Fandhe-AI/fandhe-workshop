#!/usr/bin/env bash
# Rust の試験の分割（ci.yml の rust-test-part）の結果を 1 つのログにまとめ、取りこぼしが無いことを確かめる
# （ci.yml の rust-test ジョブから呼ばれる）。
#
# 使い方: scripts/merge-rust-test-parts.sh <分割の結果のディレクトリ> <まとめたログの出し先>
#   <分割の結果のディレクトリ> の直下の各ディレクトリ（組ごとの artifact）に、scripts/test.sh を FANDHE_TEST_PART つきで
#   流した出力 rust-test.log（先頭に「# rust test part:」「# rust test members:」「# rust test packages:」の 3 行）がある前提。
#
# 確かめること（どれかが外れたら 1）:
#   - 組の名前が scripts/test.sh の組（FANDHE_TEST_LIST_PARTS=1）をちょうど 1 回ずつ持ち、ほかの組・余分なディレクトリが無い
#   - 各ログの 3 行がちょうど 1 回ずつある。workspace の crate（members）がすべてのログで同じ
#   - 組の crate（packages）が互いに重ならず、和が workspace の crate と一致する（どの組にも入らない crate が無い）
#   - 各ログに cargo の「test result:」の行が 1 行以上あり、ok でない行が 0（ANSI の色を除いて読む）
#   - 各ログの「Doc-tests <crate>」の行の crate が、その組の packages（- を _ にしたもの）とちょうど一致する
#     （見出しの宣言だけでなく、cargo が実際に流した crate を確かめる）
# 出力: <まとめたログの出し先> に、組の順（test.sh の順）に各ログをつないだものを書く。
#   scripts/check-frontend-bump.sh の counts rust は記述子ごとに合算するため、分けないときと同じ件数の照合を行える。
#
# 終了コード: 0 = まとめた / 1 = 欠け・重なり・食い違い・失敗の試験 / 2 = 誤用（引数の数）・入力のディレクトリが読めない・
#   組の一覧を得られない。
# 回帰テストは scripts/test-rust-test-parts.sh（make test-rust-test-parts。CI の check ジョブが流す）。
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"

if [ "$#" -ne 2 ]; then
  echo "usage: merge-rust-test-parts.sh <parts-dir> <merged-log-out>" >&2
  exit 2
fi
PARTS_DIR="$1"
OUT="$2"
if [ ! -d "${PARTS_DIR}" ]; then
  echo "error: not a directory: ${PARTS_DIR}" >&2
  exit 2
fi
for cmd in awk cat cmp cp find grep mktemp mv rm sed sort tr wc; do
  require_cmd "${cmd}" || exit 2
done

TMP="$(mktemp -d "${TMPDIR:-/tmp}/fandhe-merge-rust-parts.XXXXXX")"
trap 'rm -rf "${TMP}"' EXIT

ERRORS=0
err() {
  echo "error: $*" >&2
  ERRORS=$((ERRORS + 1))
}

# 組の一覧の正は scripts/test.sh。cargo を呼ばずに名前だけを得る。
if ! FANDHE_TEST_LIST_PARTS=1 FANDHE_TEST_PART="" "${DIR}/test.sh" >"${TMP}/parts.txt"; then
  echo "error: cannot list the parts from scripts/test.sh" >&2
  exit 2
fi
if [ ! -s "${TMP}/parts.txt" ]; then
  echo "error: scripts/test.sh listed no parts" >&2
  exit 2
fi

find "${PARTS_DIR}" -mindepth 1 -maxdepth 1 -type d -print | LC_ALL=C sort >"${TMP}/dirs.txt"
if [ ! -s "${TMP}/dirs.txt" ]; then
  echo "error: no part results in ${PARTS_DIR}" >&2
  exit 1
fi

esc="$(printf '\033')"
: >"${TMP}/seen.txt"
: >"${TMP}/union.txt"
MEMBERS_REF=""
while IFS= read -r d; do
  log_file="${d}/rust-test.log"
  if [ ! -f "${log_file}" ]; then
    err "missing rust-test.log in ${d}"
    continue
  fi
  sed "s/${esc}\[[0-9;]*[A-Za-z]//g" "${log_file}" >"${TMP}/plain.txt"
  for key in part members packages; do
    count="$(awk -v p="# rust test ${key}: " 'index($0, p) == 1 { n++ } END { print n + 0 }' "${TMP}/plain.txt")"
    if [ "${count}" != "1" ]; then
      err "${log_file}: expected exactly one '# rust test ${key}:' line, found ${count}"
      continue 2
    fi
  done
  part="$(sed -n 's/^# rust test part: //p' "${TMP}/plain.txt")"
  members="$(sed -n 's/^# rust test members: //p' "${TMP}/plain.txt")"
  packages="$(sed -n 's/^# rust test packages: //p' "${TMP}/plain.txt")"
  if ! grep -qxF -- "${part}" "${TMP}/parts.txt"; then
    err "${log_file}: unknown part: ${part}"
    continue
  fi
  if grep -qxF -- "${part}" "${TMP}/seen.txt"; then
    err "part ${part} appears more than once"
    continue
  fi
  printf '%s\n' "${part}" >>"${TMP}/seen.txt"
  if [ -z "${members}" ] || [ -z "${packages}" ]; then
    err "${log_file}: empty members or packages"
    continue
  fi
  if [ -z "${MEMBERS_REF}" ]; then
    MEMBERS_REF="${members}"
  elif [ "${members}" != "${MEMBERS_REF}" ]; then
    err "${log_file}: workspace members differ between parts"
  fi
  printf '%s\n' "${packages}" | tr ' ' '\n' >>"${TMP}/union.txt"
  # cargo の「test result:」の行の数と、そのうち ok でない行の数（awk は一致 0 件でも 0 を出して成功する）。
  results="$(awk '/^test result: / { n++ } END { print n + 0 }' "${TMP}/plain.txt")"
  not_ok="$(awk '/^test result: / && !/^test result: ok\./ { n++ } END { print n + 0 }' "${TMP}/plain.txt")"
  if [ "${results}" = "0" ]; then
    err "${log_file}: no 'test result:' lines"
  fi
  if [ "${not_ok}" != "0" ]; then
    err "${log_file}: ${not_ok} 'test result:' line(s) are not ok"
  fi
  # 見出しの宣言と、cargo が実際に流した crate の突き合わせ。workspace の crate はどれも lib を持ち doc test が流れるため、
  # 「Doc-tests <crate>」の行の集合が packages（- を _ にしたもの）と一致することを見る。lib の無い crate を足したら、ここを見直す。
  printf '%s\n' "${packages}" | tr ' ' '\n' | tr '-' '_' | LC_ALL=C sort -u >"${TMP}/want-doc.txt"
  awk '/^[ ]*Doc-tests / { print $2 }' "${TMP}/plain.txt" | LC_ALL=C sort -u >"${TMP}/got-doc.txt"
  if ! cmp -s "${TMP}/want-doc.txt" "${TMP}/got-doc.txt"; then
    err "${log_file}: the crates that ran doc tests differ from the declared packages"
  fi
  cp "${log_file}" "${TMP}/part-${part}.log"
done <"${TMP}/dirs.txt"

while IFS= read -r part; do
  if ! grep -qxF -- "${part}" "${TMP}/seen.txt"; then
    err "missing result for part ${part}"
  fi
done <"${TMP}/parts.txt"

# 組の crate の重なりと、和と workspace の crate の一致。
dups="$(LC_ALL=C sort "${TMP}/union.txt" | awk 'prev == $0 { print } { prev = $0 }' | LC_ALL=C sort -u | tr '\n' ' ')"
if [ -n "${dups}" ]; then
  err "packages tested in more than one part: ${dups% }"
fi
if [ -n "${MEMBERS_REF}" ]; then
  printf '%s\n' "${MEMBERS_REF}" | tr ' ' '\n' | LC_ALL=C sort -u >"${TMP}/members.txt"
  LC_ALL=C sort -u "${TMP}/union.txt" >"${TMP}/union-uniq.txt"
  if ! cmp -s "${TMP}/members.txt" "${TMP}/union-uniq.txt"; then
    err "the union of the parts' packages differs from the workspace members"
  fi
fi

if [ "${ERRORS}" -ne 0 ]; then
  echo "error: ${ERRORS} problem(s) in the rust test parts; not merged" >&2
  exit 1
fi

: >"${TMP}/merged.log"
while IFS= read -r part; do
  cat "${TMP}/part-${part}.log" >>"${TMP}/merged.log"
done <"${TMP}/parts.txt"
mv "${TMP}/merged.log" "${OUT}"
log "merged $(wc -l <"${TMP}/parts.txt" | tr -d ' ') parts into ${OUT}"
