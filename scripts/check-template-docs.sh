#!/usr/bin/env bash
# 雛形から作成者向けの資料へ辿れること（TMPL-6）と、雛形の Markdown のリンク切れが 0 件であることの検査
# （`make check-template-docs`。#1200。資料の表は template-workshop/README.md の「作成者向けの資料」）。
#
# 対象: 雛形の *.md（examples/ を除く）。リンクは `](...)` の行き先と、エンジン repo の下の URL の文字列（`<repo>/...`。clone の URL `<repo>.git` は対象外）。
# - N1: ENGINE_REV の commit が手元の git にある（浅い clone では先に `git fetch --depth=1 origin <rev>`）
# - N2: エンジン repo の URL は `/blob/<40 桁>/<path>` の形（`main` などの可変の参照を認めない）
# - N3: その commit が ENGINE_REV と一致する / N4: path がその commit にある
# - N5: path がエンジンのソース（`crates/`・`*.rs`）でない（Rust のソースを読まずに書けるため）
# - N6: 相対リンクの行き先がある
# - N7: README.md の「作成者向けの資料」の節の表（最初の `|` の行から最後の `|` の行まで）が、下の EXPECTED_ROWS と
#   1 文字違わず一致する（行の並び・数も含む。`@REV@` は ENGINE_REV に置き替える）。Markdown の描画は推し量らない
#   ため、表の行をコード・画像・HTML コメント・字下げに書き替えると、文字が変わって落ちる
#   表に行を足す・文言を直すときは、EXPECTED_ROWS も同じに直す（#1201・#1202 が行を足す）
# 限界: `#` 以降の見出しへの飛び先は見ない。外部のサイトの URL は辿らない。N7 は表の外側（表の前と後ろ）に
# フェンス・HTML コメントを置いて表全体を包む書き替えは見ない。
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
# N7 の正しい行。表を直したらここも直す
EXPECTED_ROWS="$(cat <<'EOF'
| 資料 | 分かること |
| --- | --- |
| [構造定義（形式 B）](https://github.com/Fandhe-AI/fandhe-workshop/blob/@REV@/docs/schema-format-b.md) | `workshop.yaml` などの欄・型・必須と、YAML の注意 |
| [語彙（拡張点の一覧）](https://github.com/Fandhe-AI/fandhe-workshop/blob/@REV@/docs/vocabulary/README.md) | `pack.vocab` の宣言と、名前つきの拡張点の索引 |
| [診断コード](https://github.com/Fandhe-AI/fandhe-workshop/blob/@REV@/docs/diagnostics.md) | `fandhe-pack validate` が出す `E-*` の名前と出る条件 |
| [作成者向け CLI の使い方](https://github.com/Fandhe-AI/fandhe-workshop/blob/@REV@/docs/cli-guide.md) | `fandhe-pack` の用意・ふだんの流れ・出力の読み方。画面で確かめる手順（`fandhe-pack preview`）もここにあります |
| [既知の不足（忠実さの限界）](https://github.com/Fandhe-AI/fandhe-workshop/blob/@REV@/docs/known-gaps.md) | エンジンで表せないことと、回避の書き方 |
| [CLI の外部仕様](https://github.com/Fandhe-AI/fandhe-workshop/blob/@REV@/docs/cli.md) | 命令・引数・終了コード・出力の形 |
| [教材の作成者向けの文書](https://github.com/Fandhe-AI/fandhe-workshop/blob/@REV@/docs/pack-authoring.md) | 教材の版と保存済みの履歴、主版を上げる条件 |
| [操作プロファイルと外観](https://github.com/Fandhe-AI/fandhe-workshop/blob/@REV@/docs/operation-profile.md) | 入力欄・コマンドの接頭辞・外観の選び方 |
| [ビュー](https://github.com/Fandhe-AI/fandhe-workshop/blob/@REV@/docs/views.md) | 左エリアの成果物の見せ方（7 種）と絞り込み |
| [教材パックの例](https://github.com/Fandhe-AI/fandhe-workshop/blob/@REV@/docs/examples/README.md) | 最小の教材パックの例と読む順 |
EOF
)"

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
  urls="$(grep_any -oE "${ENGINE_URL}/[^] )>\`\"']*" "${TEMPLATE}/${f}")" || {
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

ROWS="$(awk '/^## / { insec = ($0 == "## 作成者向けの資料"); next } insec' "${TEMPLATE}/README.md" |
  awk '/^\|/ { last = NR } { line[NR] = $0 } END { for (i = 1; i <= last; i++) if (first || line[i] ~ /^\|/) { first = 1; print line[i] } }')" || {
  echo "error: cannot read README.md (check incomplete)" >&2
  exit 2
}
if [ "${ROWS}" != "${EXPECTED_ROWS//@REV@/${REV}}" ]; then
  fail "README.md:N7 the author docs table differs from EXPECTED_ROWS in $(basename "$0")"
fi

if [ "${FAILS}" -ne 0 ]; then
  echo "error: ${FAILS} violation(s) in ${TEMPLATE}" >&2
  exit 1
fi
log "template docs: links ok (ENGINE_REV ${REV})"
