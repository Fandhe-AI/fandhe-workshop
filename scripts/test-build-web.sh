#!/usr/bin/env bash
# tools/build-web.sh の受入基準を実際にビルドして確かめる（make test-build-web から呼ばれる）。
#
# 確かめること: 配信する設定に試験用の口が入らないこと、IR_FILE を指定したときだけ ir/main.json が入ること、
# 試験の設定には口が入ること（検査が空振りしていないことの対照）、誤用が非 0 で止まること。
# 生成物は mktemp -d の一時ディレクトリ（dist/ 配下のケースは dist/ に作る専用の一時ディレクトリ）にだけ書き、終了時に消す。
#
# 配信物に試験用の口が無いことの検査は tools/check-delivery.sh に一本化した（TASK-82。debug_ の書き出し・glue・
# test-hooks.js・meta・印・keydown-probe・受け口・.d.ts と、試験の設定との対照）。3 つの配信する設定のすべてに、wasm-opt の
# 有無に依らず流す。こちらは build-web 固有の受入基準（ir/ の有無・fandhe-ir の meta と印・ログの行・誤用）を確かめる。
#
# (e) は BUILD-3（TASK-78 1/2）の受入基準で、fandhe-pack compile の出力（本物の IR）を IR_FILE に渡した配信する設定が
# ビルドでき、ir/main.json が compile の出力とバイト一致で入ること（docs/cli.md 10 節）。WASM の大きさの関門は TASK-78 2/2。
#
# 前提: cargo と scripts/build-pack-bin.sh（fandhe-pack の位置の解決。CARGO_TARGET_DIR に追従する）。
# 終了コード: 0 = すべて成功 / 1 = 失敗が 1 件以上 / 2 = 誤用。CI は browser-test ジョブが流す（TASK-78）。
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"

reject_args "$(basename "$0")" "$@"
require_cmd node
require_cmd jq
require_cmd cargo

BUILD="${ROOT_DIR}/tools/build-web.sh"
TMP="$(mktemp -d "${TMPDIR:-/tmp}/fandhe-test-build-web.XXXXXX")"
# dist/ 配下の出力先を試すケース用。既存の dist/ のファイルに触れないよう専用ディレクトリを確保し、それだけを消す。
DIST_TMP=""
trap 'rm -rf "${TMP}"; if [ -n "${DIST_TMP}" ]; then rm -rf "${DIST_TMP}"; fi' EXIT

FAILURES=0
fail() {
  echo "FAIL: $*" >&2
  FAILURES=$((FAILURES + 1))
}
pass() {
  echo "ok: $*" >&2
}
# check <説明> <コマンド...>: コマンドが成功すれば ok、失敗すれば FAIL を数える。
check() {
  local desc="$1"
  shift
  if "$@"; then pass "${desc}"; else fail "${desc}"; fi
}
# check_fails <説明> <コマンド...>: コマンドが非 0 で終わることを確かめる。
check_fails() {
  local desc="$1"
  shift
  if "$@" >/dev/null 2>&1; then fail "${desc}"; else pass "${desc}"; fi
}

# check_status <説明> <期待する終了状態> <コマンド...>: 終了状態が期待と完全に一致することを確かめる。
# grep の 1（不一致）と 2（ファイル欠落等の検査失敗）を区別するために使う。
check_status() {
  local desc="$1" want="$2" rc=0
  shift 2
  "$@" >/dev/null 2>&1 || rc=$?
  if [ "${rc}" -eq "${want}" ]; then pass "${desc}"; else fail "${desc} (exit ${rc}, want ${want})"; fi
}

# wasm_exports <wasm>: 書き出し名を 1 行ずつ出す。
wasm_exports() {
  node -e '
    const fs = require("fs");
    const m = new WebAssembly.Module(fs.readFileSync(process.argv[1]));
    for (const e of WebAssembly.Module.exports(m)) console.log(e.name);
  ' "$1"
}
# has_export <regex> <wasm>: 書き出しの取得に失敗したら失敗。取得できたうえで一致があれば成功。
has_export() {
  local exports rc=0
  exports="$(wasm_exports "$2")" || return 1
  printf '%s\n' "${exports}" | grep -q "$1" || rc=$?
  [ "${rc}" -eq 0 ]
}
# no_debug_export <wasm>: 書き出しの取得に成功し、かつ debug_* が無い（grep の終了状態 1）ときだけ成功。
# 取得失敗や grep の検査失敗（2 以上）を「該当なし」と読み替えない。
no_debug_export() {
  local exports rc=0
  exports="$(wasm_exports "$1")" || return 1
  [ -n "${exports}" ] || return 1
  printf '%s\n' "${exports}" | grep -q '^debug_' || rc=$?
  [ "${rc}" -eq 1 ]
}

DELIVERY="${TMP}/delivery"
DELIVERY_IR="${TMP}/delivery-ir"
TESTCFG="${TMP}/test"
echo '{"ir":"sample"}' >"${TMP}/ir.json"

