#!/usr/bin/env bash
# tools/measure/lib.sh の結果の組み立て（measure_result_json）と基点の収集（measure_pack_json）を、ビルドとブラウザなしで確かめる
# （make test-measure-result から呼ばれる。CI の check ジョブが流す）。
#
# 存在理由: macOS 同梱の jq 1.7 では、オブジェクトの値の位置の `{...} + $extra` がコンパイルエラーになり、4 種の測定が止まった（#1822）。
# 組み立ては遅い試験（make test-measure）でしか流れず CI で一度も実行されていなかったため、速い試験として分ける。
# 使っている jq が 1.7 の文法かどうかは (c) の負の対照で判定し、1.8 以上では「1.7 の文法の検査ではない」と標準エラーに出す。
# 生成物は mktemp -d の一時ディレクトリにだけ書き、終了時に消す。
#
# 終了コード: 0 = すべて成功 / 1 = 失敗が 1 件以上 / 2 = 誤用。
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"
# shellcheck source=../tools/measure/lib.sh
source "${ROOT_DIR}/tools/measure/lib.sh"

reject_args "$(basename "$0")" "$@"
require_cmd jq
require_cmd git
require_cmd mktemp
require_cmd rm

echo "jq: $(jq --version)" >&2

TMP="$(mktemp -d "${TMPDIR:-/tmp}/fandhe-test-measure-result.XXXXXX")"
trap 'rm -rf "${TMP}"' EXIT

FAILURES=0
fail() {
  echo "FAIL: $*" >&2
  FAILURES=$((FAILURES + 1))
}
pass() {
  echo "ok: $*" >&2
}
check() {
  local desc="$1"
  shift
  if "$@" >/dev/null; then pass "${desc}"; else fail "${desc}"; fi
}

# 作り物の入力。browser.mjs の出力と同じ形（measurements・compression・conditions・browser・playwright）。
BROWSER="${TMP}/browser.json"
jq -n '{
  measurements: [{name: "first_paint_mounted_median", unit: "us", value: 1234}],
  compression: {command: "gzip -9 -c", implementation: "gzip 1.14"},
  conditions: {runs: 1},
  browser: "Chromium 0",
  playwright: "0.0.0"
}' >"${BROWSER}"
COMMIT='{"sha":"0123456789abcdef0123456789abcdef01234567","dirty":false}'
FEATURES='[]'
EXTRA_FULL='{"pack":{"id":"p","version":"1","nodes":3,"sha256":"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"},"device":{"os":"x","cpu":"y","logical_cores":4,"memory_bytes":1,"apple_silicon_macos":false}}'
export MEASURE_WASM_OPT_APPLIED=false
export MEASURE_WASM_OPT_DETAIL="SKIP_WASM_OPT=1"
export MEASURE_CONFIG=delivery

# --- (a) 組み立て ---
R1="${TMP}/r1.json"
if measure_result_json "${COMMIT}" "${FEATURES}" '{}' "${BROWSER}" >"${R1}"; then
  pass "assemble without extra (first-paint / redraw path)"
  check "result without extra passes measure_validate" measure_validate "${R1}"
  check "result without extra has no pack" jq -e '.baseline | has("pack") | not' "${R1}"
else
  fail "assemble without extra (first-paint / redraw path)"
fi
R2="${TMP}/r2.json"
if measure_result_json "${COMMIT}" "${FEATURES}" "${EXTRA_FULL}" "${BROWSER}" >"${R2}"; then
  pass "assemble with pack and device (log-redraw / input-paint path)"
  check "result with extra passes measure_validate" measure_validate "${R2}"
  check "result with extra has pack.id and device.os" jq -e '.baseline.pack.id == "p" and .baseline.device.os == "x"' "${R2}"
  check "result with extra keeps commit, wasm_opt, features, compression" \
    jq -e '.baseline | has("commit") and has("wasm_opt") and has("features") and has("compression")' "${R2}"
