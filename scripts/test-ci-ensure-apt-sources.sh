#!/usr/bin/env bash
# scripts/ci-ensure-apt-sources.sh 自体の回帰テスト（`make test-ci-ensure-apt-sources` と CI の check から呼ばれる）。
# mktemp -d の下に偽の ubuntu.sources・apt-mirrors.txt・os-release を置き、環境変数で差し替えて流す。/etc・apt・sudo・通信は使わない。
# 確かめること: 0 バイトのときだけ mirror の一覧と版の名前で書き直し、空でない・無いときは触らず、
# 空で mirror の一覧か版の名前が無いときは書かずに 1 で止まり、引数は 2 で拒否すること。
# 出力は TAP 風。終了コード: 0 = 全 pass / 1 = 失敗あり。
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"

reject_args "$(basename "$0")" "$@"
require_cmd mktemp
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "${TMP_DIR}"' EXIT

passed=0
failed=0
# check <名前> <コマンド...>: コマンドが 0 で終われば ok（set -e で途中終了しないよう if で受ける）
check() {
  local name="$1"
  shift
  if "$@"; then
    echo "ok - ${name}"
    passed=$((passed + 1))
  else
    echo "not ok - ${name}"
    failed=$((failed + 1))
  fi
}

# fresh <case>: 健全な前提（mirror の一覧・os-release）と、空の取得元を用意する
fresh() {
  c="${TMP_DIR}/$1"
  mkdir -p "${c}"
  : >"${c}/ubuntu.sources"
  echo "http://azure.archive.ubuntu.com/ubuntu/	priority:1" >"${c}/apt-mirrors.txt"
  printf 'NAME="Ubuntu"\nVERSION_CODENAME=resolute\n' >"${c}/os-release"
}
run() {
  APT_SOURCES_FILE="${c}/ubuntu.sources" APT_MIRRORS_FILE="${c}/apt-mirrors.txt" OS_RELEASE_FILE="${c}/os-release" \
    bash "${DIR}/ci-ensure-apt-sources.sh" "$@" >/dev/null 2>&1
}

fresh empty
rc=0; run || rc=$?
check "empty sources: exit 0" [ "${rc}" -eq 0 ]
want="Types: deb
URIs: mirror+file:${c}/apt-mirrors.txt
Suites: resolute resolute-updates resolute-backports resolute-security
Components: main restricted universe multiverse
Signed-By: /usr/share/keyrings/ubuntu-archive-keyring.gpg"
check "empty sources: rewritten with mirror list and codename" [ "$(cat "${c}/ubuntu.sources")" = "${want}" ]

fresh healthy
echo "Types: deb # stock" >"${c}/ubuntu.sources"
rc=0; run || rc=$?
check "non-empty sources: exit 0" [ "${rc}" -eq 0 ]
check "non-empty sources: left unchanged" [ "$(cat "${c}/ubuntu.sources")" = "Types: deb # stock" ]

fresh absent
rm "${c}/ubuntu.sources"
rc=0; run || rc=$?
check "absent sources: exit 0" [ "${rc}" -eq 0 ]
check "absent sources: not created" [ ! -e "${c}/ubuntu.sources" ]

fresh nomirror
rm "${c}/apt-mirrors.txt"
rc=0; run || rc=$?
check "empty sources without mirror list: exit 1" [ "${rc}" -eq 1 ]
check "empty sources without mirror list: not written" [ ! -s "${c}/ubuntu.sources" ]

fresh nocodename
echo 'NAME="Ubuntu"' >"${c}/os-release"
rc=0; run || rc=$?
check "empty sources without VERSION_CODENAME: exit 1" [ "${rc}" -eq 1 ]
check "empty sources without VERSION_CODENAME: not written" [ ! -s "${c}/ubuntu.sources" ]

fresh noosrelease
rm "${c}/os-release"
rc=0; run || rc=$?
check "empty sources without os-release: exit 1" [ "${rc}" -eq 1 ]
check "empty sources without os-release: not written" [ ! -s "${c}/ubuntu.sources" ]
# sed の終了コードは実装で違う（GNU は 2・BSD は 1）ため、理由の文が出ることでも確かめる
err="$(APT_SOURCES_FILE="${c}/ubuntu.sources" APT_MIRRORS_FILE="${c}/apt-mirrors.txt" OS_RELEASE_FILE="${c}/os-release" \
  bash "${DIR}/ci-ensure-apt-sources.sh" 2>&1 >/dev/null || true)"
check "empty sources without os-release: error names the file" grep -q "error: .*os-release is missing or unreadable" <<<"${err}"

fresh args
rc=0; run --bogus || rc=$?
check "unknown argument is a usage error (exit 2)" [ "${rc}" -eq 2 ]
check "unknown argument: not written" [ ! -s "${c}/ubuntu.sources" ]

echo "passed: ${passed}, failed: ${failed}"
[ "${failed}" -eq 0 ]
