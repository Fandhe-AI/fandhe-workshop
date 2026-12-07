#!/usr/bin/env bash
# 雛形から作成者向けの資料へ辿れること（TMPL-6）と、雛形の Markdown のリンク切れが 0 件であることの検査
# （`make check-template-docs`。#1200。資料の表は template-workshop/README.md の「作成者向けの資料」）。
#
# 対象: 雛形の *.md（examples/ を除く）。リンクは `](...)` の行き先と、エンジン repo の URL の文字列。
# - N1: ENGINE_REV の commit が手元の git にある（浅い clone では先に `git fetch --depth=1 origin <rev>`）
# - N2: エンジン repo の URL は `/blob/<40 桁>/<path>` の形（`main` などの可変の参照を認めない）
# - N3: その commit が ENGINE_REV と一致する / N4: path がその commit にある
# - N5: path がエンジンのソース（`crates/`・`*.rs`）でない（Rust のソースを読まずに書けるため）
# - N6: 相対リンクの行き先がある / N7: README.md の「作成者向けの資料」の節の表の行（1 文字目が `|` の行）に、
#   必須の資料 5 種のリンクがある（`](...)` の行き先と完全一致。表の行でもフェンス・HTML コメント・コード表記の中は数えない）
# 限界: `#` 以降の見出しへの飛び先は見ない。外部のサイトの URL は辿らない。N7 は表の行だけを見るため、
# 本文・字下げのコードブロック・参照形式（`[x][ref]`）・節の外のリンクは数えない。
#
# 使い方: scripts/check-template-docs.sh [--template <dir>]（既定は template-workshop）
# 終了コード: 0 = 合格 / 1 = 違反あり / 2 = 誤用、または検査を完了できない（fail-closed）
# 回帰テスト: scripts/test-check-template-docs.sh
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"
for c in git grep sed find awk; do
  require_cmd "${c}" || exit 2
done

TEMPLATE="${ROOT_DIR}/template-workshop"
case "$#:${1:-}" in
  0:) ;;
  2:--template) TEMPLATE="$2" ;;
  *)
    echo "usage: $(basename "$0") [--template <dir>]" >&2
    exit 2
    ;;
esac
if [ ! -d "${TEMPLATE}" ] || [ ! -f "${TEMPLATE}/README.md" ]; then
  echo "usage: $(basename "$0") [--template <dir>] (no README.md in ${TEMPLATE})" >&2
  exit 2
fi

ENGINE_URL="https://github.com/Fandhe-AI/fandhe-workshop"
# 雛形の README から辿れなければならない資料（TMPL-6 の 5 種）。#1201・#1202 が足す資料は任意の行で足す
REQUIRED="docs/schema-format-b.md
docs/vocabulary/README.md
docs/diagnostics.md
docs/cli-guide.md
docs/known-gaps.md"

REV="$(cat "${TEMPLATE}/ENGINE_REV" 2>/dev/null || true)"
if ! printf '%s\n' "${REV}" | grep -qE '^[0-9a-f]{40}$'; then
  echo "error: ${TEMPLATE}/ENGINE_REV:N1 not a 40-digit commit (check-template-layout D1)" >&2
  exit 1
fi
if ! git -C "${ROOT_DIR}" cat-file -e "${REV}^{commit}" 2>/dev/null; then
  echo "error: ${TEMPLATE}/ENGINE_REV:N1 the commit is not here (git fetch --depth=1 origin ${REV})" >&2
  exit 1
fi

# grep_any <grep の引数...>: 一致なし（1）を空の出力として扱い、読めないなどの失敗（2）は失敗のまま返す
grep_any() {
  local rc=0
  grep "$@" || rc=$?
  [ "${rc}" -le 1 ]
}

# rendered_text <file>: フェンスのコードブロック・HTML コメント・コード表記を除いた本文（描画されるリンクだけが残る）
rendered_text() {
  awk '
    !incom && /^ *(```|~~~)/ { infence = !infence; next }
    infence { next }
    {
      line = $0; out = ""
      while (1) {
        if (incom) {
          i = index(line, "-->"); if (!i) break
          line = substr(line, i + 3); incom = 0
        }
        i = index(line, "<!--"); if (!i) { out = out line; break }
        out = out substr(line, 1, i - 1); line = substr(line, i + 4); incom = 1
      }
      gsub(/`[^`]*`/, "", out); print out
    }
  ' "$1"
}

FAILS=0
fail() {
  echo "error: $1" >&2
  FAILS=$((FAILS + 1))
}

# check_engine_url <file> <url>: N2〜N5
check_engine_url() {
  local f="$1" url="$2" rest sha path
  rest="${url#"${ENGINE_URL}"/blob/}"
  sha="${rest%%/*}"
  path="${rest#*/}"
  path="${path%%#*}"
  if [ "${rest}" = "${url}" ] || ! printf '%s\n' "${sha}" | grep -qE '^[0-9a-f]{40}$' || [ "${path}" = "${rest}" ]; then
    fail "${f}:N2 not pinned to a commit: ${url}"
  elif [ "${sha}" != "${REV}" ]; then
    fail "${f}:N3 commit differs from ENGINE_REV: ${url}"
  elif ! git -C "${ROOT_DIR}" cat-file -e "${REV}:${path}" 2>/dev/null; then
    fail "${f}:N4 no such file at ENGINE_REV: ${path}"
  else
    case "${path}" in
      crates/* | *.rs) fail "${f}:N5 links to engine source: ${path}" ;;
    esac
  fi
}

FILES="$(cd "${TEMPLATE}" && find . -path ./examples -prune -o -type f -name '*.md' -print | sed 's|^\./||' | sort)" || {
  echo "error: cannot list markdown files under ${TEMPLATE} (check incomplete)" >&2
  exit 2
}
while IFS= read -r f; do
  [ -n "${f}" ] || continue
  urls="$(grep_any -oE "${ENGINE_URL}[^] )>\`\"']*" "${TEMPLATE}/${f}")" || {
    echo "error: cannot read ${f} (check incomplete)" >&2
    exit 2
  }
  targets="$(grep_any -oE '\]\([^) ]+' "${TEMPLATE}/${f}" | sed 's/^](//')" || {
    echo "error: cannot read ${f} (check incomplete)" >&2
    exit 2
  }
  while IFS= read -r url; do
    [ -n "${url}" ] || continue
    check_engine_url "${f}" "${url}"
  done <<EOF
${urls}
EOF
  while IFS= read -r target; do
    target="${target%%#*}"
    case "${target}" in
      "" | http://* | https://* | mailto:*) continue ;;
    esac
    if [ ! -e "$(dirname "${TEMPLATE}/${f}")/${target}" ]; then
      fail "${f}:N6 broken relative link: ${target}"
    fi
  done <<EOF
${targets}
EOF
done <<EOF
${FILES}
EOF

LINKS="$(rendered_text "${TEMPLATE}/README.md" |
  awk '/^## / { insec = ($0 == "## 作成者向けの資料"); next } insec && /^\|/' | grep_any -oE '\]\([^) ]+' | sed 's/^](//; s/#.*//')" || {
  echo "error: cannot read README.md (check incomplete)" >&2
  exit 2
}
while IFS= read -r p; do
  printf '%s\n' "${LINKS}" | grep -qxF "${ENGINE_URL}/blob/${REV}/${p}" || fail "README.md:N7 no link to ${p}"
done <<EOF
${REQUIRED}
EOF

if [ "${FAILS}" -ne 0 ]; then
  echo "error: ${FAILS} violation(s) in ${TEMPLATE}" >&2
  exit 1
fi
log "template docs: links ok (ENGINE_REV ${REV})"
