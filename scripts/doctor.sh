#!/usr/bin/env bash
# 開発環境の診断のみを行う。導入・更新・修復は一切しない。
# 必須ツールが欠けていれば非 0 で終了し、次の行動は呼び出し元（人・`make doctor`）が決める。
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"

reject_args "$(basename "$0")" "$@"

status=0

# check_tool <required|optional> <name> <version-command...>
# PATH 上にあるだけでなく、版コマンドが実際に成功するかで判定する
# （rustup のシムは、rust-toolchain.toml が選ぶ toolchain が未導入だと PATH 上にあっても失敗するため）。
check_tool() {
  local level="$1" name="$2" out
  shift 2
  if ! command -v "${name}" >/dev/null 2>&1; then
    if [ "${level}" = "required" ]; then
      echo "miss ${name}: not found on PATH (required)"
      status=1
    else
      echo "skip ${name}: not found on PATH (optional)"
    fi
  elif out="$("$@" 2>&1)"; then
    echo "ok   ${name}: $(printf '%s\n' "${out}" | head -n1)"
  elif [ "${level}" = "required" ]; then
    echo "miss ${name}: found on PATH but not runnable (required; the stable toolchain may be missing. run \`rustup toolchain install stable\` then \`rustup toolchain install\`)"
    status=1
  else
    echo "skip ${name}: found on PATH but not runnable (optional)"
  fi
}

# rust-toolchain.toml があると、cargo・rustc などの呼び出しが rustup 経由で指定の toolchain（stable）の
# 自動導入を起動し得る。診断は何も導入しないため、Rust 系コマンドを呼ぶ前に全体で無効にする。
export RUSTUP_AUTO_INSTALL=0

# rustup は cwd から rust-toolchain.toml を探して toolchain を選ぶ。リポジトリ外から実行されても
# rust-toolchain.toml が選ぶ toolchain を診断するため、Rust 系コマンドを呼ぶ前にルートへ移る（以降の検査はルート基準）。
cd "${ROOT_DIR}"

echo "environment diagnosis for ${ROOT_DIR} (read-only, no changes made)"
check_tool required git git --version
check_tool required make make --version
check_tool required lefthook lefthook version
check_tool required editorconfig-checker editorconfig-checker --version
check_tool required shellcheck sh -c 'shellcheck --version | grep "^version:"'
check_tool required cargo cargo --version
check_tool required rustfmt rustfmt --version
check_tool required cargo-clippy cargo-clippy --version
check_tool required jq jq --version
check_tool optional direnv direnv version
check_tool optional npx npx --version

# 固定した版との照合（期待値は docs/toolchain.md の表。値の転記はしない）。
TOOLCHAIN_DOC="${ROOT_DIR}/docs/toolchain.md"
if ! want_rust="$(toolchain_value "${TOOLCHAIN_DOC}" rust)" ||
  ! want_target="$(toolchain_value "${TOOLCHAIN_DOC}" rust-target)" ||
  ! want_wb="$(toolchain_value "${TOOLCHAIN_DOC}" wasm-bindgen)" ||
  ! want_node="$(toolchain_value "${TOOLCHAIN_DOC}" node)"; then
  echo "miss docs/toolchain.md: cannot read the pinned versions table (required)"
  status=1
