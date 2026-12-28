#!/usr/bin/env bash
# ブラウザ試験の分割（scripts/test-browser.sh の FANDHE_TEST_SHARD・FANDHE_TEST_SOLO・FANDHE_TEST_LIST_ONLY）と、分割の結果のまとめ
# （scripts/merge-browser-shards.sh）の回帰テスト（`make test-browser-shards` と CI の check ジョブから呼ばれる）。
#
# 確かめること:
#   - 本物の列と重みで、各分割が空でなく、互いに重ならず、和が分割しないときの列と一致する（取りこぼしが無い）。単独の本
#     （FANDHE_TEST_SOLO）はちょうど 1 ファイルずつで、どの分割にも入らず、分割と合わせた和が全体の列と一致する
#   - 割り当てが決定的（同じ入力で 2 回とも同じ列）
#   - 各分割の見込みの実時間（名前の順に SHARD_MODEL_WORKERS 本の作業者で流す模し。割り当ての関数とは別に書く）の最大が、
#     名前の順で後ろの重いファイルがある表と本物の重みで、下限の決まった割合に収まる。data-payload-tamper の 4 ファイル
#     （-csp・-nocsp・-delivery-csp・-delivery-nocsp）が別々の本に入る（shard-weights.txt の測り直しの読み替えの前提）。
#     docs/testing.md 5.567・5.573・5.574
#   - 不正な分割の指定（0/n・n を超える k・本数の違う n・形の崩れ）と単独の本の不正な指定、FANDHE_TEST_SHARD と
#     FANDHE_TEST_SOLO の同時の指定、FANDHE_TEST_LIST_ONLY の不正な値、FANDHE_TEST_SHARD・FANDHE_TEST_SOLO の無い
#     FANDHE_TEST_SHARD_FILES_OUT、列に無いファイルの重み・形の崩れた重みの行・重みの重複を、終了コード 2 で拒否する。
#     単独で流すファイルの重みの行は拒否しない（割り当てに使わないだけ）
#   - merge-browser-shards.sh が、正しい分割と単独の本の結果をまとめて集計の和を最後に出し、分割・単独の本の
#     欠け（1 本・種類ごと）・同じ k の重なり・流した列の食い違い・TAP の集計の欠け・失敗の試験・本数の違いを終了コード 1 で拒否する
# ビルドもブラウザも使わない（test-browser.sh は FANDHE_TEST_LIST_ONLY=1 でビルドの前に終わる）。本 repo の作業ツリーは変えない。
# 出力は TAP 風。終了コード: 0 = 全 pass / 1 = 失敗あり / 2 = 誤用（引数あり）。
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"

reject_args "$(basename "$0")" "$@"
for cmd in awk basename cat cmp grep mkdir mktemp mv rm sed sort tr uniq; do
  require_cmd "${cmd}"
done

TB="${DIR}/test-browser.sh"
MERGE="${DIR}/merge-browser-shards.sh"
TMP="$(mktemp -d "${TMPDIR:-/tmp}/fandhe-test-shards.XXXXXX")"
trap 'rm -rf "${TMP}"' EXIT

passed=0
failed=0
n=0
ok() {
  n=$((n + 1))
  passed=$((passed + 1))
  echo "ok ${n} - $1"
}
ng() {
  n=$((n + 1))
  failed=$((failed + 1))
  echo "not ok ${n} - $1"
}
# expect_rc <want> <got> <name>
expect_rc() {
  if [ "$2" = "$1" ]; then ok "$3"; else ng "$3 (exit $2, want $1)"; fi
}

# 分割の数は test-browser.sh の BROWSER_SHARDS（1 か所の正）から読む。
shards="$(awk -F= '/^BROWSER_SHARDS=[0-9]+$/ { print $2 }' "${TB}")"
case "${shards}" in
  [1-9] | [1-9][0-9]) ok "BROWSER_SHARDS is read (${shards})" ;;
  *)
    ng "BROWSER_SHARDS is read"
    echo "1..${n}"
    exit 1
    ;;
esac

# 単独の本の数は test-browser.sh の SOLO_FILES の要素の行（1 か所の正）から数える。
solos="$(awk '/^SOLO_FILES=\($/ { on = 1; next } on && /^\)$/ { on = 0 } on && /^  "[^"]+"$/ { c++ } END { print c + 0 }' "${TB}")"
case "${solos}" in
  [1-9] | [1-9][0-9]) ok "SOLO_FILES is read (${solos})" ;;
  *)
    ng "SOLO_FILES is read"
    echo "1..${n}"
    exit 1
    ;;
