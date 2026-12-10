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
for c in ruby tar grep cat cp mv rm mkdir chmod ln seq; do
  require_cmd "${c}" || exit 1
done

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
expect "a trailing slash keeps the top rust-toolchain.toml allowed" 0 "" --template "${SRC}/"
expect "no arguments checks the current template" 0 ""

WF=".github/workflows"
# 上の階層と兄弟のディレクトリの名前。check-testdata-refs.sh の照合に自分が当たらないよう組み立てる
UP=".."
SIBLING="03-""poc"
fresh; rm "${T}/ENGINE_REV"
expect "ENGINE_REV is missing" 1 ":L1" --template "${T}"
fresh; rm -r "${T}/packs"
expect "packs/ is missing" 1 ":L1" --template "${T}"
fresh; rm "${T}/${WF}/deploy.yml"
expect "deploy.yml is missing" 1 ":L1" --template "${T}"
fresh; mkdir "${T}/crates"
expect "an entry outside the definition (engine source)" 1 ":L2" --template "${T}"
# 直下でなくても、エンジンのソースの写しは拒否する
fresh; mkdir -p "${T}/docs/engine"; : >"${T}/docs/engine/Cargo.toml"
expect "a Cargo.toml under docs/" 1 ":L3" --template "${T}"
fresh; : >"${T}/packs/main.rs"
expect "a .rs file under packs/" 1 ":L3" --template "${T}"
fresh; mkdir -p "${T}/testdata/crates"
expect "a crates directory under testdata/" 1 ":L3" --template "${T}"
# 直下の rust-toolchain.toml（T）は除くが、下の階層のものは拒否する
fresh; : >"${T}/packs/rust-toolchain.toml"
expect "a rust-toolchain.toml under packs/" 1 ":L3" --template "${T}"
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
fresh; edit "${WF}/ci.yml" "runs-on: ubuntu-latest" "runs-on: self-hosted"
expect "ci.yml runs on a self-hosted runner" 1 ":A6" --template "${T}"
# 組織専用の gha-light-public（本 repo の ci.yml だけが、式の形で使う。2026-12-10 承認）は、外部向けの雛形では許さない
fresh; edit "${WF}/ci.yml" "runs-on: ubuntu-latest" "runs-on: gha-light-public"
expect "ci.yml runs on gha-light-public" 1 ":A6" --template "${T}"
# shellcheck disable=SC2016 # Actions の式を文字列のまま置き換える
fresh; edit "${WF}/ci.yml" "runs-on: ubuntu-latest" "runs-on: \${{ github.repository == 'Fandhe-AI/fandhe-workshop' && 'gha-light-public' || 'ubuntu-latest' }}"
expect "ci.yml runs on the gha-light-public expression" 1 ":A6" --template "${T}"
fresh; edit "${WF}/ci.yml" "runs-on: ubuntu-latest" "runs-on: [self-hosted, gha-light-public]"
expect "ci.yml runs on a self-hosted label list with gha-light-public" 1 ":A6" --template "${T}"
fresh; edit "${WF}/deploy.yml" "runs-on: ubuntu-latest" "runs-on: gha-light-public"
expect "deploy.yml runs on gha-light-public" 1 ":A6" --template "${T}"
# 道具の版（T）と雛形の外への参照（X）
fresh; rm "${T}/rust-toolchain.toml"
expect "rust-toolchain.toml is missing" 1 ":L1" --template "${T}"
fresh; rm "${T}/docs/toolchain.md"
expect "the tool version list is missing" 1 ":L1" --template "${T}"
fresh; edit rust-toolchain.toml 'channel = "stable"' 'channel = "1.98.0"'
expect "rust-toolchain.toml pins a Rust version" 1 "channel is '1.98.0'" --template "${T}"
fresh; edit rust-toolchain.toml 'targets = ["wasm32-unknown-unknown"]' 'targets = []'
expect "rust-toolchain.toml without the wasm target" 1 "targets does not include" --template "${T}"
fresh
# shellcheck disable=SC2016 # 表の行のバッククォートを文字のまま置き換える
edit docs/toolchain.md '| `wasm-bindgen` | `0.2.128` |' '| `wasm-bindgen` | `0.2.129` |'
expect "the list has a different wasm-bindgen" 1 "wasm-bindgen is '0.2.129'" --template "${T}"
fresh
# shellcheck disable=SC2016 # 表の行のバッククォートを文字のまま置き換える
edit docs/toolchain.md '| `playwright` | `1.63.0` |' '| `playwright` | |'
expect "the list has no Playwright version" 1 "key: playwright" --template "${T}"
fresh
# shellcheck disable=SC2016 # 表の行のバッククォートを文字のまま置き換える
edit docs/toolchain.md '| `chromium` | `153.0.8010.12` |' '| `chromium` | `latest` |'
expect "the list has an unpinned Chromium" 1 "chromium 'latest'" --template "${T}"
fresh
# shellcheck disable=SC2016 # 表の行のバッククォートを文字のまま置き換える
edit docs/toolchain.md '| `chromium` | `153.0.8010.12` |' '| `chromium` | `153.0.8010.1` |'
expect "the list has a prefix of the Chromium version" 1 "chromium '153.0.8010.1'" --template "${T}"
fresh; printf '%s\n' "- data: ${UP}/${UP}/testdata/x.json" >>"${T}/docs/toolchain.md"
expect "a reference outside the template" 1 "escapes the repository root" --template "${T}"
fresh; printf '%s\n' "      - run: cat ${UP}/${SIBLING}/fixtures.json" >>"${T}/${WF}/ci.yml"
expect "ci.yml reads a sibling directory" 1 "escapes the repository root" --template "${T}"
# リンクは末端の必須項目だけでなく、親（.github）と任意の配下（packs/）も見る。直し前はどちらも 0 で通った
fresh; mv "${T}/.github" "${T}.github"; ln -s "${T}.github" "${T}/.github"
expect "a symlinked parent directory (.github)" 1 ":L1" --template "${T}"
fresh; ln -s ../README.md "${T}/packs/link"
expect "a symbolic link under packs/" 1 ":L1" --template "${T}"
# 読めない配下で列挙が失敗したら 2（直し前は直下しか列挙せず 0 で通った）。root では読めてしまうので省く
fresh; mkdir "${T}/docs/locked"; chmod 000 "${T}/docs/locked"
if [ -r "${T}/docs/locked" ]; then
  ok "# skip: an unreadable subdirectory (readable as this user)"
