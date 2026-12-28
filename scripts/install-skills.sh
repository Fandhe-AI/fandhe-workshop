#!/usr/bin/env bash
# デザイン系のスペシャリストスキル 6 件を、skills-lock.json が指す commit から取って .agents/skills/ に置く（#2277）。
# 実体は大きいため repo に入れず（.gitignore）、版（commit）と中身（computedHash）は skills-lock.json だけが持つ。
#
# 使い方: scripts/install-skills.sh [--root <dir>]（make install-skills。--root は回帰テスト用）
# - 前提: git・jq・shasum か sha256sum。lock は version 2。取得物は実行しない
# - 契約: 6 件とも照合に通ったときだけ置き換える。1 件でも通らなければ何も置かない（fail-closed）
# - 計算: skills CLI 1.12.2 の computedHash に合わせる（skill_hash）。CLI と違い、symlink などの通常でない
#   ファイルと CRLF のテキストは、まねずに拒む
# - 環境変数 INSTALL_SKILLS_SOURCE は取得元の URL を差し替える（回帰テスト用。lock の source の検査は変わらない）
# - 終了コード: 0 = 6 件を置いた / 1 = lock の不備・取得・照合の失敗 / 2 = 誤用
# - 回帰テスト: scripts/test-install-skills.sh
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"

REPO="Fandhe-AI/agent-specialist-skills"
SOURCE="${INSTALL_SKILLS_SOURCE:-https://github.com/${REPO}.git}"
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
LOCK="${ROOT}/skills-lock.json"
if [ ! -f "${LOCK}" ]; then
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

# lock_field <skill> <key>: 文字列の値を出す。無い・文字列でないときは空
lock_field() {
  jq -r --arg n "$1" --arg k "$2" '.skills[$n][$k] | if type == "string" then . else "" end' "${LOCK}"
}

# list_files <dir>: computedHash の対象を NUL 区切りのバイト順で出す。CLI と同じく、metadata.json と
# ディレクトリの .git・__pycache__・__pypackages__ は対象外
list_files() {
  (
    cd "$1" || exit 1
    find . \( -name metadata.json -o \( -type d \( -name .git -o -name __pycache__ -o -name __pypackages__ \) \) \) -prune \
      -o -type f -print0 | LC_ALL=C sort -z
  )
}

# stage_skill <src> <dst>: 対象のファイルだけを写す（照合していないファイルを置かないため）
stage_skill() {
  local src="$1" dst="$2" other f nul
  other="$(find "${src}" ! -type f ! -type d)" || return 1
  if [ -n "${other}" ]; then
    echo "error: symlink or special file in the skill: ${other}" >&2
    return 1
  fi
  mkdir -p "${dst}" || return 1
  list_files "${src}" >"${TMP_DIR}/files" || return 1
  while IFS= read -r -d '' f; do
    f="${f#./}"
    # CLI は NUL を含まないファイルの CRLF を LF に直して計算する。同じ変換はしないので拒む
    nul="$(LC_ALL=C tr -dc '\000' <"${src}/${f}" | wc -c | tr -d ' ')" || return 1
    if [ "${nul}" = 0 ] && LC_ALL=C grep -q $'\r$' "${src}/${f}"; then
      echo "error: CRLF line endings are not supported: ${src}/${f}" >&2
      return 1
    fi
    mkdir -p "$(dirname "${dst}/${f}")" || return 1
    cp -p "${src}/${f}" "${dst}/${f}" || return 1
  done <"${TMP_DIR}/files"
}

# skill_hash <dir>: 「相対パス NUL バイト数 NUL 中身」を list_files の順に続けた全体の SHA-256
skill_hash() {
  list_files "$1" >"${TMP_DIR}/files" || return 1
  (
    cd "$1" || exit 1
    while IFS= read -r -d '' f; do
      f="${f#./}"
      size="$(wc -c <"${f}" | tr -d ' ')" || exit 1
      printf '%s\0%s\0' "${f}" "${size}"
      cat "./${f}" || exit 1
    done <"${TMP_DIR}/files"
  ) | sha256_stdin
}

# lock の検査は取得の前に済ませる。commit と取得元は git に渡す前に形を確かめる
if ! jq -e '.version == 2 and (.skills | type == "object" and all(.[]; type == "object"))' "${LOCK}" >/dev/null; then
  echo "error: skills-lock.json must be version 2 with an object for each skill" >&2
  exit 1
fi
COMMITS=()
HASHES=()
bad=0
for name in "${SKILLS[@]}"; do
  commit="$(lock_field "${name}" commit)"
  want="$(lock_field "${name}" computedHash)"
  if [ "$(lock_field "${name}" source)" != "${REPO}" ] ||
    [ "$(lock_field "${name}" sourceType)" != "github" ] ||
    [ "$(lock_field "${name}" skillPath)" != "skills/${name}/SKILL.md" ]; then
    echo "error: ${name}: unexpected source, sourceType or skillPath in skills-lock.json" >&2
    bad=1
  fi
  if ! [[ "${commit}" =~ ^[0-9a-f]{40}$ ]]; then
    echo "error: ${name}: commit in skills-lock.json is missing or not a full 40-char sha" >&2
    bad=1
  fi
  if ! [[ "${want}" =~ ^[0-9a-f]{64}$ ]]; then
    echo "error: ${name}: computedHash in skills-lock.json is missing or malformed" >&2
    bad=1
  fi
  COMMITS+=("${commit}")
  HASHES+=("${want}")
done
if [ "${bad}" -ne 0 ]; then
  echo "error: nothing was installed" >&2
  exit 1
fi

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "${TMP_DIR}"' EXIT
SRC="${TMP_DIR}/src"

log "fetching ${SOURCE}"
if ! git clone --quiet --no-checkout -- "${SOURCE}" "${SRC}"; then
  echo "error: failed to fetch ${SOURCE}; nothing was installed" >&2
  exit 1
fi

i=0
for name in "${SKILLS[@]}"; do
  commit="${COMMITS[${i}]}"
  want="${HASHES[${i}]}"
  i=$((i + 1))
  # 改行コードの変換を止め、commit に入っているままの中身を照合する
  if ! git -C "${SRC}" -c core.autocrlf=false -c core.eol=lf -c advice.detachedHead=false \
    checkout --quiet --force --detach "${commit}" ||
    [ "$(git -C "${SRC}" rev-parse HEAD)" != "${commit}" ]; then
    echo "error: ${name}: commit ${commit} is not available in ${SOURCE}" >&2
    bad=1
    continue
  fi
  from="${SRC}/skills/${name}"
  if [ -L "${SRC}/skills" ] || [ -L "${from}" ] || [ ! -f "${from}/SKILL.md" ]; then
    echo "error: ${name}: skills/${name}/SKILL.md not found at ${commit}" >&2
    bad=1
    continue
  fi
  if ! stage_skill "${from}" "${TMP_DIR}/stage/${name}" ||
    ! got="$(skill_hash "${TMP_DIR}/stage/${name}")"; then
    echo "error: ${name}: could not verify the files at ${commit}" >&2
    bad=1
    continue
  fi
  if [ "${got}" != "${want}" ]; then
    echo "error: ${name}: computedHash ${got} does not match skills-lock.json (${want})" >&2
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
  cp -R "${TMP_DIR}/stage/${name}" "${ROOT}/.agents/skills/${name}"
done
log "installed: ${SKILLS[*]}"
