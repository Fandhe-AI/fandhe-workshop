//! ブラウザ試験が mount するホストの開始状態（試験の設定 `test-hooks` だけ。TASK-347 2/2）。
//!
//! 呼び出し元は `host::EngineHost::for_mount` だけである。`lib.rs` が feature `test-hooks` の背後でだけ
//! 組み込むため、配信する設定の wasm には入らない（`tools/check-delivery.sh` が教材の文字列の不在を確かめる）。
//!
//! 開始（`Control::Begin`）はまだ core が実装していないため、契約の試料（`event-sequence.json`）が持つ
//! 開始直後の状態から始める。状態からの `Session` の再構築は、表示層で他に許されない操作（`tests/no_progress.rs`）で、
//! このファイルの 1 箇所だけを例外にしている。教材と状態は埋め込みの試験データで、外から入らない。
//! 確認が `answer` の教材への差し替え（`answer_session`）は、`load-fixture:answer` の合図で使う（TASK-445 2/2）。
//! 複数の種類のビューを宣言する教材（`views_session`）は `load-fixture:views` で使う（TASK-470 2/2）。
//! 入力方式が `ui_action` の Step を持つ教材（`ui_action_session`）は `load-fixture:ui-action` で使う（TASK-450 1/3）。
//! 履歴ファイルの読み込みの試験（TASK-330 2/2）が使う開ける包み（`loadable_envelope`）もここで作る。
//! 再読み込みの一致のブラウザ試験（TASK-319 3/3）は、起動の前に 8 Step の教材（`reload_points_session`）を選ぶ。
//! 入力欄なしの教材（`?fixture=no-input`。`pack.profile.input_field: hidden`）も起動の前に選ぶ（TASK-450 2/3）。
//! 章をまたいで 20 Step を 1 つのページで通す教材（`?fixture=ch0-3`。先頭は `starts[0]` の節点）も起動の前に選ぶ（TASK-450 3/3）。
//! 遷移の上限（SAFE-23）の試験は、巡回する IR 4 本（`cycle_session`）と巡回しない長い連鎖（`chain_session`）を `load-fixture:cycle-*`・`load-fixture:chain-*` で使う（TASK-160 1/3）。
//! 旧いエンジンが読めない未来の IR（`?fixture=future-ir-format`・`?fixture=future-ir-field`。既定の教材から作り、`pack.id` は同じ）は、
//! 起動の前に選ぶと `mount_refusal` が理由を返し、ホストは通知だけを描く（VER-13。TASK-181 2/2）。
//! 同じ教材の別の章（`pack.id` が同じで開始点だけが違う IR 2 本。`?fixture=chapter-a`・`?fixture=chapter-b`）も起動の前に選ぶ。
//! 章ごとの保存先の鍵で別の章の履歴が混ざらないことの試験が使う（SAVE-14・DLV-8。TASK-326 1/2）。
//! 章 A の `pack.version`・題名を変えた変種（`?fixture=chapter-a-next`）は、版・内容が変わっても鍵が変わらないことの試験が使う（SAVE-14。TASK-326 2/2）。
//! 20 Step の通しの教材に章の開始点 10 件を持たせた変種（`?fixture=ch0-3-links`）は、直接リンクと再読み込みの試験が使う（DLV-7。TASK-110 1/2）。
//! 20 Step の通しの ST-2.6 に「直す」の候補と表示名を宣言した変種（`?fixture=ch0-3-revise`）は、誤った候補を含むボタンが表示名で出ることの試験に使う（TERM-28。TASK-448 1/2）。
//! 差し戻しの後に再承認の Step を置いた変種（`?fixture=ch0-3-reapprove`）と、同じ形の `load-fixture:approval-reapprove` は、差し戻し → 再承認の画面の試験に使う（TERM-29。TASK-448 2/2）。
//! 問い返しの案内文を「候補が開いているときの Esc は 1 回目で閉じ、2 回目で取り消す」と順序を教える文面に差し替えた変種（`?fixture=ch0-3-esc-guide`）は、その案内が画面に出ることの試験に使う（TERM-9・D-60。TASK-452 1/2）。
//! 確認 `answer` の選択肢から `label` を外した変種（`?fixture=ch0-3-nolabel`）は、数え方が ID の表示を検出できることの対照に使う（TERM-25。TASK-446）。
//! 各章の最後の Step を `final` にして開始点を章の先頭 4 件にした変種（`?fixture=ch0-3-chapters`）は、「次の章へ進む」で CH-0 から CH-3 を通す試験が使う（SHELL-10。TASK-526 2/2）。
//! CH-3 を最後に使う絞った IR（`?fixture=ch0-3-trial`。範囲外の章 CH-4 のノードは IR に残り、開始点は CH-0〜CH-3 の先頭 4 件だけ）と、
//! 対照の `?fixture=ch0-4-full`（同じ IR に CH-4 の開始点を足したもの）は、範囲外の章へ進まないことの試験が使う（SHELL-12・D-67。TASK-527）。
//! CH-4〜CH-9 の形を写した 17 Step・6 章の教材（`?fixture=ch4-9`。各章の最後が `final`、開始点は章の先頭 6 件）は、「次の章へ進む」で CH-4 から CH-9 を通す試験が使う（TASK-674 1/2）。
//! 左の成果物の安全弁・畳みの試験の開始状態（`?fixture=artifact-limit-4095`・`-4096`・`-4097`・`artifact-fold`）は、既定の教材の `pack.id` だけを変え、
//! 世界状態の経路を開始状態のログへ積む（`mount_seed_log`。件数は固定の 3 値だけで、任意の数は受けない。TASK-484 2/2）。
//! 本体の画面の再描画の測定（`?fixture=artifact-redraw-9`・`-20`・`-50`・`-200`・`-500`。TASK-485 2/3）は、`pack.id` を分け、7 種のビューを
//! 今の Step で宣言し、世界状態の経路を件数ぶん積む（`artifact_redraw_ir_bytes`。件数は固定の 5 値だけ）。
//! 行の形つきの変種（`?fixture=artifact-redraw-shaped-<種類>-<件数>`。種類と件数の組は 7 つだけ。#2074）は、同じ測定を
//! 差分の hunk・ファイルツリーの dir と file・入れ子のタスク・文書の本文などの描画部品の実際の形の行で行う（`shaped_seed`）。
//! 文書だけは全 200 行に同じ 80 ブロックの本文を付けた参考の変種（`?fixture=artifact-redraw-shaped-document-200-body_all`。#2127）を
//! 足す。本文の練習データは 1 件を全行が共有するので、IR の大きさは変わらない。
//! 選択は URL のクエリの完全一致だけで決める（`mount_fixture_from_search`）。教材の差し替え（`load-fixture:`）は
//! 起動の後に働き、保存先の鍵（`pack.id`）が mount の教材のままになるため、復元の試験には使えない。

use crate::start_select::{select_start, StartRefusal};
use fandhe_workshop_core::addr::StepUid;
use fandhe_workshop_core::{load_ir, IrLoadError, Session, SessionState};

const IR: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/engine-event-consistency/test-data/min-3step.json"
));
const SAMPLE: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/contract/event-sequence.json"
));

/// 再読み込みの一致の試験用の 8 Step の教材（`crates/web/tests/data/reload_points_ch2/ir.json`。`pack.id` は mount の既定と別）。
const RELOAD_POINTS_IR: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/data/reload_points_ch2/ir.json"
));

/// 入力欄なしの 3 Step の教材（`crates/web/tests/data/input_field_hidden/ir.json`。`pack.id` は mount の既定と別）。
const NO_INPUT_IR: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/data/input_field_hidden/ir.json"
));

/// 章をまたいで 20 Step を通す教材（`crates/web/tests/data/ch0_3/ir.json`。`pack.id` は mount の既定と別。TASK-450 3/3）。
const CH03_IR: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/data/ch0_3/ir.json"
));

/// CH-4〜CH-9 の形を写した 17 Step・6 章の教材（`crates/web/tests/data/ch4_9/ir.json`。`pack.id` は mount の既定と別。TASK-674 1/2）。
/// 各章の最後が `final`、開始点が章の先頭 6 件で、CH-10 の開始点は無い。本物の CH-4〜CH-9 ではない（`tests/data/ch4_9/README.md`）。
const CH49_IR: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/data/ch4_9/ir.json"
));

/// mount の教材の選択。既定は `min-3step`。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum MountFixture {
    /// 3 Step の `min-3step`（既存のブラウザ試験の前提）。
    #[default]
    Default,
    /// 8 Step の再読み込みの地点の試験用の教材。
    ReloadPoints,
    /// 入力欄なしの 3 Step の教材（`pack.profile.input_field: hidden`。TASK-450 2/3）。
    NoInput,
    /// 章をまたいで 20 Step を通す教材（TASK-450 3/3）。
    Ch03,
    /// CH-4〜CH-9 の形を写した 17 Step・6 章の教材。「次の章へ進む」で章をまたぐ（TASK-674 1/2）。
    Ch49,
    /// 同じ教材の章 A（開始点は `starts` の先頭のまま。SAVE-14。TASK-326 1/2）。
    ChapterA,
    /// 同じ教材の章 B（章 A と `pack.id` が同じで、開始点だけが違う。SAVE-14。TASK-326 1/2）。
    ChapterB,
    /// 章 A と `pack.id`・開始点が同じで、`pack.version` と題名だけが違う IR（SAVE-14。TASK-326 2/2）。
    ChapterANext,
    /// 開始点を 3 件持つ教材（直接リンク `?start=` の試験。TASK-109 1/2）。
    MultiStart,
    /// 20 Step の通しの教材に、章の開始点 10 件を持たせた教材（直接リンクと再読み込みの試験。DLV-7。TASK-110 1/2）。
    Ch03Links,
    /// [`MountFixture::Ch03Links`] の開始状態のログに前の Step（ST-1.4）で置いた行 `cards/keep` を積み、ST-1.5 の 1 段目で
    /// 同じ行を文字に出ない属性（`note`）だけ違う値で書き直す教材（動きを抑える設定で、既存の行の印が処理中に変わらないことの試験。EVT-19。#2218）。
    Ch03LeftMarks,
    /// 20 Step の通しの教材の確認 `answer` の選択肢から `label` を外した対照（選択肢の ID が見える文字に出ることの観察。TERM-25。TASK-446）。
    Ch03NoLabel,
    /// 20 Step の通しの教材の ST-2.6 に、「直す」の対象の候補と表示名（誤った候補つき）を宣言した教材。開始点 `s-2-6` を足す（TERM-28。TASK-448 1/2）。
    Ch03Revise,
    /// [`MountFixture::Ch03Revise`] と同じ候補の ST-2.6 の直後に、再承認の Step を足した教材。開始点 `s-2-6` を足す（TERM-29。TASK-448 2/2）。
    Ch03Reapprove,
    /// 20 Step の通しの教材の問い返し `cl-new-idea-name` の案内文だけを、Esc の順序を教える文面に差し替えた教材（TERM-9・D-60。TASK-452 1/2）。
    Ch03EscGuide,
    /// 20 Step の通しの教材の各章の最後を `final` にし、開始点を章の先頭 4 件にした教材（「次の章へ進む」の通しの試験。TASK-526 2/2）。
    Ch03Chapters,
    /// CH-3 を最後に使う絞った IR。範囲外の章 CH-4 のノードを持つが、開始点には CH-4 を含めない（SHELL-12・D-67。TASK-527）。
    Ch03Trial,
    /// [`MountFixture::Ch03Trial`] に CH-4 の開始点を足した対照（範囲外の開始点があれば出ることを示す。TASK-527）。
    Ch04Full,
    /// 既定の教材と同じ `pack.id` で、版が新しい IR（`format_version`・`pack.ir_format` が 3。VER-13。TASK-181 2/2）。
    FutureFormat,
    /// 既定の教材と同じ `pack.id` で、版は 1 のまま未知の欄を足した IR（版を上げずに欄だけが足された混在の場面。VER-13）。
    FutureField,
    /// 世界状態の経路が 4,095 件ある開始状態（左の成果物の安全弁の直前。全件が今の Step の印で、畳まれない。TASK-484 2/2）。
    ArtifactLimit4095,
    /// 経路が 4,096 件ある開始状態（上限ちょうど。通知は出ない。TASK-484 2/2）。
    ArtifactLimit4096,
    /// 経路が 4,097 件ある開始状態（上限超過。先頭 4,095 件と状態の行になる。TASK-484 2/2）。
    ArtifactLimit4097,
    /// 古い Step の経路 1,100 件と今の Step の経路 40 件がある開始状態（古い側が要約へ畳まれる。TASK-484 2/2）。
    ArtifactFold,
    /// 経路 9 件と 7 種のビューの宣言がある開始状態（本体の画面の再描画の測定。TASK-485 2/3）。
    ArtifactRedraw9,
    /// 経路 20 件（[`MountFixture::ArtifactRedraw9`] と同じ形）。
    ArtifactRedraw20,
    /// 経路 50 件（同上）。
    ArtifactRedraw50,
    /// 経路 200 件（同上）。
    ArtifactRedraw200,
    /// 経路 500 件（同上）。
    ArtifactRedraw500,
    /// 種類ごとの実際の形の行を積んだ開始状態（再描画の測り直し。#2074）。
    ArtifactRedrawShaped(Shaped),
}

/// 形つきの再描画の測定で積む行の種類と件数の組（`tools/measure/product-redraw.mjs` の 7 組と同じ）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Shaped {
    /// ファイルツリー 200 行（dir と file が混ざる入れ子の経路）。
    FileTree200,
    /// 文書 200 行（先頭の 1 行に 80 ブロックの本文）。
    Document200,
    /// 文書 200 行（全行に同じ 80 ブロックの本文。参考の変種。#2127）。
    Document200BodyAll,
    /// 差分 500 行（20 行ごとに hunk）。
    Diff500,
    /// タスク 50 件（深さ 0〜2 の入れ子）。
    TaskTree50,
    /// カード 20 件。
    CardList20,
    /// チェック 20 件。
    CheckList20,
    /// アプリのデモ 9 行（6 種の kind）。
    AppDemo9,
}

/// 未来の IR に足す未知の欄の値。画面・ログ・写しに出ないことを、ブラウザ試験がこの文字列の不在で確かめる（SAFE-11）。
pub(crate) const FUTURE_SENTINEL: &str = "FUTURE-SENTINEL-V3-X";

/// 旧いエンジンが読めない IR の種類。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FutureIr {
    /// 版が 3 で、未知の欄を持つ（D-51: 新しい欄は版を上げて足す）。
    Format,
    /// 版は 1 のまま、未知の欄を持つ。
    Field,
}

/// 既定の教材（`min-3step`）から、旧いエンジンが読めない IR を作る。`pack.id` は既定のまま（同じ教材の新しい版が
/// 旧いエンジンに届いた場面）。新しい試験データのファイルは作らず、埋め込みの IR を書き換える。
pub(crate) fn future_ir_bytes(kind: FutureIr) -> Option<Vec<u8>> {
    let mut value: serde_json::Value = serde_json::from_slice(IR).ok()?;
    let obj = value.as_object_mut()?;
    if kind == FutureIr::Format {
        obj.insert("format_version".to_owned(), 3.into());
        obj.get_mut("pack")?
            .as_object_mut()?
            .insert("ir_format".to_owned(), 3.into());
    }
    obj.insert("future_v3_x".to_owned(), FUTURE_SENTINEL.into());
    serde_json::to_vec(&value).ok()
}

/// 章の試験の教材の `pack.id`。他の試験の鍵と分ける。
pub(crate) const CHAPTER_PACK_ID: &str = "chapter-links";

/// 同じ教材の別の章（開始点の違う IR）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Chapter {
    /// 開始点は元の IR の `starts` のまま。
    A,
    /// 開始点を、別の Step の節点を指す 1 件に置き換える。
    B,
    /// 章 A と `pack.id`・`starts` が同じで、`pack.version`（主版は 0 のまま）と題名だけを変える（内容のハッシュが変わる）。
    ANext,
}

/// 8 Step の教材から、同じ教材の別の章の IR を作る。`pack.id` は章によらず同じで、`starts` と内容のハッシュが違う。
/// 新しい試験データのファイルは作らず、埋め込みの IR を書き換える（`version` を変える変種は、版・内容が変わっても
/// 鍵が変わらないことの試験が `ANext` で足した）。
pub(crate) fn chapter_ir_bytes(chapter: Chapter) -> Option<Vec<u8>> {
    let mut value: serde_json::Value = serde_json::from_slice(RELOAD_POINTS_IR).ok()?;
    let obj = value.as_object_mut()?;
    let pack = obj.get_mut("pack")?.as_object_mut()?;
    pack.insert("id".to_owned(), CHAPTER_PACK_ID.into());
    pack.insert("title".to_owned(), "章のリンクの試験データ".into());
    if chapter == Chapter::ANext {
        pack.insert("version".to_owned(), "0.1.0".into());
        pack.insert("title".to_owned(), "章のリンクの試験データ（改訂）".into());
    }
    if chapter == Chapter::B {
        obj.insert(
            "starts".to_owned(),
            serde_json::json!([{ "id": "s-4", "node": "main/st-4", "effects": [] }]),
        );
    }
    serde_json::to_vec(&value).ok()
}

/// 開始点を複数持つ教材の `pack.id`。他の試験の鍵と分ける。
pub(crate) const MULTI_START_PACK_ID: &str = "start-links";

/// 開始点の複数ある教材の、開始点の ID と節点（先頭から順）。ブラウザ試験の期待値と揃える。
pub(crate) const MULTI_START_POINTS: [(&str, &str); 3] = [
    ("s-1", "main/st-1"),
    ("s-4", "main/st-4"),
    ("s-7", "main/st-7"),
];

