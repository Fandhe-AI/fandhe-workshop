#!/usr/bin/env bash
# 合成した大きな教材パックで `fandhe-pack validate`・`test` の時間を基点つきで測り、JSON を出す（TASK-426。AUTHOR-20）。
#
# 使い方: tools/measure/pack-check-time.sh（引数なし。make measure-pack-check-time から呼ばれる）
#   PACK_CHAPTERS（既定 200）: docs/examples/minimal-pack の章（2 Step）を複製する数。Step の数は 2 倍
#   PACK_RUNS（既定 5）: validate・test をそれぞれ流す回数
#
# 合成のパックは章・Step・開始点・通しの ID だけを変えた写しで、validate の診断 0 件（終了コードと最終行）・test の全件合格を前提にし、
# 測った件数が PACK_RUNS と等しいことも確かめる（崩れたら結果を出さずに失敗）。
# 時間はプロセス 1 回の壁時計（perl の Time::HiRes）。基準の時間は D-164 で未定のため判定しない。
# 様式は docs/measurement.md §4d。結果の JSON は標準出力に 1 つだけ、進行は標準エラーへ出す。
#
# 終了コード: 0 = 成功 / 1 = ビルド・合成・測定・基点の収集・検証の失敗（標準出力は空） / 2 = 誤用。
# 回帰テストは scripts/test-measure-result.sh の (j)（様式の組み立てと検証・件数・validate の最終行）。
set -euo pipefail
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../../scripts/lib.sh
source "${DIR}/../../scripts/lib.sh"
# shellcheck source=./lib.sh
source "${DIR}/lib.sh"

reject_args "$(basename "$0")" "$@"
require_cmd cargo
require_cmd jq
require_cmd git
require_cmd perl

CHAPTERS="${PACK_CHAPTERS:-200}"
RUNS="${PACK_RUNS:-5}"
case "${CHAPTERS}" in "" | *[!0-9]* | 0*) echo "error: PACK_CHAPTERS must be a positive integer" >&2; exit 2 ;; esac
case "${RUNS}" in "" | *[!0-9]* | 0*) echo "error: PACK_RUNS must be a positive integer" >&2; exit 2 ;; esac

COMMIT_JSON="$(measure_commit_json)" || {
  echo "error: cannot determine the baseline commit" >&2
  exit 1
}
DEVICE_JSON="$(measure_device_json)" || {
  echo "error: cannot determine the device" >&2
  exit 1
}

TMP="$(mktemp -d "${TMPDIR:-/tmp}/fandhe-measure.XXXXXX")"
trap 'rm -rf "${TMP}"' EXIT

# 基点（いまのコミットの release）と食い違わないよう、外から実行ファイルを受けず毎回ビルドする。
# 位置は cargo の出力から取る（build.target-dir にも追従。scripts/build-pack-bin.sh と同じ方式）。
log "building fandhe-pack (release)"
if ! (cd "${ROOT_DIR}" && cargo build --release --locked -p fandhe-workshop-pack --bin fandhe-pack \
  --message-format=json-render-diagnostics) >"${TMP}/build.json" 2>"${TMP}/build.log"; then
  tail -n 40 "${TMP}/build.log" >&2
  echo "error: build failed" >&2
  exit 1
fi
BIN="$(jq -r 'select(.reason == "compiler-artifact" and .target.name == "fandhe-pack" and .executable != null)
  | .executable' "${TMP}/build.json")"
if [ -z "${BIN}" ] || [ "$(printf '%s\n' "${BIN}" | wc -l | tr -d ' ')" != "1" ]; then
  echo "error: could not resolve a single fandhe-pack executable from cargo output" >&2
  exit 1
fi
[ -x "${BIN}" ] || { echo "error: not executable: ${BIN}" >&2; exit 1; }

