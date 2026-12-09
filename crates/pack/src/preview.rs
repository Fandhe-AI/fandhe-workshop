//! `fandhe-pack preview` の関門（AUTHOR-22・AUTHOR-2、TASK-429 1/3）。
//!
//! 呼び出し元は `cli::run_preview`。教材パックを配る前に、読み込み → 静的検査（`validate`）→ `compile` の順に
//! 通し、どこかの層に診断が 1 件でもあれば `Gate::Unreadable` か `Gate::Diagnosed` で返す。配る側（TASK-429 2/3）は
//! `Gate::Ready` のときだけ待ち受けを開く構造にし、診断のある教材パックを配らない（fail-closed）。
//!
//! 層は空でない最初の層で止める。`validate` と `compile` は一部の検査が重複するため、両方を無条件に流すと
//! 二重に報告される。教材テスト（`tests/playthrough.yaml`）は `test` の持ち分で、関門には入れない。
//! ファイルシステムに触れるのは `source::load` だけで、何も作らない。
//!
//! 配信（TASK-429 2/3）の材料もここに置く。エンジンの配信物は cargo の feature `embed-web` が立っているビルドでだけ
//! `include_bytes!` で実行ファイルへ同梱し（`EMBEDDED_WEB`）、立っていないビルドは `None` にして配らない。
//! 作成者の端末に Rust も Node も無くても URL を出せるようにするため、配信物は実行時に探さず、ビルド時に固定する。

use std::path::Path;

use crate::cli_contract::PackSummary;
use crate::compile::{compile_loaded, diag, CompileError, CompileOptions};
use crate::diag::{DiagCode, Diagnostic};
use crate::source::{self, LoadedPack};
use crate::validate;

/// 同梱するエンジンの配信物 1 ファイル。`path` は配信物の根からの相対パス（`/` 区切り）。
#[derive(Debug, Clone, Copy)]
pub struct Asset {
    /// 配信物の根からの相対パス。
    pub path: &'static str,
    /// ファイルの中身。
    pub body: &'static [u8],
}

/// 同梱の元（`scripts/build-pack-preview.sh` が作る `dist/web-embed/`）の 1 ファイルを `include_bytes!` で取り込む。
/// ファイルが無いと feature つきのビルドがコンパイルの誤りで止まる（fail-closed）。
#[cfg(feature = "embed-web")]
macro_rules! embed {
    ($name:literal) => {
        Asset {
            path: $name,
            body: include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../dist/web-embed/",
                $name
            )),
        }
    };
}

/// 同梱したエンジンの配信物。`ir/main.json` は含めない（関門の IR を実行時に配る）。
/// 一覧は `scripts/check-no-egress.sh` の `DIST_FILES` と同じ。
#[cfg(feature = "embed-web")]
pub const EMBEDDED_WEB: Option<&[Asset]> = Some(&[
    embed!("index.html"),
    embed!("app.js"),
    embed!("app.css"),
    embed!("fonts/OFL.txt"),
    embed!("fonts/ZenKakuGothicNew-Black.ttf"),
    embed!("icon.svg"),
    embed!("wasm/fandhe_workshop_web.js"),
    embed!("wasm/fandhe_workshop_web_bg.wasm"),
]);

/// 同梱していないビルド（既定）。`preview` は何も配らず、理由つきの誤りで終わる。
#[cfg(not(feature = "embed-web"))]
pub const EMBEDDED_WEB: Option<&[Asset]> = None;

/// 同梱の無いビルドで `preview` が誤りの行の次に書く案内（#2561）。ソースからの既定のビルドは同梱を持たないため、
/// 作成者が次にすること（配布物を使う・同梱つきのビルドを作る）を 1 行で示す。ビルドの前提（wasm-bindgen CLI の版など）は
/// 長くなるので文書に任せ、ここでは文書の節を指す。
pub const NOT_BUNDLED_HINT: &str = concat!(
    "hint: use the distributed fandhe-pack (docs/cli-guide.md 2.1), ",
    "or build one with `make build-pack-preview` (docs/cli-guide.md 2.3)",
);

/// 関門の結果。
#[derive(Debug)]
pub enum Gate {
    /// 読み込めなかった。診断は読み込み層のもの。
    Unreadable(Vec<Diagnostic>),
    /// 読み込めたが、`validate` か `compile` に診断がある。配ってはならない。
    Diagnosed {
        /// 最初に診断が出た層の診断。
        diags: Vec<Diagnostic>,
        /// 最終行に出す教材パックの要約。
        summary: PackSummary,
    },
    /// 診断 0 件。`ir` は `fandhe-pack compile <pack-dir>` の出力とバイト単位で同じ。
    Ready {
        /// 配る IR のバイト列。
        ir: Vec<u8>,
        /// 教材パックの要約。
        summary: PackSummary,
    },
}

/// ディレクトリの教材パックを関門に通す。
pub fn gate(dir: &Path) -> Gate {
    match source::load(dir) {
        Err(diags) => Gate::Unreadable(diags),
        Ok(pack) => gate_loaded(&pack),
    }
}

/// 読み込み済みの教材パックを関門に通す（`validate` → `compile`）。
pub fn gate_loaded(pack: &LoadedPack) -> Gate {
    let summary = PackSummary::of(pack);
    let diags = validate::validate(pack);
    if !diags.is_empty() {
        return Gate::Diagnosed { diags, summary };
    }
    match compile_loaded(pack, &CompileOptions::default()) {
        Ok(ir) => Gate::Ready { ir, summary },
        // 診断が空の失敗は成功にしない。
        Err(CompileError::Diagnostics(diags)) if !diags.is_empty() => {
            Gate::Diagnosed { diags, summary }
        }
        // 章を選ばない呼び出しでは起きない。起きても配らない。
        Err(_) => Gate::Diagnosed {
            diags: vec![diag(
                &pack.workshop_file,
                "pack",
                DiagCode::Structure,
                "unexpected compile failure",
            )],
            summary,
        },
    }
}
