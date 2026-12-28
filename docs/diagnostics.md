# 診断コードの一覧

```text
診断コードの一覧の版: 27
決定日: 2026-12-10
状態: 固定（契約）
```

## 1. 位置づけと版

教材パックの検査（`fandhe-pack validate`・`test`・`compile`）が出す診断コード（`E-*`）を、名前・出る条件・出所の 04 の ID・区分で固定する契約である（TASK-195。PACK-12・PACK-15・PACK-16・PACK-20・PACK-22・PACK-28）。後続の実装タスク、作成ツール、講師資料は、本一覧を入力にする。

- 「一覧の版」は本文書の整数の版である。語彙の版・`ir_format`・`LIMITS_CONTRACT_VERSION` とは別に管理する
- 区分の「語彙の文書」は、PoC の語彙の文書（v1 の 13 節、v1.1、v1.3）を指す。repo の `docs/vocabulary/vocabulary.md` ではない（同文書の 10 節が診断コードを本一覧に委ねている）
- 条件は要旨である。検査の中身の正は、04 の各 PACK と各実装タスク（TASK-46・TASK-47・TASK-49〜TASK-55 など）とする
- 診断コードの一覧の正は本文書である。語彙の文書（PoC の v1・v1.1・v1.3）は書き換えない（D-21・D-64。TASK-398）
- 一覧と実装（`crates/pack/src/diag.rs` の `DiagCode`）の一致は、`crates/pack/tests/diagnostics_doc.rs`（TASK-400）が検査する。2 節・4 節・5 節の 3 区分の和集合が `DiagCode::ALL` と一致し、区分が重ならず、記録した件数が合うことを確かめる。CI の `rust-test-part`（`make test` を crate の 2 組に分けて流す。`fandhe-workshop-pack` は `others` の組）で流れ、記録は `docs/testing.md` の 5.152 にある
- 試験は節の番号（`## 2.`・`## 4.`・`## 5.`）で区分を取り出す。節の番号を変えるときは、試験も同じ変更で直す
- 仕様は private のため、本文を転記せず ID で参照する

### 変更規則

- 固定した行は書き換えない・消さない・改名しない
- 足すときは行を加え、版を上げ、変更履歴に記録する
- 名前を変える必要が出たら、先に spec の 04 を直し、版上げの契約タスクを立てる

## 2. 本表（04 の PACK-2〜PACK-30 に現れるコード、および実装で足したコード）

本表の行数を「一覧の件数」とする（38 件）。他の節には、本表と同じ形の行を置かない。