esac

# --- 本物の列での分割 ---
rc=0
FANDHE_TEST_LIST_ONLY=1 "${TB}" >"${TMP}/all.txt" || rc=$?
expect_rc 0 "${rc}" "list without a shard"
if [ -s "${TMP}/all.txt" ] && [ -z "$(LC_ALL=C sort "${TMP}/all.txt" | uniq -d)" ]; then
  ok "the full list is non-empty and has no duplicates"
else
  ng "the full list is non-empty and has no duplicates"
fi
: >"${TMP}/union.txt"
k=1
while [ "${k}" -le "${shards}" ]; do
  rc=0
  FANDHE_TEST_SHARD="${k}/${shards}" FANDHE_TEST_LIST_ONLY=1 "${TB}" >"${TMP}/s${k}.txt" || rc=$?
  expect_rc 0 "${rc}" "list shard ${k}/${shards}"
  if [ -s "${TMP}/s${k}.txt" ]; then ok "shard ${k}/${shards} is non-empty"; else ng "shard ${k}/${shards} is non-empty"; fi
  FANDHE_TEST_SHARD="${k}/${shards}" FANDHE_TEST_LIST_ONLY=1 "${TB}" >"${TMP}/s${k}.again.txt"
  if cmp -s "${TMP}/s${k}.txt" "${TMP}/s${k}.again.txt"; then ok "shard ${k}/${shards} is deterministic"; else ng "shard ${k}/${shards} is deterministic"; fi
  cat "${TMP}/s${k}.txt" >>"${TMP}/union.txt"
  k=$((k + 1))
done
if [ -z "$(LC_ALL=C sort "${TMP}/union.txt" | uniq -d)" ]; then ok "shards do not overlap"; else ng "shards do not overlap"; fi
cp "${TMP}/union.txt" "${TMP}/union-shards.txt"
k=1
while [ "${k}" -le "${solos}" ]; do
  rc=0
  FANDHE_TEST_SOLO="${k}/${solos}" FANDHE_TEST_LIST_ONLY=1 "${TB}" >"${TMP}/h${k}.txt" || rc=$?
  expect_rc 0 "${rc}" "list solo ${k}/${solos}"
  if [ "$(awk 'END { print NR }' "${TMP}/h${k}.txt")" = 1 ]; then ok "solo ${k}/${solos} runs exactly one file"; else ng "solo ${k}/${solos} runs exactly one file"; fi
  if grep -qxF -f "${TMP}/h${k}.txt" "${TMP}/union-shards.txt"; then
    ng "solo ${k}/${solos} is not in any shard"
  else
    ok "solo ${k}/${solos} is not in any shard"
  fi
  cat "${TMP}/h${k}.txt" >>"${TMP}/union.txt"
  k=$((k + 1))
done
if [ -z "$(LC_ALL=C sort "${TMP}/union.txt" | uniq -d)" ]; then ok "solo files and shards do not overlap"; else ng "solo files and shards do not overlap"; fi
if LC_ALL=C sort "${TMP}/union.txt" | cmp -s - <(LC_ALL=C sort "${TMP}/all.txt"); then
  ok "the union of the shards and the solo files equals the full list"
else
  ng "the union of the shards and the solo files equals the full list"
fi

# --- 誤用の拒否 ---
for spec in "0/${shards}" "$((shards + 1))/${shards}" "1/$((shards + 1))" "1" "a/${shards}" "1/${shards}/1" "-1/${shards}"; do
  rc=0
  FANDHE_TEST_SHARD="${spec}" FANDHE_TEST_LIST_ONLY=1 "${TB}" >/dev/null 2>&1 || rc=$?
  expect_rc 2 "${rc}" "reject FANDHE_TEST_SHARD=${spec}"
done
for spec in "0/${solos}" "$((solos + 1))/${solos}" "1/$((solos + 1))" "1" "a/${solos}" "1/${solos}/1"; do
  rc=0
  FANDHE_TEST_SOLO="${spec}" FANDHE_TEST_LIST_ONLY=1 "${TB}" >/dev/null 2>&1 || rc=$?
  expect_rc 2 "${rc}" "reject FANDHE_TEST_SOLO=${spec}"