else
  fail "assemble with pack and device (log-redraw / input-paint path)"
fi

# --- (b) 基点の収集（決まった値になるもの） ---
PACK="${ROOT_DIR}/testdata/engine-event-consistency/test-data/min-3step.json"
PACK_OUT="${TMP}/pack.json"
if measure_pack_json "${PACK}" >"${PACK_OUT}"; then
  # shellcheck disable=SC2016 # jq の式であり、シェルで展開しない
  check "measure_pack_json returns id, version, nodes and a 64-hex sha256" \
    jq -e '(.id | type == "string") and (.version | type == "string") and (.nodes | type == "number") and (.sha256 | test("^[0-9a-f]{64}$"))' "${PACK_OUT}"
else
  fail "measure_pack_json succeeds on the minimal pack"
fi

# --- (d) native の様式（measure-native/v1。history-size.sh） ---
LINE="${TMP}/line.json"
jq -n '{
  pack: {id: "p", version: "1", nodes: 3, ir_sha256: ("a" * 64), content_hash: ("b" * 64), source: "s"},
  ops_sequence: {id: "o", ops: 2, ops_sha256: ("c" * 64), goto_substitutions: 1},
  size: {total_bytes: 100, ops: 2, ops_bytes: 10, snapshot_bytes: 80, log_entries: 5, changed_entries: 2, changed_bytes: 20, changed_ratio_ppm: 200000, checkpoints: 1, checkpoint_bytes: 7}
}' >"${LINE}"
RN="${TMP}/rn.json"
if measure_native_result_json "${COMMIT}" "${LINE}" >"${RN}"; then
  pass "assemble a native result"
  check "native result passes measure_validate_native" measure_validate_native "${RN}"
  check "native result has 10 measurements" jq -e '.measurements | length == 10' "${RN}"
  jq 'del(.baseline.commit.sha)' "${RN}" >"${TMP}/rn-nosha.json"
  if measure_validate_native "${TMP}/rn-nosha.json"; then fail "native result without commit.sha is rejected"; else pass "native result without commit.sha is rejected"; fi
  jq '.measurements[0].value = 0.5' "${RN}" >"${TMP}/rn-frac.json"
  if measure_validate_native "${TMP}/rn-frac.json"; then fail "native result with a non-integer value is rejected"; else pass "native result with a non-integer value is rejected"; fi
  jq -c . "${RN}" >"${TMP}/rn-two.json"
  jq -c 'del(.baseline.commit.sha)' "${RN}" >>"${TMP}/rn-two.json"
  if measure_validate_native "${TMP}/rn-two.json"; then fail "two concatenated native results are rejected"; else pass "two concatenated native results are rejected"; fi
else
  fail "assemble a native result"
fi

# --- (e) native の様式（右のログの項目数。log-items.sh。TASK-454 1/2） ---
LLINE="${TMP}/log-line.json"
jq -n '{
  pack: {id: "p", version: "1", nodes: 3, ir_sha256: ("a" * 64), content_hash: ("b" * 64), source: "s"},
  ops_sequence: {id: "o", ops: 2, ops_sha256: ("c" * 64), goto_substitutions: 1},
  log: {items_max: 56, items_round1_end: 0, items_round2_end: 56, events_round2_end: 265, groups_round2_end: 25, folded_steps: 0, limit_marks: 0, steps_observed: 63, target: 1000}
}' >"${LLINE}"
LN="${TMP}/ln.json"
if measure_native_log_rounds_result_json "${COMMIT}" "${LLINE}" >"${LN}"; then
  pass "assemble a log-rounds native result"
  check "log-rounds result passes measure_validate_native" measure_validate_native "${LN}"
  check "log-rounds result has 5 measurements" jq -e '.measurements | length == 5' "${LN}"
  check "log-rounds result is within target" jq -e '.conditions.within_target == true' "${LN}"
  jq 'del(.baseline.commit.sha)' "${LN}" >"${TMP}/ln-nosha.json"
  if measure_validate_native "${TMP}/ln-nosha.json"; then fail "log-rounds result without commit.sha is rejected"; else pass "log-rounds result without commit.sha is rejected"; fi
  jq '.measurements[0].value = 0.5' "${LN}" >"${TMP}/ln-frac.json"
  if measure_validate_native "${TMP}/ln-frac.json"; then fail "log-rounds result with a non-integer value is rejected"; else pass "log-rounds result with a non-integer value is rejected"; fi