else
  expect "an unreadable subdirectory stops with 2" 2 "check incomplete" --template "${T}"
fi
chmod 755 "${T}/docs/locked"

# 成果物（tools/build-web.sh の出力の形を合成する。実物は scripts/test-build-web.sh が流す）
D="${WORK}/dist"
mkdir -p "${D}/wasm" "${D}/ir"
cp "${ROOT_DIR}/crates/web/static/index.html" "${ROOT_DIR}/crates/web/static/app.js" "${ROOT_DIR}/crates/web/static/app.css" "${D}/"
printf '{}\n' >"${D}/ir/main.json"
: >"${D}/wasm/fandhe_workshop_web_bg.wasm"
expect "a synthetic dist passes" 0 "" --dist "${D}"
# 2 つ以上の .wasm も「1 つ以上」を満たす（直し前は pipefail と grep -q の SIGPIPE で S1 になりえた）
for i in $(seq 1 200); do : >"${D}/wasm/extra${i}.wasm"; done
expect "dist with many .wasm files passes" 0 "" --dist "${D}"
rm -f "${D}"/wasm/extra*.wasm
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
cp "${D}/index.orig" "${D}/index.html"
edit index.html 'src="./app.js"' $'src\n="/app.js"'
expect "a root-absolute src split by a newline" 1 ":S2" --dist "${D}"
cp "${D}/index.orig" "${D}/index.html"
edit index.html 'src="./app.js"' $'src=\n  "/app.js"'
expect "a root-absolute src with the value on the next line" 1 ":S2" --dist "${D}"
# 要素の属性だけを読む。コメント・data-href・script の文字列・属性値の中の src= は数えない
cp "${D}/index.orig" "${D}/index.html"
edit index.html '</head>' $'<!-- <script src="/old.js"></script> -->\n<script src="./app.js">var s = \'<img src="/x">\';</script>\n</head>'
edit index.html '<body' '<body data-href="/x" title="href=/x"'
expect "src/href in a comment, data-href, a script body and an attribute value pass" 0 "" --dist "${D}"
cp "${D}/index.orig" "${D}/index.html"
edit index.html '</head>' $'<!-- note -->\n<script src="/x"></script>\n</head>'
expect "a root-absolute src next to a comment" 1 ":S2" --dist "${D}"
# 空・空白だけ・値なしの属性も `./` で始まらない（直し前はコマンド置換が末尾の空行を落として 0 で通った）
cp "${D}/index.orig" "${D}/index.html"
edit index.html '</body>' '<a href=""></a></body>'
expect "an empty href at the end" 1 ":S2" --dist "${D}"
cp "${D}/index.orig" "${D}/index.html"
edit index.html 'src="./app.js"' 'src=""'
expect "an empty src as the last attribute" 1 ":S2" --dist "${D}"
printf '<a href=""></a>\n' >"${D}/index.html"
expect "an index.html whose only attribute is an empty href" 1 ":S2" --dist "${D}"
cp "${D}/index.orig" "${D}/index.html"
edit index.html 'src="./app.js"' 'src="   "'
expect "a src of spaces only" 1 ":S2" --dist "${D}"
cp "${D}/index.orig" "${D}/index.html"
edit index.html '</body>' '<a href></a></body>'
expect "an href without a value" 1 ":S2" --dist "${D}"
cp "${D}/index.orig" "${D}/index.html"
edit index.html 'src="./app.js"' 'SRC="/app.js"'
expect "an upper-case SRC" 1 ":S2" --dist "${D}"
cp "${D}/index.orig" "${D}/index.html"
edit index.html 'href="./app.css"' 'href="/app.css"'
edit index.html '</body>' '<a href=""></a></body>'
expect "each violating value is counted" 1 "2 violation(s)" --dist "${D}"
# ブラウザが上の階層と読む書き方（`..` で終わる・`%2e%2e`・`\`・改行を挟む）
for v in './..' './%2E%2e/app.js' './a\..\..\app.js' './.&#10;./app.js'; do
  cp "${D}/index.orig" "${D}/index.html"
  edit index.html 'src="./app.js"' "src=\"${v}\""
  expect "a src going up written as ${v}" 1 ":S2" --dist "${D}"