/// 8 Step の教材から、開始点を 3 件持つ IR を作る（`pack.id` だけ別にする）。新しい試験データのファイルは作らず、埋め込みの IR を書き換える。
pub(crate) fn multi_start_ir_bytes() -> Option<Vec<u8>> {
    let mut value: serde_json::Value = serde_json::from_slice(RELOAD_POINTS_IR).ok()?;
    let obj = value.as_object_mut()?;
    let pack = obj.get_mut("pack")?.as_object_mut()?;
    pack.insert("id".to_owned(), MULTI_START_PACK_ID.into());
    pack.insert("title".to_owned(), "開始点のリンクの試験データ".into());
    let starts: Vec<serde_json::Value> = MULTI_START_POINTS
        .iter()
        .map(|(id, node)| serde_json::json!({ "id": id, "node": node, "effects": [] }))
        .collect();
    obj.insert("starts".to_owned(), starts.into());
    serde_json::to_vec(&value).ok()
}

/// 章の開始点 10 件を持つ教材の `pack.id`。他の試験の鍵と分ける。
pub(crate) const CH03_LINKS_PACK_ID: &str = "ch0-3-links";

/// 章の開始点 10 件の、開始点の ID と節点（先頭から順）。ブラウザ試験の直接リンク 10 件（`delivery.mjs` の `DIRECT_LINKS`）と揃える。
pub(crate) const CH03_LINK_POINTS: [(&str, &str); 10] = [
    ("s-0-1", "main/st-0-1"),
    ("s-0-2b", "main/st-0-2b"),
    ("s-1-1", "main/st-1-1"),
    ("s-1-4", "main/st-1-4"),
    ("s-1-5", "main/st-1-5"),
    ("s-1-6", "main/st-1-6"),
    ("s-2-1", "main/st-2-1"),
    ("s-2-3", "main/st-2-3"),
    ("s-3-1", "main/st-3-1"),
    ("s-3-2", "main/st-3-2"),
];

/// 20 Step の通しの教材から、開始点を 10 件持つ IR を作る（`pack.id` だけ別にする）。試験データのファイルは増やさず、埋め込みの IR を書き換える。
/// 開始点の `effects` は空のままで、前の Step の効果は持たない（`docs/testing.md` 5.199 と同じ限界）。
pub(crate) fn ch03_links_ir_bytes() -> Option<Vec<u8>> {
    let mut value: serde_json::Value = serde_json::from_slice(CH03_IR).ok()?;
    let obj = value.as_object_mut()?;
    let pack = obj.get_mut("pack")?.as_object_mut()?;
    pack.insert("id".to_owned(), CH03_LINKS_PACK_ID.into());
    pack.insert(
        "title".to_owned(),
        "章のリンクの再読み込みの試験データ".into(),
    );
    let starts: Vec<serde_json::Value> = CH03_LINK_POINTS
        .iter()
        .map(|(id, node)| serde_json::json!({ "id": id, "node": node, "effects": [] }))
        .collect();
    obj.insert("starts".to_owned(), starts.into());
    serde_json::to_vec(&value).ok()
}

/// [`MountFixture::Ch03LeftMarks`] の IR。[`ch03_links_ir_bytes`] を書き換え、`pack.id` を別にする（他の試験の鍵と分ける）。
/// 呼び出し元はブラウザ試験 `reduced-motion-left`（`?fixture=ch0-3-left-marks&start=s-1-5`）。
pub(crate) fn ch03_left_marks_ir_bytes() -> Option<Vec<u8>> {
    let mut value: serde_json::Value = serde_json::from_slice(&ch03_links_ir_bytes()?).ok()?;
    let obj = value.as_object_mut()?;
    obj.get_mut("pack")?
        .as_object_mut()?
        .insert("id".to_owned(), "ch0-3-left-marks".into());
    let node = obj
        .get_mut("nodes")?
        .as_array_mut()?
        .iter_mut()
        .find(|n| n["uid"] == "main/st-1-5")?;
    // 開始状態の core の世界には `cards/keep` が無い（ログにだけ積む）ので、`set_attr` ではなく同じ `state` の `put` で書く。
    node["step"]["processing"][0]["effects"] = serde_json::json!([
        { "put": { "path": "cards/keep", "attrs": { "state": "saved", "note": "b" } } }
    ]);
    serde_json::to_vec(&value).ok()
}

/// 対照の教材の `pack.id`。他の試験の鍵と分ける。
pub(crate) const CH03_NOLABEL_PACK_ID: &str = "ch0-3-nolabel";

/// 20 Step の通しの教材から、確認 `answer` の選択肢の `label` をすべて外した IR を作る（`pack.id` だけ別にする）。
/// 呼び出し元は `?fixture=ch0-3-nolabel` の mount で、ブラウザ試験 `choice-labels` が「ID が見える文字に出る」件数を
/// 数える方法の検出力を確かめる対照に使う（TERM-25。TASK-446）。入力方式 `choice` の `label` は残す。
/// `label` の欠けは `validate` が止める（PACK-37）ので、本物の教材ではこの形にならない。`compile` だけを通した IR の形を写す。
pub(crate) fn ch03_nolabel_ir_bytes() -> Option<Vec<u8>> {
    let mut value: serde_json::Value = serde_json::from_slice(CH03_IR).ok()?;
    let obj = value.as_object_mut()?;
    let pack = obj.get_mut("pack")?.as_object_mut()?;
    pack.insert("id".to_owned(), CH03_NOLABEL_PACK_ID.into());
    pack.insert(
        "title".to_owned(),
        "選択肢の表示名の対照の試験データ".into(),
    );
    for n in obj.get_mut("nodes")?.as_array_mut()? {
        let Some(confirm) = n.get_mut("step").and_then(|s| s.get_mut("confirm")) else {
            continue;
        };
        if confirm.get("kind").and_then(|k| k.as_str()) != Some("answer") {
            continue;
        }
        for opt in confirm.get_mut("options")?.as_array_mut()? {
            opt.as_object_mut()?.remove("label");
        }
    }
    serde_json::to_vec(&value).ok()
}

/// 「直す」の候補の試験の教材の `pack.id`。他の試験の鍵と分ける。
pub(crate) const CH03_REVISE_PACK_ID: &str = "ch0-3-revise";

/// 20 Step の通しの教材の ST-2.6（`main/st-2-6`）に、「直す」の候補と表示名を宣言した IR を作る（`pack.id` だけ別にする）。
/// 正しい対象 `t-expect`（規則の対象）と誤った候補 2 件を、表示名つきで並べる。誤った候補は規則に無く、
/// core が拒否する（`rj-need-target`）。開始点 `s-2-6` を足し、前の Step の効果なしで ST-2.6 から開けるようにする
/// （直接リンクと同じ限界。5.199）。呼び出し元は `?fixture=ch0-3-revise` の mount で、ブラウザ試験
/// `approval-revise-labels` が使う（TERM-28・INTRO-29。TASK-448 1/2）。本物の教材の宣言は教材 repo の持ち分。
pub(crate) fn ch03_revise_ir_bytes() -> Option<Vec<u8>> {
    let mut value: serde_json::Value = serde_json::from_slice(CH03_IR).ok()?;
    let obj = value.as_object_mut()?;
    let pack = obj.get_mut("pack")?.as_object_mut()?;
    pack.insert("id".to_owned(), CH03_REVISE_PACK_ID.into());
    pack.insert("title".to_owned(), "直す対象の表示名の試験データ".into());
    for n in obj.get_mut("nodes")?.as_array_mut()? {
        if n.get("uid")?.as_str()? != "main/st-2-6" {
            continue;
        }
        n.get_mut("step")?.as_object_mut()?.insert(
            "input".to_owned(),
            serde_json::json!({
                "kind": "approval",
                "revise": { "candidates": [
                    { "id": "t-other-a", "label": "冒頭の見出し" },
                    { "id": "t-expect", "label": "期待する結果" },
                    { "id": "t-other-b", "label": "末尾の注記" }
                ] }
            }),
        );
    }
    obj.get_mut("starts")?
        .as_array_mut()?
        .push(serde_json::json!(
            { "id": "s-2-6", "node": "main/st-2-6", "effects": [] }
        ));
    serde_json::to_vec(&value).ok()
}

/// Esc の案内の試験の教材の `pack.id`。他の試験の鍵と分ける。
pub(crate) const CH03_ESC_GUIDE_PACK_ID: &str = "ch0-3-esc-guide";

/// 順序を教える案内文の試験用の仮の文面。本物の文面は教材 repo の持ち分である。
/// ブラウザ試験 `esc-guide-st14` が同じ文字列を持つ。変えるときは両方を直す。
pub(crate) const CH03_ESC_GUIDE_HOW_TO_ANSWER: &str = "名前を付けてもう一度送ります。取り消すときは Esc を押します。候補の一覧が開いているときは、1 回目の Esc で一覧が閉じ、2 回目で取り消します。";

/// 20 Step の通しの教材の問い返し `cl-new-idea-name` の `how_to_answer` だけを差し替えた IR を作る（`pack.id` も別にする）。
/// 呼び出し元は `?fixture=ch0-3-esc-guide` の mount で、ブラウザ試験 `esc-guide-st14` が使う（TERM-9・D-60。TASK-452 1/2）。
pub(crate) fn ch03_esc_guide_ir_bytes() -> Option<Vec<u8>> {
    let mut value: serde_json::Value = serde_json::from_slice(CH03_IR).ok()?;
    let obj = value.as_object_mut()?;
    let pack = obj.get_mut("pack")?.as_object_mut()?;
    pack.insert("id".to_owned(), CH03_ESC_GUIDE_PACK_ID.into());
    pack.insert("title".to_owned(), "Esc の案内の試験データ".into());
    obj.get_mut("clarifications")?
        .get_mut("cl-new-idea-name")?
        .as_object_mut()?
        .insert(
            "how_to_answer".to_owned(),
            CH03_ESC_GUIDE_HOW_TO_ANSWER.into(),
        );
    serde_json::to_vec(&value).ok()
}

/// 再承認の試験の教材の `pack.id`。他の試験の鍵と分ける。
pub(crate) const CH03_REAPPROVE_PACK_ID: &str = "ch0-3-reapprove";

/// 再承認の Step の uid。ST-2.6 の直後に足す節点。
pub(crate) const CH03_REAPPROVE_NODE: &str = "main/st-2-6b";

/// 20 Step の通しの教材の ST-2.6 の直後に、再承認の Step（`main/st-2-6b`）を挿入した IR を作る（`pack.id` だけ別にする）。
/// ST-2.6 は [`ch03_revise_ir_bytes`] と同じ候補 3 件を宣言し、規則と確認（`approve`）は元のまま。`next` を再承認の Step へ付け替え、
/// 再承認の Step の `next` は元の `main/st-2-7` にする（決定 D-69: 差し戻しと再承認は別の Step）。
/// 開始点 `s-2-6` を足す（前の Step の効果なしで開く限界は 5.199 と同じ）。呼び出し元は `?fixture=ch0-3-reapprove` の mount で、
/// ブラウザ試験 `approval-reapprove` が使う（TERM-29・TERM-28。TASK-448 2/2）。本物の教材の宣言は教材 repo の持ち分。
pub(crate) fn ch03_reapprove_ir_bytes() -> Option<Vec<u8>> {
    let mut value: serde_json::Value = serde_json::from_slice(CH03_IR).ok()?;
    let obj = value.as_object_mut()?;
    let pack = obj.get_mut("pack")?.as_object_mut()?;
    pack.insert("id".to_owned(), CH03_REAPPROVE_PACK_ID.into());
    pack.insert("title".to_owned(), "差し戻し後の再承認の試験データ".into());
    let nodes = obj.get_mut("nodes")?.as_array_mut()?;
    let at = nodes
        .iter()
        .position(|n| n.get("uid").and_then(|u| u.as_str()) == Some("main/st-2-6"))?;
    {
        let step = nodes[at].get_mut("step")?.as_object_mut()?;
        step.insert(
            "input".to_owned(),
            serde_json::json!({
                "kind": "approval",
                "revise": { "candidates": [
                    { "id": "t-other-a", "label": "冒頭の見出し" },
                    { "id": "t-expect", "label": "期待する結果" },
                    { "id": "t-other-b", "label": "末尾の注記" }
                ] }
            }),
        );
        step.insert(
            "next".to_owned(),
            serde_json::json!([{ "to": CH03_REAPPROVE_NODE }]),
        );
    }
    let reapprove = serde_json::json!({
        "uid": CH03_REAPPROVE_NODE,
        "scope": "main",
        "unit": "ch-2",
        "step": {
            "id": "st-2-6b",
            "title": "直した結果を再承認する",
            "do": "直した結果を確かめて、「はい」を選びます",
            "lo": ["LO-1"],
            "final": false,
            "views": ["v-files"],
            "hints": [],
            "input": { "kind": "approval" },
            "rules": reapprove_rules("rj-approve-fixed"),
            "confirm": reapprove_confirm_none(),
            "next": [{ "to": "main/st-2-7" }]
        }
    });
    nodes.insert(at + 1, reapprove);
    obj.get_mut("rejections")?.as_object_mut()?.insert(
        "rj-approve-fixed".to_owned(),
        serde_json::json!({
            "category": "not_in_this_step",
            "message": "直した結果を認める場合だけ、この Step を先へ進められます。",
            "next_action": "直した結果を確かめて、もう一度決めます。"
        }),
    );
    obj.get_mut("starts")?
        .as_array_mut()?
        .push(serde_json::json!(
            { "id": "s-2-6", "node": "main/st-2-6", "effects": [] }
        ));
    serde_json::to_vec(&value).ok()
}

/// 章の先頭 4 件の開始点の ID と節点（先頭から順）。
pub(crate) const CH03_CHAPTER_POINTS: [(&str, &str); 4] = [
    ("s-0-1", "main/st-0-1"),
    ("s-1-1", "main/st-1-1"),
    ("s-2-1", "main/st-2-1"),
    ("s-3-1", "main/st-3-1"),
];

/// 章の境目を無条件の `next` でつなぐ埋め込みの IR を、各章の最後（st-0-2c・st-1-6・st-2-8）を `final` にした形へ書き換える（`pack.id` だけ別にする）。
/// 章の完了が起きるので、「次の章へ進む」が出る。`tests/next_chapter.rs` の `variant_json` と同じ書き換えで、2 か所を揃えて保つ。
pub(crate) fn ch03_chapters_ir_bytes() -> Option<Vec<u8>> {
    let mut value: serde_json::Value = serde_json::from_slice(CH03_IR).ok()?;
    let obj = value.as_object_mut()?;
    let pack = obj.get_mut("pack")?.as_object_mut()?;
    pack.insert("id".to_owned(), "ch0-3-chapters".into());
    pack.insert("title".to_owned(), "章の移動の通しの試験データ".into());
    for n in obj.get_mut("nodes")?.as_array_mut()? {
        let uid = n.get("uid")?.as_str()?.to_owned();
        if ["main/st-0-2c", "main/st-1-6", "main/st-2-8"].contains(&uid.as_str()) {
            let step = n.get_mut("step")?.as_object_mut()?;
            step.insert("final".to_owned(), true.into());
            step.insert("next".to_owned(), serde_json::json!([]));
        }
    }
    let starts: Vec<serde_json::Value> = CH03_CHAPTER_POINTS
        .iter()
        .map(|(id, node)| serde_json::json!({ "id": id, "node": node, "effects": [] }))
        .collect();
    obj.insert("starts".to_owned(), starts.into());
    serde_json::to_vec(&value).ok()
}

/// 範囲外の章（CH-4）の最初の Step の uid・開始点の ID・題。ブラウザ試験の期待値と揃える（`tools/browser/out-of-range-chapter.test.mjs`）。
pub(crate) const OUT_OF_RANGE_NODE: &str = "main/st-4-1";
pub(crate) const OUT_OF_RANGE_START_ID: &str = "s-4-1";
pub(crate) const OUT_OF_RANGE_TITLE: &str = "範囲外の章の最初の Step";

/// CH-3 を最後に使う IR を作る。`ch03_chapters_ir_bytes` と同じ書き換え（各章の最後を `final` にする）をしたうえで、
/// 範囲外の章 `ch-4` のノードを 1 つ足す。開始点は CH-0〜CH-3 の先頭 4 件で、`with_out_of_range_start` が真のときだけ CH-4 の開始点を足す。
/// CH-3 の最後（`main/st-3-2`）は `final` のままで、CH-4 への `next` は作らない（他の章への `next` は `compile` が `E-REF-STEP` にする形。TASK-67）。
/// 試行の IR を `compile` で絞る指定は TASK-67 が持つので、本関数は試験の中で手で作る。
pub(crate) fn ch03_trial_ir_bytes(with_out_of_range_start: bool) -> Option<Vec<u8>> {
    let mut value: serde_json::Value = serde_json::from_slice(&ch03_chapters_ir_bytes()?).ok()?;
    let obj = value.as_object_mut()?;
    let pack = obj.get_mut("pack")?.as_object_mut()?;
    let (id, title) = if with_out_of_range_start {
        ("ch0-4-full", "範囲外の開始点を持つ対照の試験データ")
    } else {
        ("ch0-3-trial", "CH-3 を最後に使う絞った試験データ")
    };
    pack.insert("id".to_owned(), id.into());
    pack.insert("title".to_owned(), title.into());
    let nodes = obj.get_mut("nodes")?.as_array_mut()?;
    let mut out_of_range = nodes
        .iter()
        .find(|n| n.get("uid").and_then(serde_json::Value::as_str) == Some("main/st-3-2"))?
        .clone();
    out_of_range["uid"] = OUT_OF_RANGE_NODE.into();
    out_of_range["unit"] = "ch-4".into();
    out_of_range["step"]["id"] = "st-4-1".into();
    out_of_range["step"]["title"] = OUT_OF_RANGE_TITLE.into();
    nodes.push(out_of_range);
    if with_out_of_range_start {
        obj.get_mut("starts")?
            .as_array_mut()?
            .push(serde_json::json!({
                "id": OUT_OF_RANGE_START_ID, "node": OUT_OF_RANGE_NODE, "effects": []
            }));
    }
    serde_json::to_vec(&value).ok()
}

