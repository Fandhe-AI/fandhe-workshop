#!/usr/bin/env bash
# Rust の試験の分割（scripts/test.sh の FANDHE_TEST_PART・FANDHE_TEST_LIST_PARTS）と、分割の結果のまとめ
# （scripts/merge-rust-test-parts.sh）の回帰テスト（`make test-rust-test-parts` と CI の check ジョブから呼ばれる）。
#
# 確かめること:
#   - test.sh の組の一覧が core・others の順で、不明な組・不正な FANDHE_TEST_LIST_PARTS・引数を終了コード 2 で拒否する
#   - cargo の代わりの見本（PATH の先頭に置く）で、core の組は -p fandhe-workshop-core だけ、others の組は workspace の
#     crate のうち core 以外のすべて（workspace の外の package は入らない）を -p で渡し、3 行の見出しを書く。
#     分けないときは従来どおり --workspace。cargo metadata の失敗・core が workspace に無いときは 2 で止まる
#   - merge-rust-test-parts.sh が、正しい組の結果を組の順にまとめ、組の欠け・重なり・不明な組・見出しの欠け・
#     ログの欠け・crate の重なり・和の不足・members の食い違い・Doc-tests の crate と見出しの食い違い・
#     ok でない test result・test result の無いログを
#     終了コード 1 で、引数の誤り・ディレクトリでない入力を 2 で拒否する
# 範囲外: 本物の cargo test は流さない（CI の rust-test-part が流す）。限界: 見本の cargo は引数を記録するだけで、
#   cargo が -p の組み合わせをどう解決するかは確かめない。
# ビルドを使わない。本 repo の作業ツリーは変えない。出力は TAP 風。終了コード: 0 = 全 pass / 1 = 失敗あり / 2 = 誤用（引数あり）。
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"

reject_args "$(basename "$0")" "$@"
for cmd in awk cat chmod env grep jq mkdir mktemp rm sed tr; do
  require_cmd "${cmd}"
done

TEST_SH="${DIR}/test.sh"
MERGE="${DIR}/merge-rust-test-parts.sh"
TMP="$(mktemp -d "${TMPDIR:-/tmp}/fandhe-test-rust-parts.XXXXXX")"
trap 'rm -rf "${TMP}"' EXIT

passed=0
failed=0
n=0
ok() {
  n=$((n + 1))
  passed=$((passed + 1))
  echo "ok ${n} - $1"
}
not_ok() {
  n=$((n + 1))
  failed=$((failed + 1))
  echo "not ok ${n} - $1"
}

# expect_rc <期待の終了コード> <説明> <コマンド...>: 終了コードを比べる。出力は ${TMP}/out・${TMP}/err に残す。
expect_rc() {
  local want="$1" desc="$2" rc=0
  shift 2
  "$@" >"${TMP}/out" 2>"${TMP}/err" || rc=$?
  if [ "${rc}" = "${want}" ]; then
    ok "${desc} (exit ${rc})"
  else
    not_ok "${desc} (want exit ${want}, got ${rc})"
    sed 's/^/# /' "${TMP}/err"
  fi
}

# --- test.sh の組の一覧と誤用 ---
expect_rc 0 "list parts" env FANDHE_TEST_LIST_PARTS=1 "${TEST_SH}"
if [ "$(cat "${TMP}/out")" = "$(printf 'core\nothers')" ]; then ok "parts are core then others"; else not_ok "parts are core then others"; fi
expect_rc 2 "unknown FANDHE_TEST_LIST_PARTS value" env FANDHE_TEST_LIST_PARTS=yes "${TEST_SH}"
expect_rc 2 "test.sh rejects arguments" "${TEST_SH}" extra

# --- cargo の代わりの見本 ---
STUB="${TMP}/stub"
mkdir -p "${STUB}"
cat >"${STUB}/cargo" <<'EOF'
#!/usr/bin/env bash
# 回帰テスト用の cargo の見本。metadata は STUB_METADATA の中身を返し、test は引数を STUB_ARGS に書く。
set -euo pipefail
case "${1:-}" in
  metadata)
    [ "${STUB_METADATA_FAIL:-}" = "1" ] && exit 101
    cat "${STUB_METADATA}"
    ;;
  test)
    printf '%s\n' "$*" >"${STUB_ARGS}"
    ;;
  *) exit 99 ;;
esac
EOF
chmod 755 "${STUB}/cargo"
META="${TMP}/metadata.json"
cat >"${META}" <<'EOF'
{"workspace_members":["c1","c2","c3","c4"],
  "packages":[{"id":"c3","name":"fandhe-workshop-pack"},{"id":"c1","name":"fandhe-workshop-contract"},
    {"id":"c4","name":"fandhe-workshop-web"},{"id":"c2","name":"fandhe-workshop-core"},{"id":"x1","name":"outside-dep"}]}