else
  fail "assemble a log-rounds native result"
fi

# --- (a') 第 4 引数を省略した measure_browser_result は extra を '{}' に補う（first-paint.sh・redraw.sh の呼び出し。退行の回帰） ---
# 補完が無いと extra が空のまま jq --argjson に渡り、組み立てが必ず失敗する。関数の本体にある補完の行で確かめる。
if grep -Eq "if \\[ -z .*extra.* \\]; then" <<<"$(declare -f measure_browser_result)" \
  && grep -Eq "extra='?\\{\\}'?" <<<"$(declare -f measure_browser_result)"; then
  pass "measure_browser_result fills an omitted extra with {}"
else
  fail "measure_browser_result fills an omitted extra with {}"
fi
if measure_result_json "${COMMIT}" "${FEATURES}" "" "${BROWSER}" >/dev/null 2>&1; then
  fail "empty extra is rejected by measure_result_json itself (the caller must fill {})"
else
  pass "empty extra is rejected by measure_result_json itself (the caller must fill {})"
fi

# --- (f)〜(h) first-paint-direct（TASK-108）の組み立て・判定・fail-closed ---
DEV_CLASS="$(measure_device_class_json)"
# shellcheck disable=SC2016 # jq の式であり、シェルで展開しない
check "(b') device class has exactly apple_silicon_macos, arch, class, os" \
  jq -e -n --argjson d "${DEV_CLASS}" '($d | keys) == ["apple_silicon_macos", "arch", "class", "os"] and ($d.class == "A") == $d.apple_silicon_macos'