done
rc=0
FANDHE_TEST_SHARD="1/${shards}" FANDHE_TEST_SOLO="1/${solos}" FANDHE_TEST_LIST_ONLY=1 "${TB}" >/dev/null 2>&1 || rc=$?
expect_rc 2 "${rc}" "reject FANDHE_TEST_SHARD with FANDHE_TEST_SOLO"
rc=0
FANDHE_TEST_LIST_ONLY=yes "${TB}" >/dev/null 2>&1 || rc=$?
expect_rc 2 "${rc}" "reject FANDHE_TEST_LIST_ONLY=yes"
rc=0
FANDHE_TEST_SHARD_FILES_OUT="${TMP}/x.txt" FANDHE_TEST_LIST_ONLY=1 "${TB}" >/dev/null 2>&1 || rc=$?
expect_rc 2 "${rc}" "reject FANDHE_TEST_SHARD_FILES_OUT without FANDHE_TEST_SHARD or FANDHE_TEST_SOLO"

# 重みの表の不正（列に無いファイル・形の崩れ・重複）。重みの無いファイルは既定の秒数で数え、拒否しない。
printf '5 tools/browser/no-such-file.test.mjs\n' >"${TMP}/w-unknown.txt"
printf 'x tools/browser/harness.test.mjs\n' >"${TMP}/w-malformed.txt"
printf '5 tools/browser/harness.test.mjs\n6 tools/browser/harness.test.mjs\n' >"${TMP}/w-dup.txt"
for w in unknown malformed dup; do
  rc=0
  FANDHE_TEST_SHARD_WEIGHTS="${TMP}/w-${w}.txt" FANDHE_TEST_SHARD="1/${shards}" FANDHE_TEST_LIST_ONLY=1 "${TB}" >/dev/null 2>&1 || rc=$?
  expect_rc 2 "${rc}" "reject shard weights (${w})"
done
# 単独で流すファイルの重みの行は拒否しない（割り当てに使わないだけ）。
printf '500 %s\n' "$(sed -n 1p "${TMP}/h1.txt")" >"${TMP}/w-solo.txt"
rc=0
FANDHE_TEST_SHARD_WEIGHTS="${TMP}/w-solo.txt" FANDHE_TEST_SHARD="1/${shards}" FANDHE_TEST_LIST_ONLY=1 "${TB}" >/dev/null 2>&1 || rc=$?
expect_rc 0 "${rc}" "accept a shard weight for a solo file"
printf '# comment only\n\n' >"${TMP}/w-empty.txt"
: >"${TMP}/union-empty.txt"
k=1
rc=0
while [ "${k}" -le "${shards}" ]; do
  FANDHE_TEST_SHARD_WEIGHTS="${TMP}/w-empty.txt" FANDHE_TEST_SHARD="${k}/${shards}" FANDHE_TEST_LIST_ONLY=1 "${TB}" >>"${TMP}/union-empty.txt" || rc=$?
  k=$((k + 1))
done
expect_rc 0 "${rc}" "weights without entries still assign every shard"
k=1
while [ "${k}" -le "${solos}" ]; do
  cat "${TMP}/h${k}.txt" >>"${TMP}/union-empty.txt"
  k=$((k + 1))
done
if LC_ALL=C sort "${TMP}/union-empty.txt" | cmp -s - <(LC_ALL=C sort "${TMP}/all.txt"); then
  ok "without weights the union still equals the full list"
else
  ng "without weights the union still equals the full list"
fi

