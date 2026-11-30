#!/usr/bin/env bash
# CI で有効な Rust toolchain が docs/toolchain.md の channel（stable）であることを確かめる
# （.github/workflows/ci.yml の check・rust-lint・rust-test-part・rust-pack-checks・browser-test、release.yml、mutations.yml、
# tools/clean-room.sh のコンテナの中から呼ばれる）。
#
# 理由: runner の rustup の版によっては rust-toolchain.toml を読まない、または自動導入しない場合がある。
# `make check-toolchain` はファイルどうしの照合だけで、実際に有効な toolchain は見ないため、ここで補う。
# Rust の版は固定せず stable に追従する（2026-11-28・オーナー判断。Fandhe-AI/actions の docs/runner-policy.md
# 「6. Rust の版」）ため、具体的な版ではなく次の 2 点を照合する。
#   - rustup が選ぶ toolchain の名前が `<channel>-` で始まる（rust-toolchain.toml が効いている）
#   - PATH 上の rustc が、rustup の `<channel>` の rustc と同じ版（rustup 以外の rustc が先に見えていない）
# 最新の stable への更新は呼び出し元が名前を指定した `rustup toolchain install stable` で行う。ここは導入も通信もしない。
#
# 終了コード: 0 = 一致 / 1 = 不一致 / 2 = 誤用、または検査を完了できない（rustup・rustc が無い・表が読めない）。
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"

reject_args "$(basename "$0")" "$@"
require_cmd rustup || exit 2
require_cmd rustc || exit 2
require_cmd cargo || exit 2

if ! channel="$(toolchain_value "${ROOT_DIR}/docs/toolchain.md" rust)"; then
  echo "error: docs/toolchain.md must have exactly one non-empty row for key: rust" >&2
  exit 2
fi

# リポジトリルートで実行し、rust-toolchain.toml が選ぶ toolchain を見る。
cd "${ROOT_DIR}"
rustc --version
cargo --version
rustup show active-toolchain || true
rustup target list --installed || true

# 出力の書式は rustup の版で違うため、1 行目の最初の語（toolchain の名前）だけを使う。
active="$(rustup show active-toolchain 2>/dev/null | awk 'NR == 1 { print $1 }' || true)"
case "${active}" in
  "${channel}"-*) ;;
  *)
    echo "::error::active toolchain '${active:-none}' is not the ${channel} channel (docs/toolchain.md)"
    exit 1
    ;;
esac

actual="$(rustc --version)"
if ! want="$(rustup run "${channel}" rustc --version)"; then
  echo "error: cannot run rustc of the ${channel} toolchain via rustup" >&2
  exit 2
fi
if [ "${actual}" != "${want}" ]; then
  echo "::error::rustc on PATH (${actual}) != rustup ${channel} (${want})"
  exit 1
fi
echo "rust toolchain ok (${active}: ${actual})"
