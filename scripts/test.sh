#!/usr/bin/env bash
# Rust の native 試験を流す（`make test` から呼ばれる）。
#
# `--workspace` を付けて、既定では除外している web の native 試験も含める（default-members は web を含まない）。
# wasm32 でのブラウザ試験はここに含まない（TASK-28）。
#
# CI の分割（ci.yml の rust-test-part。PR の待ち時間を縮めるため、1 本の runner から 2 本へ分ける。2026-11-30）:
#   FANDHE_TEST_PART=<part> を渡すと、workspace の crate を分けた 1 組だけを流す。組は RUST_TEST_PARTS の 2 つ:
#     core   = fandhe-workshop-core（性質テストが重く、試験の実行時間の約 7 割を占める。2026-11-30 の run 8 本）
#     others = workspace の crate のうち core 以外のすべて（cargo metadata の workspace_members から引く。crate を足しても
#              こちらに入るため、どの組にも入らない crate は構成上できない）
#   組ごとに cargo test --locked -p <crate>... を 1 回流す。流す前に、標準出力へ「# rust test part:」「# rust test members:」
#   「# rust test packages:」の 3 行を書く。ci.yml の rust-test が scripts/merge-rust-test-parts.sh で、全組がそろい、
#   組の crate が重ならず、和が workspace の crate と一致することを確かめる。
#   限界: -p で選んだ crate だけで依存の feature を解決するため、core の組は workspace 全体と依存の feature が少し違う
#   （2026-11-30 の cargo tree で、serde の alloc と memchr の default が無い。どちらも std を有効にしたときに含まれる機能で、
#   試験の対象のコードは変わらない）。cargo の workspace 単位の feature の統一は unstable（-Z feature-unification）で使えない。
#   FANDHE_TEST_LIST_PARTS=1 を渡すと、組の名前を 1 行に 1 つ書いて終わる（cargo を呼ばない。merge-rust-test-parts.sh が使う）。
# CI では ci.yml の rust-test-part ジョブが組ごとに呼ぶ。分けずに流すとき（FANDHE_TEST_PART が空）は従来どおり
# cargo test --locked --workspace を 1 回流す。回帰テストは scripts/test-rust-test-parts.sh（cargo の代わりの見本で確かめる）。
#
# 終了コード: 0 = 全試験が通過 / 1 = 失敗 / 2 = 誤用（引数あり・不明な組・不正な FANDHE_TEST_LIST_PARTS・workspace を読めない）。
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"

reject_args "$(basename "$0")" "$@"

RUST_TEST_PARTS="core others"
CORE_PACKAGE="fandhe-workshop-core"
PART="${FANDHE_TEST_PART:-}"
LIST_PARTS="${FANDHE_TEST_LIST_PARTS:-}"

case "${LIST_PARTS}" in
  "") ;;
  1)
    for p in ${RUST_TEST_PARTS}; do
      printf '%s\n' "${p}"
    done
    exit 0
    ;;
  *)
    echo "error: FANDHE_TEST_LIST_PARTS must be empty or 1" >&2
    exit 2
    ;;
esac

require_cmd cargo || exit 2
cd "${ROOT_DIR}"

if [ -z "${PART}" ]; then
  cargo test --locked --workspace
  exit 0
fi

# 組の名前は一覧の要素と完全一致で比べる（空白を含む値・部分一致を受け付けない）。
known=""
for p in ${RUST_TEST_PARTS}; do
  if [ "${PART}" = "${p}" ]; then
    known="yes"
  fi
done
if [ -z "${known}" ]; then
  echo "error: FANDHE_TEST_PART must be one of: ${RUST_TEST_PARTS}" >&2
  exit 2
fi
for cmd in grep jq mktemp rm sort tr; do
  require_cmd "${cmd}" || exit 2
done

TMP="$(mktemp -d "${TMPDIR:-/tmp}/fandhe-test-part.XXXXXX")"
trap 'rm -rf "${TMP}"' EXIT

# workspace の crate の名前（名前の順）。読めなければ流さずに止める（組の中身を決められないため）。
if ! cargo metadata --locked --no-deps --format-version 1 >"${TMP}/metadata.json"; then
  echo "error: cargo metadata failed; cannot list the workspace members" >&2
  exit 2
fi
if ! jq -r '.workspace_members as $m | .packages[] | select(.id as $i | $m | index($i)) | .name' \
  "${TMP}/metadata.json" >"${TMP}/members.raw"; then
  echo "error: cannot parse cargo metadata" >&2
  exit 2
fi
LC_ALL=C sort -u "${TMP}/members.raw" >"${TMP}/members.txt"
if ! grep -qxF -- "${CORE_PACKAGE}" "${TMP}/members.txt"; then
  echo "error: ${CORE_PACKAGE} is not a workspace member" >&2
  exit 2
fi

if [ "${PART}" = "core" ]; then
  printf '%s\n' "${CORE_PACKAGE}" >"${TMP}/packages.txt"
else
  grep -vxF -- "${CORE_PACKAGE}" "${TMP}/members.txt" >"${TMP}/packages.txt" || {
    echo "error: no workspace members other than ${CORE_PACKAGE}" >&2
    exit 2
  }
fi

members="$(tr '\n' ' ' <"${TMP}/members.txt")"
packages="$(tr '\n' ' ' <"${TMP}/packages.txt")"
echo "# rust test part: ${PART}"
echo "# rust test members: ${members% }"
echo "# rust test packages: ${packages% }"

set -- test --locked
while IFS= read -r pkg; do
  set -- "$@" -p "${pkg}"
done <"${TMP}/packages.txt"
log "cargo $*"
cargo "$@"