# --- 見込みの実時間の釣り合い（docs/testing.md 5.567） ---
# node --test は試験ファイルを名前の順に起動するため、重みの合計だけを揃えると、名前の順で後ろにある重いファイルの分割が
# 長くなる。割り当ての関数とは別に書いた模し（各分割の列を名前の順に、最も早く空く作業者へ重みを足す）で各分割の
# 見込みの実時間を数え、最大が下限 max(最も重いファイル, 合計 / (本数 × 作業者)) の決まった割合に収まることを確かめる。
workers="$(awk -F= '/^SHARD_MODEL_WORKERS=[0-9]+$/ { print $2 }' "${TB}")"
default_weight="$(awk -F= '/^SHARD_DEFAULT_WEIGHT=[0-9]+$/ { print $2 }' "${TB}")"
# check_span <名前> <重みの表> <上限の割合（%）>
check_span() {
  local name="$1" wfile="$2" pct="$3" k=1 rc=0 line sp su bg worst=0 total=0 heaviest=0 bound
  while [ "${k}" -le "${shards}" ]; do
    FANDHE_TEST_SHARD_WEIGHTS="${wfile}" FANDHE_TEST_SHARD="${k}/${shards}" FANDHE_TEST_LIST_ONLY=1 "${TB}" >"${TMP}/span-${k}.txt" || rc=$?
    # 出力: <見込みの実時間> <重みの合計> <最も重いファイルの重み>
    line="$(LC_ALL=C sort "${TMP}/span-${k}.txt" | awk -v p="${workers}" -v def="${default_weight}" '
      FILENAME == ARGV[1] { if ($0 !~ /^[ \t]*(#|$)/) w[$2] = $1; next }
      {
        x = ($0 in w) ? w[$0] : def
        b = 1
        for (j = 2; j <= p; j++) if (wk[j] < wk[b]) b = j
        wk[b] += x
        sum += x
        if (x > big) big = x
      }
      END {
        for (j = 1; j <= p; j++) if (wk[j] > mx) mx = wk[j]
        printf "%d %d %d\n", mx, sum, big
      }
    ' "${wfile}" -)" || rc=$?
    read -r sp su bg <<<"${line:-0 0 0}"
    if [ "${sp}" -gt "${worst}" ]; then worst="${sp}"; fi
    total=$((total + su))
    if [ "${bg}" -gt "${heaviest}" ]; then heaviest="${bg}"; fi
    k=$((k + 1))
  done
  bound=$(((total + shards * workers - 1) / (shards * workers)))
  if [ "${heaviest}" -gt "${bound}" ]; then bound="${heaviest}"; fi
  if [ "${rc}" -eq 0 ] && [ $((worst * 100)) -le $((bound * pct)) ]; then
    ok "${name}: the longest modelled shard (${worst}s) is within ${pct}% of the bound (${bound}s)"
  else
    ng "${name}: the longest modelled shard (${worst}s) is within ${pct}% of the bound (${bound}s)"
  fi
}
case "${workers}:${default_weight}" in
  [1-9]:[1-9] | [1-9]:[1-9][0-9] | [1-9]:[1-9][0-9][0-9])
    ok "SHARD_MODEL_WORKERS and SHARD_DEFAULT_WEIGHT are read (${workers}, ${default_weight})"
    # 名前の順で最初と最後のファイルだけを重くした表。重みの合計だけで揃えると、最後のファイルの分割は先に軽いファイルを
    # 多く受け、そのファイルが遅れて始まる（下限 300 秒に対して約 440 秒）。
    first="$(LC_ALL=C sort "${TMP}/all.txt" | sed -n '1p')"
    last="$(LC_ALL=C sort "${TMP}/all.txt" | sed -n '$p')"
    printf '300 %s\n300 %s\n' "${first}" "${last}" >"${TMP}/w-late.txt"
    check_span "a heavy file late in name order" "${TMP}/w-late.txt" 110
    check_span "the real weights" "${DIR}/../tools/browser/shard-weights.txt" 115
    ;;
  *) ng "SHARD_MODEL_WORKERS and SHARD_DEFAULT_WEIGHT are read" ;;
esac

# shard-weights.txt の測り直しは、junit が data-payload-tamper-suite.mjs の名前で数える秒を、その本で流れた
# data-payload-tamper の 4 ファイル（-csp・-nocsp・-delivery-csp・-delivery-nocsp）のどれか 1 つに読み替える。2 つが同じ本に入ると
# 読み替えられないため、4 ファイルがどれも列に現れ、それぞれ別々の本にちょうど 1 回ずつ入ることを確かめる。
# 分割の本（s<k>）と単独の本（h<k>）を区別して数える。
tamper_parts=""
tamper_seen=0
for t in csp nocsp delivery-csp delivery-nocsp; do
  in_part=""
  for f in "${TMP}"/s[0-9]*.txt "${TMP}"/h[0-9]*.txt; do
    case "${f}" in *.again.txt) continue ;; esac
    if grep -qx "tools/browser/data-payload-tamper-${t}.test.mjs" "${f}"; then
      in_part="${in_part}$(basename "${f}" .txt) "
    fi
  done
  case "${in_part}" in
    *' '*' '*) ;;
    ?*' ')
      tamper_parts="${tamper_parts}${in_part}"
      tamper_seen=$((tamper_seen + 1))
      ;;
  esac
