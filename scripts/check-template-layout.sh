#!/usr/bin/env bash
# 雛形が構成の定義（docs/template-layout.md 版 1）に適合することの検査（`make check-template-layout`。#1186）。
#
# 判定項目（エラー行の `<項目>` がこの名前で出る）
#   L1 必須のファイル・ディレクトリがあり、雛形の中にシンボリックリンクが無い / L2 直下に定義の外の項目が無い
#   V・J エンジンの版の指定の形とジョブの分離。scripts/check-fork-ci.sh の D（--pack-workflow）・
#     A5・B・C1・C3（--ci）・C2（--deploy）に任せる（検査を二重に書かない）。項目名は check-fork-ci のまま出る
#   S1 成果物に必須のファイルがある / S2 index.html の src・href が全て `./` で始まる（サブパスの下で解決する）
#
# 使い方: scripts/check-template-layout.sh [--template <dir>] [--dist <dir>]
#   引数なし: --template template-workshop と同じ。--dist は tools/build-web.sh の出力（scripts/test-build-web.sh が渡す）
# 終了コード: 0 = 合格 / 1 = 違反あり / 2 = 誤用、または検査を完了できない（fail-closed）。
# 回帰テスト: scripts/test-check-template-layout.sh
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"
for c in find grep sed tr; do
  require_cmd "${c}" || exit 2
done

# 定義の 2 節の表と同じ並び。変えるときは docs/template-layout.md の版を上げる
REQUIRED_FILES="README.md LICENSE-MIT LICENSE-APACHE ENGINE_REV .github/workflows/ci.yml .github/workflows/deploy.yml"
REQUIRED_DIRS="packs testdata docs"
# 直下に置いてよい項目。examples はエンジン repo の中だけの例の置き場（D-91）
ALLOWED_TOP="README.md LICENSE-MIT LICENSE-APACHE ENGINE_REV .github packs testdata docs examples"
DIST_FILES="index.html app.js app.css ir/main.json"

usage() {
  echo "usage: $(basename "$0") [--template <dir>] [--dist <dir>]" >&2
  exit 2
}

TEMPLATE=""
DIST=""
while [ "$#" -gt 0 ]; do
  [ "$#" -ge 2 ] || usage
  case "$1" in
    --template) TEMPLATE="$2" ;;
    --dist) DIST="$2" ;;
    *) usage ;;
  esac
  shift 2
done
[ -n "${TEMPLATE}${DIST}" ] || TEMPLATE="${ROOT_DIR}/template-workshop"
for d in "${TEMPLATE}" "${DIST}"; do
  if [ -n "${d}" ] && [ ! -d "${d}" ]; then
    echo "error: not a directory: ${d}" >&2
    exit 2
  fi
done

VIOLATIONS=0
report() {
  echo "error: $*" >&2
  VIOLATIONS=$((VIOLATIONS + 1))
}

# 列挙・抽出が失敗したまま合格にしない（fail-closed）
incomplete() {
  echo "error: $* (check incomplete)" >&2
  exit 2
}

in_list() { # <word> <space separated list>
  case " $2 " in *" $1 "*) return 0 ;; esac
  return 1
}

check_template() {
  local t="$1" f name list missing=0 rc=0
  # リンクは複製の先で別の物を指しうるため、親（.github など）や任意の配下を含めて 1 つも認めない
  list="$(find "${t}" -mindepth 1 -type l)" || incomplete "cannot list symbolic links under ${t}"
  if [ -n "${list}" ]; then
    while IFS= read -r f; do
      report "${f}:L1 symbolic link is not allowed"
    done <<<"${list}"
    missing=1
  fi
  for f in ${REQUIRED_FILES}; do
    if [ ! -f "${t}/${f}" ]; then
      report "${t}/${f}:L1 required file is missing"
      missing=1
    fi
  done
  for f in ${REQUIRED_DIRS}; do
    [ -d "${t}/${f}" ] || report "${t}/${f}:L1 required directory is missing"
  done
  # 名前に改行があると分かれて出るが、どの断片も定義の外として報告される
  list="$(find "${t}" -mindepth 1 -maxdepth 1)" || incomplete "cannot list ${t}"
  while IFS= read -r f; do
    [ -n "${f}" ] || continue
    name="${f##*/}"
    in_list "${name}" "${ALLOWED_TOP}" || report "${f}:L2 not in the layout definition (docs/template-layout.md)"
  done <<<"${list}"

  # 版の指定とワークフローの欠け・リンクは L1 で報告済み。欠けたまま渡すと check-fork-ci が 2 で止まるため渡さない
  [ "${missing}" -eq 0 ] || return 0
  local wf="${t}/.github/workflows"
  "${DIR}/check-fork-ci.sh" --ci "${wf}/ci.yml" --deploy "${wf}/deploy.yml" \
    --pack-workflow "${wf}/ci.yml" --engine-rev "${t}/ENGINE_REV" || rc=$?
  case "${rc}" in
    0) ;;
    1) VIOLATIONS=$((VIOLATIONS + 1)) ;;
    *)
      echo "error: check-fork-ci could not complete (exit ${rc})" >&2
      exit 2
      ;;
  esac
}

check_dist() {
  local d="$1" f v list=""
  for f in ${DIST_FILES}; do
    [ -f "${d}/${f}" ] || report "${d}/${f}:S1 required file is missing"
  done
  if [ -d "${d}/wasm" ]; then
    list="$(find "${d}/wasm" -maxdepth 1 -type f -name '*.wasm')" || incomplete "cannot list ${d}/wasm"
  fi
  [ -n "${list}" ] || report "${d}/wasm:S1 no .wasm file"
  [ -f "${d}/index.html" ] || return 0
  # 属性の名前・= ・値の間に改行を挟めるため、改行を空白に変えて 1 行にしてから取る
  v="$(tr '\r\n' '  ' <"${d}/index.html")" || incomplete "cannot read ${d}/index.html"
  # HTML を読まず文字列で取るため、コメントや data-href の中も S2 に数える。誤りは正しい成果物を
  # 落とす側だけで、雛形の出す HTML は形が決まっているため実際には起きない。属性だけを読む形は #2468
  # grep の 1 は一致なし（src・href が無い）。2 以上は読めなかった
  list="$(printf '%s\n' "${v}" |
    grep -oiE '(src|href)[[:space:]]*=[[:space:]]*("[^"]*"|'"'"'[^'"'"']*'"'"'|[^[:space:]>]+)')" || [ "$?" -eq 1 ] ||
    incomplete "cannot extract src/href from ${d}/index.html"
  [ -n "${list}" ] || return 0
  list="$(printf '%s\n' "${list}" | sed -E 's/^[^=]*=[[:space:]]*//; s/^["'"'"']//; s/["'"'"']$//')" ||
    incomplete "cannot extract src/href values from ${d}/index.html"
  # 値は出さない（配信物は教材の作成者が作る）。`./` 以外（`/`・`//`・スキーム・`../`）はサブパスの外を指しうる
  while IFS= read -r v; do
    case "${v}" in
      ./*) case "${v}" in *../*) report "${d}/index.html:S2 src/href must not go up with ../" ;; esac ;;
      *) report "${d}/index.html:S2 src/href must start with ./" ;;
    esac
  done <<<"${list}"
}

[ -z "${TEMPLATE}" ] || check_template "${TEMPLATE}"
[ -z "${DIST}" ] || check_dist "${DIST}"

if [ "${VIOLATIONS}" -ne 0 ]; then
  echo "error: ${VIOLATIONS} violation(s) in the template layout check" >&2
  exit 1
fi
echo "ok: template layout check passed" >&2
