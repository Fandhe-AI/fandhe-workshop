#!/usr/bin/env bash
# 雛形の更新手順（docs/template-update-procedure.md の 4 節）の回帰テスト（`make test-template-update`。CI の check ジョブ）。
#
# 手順の本体は文書の印（template-update:begin・end）の間のコードをそのまま取り出して流す（文書と試験を食い違わせない）。
# 見本のエンジン repo（今の雛形の写しを旧い版、それを変えたものを新しい版）と、旧い版から作った教材 repo を作り、
#   A: 作者の変更と重ならない雛形の変更が取り込まれ、ENGINE_REV が新しい版になり、packs・examples・ENGINE_REV の
#      差分は取り込まれず、作者の変更が残り、結果が雛形の構成の検査に通る
#   B: 作者と雛形が同じ行を変えると失敗し、ENGINE_REV が書き替わらない
#   C: ENGINE_REV の commit がエンジン repo に無いと失敗し、何も変わらない
#   D: 取り込む差分が 0 件（エンジンだけの更新）でも通り、ENGINE_REV が新しい版になる
#   E: 2 回目の更新で、作者が変えたファイルの同じ行を雛形が変えると、衝突の印が残る（1 回目の取り込みで書かれた
#      雛形の blob を持たない clone でも 3 方向で当たる）
# 限界: fandhe-pack のビルドを伴う教材テスト（文書の 6 節）は流さない（make check-template-engine に任せる）。
# 終了コード: 0 = 全件期待どおり / 1 = 期待と違う件がある
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"
reject_args "$(basename "$0")" "$@"

DOC="${ROOT_DIR}/docs/template-update-procedure.md"
SRC="${ROOT_DIR}/template-workshop"
for c in git tar awk grep cat mkdir rm mv; do
  require_cmd "${c}" || exit 1
done

WORK="$(mktemp -d)"
trap 'rm -rf "${WORK}"' EXIT

# 利用者の git の設定（署名・フック・既定のブランチ名）に左右されないようにする
export GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null
export GIT_AUTHOR_NAME=test GIT_AUTHOR_EMAIL=test@example.invalid
export GIT_COMMITTER_NAME=test GIT_COMMITTER_EMAIL=test@example.invalid

FAILS=0
ok() { echo "ok: $1"; }
ng() {
  echo "not ok: $1" >&2
  FAILS=$((FAILS + 1))
}

STEPS="$(awk '/<!-- template-update:end -->/{f=0} f && !/^```/{print} /<!-- template-update:begin -->/{f=1}' "${DOC}")"
if ! printf '%s\n' "${STEPS}" | grep -qF "git apply --3way"; then
  echo "error: no procedure between the template-update markers in ${DOC}" >&2
  exit 1
fi

# 見本のエンジン repo。旧い版は今の雛形の写しに、消される文書と examples の見本を足したもの
E="${WORK}/engine"
mkdir -p "${E}/template-workshop" "${E}/crates"
(cd "${SRC}" && tar cf - --exclude ./examples .) | (cd "${E}/template-workshop" && tar xf -)
mkdir "${E}/template-workshop/examples"
echo "old example" >"${E}/template-workshop/examples/sample.md"
echo "obsolete" >"${E}/template-workshop/docs/obsolete.md"
echo "engine" >"${E}/crates/lib.rs"
git -C "${E}" init -q
git -C "${E}" add -A
git -C "${E}" commit -qm old
OLD="$(git -C "${E}" rev-parse HEAD)"

# 新しい版: 取り込む変更（README の先頭・CI・文書の追加と削除）と、取り込まない変更（ENGINE_REV・packs・examples）
TW="${E}/template-workshop"
{ echo "<!-- template v2 -->"; cat "${TW}/README.md"; } >"${TW}/README.md.new"
mv "${TW}/README.md.new" "${TW}/README.md"
echo "# template v2" >>"${TW}/.github/workflows/ci.yml"
echo "new guide" >"${TW}/docs/new-guide.md"
rm "${TW}/docs/obsolete.md"
printf '%040d\n' 1 >"${TW}/ENGINE_REV"
echo "# template v2" >>"${TW}/packs/minimal-pack/workshop.yaml"
echo "new example" >"${TW}/examples/sample.md"
echo "engine v2" >"${E}/crates/lib.rs"
git -C "${E}" add -A
git -C "${E}" commit -qm new
NEW="$(git -C "${E}" rev-parse HEAD)"

# エンジンだけの更新（取り込まない場所だけが変わる）と、その後の README の末尾の変更
echo "engine v3" >"${E}/crates/lib.rs"
echo "# template v3" >>"${TW}/packs/minimal-pack/workshop.yaml"
git -C "${E}" commit -qam engine-only
ENGINE_ONLY="$(git -C "${E}" rev-parse HEAD)"
echo "template tail" >>"${TW}/README.md"
git -C "${E}" commit -qam tail
TAIL="$(git -C "${E}" rev-parse HEAD)"

# fresh <名前>: 旧い版から複製した教材 repo を作り、作者の変更（README の末尾・教材パックの名前替え）をコミットする
M=""
fresh() {
  M="${WORK}/$1"
  mkdir "${M}"
  git -C "${E}" archive --format=tar "${OLD}" template-workshop |
    tar -xf - -C "${M}" --strip-components=1 --exclude template-workshop/examples
  printf '%s\n' "${OLD}" >"${M}/ENGINE_REV"
  git -C "${M}" init -q
  git -C "${M}" add -A
  git -C "${M}" commit -qm "copy the template"
  echo "author note" >>"${M}/README.md"
  git -C "${M}" mv packs/minimal-pack packs/my-pack
  git -C "${M}" commit -qam "author changes"
}