| コード | 出る条件（要旨） | 出所の 04 の ID | 区分 |
|---|---|---|---|
| `E-PARSE` | 構文として読めない。未知の欄（`script` など語彙にない欄）がある。`workshop.yaml` と `workshop.toml` が両方ある、またはどちらも無い。外観に名前にない値や未知の項目がある | PACK-2・PACK-3・PACK-7・PACK-21 | 語彙 v1 |
| `E-FORMAT-VERSION` | `pack.ir_format` が、エンジンの読める版（1 と 2）のどちらでもない | PACK-24・PACK-28 | 語彙 v1 |
| `E-STRUCTURE` | 構造の誤り。正答の選択肢に `on_wrong` がある。`body_levels` に `A` がある。`requires`・`unmet` の片方だけがある。`use` と `input` の同時指定、またはどちらも無い。`use` と `confirm` の同時指定。`params` にない `args`。正答の無い `answer` | PACK-15・PACK-17・PACK-18・PACK-19・PACK-28 | 実装にだけ |
| `E-FICTIONAL-MARK` | 教材パックの練習データ（`workshop.fixtures` が指す読み込めたファイル）の見出し（最初の空でない行。`.json` で object のときはルート直下の文字列値）に【架空】の印（`【架空` の後ろに `】` がある形）が無い。診断は固定の英文で、練習データの内容を写さない。内容が本物かどうか・実在の名前との紛らわしさは調べない（公開前の確認の受け持ち）。`validate` だけが検出し、`compile` は検出しない | AUTHOR-18 | 実装にだけ |
| `E-REF-STEP` | 存在しない Step を参照している | PACK-28 | 語彙 v1 |
| `E-REF-VIEW` | 存在しないビューを参照している | PACK-28 | 語彙 v1 |
| `E-REF-FIXTURE` | 存在しない練習データを参照している | PACK-28 | 語彙 v1 |
| `E-REF-HINT` | 存在しないヒントを参照している | PACK-28 | 語彙 v1 |
| `E-REF-REJECTION` | 存在しない拒否の文面を参照している | PACK-15・PACK-28 | 語彙 v1 |
| `E-REF-MODULE` | 存在しないモジュールを参照している | PACK-28 | 語彙 v1 |
| `E-REF-COMMAND` | 存在しないコマンドを参照している | PACK-28 | 実装にだけ |
| `E-REF-ELEMENT` | `remove`・`set_attr` の経路を、教材のどの `put`・`replace` も置かない（静的な近似で、必要条件だけを調べる。順序に依る不在は検出しない。`validate` だけが検出し、`compile` は検出しない） | PACK-30 | 実装にだけ |
| `E-SECRET-SHAPE` | 教材パックの本文・練習データ・構造定義（Step・ヒント・拒否の文面など）・教材テストの値が、秘密情報らしい形（受講中の保存の直前の警告と同じ 15 形）に当たる。診断は形の ID だけを出し、値は写さない。社内固有の語・実在の名前・【架空】の印は調べない（公開前の確認の受け持ち）。`validate` だけが検出し、`compile` は検出しない | AUTHOR-18 | 実装にだけ |
| `E-VOCAB-MISMATCH` | `pack.vocab` を書いた教材が、宣言より新しい語彙の版の拡張点（EP-9 は 1.2、EP-10〜EP-12 は 1.3）を使っている（`pack.vocab` を省略した教材は検査しない。`validate` だけが検出し、`compile` は検出しない） | PACK-31 | 実装にだけ |
| `E-REF-BODY` | 存在しない本文を参照している | PACK-28 | 語彙 v1 |
| `E-DUP-ID` | Step の ID が重複している（章をまたいでも） | PACK-28 | 語彙 v1 |
| `E-UNREACHABLE` | どの開始点からも到達できない Step がある | PACK-28 | 語彙 v1 |
| `E-DEAD-END` | `final` でなく、`next` が空（またはすべて条件つき）の Step がある | PACK-28 | 語彙 v1 |
| `E-MODULE-CYCLE` | モジュールの呼び出しが巡回している。入れ子が 8 段を超える | PACK-19・PACK-28 | 語彙 v1 |
| `E-EMPTY-NEXT-ACTION` | 拒否・問い返しの文面で「次の行動」が空になる（`test` では差し込みの後の値で数える） | PACK-12・PACK-28 | 語彙 v1 |
| `E-NO-CONFIRM` | 入力を持つ Step が、確認も、理由つきの `confirm: { kind: none }` も持たない | PACK-13・PACK-28 | 語彙 v1 |
| `E-SLOT-SYNTAX` | 差し込みの `{{` が閉じていない | PACK-16 | 語彙 v1.1 |
| `E-SLOT-UNKNOWN` | 差し込みの名前が、閉じた集合にない | PACK-16 | 語彙 v1.1 |
| `E-SLOT-CONTEXT` | 差し込みを、使えない分類の文面で使っている | PACK-16 | 語彙 v1.1 |
| `E-SLOT-NO-FALLBACK` | 空になりうる差し込みに、代替の文が無い | PACK-16 | 語彙 v1.1 |
| `E-SLOT-NEEDS-DO` | `do` の無い Step で `step_do` を使っている | PACK-16 | 語彙 v1.1 |
| `E-GUIDANCE-LEAK` | 隠すと宣言した語が、その水準の本文または `do` に含まれる | PACK-17 | 語彙 v1.1 |
| `E-HINT-HIDDEN` | ヒントを持つ Step が、ある案内レベルでヒントを 1 つも出さない | PACK-17 | 語彙 v1.1 |
| `E-PROFILE-PREFIX` | コマンドの接頭辞が不正（1〜4 文字でない など） | PACK-20 | 語彙 v1.3 |
| `E-PROFILE-COMMAND-NAME` | 接頭辞なしでは打てないコマンド名がある | PACK-20 | 語彙 v1.3 |
| `E-PROFILE-TEXT` | 接頭辞なしの設定で、自然文の入力・規則がある | PACK-20 | 語彙 v1.3 |
| `E-PROFILE-NO-INPUT` | 入力欄なしの設定で、コマンド・自然文の入力・規則がある | PACK-20 | 語彙 v1.3 |
| `E-PLAY-INPUT-CLASS` | `test` で、教材テストの `cmd:`・`text:` が画面で別の種類になる（接頭辞が `/` 以外のときだけ） | PACK-20 | 語彙 v1.3 |
| `E-LEFT-MULTI-VIEW` | `view_tabs: hidden` で 2 つ以上のビューを宣言した Step がある | PACK-22 | 語彙 v1.3 |
| `E-LEFT-TARGET-VIEW` | 宛先のビューが、その Step の画面に出ない | PACK-22 | 語彙 v1.3 |
| `E-LEFT-TARGET-ROW` | 宛先の経路が行にならない（静的な近似で、必要条件だけを調べる） | PACK-22 | 語彙 v1.3 |
| `E-VIEW-KIND-UNKNOWN` | `workshop.views.<ID>.kind` が 7 種の綴り（`file_tree`・`document`・`diff`・`task_tree`・`card_list`・`check_list`・`app_demo`）のどれでもない。大文字小文字を区別した完全一致。欠け・文字列でない値は `E-PARSE`。診断はビューの ID だけを示し、値は写さない。`validate` と `compile` の両方が検出する | ART-1・AUTHOR-2・EXT-8 | 実装にだけ |
| `E-VIEW-ROOT-TARGET` | 入力 `ui_action` の `target`・確認 `point_at` の `target` の経路が、宛先のビューの `workshop.views.<ID>.root` の下に無い。`pack.left_pane` の設定によらず検査し、モジュールの展開の前と後の両方で調べる。`root` を持たないビューは調べない。モジュールの定義で引数（`${...}`）を含む経路は展開の前には調べず、展開の後に調べる（差し込んだ値に残った `${` も文字のまま調べる）。章は引数を差し込まないので、`${` を含む経路も文字のまま調べる。診断は Step の ID と、`/` を含まない経路・ビューの ID だけを示す。`validate` と `compile` の両方が検出する | PACK-55 | 実装にだけ |

`E-NO-CONFIRM` と `E-EMPTY-NEXT-ACTION` は `fandhe-pack test` でも出る（TASK-405 1/2、AUTHOR-5）。`E-NO-CONFIRM` は、確認の操作なしで達成になった件（R-22）で、項目は `playthrough:<ID>`・`error_input:<ID>`。`E-EMPTY-NEXT-ACTION` は、差し込みの後の「次の行動」が空になった件（R-21）で、項目は同じ。行は書き換えず、件数は 36 件のまま。

