#!/usr/bin/env bash
# デザイン系のスペシャリストスキル 6 件を、固定した commit から取ってきて .agents/skills/ に置く（#2277）。
#
# 中身は 1 件 3,000〜5,800 行あり、repo に入れると差分がレビューの上限を超える。そこで repo には
# skills-lock.json の computedHash（中身の固定）と本ファイルの PIN（commit の固定）だけを置き、
# 実体は .gitignore で追跡外にする。取ってくる前の .claude/skills/designer-* は切れた symlink になる。
#
# 使い方: scripts/install-skills.sh [--root <dir>]（既定は repo のルート。--root は回帰テスト用）
# 手順: git clone → PIN を checkout → HEAD が PIN と一致するか → 6 件すべての computedHash が
#       <root>/skills-lock.json と一致するか → 一致したときだけ <root>/.agents/skills/<name> を置き換える。
# 1 件でも合わなければ何も置かずに止める（fail-closed）。git と jq のほかは使わず、取得物は実行しない。
# 取得元と PIN は環境変数 INSTALL_SKILLS_SOURCE・INSTALL_SKILLS_PIN で差し替えられる（回帰テスト用）。
# 終了コード: 0 = 6 件を置いた / 1 = 取得・照合の失敗 / 2 = 誤用。回帰テストは scripts/test-install-skills.sh。
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"

SOURCE="${INSTALL_SKILLS_SOURCE:-https://github.com/Fandhe-AI/agent-specialist-skills.git}"
# 上げるときは skills-lock.json の 6 件の computedHash も同じ変更で書き換える（食い違うと本スクリプトが止まる）
PIN="${INSTALL_SKILLS_PIN:-c06030f4d0101fba003c7e369046252b6cac5bd6}"
SKILLS=(designer-accessibility designer-interaction designer-typography designer-ux-research designer-ux-writing designer-web)

ROOT="${ROOT_DIR}"
case "$#" in
  0) ;;
  2)
    if [ "$1" != "--root" ]; then
      echo "usage: install-skills.sh [--root <dir>]" >&2
      exit 2
    fi
    ROOT="$2"
    ;;
  *)
    echo "usage: install-skills.sh [--root <dir>]" >&2
    exit 2
    ;;
esac
if [ ! -f "${ROOT}/skills-lock.json" ]; then
  echo "error: skills-lock.json not found under --root: ${ROOT}" >&2
  exit 2
fi

require_cmd git
require_cmd jq
if command -v shasum >/dev/null 2>&1; then
  sha256_stdin() { shasum -a 256 | awk '{print $1}'; }
elif command -v sha256sum >/dev/null 2>&1; then
  sha256_stdin() { sha256sum | awk '{print $1}'; }
else
  echo "error: neither shasum nor sha256sum is on PATH" >&2
  exit 1
fi

# skills CLI の computedHash と同じ計算: ディレクトリの下の全ファイルを相対パスの大文字小文字を無視した順に並べ、
# 「相対パス」「中身」を続けた全体の SHA-256。既存の 32 件で skills-lock.json の値と一致することを確かめた。
skill_hash() {
  (
    cd "$1"
    find . -type f | sed 's|^\./||' | LC_ALL=C sort -f | while IFS= read -r f; do
      printf '%s' "${f}"
      cat "${f}"
    done
  ) | sha256_stdin
}

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "${TMP_DIR}"' EXIT
SRC="${TMP_DIR}/src"

log "fetching ${SOURCE} at ${PIN}"
git clone --quiet --no-checkout -- "${SOURCE}" "${SRC}"
git -C "${SRC}" -c advice.detachedHead=false checkout --quiet "${PIN}"
head="$(git -C "${SRC}" rev-parse HEAD)"
if [ "${head}" != "${PIN}" ]; then
  echo "error: checked out ${head}, expected ${PIN} (PIN must be a full 40-char sha)" >&2
  exit 1
fi

bad=0
for name in "${SKILLS[@]}"; do
  want="$(jq -r --arg n "${name}" '.skills[$n].computedHash // empty' "${ROOT}/skills-lock.json")"
  if [ ! -d "${SRC}/skills/${name}" ]; then
    echo "error: ${name}: not found in ${SOURCE} at ${PIN}" >&2
    bad=1
    continue
  fi
  got="$(skill_hash "${SRC}/skills/${name}")"
  if [ -z "${want}" ] || [ "${got}" != "${want}" ]; then
    echo "error: ${name}: computedHash ${got} does not match skills-lock.json (${want:-missing})" >&2
    bad=1
  fi
done
if [ "${bad}" -ne 0 ]; then
  echo "error: nothing was installed" >&2
  exit 1
fi

mkdir -p "${ROOT}/.agents/skills"
for name in "${SKILLS[@]}"; do
  rm -rf "${ROOT}/.agents/skills/${name}"
  cp -R "${SRC}/skills/${name}" "${ROOT}/.agents/skills/${name}"
done
log "installed: ${SKILLS[*]}"