# run_steps [取り込む先]: 文書の手順を教材 repo の直下で流す（既定の取り込む先は NEW）。終了コードを返す
run_steps() {
  local rc=0 to="${1:-${NEW}}"
  (cd "${M}" && ENGINE_DIR="${E}" NEW="${to}" bash -euo pipefail -c "${STEPS}") >"${WORK}/out" 2>&1 || rc=$?
  return "${rc}"
}

# check <名前> <条件のコマンド...>
check() {
  local name="$1"
  shift
  if "$@"; then ok "${name}"; else ng "${name}"; fi
}
has_line() { grep -qxF -- "$2" "$1"; }
lacks() { [ ! -e "$1" ]; }
rev_is() { [ "$(cat "${M}/ENGINE_REV")" = "$1" ]; }
staged_rev() { ! git -C "${M}" diff --cached --quiet -- ENGINE_REV; }
clean_tree() { [ -z "$(git -C "${M}" status --porcelain)" ]; }

# A: 重ならない変更は取り込まれる
fresh a
if run_steps; then ok "A: the procedure succeeds"; else ng "A: the procedure succeeds ($(cat "${WORK}/out"))"; fi
check "A: ENGINE_REV is the new commit" rev_is "${NEW}"
check "A: ENGINE_REV is staged" staged_rev
check "A: the template's README change is taken" has_line "${M}/README.md" "<!-- template v2 -->"
check "A: the author's README change stays" has_line "${M}/README.md" "author note"
check "A: the template's CI change is taken" has_line "${M}/.github/workflows/ci.yml" "# template v2"
check "A: a file added to the template is added" has_line "${M}/docs/new-guide.md" "new guide"
check "A: a file removed from the template is removed" lacks "${M}/docs/obsolete.md"
check "A: packs/ of the template is not taken" lacks "${M}/packs/minimal-pack"
check "A: the author's pack is untouched" git -C "${M}" diff --quiet HEAD -- packs
check "A: examples/ of the template is not taken" lacks "${M}/examples"
# 構成の検査は .git を認めないため、取り込んだ結果（index）を別のディレクトリに出して見る
git -C "${M}" checkout-index -a --prefix="${WORK}/a-tree/"
if "${DIR}/check-template-layout.sh" --template "${WORK}/a-tree" >"${WORK}/layout" 2>&1; then
  ok "A: the updated repo passes the template layout check"
else
  ng "A: the updated repo passes the template layout check ($(cat "${WORK}/layout"))"
fi

# B: 同じ行を変えると衝突で止まり、ENGINE_REV は旧い版のまま
fresh b
{ echo "<!-- author header -->"; cat "${M}/README.md"; } >"${M}/README.md.new"
mv "${M}/README.md.new" "${M}/README.md"
git -C "${M}" commit -qam "author header"
if run_steps; then ng "B: a conflict fails the procedure"; else ok "B: a conflict fails the procedure"; fi
check "B: ENGINE_REV stays the old commit" rev_is "${OLD}"
check "B: the conflict is left for the author" grep -qF "<<<<<<<" "${M}/README.md"

# C: ENGINE_REV の commit がエンジン repo に無ければ、何も変えずに止まる
fresh c
printf '%040d\n' 2 >"${M}/ENGINE_REV"
git -C "${M}" commit -qam "unknown engine commit"
if run_steps; then ng "C: an unknown ENGINE_REV fails the procedure"; else ok "C: an unknown ENGINE_REV fails the procedure"; fi
check "C: the work tree is unchanged" clean_tree

# update_to <取り込む先>: 手順を流して 1 つのコミットにする（2 回目の更新の前置き）
update_to() {
  run_steps "$1" && git -C "${M}" commit -qm "update the template"
}

# D: 取り込む差分が 0 件でも止まらず、ENGINE_REV だけが変わる
fresh d
update_to "${NEW}" || ng "D: the first update ($(cat "${WORK}/out"))"
if run_steps "${ENGINE_ONLY}"; then ok "D: an empty diff succeeds"; else ng "D: an empty diff succeeds ($(cat "${WORK}/out"))"; fi
check "D: ENGINE_REV is the new commit" rev_is "${ENGINE_ONLY}"
check "D: only ENGINE_REV is staged" [ "$(git -C "${M}" diff --cached --name-only)" = "ENGINE_REV" ]

# E: 1 回目の更新で作者の README は雛形の版のどれとも違う。2 回目に雛形が同じ末尾を変えると衝突の印が残る。
# 1 回目の git apply が書いた雛形の blob はどのコミットからも辿れないため、別の clone（CI・共同の作者）には無い
fresh e0
update_to "${NEW}" || ng "E: the first update ($(cat "${WORK}/out"))"
git clone -q "file://${M}" "${WORK}/e"
M="${WORK}/e"
if run_steps "${TAIL}"; then ng "E: a conflict fails the procedure"; else ok "E: a conflict fails the procedure"; fi
check "E: ENGINE_REV stays the first update" rev_is "${NEW}"
check "E: the conflict is left for the author" grep -qF "<<<<<<<" "${M}/README.md"
check "E: the template's line is in the conflict" has_line "${M}/README.md" "template tail"

if [ "${FAILS}" -ne 0 ]; then
  echo "error: ${FAILS} case(s) failed" >&2
  exit 1
fi
echo "ok: all cases passed" >&2
