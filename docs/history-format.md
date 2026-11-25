# 履歴の形式の文書

```text
履歴の形式の文書の版: 3
対象の契約の版（HISTORY_CONTRACT_VERSION）: 2
対象の契約の版（HISTORY_VERSION_CONTRACT_VERSION）: 1
決定日: 2026-10-19
状態: 固定（契約）
```

## 1. 位置づけと版

- 本文書は、履歴（保存・書き出しする包み）の形式を一か所で見られるようにした一覧である（TASK-188 2/2）
- 正は `crates/contract/src/history.rs`（包み・`ops`）と `crates/contract/src/history_version.rs`（版の欄）の型と rustdoc である。本文書は一覧であり、スキーマを再定義しない。食い違いを見つけたら、型を正として本文書を直す
- 「履歴の形式の文書の版」は本文書の版（整数）である。型の版（`HISTORY_CONTRACT_VERSION`・`HISTORY_VERSION_CONTRACT_VERSION`）とは別に管理し、冒頭の囲みに書く。型の版を上げたら本文書の版も上げ、変更履歴に記録する
- 変更が要るときは、仕様を先に直す。仕様は private のため、本文を転記せず ID（D-53、VER-1 など）で参照する
- 冒頭の版と、2 節・3 節の表の欄名の並びは、`crates/contract/tests/history_format_doc.rs` が型と照合する

## 2. 包みの欄

包み `HistoryEnvelope` の欄を、直列化の順に並べる（SAVE-2）。

| 欄 | 型 | 必須 | 意味 |
|---|---|---|---|
| `format` | 文字列 | 必須 | 形式名。書くときは `fandhe-workshop-history` |
| `history_format` | 整数 | 必須 | 包みの形の版。書くときは `2`（7 節） |
| `pack_id` | 文字列 | 必須 | 教材の ID |
| `versions` | 版の欄 | 必須 | 4 軸の版（3 節） |
| `start` | 文字列 | 必須 | 最初の開始点の ID |
| `ops` | 配列 | 必須 | 入力の列。空でもよい |
| `snapshot` | 写し | 必須 | 実行環境の写し。core の `SessionState` |

- 全欄が必須で、最上位の未知の欄は拒否する（失敗を拒否に倒す）
- `ops` の要素は `submit`・`draft`・`reload`・`input`・`tick`・`control` の 6 種である。Enter 専用の送信と早送りの入・切は入らない（SAVE-24・D-54）
- `snapshot` の中の形は `docs/engine-api.md`（`CONTRACT_VERSION`）が正である
- サンプルは `testdata/contract/history/` にある（説明は同じ場所の `README.md`）

## 3. 4 軸の版

履歴は `versions` の欄に、エンジン・教材形式・教材内容・参照元の 4 軸の版を持つ（VER-1）。軸と JSON の欄の対応は次のとおりである。

| 軸 | 欄 | 意味 |
|---|---|---|
| エンジン | `engine` | エンジンの crate の版（主.副.修） |
| 教材形式 | `ir_format`・`vocab` | IR の構造の版と、教材が宣言した語彙の版 |
| 教材内容 | `content`・`content_hash` | `pack.version` と、本文の木を除いた IR の SHA-256（D-51） |
| 参照元 | `refs` | 参照元の名前から commit への表。空でも `{}` を書く |

- 欄の順は `engine`・`ir_format`・`vocab`・`content`・`content_hash`・`refs` で、全欄が必須である。版の欄が無い履歴は開かない（`missing_version`）
- `history_format` は包みの形の版で、4 軸には含まれない
- 版の書き方は core の `version_record`、開く可否の判定は core の `history_open` が担う。作成者向けの説明は `docs/pack-authoring.md` にある

## 4. 追記だけで増える列

結論: 同じ実行の中で、履歴は追記だけで増え、確定した部分を書き換えない「版つき・単調に増える列」である（EXT-5・D-53）。初回は同期を実装せず、同期の試験も無い（D-5）。対象は書き出しの形（`ops` と写し。D-52）で、写しの列の欄を含む。

前の包みを prev、後の包みを next とすると、次の 4 点がすべて成り立つ。

