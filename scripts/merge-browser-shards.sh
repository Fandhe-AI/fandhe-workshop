#!/usr/bin/env bash
# ブラウザ試験の分割（ci.yml の browser-test-shard の分割の本と、重いファイルの専用の本）の結果を 1 つにまとめ、取りこぼしが
# 無いことを確かめる（ci.yml の browser-test-results ジョブから呼ばれる）。
#
# 使い方: scripts/merge-browser-shards.sh <分割の結果のディレクトリ> <まとめた TAP の出し先>
#   <分割の結果のディレクトリ> の直下の各ディレクトリ（分割ごとの artifact）に、scripts/test-browser.sh が書いた
#   files.txt（FANDHE_TEST_SHARD_FILES_OUT。「# shard k/n」か「# heavy k/n」の行と流した相対パス）と browser-test.tap
#   （FANDHE_TEST_TAP_OUT）がある前提。
#
# 確かめること（どれかが外れたら 1）:
#   - 種類（shard・heavy）ごとに、数 n がその種類のすべての files.txt で同じで、k が 1〜n をちょうど 1 回ずつ持つ
#     （分割の結果の欠け・重なりを拾う）
#   - 各本が流した列が、同じ種類・同じ k/n で scripts/test-browser.sh が割り当てる列（FANDHE_TEST_SHARD か FANDHE_TEST_HEAVY と
#     FANDHE_TEST_LIST_ONLY=1）と順序まで一致する（n が test-browser.sh の BROWSER_SHARDS・HEAVY_FILES の本数と違えば、ここで
#     割り当てを得られず失敗する）
#   - 全部の本の列の和が、分割しないときの列（FANDHE_TEST_LIST_ONLY=1）と集合として一致する（流れなかったファイルが無い。
#     片方の種類の本がまるごと欠けても、ここで拾う）
#   - 各 TAP の末尾の集計（インデント無しの最後の # tests・# suites・# pass・# fail・# cancelled・# skipped・# todo）が
#     そろって読め、fail の和が 0
# 出力: <まとめた TAP の出し先> に、各分割の TAP をつないだ後へ、集計の和を同じ形の行で足したものを書く。
#   scripts/check-frontend-bump.sh の counts browser（最後の出現を読む）が、分割しないときと同じ件数の照合を行える。
#
# 終了コード: 0 = まとめた / 1 = 欠け・食い違い・失敗の試験・集計の欠落 / 2 = 誤用（引数の数）・入力のディレクトリが読めない。
# 回帰テストは scripts/test-browser-shards.sh（make test-browser-shards。CI の check ジョブが流す）。
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"

if [ "$#" -ne 2 ]; then
  echo "usage: merge-browser-shards.sh <shards-dir> <merged-tap-out>" >&2
  exit 2
fi
SHARDS_DIR="$1"
OUT="$2"
if [ ! -d "${SHARDS_DIR}" ]; then
  echo "error: not a directory: ${SHARDS_DIR}" >&2
  exit 2
fi
for cmd in awk basename cat cmp find mktemp mv rm sed sort; do
  require_cmd "${cmd}" || exit 2
done

TMP="$(mktemp -d "${TMPDIR:-/tmp}/fandhe-merge-shards.XXXXXX")"
trap 'rm -rf "${TMP}"' EXIT

ERRORS=0
err() {
  echo "error: $*" >&2
  ERRORS=$((ERRORS + 1))
}

# 分割ごとのディレクトリを名前の順に並べる（つなぐ順を決めるため）。
find "${SHARDS_DIR}" -mindepth 1 -maxdepth 1 -type d -print | LC_ALL=C sort >"${TMP}/dirs.txt"
if [ ! -s "${TMP}/dirs.txt" ]; then
  echo "error: no shard results in ${SHARDS_DIR}" >&2
  exit 1
fi

