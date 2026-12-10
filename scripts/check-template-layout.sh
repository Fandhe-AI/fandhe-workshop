#!/usr/bin/env bash
# 雛形が構成の定義（docs/template-layout.md 版 2）に適合することの検査（`make check-template-layout`。#1186）。
#
# 判定項目（エラー行の `<項目>` がこの名前で出る）
#   L1 必須のファイル・ディレクトリがあり、雛形の中にシンボリックリンクが無い / L2 直下に定義の外の項目が無い
#   L3 どの階層にもエンジンのソース（Cargo.toml・Cargo.lock・*.rs・crates・rust-toolchain(.toml)）が無い
#      （直下の rust-toolchain.toml は T の道具の版の指定なので除く）
#   V・J エンジンの版の指定の形とジョブの分離。scripts/check-fork-ci.sh の D（--pack-workflow）・
#     A5・A6・B・C1・C3（--template-ci。A6 は組織専用の gha-light-public を許さない）・C2・A6（--deploy）に任せる（検査を二重に書かない）。項目名は check-fork-ci のまま出る
#   T 道具の版の一覧と rust-toolchain.toml が本 repo の docs/toolchain.md と一致する（check-toolchain.sh --template）
#   X 雛形の外への相対参照が 0 件（check-testdata-refs.sh --template。examples/ は除く）
#     T・X の出力は委譲先の文のまま（項目名は付かない）
#   S1 成果物に必須のファイルがある / S2 index.html の要素の src・href 属性が全て `./` で始まる
#     （サブパスの下で解決する。属性は python3 の html.parser で読む）
#
# 使い方: scripts/check-template-layout.sh [--template <dir>] [--dist <dir>]
#   引数なし: --template template-workshop と同じ。--dist は tools/build-web.sh の出力（scripts/test-build-web.sh が渡す）
# 終了コード: 0 = 合格 / 1 = 違反あり / 2 = 誤用、または検査を完了できない（fail-closed）。
# 回帰テスト: scripts/test-check-template-layout.sh
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"
for c in find python3; do
  require_cmd "${c}" || exit 2
done

# 定義の 2 節の表と同じ並び。変えるときは docs/template-layout.md の版を上げる
REQUIRED_FILES="README.md LICENSE-MIT LICENSE-APACHE ENGINE_REV rust-toolchain.toml docs/toolchain.md .github/workflows/ci.yml .github/workflows/deploy.yml"
REQUIRED_DIRS="packs testdata docs"
# 直下に置いてよい項目。examples はエンジン repo の中だけの例の置き場（D-91）
ALLOWED_TOP="README.md LICENSE-MIT LICENSE-APACHE ENGINE_REV rust-toolchain.toml .github packs testdata docs examples"
DIST_FILES="index.html app.js app.css ir/main.json"

usage() {
  echo "usage: $(basename "$0") [--template <dir>] [--dist <dir>]" >&2
  exit 2
}

TEMPLATE=""
DIST=""
while [ "$#" -gt 0 ]; do
  [ "$#" -ge 2 ] || usage
  case "$1" in
    --template) TEMPLATE="$2" ;;
    --dist) DIST="$2" ;;
    *) usage ;;
  esac
  shift 2
done
[ -n "${TEMPLATE}${DIST}" ] || TEMPLATE="${ROOT_DIR}/template-workshop"
# 末尾の / を落とす（find の出力と "${t}/rust-toolchain.toml" の比較を一致させるため）
[ "${TEMPLATE}" = / ] || TEMPLATE="${TEMPLATE%/}"
for d in "${TEMPLATE}" "${DIST}"; do
  if [ -n "${d}" ] && [ ! -d "${d}" ]; then
    echo "error: not a directory: ${d}" >&2
    exit 2
  fi
done

VIOLATIONS=0
report() {
  echo "error: $*" >&2
  VIOLATIONS=$((VIOLATIONS + 1))
}

# 列挙・抽出が失敗したまま合格にしない（fail-closed）
incomplete() {
  echo "error: $* (check incomplete)" >&2
  exit 2
}

in_list() { # <word> <space separated list>
  case " $2 " in *" $1 "*) return 0 ;; esac
  return 1
}