- `E-PROFILE-*`・`E-LEFT-*` は、`pack.profile`・`pack.left_pane` を既定から変えたときだけ検査される
- `E-VOCAB-MISMATCH` の対象には、上の行の拡張点に加えて、番号を持たない `confirm.options[].label`（語彙 1.3。`answer` の選択肢の表示名）も含まれる（版 4。固定した行は書き換えず、本注で補う）。入力方式 `choice` の `options[].label`（語彙 v1）は別の欄で、対象ではない
- `E-VOCAB-MISMATCH` の対象には、EP-13（`view.document_body`。`views.<ID>.body`、語彙 1.4）も含まれる（版 5。固定した行は書き換えず、本注で補う）。件数は 34 件のまま
- `E-VOCAB-MISMATCH` の対象には、承認の `input.revise`（`input.revise.candidates`。語彙 1.5、拡張点の番号なし）も含まれる（版 7。固定した行は書き換えず、本注で補う）。件数は 34 件のまま。`E-PARSE`・`E-STRUCTURE` は、`input.revise` の型の誤りと、意味の制約・規則の `target` が候補に無いことにも使う（新しいコードは足さない。PACK-42）
- `E-VOCAB-MISMATCH` の対象には、実行環境の操作の入力方式 `env_action`（語彙 1.5、拡張点の番号なし）も含まれる（版 8。固定した行は書き換えず、本注で補う）。件数は 34 件のまま。`E-PARSE`・`E-STRUCTURE` は、`env_action` の型の誤り（未知の値・欄の欠け・未知の欄）と、`processing` を持つ Step・取り消しの規則（`on.cancel`）を持つ Step にも使う（新しいコードは足さない。PACK-34）
- `E-STRUCTURE` は、確認 `answer` の選択肢に `label` が無い（欄が無い・`null`）教材パックにも使う（版 9。固定した行は書き換えず、本注で補う）。Step ごとに 1 件で、選択肢の ID・値は写さない。`validate` だけが検出し、`compile` は検出しない。件数は 34 件のまま（新しいコードは足さない。`docs/extension-point-procedure.md` の 5 節）
- 案内レベルの 3 つの診断の検出の所在（版 10。固定した行は書き換えず、本注で補う）。`E-GUIDANCE-LEAK`・`E-HINT-HIDDEN` は `validate` だけが検出し、`compile` は検出しない。`E-STRUCTURE` の対象に加えた `body_levels` の鍵 `A`（Step ごとに 1 件）は `validate` と `compile` の両方が検出する。診断に隠す語・本文・ヒントの ID は写さない。件数は 34 件のまま
- `param_types`（語彙 1.7、拡張点の番号なし。PACK-51）の診断（版 12。固定した行は書き換えず、本注で補う）。`E-VOCAB-MISMATCH` の対象に `param_types` が含まれる（`validate` だけ）。`E-PARSE` は、`type` が `bool`・`int`・`enum` でない・未知の欄・`values` が文字列の列でない・`min`・`max` が整数でないときに出る。`E-STRUCTURE` は、宣言の誤り（鍵が `params` に無い・`enum` の `values` が無い／空／重複・`values` を `enum` 以外に書いた・`min`・`max` を `int` 以外に書いた・`min` が `max` を超える・`params` の既定値が自分の型と範囲に合わない）と、呼び出しの引数が宣言した型・範囲に合わないときに出る（宣言の誤りは項目 `param_types:<名前>` で、呼び出しの引数は `use` の Step で、1 件ずつ。実体は作らない。`validate` と `compile` の両方が検出する）。診断に引数・既定値・`values` の値を写さず、名前は安全な識別子のときだけ写す。件数は 34 件のまま
- `E-GUIDANCE-LEAK` の範囲（版 13。固定した行は書き換えず、本注で補う）。モジュールの実体の引数と既定値を置換した後の `do`・`do_levels` も、隠す語を調べる（`validate` だけ。診断は Step を定義したモジュールの定義ファイルに付け、引数の値・隠す語を写さない）。置換の前の字面にすでに語がある水準は定義の側の 1 件にまとめる。ヒントの文面（段 2・3）と、開始点の `guidance` も `body_levels` も持たない章の本文は調べない（D-43 で作成者の規約として受け入れた）。`compile` の結果は変わらない。件数は 34 件のまま
- `E-STRUCTURE` の「`use` と `input` のどちらも無い」の範囲（版 14。固定した行は書き換えず、本注で補う）。入力も `use` も無い終端でない Step を、確認の有無によらず拒否する（確認だけを持つ Step は TASK-63、確認も無い Step は #1709）。終端の Step（`final: true`）は対象外。`validate` と `compile` の両方が検出し、定義（章・モジュール）の Step ごとに 1 件で、値を写さない。件数は 34 件のまま
- `E-REF-STEP` の範囲（版 15。固定した行は書き換えず、本注で補う）。章の `next` が他の章の Step を指す場合にも出る（`transition target is in another chapter`。PACK-43・D-67）。`validate` と `compile` の両方が検出する。開始点は対象外。件数は 34 件のまま
- `do_levels`（語彙 1.6、拡張点の番号なし。PACK-50）の診断（版 11。固定した行は書き換えず、本注で補う）。`E-VOCAB-MISMATCH` の対象に `do_levels` が含まれる（`validate` だけ）。`E-PARSE` は `do_levels` の鍵が `A`・`B`・`C` でないとき（項目 `scope`）と、値が文字列でないときに出る。`E-STRUCTURE` は、鍵 `A`・空または空白だけの値・`do` が無い（または空白だけの）`do_levels` に出る（Step ごとに種類別に 1 件ずつ。`validate` と `compile` の両方が検出する）。`E-GUIDANCE-LEAK` は、その水準で出る `do`（`do_levels` を C → B → A で探した文）も調べる。診断に値・鍵・隠す語を写さない。件数は 34 件のまま
- `normal_speed`（語彙 1.8、拡張点の番号なし。SHELL-26）の診断（版 22。固定した行は書き換えず、本注で補う）。`E-VOCAB-MISMATCH` の対象に `normal_speed` が含まれる（`validate` だけ）。`E-PARSE` は値が真偽値でないとき。`E-STRUCTURE` は、`normal_speed: true` で `processing` が空の Step に出る（Step ごとに 1 件。`validate` と `compile` の両方が検出する）。診断に値を写さない。新しいコードは足さず、件数は 37 件のまま
- `pack.fast_forward`（語彙 1.9、拡張点の番号なし。SHELL-25）の診断（版 23。固定した行は書き換えず、本注で補う）。`E-VOCAB-MISMATCH` の対象に `pack.fast_forward` が含まれる（`validate` だけ。`false` は使用に数えない）。`E-PARSE` は値が真偽値でないとき。構造の検査は無い（どの教材にも付けてよい）。診断に値を写さない。新しいコードは足さず、件数は 37 件のまま
- `pack.round_starts`・`pack.lo_titles`（語彙 1.10、拡張点の番号なし。REVIEW-11）の診断（版 24。固定した行は書き換えず、本注で補う）。
  `E-VOCAB-MISMATCH` の対象に 2 つの欄が含まれる（`validate` だけ。空は使用に数えない）。`E-PARSE` は値の型が違うとき。
  `E-STRUCTURE` は、`round_starts` が無い章か最初の章を指すときと、`lo_titles` に空の ID・名前があるときに出る（`validate` と `compile` の両方が検出する）。
  診断に値を写さない。新しいコードは足さず、件数は 37 件のまま
