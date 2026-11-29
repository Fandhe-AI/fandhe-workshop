#!/usr/bin/env bash
# CI に wasm-bindgen CLI の版固定・SHA256 照合済みのプリビルトバイナリを導入する
# （.github/workflows/ci.yml の browser-test-shard・browser-test から呼ばれる。CI 専用で、手元では使わない）。
#
# 入力（環境変数）: WASM_BINDGEN_VERSION・WASM_BINDGEN_SHA256（ci.yml の env が単一の宣言点）・RUNNER_TEMP・GITHUB_PATH。
# x86_64-unknown-linux-musl の資産を GitHub のリリースから取得し、SHA256 が一致したときだけ
# ${RUNNER_TEMP}/wasm-bindgen/bin に置いて GITHUB_PATH へ足す（一致しなければ置かずに失敗する）。
# 取得は一時的な通信の失敗で CI が赤くならないよう、curl の再試行（3 回・全種の失敗・接続 20 秒の上限）を付ける。
# 再試行は取得の失敗だけに効き、照合を弱めない。
#
# 終了コード: 0 = 導入した / 1 = 取得の失敗・SHA256 の不一致・前提の不足 / 2 = 誤用（引数あり）。
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"

reject_args "$(basename "$0")" "$@"
for cmd in curl sha256sum tar install mkdir; do
  require_cmd "${cmd}"
done
for v in WASM_BINDGEN_VERSION WASM_BINDGEN_SHA256 RUNNER_TEMP GITHUB_PATH; do
  if [ -z "${!v:-}" ]; then
    echo "error: ${v} must be set" >&2
    exit 1
  fi
done

bin_dir="${RUNNER_TEMP}/wasm-bindgen/bin"
work_dir="${RUNNER_TEMP}/wasm-bindgen/work"
mkdir -p "${bin_dir}" "${work_dir}"
cd "${work_dir}"

wb_dir="wasm-bindgen-${WASM_BINDGEN_VERSION}-x86_64-unknown-linux-musl"
wb_archive="${wb_dir}.tar.gz"
log "fetching ${wb_archive}"
curl -fsSL --retry 3 --retry-all-errors --connect-timeout 20 -o "${wb_archive}" \
  "https://github.com/wasm-bindgen/wasm-bindgen/releases/download/${WASM_BINDGEN_VERSION}/${wb_archive}"
echo "${WASM_BINDGEN_SHA256}  ${wb_archive}" | sha256sum -c -
tar -xzf "${wb_archive}" "${wb_dir}/wasm-bindgen"
install -m 0755 "${wb_dir}/wasm-bindgen" "${bin_dir}/wasm-bindgen"

echo "${bin_dir}" >>"${GITHUB_PATH}"