/// 起動の前に選んだ教材の IR が読めないとき、その理由。読める・読めない教材の選択でなければ `None`。
pub(crate) fn mount_refusal(fixture: MountFixture) -> Option<IrLoadError> {
    let kind = match fixture {
        MountFixture::FutureFormat => FutureIr::Format,
        MountFixture::FutureField => FutureIr::Field,
        _ => return None,
    };
    load_ir(&future_ir_bytes(kind)?).err()
}

/// URL のクエリ（`location.search`）から mount の教材を選ぶ。`?fixture=reload-points` の完全一致だけが
/// 8 Step の教材、`?fixture=no-input` の完全一致だけが入力欄なしの教材、`?fixture=ch0-3` の完全一致だけが 20 Step の通しの教材を選び、
/// 空・未知の名前・余分な文字・他のキーとの併用は、すべて既定に倒す。
/// 例外は直接リンクの `start`（TASK-109 1/2）と、代役の受け口の有効化の `receptor`（TASK-191 2/2）で、
/// `start=...`・`receptor=...` の対だけを取り除いた残りで同じ完全一致を行う。
/// `start` の値はここでは解釈しない（開始点の照合は `start_select` が行い、値の出所は `static/app.js` が渡す引数に一本化する）。
pub(crate) fn mount_fixture_from_search(search: &str) -> MountFixture {
    let stripped = strip_start_pairs(search);
    match stripped.as_str() {
        "?fixture=reload-points" => MountFixture::ReloadPoints,
        "?fixture=no-input" => MountFixture::NoInput,
        "?fixture=ch0-3" => MountFixture::Ch03,
        "?fixture=ch0-3-links" => MountFixture::Ch03Links,
        "?fixture=ch0-3-left-marks" => MountFixture::Ch03LeftMarks,
        "?fixture=ch0-3-nolabel" => MountFixture::Ch03NoLabel,
        "?fixture=ch0-3-revise" => MountFixture::Ch03Revise,
        "?fixture=ch0-3-reapprove" => MountFixture::Ch03Reapprove,
        "?fixture=ch0-3-esc-guide" => MountFixture::Ch03EscGuide,
        "?fixture=ch0-3-chapters" => MountFixture::Ch03Chapters,
        "?fixture=ch0-3-trial" => MountFixture::Ch03Trial,
        "?fixture=ch0-4-full" => MountFixture::Ch04Full,
        "?fixture=ch4-9" => MountFixture::Ch49,
        "?fixture=multi-start" => MountFixture::MultiStart,
        "?fixture=chapter-a" => MountFixture::ChapterA,
        "?fixture=chapter-b" => MountFixture::ChapterB,
        "?fixture=chapter-a-next" => MountFixture::ChapterANext,
        "?fixture=future-ir-format" => MountFixture::FutureFormat,
        "?fixture=future-ir-field" => MountFixture::FutureField,
        "?fixture=artifact-limit-4095" => MountFixture::ArtifactLimit4095,
        "?fixture=artifact-limit-4096" => MountFixture::ArtifactLimit4096,
        "?fixture=artifact-limit-4097" => MountFixture::ArtifactLimit4097,
        "?fixture=artifact-fold" => MountFixture::ArtifactFold,
        "?fixture=artifact-redraw-9" => MountFixture::ArtifactRedraw9,
        "?fixture=artifact-redraw-20" => MountFixture::ArtifactRedraw20,
        "?fixture=artifact-redraw-50" => MountFixture::ArtifactRedraw50,
        "?fixture=artifact-redraw-200" => MountFixture::ArtifactRedraw200,
        "?fixture=artifact-redraw-500" => MountFixture::ArtifactRedraw500,
        "?fixture=artifact-redraw-shaped-file_tree-200" => {
            MountFixture::ArtifactRedrawShaped(Shaped::FileTree200)
        }
        "?fixture=artifact-redraw-shaped-document-200" => {
            MountFixture::ArtifactRedrawShaped(Shaped::Document200)
        }
        "?fixture=artifact-redraw-shaped-document-200-body_all" => {
            MountFixture::ArtifactRedrawShaped(Shaped::Document200BodyAll)
        }
        "?fixture=artifact-redraw-shaped-diff-500" => {
            MountFixture::ArtifactRedrawShaped(Shaped::Diff500)
        }
        "?fixture=artifact-redraw-shaped-task_tree-50" => {
            MountFixture::ArtifactRedrawShaped(Shaped::TaskTree50)
        }
        "?fixture=artifact-redraw-shaped-card_list-20" => {
            MountFixture::ArtifactRedrawShaped(Shaped::CardList20)
        }
        "?fixture=artifact-redraw-shaped-check_list-20" => {
            MountFixture::ArtifactRedrawShaped(Shaped::CheckList20)
        }
        "?fixture=artifact-redraw-shaped-app_demo-9" => {
            MountFixture::ArtifactRedrawShaped(Shaped::AppDemo9)
        }
        _ => MountFixture::Default,
    }
}

/// 試験の設定で代役の受け口を有効にするかの判定（TASK-191 2/2。EXT-10・D-53）。
///
/// クエリの中の `receptor=` で始まる対が、ちょうど 1 つで、その全体が `receptor=probe` のときだけ `true`。
/// 値の違い・空値・大文字違い・2 件以上は無効のまま（fail-closed）。値は照合にだけ使い、画面・ログ・経路には出さない。
/// 呼び出し元は `test_hooks::receptor_probe_from_url` だけで、配信する設定には入らない。
pub(crate) fn receptor_probe_requested(search: &str) -> bool {
    let Some(rest) = search.strip_prefix('?') else {
        return false;
    };
    let mut pairs = rest.split('&').filter(|p| p.starts_with("receptor="));
    pairs.next() == Some("receptor=probe") && pairs.next().is_none()
}

/// クエリ（`?` 付き）から `start=`・`receptor=` で始まる対をすべて取り除く。残りが `?` だけなら `?` を返す。
fn strip_start_pairs(search: &str) -> String {
    let Some(rest) = search.strip_prefix('?') else {
        return search.to_owned();
    };
    let kept: Vec<&str> = rest
        .split('&')
        .filter(|pair| !pair.starts_with("start=") && !pair.starts_with("receptor="))
        .collect();
    format!("?{}", kept.join("&"))
}

/// 選んだ教材の IR のバイト列。読めない想定の IR（未来の版）も含む。作れなければ `None`。
fn mount_ir_bytes(fixture: MountFixture) -> Option<Vec<u8>> {
    Some(match fixture {
        MountFixture::Default => IR.to_vec(),
        MountFixture::ReloadPoints => RELOAD_POINTS_IR.to_vec(),
        MountFixture::NoInput => NO_INPUT_IR.to_vec(),
        MountFixture::Ch03 => CH03_IR.to_vec(),
        MountFixture::Ch03Links => ch03_links_ir_bytes()?,
        MountFixture::Ch03LeftMarks => ch03_left_marks_ir_bytes()?,
        MountFixture::Ch03NoLabel => ch03_nolabel_ir_bytes()?,
        MountFixture::Ch03Revise => ch03_revise_ir_bytes()?,
        MountFixture::Ch03Reapprove => ch03_reapprove_ir_bytes()?,
        MountFixture::Ch03EscGuide => ch03_esc_guide_ir_bytes()?,
        MountFixture::Ch03Chapters => ch03_chapters_ir_bytes()?,
        MountFixture::Ch03Trial => ch03_trial_ir_bytes(false)?,
        MountFixture::Ch04Full => ch03_trial_ir_bytes(true)?,
        MountFixture::Ch49 => CH49_IR.to_vec(),
        MountFixture::MultiStart => multi_start_ir_bytes()?,
        MountFixture::ChapterA => chapter_ir_bytes(Chapter::A)?,
        MountFixture::ChapterB => chapter_ir_bytes(Chapter::B)?,
        MountFixture::ChapterANext => chapter_ir_bytes(Chapter::ANext)?,
        // 読めない想定の IR。万一読めたら session になり、通知が出ないのでブラウザ試験が失敗する（fail-closed）。
        MountFixture::FutureFormat => future_ir_bytes(FutureIr::Format)?,
        MountFixture::FutureField => future_ir_bytes(FutureIr::Field)?,
        MountFixture::ArtifactLimit4095
        | MountFixture::ArtifactLimit4096
        | MountFixture::ArtifactLimit4097
        | MountFixture::ArtifactFold => artifact_limit_ir_bytes()?,
        MountFixture::ArtifactRedraw9
        | MountFixture::ArtifactRedraw20
        | MountFixture::ArtifactRedraw50
        | MountFixture::ArtifactRedraw200
        | MountFixture::ArtifactRedraw500 => artifact_redraw_ir_bytes()?,
        MountFixture::ArtifactRedrawShaped(shape) => artifact_redraw_shaped_ir_bytes(shape)?,
    })
}

/// 選んだ教材と開始直後の状態から実行環境を作る。読めなければ `None`（単体試験が使う。ホストは `mount_session_at` を使う）。
#[cfg(test)]
pub(crate) fn mount_session(fixture: MountFixture) -> Option<Session> {
    let (session, _) = mount_session_at(fixture, None).ok()??;
    Some(session)
}

/// [`mount_session`] を、直接リンクの `start`（`None` は指定なし）で開始点を選べるようにしたもの（TASK-109 1/2）。
///
/// 試験の設定の起動は `Control::Begin` を通らず、開始点の `effects`・案内の水準・省略を反映しない（`session_with_log` が作る状態）。
/// 製品の起動（`start_select::open_bundled_ir`）は `Session::begun_at` で反映する。両者の差は意図したもの（#2164。試験の設定は固定の教材だけを開く）。
///
/// 照合は `start_select::select_start`（完全一致だけ）。一致しなければ `Err`（呼び出し側は session を作らず開かない）。
/// 教材を読めない・開始の節点が無いときは `Ok(None)`（呼び出し側は session なしに倒す）。
/// 成功したときは、実行環境と選んだ開始点の ID を返す。
pub(crate) fn mount_session_at(
    fixture: MountFixture,
    start: Option<&str>,
) -> Result<Option<(Session, String)>, StartRefusal> {
    let Some(bytes) = mount_ir_bytes(fixture) else {
        return Ok(None);
    };
    let Ok(ir) = load_ir(&bytes) else {
        return Ok(None);
    };
    let id = select_start(&ir, start)?.id.clone();
    let Some(seed) = mount_seed_log(fixture) else {
        return Ok(None);
    };
    Ok(session_with_log(&bytes, Some(&id), seed).map(|session| (session, id)))
}

/// 左の成果物の安全弁・畳みの試験（TASK-484 2/2）の教材の `pack.id`。他の試験の鍵と分ける。
pub(crate) const ARTIFACT_LIMIT_PACK_ID: &str = "artifact-limit";

/// 既定の教材（`min-3step`）の `pack.id` だけを変えた IR。保存先の鍵を既定の教材と分ける。
/// 新しい試験データのファイルは作らず、埋め込みの IR を書き換える。
fn artifact_limit_ir_bytes() -> Option<Vec<u8>> {
    let mut value: serde_json::Value = serde_json::from_slice(IR).ok()?;
    value
        .get_mut("pack")?
        .as_object_mut()?
        .insert("id".to_owned(), ARTIFACT_LIMIT_PACK_ID.into());
    serde_json::to_vec(&value).ok()
}

/// 本体の画面の再描画の測定（TASK-485 2/3）の教材の `pack.id`。他の試験の鍵と分ける。
pub(crate) const ARTIFACT_REDRAW_PACK_ID: &str = "artifact-redraw";

/// 既定の教材から、`pack.id` を変え、7 種のビューを宣言して今の Step（`main/st-1`）に結んだ IR。
/// `view_tabs` は書かず既定（`all`）のままにし、どの種類にも切り替えられる。宣言があるので全行が指せる行になる。
fn artifact_redraw_ir_bytes() -> Option<Vec<u8>> {
    let mut value: serde_json::Value = serde_json::from_slice(IR).ok()?;
    value
        .get_mut("pack")?
        .as_object_mut()?
        .insert("id".to_owned(), ARTIFACT_REDRAW_PACK_ID.into());
    let kinds = [
        "file_tree",
        "document",
        "diff",
        "task_tree",
        "card_list",
        "check_list",
        "app_demo",
    ];
    let mut views = serde_json::Map::new();
    let mut ids = Vec::new();
    for kind in kinds {
        let id = format!("v-{kind}");
        views.insert(id.clone(), serde_json::json!({ "kind": kind }));
        ids.push(serde_json::Value::String(id));
    }
    *value.get_mut("views")? = serde_json::Value::Object(views);
    let node = value
        .get_mut("nodes")?
        .as_array_mut()?
        .iter_mut()
        .find(|n| n.get("uid").and_then(|u| u.as_str()) == Some("main/st-1"))?;
    *node.get_mut("step")?.get_mut("views")? = serde_json::Value::Array(ids);
    serde_json::to_vec(&value).ok()
}

/// 形つきの再描画の測定（#2074）の教材の `pack.id`。`artifact-redraw` と保存先の鍵を分ける。
pub(crate) const ARTIFACT_REDRAW_SHAPED_PACK_ID: &str = "artifact-redraw-shaped";

/// 文書の本文の練習データの ID（`fixture_docs` の鍵。形つきの文書の変種だけが使う）。
const SHAPED_DOC_FIXTURE: &str = "shaped-doc";

/// 形つきの測定の IR。`artifact_redraw_ir_bytes` と同じ形で `pack.id` だけを分け、文書の変種だけ
/// 文書のビューを `body: "shown"` にして 80 ブロックの本文の木を `fixture_docs` に足す。
fn artifact_redraw_shaped_ir_bytes(shape: Shaped) -> Option<Vec<u8>> {
    let mut value: serde_json::Value = serde_json::from_slice(&artifact_redraw_ir_bytes()?).ok()?;
    value
        .get_mut("pack")?
        .as_object_mut()?
        .insert("id".to_owned(), ARTIFACT_REDRAW_SHAPED_PACK_ID.into());
    if matches!(shape, Shaped::Document200 | Shaped::Document200BodyAll) {
        value
            .get_mut("views")?
            .get_mut("v-document")?
            .as_object_mut()?
            .insert("body".to_owned(), "shown".into());
        let mut blocks = Vec::new();
        for i in 0..80 {
            blocks.push(match i % 4 {
                0 => serde_json::json!({"t": "heading", "level": 2,
                    "children": [{"t": "text", "text": format!("section {i}")}]}),
                1 | 2 => serde_json::json!({"t": "paragraph",
                    "children": [{"t": "text", "text": format!("paragraph {i} of sample body text")}]}),
                _ => serde_json::json!({"t": "list", "ordered": false, "items": [
                    [{"t": "paragraph", "children": [{"t": "text", "text": format!("item {i}a")}]}],
                    [{"t": "paragraph", "children": [{"t": "text", "text": format!("item {i}b")}]}],
                ]}),
            });
        }
        // 本文の木（版 2 の欄）を載せるので、`format_version` と `pack.ir_format` を 2 にそろえる。
        value
            .get_mut("pack")?
            .as_object_mut()?
            .insert("ir_format".to_owned(), 2.into());
        value
            .as_object_mut()?
            .insert("format_version".to_owned(), 2.into());
        value.as_object_mut()?.insert(
            "fixture_docs".to_owned(),
            serde_json::json!({ SHAPED_DOC_FIXTURE: {"version": 1, "blocks": blocks} }),
        );
    }
    serde_json::to_vec(&value).ok()
}

/// 経路・題・補足・属性を指定して `changed` を 1 件作る。`attrs` は `kind`・`state`・`title`・`detail` のうち空でないものだけ。
fn shaped_changed(
    path: &str,
    kind: &str,
    state: &str,
    title: &str,
    detail: &str,
    fixture: Option<&str>,
) -> serde_json::Value {
    let mut attrs = serde_json::Map::new();
    for (k, v) in [
        ("kind", kind),
        ("state", state),
        ("title", title),
        ("detail", detail),
    ] {
        if !v.is_empty() {
            attrs.insert(k.to_owned(), v.into());
        }
    }
    serde_json::json!({"changed": {
        "at": {"generation": 1, "step": "main/st-1"},
        "path": path,
        "before": null,
        "after": {"fixture": fixture, "attrs": attrs},
        "cause": "input",
    }})
}