EOF
META_NO_CORE="${TMP}/metadata-no-core.json"
cat >"${META_NO_CORE}" <<'EOF'
{"workspace_members":["c1"],"packages":[{"id":"c1","name":"fandhe-workshop-contract"}]}
EOF
run_stub() {
  env PATH="${STUB}:${PATH}" STUB_METADATA="${META}" STUB_ARGS="${TMP}/args" "$@"
}

rm -f "${TMP}/args"
expect_rc 0 "unsplit run" run_stub env FANDHE_TEST_PART= "${TEST_SH}"
if [ "$(cat "${TMP}/args" 2>/dev/null)" = "test --locked --workspace" ]; then ok "unsplit run passes --workspace"; else not_ok "unsplit run passes --workspace"; fi

rm -f "${TMP}/args"
expect_rc 0 "core part" run_stub env FANDHE_TEST_PART=core "${TEST_SH}"
if [ "$(cat "${TMP}/args" 2>/dev/null)" = "test --locked -p fandhe-workshop-core" ]; then ok "core part passes only core"; else not_ok "core part passes only core"; fi
if grep -qxF "# rust test part: core" "${TMP}/out" &&
  grep -qxF "# rust test members: fandhe-workshop-contract fandhe-workshop-core fandhe-workshop-pack fandhe-workshop-web" "${TMP}/out" &&
  grep -qxF "# rust test packages: fandhe-workshop-core" "${TMP}/out"; then
  ok "core part writes the three header lines"
else
  not_ok "core part writes the three header lines"
fi

rm -f "${TMP}/args"
expect_rc 0 "others part" run_stub env FANDHE_TEST_PART=others "${TEST_SH}"
if [ "$(cat "${TMP}/args" 2>/dev/null)" = "test --locked -p fandhe-workshop-contract -p fandhe-workshop-pack -p fandhe-workshop-web" ]; then
  ok "others part passes every member except core (no outside package)"
else
  not_ok "others part passes every member except core (no outside package)"
fi
if grep -qxF "# rust test packages: fandhe-workshop-contract fandhe-workshop-pack fandhe-workshop-web" "${TMP}/out"; then
  ok "others part header lists its packages"
else
  not_ok "others part header lists its packages"
fi

expect_rc 2 "unknown part" run_stub env FANDHE_TEST_PART=web "${TEST_SH}"
expect_rc 2 "two part names in one value" run_stub env "FANDHE_TEST_PART=core others" "${TEST_SH}"
expect_rc 2 "part name with surrounding spaces" run_stub env "FANDHE_TEST_PART= core " "${TEST_SH}"
expect_rc 2 "cargo metadata failure" run_stub env STUB_METADATA_FAIL=1 FANDHE_TEST_PART=core "${TEST_SH}"
expect_rc 2 "core missing from the workspace" env PATH="${STUB}:${PATH}" STUB_METADATA="${META_NO_CORE}" STUB_ARGS="${TMP}/args" FANDHE_TEST_PART=others "${TEST_SH}"

# --- merge-rust-test-parts.sh ---
MEMBERS="fandhe-workshop-contract fandhe-workshop-core fandhe-workshop-pack fandhe-workshop-web"
ESC="$(printf '\033')"
# write_part <dir> <part> <members> <packages> <test result の行の中身>: 組の結果のディレクトリを作る（色つきの行を含む）。
# Doc-tests の行は packages の crate ごとに書く。呼び出し側が doc_crates を設定すれば、その crate で書く（食い違いの見本）。
write_part() {
  local d="$1" part="$2" members="$3" packages="$4" result="$5"
  mkdir -p "${d}"
  {
    echo "# rust test part: ${part}"
    echo "# rust test members: ${members}"
    echo "# rust test packages: ${packages}"
    echo "     Running tests/${part}_a.rs (target/debug/deps/${part}_a-0123456789abcdef)"
    echo "test result: ${result}. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s"
    for pkg in ${doc_crates:-${packages}}; do
      echo "   Doc-tests $(printf '%s' "${pkg}" | tr '-' '_')"
      echo "test result: ${result}. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s"
    done
  } >"${d}/rust-test.log"
}
OK_RESULT="${ESC}[32mok${ESC}[0m"
good_set() {
  local root="$1"
  write_part "${root}/rust-test-part-core" core "${MEMBERS}" "fandhe-workshop-core" "${OK_RESULT}"
  write_part "${root}/rust-test-part-others" others "${MEMBERS}" "fandhe-workshop-contract fandhe-workshop-pack fandhe-workshop-web" "${OK_RESULT}"
}