EXTRA_DIRECT="$(jq -n --argjson d "${DEV_CLASS}" '{pack: {id: "p", version: "1", nodes: 20, sha256: ("a" * 64)}, device: $d}')"
# values_us(10 件)から browser.json を作る。中央値・最大・判定は jq で計算する（正しい作り物）。
make_direct_browser() {
  jq -n --argjson v "$1" '
    def med: sort | if length % 2 == 1 then .[length / 2 | floor] else ((.[length / 2 - 1] + .[length / 2]) / 2) end | round;
    ($v | med) as $m | ($v | max) as $x | ($m <= 3000000) as $mw | ($x <= 3000000) as $xw | {
      measurements: [
        {name: "first_paint_direct_operable_median", unit: "us", value: $m},
        {name: "first_paint_direct_operable_max", unit: "us", value: $x},
        {name: "first_paint_direct_mounted_median", unit: "us", value: $m},
        {name: "first_paint_direct_wasm_transfer", unit: "bytes", value: 1000},
        {name: "first_paint_direct_ir_transfer", unit: "bytes", value: 100}],
      compression: {command: "gzip -9 -c", implementation: "gzip 1.14"},
      conditions: {browser: {channel: "chromium", headless: true}, values_us: $v, mounted_values_us: $v, threshold_us: 3000000,
        judgement: {median_within: $mw, max_within: $xw, within: ($mw and $xw)}},
      browser: "Chromium 0", playwright: "0.0.0"}'
}
# verdict_of <browser-json>: 組み立て→判定の戻り値を返す。
verdict_of() {
  local out="${TMP}/direct-$RANDOM.json" rc=0
  measure_result_json "${COMMIT}" "${FEATURES}" "${EXTRA_DIRECT}" "$1" >"${out}" || return 9
  measure_first_paint_direct_verdict "${out}" 2>/dev/null || rc=$?
  return "${rc}"
}
expect_verdict() {
  local desc="$1" want="$2" file="$3" rc=0
  verdict_of "${file}" || rc=$?
  if [ "${rc}" -eq "${want}" ]; then pass "${desc}"; else fail "${desc} (got ${rc}, want ${want})"; fi
}
V_OK='[1000000,1100000,1200000,1300000,1400000,1500000,1600000,1700000,1800000,1900000]'
make_direct_browser "${V_OK}" >"${TMP}/d-ok.json"
expect_verdict "(f) first-paint-direct within 3 s returns 0" 0 "${TMP}/d-ok.json"
make_direct_browser '[3000000,3000000,3000000,3000000,3000000,3000000,3000000,3000000,3000000,3000000]' >"${TMP}/d-exact.json"
expect_verdict "(g) exactly 3,000,000 is within" 0 "${TMP}/d-exact.json"
make_direct_browser '[1,1,1,1,1,1,1,1,1,3000001]' >"${TMP}/d-maxover.json"
expect_verdict "(g) only the max over returns 3" 3 "${TMP}/d-maxover.json"
make_direct_browser '[3500000,3500000,3500000,3500000,3500000,3500000,3500000,3500000,3500000,3500000]' >"${TMP}/d-medover.json"
expect_verdict "(g) median over returns 3" 3 "${TMP}/d-medover.json"
# (h) fail-closed: 形の不正は 1。
bad() {
  local desc="$1" filter="$2"
  jq "${filter}" "${TMP}/d-ok.json" >"${TMP}/d-bad.json"
  expect_verdict "(h) ${desc}" 1 "${TMP}/d-bad.json"
}
bad "9 values" '.conditions.values_us |= .[1:]'
bad "zero value" '.conditions.values_us[0] = 0'
bad "fractional value" '.conditions.values_us[0] = 1.5'
bad "median disagrees with values" '.measurements[0].value += 1'
bad "max disagrees with values" '.measurements[1].value += 1'
bad "judgement.within lies" '.conditions.judgement.within = false'
bad "threshold differs" '.conditions.threshold_us = 4000000'
bad "measurement missing" '.measurements |= .[1:]'
bad "channel not allowed" '.conditions.browser.channel = "firefox"'
bad "headless missing" 'del(.conditions.browser.headless)'
# device に cpu がある場合は、組み立て後の結果を直接書き換えて確かめる。
RES_CPU="${TMP}/res-cpu.json"
measure_result_json "${COMMIT}" "${FEATURES}" "${EXTRA_DIRECT}" "${TMP}/d-ok.json" | jq '.baseline.device.cpu = "x"' >"${RES_CPU}"
if measure_first_paint_direct_verdict "${RES_CPU}" 2>/dev/null; then fail "(h) device with cpu is rejected"; else pass "(h) device with cpu is rejected"; fi
RES_TWO="${TMP}/res-two.json"
measure_result_json "${COMMIT}" "${FEATURES}" "${EXTRA_DIRECT}" "${TMP}/d-ok.json" | jq -c . >"${RES_TWO}"
cp "${RES_TWO}" "${TMP}/res-two2.json"
cat "${RES_TWO}" >>"${TMP}/res-two2.json"
if measure_first_paint_direct_verdict "${TMP}/res-two2.json" 2>/dev/null; then fail "(h) concatenated results are rejected"; else pass "(h) concatenated results are rejected"; fi
# (h') 誤用と前段の拒否（measure_build に入る前に返る組み合わせだけ）。
UNKNOWN_RC=0
"${ROOT_DIR}/tools/measure/first-paint-direct.sh" --unknown >/dev/null 2>&1 || UNKNOWN_RC=$?
if [ "${UNKNOWN_RC}" -eq 2 ]; then pass "(h') first-paint-direct.sh --unknown exits 2"; else fail "(h') first-paint-direct.sh --unknown exits 2 (got ${UNKNOWN_RC})"; fi
if measure_browser_result first-paint-direct "${COMMIT}" "${TMP}" '{}' "${TMP}/ir.json" >/dev/null 2>&1; then fail "(h') missing baseline is rejected"; else pass "(h') missing baseline is rejected"; fi
if measure_browser_result first-paint-direct "${COMMIT}" "${TMP}" "${EXTRA_DIRECT}" "" >/dev/null 2>&1; then fail "(h') empty IR is rejected"; else pass "(h') empty IR is rejected"; fi
if measure_browser_result log-redraw "${COMMIT}" "${TMP}" "${EXTRA_FULL}" "${TMP}/ir.json" >/dev/null 2>&1; then fail "(h') IR for another kind is rejected"; else pass "(h') IR for another kind is rejected"; fi

