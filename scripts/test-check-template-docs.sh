#!/usr/bin/env bash
# scripts/check-template-docs.sh の回帰テスト（`make test-check-template-docs`。CI の check ジョブが流す。#1200）。
#
# 確かめること: 雛形の写しで合格すること、誤用の拒否（2）と、崩した写しが狙った項目（N1〜N7）の名前つきで 1 になること。
# 前提: 雛形の ENGINE_REV の commit が手元の git にある（浅い clone では先に fetch する。CI の check ジョブ）
# 終了コード: 0 = 全件期待どおり / 1 = 期待と違う件がある
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"
reject_args "$(basename "$0")" "$@"

SCRIPT="${DIR}/check-template-docs.sh"
SRC="${ROOT_DIR}/template-workshop"
for c in git tar grep sed mkdir rm; do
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
    ng "${name} (exit ${rc}, expected ${want}): ${out}"
  elif [ -n "${word}" ] && ! printf '%s\n' "${out}" | grep -qF -- "${word}"; then
    ng "${name} (no ${word} in the output): ${out}"
  else
    ok "${name}"
  fi
}

REV="$(cat "${SRC}/ENGINE_REV")"
URL="https://github.com/Fandhe-AI/fandhe-workshop/blob"
N=0
# fresh: 雛形の写しを作る（README が examples/ を相対リンクで指すため examples も写す）。パスは T に入る
T=""
fresh() {
  N=$((N + 1))
  T="${WORK}/t${N}"
  mkdir "${T}"
  (cd "${SRC}" && tar cf - .) | (cd "${T}" && tar xf -)
}
# edit <file> <sed の式>: 写しの中の 1 ファイルを書き替える（BSD・GNU の sed の -i の差を避ける）
edit() {
  sed "$2" "${T}/$1" >"${T}/$1.new"
  mv "${T}/$1.new" "${T}/$1"
}

expect "unknown argument exits 2" 2 "" --bogus
expect "a missing template directory exits 2" 2 "" --template "${WORK}/none"

fresh
expect "the template as is passes" 0 "" --template "${T}"
fresh; printf 'v0.1.0\n' >"${T}/ENGINE_REV"
expect "ENGINE_REV is not a commit" 1 ":N1" --template "${T}"
fresh; printf '%040d\n' 0 >"${T}/ENGINE_REV"
expect "ENGINE_REV names a commit that is not here" 1 ":N1" --template "${T}"
fresh; printf '[x](%s/main/docs/cli.md)\n' "${URL}" >>"${T}/docs/toolchain.md"
expect "a link to a mutable ref" 1 "docs/toolchain.md:N2" --template "${T}"
fresh; printf '%040d\n' 0 >"${T}/zero"
edit README.md "s|${URL}/${REV}/docs/cli.md|${URL}/$(cat "${T}/zero")/docs/cli.md|"
expect "a link pinned to another commit" 1 "README.md:N3" --template "${T}"
fresh; edit README.md "s|${REV}/docs/views.md|${REV}/docs/no-such.md|"
expect "a link to a file not at ENGINE_REV" 1 "README.md:N4" --template "${T}"
fresh; printf '[x](%s/%s/crates/pack/src/main.rs)\n' "${URL}" "${REV}" >>"${T}/README.md"
expect "a link to engine source" 1 "README.md:N5" --template "${T}"
fresh; printf '[x](./docs/none.md#a)\n' >>"${T}/README.md"
expect "a broken relative link" 1 "README.md:N6" --template "${T}"
N7="README.md:N7 the author docs table differs"
fresh; edit README.md "s|${REV}/docs/known-gaps.md|${REV}/docs/views.md|"
expect "a required doc is not linked" 1 "${N7}" --template "${T}"
fresh; printf '| [x](%s/%s/docs/cli.md) | a |\n' "${URL}" "${REV}" >"${T}/row"
awk -v r="$(cat "${T}/row")" '{ print } /docs\/examples\/README.md/ { print r }' "${T}/README.md" >"${T}/README.md.new"
mv "${T}/README.md.new" "${T}/README.md"
expect "a row not in EXPECTED_ROWS" 1 "${N7}" --template "${T}"
# 既知の不足の行を、描画ではリンクにならない形（コード表記・HTML コメント・フェンス・字下げのコード・画像）か
# 表の外の本文に書き替える。前の N7 は表の中の画像（![x](...)）と字下げのコードを合格にしていた
KG="${URL}/${REV}/docs/known-gaps.md"
ROW="$(grep -F "${KG}" "${SRC}/README.md")"
for c in "| \`[x](${KG})\` | a |" "| <!-- [x](${KG}) --> | a |" "<!--\n${ROW}\n-->" \
  "\`\`\`text\n${ROW}\n\`\`\`" "\n    ${ROW}\n" "\n[x](${KG})\n" "| ![x](${KG}) | a |"; do
  fresh
  awk -v k="${KG}" -v l="${c}" 'index($0, k) { print l; next } { print }' "${T}/README.md" >"${T}/README.md.new"
  mv "${T}/README.md.new" "${T}/README.md"
  expect "the known-gaps row rewritten: ${c}" 1 "${N7}" --template "${T}"
done

if [ "${FAILS}" -ne 0 ]; then
  echo "error: ${FAILS} case(s) failed" >&2
  exit 1
fi
echo "ok: all cases passed" >&2
