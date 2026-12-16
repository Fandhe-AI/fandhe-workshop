#!/usr/bin/env bash
# CI の runner で Ubuntu の apt の取得元が空のときだけ、標準の形で書き直す
# （.github/workflows/ci.yml の browser-test-shard・browser-test が「Install Chromium for Playwright」の直前に呼ぶ。CI 専用）。
#
# なぜ要るか: GitHub の runner の ubuntu-26.04 の 20261207.23.1 の像では、AWS の機械で
# /etc/apt/sources.list.d/ubuntu.sources が 0 バイトのことがある（actions/runner-images#15501）。
# このとき apt は packages.microsoft.com しか読まず、`npx playwright install --with-deps chromium` が
# `E: Unable to locate package fonts-*` の終了コード 100 で止まる（#2610）。
# 取得元が無いので、apt-get update の追加や同じ機械での再試行では直らない。取得元を書き直せば直る。
# apt-get update は書き直した後に Playwright の --with-deps が自分で流すため、ここでは流さない。
#
# 書く内容は健全な runner と同じ 1 節（取得先は runner が用意する mirror の一覧 /etc/apt/apt-mirrors.txt。
# suite は版の名前〔/etc/os-release の VERSION_CODENAME〕と -updates・-backports・-security）。
# 取得先の URL を直書きしないので、Azure・AWS のどちらの機械でも近い mirror を使う。
# 空でない（健全な）ときは何もしない。空で、mirror の一覧か版の名前が無いときは、推測で書かずに失敗する。
#
# 入力（環境変数。回帰テスト用で、CI では既定のまま）: APT_SOURCES_FILE・APT_MIRRORS_FILE・OS_RELEASE_FILE。
# 書き込めないファイル（CI の既定の /etc 配下）には sudo tee で書く。
# 回帰テスト: scripts/test-ci-ensure-apt-sources.sh（`make test-ci-ensure-apt-sources`。CI の check ジョブが流す）。
#
# 終了コード: 0 = 健全で何もしない・書き直した / 1 = 空だが書き直せない（前提の不足） / 2 = 誤用（引数あり）。
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"

reject_args "$(basename "$0")" "$@"

sources_file="${APT_SOURCES_FILE:-/etc/apt/sources.list.d/ubuntu.sources}"
mirrors_file="${APT_MIRRORS_FILE:-/etc/apt/apt-mirrors.txt}"
os_release_file="${OS_RELEASE_FILE:-/etc/os-release}"

# 空でないか、無い（deb822 の取得元を使わない像）ときは触らない。対象は #15501 の「有るが 0 バイト」だけ
if [ ! -e "${sources_file}" ] || [ -s "${sources_file}" ]; then
  exit 0
fi

if [ ! -s "${mirrors_file}" ]; then
  echo "error: ${sources_file} is empty and ${mirrors_file} is missing or empty" >&2
  exit 1
fi
if [ ! -r "${os_release_file}" ]; then
  echo "error: ${sources_file} is empty and ${os_release_file} is missing or unreadable" >&2
  exit 1
fi
codename="$(sed -n 's/^VERSION_CODENAME=//p' "${os_release_file}" | tr -d '"' | head -n 1)"
if [ -z "${codename}" ]; then
  echo "error: ${sources_file} is empty and VERSION_CODENAME is not found in ${os_release_file}" >&2
  exit 1
fi

content="Types: deb
URIs: mirror+file:${mirrors_file}
Suites: ${codename} ${codename}-updates ${codename}-backports ${codename}-security
Components: main restricted universe multiverse
Signed-By: /usr/share/keyrings/ubuntu-archive-keyring.gpg"

log "${sources_file} is empty (actions/runner-images#15501); rewriting it for ${codename}"
if [ -w "${sources_file}" ]; then
  printf '%s\n' "${content}" >"${sources_file}"
else
  require_cmd sudo
  printf '%s\n' "${content}" | sudo tee "${sources_file}" >/dev/null
fi
