#!/usr/bin/env bash
# 雛形の template-workshop/.github/scripts/build-test.sh（教材 repo の CI の本体）の回帰テスト
# （`make test-template-build-test`。#1197）。
#
# 確かめること: 置き場所から repo の直下を求めるので、repo の直下から呼んでも別のディレクトリから呼んでも、同じ
# パックを同じ順で流し同じ出力・終了コード 0 になること。入口の検証（同じディレクトリの lib.sh）で、引数があれば
# usage で 2、cargo が無ければ 2 になること。教材パックが 0 個なら 1 になること。
# 判定の範囲・限界: エンジンのビルドと fandhe-pack の中身は見ない（偽の cargo が偽の fandhe-pack を置く）。
# 本物のエンジンで流す経路は make test-template-add-pack と教材 repo の CI が見る。
# 終了コード: 0 = 全件期待どおり / 1 = 期待と違う件がある
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"
reject_args "$(basename "$0")" "$@"
for c in cp mkdir mv ln grep env; do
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

# 教材 repo の写し: 雛形に、ENGINE_DIR の既定（fandhe）の位置へ空のエンジンを置いたもの
T="${WORK}/repo"
cp -R "${ROOT_DIR}/template-workshop" "${T}"
mkdir -p "${T}/fandhe" "${WORK}/elsewhere" "${WORK}/bin" "${WORK}/nocargo"
: >"${T}/fandhe/Cargo.toml"
# 偽の cargo: --manifest-path の隣の target/debug に、パスを記録して 0 で終わる偽の fandhe-pack を置く
cat >"${WORK}/bin/cargo" <<'FAKE'
#!/usr/bin/env bash
set -euo pipefail
while [ "$#" -gt 0 ] && [ "$1" != "--manifest-path" ]; do shift; done
out="$(dirname "$2")/target/debug"
mkdir -p "${out}"
printf '#!/usr/bin/env bash\necho "fake $1 $2"\n' >"${out}/fandhe-pack"
chmod +x "${out}/fandhe-pack"
FAKE
chmod +x "${WORK}/bin/cargo"
# cargo の無い PATH（bash と基本のコマンドだけ）
for c in bash dirname basename; do
  ln -s "$(command -v "${c}")" "${WORK}/nocargo/${c}"
done

SCRIPT="${T}/.github/scripts/build-test.sh"
# run <cwd> <PATH> [引数...]: 出力を OUT、終了コードを RC に入れる
run() {
  local cwd="$1" path="$2"
  shift 2
  RC=0
  OUT="$(cd "${cwd}" && env -u ENGINE_DIR -u CARGO_TARGET_DIR PATH="${path}" "${SCRIPT}" "$@" 2>&1)" || RC=$?
}
FAKE_PATH="${WORK}/bin:${PATH}"

run "${T}" "${FAKE_PATH}"
FROM_ROOT="${OUT}"
if [ "${RC}" -eq 0 ] && printf '%s\n' "${OUT}" | grep -q '^PASS test packs/'; then
  ok "from the repository root"
else
  ng "from the repository root (exit ${RC}): ${OUT}"
fi

run "${WORK}/elsewhere" "${FAKE_PATH}"
if [ "${RC}" -eq 0 ] && [ "${OUT}" = "${FROM_ROOT}" ]; then
  ok "from another directory gives the same result"
else
  ng "from another directory (exit ${RC}): ${OUT}"
fi

run "${T}" "${FAKE_PATH}" extra
if [ "${RC}" -eq 2 ] && printf '%s\n' "${OUT}" | grep -q '^usage: '; then
  ok "rejects arguments"
else
  ng "rejects arguments (exit ${RC}): ${OUT}"
fi

run "${T}" "${WORK}/nocargo"
if [ "${RC}" -eq 2 ] && printf '%s\n' "${OUT}" | grep -q 'required command not found on PATH: cargo'; then
  ok "requires cargo"
else
  ng "requires cargo (exit ${RC}): ${OUT}"
fi

mv "${T}/packs" "${WORK}/packs.bak"
mkdir "${T}/packs"
run "${WORK}/elsewhere" "${FAKE_PATH}"
if [ "${RC}" -eq 1 ] && printf '%s\n' "${OUT}" | grep -q 'no pack'; then
  ok "no pack fails"
else
  ng "no pack (exit ${RC}): ${OUT}"
fi

if [ "${FAILS}" -ne 0 ]; then
  echo "error: ${FAILS} case(s) failed" >&2
  exit 1
fi
echo "ok: all cases passed" >&2