done
if [ "${tamper_seen}" = 4 ] && [ -z "$(printf '%s' "${tamper_parts}" | tr ' ' '\n' | sed '/^$/d' | LC_ALL=C sort | uniq -d)" ]; then
  ok "the four data-payload-tamper files run in four different runs"
else
  ng "the four data-payload-tamper files run in four different runs (${tamper_parts})"
fi

# --- merge-browser-shards.sh ---
# write_tap <path> <label> <tests>: 合成の TAP（全 pass）を書く。
write_tap() {
  {
    echo "TAP version 13"
    echo "# Subtest: sample $2"
    echo "    # tests 99"
    echo "ok 1 - sample $2"
    printf '1..1\n# tests %d\n# suites 0\n# pass %d\n# fail 0\n# cancelled 0\n# skipped 0\n# todo 0\n# duration_ms 1\n' "$3" "$3"
  } >"$1"
}
# make_results <dir>: 本物の割り当てで、分割ごとの files.txt と合成の TAP（各分割 tests=k+1 の全 pass）を置き、
# 単独の本（artifact の名前は ci.yml と同じ browser-shard-solo-<k>）に files.txt と合成の TAP（tests=10+k）を置く。
make_results() {
  local out="$1" i
  mkdir -p "${out}"
  i=1
  while [ "${i}" -le "${solos}" ]; do
    mkdir -p "${out}/browser-shard-solo-${i}"
    {
      printf '# solo %s\n' "${i}/${solos}"
      cat "${TMP}/h${i}.txt"
    } >"${out}/browser-shard-solo-${i}/files.txt"
    write_tap "${out}/browser-shard-solo-${i}/browser-test.tap" "solo ${i}" "$((10 + i))"
    i=$((i + 1))
  done
  i=1
  while [ "${i}" -le "${shards}" ]; do
    mkdir -p "${out}/browser-shard-${i}"
    {
      printf '# shard %s\n' "${i}/${shards}"
      cat "${TMP}/s${i}.txt"
    } >"${out}/browser-shard-${i}/files.txt"
    write_tap "${out}/browser-shard-${i}/browser-test.tap" "${i}" "$((i + 1))"
    i=$((i + 1))
  done
}

want_tests=0
i=1
while [ "${i}" -le "${shards}" ]; do
  want_tests=$((want_tests + i + 1))
  i=$((i + 1))
done
i=1
while [ "${i}" -le "${solos}" ]; do
  want_tests=$((want_tests + 10 + i))
  i=$((i + 1))
done

make_results "${TMP}/good"
rc=0
"${MERGE}" "${TMP}/good" "${TMP}/good.tap" 2>/dev/null || rc=$?
expect_rc 0 "${rc}" "merge: correct shard results"
if [ -r "${TMP}/good.tap" ] && [ "$(awk '/^# tests [0-9]+$/ { v = $3 } END { print v }' "${TMP}/good.tap")" = "${want_tests}" ] &&
  [ "$(awk '/^# pass [0-9]+$/ { v = $3 } END { print v }' "${TMP}/good.tap")" = "${want_tests}" ]; then
  ok "merge: the last summary is the sum (${want_tests})"
else
  ng "merge: the last summary is the sum (${want_tests})"
fi
if [ -r "${TMP}/good.tap" ] && normalized="$("${DIR}/check-frontend-bump.sh" normalize browser "${TMP}/good.tap" 2>/dev/null)" &&
  grep -qx "browser|total|tests=${want_tests}|pass=${want_tests}|skipped=0|todo=0|cancelled=0" <<<"${normalized}"; then
  ok "merge: check-frontend-bump.sh normalize browser reads the merged sum"
else
  ng "merge: check-frontend-bump.sh normalize browser reads the merged sum"
fi

# expect_merge_fail <name> <dir>
expect_merge_fail() {
  local rc=0
  "${MERGE}" "$2" "${TMP}/bad.tap" >/dev/null 2>&1 || rc=$?
  expect_rc 1 "${rc}" "merge: reject $1"
}

make_results "${TMP}/missing"
rm -rf "${TMP}/missing/browser-shard-${shards}"
expect_merge_fail "a missing shard" "${TMP}/missing"

make_results "${TMP}/twice"
sed "1s|.*|# shard 1/${shards}|" "${TMP}/twice/browser-shard-2/files.txt" >"${TMP}/twice.files"
mv "${TMP}/twice.files" "${TMP}/twice/browser-shard-2/files.txt"
expect_merge_fail "the same shard twice" "${TMP}/twice"