- `confirm.question`（語彙 1.11、拡張点の番号なし。PACK-54）の診断（版 25。固定した行は書き換えず、本注で補う）。
  `E-VOCAB-MISMATCH` の対象に含まれる（`validate` だけ。`null` は使用に数えない）。`E-PARSE` は値が文字列でないときと、`answer` 以外の確認に書いたとき。
  `E-STRUCTURE` は空白だけの文のとき（`validate` と `compile` の両方が検出する）。診断に値を写さない。新しいコードは足さず、件数は 37 件のまま
- アプリのデモで補足（`detail`）を描かない種類の要素の診断（版 26。固定した行は書き換えず、本注で補う）。
  `E-STRUCTURE` は、`put`・`replace` の `attrs` が `kind` に次の行の種類を明示し、空でない `detail` を持つときに出る
  （開始点・Step ごとに 1 件。`validate` だけが検出し、`compile` は検出しない）。`kind` の無い要素と `set_attr` は調べない。
  `NO_DETAIL_KINDS`: `heading`・`tab`・`button`
  診断に値を写さない。新しいコードは足さず、件数は 37 件のまま。
  種類の一覧の正は `crates/pack/src/app_demo_check.rs` の `NO_DETAIL_KINDS` で、本注と診断の文面が同じ一覧であることは
  `crates/pack/tests/app_demo_detail.rs` が確かめる。試験は、行頭が `` `NO_DETAIL_KINDS`: `` の行（1 行だけ置く）を
  目印に一覧を読む。注の言い回しは変えてよいが、この行の書式は変えない（#2633）
- `views.<ID>.root`（語彙 1.12、拡張点の番号なし。PACK-55・D-153）の診断（版 27。固定した行は書き換えず、本注で補う）。
  `E-VOCAB-MISMATCH` の対象に含まれる（`validate` だけ。`null` は使用に数えない）。
  `E-PARSE` は、値が文字列でないとき・空・`/` で始まる・`/` で終わらないときに出る（項目 `view:<ID>`。`validate` と `compile` の両方が検出する）。
  診断に値を写さない
- 語彙の文書（v1.1）は、本文の上限超過を `E-REF-BODY` の条件に含める。実装では、この上限超過は `E-REF-BODY` ではなく上限超過のコードに当たり、4 節の参照のみの区分にある。`.md` 以外の本文は素の `E-LIMIT`、`.md` の本文は事前走査の `E-LIMIT-MD-SIZE` である。実装の `E-REF-BODY` は、本文の参照が解決できない場合（安全でない本文パス・参照先の不存在・存在するファイルの読み込み時の I/O エラー）に出る。上限超過は含まない（版 6。D-64。固定した行は書き換えず、本注で補う）。件数は 34 件のまま

## 3. 件数の記録