# 種類ごとの数・見た k・本の数（bash 3.2 のため連想配列を使わず、種類ごとの変数に分ける）。
N_SHARD=""
SEEN_SHARD=" "
COUNT_SHARD=0
N_HEAVY=""
SEEN_HEAVY=" "
COUNT_HEAVY=0
: >"${TMP}/union.txt"
: >"${TMP}/merged.tap"
: >"${TMP}/summaries.txt"
COUNT=0
while IFS= read -r d; do
  COUNT=$((COUNT + 1))
  name="$(basename "${d}")"
  files="${d}/files.txt"
  tap="${d}/browser-test.tap"
  if [ ! -r "${files}" ] || [ ! -r "${tap}" ]; then
    err "${name}: files.txt or browser-test.tap is missing"
    continue
  fi
  head_line="$(sed -n 1p "${files}")"
  case "${head_line}" in
    "# shard "[1-9]*/[1-9]*) kind=shard ;;
    "# heavy "[1-9]*/[1-9]*) kind=heavy ;;
    *)
      err "${name}: files.txt must start with '# shard <k>/<n>' or '# heavy <k>/<n>'"
      continue
      ;;
  esac
  spec="${head_line#"# ${kind} "}"
  k="${spec%%/*}"
  n="${spec##*/}"
  case "${k}${n}" in
    *[!0-9]*)
      err "${name}: malformed ${kind} spec"
      continue
      ;;
  esac
  if [ "${kind}" = shard ]; then
    kn="${N_SHARD}"
    seen="${SEEN_SHARD}"
  else
    kn="${N_HEAVY}"
    seen="${SEEN_HEAVY}"
  fi
  if [ -z "${kn}" ]; then
    kn="${n}"
  elif [ "${n}" != "${kn}" ]; then
    err "${name}: ${kind} count ${n} differs from ${kn}"
    continue
  fi
  case "${seen}" in
    *" ${k} "*)
      err "${name}: ${kind} ${k} appears twice"
      continue
      ;;
  esac
  seen="${seen}${k} "
  if [ "${kind}" = shard ]; then
    N_SHARD="${kn}"
    SEEN_SHARD="${seen}"
    COUNT_SHARD=$((COUNT_SHARD + 1))
  else
    N_HEAVY="${kn}"
    SEEN_HEAVY="${seen}"
    COUNT_HEAVY=$((COUNT_HEAVY + 1))
  fi

  # 流した列と、同じ種類・同じ k/n の割り当てを順序まで比べる。
  sed 1d "${files}" >"${TMP}/ran.txt"
  rc=0
  if [ "${kind}" = shard ]; then
    FANDHE_TEST_SHARD="${k}/${n}" FANDHE_TEST_LIST_ONLY=1 "${DIR}/test-browser.sh" >"${TMP}/want.txt" || rc=$?
  else
    FANDHE_TEST_HEAVY="${k}/${n}" FANDHE_TEST_LIST_ONLY=1 "${DIR}/test-browser.sh" >"${TMP}/want.txt" || rc=$?
  fi
  if [ "${rc}" -ne 0 ]; then
    err "${name}: scripts/test-browser.sh cannot assign ${kind} ${k}/${n}"
    continue
  fi
  if ! cmp -s "${TMP}/want.txt" "${TMP}/ran.txt"; then
    err "${name}: the files run by ${kind} ${k}/${n} differ from the assignment"
    continue
  fi
  cat "${TMP}/ran.txt" >>"${TMP}/union.txt"

  # TAP の末尾の集計（インデント無しの最後の出現）を読む。欠けた項目があれば読めなかったものとして数える。
  if ! awk -v name="${name}" '
      /^# tests [0-9]+$/ { v["tests"] = $3 }
      /^# suites [0-9]+$/ { v["suites"] = $3 }
      /^# pass [0-9]+$/ { v["pass"] = $3 }
      /^# fail [0-9]+$/ { v["fail"] = $3 }
      /^# cancelled [0-9]+$/ { v["cancelled"] = $3 }
      /^# skipped [0-9]+$/ { v["skipped"] = $3 }
      /^# todo [0-9]+$/ { v["todo"] = $3 }
      END {
        split("tests suites pass fail cancelled skipped todo", key, " ")
        for (i = 1; i <= 7; i++) if (!(key[i] in v)) { print "error: " name ": TAP summary is missing: " key[i] > "/dev/stderr"; exit 1 }
        printf "%d %d %d %d %d %d %d\n", v["tests"], v["suites"], v["pass"], v["fail"], v["cancelled"], v["skipped"], v["todo"]
      }
    ' "${tap}" >>"${TMP}/summaries.txt"; then
    ERRORS=$((ERRORS + 1))
    continue
  fi
  cat "${tap}" >>"${TMP}/merged.tap"
done <"${TMP}/dirs.txt"

# check_kind <種類> <数 n> <見た k> <本の数>: k が 1〜n をちょうど 1 回ずつ持つことを確かめる（数が空なら、その種類の本は無い）。
check_kind() {
  local kind="$1" kn="$2" seen="$3" cnt="$4" i=1
  [ -n "${kn}" ] || return 0
  if [ "${cnt}" != "${kn}" ]; then
    err "expected ${kn} ${kind} results, found ${cnt}"
  fi
  while [ "${i}" -le "${kn}" ]; do
    case "${seen}" in
      *" ${i} "*) ;;
      *) err "${kind} ${i}/${kn} is missing" ;;
    esac
    i=$((i + 1))
  done
}
check_kind shard "${N_SHARD}" "${SEEN_SHARD}" "${COUNT_SHARD}"
check_kind heavy "${N_HEAVY}" "${SEEN_HEAVY}" "${COUNT_HEAVY}"

# 全部の本の列の和と、分割しないときの列を集合として比べる。
if ! FANDHE_TEST_LIST_ONLY=1 "${DIR}/test-browser.sh" | LC_ALL=C sort >"${TMP}/all.txt"; then
  err "scripts/test-browser.sh cannot list the test files"
elif ! LC_ALL=C sort "${TMP}/union.txt" | cmp -s "${TMP}/all.txt" -; then
  err "the union of the shards differs from the full test file list"
fi

if [ "${ERRORS}" -ne 0 ]; then
  echo "error: ${ERRORS} problem(s) in the browser test shards; not merged" >&2
  exit 1
fi

awk '
  { for (i = 1; i <= 7; i++) s[i] += $i }
  END {
    if (s[4] != 0) { print "error: the shards report " s[4] " failing test(s)" > "/dev/stderr"; exit 1 }
    printf "# tests %d\n# suites %d\n# pass %d\n# fail %d\n# cancelled %d\n# skipped %d\n# todo %d\n", s[1], s[2], s[3], s[4], s[5], s[6], s[7]
  }
' "${TMP}/summaries.txt" >"${TMP}/summary.tap"
cat "${TMP}/summary.tap" >>"${TMP}/merged.tap"
mv "${TMP}/merged.tap" "${OUT}"
log "merged ${COUNT} shard(s):"
sed 's/^/  /' "${TMP}/summary.tap" >&2