| 対象 | 規則 |
|---|---|
| 頭の欄 | `format`・`history_format`・`pack_id`・`start`・4 軸の `versions` が変わらない |
| `ops` | n を prev の件数として、next は n 件以上で、先頭 n - 1 件が等しい。n 件目は等しいか、両方が `Draft` である |
| `snapshot.log` | prev のものが next のものの接頭辞である |
| `snapshot.checkpoints` | prev の各項目が next に同じ値で残り、`next_checkpoint` が減らない（保存の数は 200 件で増えなくなり、`next_checkpoint` もそこで止まる。SAVE-31。古いものは消さない） |

- `ops` の末尾の未確定の `Draft` だけは置き換わる。連続する下書きを最後の 1 件に畳む今の記録規則のままである
- 対象外: `snapshot` の `run`・`entry`・`drafts`・`hints_opened` は現在の状態で、操作のたびに上書きされる。写しの全体が単調なのではなく、単調と主張するのは上の欄だけである
- 成り立つ経路: 記録 1 段ごと、離れた 2 点、書き出し→読み込みを通した包み、`boot_session` で復元した後の保存の入口と続きの記録
- 根拠: `crates/core/tests/history_append_only.rs`、変異 `EXT5-1`〜`EXT5-4`（`crates/core/tests/mutations/`）。記録は `docs/testing.md` の 5.141 節にある

## 5. 書き出しの形

- 書き出しは `ops` と写しの両方である（D-52・SAVE-17。`EXPORT_FORM`）。`ops` だけの包みは作れず、読み込みでも拒否する
- 未送信の下書きを含める（SAVE-18。`EXPORT_INCLUDES_DRAFT`）。書き出す前の案内は画面の責務である
- 早送りの入・切は `ops` に入れない（D-54。`OPS_RECORDS_FAST_FORWARD`）

## 6. 主張しないこと

- 同期（D-5）
- `ops` を適用し直した結果と写しの一致の詳細（TASK-174・TASK-310・TASK-315 の範囲）
- 読み込みの判定の順序と拒否理由（`load_reason`）、大きさ・件数・深さの上限（読み込み口の責務）
- 文字列の欄（`pack_id`・`start`・下書き・送信）は利用者・教材由来で信頼できず、包みの型は加工しない。HTML へのエスケープは web 層の責務である

## 7. 版 1 の履歴の変換

結論: 版 1 の履歴は、`ops` を適用し直しながら進行の宛先の `started` を埋め、版 2 の履歴に変換して開く（#2217）。新しい理由コードは無く、開いた結果は今までどおり「変換なしで開く」か「変換して開く」である。

