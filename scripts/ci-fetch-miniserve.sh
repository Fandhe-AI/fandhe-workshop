#!/usr/bin/env bash
# CI の L2 の試験が使う miniserve のプリビルトバイナリを取得し、tools/l2/miniserve.sha256 の該当行と照合する
# （.github/workflows/ci.yml の browser-test から呼ばれる。CI 専用で、手元では使わない）。
#
# 使い方: scripts/ci-fetch-miniserve.sh <出し先のディレクトリ> <資産名>...
#   資産名は tools/l2/miniserve.sha256 に載っている名前（例: miniserve-0.35.0-x86_64-unknown-linux-musl）。
#   版は資産名から読み、https://github.com/svenstaro/miniserve/releases/download/v<版>/<資産名> から取る。
# 照合できない資産（固定値に無い・SHA256 の不一致）は実行権限を付けずに失敗する。Windows 向け（.exe）は実行しないため
# 権限を付けず、それ以外には実行権限を付ける。照合は tools/build-l2.mjs も同じ固定値で再び行う。
# 取得は一時的な通信の失敗で CI が赤くならないよう、curl の再試行（3 回・全種の失敗・接続 20 秒の上限）を付ける。
# 試験の step より前で取得するのは、通信の失敗を試験の失敗と分けて早く知らせるため。
#
# 終了コード: 0 = 取得・照合した / 1 = 取得の失敗・照合の失敗・前提の不足 / 2 = 誤用（引数の不足・資産名の形）。
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"

if [ "$#" -lt 2 ]; then
  echo "usage: ci-fetch-miniserve.sh <out-dir> <asset>..." >&2
  exit 2
fi
out_dir="$1"
shift
for cmd in awk curl sha256sum mkdir chmod wc tr; do
  require_cmd "${cmd}"
done
pins="${ROOT_DIR}/tools/l2/miniserve.sha256"
[ -r "${pins}" ] || {
  echo "error: cannot read ${pins}" >&2
  exit 1
}
mkdir -p "${out_dir}"

for asset in "$@"; do
  if [[ ! "${asset}" =~ ^miniserve-([0-9]+\.[0-9]+\.[0-9]+)-[A-Za-z0-9_.-]+$ ]]; then
    echo "error: unexpected asset name: ${asset}" >&2
    exit 2
  fi
  version="${BASH_REMATCH[1]}"
  # 固定値の表（<SHA256>  <資産名>）から、資産名が完全一致する行をちょうど 1 行取る。
  line="$(awk -v a="${asset}" 'NF == 2 && $2 == a' "${pins}")"
  if [ -z "${line}" ] || [ "$(printf '%s\n' "${line}" | wc -l | tr -d ' ')" != 1 ]; then
    echo "error: ${asset} is not pinned in tools/l2/miniserve.sha256" >&2
    exit 1
  fi
  log "fetching ${asset}"
  curl -fsSL --retry 3 --retry-all-errors --connect-timeout 20 -o "${out_dir}/${asset}" \
    "https://github.com/svenstaro/miniserve/releases/download/v${version}/${asset}"
  (cd "${out_dir}" && printf '%s\n' "${line}" | sha256sum -c -)
  case "${asset}" in
    *.exe) ;;
    *) chmod +x "${out_dir}/${asset}" ;;
  esac
done