done
# `<!-->`・`<!--->` はブラウザがそこでコメントを閉じるので、後ろの要素を数える
for c in '<!-->' '<!--->'; do
  cp "${D}/index.orig" "${D}/index.html"
  edit index.html '</body>' "${c}<img src=\"/x\">--></body>"
  expect "a src after an abrupt comment ${c}" 1 ":S2" --dist "${D}"
done
# UTF-8 として読めない index.html は判定できないので 2
cp "${D}/index.orig" "${D}/index.html"
printf '\377\376<\000a\000>\000' >"${D}/index.html"
expect "an index.html that is not UTF-8 stops with 2" 2 "check incomplete" --dist "${D}"
# 読めない index.html は 2（直し前は grep の失敗がプロセス置換に隠れて 0 で通った）。root では省く
cp "${D}/index.orig" "${D}/index.html"
chmod 000 "${D}/index.html"
if [ -r "${D}/index.html" ]; then
  ok "# skip: an unreadable index.html (readable as this user)"
else
  expect "an unreadable index.html stops with 2" 2 "check incomplete" --dist "${D}"
fi
chmod 644 "${D}/index.html"

if [ "${FAILS}" -ne 0 ]; then
  echo "error: ${FAILS} case(s) failed" >&2
  exit 1
fi
echo "ok: all cases passed" >&2