- 本表は 38 件である。版 1 の 32 件は、2026-10-15 に `pack-format.md` の PACK-2〜PACK-28 の行から数えた。版 2 で `E-REF-ELEMENT`、版 3 で `E-VOCAB-MISMATCH`、版 18 で `E-SECRET-SHAPE`、版 19 で `E-FICTIONAL-MARK`、版 21 で `E-VIEW-KIND-UNKNOWN`、版 27 で `E-VIEW-ROOT-TARGET` を足した（変更履歴）
- 数え方: 当該の行から正規表現 `E-[A-Z][A-Z0-9*]*(-[A-Z0-9*]+)*` で取り出して重複を除く。`GUIDE-14` のような ID の後半が当たった数字だけの形は数えない
- PACK-2〜PACK-28 の行には、`E-LIMIT-*`・`E-INSTR-*` は現れない

### 出所の 04 の ID ごとの内訳

| 04 の ID | コード | 件数 |
|---|---|---|
| PACK-2 | `E-PARSE` | 1 |
| PACK-3 | `E-PARSE` | 1 |
| PACK-7 | `E-PARSE` | 1 |
| PACK-12 | `E-EMPTY-NEXT-ACTION` | 1 |
| PACK-13 | `E-NO-CONFIRM` | 1 |
| PACK-15 | `E-STRUCTURE`・`E-REF-REJECTION` | 2 |
| PACK-16 | `E-SLOT-SYNTAX`・`E-SLOT-UNKNOWN`・`E-SLOT-CONTEXT`・`E-SLOT-NO-FALLBACK`・`E-SLOT-NEEDS-DO` | 5 |
| PACK-17 | `E-GUIDANCE-LEAK`・`E-HINT-HIDDEN`・`E-STRUCTURE` | 3 |
| PACK-18 | `E-STRUCTURE` | 1 |
| PACK-19 | `E-MODULE-CYCLE`・`E-STRUCTURE` | 2 |
| PACK-20 | `E-PROFILE-PREFIX`・`E-PROFILE-COMMAND-NAME`・`E-PROFILE-TEXT`・`E-PROFILE-NO-INPUT`・`E-PLAY-INPUT-CLASS` | 5 |
| PACK-21 | `E-PARSE` | 1 |
| PACK-22 | `E-LEFT-MULTI-VIEW`・`E-LEFT-TARGET-VIEW`・`E-LEFT-TARGET-ROW` | 3 |
| PACK-24 | `E-FORMAT-VERSION` | 1 |
| PACK-30 | `E-REF-ELEMENT` | 1 |
| PACK-31 | `E-VOCAB-MISMATCH` | 1 |
| AUTHOR-18 | `E-SECRET-SHAPE`・`E-FICTIONAL-MARK` | 2 |
| ART-1・AUTHOR-2・EXT-8 | `E-VIEW-KIND-UNKNOWN` | 1 |
| PACK-55 | `E-VIEW-ROOT-TARGET` | 1 |
| PACK-28 | `E-REF-STEP`・`E-REF-VIEW`・`E-REF-FIXTURE`・`E-REF-HINT`・`E-REF-REJECTION`・`E-REF-MODULE`・`E-REF-COMMAND`・`E-REF-BODY`・`E-DUP-ID`・`E-UNREACHABLE`・`E-DEAD-END`・`E-MODULE-CYCLE`・`E-EMPTY-NEXT-ACTION`・`E-NO-CONFIRM`・`E-FORMAT-VERSION`・`E-STRUCTURE` | 16 |

件数は ID ごとの出現数であり、足し合わせても本表の件数にはならない（同じコードが複数の ID に現れるため）。

### 区分の内訳

| 区分 | 件数 |
|---|---|
| 語彙の文書（v1） | 15 |
| 語彙の文書（v1.1） | 7 |
| 語彙の文書（v1.3） | 8 |
| 実装にだけある | 8（`E-STRUCTURE`・`E-REF-COMMAND`・`E-REF-ELEMENT`・`E-VOCAB-MISMATCH`・`E-SECRET-SHAPE`・`E-FICTIONAL-MARK`・`E-VIEW-KIND-UNKNOWN`・`E-VIEW-ROOT-TARGET`） |
| 合計 | 38 |

### 実装の列挙との対応

`DiagCode::ALL` は 45 件である。内訳は、本表 38 件、本表外 2 件（5 節）、上限超過 5 件（4 節）である。

## 4. 上限超過のコード（参照のみ）

次のコードの値・条件・拒否の動作の正は、`engine-safety.md`（SAFE-17〜SAFE-24・SAFE-43）と contract の `PackLimitCode`（TASK-199）である。本一覧は条件を再定義せず、件数にも数えない。

- `E-LIMIT-PACK-SIZE`・`E-LIMIT-MD-SIZE`: SAFE-22・AUTHOR-10
- `E-LIMIT-DEPTH`・`E-LIMIT-SYMLINK`: SAFE-43・AUTHOR-10
- `E-LIMIT`: AUTHOR-10・AUTHOR-11

- 素の `E-LIMIT` は contract の `PackLimitCode` に無い。専用の `PackLimitCode` を持たない上限超過（エントリ数・`.md` 以外の本文・展開後の大きさなど）に使うコードとして、参照のみの区分に置き、件数に数えない（D-64）。語彙の文書の本文の上限超過との対応は、2 節の注を参照する
- 上限超過は、中身を読まずに拒否する（SAFE-22・SAFE-43）。本一覧はこの条件を緩めない

## 5. 本表に入れないコード

