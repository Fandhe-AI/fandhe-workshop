#!/usr/bin/env bash
# 雛形の成果物の資源がサブパスの下で解決し、直接リンクで章の開始点へ入れることの試験（`make test-template-subpath`）。
# build-template.sh で一時ディレクトリへ成果物を作り、tools/browser/template-subpath.test.mjs に渡す。
# 遅く（エンジンと wasm のビルド）、ブラウザを要するため CI・フックには入れない。
# 前提: `npm ci` と `npx playwright install chromium` の済み。
# 終了コード: 0 = 合格 / 1 = 不合格 / 2 = 誤用、または試験を完了できない。
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"
reject_args "$(basename "$0")" "$@"
require_cmd node || exit 2
if [ ! -d "${ROOT_DIR}/node_modules/playwright" ]; then
  echo "error: playwright is not installed; run npm ci && npx playwright install chromium" >&2
  exit 2
fi

TMP="$(mktemp -d)"
trap 'rm -rf "${TMP}"' EXIT
"${DIR}/build-template.sh" --out "${TMP}/web" >/dev/null
FANDHE_TEMPLATE_WEB_DIR="${TMP}/web" node --test "${ROOT_DIR}/tools/browser/template-subpath.test.mjs"
