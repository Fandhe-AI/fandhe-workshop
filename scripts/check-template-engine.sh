#!/usr/bin/env bash
# 雛形の ENGINE_REV の commit のエンジンで、雛形の教材パックのビルドと教材テストが通ることの検査
# （`make check-template-engine`。#1196。差し替えの手順は docs/template-layout.md の 3 節）。
#
# 流れ: 構成の検査（check-template-layout.sh。ENGINE_REV の形・エンジンのソースが無いこと）→ commit が手元の git に
#   あること（R1）→ 教材パックが 1 つ以上あること（R2）→ その commit を git archive で取り出して fandhe-pack をビルド
#   → 各パックに validate と test（R3。診断の行を見せる）→ pack.vocab の宣言があること（R4。無いと validate の
#   語彙の版の一致の検査が働かない。TMPL-16）。教材パックは packs/*/ と examples/*/ の workshop.yaml を持つディレクトリ
# 複製の再現: packs/ は、examples/ を除いた雛形の写し（複製する範囲。docs/template-layout.md の 2 節）を兄弟の無い
#   一時ディレクトリに置いて流す。雛形の外のファイル（兄弟のディレクトリ・エンジン repo の testdata/ など）に頼る
#   パックはここで落ちる（#1193）。examples/ はエンジン repo の中だけの例のため、その場で流す
# 遅い（エンジンのビルド）ため CI・フックには入れない。R1・R2 までの拒否は回帰テストが確かめる。
#
# 使い方: scripts/check-template-engine.sh [--template <dir>]（既定は template-workshop）
# 終了コード: 0 = 合格 / 1 = 違反あり / 2 = 誤用、または検査を完了できない（fail-closed）。
# 回帰テスト: scripts/test-check-template-engine.sh
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"
# shellcheck source=./lib-template-engine.sh
source "${DIR}/lib-template-engine.sh"
for c in git tar cargo jq find; do
  require_cmd "${c}" || exit 2
done

TEMPLATE="${ROOT_DIR}/template-workshop"
case "$#:${1:-}" in
  0:) ;;
  2:--template) TEMPLATE="$2" ;;
  *)
    echo "usage: $(basename "$0") [--template <dir>]" >&2
    exit 2
    ;;
esac

rc=0
"${DIR}/check-template-layout.sh" --template "${TEMPLATE}" || rc=$?
[ "${rc}" -eq 0 ] || exit "${rc}"
template_engine_require_rev "${TEMPLATE}"

WORK=""
CLONE_PARENT=""
cleanup() {
  local d
  for d in "${WORK}" "${CLONE_PARENT}"; do
    if [ -n "${d}" ] && [ -d "${d}" ]; then
      rm -rf "${d}"
    fi
  done
}
trap cleanup EXIT
WORK="$(mktemp -d)"
# 写しの親は写しだけを持つ（兄弟が無い）。エンジンの取り出し先（WORK）とも分ける
CLONE_PARENT="$(mktemp -d)"
CLONE="${CLONE_PARENT}/template"
mkdir "${CLONE}"
(cd "${TEMPLATE}" && tar cf - --exclude ./examples .) | (cd "${CLONE}" && tar xf -) || {
  echo "error: cannot copy ${TEMPLATE} to an isolated directory (check incomplete)" >&2
  exit 2
}

# packs は L1 で在ることを確かめ済み。examples は任意の項目
ROOTS=("${CLONE}/packs")
[ ! -d "${TEMPLATE}/examples" ] || ROOTS+=("${TEMPLATE}/examples")
PACKS="$(find "${ROOTS[@]}" -mindepth 2 -maxdepth 2 -type f -name workshop.yaml)" || {
  echo "error: cannot list packs under ${TEMPLATE} (check incomplete)" >&2
  exit 2
}
if [ -z "${PACKS}" ]; then
  echo "error: ${TEMPLATE}:R2 no pack (packs/*/workshop.yaml or examples/*/workshop.yaml) to test" >&2
  exit 1
fi
template_engine_build "${TEMPLATE}" "${WORK}"
BIN="${PACK_BIN}"

FAILS=0
while IFS= read -r f; do
  p="$(dirname "${f}")"
  # 報告は雛形の中の相対パスで出す（写しの一時パスを出さない）
  case "${p}" in
    "${CLONE}"/*) name="${p#"${CLONE}"/}" ;;
    *) name="${p#"${TEMPLATE}"/}" ;;
  esac
  for cmd in validate test; do
    rc=0
    "${BIN}" "${cmd}" "${p}" >"${WORK}/out" || rc=$?
    case "${rc}" in
      0) echo "PASS ${cmd} ${name}" ;;
      1)
        # 診断の行（E-VOCAB-MISMATCH など）をそのまま見せる。fandhe-pack は値を診断に写さない
        cat "${WORK}/out" >&2
        echo "error: ${TEMPLATE}/${name}:R3 fandhe-pack ${cmd} reported diagnostics or failures" >&2
        FAILS=$((FAILS + 1))
        ;;
      *)
        echo "error: fandhe-pack ${cmd} ${p} could not complete (exit ${rc})" >&2
        exit 2
        ;;
    esac
  done
  # R4: pack.vocab を省いた教材は validate の語彙の版の一致（E-VOCAB-MISMATCH）が働かない。IR に欄があるかで見る
  # compile の 1（診断あり）は validate も 1 になる（compile の関門は validate の部分集合）ため R3 で数え済み
  rc=0
  "${BIN}" compile "${p}" >"${WORK}/ir" 2>/dev/null || rc=$?
  case "${rc}" in
    0)
      has="$(jq -r '.pack | has("vocab")' "${WORK}/ir")" || {
        echo "error: cannot read the IR of ${p} (check incomplete)" >&2
        exit 2
      }
      if [ "${has}" != "true" ]; then
        echo "error: ${TEMPLATE}/${name}/workshop.yaml:R4 pack.vocab is not declared (validate skips the vocabulary version check)" >&2
        FAILS=$((FAILS + 1))
      fi
      ;;
    1) ;;
    *)
      echo "error: fandhe-pack compile ${p} could not complete (exit ${rc})" >&2
      exit 2
      ;;
  esac
done <<<"${PACKS}"

if [ "${FAILS}" -ne 0 ]; then
  echo "error: ${FAILS} failure(s) with the engine at ENGINE_REV" >&2
  exit 1
fi
echo "ok: the template builds and tests with the engine at ENGINE_REV" >&2