- `E-PLAY-INCOMPLETE`・`E-PLAY-CATEGORY-MISMATCH`: PoC の語彙 v1 の 13 節と骨格の列挙にはあるが、04 に出所が無い。版 1 では固定せず、件数に数えない。本表外に置く扱いは D-64 で確定した。一致の検査は本表外の区分として照合する。どちらも `fandhe-pack test`（TASK-404）が出すコードで、版 16（TASK-404 3/3）から `test` が不合格 1 件ごとに出す（模範解答は `E-PLAY-INCOMPLETE`、誤入力・文面の確認・案内レベルの確認は `E-PLAY-CATEGORY-MISMATCH`）。04 に出所ができ、`test` が実装されたら、本表に行を足して版を上げる
- `E-INSTR-*`: PACK-49・INSTR-18 の検討中の案である。講師資料の契約（TASK-559）が持つ
- 実行時の読み込みの拒否理由（`too_large`・`too_deep` など）: CLI の診断コードではない。contract の `LimitReason` が持つ

## 6. 本一覧を入力にするタスク

TASK-40・TASK-42〜TASK-47・TASK-49〜TASK-59（spec の 05 の入力欄に TASK-195 が書かれていることを 2026-10-15 に確認した）、TASK-400（一致の検査）、TASK-398、TASK-399、TASK-604、TASK-559、TASK-189（診断コードの追加の手続き）。

## 7. 変更履歴

| 版 | 決定日 | 内容 | 理由 |
|---|---|---|---|
| 1 | 2026-10-15 | 初版。04 の PACK-2〜PACK-28 に現れる 32 件を固定。`E-LIMIT-*` は参照のみ | TASK-195 |
| 2 | 2026-10-18 | `E-REF-ELEMENT` を足し、33 件にした。04 の PACK-30 は検査の範囲（存在しない要素への `remove`・`set_attr`）を定めるがコード名を持たず、名前は実装の側で付けた。既存の行は変えていない | TASK-58 2/2・D-43 |
| 3 | 2026-10-18 | `E-VOCAB-MISMATCH` を足し、34 件にした。04 の PACK-31 は宣言と使用の食い違いを診断にすると定めるがコード名を持たず、名前は実装の側で付けた。既存の行は変えていない | TASK-59 1/2・D-43 |
| 4 | 2026-10-18 | `E-VOCAB-MISMATCH` の対象に `confirm.options[].label`（語彙 1.3）を加えた。行は書き換えず、表の後の注で補った。件数は 34 件のまま | TASK-59 2/2・D-43 |
| 5 | 2026-10-18 | `E-VOCAB-MISMATCH` の対象に EP-13（`views.<ID>.body`、語彙 1.4）を加えた。行は書き換えず、表の後の注で補った。件数は 34 件のまま | TASK-66 1/2・D-43 |
| 6 | 2026-10-20 | 一覧の正の明記、`E-REF-BODY` と上限超過のコードの対応の注、`E-LIMIT*`・`E-PLAY-*` の区分の確定、一致の検査の所在を加えた。行は書き換えず、件数は 34 件のまま | TASK-400 2/2・D-64 |
| 7 | 2026-10-21 | `E-VOCAB-MISMATCH` の対象に承認の `input.revise`（語彙 1.5）を加えた。行は書き換えず、表の後の注で補った。件数は 34 件のまま | TASK-62 2/2・PACK-42・D-69 |
| 8 | 2026-10-21 | `E-VOCAB-MISMATCH` の対象に実行環境の操作 `env_action`（語彙 1.5）を加えた。`E-PARSE`・`E-STRUCTURE` の対象に `env_action` の誤りを補った。行は書き換えず、表の後の注で補った。件数は 34 件のまま | TASK-64 1/2・PACK-34・D-69 |
| 9 | 2026-10-21 | `E-STRUCTURE` の対象に、確認 `answer` の選択肢の `label` の欠けを加えた（`validate` だけが検出する）。行は書き換えず、表の後の注で補った。件数は 34 件のまま | TASK-65 1/2・PACK-37・D-67 |
| 10 | 2026-10-21 | 案内レベルの 3 つの診断（`E-GUIDANCE-LEAK`・`E-HINT-HIDDEN`・`body_levels` の鍵 `A` の `E-STRUCTURE`）の検出の所在を、表の後の注で補った。`E-GUIDANCE-LEAK`・`E-HINT-HIDDEN` は `validate` だけが検出する。行は書き換えず、件数は 34 件のまま | TASK-49 2/2・PACK-17 |
| 11 | 2026-10-22 | `do_levels`（語彙 1.6）の診断（`E-PARSE`・`E-STRUCTURE`・`E-VOCAB-MISMATCH`・`E-GUIDANCE-LEAK` の対象）を、表の後の注で補った。行は書き換えず、件数は 34 件のまま | TASK-70 2/2・PACK-50・D-55 |
| 12 | 2026-10-22 | `param_types`（語彙 1.7）の診断（`E-PARSE`・`E-STRUCTURE`・`E-VOCAB-MISMATCH` の対象）を、表の後の注で補った。行は書き換えず、件数は 34 件のまま | TASK-71 2/3・PACK-51・D-43 |
| 13 | 2026-10-22 | `E-GUIDANCE-LEAK` が、モジュールの引数を置換した後の `do`・`do_levels` も調べることを、表の後の注で補った。行は書き換えず、件数は 34 件のまま | TASK-71 3/3・PACK-52・D-43 |
| 14 | 2026-10-22 | `E-STRUCTURE` の対象に、入力も `use` も確認も無い終端でない Step を加えた。行は書き換えず、表の後の注で補った。件数は 34 件のまま | PACK-19・D-69（#1709） |
| 15 | 2026-10-22 | `E-REF-STEP` の対象に、章の `next` が他の章の Step を指す場合を加えた。行は書き換えず、表の後の注で補った。件数は 34 件のまま | PACK-43・D-67（TASK-67） |
| 16 | 2026-10-23 | `E-PLAY-INCOMPLETE`・`E-PLAY-CATEGORY-MISMATCH` を `fandhe-pack test` が出すようになったことを、5 節の注で補った。行は書き換えず、本表外のまま、件数は 34 件のまま | TASK-404 3/3（#651）・AUTHOR-4 |
| 17 | 2026-10-24 | 作成者向けの早見表（8 節）を足した。2 節・4 節・5 節の行は書き換えず、件数は 34 件のまま | TASK-412・AUTHOR-12 |
| 18 | 2026-10-26 | `E-SECRET-SHAPE` を足し、35 件にした。04 の AUTHOR-18 はコード名を持たず、名前は実装の側で付けた。`validate` だけが検出する。既存の行は変えていない | TASK-420 1/2・AUTHOR-18・D-81 |
| 19 | 2026-10-26 | `E-FICTIONAL-MARK` を足し、36 件にした。04 の AUTHOR-18 はコード名を持たず、名前は実装の側で付けた。`validate` だけが検出する。固定した `E-SECRET-SHAPE` の行は書き換えていない（その行の「【架空】の印は調べない」は、そのコードについては今も正しい） | TASK-420 2/2・AUTHOR-18・D-81 |
| 20 | 2026-10-28 | `E-NO-CONFIRM` が `test` でも、確認の操作なしで達成になった件（R-22）に出ることを、2 節の表の後の注で補った。`E-EMPTY-NEXT-ACTION` は固定の行のとおり。行は書き換えず、件数は 36 件のまま。新しいコードは足さず、流用は実装の側で決めた細目である | TASK-405 1/2・AUTHOR-5 |
| 21 | 2026-11-03 | `E-VIEW-KIND-UNKNOWN` を足し、37 件にした。ビューの `kind` の綴りの誤りを `validate`・`compile` が止める。既存のコードで表せるときは流用する既定（`docs/extension-point-procedure.md` の 5 節）から外れて新しいコードにしたのは、D-97 が「表示側の fail-closed は変えず、未知の `kind` を報告する新しい診断コードを足す」と決めたためである。`kind` の欠け・文字列でない値は `E-PARSE`。既存の行は書き換えていない | TASK-796・D-97・ART-1・AUTHOR-2・EXT-8 |
| 22 | 2026-11-17 | `normal_speed`（語彙 1.8）の診断（`E-PARSE`・`E-STRUCTURE`・`E-VOCAB-MISMATCH` の対象）を、表の後の注で補った。行は書き換えず、件数は 37 件のまま | #1043・SHELL-26 |
| 23 | 2026-11-17 | `pack.fast_forward`（語彙 1.9）の診断（`E-PARSE`・`E-VOCAB-MISMATCH` の対象）を、表の後の注で補った。行は書き換えず、件数は 37 件のまま | #1045・SHELL-25 |
| 24 | 2026-12-03 | `pack.round_starts`・`pack.lo_titles`（語彙 1.10）の診断（`E-PARSE`・`E-STRUCTURE`・`E-VOCAB-MISMATCH` の対象）を、表の後の注で補った。行は書き換えず、件数は 37 件のまま | #1102・REVIEW-11 |
| 25 | 2026-12-09 | `confirm.question`（語彙 1.11）の診断（`E-PARSE`・`E-STRUCTURE`・`E-VOCAB-MISMATCH` の対象）を、表の後の注で補った。行は書き換えず、件数は 37 件のまま | #2514・PACK-54 |
| 26 | 2026-12-10 | アプリのデモで補足を描かない種類の `detail`（`E-STRUCTURE` の対象）を、表の後の注で補った。行は書き換えず、件数は 37 件のまま | #2558・ART-1 |
| 27 | 2026-12-10 | `E-VIEW-ROOT-TARGET` を足し、38 件にした。`views.<ID>.root`（語彙 1.12）の `E-PARSE`・`E-VOCAB-MISMATCH` を表の後の注で補った。既存の行は変えていない | #2555・PACK-55・D-153 |