/// 形つきの変種が積む `changed`。種類ごとに描画部品が読む属性の語彙を使い、件数は種類ごとに固定。
/// 経路は辞書順で一意で、`ARTIFACT_KEY_PATH_MAX` より短い。文字列は汎用のダミーで教材固有の語を使わない。
fn shaped_seed(shape: Shaped) -> Vec<serde_json::Value> {
    match shape {
        Shaped::Diff500 => (0..500)
            .map(|i| {
                let path = format!("p/{i:04}");
                if i % 20 == 0 {
                    let title = format!("@@ -{},20 +{},20 @@", i + 1, i + 1);
                    shaped_changed(&path, "", "hunk", &title, "", None)
                } else {
                    let state = ["ctx", "add", "del"][i % 3];
                    let text = format!("line {i} of sample text");
                    let numbers = format!("{}:{}", i + 1, i + 1);
                    shaped_changed(&path, "", state, &text, &numbers, None)
                }
            })
            .collect(),
        Shaped::FileTree200 => {
            // 20 dir x (1 dir + 9 file)。dir 行も要素として積む（途中の dir は合成されない）。
            let mut v = Vec::new();
            for a in 0..20 {
                let d = format!("d{a:02}");
                v.push(shaped_changed(&d, "", "created", &d, "", None));
                let sub = format!("{d}/s");
                v.push(shaped_changed(&sub, "", "created", "s", "", None));
                for c in 0..8 {
                    let f = format!("{sub}/f{c:03}");
                    v.push(shaped_changed(
                        &f,
                        "",
                        "created",
                        &format!("f{c:03}"),
                        "",
                        None,
                    ));
                }
                v.push(shaped_changed(
                    &format!("{d}/readme"),
                    "",
                    "created",
                    "readme",
                    "",
                    None,
                ));
            }
            // 1 組 11 行 x 20 = 220 になるので、先頭 200 行にそろえる。
            v.truncate(200);
            v
        }
        Shaped::TaskTree50 => (0..50)
            .map(|i| {
                let path = match i % 5 {
                    0 => format!("t{:02}", i / 5),
                    1 | 2 => format!("t{:02}/c{}", i / 5, i % 5),
                    _ => format!("t{:02}/c1/g{}", i / 5, i % 5),
                };
                let state = ["open", "progress", "done"][i % 3];
                shaped_changed(&path, "", state, &format!("task {i}"), "", None)
            })
            .collect(),
        Shaped::CardList20 => (0..20)
            .map(|i| {
                let state = ["draft", "open", "merged", "closed"][i % 4];
                shaped_changed(
                    &format!("p/{i:04}"),
                    "",
                    state,
                    &format!("card {i}"),
                    "sample detail",
                    None,
                )
            })
            .collect(),
        Shaped::CheckList20 => (0..20)
            .map(|i| {
                let state = ["success", "failure", "running", "pending", "skipped"][i % 5];
                shaped_changed(
                    &format!("p/{i:04}"),
                    "",
                    state,
                    &format!("check {i}"),
                    "sample detail",
                    None,
                )
            })
            .collect(),
        Shaped::AppDemo9 => (0..9)
            .map(|i| {
                let kind = ["heading", "tab", "field", "button", "item", "text"][i % 6];
                let state = ["", "active", "disabled"][i % 3];
                shaped_changed(
                    &format!("p/{i:04}"),
                    kind,
                    state,
                    &format!("part {i}"),
                    "",
                    None,
                )
            })
            .collect(),
        Shaped::Document200 | Shaped::Document200BodyAll => (0..200)
            .map(|i| {
                let state = ["open", "done"][i % 2];
                let fixture =
                    (i == 0 || shape == Shaped::Document200BodyAll).then_some(SHAPED_DOC_FIXTURE);
                shaped_changed(
                    &format!("p/{i:04}"),
                    "",
                    state,
                    &format!("doc {i}"),
                    "sample detail",
                    fixture,
                )
            })
            .collect(),
    }
}

/// 開始状態のログに積む `changed` を `n` 件作る。経路は `{prefix}/{i:04}` の固定の書式で、
/// 印は `(generation, step)`。値は汎用のダミーで、教材固有の語を使わない。
fn seed_changed(prefix: &str, n: usize, step: &str) -> Vec<serde_json::Value> {
    (0..n)
        .map(|i| {
            serde_json::json!({"changed": {
                "at": {"generation": 1, "step": step},
                "path": format!("{prefix}/{i:04}"),
                "before": null,
                "after": {"fixture": null, "attrs": {"kind": "none", "state": "created"}},
                "cause": "input",
            }})
        })
        .collect()
}

/// 選んだ教材が開始状態のログに積むイベント。経路が無い教材は空。
///
/// 経路は今の Step（`main/st-1`・世代 1）の印で積むので、1 本のランになり畳まれず、安全弁まで届く。
/// `ArtifactFold` だけは古い Step の印の 1,100 件を足し、目安（1,000 件）を超えた古い側が畳まれる。
/// 読めなければ `None`（呼び出し側は session なしに倒す）。
fn mount_seed_log(fixture: MountFixture) -> Option<Vec<fandhe_workshop_core::event::Event>> {
    let values = match fixture {
        MountFixture::ArtifactLimit4095 => seed_changed("p", 4_095, "main/st-1"),
        MountFixture::ArtifactLimit4096 => seed_changed("p", 4_096, "main/st-1"),
        MountFixture::ArtifactLimit4097 => seed_changed("p", 4_097, "main/st-1"),
        MountFixture::ArtifactRedraw9 => seed_changed("p", 9, "main/st-1"),
        MountFixture::ArtifactRedraw20 => seed_changed("p", 20, "main/st-1"),
        MountFixture::ArtifactRedraw50 => seed_changed("p", 50, "main/st-1"),
        MountFixture::ArtifactRedraw200 => seed_changed("p", 200, "main/st-1"),
        MountFixture::ArtifactRedraw500 => seed_changed("p", 500, "main/st-1"),
        MountFixture::ArtifactRedrawShaped(shape) => shaped_seed(shape),
        // 前の Step で置いた行と、今の Step（ST-1.5）に入った基準点。処理の前は印が無く、1 段目の `note` の変更で印だけが付く。
        MountFixture::Ch03LeftMarks => vec![
            serde_json::json!({"changed": {
                "at": {"generation": 1, "step": "main/st-1-4"},
                "path": "cards/keep",
                "before": null,
                "after": {"fixture": null, "attrs": {"state": "saved"}},
                "cause": "input",
            }}),
            serde_json::json!({"entered": {"at": {"generation": 1, "step": "main/st-1-5"}}}),
        ],
        MountFixture::ArtifactFold => {
            let mut v = seed_changed("o", 1_100, "main/st-0");
            v.extend(seed_changed("p", 40, "main/st-1"));
            v
        }
        _ => Vec::new(),
    };
    serde_json::from_value(serde_json::Value::Array(values)).ok()
}

/// 教材のバイト列と開始直後の状態から実行環境を作る。`Session::from_state` の唯一の呼び出し（`tests/no_progress.rs`）。
///
/// 開始の節点は教材の `starts[0].node` で、契約の試料の開始状態の節点（`main/st-1`）をそれに合わせる。
/// 既存の教材は先頭が `main/st-1` で、結果は変わらない。節点が教材に無い・`starts` が読めないときは `None`。
fn session_of(ir_bytes: &[u8]) -> Option<Session> {
    session_at(ir_bytes, None)
}

/// [`session_of`] の開始の節点を、`starts` の ID で選べるようにしたもの。`None` は `starts[0]`。
///
/// ID は教材の `starts` から引き、Rust のコードに教材の節点の名前を書かない。ID が無いときは `None`。
fn session_at(ir_bytes: &[u8], start_id: Option<&str>) -> Option<Session> {
    session_with_log(ir_bytes, start_id, Vec::new())
}

/// [`session_at`] に、開始状態のログへ積むイベントを足せるようにしたもの（`Session::from_state` の唯一の呼び出し）。
/// `Control::Begin` を通らないので、開始点の `effects`・案内の水準・省略は反映しない（製品の起動の `begun_at` との意図した差。#2164）。
/// `log` が空なら [`session_at`] と同じ。世界状態はログから導出されるので、積んだ `changed` が左の成果物の行になる。
fn session_with_log(
    ir_bytes: &[u8],
    start_id: Option<&str>,
    log: Vec<fandhe_workshop_core::event::Event>,
) -> Option<Session> {
    let ir = load_ir(ir_bytes).ok()?;
    let value: serde_json::Value = serde_json::from_slice(ir_bytes).ok()?;
    let starts = value.get("starts")?.as_array()?;
    let start = match start_id {
        None => starts.first()?,
        Some(id) => starts
            .iter()
            .find(|s| s.get("id").and_then(serde_json::Value::as_str) == Some(id))?,
    };
    let node = start.get("node")?.as_str()?;
    ir.nodes.iter().any(|n| n.uid == node).then_some(())?;
    let mut state = start_state_at(node)?;
    state.log.extend(log);
    Some(Session::from_state(ir, state))
}

/// 任意の教材（IR の JSON のバイト列）から実行環境を作る（TASK-175 2/2。`load-ir:` が差し替える）。
///
/// 版の違う履歴 15 件の、開く側の教材をブラウザで入れ替えるために使う。IR を読めなければ `Err`（呼び出し側が
/// 理由コードだけを控える。VER-13）、読めても開始の節点が無いときは `Ok(None)`。
#[cfg(feature = "test-hooks")]
pub(crate) fn load_session_from_ir_bytes(ir_bytes: &[u8]) -> Result<Option<Session>, IrLoadError> {
    load_ir(ir_bytes)?;
    Ok(session_of(ir_bytes))
}

/// 巡回する IR（`use` の `enter` の自己参照・2 者の巡回・`exit_to` の 2 者の巡回・1 入力あたりの遷移が少数の巡回）。
/// 作成者向けの検査を通さずに配られた IR の想定で、遷移の上限（SAFE-23）の試験が使う。spec の写しで、編集しない。
#[cfg(feature = "test-hooks")]
const CYCLE_ENTER_SELF_IR: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/untrusted-input-safety/test-data-addendum-3/cycle-ir/cycle-enter-self.json"
));
#[cfg(feature = "test-hooks")]
const CYCLE_ENTER_2_IR: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/untrusted-input-safety/test-data-addendum-3/cycle-ir/cycle-enter-2.json"
));
#[cfg(feature = "test-hooks")]
const CYCLE_EXIT_2_IR: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/untrusted-input-safety/test-data-addendum-3/cycle-ir/cycle-exit-2.json"
));
#[cfg(feature = "test-hooks")]
const CYCLE_D07_IR: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/untrusted-input-safety/test-data-addendum-3/cycle-ir/cycle-d07-flat.json"
));

/// 巡回する IR の試験用の実行環境（遷移の上限の試験。`load-fixture:cycle-*`）。
///
/// 開始の節点は、`enter` の巡回の 2 本は `starts[0]`（通常の Step。試験が `go_to` で巡回の入口へ移す）、
/// `exit_to` の巡回は `starts` の ID `s-exit-2`、1 入力あたりの遷移が少数の対照は ID `s-d07` の節点にする。
/// 読めなければ `None`（呼び出し側は何もしない）。
#[cfg(feature = "test-hooks")]
pub(crate) fn cycle_session(ir: CycleIr) -> Option<Session> {
    match ir {
        CycleIr::EnterSelf => session_at(CYCLE_ENTER_SELF_IR, None),
        CycleIr::Enter2 => session_at(CYCLE_ENTER_2_IR, None),
        CycleIr::Exit2 => session_at(CYCLE_EXIT_2_IR, Some("s-exit-2")),
        CycleIr::D07 => session_at(CYCLE_D07_IR, Some("s-d07")),
    }
}

/// 巡回する IR の種類（試験の設定だけ）。
#[cfg(feature = "test-hooks")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CycleIr {
    /// `enter` が自分を指す。
    EnterSelf,
    /// `enter` が 2 者で巡回する。
    Enter2,
    /// `exit_to` が 2 者で巡回する。
    Exit2,
    /// 巡回していても 1 入力あたりの遷移が少数の対照。
    D07,
}

/// 巡回しない `use` の長い連鎖の試験用の実行環境（遷移の上限の境界。`load-fixture:chain-1000`・`chain-1001`）。
///
/// 埋め込みの教材の `main/st-2`（選択の入力、`confirm: none`）の達成で、`use` の Step `len` 個を `enter` でたどって
/// 最後の Step `main/st-3` に着く。着地は `len + 1` 回で、`len` が 999 なら 1,000 回ちょうど（通る）、1,000 なら
/// 1,001 回（止まる）。`use` の Step は `main/st-3` の複製で、`enter` だけを足す。
#[cfg(feature = "test-hooks")]
pub(crate) fn chain_session(len: usize) -> Option<Session> {
    let mut value: serde_json::Value = serde_json::from_slice(IR).ok()?;
    let nodes = value.get_mut("nodes")?.as_array_mut()?;
    let template = nodes
        .iter()
        .find(|n| n.get("uid").and_then(|u| u.as_str()) == Some("main/st-3"))?
        .clone();
    let first = if len == 0 {
        "main/st-3".to_owned()
    } else {
        "main/u-0".to_owned()
    };
    let entry = nodes
        .iter_mut()
        .find(|n| n.get("uid").and_then(|u| u.as_str()) == Some("main/st-2"))?;
    entry
        .get_mut("step")?
        .as_object_mut()?
        .insert("next".to_owned(), serde_json::json!([{ "to": first }]));
    let mut added = Vec::with_capacity(len);
    for i in 0..len {
        let mut n = template.clone();
        let target = if i + 1 == len {
            "main/st-3".to_owned()
        } else {
            format!("main/u-{}", i + 1)
        };
        let obj = n.as_object_mut()?;
        obj.insert("uid".to_owned(), serde_json::json!(format!("main/u-{i}")));
        obj.insert("enter".to_owned(), serde_json::json!(target));
        obj.get_mut("step")?
            .as_object_mut()?
            .insert("id".to_owned(), serde_json::json!(format!("u-{i}")));
        added.push(n);
    }
    value.get_mut("nodes")?.as_array_mut()?.extend(added);
    session_of(&serde_json::to_vec(&value).ok()?)
}

/// 確認が `answer` の Step を持つ試験用の実行環境（TASK-445 2/2。`load-fixture:answer` が差し替える）。
///
/// 埋め込みの教材の `main/st-1` の確認を、選択肢 2 件（誤り・正解）の `answer` に置き換える。誤答の文面は教材が
/// もともと持つ `rj-decline` を指す。mount の既定の教材（`min-3step`）は、st-1 の `point_at` に依る既存の試験のため変えない。
/// 読めない・節点が無い・`load_ir` を通らないときは `None`（呼び出し側は何もしない）。
#[cfg(feature = "test-hooks")]
pub(crate) fn answer_session() -> Option<Session> {
    let mut value: serde_json::Value = serde_json::from_slice(IR).ok()?;
    let node = value
        .get_mut("nodes")?
        .as_array_mut()?
        .iter_mut()
        .find(|n| n.get("uid").and_then(|u| u.as_str()) == Some("main/st-1"))?;
    node.get_mut("step")?.as_object_mut()?.insert(
        "confirm".to_owned(),
        serde_json::json!({
            "kind": "answer",
            "options": [
                { "id": "opt-wrong", "correct": false, "label": "誤った案" },
                { "id": "opt-right", "correct": true, "label": "正しい案" }
            ],
            "on_wrong": "rj-decline"
        }),
    );
    session_of(&serde_json::to_vec(&value).ok()?)
}

/// 複数の種類のビューを Step ごとに宣言する試験用の実行環境（TASK-470 2/2。`load-fixture:views`）。
///
/// 埋め込みの教材の `views` に `card_list`・`check_list` を足し、各 Step の宣言を次にする。
/// `main/st-1` は file_tree・card_list・check_list（3 種の切り替え）、`main/st-2` は card_list・file_tree
/// （st-1 から移ると既定が変わる）、`main/st-3` は card_list（st-2 から移っても種類が同じ）。
/// `v-files` は契約の試料の操作列が指すため残す。読めない・節点が無いときは `None`。
#[cfg(feature = "test-hooks")]
pub(crate) fn views_session() -> Option<Session> {
    let mut value: serde_json::Value = serde_json::from_slice(IR).ok()?;
    // 宣言の絞り込みを確かめる教材なので `view_tabs: declared` を書く（既定の `all` は 7 種を選べる）。
    value.get_mut("pack")?.as_object_mut()?.insert(
        "left_pane".to_owned(),
        serde_json::json!({"view_tabs": "declared"}),
    );
    let views = value.get_mut("views")?.as_object_mut()?;
    views.insert(
        "v-cards".to_owned(),
        serde_json::json!({"kind": "card_list"}),
    );
    views.insert(
        "v-checks".to_owned(),
        serde_json::json!({"kind": "check_list"}),
    );
    let decl = [
        (
            "main/st-1",
            serde_json::json!(["v-files", "v-cards", "v-checks"]),
        ),
        ("main/st-2", serde_json::json!(["v-cards", "v-files"])),
        ("main/st-3", serde_json::json!(["v-cards"])),
    ];
    for node in value.get_mut("nodes")?.as_array_mut()? {
        let uid = node.get("uid").and_then(|u| u.as_str()).map(str::to_owned);
        if let Some((_, d)) = decl.iter().find(|(u, _)| Some(*u) == uid.as_deref()) {
            node.get_mut("step")?
                .as_object_mut()?
                .insert("views".to_owned(), d.clone());
        }
    }
    session_of(&serde_json::to_vec(&value).ok()?)
}

