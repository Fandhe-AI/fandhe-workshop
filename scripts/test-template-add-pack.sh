#!/usr/bin/env bash
# 雛形に教材を足してもエンジンの差分が 0 であることの試験（`make test-template-add-pack`。TMPL-4・TASK-771）。
#
# 1. 雛形の写し（examples/ を除く）を兄弟の無い一時ディレクトリに置き、教材 meeting-notes を写しの packs/ に足す
# 2. 写しに check-template-engine.sh を流す（ENGINE_REV のエンジンで validate の診断 0 件・test の全件合格）
# 3. 教材を最初に足した commit の親を base、教材に最後に触れた commit を head とし、check-engine-zero-diff.sh
#    （TASK-752 の道具）で crates/・Cargo.toml・Cargo.lock の差分 0 行を確かめる。窓は教材の追加だけで決まる
# 限界: 1 つの教材で 0 でもすべての教材で 0 とは言えない（SECOND-20）。未コミット・shallow clone では 2 で止まる。
#   遅い（エンジンのビルド）ため CI・フックには入れない。記録は template-workshop/examples/meeting-notes/docs/record.md
# 終了コード: 0 = 合格 / 1 = 不合格 / 2 = 誤用、または検査を完了できない（fail-closed）
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"
reject_args "$(basename "$0")" "$@"
for c in git tar mktemp cp; do
  require_cmd "${c}" || exit 2
done

readonly PACK_REL="template-workshop/examples/meeting-notes"
TEMPLATE="${ROOT_DIR}/template-workshop"
NAME="$(basename "${PACK_REL}")"

WORK="$(mktemp -d)"
trap 'rm -rf "${WORK}"' EXIT
CLONE="${WORK}/template"
mkdir "${CLONE}"
(cd "${TEMPLATE}" && tar cf - --exclude ./examples .) | (cd "${CLONE}" && tar xf -) || {
  echo "error: cannot copy ${TEMPLATE} to an isolated directory (check incomplete)" >&2
  exit 2
}
cp -R "${ROOT_DIR}/${PACK_REL}" "${CLONE}/packs/${NAME}"

"${DIR}/check-template-engine.sh" --template "${CLONE}"

added="$(git -C "${ROOT_DIR}" log --diff-filter=A --reverse --format='%P' -- "${PACK_REL}")"
base="${added%%$'\n'*}"
head_rev="$(git -C "${ROOT_DIR}" log -1 --format='%H' -- "${PACK_REL}")"
case "${base}" in
  "" | *" "*)
    echo "error: ${PACK_REL} has no single-parent commit that adds it (commit it, or fetch more history)" >&2
    exit 2
    ;;
esac
"${DIR}/check-engine-zero-diff.sh" --base "${base}" --manifest "${WORK}/engine-manifest.sha256" --write-manifest
"${DIR}/check-engine-zero-diff.sh" --base "${base}" --head "${head_rev}" \
  --manifest "${WORK}/engine-manifest.sha256" --pack "${PACK_REL}"
