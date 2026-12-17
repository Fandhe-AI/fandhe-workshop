#!/usr/bin/env bash
# 教材 repo の CI（.github/workflows/ci.yml の build-test）の本体。手元でも repo の直下にエンジンを置けば流せる。
# - 前提: ci.yml の正準の 3 step が、ENGINE_REV の commit のエンジンを ENGINE_DIR（repo の直下からの相対。既定 fandhe）に取得済み
# - 処理: そのエンジンで fandhe-pack をビルドし、packs/*/ の教材パックごとに validate と test を流す。
#   パスはすべて本スクリプトの置き場所から求めた repo の直下を基準にする（呼び出し元の cwd に依らない）
# - 終了コード: 0 = 全パック合格 / 1 = 診断・不合格がある、または教材パックが無い / 2 = 誤用・cargo が無い・ビルドできない
# ci.yml の 4 番目以降の step はエンジンの path に触れられない（エンジン repo の scripts/check-fork-ci.sh の D4）ため、
# エンジンを使う処理はここに置く。複製した repo で単独で動くよう、雛形の外の共通ヘルパーには依らない。
# 回帰テスト: エンジン repo の scripts/test-template-build-test.sh
set -euo pipefail
if [ "$#" -ne 0 ]; then
  echo "usage: $(basename "$0")" >&2
  exit 2
fi
if ! command -v cargo >/dev/null 2>&1; then
  echo "error: cargo not found (install Rust with rustup)" >&2
  exit 2
fi
# 置き場所（<repo>/.github/scripts）から repo の直下を求める。雛形の外を指す相対参照（..）は書かない
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="${SCRIPT_DIR%/.github/scripts}"
if [ "${ROOT_DIR}" = "${SCRIPT_DIR}" ] || [ ! -f "${ROOT_DIR}/ENGINE_REV" ]; then
  echo "error: cannot find the repository root (expected <root>/.github/scripts and <root>/ENGINE_REV)" >&2
  exit 2
fi
cd "${ROOT_DIR}"
ENGINE_DIR="${ENGINE_DIR:-fandhe}"

cargo build --locked --manifest-path "${ENGINE_DIR}/Cargo.toml" -p fandhe-workshop-pack --bin fandhe-pack || {
  echo "error: could not build fandhe-pack from ${ENGINE_DIR}" >&2
  exit 2
}
BIN="${CARGO_TARGET_DIR:-${ENGINE_DIR}/target}/debug/fandhe-pack"

packs=0
fails=0
for p in packs/*/; do
  [ -f "${p}workshop.yaml" ] || continue
  packs=$((packs + 1))
  for cmd in validate test; do
    if "${BIN}" "${cmd}" "${p}"; then
      echo "PASS ${cmd} ${p}"
    else
      echo "error: fandhe-pack ${cmd} ${p} failed" >&2
      fails=$((fails + 1))
    fi
  done
done
# 教材パックが 0 個のまま成功で終わらせない（CI が何も確かめずに緑になるため）
if [ "${packs}" -eq 0 ]; then
  echo "error: no pack (packs/*/workshop.yaml) to test" >&2
  exit 1
fi
if [ "${fails}" -ne 0 ]; then
  echo "error: ${fails} failure(s) in ${packs} pack(s)" >&2
  exit 1
fi
echo "ok: ${packs} pack(s) passed validate and test" >&2
