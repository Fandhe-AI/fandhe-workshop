#!/usr/bin/env bash
# 雛形の ENGINE_REV の commit のエンジンを取り出し、fandhe-pack をビルドする共有の関数（source して使う）。
# 呼び出し元: check-template-engine.sh・build-template.sh。lib.sh を先に source しておくこと。

# template_engine_require_rev <template-dir>
# 前提: check-template-layout.sh が通っている（ENGINE_REV の形は D1 で確かめ済み）。commit が手元に無ければ R1 で exit 1
template_engine_require_rev() {
  local rev
  rev="$(cat "$1/ENGINE_REV")"
  if ! git -C "${ROOT_DIR}" cat-file -e "${rev}^{commit}" 2>/dev/null; then
    echo "error: $1/ENGINE_REV:R1 the commit is not in this repository (fetch it, or fix ENGINE_REV)" >&2
    exit 1
  fi
}

# template_engine_build <template-dir> <work-dir>
# - 前提: template_engine_require_rev が通っている
# - 結果: ENGINE_DIR（取り出したエンジンの root）と PACK_BIN（fandhe-pack の実行ファイル）を設定する
# - エラー: ビルドできなければ exit 2
template_engine_build() {
  local template="$1" work="$2" rev messages
  rev="$(cat "${template}/ENGINE_REV")"
  ENGINE_DIR="${work}/engine"
  mkdir "${ENGINE_DIR}"
  git -C "${ROOT_DIR}" archive --format=tar "${rev}" >"${work}/engine.tar"
  tar -xf "${work}/engine.tar" -C "${ENGINE_DIR}"

  log "building fandhe-pack at ${rev}"
  # 依存の再ビルドを避けるため、target は手元の既定と共有する。cargo は中身の違う同名の crate を区別する
  messages="$(cd "${ENGINE_DIR}" && CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-${ROOT_DIR}/target}" \
    cargo build --locked -p fandhe-workshop-pack --bin fandhe-pack --message-format=json-render-diagnostics)" || {
    echo "error: could not build fandhe-pack at ENGINE_REV" >&2
    exit 2
  }
  PACK_BIN="$(printf '%s\n' "${messages}" | jq -r 'select(.reason == "compiler-artifact" and .target.name == "fandhe-pack" and .executable != null) | .executable')"
  if [ -z "${PACK_BIN}" ] || [ "$(printf '%s\n' "${PACK_BIN}" | wc -l | tr -d ' ')" != "1" ] || [ ! -x "${PACK_BIN}" ]; then
    echo "error: could not resolve a single fandhe-pack executable from cargo output" >&2
    exit 2
  fi
}