## 8. 作成者向けの早見表

作成者が診断を直すときの手引きである（TASK-412・AUTHOR-12）。条件の要旨の正は 2 節・4 節・5 節であり、ここでは言い換えない。「出すコマンド」は、既存の注（2 節）と `docs/cli.md` の 12 節、および `crates/pack/src/` を読んだ結果による。コードを読んでも決められなかったものは「未確認」と書く。この表の行は 2 節の件数に数えない。

| コード | 出すコマンド | 直すときに見る資料 |
|---|---|---|
| `E-PARSE` | validate・compile（`test` の関門でも出る） | `docs/schema-format-b.md`・`docs/vocabulary/README.md` |
| `E-FORMAT-VERSION` | validate・compile（`test` の関門でも出る） | `docs/schema-format-b.md` |
| `E-STRUCTURE` | validate・compile（`test` の関門でも出る）。`answer` の選択肢の `label` の欠けと、アプリのデモで補足を描かない種類の `detail` は validate だけ | `docs/schema-format-b.md`・`docs/views.md` |
| `E-REF-STEP` | validate・compile（`test` の関門でも出る） | `docs/schema-format-b.md` |
| `E-REF-VIEW` | validate（`compile` が出すかは未確認。`test` の関門でも出る） | `docs/views.md` |
| `E-REF-FIXTURE` | validate（`compile` が出すかは未確認。`test` の関門でも出る） | `docs/schema-format-b.md` |
| `E-REF-HINT` | validate（`compile` が出すかは未確認。`test` の関門でも出る） | `docs/schema-format-b.md` |
| `E-REF-REJECTION` | validate（`compile` が出すかは未確認。`test` の関門でも出る） | `docs/schema-format-b.md` |
| `E-REF-MODULE` | validate・compile（`test` の関門でも出る） | `docs/schema-format-b.md` |
| `E-REF-COMMAND` | validate（`compile` が出すかは未確認。`test` の関門でも出る） | `docs/schema-format-b.md` |
| `E-REF-ELEMENT` | validate だけ（`test` の関門でも出る） | `docs/schema-format-b.md`（`put`・`replace` の経路） |
| `E-VOCAB-MISMATCH` | validate だけ（`test` の関門でも出る） | `docs/vocabulary/README.md`（`pack.vocab` の宣言）・`docs/pack-authoring.md` |
| `E-REF-BODY` | validate・compile（`test` の関門でも出る） | `docs/schema-format-b.md` |
| `E-DUP-ID` | validate・compile（`test` の関門でも出る） | `docs/schema-format-b.md` |
| `E-UNREACHABLE` | validate だけ（`test` の関門でも出る） | `docs/schema-format-b.md` |
| `E-DEAD-END` | validate だけ（`test` の関門でも出る） | `docs/schema-format-b.md` |
| `E-MODULE-CYCLE` | validate・compile（`test` の関門でも出る） | `docs/pack-authoring.md` |
| `E-EMPTY-NEXT-ACTION` | validate（`compile` が出すかは未確認。`test` の関門でも出る） | `docs/pack-authoring.md` |
| `E-NO-CONFIRM` | validate（`compile` が出すかは未確認。`test` の関門でも出る） | `docs/pack-authoring.md` |
| `E-SLOT-SYNTAX` | validate（`compile` が出すかは未確認。`test` の関門でも出る） | `docs/pack-authoring.md` |
| `E-SLOT-UNKNOWN` | validate（`compile` が出すかは未確認。`test` の関門でも出る） | `docs/pack-authoring.md` |
| `E-SLOT-CONTEXT` | validate（`compile` が出すかは未確認。`test` の関門でも出る） | `docs/pack-authoring.md` |
| `E-SLOT-NO-FALLBACK` | validate（`compile` が出すかは未確認。`test` の関門でも出る） | `docs/pack-authoring.md` |
| `E-SLOT-NEEDS-DO` | validate（`compile` が出すかは未確認。`test` の関門でも出る） | `docs/pack-authoring.md` |
| `E-GUIDANCE-LEAK` | validate だけ（`test` の関門でも出る） | `docs/pack-authoring.md` |
| `E-HINT-HIDDEN` | validate だけ（`test` の関門でも出る） | `docs/pack-authoring.md` |
| `E-SECRET-SHAPE` | validate だけ（`test` の関門でも出る） | `docs/pack-authoring.md` |
| `E-FICTIONAL-MARK` | validate だけ（`test` の関門でも出る） | `docs/pack-authoring.md` |
| `E-PROFILE-PREFIX` | validate（`compile` が出すかは未確認。`test` の関門でも出る） | `docs/operation-profile.md` |
| `E-PROFILE-COMMAND-NAME` | validate（`compile` が出すかは未確認。`test` の関門でも出る） | `docs/operation-profile.md` |
| `E-PROFILE-TEXT` | validate（`compile` が出すかは未確認。`test` の関門でも出る） | `docs/operation-profile.md` |
| `E-PROFILE-NO-INPUT` | validate（`compile` が出すかは未確認。`test` の関門でも出る） | `docs/operation-profile.md` |
| `E-PLAY-INPUT-CLASS` | test だけ | `docs/cli-guide.md` の 4.3 節・`docs/operation-profile.md` |
| `E-LEFT-MULTI-VIEW` | validate（`compile` が出すかは未確認。`test` の関門でも出る） | `docs/views.md` |
| `E-LEFT-TARGET-VIEW` | validate（`compile` が出すかは未確認。`test` の関門でも出る） | `docs/views.md` |
| `E-LEFT-TARGET-ROW` | validate（`compile` が出すかは未確認。`test` の関門でも出る） | `docs/views.md` |
| `E-VIEW-KIND-UNKNOWN` | validate・compile（`test` の関門でも出る） | `docs/views.md` |
| `E-VIEW-ROOT-TARGET` | validate・compile（`test` の関門でも出る） | `docs/views.md` |
| `E-PLAY-INCOMPLETE` | test だけ | `docs/cli-guide.md` の 4.3 節 |
| `E-PLAY-CATEGORY-MISMATCH` | test だけ | `docs/cli-guide.md` の 4.3 節 |
| `E-LIMIT` | 読み込み（すべてのコマンド） | `docs/cli.md` の 8 節 |
| `E-LIMIT-PACK-SIZE` | 読み込み（すべてのコマンド） | `docs/cli.md` の 8 節 |
| `E-LIMIT-MD-SIZE` | 読み込み（すべてのコマンド） | `docs/cli.md` の 8 節 |
| `E-LIMIT-DEPTH` | 読み込み（`metrics` も出す） | `docs/cli.md` の 8 節 |
| `E-LIMIT-SYMLINK` | 読み込み（`metrics` も出す） | `docs/cli.md` の 8 節 |