- 版 2 で、進行の宛先（`ops` の `tick`）と処理中（写しの `run.busy`）に `started`（どの回の処理か。処理を始めた操作の前のログの長さ）を足した。版 1 の履歴は `started` を持たず、読むと 0 になる
- 変換は core の `history_open::open_history_upgrading` の段 8 が行う（照合は `history_replay::verify_envelope_upgrading` と共有する）。各 `tick` の `started` を、その時点の処理中の `started`（処理中でなければ 0）で埋めて適用する。版 1 の照合（世代・Step・番号の 3 要素）と同じ判定になる
- 適用し直した状態と写しを、`started` を 0 にそろえて比べる。一致すれば、埋めた `ops` と適用し直した状態で版 2 の包みにして開く（読み込みの経路 `history_load` が包みを差し替える）。段 5〜7 で断る包みは適用し直さない。開いた後の記録はその続きに書くので、書き出すと版 2 の履歴になる
- 一致しないときは包みを変えず、今までどおり `replay_mismatch`（同じ版）か `replay_diverged`（版が違う）になる
- 版 1 の包みの進行の宛先（`ops` の `tick`）・処理中（写しと各チェックポイントの `run.busy`・`entry.run.busy`）に `started` の欄があれば、値が 0 でも段 5 で `malformed` にする。版 1 の包みは版 1 の欄の型（`started` が無く、知らない欄を断る）で読む（`addr::reading_legacy`・`addr::by_format`）。JSON の値を辿って欄の名前の組で探すと、参照元名・属性名が同じ名前の組のときに誤って断るため、型の位置で判定する。版 1 の形に無い欄で、版 1 のエンジンも知らない欄として断っていたため
- 版 2 の進行の宛先・処理中は表の形だけを読む（`addr::map_only`）。配列の形では欄の名前が無く、書き足した `started` を見分けられないため。エンジンは配列の形で書かない
- 版 1 のエンジンの型は欄の並びの配列も読んだため、版 1 の包みに限り、要素の数が版 1 の欄の数（進行の宛先は `generation`・`step`・`index` の 3、処理中は `done`・`total` の 2）の配列を、版 1 の欄の型で読む（版 1 のエンジンと同じ）。要素の多い・少ない配列と、版 2 の配列の形は `malformed`
- 変換した版 2 を、開いた後の保存と同じ包み（`RecordedSession::envelope_for_save` と同じ組み立て。版の欄は履歴のものでなく今の IR のもの）で測り、保存の上限（`check_save`）を超えるときは、版 1 のファイルが上限の内でも `too_large`（件数なら `too_many_ops`）で断る。上限を超える版 2 は保存も読み込み直しもできず、開いた後の記録が残らないため。判定は `history_open::open_history_upgrading` の中にあり（`history_open::save_envelope`）、バイト列の口（`history_load`）と型つきの包みの口の両方が通る。起動（下）も同じ関数で測る。保存の包みを組み立てられないとき（開く側の IR から版の欄を書けない）は、大きさの超過と分けて `bad_version` で断る
- 版 1 のエンジンは版 2 の履歴を開かない。`started` を知らず（`TickAddr`・`Busy` は知らない欄を断る）、履歴の形式の版も新しいためで、理由は型の段の `malformed` か版の段の理由のどちらかになる
- 起動の復元（`history_boot::boot_session`）は開いた後に再読み込み（`Reload`・`Reloaded`）を足す。変換した版 2 に足した保存用の包みが保存の上限（大きさ・件数）を超えるときは、開かずに `too_large`（件数なら `too_many_ops`。組み立てられないときは上と同じ `bad_version`）で断り、保存先の版 1 は上書きしない
- 型つきの包みを開く core の入口は、埋めた `ops` も返す `open_history_upgrading`・`verify_envelope_upgrading` だけにした（`ops` を返さない入口は置かない）。開いた後の記録を元の包みの `ops` に続けると、書き出した版 2 の履歴の進行が `Stale` になり、次の読み込みで開かないため。バイト列からは `history_load::load_session` が同じ規則で開く
- 型つきの包みを直接受ける公開の照合（`verify_envelope_upgrading`・`open_history_upgrading`）は、JSON の入口の段 5 を通らない。版 1 の包みの `ops` の `tick`・写しの `run.busy`・チェックポイントの `run.busy` に 0 でない `started` があれば、0 へのそろえと埋め直しの前に `VerifyError::LegacyStarted`（`malformed`）で断る
- 契約のサンプル（`testdata/contract/history/`）は版 2 で置き、版 1 の `two-rounds.json` は変換の経路の試験の入力として `crates/core/tests/data/history-v1/` に置く。`testdata/save-restore-versions/` は仕様の写しのまま版 1 で置く

## 8. エンジンの版と導出の変更

結論: 導出・挙動を変えて、前のビルドで保存した履歴の適用し直しが写しと一致しなくなる変更では、エンジンの副版を上げる。
前の版の履歴は、段 8 で適用し直して写しと一致しなければ、版の違いとして表示だけ（`replay_diverged`）になる。
本節が決めるのは、エンジンの版の違いが段 8 の振り分けに与える結果だけである。他の判定で決まる履歴（段 5〜7 の理由、
版 1 の履歴を変換した後の保存の上限（7 節）など）は、その判定の理由のとおりになる。
表示だけの通知には、たどり直すと記録と一致しないため続きから進めないことの文が出る。
新しい欄・理由コードは足さない。既存の `versions.engine`（3 節）と段 8 の振り分け（VER-4）を使う
（2026-11-25 の決定。`docs/decisions/2026-11-25-engine-minor-bump-on-derivation-change.md`）。

- 版の正: ルートの `Cargo.toml` の `[workspace.package]` の `version` の 1 か所。core の `ENGINE_VERSION` が継ぎ、
  書く側（`version_record`）が履歴の `versions.engine` に写す