log "building delivery config"
OUT_DIR="${DELIVERY}" "${BUILD}" >/dev/null 2>"${TMP}/delivery-noir.log" || { cat "${TMP}/delivery-noir.log" >&2; exit 1; }
log "building delivery config with IR_FILE"
# 相対パスの IR_FILE が、ビルド中の cd に影響されず呼び出し元の cwd 基準で解決されることも確かめる。
(cd "${TMP}" && OUT_DIR="${DELIVERY_IR}" IR_FILE="ir.json" "${BUILD}" >/dev/null)
log "building test config"
OUT_DIR="${TESTCFG}" TEST_HOOKS=1 "${BUILD}" >/dev/null 2>"${TMP}/test.log" || { cat "${TMP}/test.log" >&2; exit 1; }

# (e) 用: 本物の IR（fandhe-pack compile の標準出力。画面に配る IR はこの出力そのもの）を作り、配信する設定に入れる。
FANDHE_PACK_BIN="$("${DIR}/build-pack-bin.sh")"
PACK_DIR="${ROOT_DIR}/testdata/engine-event-consistency/test-data/min-3step-pack"
COMPILED="${TMP}/ir-compiled.json"
if ! "${FANDHE_PACK_BIN}" compile "${PACK_DIR}" >"${COMPILED}"; then
  echo "error: fandhe-pack compile failed" >&2
  exit 1
fi
DELIVERY_PACK="${TMP}/delivery-pack"
log "building delivery config (release) with compiled IR"
if ! OUT_DIR="${DELIVERY_PACK}" IR_FILE="${COMPILED}" TEST_HOOKS="" "${BUILD}" release >/dev/null 2>"${TMP}/delivery-pack.log"; then
  cat "${TMP}/delivery-pack.log" >&2
  echo "error: delivery config (release) with compiled IR failed to build" >&2
  exit 1
fi

WASM="wasm/fandhe_workshop_web_bg.wasm"

echo "-- (a) delivery config" >&2
check "mount_app is exported" has_export '^mount_app$' "${DELIVERY}/${WASM}"
# 試験用の口が 0 件であること（SHELL-35・BUILD-27）と、試験の設定との対照（TASK-82）。
check "tools/check-delivery.sh passes with the test config as control" "${ROOT_DIR}/tools/check-delivery.sh" --control "${TESTCFG}" "${DELIVERY}"
check "no ir/ without IR_FILE" test ! -e "${DELIVERY}/ir"
# 同梱の IR の印（TASK-112 2/2）。IR_FILE が無い配信物は meta も印も持たず、app.js は ./ir/main.json を取得しない。
check_status "no fandhe-ir meta without IR_FILE" 1 grep -q 'fandhe-ir' "${DELIVERY}/index.html"
check_status "no fandhe:ir marker without IR_FILE" 1 grep -q 'fandhe:ir' "${DELIVERY}/index.html"
# 受講者の入力・履歴を外部へ送る手段が無いこと（SAFE-16・TASK-153）。wasm-opt の有無で skip しない。
check "no network capability in the delivery config (check-no-egress dist)" "${DIR}/check-no-egress.sh" dist "${DELIVERY}"

echo "-- (b) delivery config with IR_FILE" >&2
check "ir/main.json matches IR_FILE" cmp -s "${TMP}/ir.json" "${DELIVERY_IR}/ir/main.json"
check "fandhe-ir meta exists with IR_FILE" grep -q '<meta name="fandhe-ir" content="1">' "${DELIVERY_IR}/index.html"
check_status "no fandhe:ir marker with IR_FILE" 1 grep -q 'fandhe:ir' "${DELIVERY_IR}/index.html"
check "mount_app is exported with IR_FILE" has_export '^mount_app$' "${DELIVERY_IR}/${WASM}"
check "tools/check-delivery.sh passes with IR_FILE" "${ROOT_DIR}/tools/check-delivery.sh" "${DELIVERY_IR}"

echo "-- (c) test config" >&2
# 試験の設定に口が有ること（対照）は check-delivery.sh の --control が確かめる（上の (a)）。
# 試験の設定は試験データの教材を埋め込むため、同梱の IR の印は meta にも印のままにも残さない。
check_status "no fandhe-ir meta in the test config" 1 grep -q 'fandhe-ir' "${TESTCFG}/index.html"
check_status "no fandhe:ir marker in the test config" 1 grep -q 'fandhe:ir' "${TESTCFG}/index.html"
check_status "test config built as config: test / profile: release" 0 grep -q 'config: test / profile: release' "${TMP}/test.log"