# --- (i) CI の目安 scripts/check-first-paint-direct.sh（TASK-108 2/2）: 超過は 0 で終わり警告の注記を出す。形の不正は 1、誤用は 2 ---
GATE="${ROOT_DIR}/scripts/check-first-paint-direct.sh"
# gate_case <desc> <want-rc> <warning: yes|no> <browser-json>: 組み立てた結果を --result で渡し、終了コードと注記の有無を見る。
gate_case() {
  local desc="$1" want="$2" warn="$3" res="${TMP}/gate-res.json" rc=0 has=no
  measure_result_json "${COMMIT}" "${FEATURES}" "${EXTRA_DIRECT}" "$4" >"${res}"
  "${GATE}" --result "${res}" >/dev/null 2>"${TMP}/gate.err" || rc=$?
  if grep -q '^::warning title=first paint over 3 s (guide only)::' "${TMP}/gate.err"; then has=yes; fi
  if [ "${rc}" -eq "${want}" ] && [ "${has}" = "${warn}" ]; then pass "(i) ${desc}"; else fail "(i) ${desc} (rc ${rc}, warning ${has})"; fi
}
gate_case "within 3 s exits 0 without a warning" 0 no "${TMP}/d-ok.json"
gate_case "exactly 3 s exits 0 without a warning" 0 no "${TMP}/d-exact.json"
gate_case "median over exits 0 with a warning" 0 yes "${TMP}/d-medover.json"
gate_case "only the max over exits 0 with a warning" 0 yes "${TMP}/d-maxover.json"
jq '.measurements[0].value += 1' "${TMP}/d-ok.json" >"${TMP}/d-gate-bad.json"
gate_case "inconsistent result exits 1" 1 no "${TMP}/d-gate-bad.json"
GATE_RC=0
"${GATE}" --unknown >/dev/null 2>&1 || GATE_RC=$?
if [ "${GATE_RC}" -eq 2 ]; then pass "(i) unknown argument exits 2"; else fail "(i) unknown argument exits 2 (got ${GATE_RC})"; fi