/// 入力方式が `approval` で、対象つきの「直す」の規則を持つ試験用の実行環境（TASK-447 1/2。`load-fixture:approval`）。
///
/// 埋め込みの教材の `main/st-1` を、対象 2 つ（`t-alpha`・`t-beta`）の「直す」で受付、対象なしの「直す」と
/// 早すぎる「はい」を既存の `rj-decline`（次の行動つき）で拒否する規則に置き換える。確認は `approve`。
/// 規則は細い形（`null` の欄なし）で書く。太い形の読みは core の試験が固定する。
#[cfg(feature = "test-hooks")]
pub(crate) fn approval_session() -> Option<Session> {
    let mut value: serde_json::Value = serde_json::from_slice(IR).ok()?;
    let node = value
        .get_mut("nodes")?
        .as_array_mut()?
        .iter_mut()
        .find(|n| n.get("uid").and_then(|u| u.as_str()) == Some("main/st-1"))?;
    let step = node.get_mut("step")?.as_object_mut()?;
    step.insert(
        "input".to_owned(),
        serde_json::json!({ "kind": "approval" }),
    );
    step.insert(
        "confirm".to_owned(),
        serde_json::json!({ "kind": "approve" }),
    );
    let accept = |id: &str, target: &str| {
        serde_json::json!({
            "id": id,
            "on": { "approval": "revise", "target": target },
            "outcome": { "kind": "accept" }
        })
    };
    let reject = |id: &str, on: serde_json::Value| {
        serde_json::json!({
            "id": id,
            "on": on,
            "outcome": { "kind": "reject", "rejection": "rj-decline" }
        })
    };
    step.insert(
        "rules".to_owned(),
        serde_json::json!([
            accept("r-alpha", "t-alpha"),
            accept("r-beta", "t-beta"),
            reject("r-bare-revise", serde_json::json!({ "approval": "revise" })),
            reject("r-early", serde_json::json!({ "approval": "approve" })),
        ]),
    );
    session_of(&serde_json::to_vec(&value).ok()?)
}

/// 入力方式が `approval` で、「直す」の対象の候補と表示名（誤った候補つき）を宣言した Step の教材（TASK-448 1/2。`load-fixture:approval-candidates`）。
///
/// [`approval_session`] と同じ規則で、`main/st-1` の `input` に候補 3 件（宣言順に t-alpha・t-gamma・t-beta）を表示名つきで足す。
/// `t-gamma` は規則に無い誤った候補で、受付にならず対象なしの「直す」と同じ拒否（`rj-decline`）になる。
#[cfg(feature = "test-hooks")]
pub(crate) fn approval_candidates_session() -> Option<Session> {
    let mut value: serde_json::Value = serde_json::from_slice(IR).ok()?;
    let node = value
        .get_mut("nodes")?
        .as_array_mut()?
        .iter_mut()
        .find(|n| n.get("uid").and_then(|u| u.as_str()) == Some("main/st-1"))?;
    let step = node.get_mut("step")?.as_object_mut()?;
    step.insert(
        "input".to_owned(),
        serde_json::json!({
            "kind": "approval",
            "revise": { "candidates": [
                { "id": "t-alpha", "label": "冒頭の見出し" },
                { "id": "t-gamma", "label": "中ほどの図表" },
                { "id": "t-beta", "label": "末尾の注記" }
            ] }
        }),
    );
    step.insert(
        "confirm".to_owned(),
        serde_json::json!({ "kind": "approve" }),
    );
    let accept = |id: &str, target: &str| {
        serde_json::json!({
            "id": id,
            "on": { "approval": "revise", "target": target },
            "outcome": { "kind": "accept" }
        })
    };
    let reject = |id: &str, on: serde_json::Value| {
        serde_json::json!({
            "id": id,
            "on": on,
            "outcome": { "kind": "reject", "rejection": "rj-decline" }
        })
    };
    step.insert(
        "rules".to_owned(),
        serde_json::json!([
            accept("r-alpha", "t-alpha"),
            accept("r-beta", "t-beta"),
            reject("r-bare-revise", serde_json::json!({ "approval": "revise" })),
            reject("r-early", serde_json::json!({ "approval": "approve" })),
        ]),
    );
    session_of(&serde_json::to_vec(&value).ok()?)
}

/// 差し戻しの Step の次に、再承認の Step を置いた試験用の実行環境（TASK-448 2/2。`load-fixture:approval-reapprove`）。
///
/// 決定 D-69 の形で、差し戻しと再承認を別の Step に分ける（1 Step の `approval` に再承認の語は足さない）。
/// `main/st-1` は [`approval_candidates_session`] と同じ候補 3 件（誤った候補 t-gamma を含む）の差し戻しの Step で、
/// 確認は `none`（差し戻すこと自体が意思表示）。`main/st-2` は候補の宣言なしの再承認の Step で、「はい」だけが受付になり、
/// 対象なしの「直す」と「いいえ」は拒否になる。`next` は元の教材のまま（st-1 → st-2 → st-3）。
#[cfg(feature = "test-hooks")]
pub(crate) fn approval_reapprove_session() -> Option<Session> {
    let mut value: serde_json::Value = serde_json::from_slice(IR).ok()?;
    for n in value.get_mut("nodes")?.as_array_mut()? {
        let uid = n.get("uid").and_then(|u| u.as_str()).map(str::to_owned);
        let step = n.get_mut("step")?.as_object_mut()?;
        match uid.as_deref() {
            Some("main/st-1") => {
                step.insert(
                    "input".to_owned(),
                    serde_json::json!({
                        "kind": "approval",
                        "revise": { "candidates": [
                            { "id": "t-alpha", "label": "冒頭の見出し" },
                            { "id": "t-gamma", "label": "中ほどの図表" },
                            { "id": "t-beta", "label": "末尾の注記" }
                        ] }
                    }),
                );
                step.insert("confirm".to_owned(), reapprove_confirm_none());
                step.insert(
                    "rules".to_owned(),
                    serde_json::json!([
                        approval_accept(
                            "r-alpha",
                            serde_json::json!({ "approval": "revise", "target": "t-alpha" })
                        ),
                        approval_accept(
                            "r-beta",
                            serde_json::json!({ "approval": "revise", "target": "t-beta" })
                        ),
                        approval_reject_with(
                            "r-bare-revise",
                            serde_json::json!({ "approval": "revise" }),
                            "rj-decline"
                        ),
                        approval_reject_with(
                            "r-early",
                            serde_json::json!({ "approval": "approve" }),
                            "rj-decline"
                        ),
                        approval_reject_with(
                            "r-reject",
                            serde_json::json!({ "approval": "reject" }),
                            "rj-decline"
                        ),
                    ]),
                );
            }
            Some("main/st-2") => {
                step.insert(
                    "input".to_owned(),
                    serde_json::json!({ "kind": "approval" }),
                );
                step.insert("confirm".to_owned(), reapprove_confirm_none());
                step.insert("rules".to_owned(), reapprove_rules("rj-decline"));
            }
            _ => {}
        }
    }
    session_of(&serde_json::to_vec(&value).ok()?)
}

/// 確認なし（`none`）の宣言。差し戻し・再承認の Step で、操作そのものが意思表示であることを理由に書く。
fn reapprove_confirm_none() -> serde_json::Value {
    serde_json::json!({ "kind": "none", "reason": "操作そのものが意思表示のため、別の確認を置かない。" })
}

/// 再承認の Step の規則（細い形）。「はい」だけが受付で、対象なしの「直す」と「いいえ」は `rejection` で拒否する。
fn reapprove_rules(rejection: &str) -> serde_json::Value {
    serde_json::json!([
        approval_accept("r-reapprove", serde_json::json!({ "approval": "approve" })),
        approval_reject_with(
            "r-revise-again",
            serde_json::json!({ "approval": "revise" }),
            rejection
        ),
        approval_reject_with(
            "r-reject-again",
            serde_json::json!({ "approval": "reject" }),
            rejection
        ),
    ])
}

/// 受付になる規則（細い形）。`on` は承認の操作の条件。
fn approval_accept(id: &str, on: serde_json::Value) -> serde_json::Value {
    serde_json::json!({ "id": id, "on": on, "outcome": { "kind": "accept" } })
}

/// `rejection` の拒否の ID で拒否する規則（細い形）。
fn approval_reject_with(id: &str, on: serde_json::Value, rejection: &str) -> serde_json::Value {
    serde_json::json!({
        "id": id,
        "on": on,
        "outcome": { "kind": "reject", "rejection": rejection }
    })
}

/// 入力方式が `ui_action` の Step を持つ試験用の実行環境（TASK-450 1/3。`load-fixture:ui-action`）。
///
/// 埋め込みの教材の `main/st-2` を、対象 `v-files` の `notes/draft` を指すと受付になる `ui_action` に置き換える。
/// 確認は `none` のままで、受付がそのまま達成になる。`notes/draft` は st-1 の受付が作る行で、st-2 は `v-files` を
/// 宣言しているため、st-2 に入った時点で左の行は指せる行になる。規則は細い形で書く。
#[cfg(feature = "test-hooks")]
pub(crate) fn ui_action_session() -> Option<Session> {
    let mut value: serde_json::Value = serde_json::from_slice(IR).ok()?;
    let node = value
        .get_mut("nodes")?
        .as_array_mut()?
        .iter_mut()
        .find(|n| n.get("uid").and_then(|u| u.as_str()) == Some("main/st-2"))?;
    let step = node.get_mut("step")?.as_object_mut()?;
    step.insert(
        "input".to_owned(),
        serde_json::json!({
            "kind": "ui_action",
            "targets": [{ "view": "v-files", "path": "notes/draft" }]
        }),
    );
    step.insert(
        "rules".to_owned(),
        serde_json::json!([{
            "id": "r-point",
            "on": { "ui": { "view": "v-files", "path": "notes/draft" } },
            "outcome": { "kind": "accept" }
        }]),
    );
    session_of(&serde_json::to_vec(&value).ok()?)
}

/// 契約の試料の開始状態が現在の Step とする節点。
const SAMPLE_START: &str = "main/st-1";

/// 契約の試料の開始状態の節点を `node` に置き換えた状態。試料の `current`・`status` の鍵・入口の写しの同じ欄が対象で、
/// 他の欄は変えない。`node` は教材の `starts[0].node`（埋め込みで外から入らない）で、JSON の文字列として組み立て直す。
fn start_state_at(node: &str) -> Option<SessionState> {
    let value: serde_json::Value = serde_json::from_slice(SAMPLE).ok()?;
    let initial = value.get("initial")?;
    let from = serde_json::to_string(SAMPLE_START).ok()?;
    let to = serde_json::to_string(node).ok()?;
    let text = serde_json::to_string(initial).ok()?.replace(&from, &to);
    let mut state: SessionState = serde_json::from_str(&text).ok()?;
    // 開始の節点は `use` の Step にしない前提で、切り身の鍵は `uid.root()` で足りる（呼び出しの Step の持ち主は `owner_of`。MOD-3）。
    // 切り身の鍵は Step の実体の根（`main` か、入れ子の実体の ID）。節点が `main` の外にあるときは鍵も合わせる
    // （合わせないと、開始の Step の状態を引けず、入力が受け付けられない）。
    let uid = StepUid(node.to_owned());
    let root = uid.root();
    let main = StepUid(SAMPLE_START.to_owned()).root();
    if root != main {
        if let Some(slice) = state.run.slices.remove(&main) {
            state.run.slices.insert(root.clone(), slice);
        }
        if let Some(entry) = state.entry.as_mut() {
            if let Some(slice) = entry.run.slices.remove(&main) {
                entry.run.slices.insert(root, slice);
            }
        }
    }
    Some(state)
}

/// ツリーの試料の 1 行。`(id, depth, kind, before, after)`。値は汎用のダミーの文字列で、教材固有の語を使わない。
#[cfg(target_arch = "wasm32")]
type TreeSpec = (
    &'static str,
    u8,
    crate::artifact_view::RowKind,
    Option<&'static str>,
    Option<&'static str>,
);

/// ファイルツリーの試料。追加・削除の行を含み、後の状態で 6 行が出る。
#[cfg(target_arch = "wasm32")]
const FILE_TREE_SPECS: [TreeSpec; 6] = {
    use crate::artifact_view::RowKind::{Dir, File};
    [
        ("d-a", 0, Dir, Some("dir-a"), Some("dir-a")),
        ("f-a1", 1, File, Some("file-a1"), Some("file-a1")),
        ("d-a2", 1, Dir, Some("dir-a2"), Some("dir-a2")),
        ("f-a2x", 2, File, None, Some("file-a2x")),
        ("f-b", 0, File, Some("file-b"), Some("file-b")),
        ("f-old", 0, File, Some("file-old"), None),
    ]
};

/// タスクツリーの試料。後の状態で 5 行が出る。
#[cfg(target_arch = "wasm32")]
const TASK_TREE_SPECS: [TreeSpec; 5] = {
    use crate::artifact_view::RowKind::Task;
    [
        ("t-1", 0, Task, Some("task-1"), Some("task-1")),
        ("t-11", 1, Task, Some("task-11"), Some("task-11")),
        ("t-12", 1, Task, Some("task-12"), Some("task-12")),
        ("t-2", 0, Task, Some("task-2"), Some("task-2")),
        ("t-21", 1, Task, Some("task-21"), Some("task-21")),
    ]
};

/// ツリーの試料を、後の状態・指定の変種で描いた HTML 文字列にする（`debug_render_tree` の実体）。
///
/// `kind` はツリーの種類（`file_tree`・`task_tree`）、`variant` は `a`・`b`。どれかが範囲外、または描けなければ `None`。
/// 試料は埋め込みで、外からのデータは受け取らない。行の項目は `tree_attrs` の属性を `view()` の側で直接書く（F-2）。
#[cfg(target_arch = "wasm32")]
pub(crate) fn render_tree_sample(kind: &str, variant: &str) -> Option<String> {
    use crate::artifact_view::{
        tree_view_list, Cell, Phase, Row, RowId, Variant, ViewKind, ROW_ATTR,
    };
    use crate::tree_attrs::shown_tree_attrs;
    use fandhe_frontend_core::{el, render, text};

    let kind = ViewKind::parse(kind).filter(|k| k.is_tree())?;
    let variant = match variant {
        "a" => Variant::A,
        "b" => Variant::B,
        _ => return None,
    };
    let specs: &[TreeSpec] = match kind {
        ViewKind::FileTree => &FILE_TREE_SPECS,
        _ => &TASK_TREE_SPECS,
    };
    let cell = |s: &str| Cell {
        label: s.to_owned(),
        ..Cell::default()
    };
    let rows: Vec<Row<Cell>> = specs
        .iter()
        .map(|&(id, depth, k, before, after)| {
            Row::new(
                RowId::new(id).ok()?,
                depth,
                k,
                before.map(cell),
                after.map(cell),
            )
            .ok()
        })
        .collect::<Option<_>>()?;
    let attrs = shown_tree_attrs(&rows, Phase::After);
    let items = rows
        .iter()
        .zip(attrs)
        .filter_map(|(row, tree)| {
            let shown = row.shown(Phase::After)?;
            let mut a: Vec<(&str, &str)> = vec![(ROW_ATTR, row.id().as_str())];
            // 変種 (a) は対照で、木の属性を付けない。
            let owned = tree.filter(|_| variant == Variant::B);
            if let Some(t) = &owned {
                a.extend(t.pairs());
            }
            Some((
                format!("k{}", row.id().as_str()),
                el("li", a, vec![text(&shown.content.label)]),
            ))
        })
        .collect();
    let node = tree_view_list("ul", kind, variant, true, items).ok()?;
    Some(render(&node))
}

/// 契約の試料の「2 周分」の履歴。書き出しの試験（TASK-330 1/2）が使う。
#[cfg(any(target_arch = "wasm32", test))]
const TWO_ROUNDS: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/contract/history/two-rounds.json"
));

/// 2 周分の履歴の包みを返す。`Session` を作らず、読み込みの入口（段 1〜5）だけで読む。読めなければ `None`。
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) fn two_rounds_envelope(
) -> Option<fandhe_workshop_core::history_envelope::SessionEnvelope> {
    use fandhe_workshop_core::history_load::{parse_history_envelope, parse_history_json};
    parse_history_envelope(parse_history_json(TWO_ROUNDS).ok()?).ok()
}

/// 開ける履歴の包みを返す（TASK-330 2/2）。
///
/// 契約の試料（2 周分）の `ops` を、試験の教材と開始直後の状態に適用し直し、得た状態を写しにして包み直す。
/// 試料そのままの写しは再読み込みの意味の実装前の値で、読み込みの段 8 で `replay_mismatch` になるため使えない。
/// 試料の進行の宛先の回は試料の手で組んだログの添字で、この教材で適用し直したログとは合わない（そのままでは `Stale`）ため、
/// `replay_legacy` で回をその時点の処理中の回に埋め直して適用し、埋めた `ops` で包む（#2217）。
/// 受講中に記録した `ops` ではなく、試料を適用し直したものである（ホストは受講中の `ops` を記録するが、この試料は受講中の記録ではない）。
/// 2 周分・停止・保存・再読み込みを含むため、復習・チェックポイント・世界状態は空でない。
#[cfg(target_arch = "wasm32")]
pub(crate) fn loadable_envelope() -> Option<fandhe_workshop_core::history_envelope::SessionEnvelope>
{
    use fandhe_workshop_core::history_envelope::build_envelope;
    use fandhe_workshop_core::history_replay::replay_legacy;

    let ir = load_ir(IR).ok()?;
    let env = two_rounds_envelope()?;
    let (state, ops) = replay_legacy(&ir, start_state_at(SAMPLE_START)?, &env.ops).ok()?;
    build_envelope(&ir, &env.start, ops, state).ok()
}

/// 10MB に近い履歴の合成の種類（TASK-166・SAFE-31）。`large_loadable_envelope` が完全一致で受ける。
#[cfg(any(target_arch = "wasm32", test))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LargeKind {
    /// 秘密情報の形の接頭辞を含まない ASCII の文。
    Plain,
    /// 接頭辞の候補が密に現れるが、長さ・枠を満たさず検出には掛からない文（走査の最悪側）。
    Dense,
    /// `Plain` の中ほどの 1 件にだけ、検出に掛かる値を置く対照。
    Marker,
}

#[cfg(any(target_arch = "wasm32", test))]
impl LargeKind {
    /// 試験用の口が渡す名前から種類を引く。完全一致だけを受け、未知の名前は `None`。
    pub(crate) fn from_name(name: &str) -> Option<Self> {
        match name {
            "plain" => Some(Self::Plain),
            "dense" => Some(Self::Dense),
            "marker" => Some(Self::Marker),
            _ => None,
        }
    }
}

