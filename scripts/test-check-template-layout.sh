#!/usr/bin/env bash
# scripts/check-template-layout.sh の回帰テスト（`make test-check-template-layout`。CI の check ジョブが流す。#1186）。
#
# 確かめること: 誤用の拒否（2）・今の雛形と合成の成果物の合格・崩した写しが狙った項目の名前つきで 1 になること。
# 置き換えは bash の文字列置換で行い、置き換えが起きないときはテスト自体を失敗にする（負の対照の空振りを防ぐ）。
# 終了コード: 0 = 全件期待どおり / 1 = 期待と違う件がある
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"
reject_args "$(basename "$0")" "$@"

SCRIPT="${DIR}/check-template-layout.sh"
SRC="${ROOT_DIR}/template-workshop"
require_cmd ruby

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
  else
    ok "${name}"
  fi
}

N=0
# fresh: 雛形の写しを新しく作り、そのパスを T に入れる（examples は大きく、判定に関わらないので写さない）
T=""
fresh() {
  N=$((N + 1))
  T="${WORK}/t${N}"
  mkdir "${T}"
  (cd "${SRC}" && tar cf - --exclude ./examples .) | (cd "${T}" && tar xf -)
}

# edit <ファイル(写しからの相対)> <置き換え前> <置き換え後>
edit() {
  local f="${T}/$1" s
  s="$(cat "${f}")"
  if [[ "${s}" != *"$2"* ]]; then
    ng "mutation did not apply to $1"
    return 0
  fi
  printf '%s\n' "${s/"$2"/"$3"}" >"${f}"
}

expect "unknown argument exits 2" 2 "" --bogus
expect "--template without a value exits 2" 2 "" --template
expect "a missing template directory exits 2" 2 "" --template "${WORK}/none"
expect "the current template passes" 0 "" --template "${SRC}"
expect "no arguments checks the current template" 0 ""

WF=".github/workflows"
fresh; rm "${T}/ENGINE_REV"
expect "ENGINE_REV is missing" 1 ":L1" --template "${T}"
fresh; rm -r "${T}/packs"
expect "packs/ is missing" 1 ":L1" --template "${T}"
fresh; rm "${T}/${WF}/deploy.yml"
expect "deploy.yml is missing" 1 ":L1" --template "${T}"
fresh; mkdir "${T}/crates"
expect "an entry outside the definition (engine source)" 1 ":L2" --template "${T}"
fresh; printf 'main\n' >"${T}/ENGINE_REV"
expect "ENGINE_REV is a branch name, not a commit" 1 ":D1" --template "${T}"
fresh; edit "${WF}/deploy.yml" $'on:\n  workflow_dispatch:' $'on:\n  push:\n  workflow_dispatch:'
expect "deploy runs on push" 1 ":C2" --template "${T}"
fresh; edit "${WF}/deploy.yml" "    if: github.repository == 'Fandhe-AI/fandhe-workshop'"$'\n' ""
expect "deploy job without the fork guard" 1 ":C2" --template "${T}"
fresh; printf '%s\n' "  deploy:" "    runs-on: ubuntu-latest" "    steps:" "      - run: exit 1" >>"${T}/${WF}/ci.yml"
expect "a deploy job in ci.yml" 1 ":C3" --template "${T}"
fresh
# shellcheck disable=SC2016 # Actions の式を文字列のまま置き換える
edit "${WF}/ci.yml" 'ref: ${{ steps.rev.outputs.rev }}' 'ref: main'
expect "ci.yml fetches the engine by a branch, not ENGINE_REV" 1 ":D2" --template "${T}"
fresh; edit "${WF}/ci.yml" $'permissions:\n  contents: read' $'permissions:\n  contents: write'
expect "ci.yml has write permission" 1 ":C1" --template "${T}"

# 成果物（tools/build-web.sh の出力の形を合成する。実物は scripts/test-build-web.sh が流す）
D="${WORK}/dist"
mkdir -p "${D}/wasm" "${D}/ir"
cp "${ROOT_DIR}/crates/web/static/index.html" "${ROOT_DIR}/crates/web/static/app.js" "${ROOT_DIR}/crates/web/static/app.css" "${D}/"
printf '{}\n' >"${D}/ir/main.json"
: >"${D}/wasm/fandhe_workshop_web_bg.wasm"
expect "a synthetic dist passes" 0 "" --dist "${D}"
expect "--dist with a missing directory exits 2" 2 "" --dist "${WORK}/none"
mv "${D}/ir/main.json" "${D}/main.json.bak"
expect "dist without ir/main.json" 1 ":S1" --dist "${D}"
mv "${D}/main.json.bak" "${D}/ir/main.json"
rm "${D}/wasm/fandhe_workshop_web_bg.wasm"
expect "dist without a .wasm" 1 ":S1" --dist "${D}"
: >"${D}/wasm/fandhe_workshop_web_bg.wasm"
cp "${D}/index.html" "${D}/index.orig"
T="${D}"
edit index.html 'href="./app.css"' 'href="/app.css"'
expect "a root-absolute href" 1 ":S2" --dist "${D}"
cp "${D}/index.orig" "${D}/index.html"
edit index.html 'src="./app.js"' "src='https://example.invalid/app.js'"
expect "an external src" 1 ":S2" --dist "${D}"
cp "${D}/index.orig" "${D}/index.html"
edit index.html 'src="./app.js"' 'src="./../app.js"'
expect "a src going up with ../" 1 ":S2" --dist "${D}"

if [ "${FAILS}" -ne 0 ]; then
  echo "error: ${FAILS} case(s) failed" >&2
  exit 1
fi
echo "ok: all cases passed" >&2