# --- (j) 教材パックの検査の時間の様式（measure-pack-check/v1。pack-check-time.sh。TASK-426） ---
PK="${TMP}/pk.json"
PK_PACK="$(jq -nc '{source: "s", chapters: 2, steps: 4, content_sha256: ("d" * 64)}')"
PK_DEV='{"os":"Darwin","os_release":"25","arch":"arm64","cpu":"c","logical_cores":8,"memory_bytes":1,"apple_silicon_macos":true}'
if measure_pack_check_result_json "${COMMIT}" "${PK_DEV}" "${PK_PACK}" '{"validate_us":[30,10,20],"test_us":[5,7,6]}' 3 >"${PK}"; then
  pass "(j) assemble a pack-check result"
  check "(j) pack-check result passes measure_validate_pack_check" measure_validate_pack_check "${PK}"
  check "(j) median and max are computed" jq -e '[.measurements[].value] == [20, 30, 6, 7]' "${PK}"
  # 様式の欄を 1 つずつ外し、どれが欠けても拒否されることを確かめる（欄の列挙の漏れを落とす）。
  PK_MISS=""
  PK_N=0
  while IFS= read -r leaf; do
    PK_N=$((PK_N + 1))
    jq --argjson p "${leaf}" 'delpaths([$p])' "${PK}" >"${TMP}/pk-del.json"
    if measure_validate_pack_check "${TMP}/pk-del.json"; then PK_MISS="${PK_MISS} ${leaf}"; fi
  done < <(jq -c 'paths(scalars or . == null)' "${PK}")
  if [ "${PK_N}" -ge 25 ] && [ -z "${PK_MISS}" ]; then
    pass "(j) removing any one of ${PK_N} fields is rejected"
  else
    fail "(j) removing any one of ${PK_N} fields is rejected (accepted:${PK_MISS})"
  fi
  jq '.baseline.cargo_profile = "test"' "${PK}" >"${TMP}/pk-debug.json"
  if measure_validate_pack_check "${TMP}/pk-debug.json"; then fail "(j) non-release result is rejected"; else pass "(j) non-release result is rejected"; fi
  jq '.measurements[1].name = "pack_validate_median"' "${PK}" >"${TMP}/pk-dup.json"
  if measure_validate_pack_check "${TMP}/pk-dup.json"; then fail "(j) duplicated measurement name is rejected"; else pass "(j) duplicated measurement name is rejected"; fi
else
  fail "(j) assemble a pack-check result"
fi
# 件数が指定した回数と違えば、何も出さずに失敗する（validate だけ・test だけ・両方の不足と、超過・0 件）。
pk_runs_rejected() {
  local out
  if out="$(measure_pack_check_result_json "${COMMIT}" "${PK_DEV}" "${PK_PACK}" "$1" "$2" 2>/dev/null)"; then return 1; fi
  [ -z "${out}" ]
}
check "(j) missing validate run is rejected" pk_runs_rejected '{"validate_us":[1,2],"test_us":[1,2,3]}' 3
check "(j) missing test run is rejected" pk_runs_rejected '{"validate_us":[1,2,3],"test_us":[1,2]}' 3
check "(j) both columns short of the run count are rejected" pk_runs_rejected '{"validate_us":[1,2],"test_us":[1,2]}' 3
check "(j) more runs than requested are rejected" pk_runs_rejected '{"validate_us":[1,2],"test_us":[1,2]}' 1
check "(j) zero runs are rejected" pk_runs_rejected '{"validate_us":[],"test_us":[]}' 0
# validate の最終行。文字列は docs/cli.md の契約の形の作り物で、実物の CLI との結線は make measure-pack-check-time でだけ通る。
pk_validate_ok() {
  printf '%s\n' "$@" >"${TMP}/pk-validate.out"
  measure_pack_check_validate_ok "${TMP}/pk-validate.out"
}
pk_validate_rejected() { ! pk_validate_ok "$@"; }
check "(j) validate output with zero diagnostics is accepted" pk_validate_ok "OK: 診断 0 件（章 2・Step 4）"
check "(j) validate output with diagnostics is rejected" pk_validate_rejected "x" "NG: 診断 1 件（章 2・Step 4）"
check "(j) validate output whose last line is not the OK line is rejected" pk_validate_rejected "OK: 診断 0 件（章 2・Step 4）" "x"
check "(j) empty validate output is rejected" pk_validate_rejected ""

# --- (c) 負の対照: 使っている jq が 1.7 の文法かどうか ---
if jq -n '{a: {} + {}}' >/dev/null 2>&1; then
  echo "note: this jq accepts a binary operator in an object value (jq 1.8 or later); (a) is not a check of the jq 1.7 grammar here" >&2
else
  pass "this jq has the jq 1.7 grammar (a bare binary operator in an object value is rejected), so (a) is meaningful"
fi

if [ "${FAILURES}" -ne 0 ]; then
  echo "${FAILURES} check(s) failed" >&2
  exit 1
fi
echo "all checks passed" >&2
