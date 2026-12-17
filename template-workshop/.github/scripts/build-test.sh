#!/usr/bin/env bash
# 教材 repo の CI（.github/workflows/ci.yml の build-test）の本体。手元でも repo の直下にエンジンを置けば流せる。
# - 前提: repo の直下で実行する。ci.yml の正準の 3 step が、ENGINE_REV の commit のエンジンを ENGINE_DIR（既定 fandhe）に取得済み
# - 処理: そのエンジンで fandhe-pack をビルドし、packs/*/ の教材パックごとに validate と test を流す
# - 終了コード: 0 = 全パック合格 / 1 = 診断・不合格がある、または教材パックが無い / 2 = 誤用・ビルドできない
# ci.yml の 4 番目以降の step はエンジンの path に触れられない（エンジン repo の scripts/check-fork-ci.sh の D4）ため、
# エンジンを使う処理はここに置く。
set -euo pipefail
if [ ! -f ENGINE_REV ]; then
  echo "error: run from the repository root (ENGINE_REV not found)" >&2
  exit 2
fi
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
