#!/usr/bin/env bash
# .github/scripts/*.sh が共有する入口の検証。直接実行せず source して使う。
# 複製した教材 repo には雛形の外（エンジン repo の scripts/lib.sh）が無いため、同じ働きの関数だけをここに写す。
# 挙動はエンジン repo の scripts/lib.sh の reject_args・require_cmd とそろえる（案内の文言だけ複製先向け）。

# require_cmd <name>: PATH 上に無ければ明確なメッセージで 1 を返す。導入は試みない
require_cmd() {
  local cmd="$1"
  if ! command -v "${cmd}" >/dev/null 2>&1; then
    echo "error: required command not found on PATH: ${cmd}" >&2
    return 1
  fi
}

# reject_args <script-name> "$@": 引数を取らないスクリプトで、引数があれば usage を出して 2（誤用）で終わる
reject_args() {
  local script_name="$1"
  shift
  if [ "$#" -ne 0 ]; then
    echo "usage: ${script_name} (no arguments)" >&2
    exit 2
  fi
}