- 対象: `ops` を適用し直して得る状態（写しの欄の値）が変わる変更すべて（履歴の形式の版を上げる変更も含む）。
  例は停止の導出の変更と、`wait` の Step に入ると処理中を始める変更（#2207）。履歴の形式の版（`history_format`。7 節）を
  上げる変更でも、読み続ける旧い形式の履歴の適用し直しの結果が変わるなら、エンジンの副版も上げる。段 8 の振り分けは
  `versions` の欄を比べ、`history_format` は比べないため
- 上げる版: 副版を 1 上げ、修正版を 0 にする（主版が 0 の間は `0.0.0` → `0.1.0` → `0.2.0`）。主版は上げない
- 上げる時期: 導出を変える PR の中で上げる。main に入った時点で、版と導出が 1 対 1 になる
- #2207 は `wait` の Step に入った時点の写し（`run.busy`）を変えるため、マージの時に `0.0.0` を `0.1.0` に上げる

前の版で保存した履歴は、段 6 で開く側より古いエンジン（主版が同じ）として通る。段 6 の他の判定（教材の形式が古い
`format_older` など）と段 7（開始点が無い `start_missing`）も通った履歴だけが、段 8 で適用し直される（`history_open`）。
下の表は、段 8 の振り分けだけを示す。他の判定（段 5〜7、7 節の変換の後の保存の上限など）で決まった履歴は、
その判定の理由のとおりになる

| 適用し直しの結果 | 判定 | 画面 |
| --- | --- | --- |
| 写しと一致する | 変換して開く（違いの軸に `engine`。他の判定で断られなければ） | 変換して開いた通知 |
| 写しと一致しない | 表示だけ（`replay_diverged`） | 表示だけの通知に、理由のコードと、たどり直すと記録と一致しないため続きから進めないことの文 |

- 版を上げないと、同じ版の不一致として `replay_mismatch`（開かない）になる。読み込みでは「入力の列が書き換えられている」
  の文になり、起動の復元では壊れた履歴の案内になる。受講者には、版の違いと書き換えた履歴の区別がつかない
- 版が違うだけで段 6 で断らない理由: VER-4 はエンジンの副版の違いを、適用し直して写しと一致したときに変換して開く
  対象とする。版の違う履歴 15 件の表（`testdata/version-histories/`。VER-2）の V-v-1（`0.0.0` の履歴を `0.1.0` で開く）は、
  変換して開くことを期待として固定している。写しと一致した履歴は、今の版の導出で同じ状態を再現できたため、
  続きを今の版で記録しても食い違わない
- 区別できないもの（限界）: 版を上げ忘れた変更（同じ版を名乗るため。機械の検査は無く、レビューで確かめる）と、
  main に入る前の途中のビルド（PR のブランチの途中のコミットなど）同士
- 版を上げたときの既存の試料: `"engine": "0.0.0"` を持つ試料の履歴（`testdata/`・`crates/`・`docs/`）は、開く側が
  `0.1.0` になると前の版の履歴として扱われる。`0.1.0` に上げた写しで native の試験（`cargo test --workspace`）が
  全件通ることは確かめた（2026-11-25）。ブラウザの試験と、導出を変えた後の試料の扱いは、版を上げる PR（#2207）で確かめる
- 起動の復元の経路: エンジンの版だけが違う履歴の判定は core の試験で、表示だけになった履歴の通知の文は web の試験
  （教材の副版の違いで作った場面）で確かめる。起動の復元は判定の結果だけで表示だけに入るため、版の違いの作り方に依らない
- 本節で決めないもの: 主版の違い（段 6 の `engine_major`。表示だけ）を使う配信の後の運用と、実在する別の版での
  確かめ（#1058・#1059）
- 根拠: `crates/core/tests/history_open.rs` の `replay_mismatch_is_separated_from_diverged`（エンジンの版だけの違い）、
  `crates/web/tests/view_only_fallback.rs`（通知の理由の文）、変異 `VER4-3`・`VER4-4`。記録は `docs/testing.md` の 5.547 節

## 変更履歴

| 文書の版 | 日付 | 内容 |
|---|---|---|
| 1 | 2026-10-19 | 新設（TASK-188 2/2） |
| 2 | 2026-11-23 | 契約の版 2（進行の宛先と処理中に `started` を足す）と、版 1 の履歴の変換（7 節）を追加（#2217） |
| 3 | 2026-11-25 | エンジンの版と導出の変更（8 節）を追加。導出を変えたら副版を上げる |
