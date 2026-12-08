#!/usr/bin/env bash
# CI 用: 変更ファイルから、(1) フックの回帰テストを実行する OS と、(2) 重い試験の step を流すかを決め、GITHUB_OUTPUT へ書く
# （ci.yml の changes ジョブと、rust-test・browser-test の step「Detect changed paths」から呼ばれる）。
# 出力:
#   test-hooks-os=<OS 名の JSON 配列文字列>（["ubuntu-latest"] か ["ubuntu-latest","macos-latest"]）。
#     2026-11-30 から 2026-12-08 までは、ci.yml の test-hooks-macos ジョブの実行可否（if:）と、ci-complete が test-hooks-macos の
#     skipped を許容するかの判定が、この出力を読んでいた（フック関連の変更が無い場合は ubuntu のみ）。2026-12-08 から
#     test-hooks-macos は PR では起動せず main への push で必ず起動するため（利用者の決定）、読み手は無い（ci.yml の changes ジョブは残す）。
#   run=<true|false>・reason=<理由>。ci.yml の rust-test-part・rust-test・browser-test-shard・browser-test-results が、試験の本体の step
#     （make test・make test-browser と、その出力を読む件数の照合・所要時間の集計・分割の結果の保存とまとめ。rust-test-part・rust-test も同じ）の
#     `if: steps.paths.outputs.run != 'false'` で読む。false になるのは、
#     pull_request で、変更が SKIP_PATHS（その step が読まないパス）だけのときに限る。理由は次のどれか:
#       event（pull_request 以外。main への push は常に全体を検査する）・diff-failed（差分を取れない）・empty（変更なし）・
#       special-mode（symlink・submodule の変更）・grep-failed（判定の異常）・always-run（ALWAYS_PATHS に当たる）・
#       code（SKIP_PATHS 以外の変更がある）・skip-only（SKIP_PATHS だけ。run=false）
#     ジョブ・ci-complete・必須チェックは変えず、step だけを省く（ジョブは success で終わり、チェックは必ず報告される）。
#     ジョブ単位の if: にしないのは、ci-complete の skipped の許容を広げないため（AGENTS.md 観点 1 の ci-complete の弱体化は P0）。
# fail-safe: 差分を取得できない・判定できない場合は macOS も含め、run=true にする（検査を減らす側へ倒さない）。
# 前提: actions/checkout を fetch-depth: 2 で実行済み（pull_request では merge commit の HEAD^1 = base）。
# pull_request 以外（main への push 等）は複数コミットを含み得るため、常に macOS も含め、run=true にする。
# 入力: 環境変数 CI_EVENT_NAME（ci.yml が github.event_name を渡す）。未設定は pull_request 以外と同じ扱い。
#   CI_SHA（github.sha）・CI_PR_HEAD_SHA（github.event.pull_request.head.sha）。pull_request では、HEAD が CI_SHA と一致し、
#   親が 2 つあり、2 番目の親が CI_PR_HEAD_SHA である（HEAD が PR の merge commit である）ことを確かめてから差分を取る。
#   外れたとき（未設定を含む）は判定不能として扱う（HEAD が PR の head だと最後の 1 commit の差分しか見ず、省く側へ倒れるため）。
# 回帰テスト: scripts/test-ci-changes.sh（`make test-ci-changes`。CI の check ジョブが流す）。
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"

reject_args "$(basename "$0")" "$@"
require_cmd git
require_cmd grep
require_cmd mktemp
require_cmd rm

cd "${ROOT_DIR}"

# macOS 検証が必要なパス: フックスクリプト・lib.sh・lefthook 設定・ci.yml・本スクリプト・Makefile
hook_paths='^(scripts/|lefthook\.yml$|Makefile$|\.github/workflows/ci\.yml$)'

# 試験の本体の step（cargo test --workspace・node --test のブラウザ試験）が一切読まないパス。
# 2026-11-28 に git grep で、crates/・tools/・scripts/（hooks と skill の取得・棚卸しの検査を除く）・Cargo.toml・package.json・
# template-workshop/・testdata/ がこれらのパスを読まないことを確かめた（docs/・README.md は試験が読むので入れない）。
# 広げるときは同じ確認をし、根拠を本コメントに書く（AGENTS.md 観点 1 の「検査・ゲートの無効化」）。
SKIP_PATHS='^(\.agents/|\.claude/|skills-lock\.json$|CLAUDE\.md$|AGENTS\.md$)'
# SKIP_PATHS の中でも常に流すパス（Claude Code の hooks と設定。実行されるコードと権限の設定のため）
ALWAYS_PATHS='^\.claude/(hooks/|settings[^/]*\.json$)'