/// 合成の送信 1 件の文字数と件数。直列化した大きさが 9.5MiB〜10MiB に入るように決めた値
/// （単体試験が範囲を縛る）。受け付けられない入力は状態の写しにも残るため、本文は履歴の中に 2 回入る。1 件は `MAX_INPUT_CODE_POINTS` より十分に小さい。
#[cfg(any(target_arch = "wasm32", test))]
const LARGE_OP_CHARS: usize = 8_000;
#[cfg(any(target_arch = "wasm32", test))]
const LARGE_OP_COUNT: usize = 620;

/// 送信 1 件の合成の本文。乱数は使わず、`index` だけで決まる。
#[cfg(any(target_arch = "wasm32", test))]
fn large_op_text(kind: LargeKind, index: usize) -> String {
    // 接頭辞は 1 つの文字列に連続させない（完成した値の形を repo に置かない）。
    let dense: [String; 10] = [
        format!("{}{} short", "ey", "J"),
        format!("{}{}//x", "ht", "tp:"),
        format!("{}{} x", "-----BEG", "IN "),
        format!("{}{}ZZ", "AK", "IA"),
        format!("{}{}ab", "sk", "-"),
        format!("{}{}b-1", "xo", "x"),
        format!("{}{}=k", "aws_secret_", "access_key"),
        format!("{}{}x", "sk", "_live_"),
        format!("{}{}://u", "my", "sql"),
        format!("{}{}x", "AI", "za"),
    ];
    let mut out = String::with_capacity(LARGE_OP_CHARS + 32);
    let mut n = index;
    while out.len() < LARGE_OP_CHARS {
        match kind {
            LargeKind::Dense => out.push_str(&dense[n % dense.len()]),
            _ => out.push_str("the quick brown fox jumps over the lazy dog"),
        }
        out.push_str(&format!(" note {n} "));
        n += 1;
    }
    out.truncate(LARGE_OP_CHARS);
    if kind == LargeKind::Marker && index == LARGE_OP_COUNT / 2 {
        // 検出に掛かる 1 件。部品から実行時に組み立てる。
        let value = format!(
            "{}{}{}-{}-{}",
            "xo",
            "xb-",
            "1".repeat(12),
            "2".repeat(12),
            "a".repeat(24)
        );
        out.replace_range(0..value.len(), &value);
    }
    out
}

/// 10MB に近い開ける包みを返す（TASK-166・SAFE-31）。
///
/// 契約の試料（2 周分）の `ops` の後ろに、合成の送信を `LARGE_OP_COUNT` 件足し、適用し直して包み直す
/// （写しが一致するので、読み込みの段 8 で `replay_mismatch` にならない）。UI から送信を重ねて伸ばさないのは、
/// 送信のたびに履歴の全体を再直列化・再検査するため、準備の費用が二次になるから。受講者のデータではない。
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) fn large_loadable_envelope(
    kind: LargeKind,
) -> Option<fandhe_workshop_core::history_envelope::SessionEnvelope> {
    use fandhe_workshop_core::history_envelope::build_envelope;
    use fandhe_workshop_core::history_replay::replay_legacy;
    use fandhe_workshop_core::ops_record::SessionOp;

    let ir = load_ir(IR).ok()?;
    let env = two_rounds_envelope()?;
    let mut ops = env.ops;
    ops.extend((0..LARGE_OP_COUNT).map(|i| SessionOp::Submit(large_op_text(kind, i))));
    let (state, ops) = replay_legacy(&ir, start_state_at(SAMPLE_START)?, &ops).ok()?;
    build_envelope(&ir, &env.start, ops, state).ok()
}