check_template() {
  local t="$1" f name list missing=0
  # リンクは複製の先で別の物を指しうるため、親（.github など）や任意の配下を含めて 1 つも認めない
  list="$(find "${t}" -mindepth 1 -type l)" || incomplete "cannot list symbolic links under ${t}"
  if [ -n "${list}" ]; then
    while IFS= read -r f; do
      report "${f}:L1 symbolic link is not allowed"
    done <<<"${list}"
    missing=1
  fi
  for f in ${REQUIRED_FILES}; do
    if [ ! -f "${t}/${f}" ]; then
      report "${t}/${f}:L1 required file is missing"
      missing=1
    fi
  done
  for f in ${REQUIRED_DIRS}; do
    if [ ! -d "${t}/${f}" ]; then
      report "${t}/${f}:L1 required directory is missing"
      missing=1
    fi
  done
  # 名前に改行があると分かれて出るが、どの断片も定義の外として報告される
  list="$(find "${t}" -mindepth 1 -maxdepth 1)" || incomplete "cannot list ${t}"
  while IFS= read -r f; do
    [ -n "${f}" ] || continue
    name="${f##*/}"
    in_list "${name}" "${ALLOWED_TOP}" || report "${f}:L2 not in the layout definition (docs/template-layout.md)"
  done <<<"${list}"
  # エンジンの写しと見なす名前。教材パックはどれも使わない
  list="$(find "${t}" -mindepth 1 \( -name Cargo.toml -o -name Cargo.lock -o -name '*.rs' -o -name crates \
    -o -name rust-toolchain -o -name rust-toolchain.toml \) ! -path "${t}/rust-toolchain.toml")" || incomplete "cannot search ${t} for engine source"
  while IFS= read -r f; do
    [ -z "${f}" ] || report "${f}:L3 engine source is not allowed (use the engine at ENGINE_REV)"
  done <<<"${list}"

  # 欠け・リンクは L1 で報告済み。欠けたまま渡すと委譲先が 2 で止まるため渡さない
  [ "${missing}" -eq 0 ] || return 0
  local wf="${t}/.github/workflows"
  delegate check-fork-ci --template-ci "${wf}/ci.yml" --deploy "${wf}/deploy.yml" \
    --pack-workflow "${wf}/ci.yml" --engine-rev "${t}/ENGINE_REV"
  delegate check-toolchain --template "${t}"
  delegate check-testdata-refs --template "${t}"
}

# delegate <scripts/ の名前> <引数...>: 委譲先の 1 は違反として数え、2 は検査を完了できないとして止める
delegate() {
  local name="$1" rc=0
  shift
  "${DIR}/${name}.sh" "$@" || rc=$?
  case "${rc}" in
    0) ;;
    1) VIOLATIONS=$((VIOLATIONS + 1)) ;;
    *)
      echo "error: ${name} could not complete (exit ${rc})" >&2
      exit 2
      ;;
  esac
}

check_dist() {
  local d="$1" f n rc list=""
  for f in ${DIST_FILES}; do
    [ -f "${d}/${f}" ] || report "${d}/${f}:S1 required file is missing"
  done
  if [ -d "${d}/wasm" ]; then
    list="$(find "${d}/wasm" -maxdepth 1 -type f -name '*.wasm')" || incomplete "cannot list ${d}/wasm"
  fi
  [ -n "${list}" ] || report "${d}/wasm:S1 no .wasm file"
  [ -f "${d}/index.html" ] || return 0
  # 標準の HTML パーサで要素の src・href 属性の値だけを読み、判定まで Python の中で行う（値をシェルへ渡さない）。
  # 出力は違反の件数 1 行。終了コード 0 = 違反なし / 1 = 違反あり / 2 = 読めない・パースできない
  rc=0
  n="$(python3 -I - "${d}/index.html" <<'PY'
import re
import sys
from html.parser import HTMLParser

class P(HTMLParser):
    bad = 0

    def handle_starttag(self, tag, attrs):
        # 属性名はパーサが小文字にする。値なし（`<a href>`）は空の値として扱う
        for k, v in attrs:
            if k not in ("src", "href"):
                continue
            v = v or ""
            # 値は出さない（配信物は教材の作成者が作る）。`./` 以外（空・`/`・`//`・スキーム）はサブパスの外を指しうる
            # `..` はブラウザの URL の読み方（タブ・改行を除く・`\` を `/`・`%2e` を `.`）に寄せた区切りで見る
            path = re.split(r"[?#]", re.sub(r"[\t\n\r]", "", v).replace("\\", "/"))[0]
            if not v.startswith("./"):
                why = "must start with ./"
            elif "../" in v or ".." in re.sub(r"(?i)%2e", ".", path).split("/"):
                why = "must not go up with .."
            else:
                continue
            self.bad += 1
            print(f"error: {sys.argv[1]}:S2 src/href {why}", file=sys.stderr)

try:
    # UTF-8 として読めないもの（UTF-16 など）は判定できないので 2。`<!-->`・`<!--->` はブラウザがそこで閉じる
    with open(sys.argv[1], encoding="utf-8") as f:
        p = P(convert_charrefs=True)
        p.feed(re.sub(r"<!---?>", "<!---->", f.read()))
        p.close()
except Exception as e:
    print(f"error: {type(e).__name__}", file=sys.stderr)
    sys.exit(2)
print(p.bad)
sys.exit(1 if p.bad else 0)
PY
)" || rc=$?
  case "${rc}:${n}" in
    0:0) ;;
    1: | 1:0* | 1:*[!0-9]*) incomplete "unexpected count from the src/href check" ;;
    1:*) VIOLATIONS=$((VIOLATIONS + n)) ;;
    *) incomplete "cannot check src/href in ${d}/index.html" ;;
  esac
}

[ -z "${TEMPLATE}" ] || check_template "${TEMPLATE}"
[ -z "${DIST}" ] || check_dist "${DIST}"

if [ "${VIOLATIONS}" -ne 0 ]; then
  echo "error: ${VIOLATIONS} violation(s) in the template layout check" >&2
  exit 1
fi
echo "ok: template layout check passed" >&2