else
  # Rust は版を固定せず stable に追従する（docs/toolchain.md の rust は channel 名）。rustup が選ぶ toolchain の名前が
  # `<channel>-` で始まり、PATH 上の rustc が rustup の `<channel>` の rustc と同じ版か（rustup 以外の rustc が
  # 先に見えていないか）を見る（scripts/ci-rust-toolchain.sh と同じ照合）。最新の stable かどうかは通信が要るため
  # 見ない（更新は `rustup toolchain install stable`）。
  # 失敗しても診断を続けるため、取得の失敗は空として扱う（下の分岐が miss にする）。
  have_rust="$(rustc --version 2>/dev/null | awk '{ print $2 }' || true)"
  if command -v rustup >/dev/null 2>&1; then
    active="$(rustup show active-toolchain 2>/dev/null | awk 'NR == 1 { print $1 }' || true)"
    path_rustc="$(rustc --version 2>/dev/null || true)"
    channel_rustc="$(rustup run "${want_rust}" rustc --version 2>/dev/null || true)"
    case "${active}" in
      "${want_rust}"-*)
        if [ -n "${path_rustc}" ] && [ "${path_rustc}" = "${channel_rustc}" ]; then
          echo "ok   rustc ${have_rust}: ${active} (docs/toolchain.md channel ${want_rust})"
        elif [ -z "${channel_rustc}" ]; then
          # 自動導入を止めているため、stable が未導入だと rustup run も PATH の rustc も失敗する。
          echo "miss rustc: cannot run rustc of the ${want_rust} toolchain via rustup (run \`rustup toolchain install ${want_rust}\` then \`rustup toolchain install\`)"
          status=1
        else
          echo "miss rustc: PATH has '${path_rustc:-none}' but rustup ${want_rust} is '${channel_rustc:-none}' (put rustup's shims first on PATH)"
          status=1
        fi
        ;;
      *)
        echo "miss rustc: '${active:-none}' active, docs/toolchain.md says channel ${want_rust} (run \`rustup toolchain install ${want_rust}\` then \`rustup toolchain install\`)"
        status=1
        ;;
    esac
  elif [ -n "${have_rust}" ]; then
    echo "warn rustc ${have_rust}: rustup not found, cannot confirm the ${want_rust} channel (docs/toolchain.md)"
  else
    echo "miss rustc: not runnable (required)"
    status=1
  fi

  # rustup の有無に依らず、有効な toolchain の sysroot にターゲットの標準ライブラリがあるかで判定する
  # （Homebrew の rust など rustup が無い環境でも、make lint が要る wasm32 の欠落を検出するため）。
  sysroot="$(rustc --print sysroot 2>/dev/null || true)"
  if [ -n "${sysroot}" ] && [ -d "${sysroot}/lib/rustlib/${want_target}" ]; then
    echo "ok   ${want_target}: installed"
  else
    echo "miss ${want_target}: not installed (required; \`make lint\` needs it. run \`rustup toolchain install\`)"
    status=1
  fi

  if command -v wasm-bindgen >/dev/null 2>&1; then
    have_wb="$(wasm-bindgen --version 2>/dev/null | awk '{ print $2 }' || true)"
    if [ "${have_wb}" = "${want_wb}" ]; then
      echo "ok   wasm-bindgen ${want_wb}: matches docs/toolchain.md"
    else
      echo "warn wasm-bindgen: '${have_wb:-unknown}' installed, docs/toolchain.md pins ${want_wb} (optional until the web build)"
    fi
  else
    echo "skip wasm-bindgen: not found on PATH (optional until the web build)"
  fi

  if command -v node >/dev/null 2>&1; then
    have_node="$(node --version 2>/dev/null || true)"
    node_major="${have_node#v}"
    node_major="${node_major%%.*}"
    # node の範囲（>=24 <25）の下限の major だけを見て、24 系かを確かめる
    want_major="${want_node#>=}"
    want_major="${want_major%% *}"
    if [ "${node_major}" = "${want_major}" ]; then
      echo "ok   node ${have_node}: within ${want_node}"
    else
      echo "warn node: '${have_node:-unknown}' installed, docs/toolchain.md pins ${want_node} (optional; browser tests)"
    fi
  fi
fi

if [ -f "${ROOT_DIR}/.env" ]; then
  echo "ok   .env: present (values are not displayed)"
else
  echo "note .env: not found; \`make setup\` copies .env.example to .env"
fi

if [ "${status}" -ne 0 ]; then
  echo "one or more required tools are missing; see README.md \"必要なツール\" for install instructions" >&2
fi

exit "${status}"