echo "-- (e) delivery config (release) with compiled IR" >&2
check_status "built as config: delivery / profile: release" 0 grep -q 'config: delivery / profile: release' "${TMP}/delivery-pack.log"
check_status "ir line says ir/main.json (BUILD-14)" 0 grep -q '\] ir: ir/main.json' "${TMP}/delivery-pack.log"
check_status "ir line says none without IR_FILE (BUILD-14)" 0 grep -q '\] ir: none' "${TMP}/delivery-noir.log"
check_status "ir line says embedded fixtures in the test config" 0 grep -q '\] ir: test fixtures' "${TMP}/test.log"
check "ir/main.json is byte-identical to fandhe-pack compile output" cmp -s "${COMPILED}" "${DELIVERY_PACK}/ir/main.json"
check "ir/main.json has the IR shape" jq -e '(.format_version | type == "number") and (.pack.id | type == "string")' "${DELIVERY_PACK}/ir/main.json"
check "mount_app is exported (compiled IR)" has_export '^mount_app$' "${DELIVERY_PACK}/${WASM}"
check "no network capability with compiled IR (check-no-egress dist)" "${DIR}/check-no-egress.sh" dist "${DELIVERY_PACK}"
# wasm-opt の有無に依らず流す（`name` セクションを除いて数えるため。tools/wasm-scan.mjs）。CI の SKIP_WASM_OPT=1 でも通る。
check "tools/check-delivery.sh passes (compiled IR)" "${ROOT_DIR}/tools/check-delivery.sh" "${DELIVERY_PACK}"
# 雛形の成果物の形（docs/template-layout.md の 5 節。雛形のビルドができるまではエンジンの配信物で確かめる）
check "artifact form of the template layout (check-template-layout --dist)" "${DIR}/check-template-layout.sh" --dist "${DELIVERY_PACK}"
# 記録のみ（判定に使わない）。基点の様式は TASK-78 2/2。
echo "info: $(grep -m1 'wasm-opt' "${TMP}/delivery-pack.log" || echo 'wasm-opt: (no line)')" >&2

echo "-- (d) misuse" >&2
check_fails "TEST_HOOKS=0 is rejected" env TEST_HOOKS=0 OUT_DIR="${TMP}/m1" "${BUILD}"
check_fails "unknown argument is rejected" env OUT_DIR="${TMP}/m2" "${BUILD}" bogus
mkdir -p "${TMP}/nonempty"
echo keep >"${TMP}/nonempty/file"
check_fails "non-empty OUT_DIR outside dist/ is rejected" env OUT_DIR="${TMP}/nonempty" "${BUILD}"
check "non-empty OUT_DIR is left intact" test -f "${TMP}/nonempty/file"
check_status "empty OUT_DIR is rejected" 2 env OUT_DIR= "${BUILD}"
mkdir -p "${TMP}/sub"
check_status "OUT_DIR ending in .. is rejected" 2 env OUT_DIR="${TMP}/sub/.." "${BUILD}"
check_status "OUT_DIR ending in . is rejected" 2 env OUT_DIR="${TMP}/sub/." "${BUILD}"
check "dir behind .. is left intact" test -d "${TMP}/sub"
check_status "missing IR_FILE is rejected" 2 env IR_FILE="${TMP}/missing.json" OUT_DIR="${TMP}/m3" "${BUILD}"
# 出力先の配下にある IR（シンボリックリンク経由を含む）は、削除で入力が消えるため削除前に拒否する。
mkdir -p "${TMP}/inside/ir" "${TMP}/elsewhere"
echo '{"ir":"keep"}' >"${TMP}/inside/ir/main.json"
ln -s "${TMP}/inside/ir/main.json" "${TMP}/elsewhere/link.json"
check_status "IR_FILE inside OUT_DIR is rejected" 2 env IR_FILE="${TMP}/inside/ir/main.json" OUT_DIR="${TMP}/inside" "${BUILD}"
check_status "symlinked IR_FILE inside OUT_DIR is rejected" 2 env IR_FILE="${TMP}/elsewhere/link.json" OUT_DIR="${TMP}/inside" "${BUILD}"
check "IR_FILE inside OUT_DIR is left intact" test -f "${TMP}/inside/ir/main.json"
# IR_FILE と OUT_DIR が同一のファイルでも、削除前に拒否して入力を残す（dist/ 配下の出力先でも同じ）。
echo '{"ir":"keep"}' >"${TMP}/same.json"
check_status "IR_FILE equal to OUT_DIR is rejected" 2 env IR_FILE="${TMP}/same.json" OUT_DIR="${TMP}/same.json" "${BUILD}"
check "IR_FILE equal to OUT_DIR is left intact" test -f "${TMP}/same.json"
mkdir -p "${ROOT_DIR}/dist"
DIST_TMP="$(mktemp -d "${ROOT_DIR}/dist/test-build-web.XXXXXX")"
SAME_DIST="${DIST_TMP}/same.json"
echo '{"ir":"keep"}' >"${SAME_DIST}"
check_status "IR_FILE equal to OUT_DIR under dist/ is rejected" 2 env IR_FILE="${SAME_DIST}" OUT_DIR="${SAME_DIST}" "${BUILD}"
check "IR_FILE equal to OUT_DIR under dist/ is left intact" test -f "${SAME_DIST}"

if [ "${FAILURES}" -ne 0 ]; then
  echo "error: ${FAILURES} check(s) failed" >&2
  exit 1
fi
log "all checks passed"