# 合成: 元の章を c-0002〜に複製し、通しを章ごとに足す。誤入力（error_inputs）は元の 1 組だけ残す。
SRC="${ROOT_DIR}/docs/examples/minimal-pack"
PACK="${TMP}/pack"
cp -R "${SRC}" "${PACK}"
CH="${PACK}/chapters/c-mini"
PT="${PACK}/tests/playthrough.yaml"
sed -n '/^playthroughs:/,/^error_inputs:/p' "${PT}" | sed '$d' >"${TMP}/pt.yaml"
sed -n '/^error_inputs:/,$p' "${PT}" >"${TMP}/err.yaml"
sed '1d' "${TMP}/pt.yaml" >"${TMP}/pt-body.yaml"
i=2
while [ "${i}" -le "${CHAPTERS}" ]; do
  n="$(printf '%04d' "${i}")"
  mkdir "${PACK}/chapters/c-${n}"
  cp "${CH}/st-hello.md" "${PACK}/chapters/c-${n}/"
  sed -e "s/^id: c-mini\$/id: c-${n}/" -e "s/id: s1\$/id: s${n}/" -e 's/st-hello\.md/BODY.md/g' \
    -e "s/st-hello/st-hello-${n}/g" -e "s/st-swap/st-swap-${n}/g" -e 's/BODY\.md/st-hello.md/g' \
    "${CH}/chapter.yaml" >"${PACK}/chapters/c-${n}/chapter.yaml"
  sed -e "s/pt-main/pt-${n}/" -e "s/start: s1\$/start: s${n}/" "${TMP}/pt-body.yaml" >>"${TMP}/pt.yaml"
  i=$((i + 1))
done
cat "${TMP}/pt.yaml" "${TMP}/err.yaml" >"${PT}"

# 内容のハッシュ: 相対パスの昇順に「パスの行 + 本文」を連ねた SHA-256。
(cd "${PACK}" && find . -type f -print0 | LC_ALL=C sort -z | while IFS= read -r -d '' f; do
  printf '%s\n' "${f}"
  cat "${f}"
done) >"${TMP}/content"
CONTENT_SHA="$(_measure_sha256 "${TMP}/content")" || { echo "error: cannot hash the pack" >&2; exit 1; }
PACK_JSON="$(jq -n --arg src "docs/examples/minimal-pack" --argjson ch "${CHAPTERS}" --arg sha "${CONTENT_SHA}" \
  '{source: $src, chapters: $ch, steps: ($ch * 2), content_sha256: $sha}')"

# time_once <subcommand>: 1 回流して経過のマイクロ秒を <subcommand>.us へ追記する。0 以外で終われば失敗。
time_once() {
  # 経過は第 1 引数のファイルへ追記し、fandhe-pack の出力は .out へ受ける（計測の値と混ぜない）。
  if ! perl -MTime::HiRes=time -e '
    my $f = shift; my $t = time; system(@ARGV) == 0 or exit 1;
    open(my $h, ">>", $f) or exit 1; printf $h "%d\n", (time - $t) * 1e6;
  ' -- "${TMP}/$1.us" "${BIN}" "$1" "${PACK}" >"${TMP}/$1.out" 2>&1 </dev/null; then
    tail -n 20 "${TMP}/$1.out" >&2
    echo "error: fandhe-pack $1 failed" >&2
    return 1
  fi
}

log "measuring ${CHAPTERS} chapters x ${RUNS} runs"
: >"${TMP}/validate.us"
: >"${TMP}/test.us"
r=0
while [ "${r}" -lt "${RUNS}" ]; do
  time_once validate || exit 1
  if ! measure_pack_check_validate_ok "${TMP}/validate.out"; then
    tail -n 5 "${TMP}/validate.out" >&2
    echo "error: fandhe-pack validate did not report zero diagnostics" >&2
    exit 1
  fi
  time_once test || exit 1
  # 通しが全 Step に入っていなければ、合成が崩れて一部しか測っていない。
  if ! grep -q "実体: $((CHAPTERS * 2))/$((CHAPTERS * 2))" "${TMP}/test.out"; then
    tail -n 5 "${TMP}/test.out" >&2
    echo "error: the synthetic playthroughs do not cover every step" >&2
    exit 1
  fi
  r=$((r + 1))
done
RUNS_JSON="$(jq -n --rawfile v "${TMP}/validate.us" --rawfile t "${TMP}/test.us" \
  '{validate_us: ($v | split("\n") | map(select(length > 0) | tonumber)),
    test_us: ($t | split("\n") | map(select(length > 0) | tonumber))}')"

measure_assert_commit_unchanged "${COMMIT_JSON}" || exit 1

measure_pack_check_result_json "${COMMIT_JSON}" "${DEVICE_JSON}" "${PACK_JSON}" "${RUNS_JSON}" "${RUNS}" >"${TMP}/result.json" || exit 1
measure_emit_pack_check "${TMP}/result.json"