both='["ubuntu-latest","macos-latest"]'
os="${both}"
run="true"
reason="event"

tmp_dir="$(mktemp -d)"
trap 'rm -rf "${tmp_dir}"' EXIT
changed_file="${tmp_dir}/changed.txt"
raw_file="${tmp_dir}/raw.txt"

# decide_run: 変更の一覧（changed_file）から run と reason を決める。判定できなければ run=true のまま。
decide_run() {
  local rc
  if [ ! -s "${changed_file}" ]; then
    reason="empty"
    return 0
  fi
  # symlink（120000）と submodule（160000）の変更は、指す先が変わりうるため常に流す
  if ! git diff --raw --no-renames --no-abbrev --ignore-submodules=none HEAD^1 HEAD > "${raw_file}" 2>/dev/null; then
    reason="diff-failed"
    return 0
  fi
  rc=0
  grep -Eq '^:(120000|160000) |^:[0-7]{6} (120000|160000) ' "${raw_file}" || rc=$?
  case "${rc}" in
    0)
      reason="special-mode"
      return 0
      ;;
    1) ;;
    *)
      reason="grep-failed"
      return 0
      ;;
  esac
  rc=0
  grep -Eq "${ALWAYS_PATHS}" "${changed_file}" || rc=$?
  case "${rc}" in
    0)
      reason="always-run"
      return 0
      ;;
    1) ;;
    *)
      reason="grep-failed"
      return 0
      ;;
  esac
  # SKIP_PATHS に当たらない行が 1 つでもあれば流す。引用符つきで出る名前（非 ASCII 等）も当たらず、流す側になる
  rc=0
  grep -Evq "${SKIP_PATHS}" "${changed_file}" || rc=$?
  case "${rc}" in
    0) reason="code" ;;
    1)
      run="false"
      reason="skip-only"
      ;;
    *) reason="grep-failed" ;;
  esac
}

# is_pr_merge: HEAD が PR の merge commit（CI_SHA と一致・親が 2 つ・2 番目の親が CI_PR_HEAD_SHA）なら 0
is_pr_merge() {
  local head parents
  [ -n "${CI_SHA:-}" ] && [ -n "${CI_PR_HEAD_SHA:-}" ] || return 1
  head="$(git rev-parse --verify --quiet 'HEAD^{commit}')" || return 1
  [ "${head}" = "${CI_SHA}" ] || return 1
  # 出力は「HEAD 親1 親2 ...」。親がちょうど 2 つ（3 語）で、2 番目の親が PR の head であること
  parents="$(git rev-list --parents -n 1 HEAD)" || return 1
  # shellcheck disable=SC2086 # 空白区切りの SHA の列を位置引数に分ける（SHA は 16 進だけで、glob にならない）
  set -- ${parents}
  [ "$#" -eq 3 ] && [ "$3" = "${CI_PR_HEAD_SHA}" ]
}

if [ "${CI_EVENT_NAME:-}" != "pull_request" ]; then
  log "event=${CI_EVENT_NAME:-unknown}; running on all OSes"
elif ! is_pr_merge; then
  log "warn: HEAD is not the pull request merge commit (github.sha / head.sha mismatch); running on all OSes"
  reason="diff-failed"
elif git diff --name-only --no-renames --ignore-submodules=none HEAD^1 HEAD > "${changed_file}" 2>/dev/null; then
  if [ -s "${changed_file}" ]; then
    # grep の終了状態: 0 = 一致 / 1 = 不一致 / 2 以上 = エラー（エラーは macOS 含む側へ倒す）
    rc=0
    grep -Eq "${hook_paths}" "${changed_file}" || rc=$?
    if [ "${rc}" -eq 1 ]; then
      os='["ubuntu-latest"]'
    fi
  fi
  decide_run
else
  log "warn: git diff failed; running on all OSes"
  reason="diff-failed"
fi

log "test-hooks os=${os}"
log "run=${run} reason=${reason}"
if [ -n "${GITHUB_OUTPUT:-}" ]; then
  {
    echo "test-hooks-os=${os}"
    echo "run=${run}"
    echo "reason=${reason}"
  } >> "${GITHUB_OUTPUT}"
else
  echo "test-hooks-os=${os}"
  echo "run=${run}"
  echo "reason=${reason}"
fi