/// ちょうど `n` 件の `ops` を持つ、開ける履歴の包み（TASK-156・SAFE-19）。
///
/// 試料の `ops` の後ろに、本文が `text_len` 文字の誤った入力の送信を `n` 件になるまで足し、適用し直して包み直す
/// （写しが一致するので段 8 で `replay_mismatch` にならない）。試料の件数より少ない `n` は `None` を返し、
/// 黙って別の件数にしない。受講者のデータではない。
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) fn ops_count_loadable_envelope(
    n: usize,
    text_len: usize,
) -> Option<fandhe_workshop_core::history_envelope::SessionEnvelope> {
    use fandhe_workshop_core::history_envelope::build_envelope;
    use fandhe_workshop_core::history_replay::replay_legacy;
    use fandhe_workshop_core::ops_record::SessionOp;

    let ir = load_ir(IR).ok()?;
    let env = two_rounds_envelope()?;
    let mut ops = env.ops;
    if n < ops.len() {
        return None;
    }
    let text = format!("/{}", "z".repeat(text_len));
    while ops.len() < n {
        ops.push(SessionOp::Submit(text.clone()));
    }
    let (state, ops) = replay_legacy(&ir, start_state_at(SAMPLE_START)?, &ops).ok()?;
    build_envelope(&ir, &env.start, ops, state).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 件数指定の履歴はちょうどその件数で開ける形になる() {
        use fandhe_workshop_core::history_limit::check_save;
        for n in [19_990, 20_000] {
            let env = ops_count_loadable_envelope(n, 16).expect("envelope");
            assert_eq!(env.ops.len(), n);
            let bytes = fandhe_workshop_core::history_export::export_bytes(&env).unwrap();
            assert!(check_save(bytes.len(), env.ops.len()).is_ok(), "{n}");
        }
        assert!(ops_count_loadable_envelope(0, 16).is_none());
    }

    #[test]
    fn 完全一致のクエリだけが_8_step_の教材を選ぶ() {
        assert_eq!(
            mount_fixture_from_search("?fixture=reload-points"),
            MountFixture::ReloadPoints
        );
        for other in [
            "",
            "?",
            "?fixture=",
            "?fixture=unknown",
            "?fixture=reload-points&x=1",
            "?x=1&fixture=reload-points",
            "?fixture=reload-points2",
            "?fixture=Reload-Points",
            "fixture=reload-points",
            "?tick=5",
        ] {
            assert_eq!(
                mount_fixture_from_search(other),
                MountFixture::Default,
                "{other}"
            );
        }
    }

    #[test]
    fn 完全一致のクエリだけが入力欄なしの教材を選ぶ() {
        assert_eq!(
            mount_fixture_from_search("?fixture=no-input"),
            MountFixture::NoInput
        );
        for other in [
            "?fixture=no-input&x=1",
            "?x=1&fixture=no-input",
            "?fixture=no-input2",
            "?fixture=No-Input",
            "fixture=no-input",
        ] {
            assert_eq!(
                mount_fixture_from_search(other),
                MountFixture::Default,
                "{other}"
            );
        }
    }

    #[test]
    fn 入力欄なしの教材は鍵が別で入力欄なしを宣言する() {
        let a = mount_session(MountFixture::Default).unwrap();
        let b = mount_session(MountFixture::NoInput).unwrap();
        assert_ne!(a.ir().pack.id, b.ir().pack.id);
        assert_eq!(b.ir().nodes.len(), 3);
        let profile =
            fandhe_workshop_contract::profile::read_profile(b.ir().pack.profile.as_ref()).unwrap();
        assert_eq!(
            profile.input_field,
            fandhe_workshop_contract::profile::InputFieldMode::Hidden
        );
    }

    #[test]
    fn 章の移動の教材は_final_が3か所と開始点4件で読める() {
        assert_eq!(
            mount_fixture_from_search("?fixture=ch0-3-chapters"),
            MountFixture::Ch03Chapters
        );
        assert_eq!(
            mount_fixture_from_search("?fixture=ch0-3-chapters&x=1"),
            MountFixture::Default
        );
        let ir = load_ir(&ch03_chapters_ir_bytes().unwrap()).unwrap();
        let finals: Vec<&str> = ir
            .nodes
            .iter()
            .filter(|n| n.step.is_final)
            .map(|n| n.uid.as_str())
            .collect();
        assert!(finals.contains(&"main/st-0-2c") && finals.contains(&"main/st-1-6"));
        assert!(finals.contains(&"main/st-2-8"));
        assert_eq!(ir.starts.len(), 4);
        assert!(mount_session(MountFixture::Ch03Chapters).is_some());
    }

    #[test]
    fn 絞った教材は範囲外の章のノードを持ち開始点には含めない() {
        for (q, f) in [
            ("?fixture=ch0-3-trial", MountFixture::Ch03Trial),
            ("?fixture=ch0-4-full", MountFixture::Ch04Full),
        ] {
            assert_eq!(mount_fixture_from_search(q), f);
            assert_eq!(
                mount_fixture_from_search(&format!("{q}&x=1")),
                MountFixture::Default
            );
            assert!(mount_session(f).is_some());
        }
        let trial = load_ir(&ch03_trial_ir_bytes(false).unwrap()).unwrap();
        let full = load_ir(&ch03_trial_ir_bytes(true).unwrap()).unwrap();
        for ir in [&trial, &full] {
            assert!(ir
                .nodes
                .iter()
                .any(|n| n.uid == OUT_OF_RANGE_NODE && n.unit == "ch-4"));
        }
        assert_eq!(trial.starts.len(), 4);
        assert!(!trial.starts.iter().any(|s| s.node == OUT_OF_RANGE_NODE));
        assert_eq!(full.starts.len(), 5);
        assert!(full.starts.iter().any(|s| s.id == OUT_OF_RANGE_START_ID));
        assert_ne!(trial.pack.id, full.pack.id);
        assert_ne!(trial.pack.id, "ch0-3-chapters");
    }

    #[test]
    fn 完全一致のクエリだけが_ch4_9_の教材を選び_先頭は_ch_4_の先頭() {
        assert_eq!(
            mount_fixture_from_search("?fixture=ch4-9"),
            MountFixture::Ch49
        );
        for other in [
            "?fixture=ch4-9&x=1",
            "?x=1&fixture=ch4-9",
            "?fixture=ch4-9x",
            "?fixture=Ch4-9",
            "?fixture=ch4_9",
            "fixture=ch4-9",
        ] {
            assert_eq!(
                mount_fixture_from_search(other),
                MountFixture::Default,
                "{other}"
            );
        }
        let s = mount_session(MountFixture::Ch49).unwrap();
        assert_eq!(s.state().run.current.as_ref().unwrap().0, "main/st-4-1a");
        let ir = load_ir(CH49_IR).unwrap();
        assert_eq!(ir.starts.len(), 6);
        assert!(!ir.starts.iter().any(|st| st.id == "s-10-1"));
    }

    #[test]
    fn 完全一致のクエリだけが_ch0_3_の教材を選ぶ() {
        assert_eq!(
            mount_fixture_from_search("?fixture=ch0-3"),
            MountFixture::Ch03
        );
        for other in [
            "?fixture=ch0-3&x=1",
            "?x=1&fixture=ch0-3",
            "?fixture=ch0-3x",
            "?fixture=Ch0-3",
            "?fixture=ch0_3",
            "fixture=ch0-3",
        ] {
            assert_eq!(
                mount_fixture_from_search(other),
                MountFixture::Default,
                "{other}"
            );
        }
    }

    #[test]
    fn 通しの教材は鍵が別で_20_step_を持ち先頭の_step_から始まる() {
        let a = mount_session(MountFixture::Default).unwrap();
        let b = mount_session(MountFixture::Ch03).unwrap();
        assert_ne!(a.ir().pack.id, b.ir().pack.id);
        assert_eq!(b.ir().nodes.len(), 20);
        let s = b.state();
        let uid = s.run.current.as_ref().unwrap();
        assert_eq!(uid.0, "main/st-0-1");
        assert_eq!(s.run.slices[&uid.root()].status.len(), 1);
        assert_eq!(s.entry.as_ref().unwrap().run.current.as_ref(), Some(uid));
    }

    #[test]
    fn 完全一致のクエリだけが未来の_ir_の教材を選ぶ() {
        assert_eq!(
            mount_fixture_from_search("?fixture=future-ir-format"),
            MountFixture::FutureFormat
        );
        assert_eq!(
            mount_fixture_from_search("?fixture=future-ir-field"),
            MountFixture::FutureField
        );
        for other in [
            "?fixture=future-ir-format&x=1",
            "?x=1&fixture=future-ir-field",
            "?fixture=future-ir-format2",
            "?fixture=Future-Ir-Field",
            "fixture=future-ir-field",
        ] {
            assert_eq!(
                mount_fixture_from_search(other),
                MountFixture::Default,
                "{other}"
            );
        }
    }

    #[test]
    fn 未来の_ir_は既定と同じ鍵で未知の欄を持ち断られる() {
        let default_id = mount_session(MountFixture::Default)
            .unwrap()
            .ir()
            .pack
            .id
            .clone();
        for kind in [FutureIr::Format, FutureIr::Field] {
            let bytes = future_ir_bytes(kind).unwrap();
            let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
            assert_eq!(value["pack"]["id"], default_id.as_str());
            assert_eq!(value["future_v3_x"], FUTURE_SENTINEL);
        }
        assert_eq!(
            mount_refusal(MountFixture::FutureFormat),
            Some(IrLoadError::FormatVersion(3))
        );
        assert!(matches!(
            mount_refusal(MountFixture::FutureField),
            Some(IrLoadError::Json(_))
        ));
        assert_eq!(mount_refusal(MountFixture::Default), None);
        assert!(mount_session(MountFixture::FutureFormat).is_none());
        assert!(mount_session(MountFixture::FutureField).is_none());
    }

    #[test]
    fn 完全一致のクエリだけが章の教材を選ぶ() {
        assert_eq!(
            mount_fixture_from_search("?fixture=chapter-a"),
            MountFixture::ChapterA
        );
        assert_eq!(
            mount_fixture_from_search("?fixture=chapter-b"),
            MountFixture::ChapterB
        );
        for other in [
            "?fixture=chapter-a&x=1",
            "?x=1&fixture=chapter-b",
            "?fixture=chapter-a2",
            "?fixture=Chapter-B",
            "?fixture=chapter-",
            "fixture=chapter-a",
        ] {
            assert_eq!(
                mount_fixture_from_search(other),
                MountFixture::Default,
                "{other}"
            );
        }
    }

    #[test]
    fn 章の教材は同じ教材の_id_で開始点と内容のハッシュと鍵が違う() {
        use fandhe_workshop_contract::storage::{DeliveryScope, HistoryKey};
        let a = mount_session(MountFixture::ChapterA).unwrap();
        let b = mount_session(MountFixture::ChapterB).unwrap();
        let d = mount_session(MountFixture::Default).unwrap();
        assert_eq!(a.ir().pack.id, CHAPTER_PACK_ID);
        assert_eq!(a.ir().pack.id, b.ir().pack.id);
        assert_ne!(a.ir().starts[0].id, b.ir().starts[0].id);
        assert_ne!(
            fandhe_workshop_contract::content_hash::content_hash(a.ir()).unwrap(),
            fandhe_workshop_contract::content_hash::content_hash(b.ir()).unwrap()
        );
        assert_eq!(a.state().run.current.as_ref().unwrap().0, "main/st-1");
        assert_eq!(b.state().run.current.as_ref().unwrap().0, "main/st-4");
        let scope = DeliveryScope::named("site");
        let ka = HistoryKey::from_ir(scope.clone(), a.ir()).unwrap().render();
        let kb = HistoryKey::from_ir(scope.clone(), b.ir()).unwrap().render();
        let kd = HistoryKey::from_ir(scope.clone(), d.ir()).unwrap().render();
        let prefix = fandhe_workshop_contract::storage::pack_prefix(&scope, CHAPTER_PACK_ID);
        assert_ne!(ka, kb);
        assert_ne!(ka, kd);
        assert_ne!(kb, kd);
        assert!(ka.starts_with(&prefix) && kb.starts_with(&prefix));
    }

    #[test]
    fn 完全一致のクエリだけが版を変えた章_a_を選ぶ() {
        assert_eq!(
            mount_fixture_from_search("?fixture=chapter-a-next"),
            MountFixture::ChapterANext
        );
        for other in [
            "?fixture=chapter-a-next&x=1",
            "?fixture=chapter-a-nex",
            "?fixture=Chapter-a-next",
            "fixture=chapter-a-next",
        ] {
            assert_eq!(
                mount_fixture_from_search(other),
                MountFixture::Default,
                "{other}"
            );
        }
    }

    #[test]
    fn 版を変えた章_a_は鍵が同じで版と内容のハッシュが違う() {
        use fandhe_workshop_contract::storage::{DeliveryScope, HistoryKey};
        let a = mount_session(MountFixture::ChapterA).unwrap();
        let n = mount_session(MountFixture::ChapterANext).unwrap();
        assert_ne!(a.ir().pack.version, n.ir().pack.version);
        assert_ne!(a.ir().pack.title, n.ir().pack.title);
        assert_ne!(
            fandhe_workshop_contract::content_hash::content_hash(a.ir()).unwrap(),
            fandhe_workshop_contract::content_hash::content_hash(n.ir()).unwrap()
        );
        let scope = DeliveryScope::named("site");
        assert_eq!(
            HistoryKey::from_ir(scope.clone(), a.ir()).unwrap().render(),
            HistoryKey::from_ir(scope, n.ir()).unwrap().render()
        );
    }

    #[test]
    fn 既定の教材の開始状態は試料の節点のままである() {
        let a = mount_session(MountFixture::Default).unwrap();
        let uid = a.state().run.current.as_ref().unwrap().clone();
        assert_eq!(uid.0, SAMPLE_START);
    }

    #[test]
    fn 選んだ教材は鍵が別で_8_step_を持つ() {
        let a = mount_session(MountFixture::Default).unwrap();
        let b = mount_session(MountFixture::ReloadPoints).unwrap();
        assert_ne!(a.ir().pack.id, b.ir().pack.id);
        assert_eq!(b.ir().nodes.len(), 8);
    }

    fn large_text(kind: LargeKind) -> String {
        let env = large_loadable_envelope(kind).expect("large envelope");
        String::from_utf8(fandhe_workshop_core::history_export::export_bytes(&env).unwrap())
            .unwrap()
    }

    #[test]
    fn 大きい履歴は保存の上限の内側で_9_5mib_以上になる() {
        use fandhe_workshop_core::history_limit::check_save;
        for kind in [LargeKind::Plain, LargeKind::Dense, LargeKind::Marker] {
            let env = large_loadable_envelope(kind).unwrap();
            let bytes = fandhe_workshop_core::history_export::export_bytes(&env).unwrap();
            assert!(
                (9_961_472..=10_485_760).contains(&bytes.len()),
                "{kind:?}: {}",
                bytes.len()
            );
            assert!(env.ops.len() <= 20_000);
            assert!(check_save(bytes.len(), env.ops.len()).is_ok(), "{kind:?}");
        }
    }

    #[test]
    fn plain_と_dense_は検出が_0_件で_marker_は_1_形だけ() {
        use fandhe_workshop_core::secret_scan::scan_json_text;
        assert!(scan_json_text(&large_text(LargeKind::Plain)).is_empty());
        assert!(scan_json_text(&large_text(LargeKind::Dense)).is_empty());
        // 同じ値が `ops` と状態の写しの 2 か所に入るため、検出は 1 件とは限らない。形は 1 つだけである。
        let found = scan_json_text(&large_text(LargeKind::Marker));
        assert!(!found.is_empty());
        assert_eq!(
            fandhe_workshop_core::secret_scan::shapes_of(&found),
            vec![fandhe_workshop_core::secret_scan::SecretShape::SlackToken]
        );
    }

    #[test]
    fn 大きい履歴の種類は完全一致の名前だけを受ける() {
        assert_eq!(LargeKind::from_name("plain"), Some(LargeKind::Plain));
        assert_eq!(LargeKind::from_name("dense"), Some(LargeKind::Dense));
        assert_eq!(LargeKind::from_name("marker"), Some(LargeKind::Marker));
        for other in ["", "Plain", "plain ", "marker2", "x"] {
            assert_eq!(LargeKind::from_name(other), None, "{other:?}");
        }
    }

    #[test]
    fn 代役の受け口は_receptor_probe_の完全一致の_1_件だけで有効になる() {
        for q in [
            "?receptor=probe",
            "?fixture=ch0-3-links&receptor=probe",
            "?receptor=probe&fixture=ch0-3-links&start=s-1-4",
        ] {
            assert!(receptor_probe_requested(q), "{q:?}");
        }
        for q in [
            "",
            "?",
            "receptor=probe",
            "?receptor=",
            "?receptor=PROBE",
            "?receptor=probe ",
            "?receptor=on",
            "?receptor=probe&receptor=probe",
            "?receptor=probe&receptor=x",
            "?xreceptor=probe",
            "?Receptor=probe",
            "?fixture=ch0-3-links",
        ] {
            assert!(!receptor_probe_requested(q), "{q:?}");
        }
    }

    #[test]
    fn start_の対だけは取り除いて完全一致で教材を選ぶ() {
        for (q, want) in [
            ("?fixture=multi-start", MountFixture::MultiStart),
            ("?fixture=multi-start&start=s-4", MountFixture::MultiStart),
            ("?start=s-4&fixture=multi-start", MountFixture::MultiStart),
            (
                "?fixture=multi-start&start=a&start=b",
                MountFixture::MultiStart,
            ),
            ("?fixture=chapter-a&start=s-1", MountFixture::ChapterA),
            ("?fixture=ch0-3-links", MountFixture::Ch03Links),
            ("?fixture=ch0-3-left-marks", MountFixture::Ch03LeftMarks),
            ("?fixture=ch0-3-links&start=s-2-1", MountFixture::Ch03Links),
            ("?start=s-2-1&fixture=ch0-3-links", MountFixture::Ch03Links),
            (
                "?fixture=ch0-3-links&start=s-2-1&x=1",
                MountFixture::Default,
            ),
            ("?start=s-4", MountFixture::Default),
            ("?start=", MountFixture::Default),
            // 代役の受け口の有効化の対（TASK-191 2/2）は教材の選択を妨げない。
            (
                "?fixture=ch0-3-links&receptor=probe",
                MountFixture::Ch03Links,
            ),
            (
                "?receptor=probe&fixture=ch0-3-links&start=s-1-4",
                MountFixture::Ch03Links,
            ),
            ("?receptor=probe", MountFixture::Default),
            // start 以外の余分なキー・大文字違いは既定に倒す（既存の否定と同じ）。
            ("?fixture=multi-start&start=s-4&x=1", MountFixture::Default),
            ("?x=1&fixture=multi-start&start=s-4", MountFixture::Default),
            ("?fixture=multi-start&Start=s-4", MountFixture::Default),
            ("?fixture=multi-start&xstart=s-4", MountFixture::Default),
            ("fixture=multi-start&start=s-4", MountFixture::Default),
        ] {
            assert_eq!(mount_fixture_from_search(q), want, "{q}");
        }
    }

    fn current_node(s: &Session) -> String {
        s.state().run.current.as_ref().map(|u| u.0.clone()).unwrap()
    }

    #[test]
    fn 開始点の指定で開く_step_が変わる() {
        let (first, id) = mount_session_at(MountFixture::MultiStart, None)
            .unwrap()
            .unwrap();
        assert_eq!(
            (id.as_str(), current_node(&first).as_str()),
            ("s-1", "main/st-1")
        );
        for (want_id, want_node) in MULTI_START_POINTS {
            let (s, id) = mount_session_at(MountFixture::MultiStart, Some(want_id))
                .unwrap()
                .unwrap();
            assert_eq!(id, want_id);
            assert_eq!(current_node(&s), want_node);
        }
    }

    #[test]
    fn 一致しない指定は開かずに断る() {
        for v in ["", "S-4", "s-4 ", "s-", "../x", "unknown", "\u{0}"] {
            assert_eq!(
                mount_session_at(MountFixture::MultiStart, Some(v)).err(),
                Some(StartRefusal::Unknown),
                "{v:?}"
            );
        }
        // 開始点が 1 件の既存の教材は、その ID 以外を断る。
        assert!(mount_session_at(MountFixture::ReloadPoints, Some("s-1")).is_ok());
        assert!(mount_session_at(MountFixture::ReloadPoints, Some("s-4")).is_err());
    }

    #[test]
    fn ホストは選んだ開始点で鍵を作り_断ったら_session_も鍵も持たない() {
        use crate::host::EngineHost;
        use fandhe_workshop_contract::storage::{DeliveryScope, HistoryKey};
        let scope = || DeliveryScope::named("scope-x");
        let none = EngineHost::for_mount_with(MountFixture::MultiStart, None);
        let ir = mount_session_at(MountFixture::MultiStart, None)
            .unwrap()
            .unwrap()
            .0
            .ir()
            .clone();
        // 指定なしの鍵は、これまでの `from_ir`（先頭の開始点）と同じ文字列である。
        assert_eq!(
            none.history_key(scope()).unwrap().render(),
            HistoryKey::from_ir(scope(), &ir).unwrap().render()
        );
        let s4 = EngineHost::for_mount_with(MountFixture::MultiStart, Some("s-4"));
        let (k1, k4) = (
            none.history_key(scope()).unwrap().render(),
            s4.history_key(scope()).unwrap().render(),
        );
        assert_ne!(k1, k4);
        assert_eq!(
            k4,
            HistoryKey::for_pack(scope(), MULTI_START_PACK_ID, "s-4").render()
        );
        let bad = EngineHost::for_mount_with(MountFixture::MultiStart, Some("nope"));
        assert!(bad.history_key(scope()).is_none());
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&bad.engine_snapshot_json()).unwrap()
                ["irLoaded"],
            false
        );
        assert_eq!(bad.ir_refusal(), Some("start_unknown"));
        assert!(bad.history_key(scope()).is_none());
    }

    /// 開始点ごとに `starts` の先頭を入れ替えた IR の写し（旧方式。PoC-10 の `make-start-irs.mjs` の模写）を作る。
    fn per_start_copy(id: &str) -> Vec<u8> {
        let mut value: serde_json::Value =
            serde_json::from_slice(&multi_start_ir_bytes().unwrap()).unwrap();
        let starts = value["starts"].as_array_mut().unwrap();
        let at = starts.iter().position(|s| s["id"] == id).unwrap();
        starts.swap(0, at);
        serde_json::to_vec(&value).unwrap()
    }

    #[test]
    fn 同じ_ir_はどの開始点から開いても内容のハッシュが同じ() {
        use fandhe_workshop_contract::content_hash::content_hash;
        let want = content_hash(&load_ir(&multi_start_ir_bytes().unwrap()).unwrap()).unwrap();
        let mut opened = std::collections::BTreeSet::new();
        for id in [None, Some("s-1"), Some("s-4"), Some("s-7")] {
            let (session, got_id) = mount_session_at(MountFixture::MultiStart, id)
                .unwrap()
                .unwrap();
            let got = content_hash(session.ir()).unwrap();
            assert_eq!(
                got, want,
                "{id:?}: content_hash is the same for every start"
            );
            opened.insert((got_id, current_node(&session)));
        }
        // 空振り防止: 指定なしは s-1 と同じ開始点で、開いた開始点と節点の組は開始点ごとに違う。
        assert_eq!(opened.len(), MULTI_START_POINTS.len());
    }

    #[test]
    fn 開始点ごとに先頭を入れ替えた写しは内容のハッシュが割れる() {
        use fandhe_workshop_contract::content_hash::content_hash;
        let hash_of = |bytes: &[u8]| content_hash(&load_ir(bytes).unwrap()).unwrap();
        let mut hashes = vec![hash_of(&multi_start_ir_bytes().unwrap())];
        for (id, _) in MULTI_START_POINTS.into_iter().skip(1) {
            hashes.push(hash_of(&per_start_copy(id)));
        }
        // 先頭の入れ替えは `starts` の順を変えるだけだが、`starts` は内容のハッシュに含まれるので、写しごとに違う値になる。
        let distinct: std::collections::BTreeSet<_> =
            hashes.iter().map(|h| h.as_str().to_owned()).collect();
        assert_eq!(distinct.len(), hashes.len());
    }

    #[test]
    fn 章の開始点_10_件の教材は各開始点でその節点で開き_鍵が分かれる() {
        use fandhe_workshop_contract::storage::{DeliveryScope, HistoryKey};
        let ir = load_ir(&ch03_links_ir_bytes().unwrap()).unwrap();
        assert_eq!(ir.pack.id, CH03_LINKS_PACK_ID);
        assert_eq!(ir.starts.len(), 10);
        let (first, first_id) = mount_session_at(MountFixture::Ch03Links, None)
            .unwrap()
            .unwrap();
        assert_eq!(
            (first_id.as_str(), current_node(&first).as_str()),
            CH03_LINK_POINTS[0]
        );
        let mut keys = std::collections::BTreeSet::new();
        for (id, node) in CH03_LINK_POINTS {
            assert!(ir.nodes.iter().any(|n| n.uid == node), "{id}");
            let (s, got) = mount_session_at(MountFixture::Ch03Links, Some(id))
                .unwrap()
                .unwrap();
            assert_eq!((got.as_str(), current_node(&s).as_str()), (id, node));
            keys.insert(
                HistoryKey::for_pack(DeliveryScope::named("scope-x"), CH03_LINKS_PACK_ID, id)
                    .render(),
            );
        }
        assert_eq!(keys.len(), CH03_LINK_POINTS.len());
        assert_eq!(
            mount_session_at(MountFixture::Ch03Links, Some("nope")).err(),
            Some(StartRefusal::Unknown)
        );
        // 対照: 開始点 1 件の既存の教材は、同じ ID を断る。
        assert_eq!(
            mount_session_at(MountFixture::Ch03, Some("s-2-1")).err(),
            Some(StartRefusal::Unknown)
        );
    }

    #[test]
    fn 表示名の対照の教材は_answer_の_label_だけを外し_完全一致でだけ選ばれる() {
        for (q, want) in [
            ("?fixture=ch0-3-nolabel", MountFixture::Ch03NoLabel),
            (
                "?fixture=ch0-3-nolabel&start=s-1",
                MountFixture::Ch03NoLabel,
            ),
            ("?fixture=ch0-3-nolabel&x=1", MountFixture::Default),
            ("?fixture=ch0-3-nolabel2", MountFixture::Default),
        ] {
            assert_eq!(mount_fixture_from_search(q), want, "{q}");
        }
        let base = load_ir(CH03_IR).unwrap();
        let ir = load_ir(&ch03_nolabel_ir_bytes().unwrap()).unwrap();
        assert_eq!(ir.pack.id, CH03_NOLABEL_PACK_ID);
        assert_ne!(ir.pack.id, base.pack.id);
        assert_eq!(ir.nodes.len(), base.nodes.len());
        assert!(mount_session(MountFixture::Ch03NoLabel).is_some());
        let raw: serde_json::Value =
            serde_json::from_slice(&ch03_nolabel_ir_bytes().unwrap()).unwrap();
        let orig: serde_json::Value = serde_json::from_slice(CH03_IR).unwrap();
        let (mut answers, mut input_labels) = (0, 0);
        for (n, o) in raw["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .zip(orig["nodes"].as_array().unwrap())
        {
            let confirm = &n["step"]["confirm"];
            if confirm["kind"] == "answer" {
                let ocf = &o["step"]["confirm"];
                assert_eq!(confirm["on_wrong"], ocf["on_wrong"]);
                for (a, b) in confirm["options"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .zip(ocf["options"].as_array().unwrap())
                {
                    answers += 1;
                    assert!(a.get("label").is_none());
                    assert_eq!(a["id"], b["id"]);
                    assert_eq!(a["correct"], b["correct"]);
                }
            }
            // 入力方式 `choice` の `label` は残る。
            if n["step"]["input"]["kind"] == "choice" {
                assert_eq!(n["step"]["input"], o["step"]["input"]);
                input_labels += 1;
            }
        }
        assert!(answers > 0 && input_labels > 0);
    }

    #[test]
    fn 直す候補の教材は_st_2_6_の宣言と開始点を足し_完全一致でだけ選ばれる() {
        for (q, want) in [
            ("?fixture=ch0-3-revise", MountFixture::Ch03Revise),
            (
                "?fixture=ch0-3-revise&start=s-2-6",
                MountFixture::Ch03Revise,
            ),
            ("?fixture=ch0-3-revise&x=1", MountFixture::Default),
            ("?fixture=ch0-3-revise2", MountFixture::Default),
        ] {
            assert_eq!(mount_fixture_from_search(q), want, "{q}");
        }
        let base = load_ir(CH03_IR).unwrap();
        let ir = load_ir(&ch03_revise_ir_bytes().unwrap()).unwrap();
        assert_eq!(ir.pack.id, CH03_REVISE_PACK_ID);
        assert_ne!(ir.pack.id, base.pack.id);
        assert_eq!(ir.nodes.len(), base.nodes.len());
        assert_eq!(ir.starts.len(), base.starts.len() + 1);
        assert!(mount_session_at(MountFixture::Ch03Revise, Some("s-2-6")).is_ok());
        let raw: serde_json::Value =
            serde_json::from_slice(&ch03_revise_ir_bytes().unwrap()).unwrap();
        let node = raw["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|n| n["uid"] == "main/st-2-6")
            .unwrap();
        assert_eq!(
            node["step"]["input"]["revise"]["candidates"]
                .as_array()
                .unwrap()
                .len(),
            3
        );
    }

    #[test]
    fn 再承認の教材は_st_2_6_の直後に再承認の_step_を足し_完全一致でだけ選ばれる() {
        for (q, want) in [
            ("?fixture=ch0-3-reapprove", MountFixture::Ch03Reapprove),
            (
                "?fixture=ch0-3-reapprove&start=s-2-6",
                MountFixture::Ch03Reapprove,
            ),
            ("?fixture=ch0-3-reapprove&x=1", MountFixture::Default),
            ("?fixture=ch0-3-reapprove2", MountFixture::Default),
        ] {
            assert_eq!(mount_fixture_from_search(q), want, "{q}");
        }
        let base = load_ir(CH03_IR).unwrap();
        let ir = load_ir(&ch03_reapprove_ir_bytes().unwrap()).unwrap();
        assert_eq!(ir.pack.id, CH03_REAPPROVE_PACK_ID);
        assert_ne!(ir.pack.id, base.pack.id);
        assert_eq!(ir.nodes.len(), base.nodes.len() + 1);
        assert_eq!(ir.starts.len(), base.starts.len() + 1);
        assert!(mount_session_at(MountFixture::Ch03Reapprove, Some("s-2-6")).is_ok());
        let raw: serde_json::Value =
            serde_json::from_slice(&ch03_reapprove_ir_bytes().unwrap()).unwrap();
        let nodes = raw["nodes"].as_array().unwrap();
        let by = |u: &str| nodes.iter().find(|n| n["uid"] == u).unwrap();
        assert_eq!(
            by("main/st-2-6")["step"]["input"]["revise"]["candidates"]
                .as_array()
                .unwrap()
                .len(),
            3
        );
        assert_eq!(
            by("main/st-2-6")["step"]["next"][0]["to"],
            CH03_REAPPROVE_NODE
        );
        let re = by(CH03_REAPPROVE_NODE);
        assert_eq!(re["step"]["next"][0]["to"], "main/st-2-7");
        assert!(re["step"]["input"].get("revise").is_none());
    }

    #[test]
    fn esc_案内の教材は_案内文だけを差し替え_完全一致でだけ選ばれる() {
        for (q, want) in [
            ("?fixture=ch0-3-esc-guide", MountFixture::Ch03EscGuide),
            ("?fixture=ch0-3-esc-guide&x=1", MountFixture::Default),
            ("?fixture=CH0-3-esc-guide", MountFixture::Default),
            ("?fixture=ch0-3-esc-guide2", MountFixture::Default),
        ] {
            assert_eq!(mount_fixture_from_search(q), want, "{q}");
        }
        let base = load_ir(CH03_IR).unwrap();
        let ir = load_ir(&ch03_esc_guide_ir_bytes().unwrap()).unwrap();
        assert_eq!(ir.pack.id, CH03_ESC_GUIDE_PACK_ID);
        assert_ne!(ir.pack.id, base.pack.id);
        assert_ne!(ir.pack.id, CH03_REVISE_PACK_ID);
        assert_eq!(ir.nodes.len(), base.nodes.len());
        let raw: serde_json::Value =
            serde_json::from_slice(&ch03_esc_guide_ir_bytes().unwrap()).unwrap();
        let orig: serde_json::Value = serde_json::from_slice(CH03_IR).unwrap();
        let cl = &raw["clarifications"]["cl-new-idea-name"];
        assert_eq!(cl["how_to_answer"], CH03_ESC_GUIDE_HOW_TO_ANSWER);
        assert_eq!(
            cl["message"],
            orig["clarifications"]["cl-new-idea-name"]["message"]
        );
        assert_eq!(raw["nodes"], orig["nodes"]);
    }

    /// 開始状態を載せたホスト。左の成果物の描画を native で確かめる。
    fn artifact_host(fixture: MountFixture) -> crate::host::EngineHost {
        let session = mount_session(fixture).unwrap();
        crate::host::EngineHost::with_session(session, crate::engine_parts::standard_registry())
            .unwrap()
    }

    /// 選ばれたビューの `<ul>` の開始タグと本体。`hidden` でない list が 1 本だけである前提。
    fn selected_list(html: &str) -> (String, String) {
        let mut found = Vec::new();
        let mut rest = html;
        while let Some(at) = rest.find("data-bind-list=\"view_") {
            let start = rest[..at].rfind('<').unwrap();
            let end = at + rest[at..].find('>').unwrap();
            let tag = rest[start..=end].to_owned();
            let close = end + rest[end..].find("</ul>").unwrap();
            if !tag.contains(" hidden") && !tag.contains("view_select") {
                found.push((tag, rest[end + 1..close].to_owned()));
            }
            rest = &rest[close..];
        }
        assert_eq!(found.len(), 1, "選ばれたビューの list が 1 本でない");
        found.remove(0)
    }

    #[test]
    fn 完全一致のクエリだけが成果物の安全弁の教材を選ぶ() {
        for (q, want) in [
            (
                "?fixture=artifact-limit-4095",
                MountFixture::ArtifactLimit4095,
            ),
            (
                "?fixture=artifact-limit-4096",
                MountFixture::ArtifactLimit4096,
            ),
            (
                "?fixture=artifact-limit-4097",
                MountFixture::ArtifactLimit4097,
            ),
            ("?fixture=artifact-fold", MountFixture::ArtifactFold),
        ] {
            assert_eq!(mount_fixture_from_search(q), want, "{q}");
        }
        for other in [
            "?fixture=artifact-limit",
            "?fixture=artifact-limit-4098",
            "?fixture=artifact-limit-4097&x=1",
            "?fixture=Artifact-Fold",
            "?fixture=artifact-fold2",
        ] {
            assert_eq!(
                mount_fixture_from_search(other),
                MountFixture::Default,
                "{other}"
            );
        }
    }

    #[test]
    fn 成果物の安全弁の教材は鍵が既定と別で件数どおりの経路を持つ() {
        let default_id = mount_session(MountFixture::Default)
            .unwrap()
            .ir()
            .pack
            .id
            .clone();
        for (fx, n) in [
            (MountFixture::ArtifactLimit4095, 4_095),
            (MountFixture::ArtifactLimit4096, 4_096),
            (MountFixture::ArtifactLimit4097, 4_097),
        ] {
            let s = mount_session(fx).unwrap();
            assert_ne!(s.ir().pack.id, default_id);
            assert_eq!(s.ir().pack.id, ARTIFACT_LIMIT_PACK_ID);
            let host =
                crate::host::EngineHost::with_session(s, crate::engine_parts::standard_registry())
                    .unwrap();
            assert_eq!(host.model().world().len(), n, "{fx:?}");
        }
    }

    #[test]
    fn 再描画の測定の教材は完全一致のクエリだけが選ぶ() {
        for (q, want) in [
            ("?fixture=artifact-redraw-9", MountFixture::ArtifactRedraw9),
            (
                "?fixture=artifact-redraw-20",
                MountFixture::ArtifactRedraw20,
            ),
            (
                "?fixture=artifact-redraw-50",
                MountFixture::ArtifactRedraw50,
            ),
            (
                "?fixture=artifact-redraw-200",
                MountFixture::ArtifactRedraw200,
            ),
            (
                "?fixture=artifact-redraw-500",
                MountFixture::ArtifactRedraw500,
            ),
        ] {
            assert_eq!(mount_fixture_from_search(q), want, "{q}");
        }
        for other in [
            "?fixture=artifact-redraw-100",
            "?fixture=artifact-redraw-",
            "?fixture=artifact-redraw-50&x=1",
            "?fixture=Artifact-Redraw-50",
            "?fixture=artifact-redraw-050",
        ] {
            assert_eq!(
                mount_fixture_from_search(other),
                MountFixture::Default,
                "{other}"
            );
        }
    }

    #[test]
    fn 再描画の測定の教材は鍵が別で件数どおりの経路と7種の宣言を持つ() {
        let default_id = mount_session(MountFixture::Default)
            .unwrap()
            .ir()
            .pack
            .id
            .clone();
        for (fx, n) in [
            (MountFixture::ArtifactRedraw9, 9),
            (MountFixture::ArtifactRedraw20, 20),
            (MountFixture::ArtifactRedraw50, 50),
            (MountFixture::ArtifactRedraw200, 200),
            (MountFixture::ArtifactRedraw500, 500),
        ] {
            let s = mount_session(fx).unwrap();
            assert_ne!(s.ir().pack.id, default_id);
            assert_ne!(s.ir().pack.id, ARTIFACT_LIMIT_PACK_ID);
            assert_eq!(s.ir().pack.id, ARTIFACT_REDRAW_PACK_ID);
            let host =
                crate::host::EngineHost::with_session(s, crate::engine_parts::standard_registry())
                    .unwrap();
            assert_eq!(host.model().world().len(), n, "{fx:?}");
        }
        let value: serde_json::Value =
            serde_json::from_slice(&artifact_redraw_ir_bytes().unwrap()).unwrap();
        assert_eq!(value["views"].as_object().unwrap().len(), 7);
        let node = value["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|n| n["uid"] == "main/st-1")
            .unwrap();
        assert_eq!(node["step"]["views"].as_array().unwrap().len(), 7);
    }

    #[test]
    fn 成果物の上限の境目は行の数と状態の行で変わる() {
        use fandhe_frontend_wasm_full::render_component_html;
        for (fx, items, limited) in [
            (MountFixture::ArtifactLimit4095, 4_095, false),
            (MountFixture::ArtifactLimit4096, 4_096, false),
            (MountFixture::ArtifactLimit4097, 4_096, true),
        ] {
            let host = artifact_host(fx);
            let html = render_component_html(&host);
            let (tag, body) = selected_list(&html);
            assert_eq!(body.matches("<li").count(), items, "{fx:?}");
            assert_eq!(tag.contains("data-list-limit=\"4097\""), limited, "{fx:?}");
            assert!(!tag.contains("data-list-error"), "{tag}");
            assert!(!body.contains("data-fold"), "{fx:?} が畳まれた");
            assert_eq!(
                body.contains("上限超過: 先頭 4,095 件だけ表示（全 4,097 件）"),
                limited
            );
        }
    }

    #[test]
    fn 成果物の教材に入力を足しても同じランに入り畳まれない() {
        use crate::host::HostAction;
        use fandhe_frontend_interactive::Component;
        use fandhe_frontend_wasm_full::render_component_html;
        let mut host = artifact_host(MountFixture::ArtifactLimit4095);
        let op: fandhe_workshop_core::input::Op =
            serde_json::from_value(serde_json::json!({"input": {"command": "/make-note my-note"}}))
                .unwrap();
        host.update(HostAction::Engine(op));
        assert_eq!(host.model().world().len(), 4_096);
        let (tag, body) = selected_list(&render_component_html(&host));
        assert_eq!(body.matches("<li").count(), 4_096);
        assert!(!tag.contains("data-list-limit") && !body.contains("data-fold"));
        // 上限ちょうど（4,096 件）からもう 1 件足すと、状態の行が現れる。
        let mut host = artifact_host(MountFixture::ArtifactLimit4096);
        let op: fandhe_workshop_core::input::Op =
            serde_json::from_value(serde_json::json!({"input": {"command": "/make-note my-note"}}))
                .unwrap();
        host.update(HostAction::Engine(op));
        let (tag, body) = selected_list(&render_component_html(&host));
        assert!(tag.contains("data-list-limit=\"4097\""), "{tag}");
        assert_eq!(body.matches("<li").count(), 4_096);
        assert!(!body.contains("data-fold"));
    }

    #[test]
    fn 古い_step_の経路は要約へ畳まれ最新の経路は残る() {
        use fandhe_frontend_wasm_full::render_component_html;
        let host = artifact_host(MountFixture::ArtifactFold);
        assert_eq!(host.model().world().len(), 1_140);
        let (tag, body) = selected_list(&render_component_html(&host));
        let items = body.matches("<li").count();
        assert!(items <= 1_000, "{items}");
        assert!(body.contains("data-fold"));
        assert!(!tag.contains("data-list-limit") && !tag.contains("data-list-error"));
        assert_eq!(body.matches("data-path=\"p/").count(), 40);
    }

    const SHAPED: [(&str, Shaped, crate::artifact_view::ViewKind, usize); 8] = [
        (
            "?fixture=artifact-redraw-shaped-file_tree-200",
            Shaped::FileTree200,
            crate::artifact_view::ViewKind::FileTree,
            200,
        ),
        (
            "?fixture=artifact-redraw-shaped-document-200",
            Shaped::Document200,
            crate::artifact_view::ViewKind::Document,
            200,
        ),
        (
            "?fixture=artifact-redraw-shaped-document-200-body_all",
            Shaped::Document200BodyAll,
            crate::artifact_view::ViewKind::Document,
            200,
        ),
        (
            "?fixture=artifact-redraw-shaped-diff-500",
            Shaped::Diff500,
            crate::artifact_view::ViewKind::Diff,
            500,
        ),
        (
            "?fixture=artifact-redraw-shaped-task_tree-50",
            Shaped::TaskTree50,
            crate::artifact_view::ViewKind::TaskTree,
            50,
        ),
        (
            "?fixture=artifact-redraw-shaped-card_list-20",
            Shaped::CardList20,
            crate::artifact_view::ViewKind::CardList,
            20,
        ),
        (
            "?fixture=artifact-redraw-shaped-check_list-20",
            Shaped::CheckList20,
            crate::artifact_view::ViewKind::CheckList,
            20,
        ),
        (
            "?fixture=artifact-redraw-shaped-app_demo-9",
            Shaped::AppDemo9,
            crate::artifact_view::ViewKind::AppDemo,
            9,
        ),
    ];

    #[test]
    fn 形つきの再描画の教材は完全一致のクエリだけが選ぶ() {
        for (q, shape, _, _) in SHAPED {
            assert_eq!(
                mount_fixture_from_search(q),
                MountFixture::ArtifactRedrawShaped(shape),
                "{q}"
            );
        }
        for other in [
            "?fixture=artifact-redraw-shaped-diff-501",
            "?fixture=artifact-redraw-shaped-diff-",
            "?fixture=artifact-redraw-shaped-diff-500&x=1",
            "?fixture=artifact-redraw-shaped-unknown-20",
            "?fixture=artifact-redraw-shaped-diff-20",
            "?fixture=artifact-redraw-shaped-Diff-500",
            "?fixture=artifact-redraw-shaped-",
            "?fixture=artifact-redraw-shaped-document-200-body_all&x=1",
            "?fixture=artifact-redraw-shaped-document-200-body_ALL",
            "?fixture=artifact-redraw-shaped-document-200-body",
            "?fixture=artifact-redraw-shaped-document-500-body_all",
            "?fixture=artifact-redraw-shaped-card_list-20-body_all",
        ] {
            assert_eq!(
                mount_fixture_from_search(other),
                MountFixture::Default,
                "{other}"
            );
        }
    }

    #[test]
    fn 形つきの再描画の教材は鍵が別で件数どおりの一意な経路を持つ() {
        for (_, shape, _, n) in SHAPED {
            let seed = shaped_seed(shape);
            assert_eq!(seed.len(), n, "{shape:?}");
            let mut paths: Vec<&str> = seed
                .iter()
                .map(|v| v["changed"]["path"].as_str().unwrap())
                .collect();
            paths.sort_unstable();
            paths.dedup();
            assert_eq!(paths.len(), n, "{shape:?} の経路が重複");
            let s = mount_session(MountFixture::ArtifactRedrawShaped(shape)).unwrap();
            assert_eq!(s.ir().pack.id, ARTIFACT_REDRAW_SHAPED_PACK_ID);
            assert_ne!(s.ir().pack.id, ARTIFACT_REDRAW_PACK_ID);
            let host =
                crate::host::EngineHost::with_session(s, crate::engine_parts::standard_registry())
                    .unwrap();
            assert_eq!(host.model().world().len(), n, "{shape:?}");
        }
    }

    /// 行の種類（`data-kind`）が `n` 件で、状態のバッジの文字が期待の件数どおりに出ること（語彙の外の語・不明は出ない）。
    fn assert_state_texts(scope: &str, kind: &str, n: usize, expected: &[(&str, usize)]) {
        assert_eq!(
            scope.matches(&format!("data-kind=\"{kind}\"")).count(),
            n,
            "{kind} の行"
        );
        assert_eq!(
            scope
                .matches("data-scope=\"marker\" data-part=\"root\"")
                .count(),
            n,
            "{kind} のバッジ"
        );
        for (text, count) in expected {
            assert_eq!(
                scope.matches(&format!(">{text}<")).count(),
                *count,
                "{kind}: {text}"
            );
        }
        assert!(
            !scope.contains("不明") && !scope.contains(">created<"),
            "{kind}: 語彙の外"
        );
    }

    #[test]
    fn 形つきの再描画の教材は全行が指せる行で種類ごとの形が出る() {
        use crate::host::HostAction;
        use fandhe_frontend_interactive::Component;
        use fandhe_frontend_wasm_full::render_component_html;
        for (_, shape, kind, n) in SHAPED {
            let mut host = artifact_host(MountFixture::ArtifactRedrawShaped(shape));
            host.update(HostAction::SelectView(kind));
            let html = render_component_html(&host);
            let (tag, _) = selected_list(&html);
            // 文書の本文・カードの中の入れ子の `<ul>` が `selected_list` の切り出しを早く閉じるため、全体の行の印で数える。
            // 選ばれていない list は空なので、全体を数えてよい。
            let (rows, scope) = (html.matches("data-path=\"").count(), html.as_str());
            assert_eq!(rows, n, "{shape:?}");
            assert!(!tag.contains("data-list-error") && !tag.contains("data-list-limit"));
            assert!(!scope.contains("data-fold"), "{shape:?}");
            let pointed = scope.matches("data-action=").count();
            assert!(pointed >= n, "{shape:?}: 指せる行が {pointed} 件");
            match shape {
                Shaped::Diff500 => assert_eq!(scope.matches("data-kind=\"hunk\"").count(), 25),
                Shaped::FileTree200 => {
                    assert!(
                        scope.contains("data-kind=\"dir\"") && scope.contains("data-kind=\"file\"")
                    );
                }
                Shaped::TaskTree50 => assert!(
                    scope.contains("aria-level=\"2\"") || scope.contains("aria-level=\"3\"")
                ),
                Shaped::Document200 | Shaped::Document200BodyAll => {
                    let expected = if shape == Shaped::Document200BodyAll {
                        n
                    } else {
                        1
                    };
                    assert_eq!(
                        html.matches("data-testid=\"artifact-doc-body\"").count(),
                        expected,
                        "本文の区画"
                    );
                }
                // カードとチェックは行の種類（`data-kind`）と状態のバッジの語彙の文字を件数まで確かめる。
                // 共通の経路の行（`path_rows`）に退くと `data-kind` が card・check にならず、語彙の外の語も出る。
                Shaped::CardList20 => assert_state_texts(
                    scope,
                    "card",
                    n,
                    &[
                        ("✎ 下書き", 5),
                        ("○ オープン", 5),
                        ("● マージ済み", 5),
                        ("✕ クローズ", 5),
                    ],
                ),
                Shaped::CheckList20 => assert_state_texts(
                    scope,
                    "check",
                    n,
                    &[
                        ("✓ 成功", 4),
                        ("✗ 失敗", 4),
                        ("… 実行中", 4),
                        ("… 待機中", 4),
                        ("– 省略", 4),
                    ],
                ),
                Shaped::AppDemo9 => {
                    for k in ["heading", "tab", "field", "button", "item", "text"] {
                        assert!(scope.contains(&format!("data-kind=\"{k}\"")), "{k}");
                    }
                }
                _ => {}
            }
        }
    }
}