C="${TMP}/m-ok"
good_set "${C}"
expect_rc 0 "merge of complete parts" "${MERGE}" "${C}" "${TMP}/merged.log"
if [ "$(grep '^# rust test part: ' "${TMP}/merged.log" | sed 's/^# rust test part: //' | tr '\n' ' ')" = "core others " ]; then
  ok "merged log keeps the part order"
else
  not_ok "merged log keeps the part order"
fi

C="${TMP}/m-missing"
good_set "${C}"
rm -rf "${C}/rust-test-part-others"
expect_rc 1 "missing part" "${MERGE}" "${C}" "${TMP}/x.log"

C="${TMP}/m-dup"
good_set "${C}"
write_part "${C}/rust-test-part-core-again" core "${MEMBERS}" "fandhe-workshop-core" "${OK_RESULT}"
expect_rc 1 "same part twice" "${MERGE}" "${C}" "${TMP}/x.log"

C="${TMP}/m-unknown"
good_set "${C}"
write_part "${C}/rust-test-part-extra" extra "${MEMBERS}" "fandhe-workshop-web" "${OK_RESULT}"
expect_rc 1 "unknown part" "${MERGE}" "${C}" "${TMP}/x.log"

C="${TMP}/m-overlap"
good_set "${C}"
write_part "${C}/rust-test-part-others" others "${MEMBERS}" "fandhe-workshop-core fandhe-workshop-contract fandhe-workshop-pack fandhe-workshop-web" "${OK_RESULT}"
expect_rc 1 "package in two parts" "${MERGE}" "${C}" "${TMP}/x.log"

C="${TMP}/m-gap"
good_set "${C}"
write_part "${C}/rust-test-part-others" others "${MEMBERS}" "fandhe-workshop-contract fandhe-workshop-pack" "${OK_RESULT}"
expect_rc 1 "member in no part" "${MERGE}" "${C}" "${TMP}/x.log"

C="${TMP}/m-members"
good_set "${C}"
write_part "${C}/rust-test-part-others" others "fandhe-workshop-contract fandhe-workshop-core fandhe-workshop-pack" "fandhe-workshop-contract fandhe-workshop-pack" "${OK_RESULT}"
expect_rc 1 "members differ between parts" "${MERGE}" "${C}" "${TMP}/x.log"

C="${TMP}/m-doc"
good_set "${C}"
doc_crates="fandhe-workshop-contract fandhe-workshop-pack" write_part "${C}/rust-test-part-others" others "${MEMBERS}" "fandhe-workshop-contract fandhe-workshop-pack fandhe-workshop-web" "${OK_RESULT}"
expect_rc 1 "crates that ran differ from the declared packages" "${MERGE}" "${C}" "${TMP}/x.log"

C="${TMP}/m-failed"
good_set "${C}"
write_part "${C}/rust-test-part-core" core "${MEMBERS}" "fandhe-workshop-core" "${ESC}[31mFAILED${ESC}[0m"
expect_rc 1 "failed test result" "${MERGE}" "${C}" "${TMP}/x.log"

C="${TMP}/m-noresult"
good_set "${C}"
sed '/^test result: /d' "${C}/rust-test-part-core/rust-test.log" >"${TMP}/nr.log"
cat "${TMP}/nr.log" >"${C}/rust-test-part-core/rust-test.log"
expect_rc 1 "log without test result lines" "${MERGE}" "${C}" "${TMP}/x.log"

C="${TMP}/m-noheader"
good_set "${C}"
sed '/^# rust test packages: /d' "${C}/rust-test-part-core/rust-test.log" >"${TMP}/nh.log"
cat "${TMP}/nh.log" >"${C}/rust-test-part-core/rust-test.log"
expect_rc 1 "missing header line" "${MERGE}" "${C}" "${TMP}/x.log"

C="${TMP}/m-nolog"
good_set "${C}"
rm -f "${C}/rust-test-part-others/rust-test.log"
expect_rc 1 "missing rust-test.log" "${MERGE}" "${C}" "${TMP}/x.log"

mkdir -p "${TMP}/m-empty"
expect_rc 1 "no part results" "${MERGE}" "${TMP}/m-empty" "${TMP}/x.log"
expect_rc 2 "merge with one argument" "${MERGE}" "${TMP}/m-ok"
expect_rc 2 "merge with a non-directory" "${MERGE}" "${TMP}/merged.log" "${TMP}/x.log"

echo "1..${n}"
echo "# passed=${passed} failed=${failed}"
[ "${failed}" -eq 0 ]