make_results "${TMP}/dropped"
sed '$d' "${TMP}/dropped/browser-shard-1/files.txt" >"${TMP}/dropped.files"
mv "${TMP}/dropped.files" "${TMP}/dropped/browser-shard-1/files.txt"
expect_merge_fail "a shard that ran fewer files" "${TMP}/dropped"

make_results "${TMP}/count"
sed "1s|.*|# shard 1/$((shards + 1))|" "${TMP}/count/browser-shard-1/files.txt" >"${TMP}/count.files"
mv "${TMP}/count.files" "${TMP}/count/browser-shard-1/files.txt"
expect_merge_fail "a different shard count" "${TMP}/count"

make_results "${TMP}/nosummary"
grep -v '^# todo ' "${TMP}/nosummary/browser-shard-1/browser-test.tap" >"${TMP}/nosummary.tap"
mv "${TMP}/nosummary.tap" "${TMP}/nosummary/browser-shard-1/browser-test.tap"
expect_merge_fail "a TAP without the summary" "${TMP}/nosummary"

make_results "${TMP}/failing"
sed 's/^# fail 0$/# fail 1/' "${TMP}/failing/browser-shard-1/browser-test.tap" >"${TMP}/failing.tap"
mv "${TMP}/failing.tap" "${TMP}/failing/browser-shard-1/browser-test.tap"
expect_merge_fail "a failing test" "${TMP}/failing"

make_results "${TMP}/notap"
rm -f "${TMP}/notap/browser-shard-1/browser-test.tap"
expect_merge_fail "a shard without TAP" "${TMP}/notap"

make_results "${TMP}/solomissing"
rm -rf "${TMP}/solomissing/browser-shard-solo-${solos}"
expect_merge_fail "a missing solo run" "${TMP}/solomissing"

make_results "${TMP}/solonone"
rm -rf "${TMP}/solonone"/browser-shard-solo-*
expect_merge_fail "no solo runs at all" "${TMP}/solonone"

make_results "${TMP}/solotwice"
sed "1s|.*|# solo 1/${solos}|" "${TMP}/solotwice/browser-shard-solo-2/files.txt" >"${TMP}/solotwice.files"
mv "${TMP}/solotwice.files" "${TMP}/solotwice/browser-shard-solo-2/files.txt"
expect_merge_fail "the same solo run twice" "${TMP}/solotwice"

make_results "${TMP}/solowrong"
{
  printf '# solo 1/%s\n' "${solos}"
  cat "${TMP}/h2.txt"
} >"${TMP}/solowrong/browser-shard-solo-1/files.txt"
expect_merge_fail "a solo run with a different file" "${TMP}/solowrong"

make_results "${TMP}/solocount"
sed "1s|.*|# solo 1/$((solos + 1))|" "${TMP}/solocount/browser-shard-solo-1/files.txt" >"${TMP}/solocount.files"
mv "${TMP}/solocount.files" "${TMP}/solocount/browser-shard-solo-1/files.txt"
expect_merge_fail "a different solo count" "${TMP}/solocount"

make_results "${TMP}/solofailing"
sed 's/^# fail 0$/# fail 1/' "${TMP}/solofailing/browser-shard-solo-1/browser-test.tap" >"${TMP}/solofailing.tap"
mv "${TMP}/solofailing.tap" "${TMP}/solofailing/browser-shard-solo-1/browser-test.tap"
expect_merge_fail "a failing test in a solo run" "${TMP}/solofailing"

make_results "${TMP}/badkind"
sed "1s|.*|# other 1/${solos}|" "${TMP}/badkind/browser-shard-solo-1/files.txt" >"${TMP}/badkind.files"
mv "${TMP}/badkind.files" "${TMP}/badkind/browser-shard-solo-1/files.txt"
expect_merge_fail "an unknown kind in files.txt" "${TMP}/badkind"

mkdir -p "${TMP}/empty"
expect_merge_fail "no shard results" "${TMP}/empty"

rc=0
"${MERGE}" "${TMP}/good" >/dev/null 2>&1 || rc=$?
expect_rc 2 "${rc}" "merge: reject a missing argument"

echo "1..${n}"
echo "# pass ${passed} / fail ${failed}"
[ "${failed}" -eq 0 ]
