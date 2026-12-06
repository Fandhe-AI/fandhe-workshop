# 既知の不足（忠実さの限界）

エンジンの語彙では表せず、回避で書く範囲の一覧です。教材の作成者が「書けない」と迷ったときに、限界と回避を
引ける場所として置きます。語彙ではなく実行時の振る舞いの限界で、使い方で避けるもの（SAVE-12 など）も同じ形で記録します。

- ID は、公開の資料の ID（H-3・G-4）か、仕様の要件の ID（AUTHOR-13・FEND-22・SAVE-12 など）を使います。仕様は private の submodule にあるため、本文は転記せず ID で参照します
- 公開の資料の整備（TASK-411）で、PoC の記録で名指しされた不足のうち、今のエンジンで状態を確かめられたものを追記しました（2026-10-20）。確かめられなかった ID は、末尾の「確かめていない ID」に書きます
- 解消した ID も消さずに残し、状態の欄に解消した決定・タスクを書きます。PoC の記録の ID を引いたときに、たどれるようにするためです
- 記録は、書けなかった箇所・求める機能・ID の順に並べます

| ID | 限界 | 状態 | 回避 | 根拠の試験 |
|---|---|---|---|---|
| H-2 | 自然文の内容（含む語など）で規則を分けられない | 足さないと決定（D-43、PACK-41）。内容で分ける書き方は `E-PARSE`。`when` の内容らしい条件は `compile` だけが拒否し、`validate` は条件の語彙を検査しないため通す | Step を分ける、`choice` にする、受け付けた後の確認で人が判断する | `crates/pack/tests/text_rule_content.rs` の `pack41_`・`crates/core/tests/text_judge.rs` の `pack41_rule_choice_ignores_words` |
| H-3 | 受講者が選んだ値を、文中・経路・属性に差し込めない | 足さないと決定（D-50、PACK-39） | 起こりうる入力を規則として列挙する | `crates/pack/tests/chosen_value_gap.rs` の `pack39_` |
| PACK-45 | 案内レベル・本文に出す引数の値・ヒントの文面を、モジュールの実体ごとに変えられない | 案内レベルは足さないと決定（D-55、GUIDE-13）。`use` に `guidance` を書くと `compile`・`validate` とも `E-PARSE`。本文への差し込みとヒントの文面は決定が無い（GUIDE-15。IR 版 2 の本文の木と合わせて決める）。本文の木とヒントの文面に引数が入らない現状は、TASK-302 で観察として固定した（2026-10-23） | 水準は章の開始点の `starts[].guidance` で渡す。ヒントは ID を引数で渡し、実体ごとに別のヒントを定義する。本文は言い換え、水準別の版は `body_levels` で書く。実体ごとに変えたい語は引数で `do` に渡し、拒否・問い返しの文面から `{{step_do}}` で引く | `crates/pack/tests/per_instance_guidance_gap.rs` の `pack45_`、`crates/pack/tests/run_wide_guidance_rounds.rs` の `guide13_`、`crates/pack/tests/body_arg_gap.rs` の `guide15_` |
| PACK-46 | Step ごとの上流の行（対応表）を教材パックに持てず、エンジンは Step と結びつけない。参照元の版を上げたときに影響する Step の洗い出しもエンジンに無い。ヒントの括弧書きをコマンドの外に置く約束は検査されない | 足さないと決定（D-70（2026-10-22）、PACK-46）。Step に上流らしい欄を書くと `compile`・`validate` とも `E-PARSE` | 対応表は教材 repo の読み込まれない別の文書に置き、教材テストで Step ID と突き合わせる。Step ID は `fandhe-pack vocab` の表の `scope,step` で取る。洗い出しは `tools/upstream-impact.mjs`（対応表の CSV 版 1。`docs/pack-authoring.md`）で行い、版を上げる手順は `docs/upstream-bump-procedure.md` に従う。参照版はパック全体の `refs` に書く。ヒントの括弧書きはコマンドの外（ヒントの別の文）に置く | `crates/pack/tests/upstream_map_gap.rs` の `pack46_` |
| PACK-51 | モジュールの先頭の Step を、呼び出しごとに省けない | 省ける語は足さないと決定（D-43、PACK-51）。`use` や Step に省く欄を書くと `compile`・`validate` とも `E-PARSE`。引数の型と範囲は `param_types`（v1.7）で宣言すれば拒否する（宣言しない引数は検査しない） | 先頭の Step を振り分けの Step にし、`next[].when` の `param` で後ろの Step を飛ばす。引数は `param_types` で宣言する | `crates/pack/tests/module_first_step_gap.rs`・`module_arg_types.rs` の `pack51_`、`module_skip_steps.rs` の `mod17_` |
| PACK-50 | 復元（再読み込み）の後の拒否行の `message` に `{{step_do}}` があると、案内レベルによらず水準 A の `do` が出うる | `do_levels`（語彙 1.6）は実装済み（D-55）。次の行動は判定の時点で充填済みの値を保持するため影響しない。`message` の再充填の水準は未結線（GUIDE-16、TASK-307・TASK-308）。開始点の水準は `Begin` が反映する（TASK-294 1/2）。起動の入口 `Session::begun_at` も同じ規則で反映する（#2164。2026-11-16） | `message` に `{{step_do}}` を使わず、`next_action` に置く | `crates/pack/tests/do_levels.rs` の `pack50_`（復元の経路は未試験） |
| START-BEGIN（#2164） | 起動の入口を `Session::entered_at` から `Session::begun_at` に替えたため、履歴の最初の状態が変わった。2026-11-16 より前の起動で保存した履歴（開始点の `effects` を適用しない状態から作ったもの）は、再生の結果が合わず開けない見込み。変換は作らない | 割り切り。配信は未実装で、受講者の実データは無い（2026-11-16） | 履歴を捨てて新しく始める | `crates/web/tests/start_begin_host.rs`（新しい入口での再読み込み・読み込み）、`crates/core/tests/begun_at.rs` |
| G-4 | 本文を出せなかった時代の回避（属性の書き換え）。本文を出すことは解消済み | 一部を語彙 1.4 で解消（EP-13、PACK-38）。画面への表示も結線済み（ART-18、TASK-489 1/2） | 選択ごとに属性へ固定値を書く | 同上と `crates/pack/tests/view_body.rs` |
| H-6 | 無い要素への `remove`・`set_attr` が、実行時の警告になるまで分からなかった | 一部を解消。`validate` が `E-REF-ELEMENT` で静的に報告する（PACK-30、D-43）。順序に依る不在などの近似の限界は残る | 教材テストの模範解答と実行時の警告で補う（`docs/pack-authoring.md` の「存在しない要素への `remove`・`set_attr`」） | `crates/pack/tests/missing_elements.rs` の `pack30_` |
| H-7 | 開始点（`starts`）が 0 件の教材が `validate` を通った | 解消。`E-STRUCTURE` で拒否する（PACK-25） | 不要（章に 1 件以上の開始点を書く） | `crates/pack/tests/no_starts.rs` の `pack25_` |
| H-8 | `vocab` コマンドが EP-9 を数えなかった | 解消。`requires` または `unmet` を持つ開始点が指す Step の行に数える（TASK-409、AUTHOR-17、D-64）。TASK-51 以降、片方だけの開始点は `compile` の関門で `E-STRUCTURE` になるため、`vocab` は `unmet` だけの開始点を数えない（`validate` の語彙の検査は片方だけでも EP-9 を使ったと判定する） | 不要 | `crates/pack/tests/vocab_command.rs` の `author17_` |
| AUTHOR-13（1） | flow 形式の中で引用符なしの `{{step_do}}` を書くと `E-PARSE` になるが、その注意書きが無かった | 資料の説明の欠けとして解消（`docs/schema-format-b.md` の 9 節、TASK-411） | 差し込みの枠を含む値は引用符で囲む | `crates/pack/tests/format_b.rs` の `author13_` |
| AUTHOR-13（2） | 「Claude Code 風」に当たる外観の定義が無かった | 資料の説明の欠けとして解消（`docs/operation-profile.md` の 2 節、TASK-411）。外観ごとの見た目の画面への反映は未実装 | 外観の 4 値の意味と、製品名つきの外観が無いことを読む | `crates/pack/tests/appearance.rs`（4 値の閉じた集合と、スタイル欄が 0 件であること） |
| AUTHOR-15 | エディタの補完・検証に使う機械可読のスキーマ（JSON Schema）が無く、エディタが欄の名前と型を補完しない | 初期は文書だけと決定（TASK-414 の決定、2026-10-31。TASK-418）。欄・型の正は `docs/schema-format-b.md` | `docs/schema-format-b.md` を見て書き、`fandhe-pack validate` で確かめる | なし（文書の記述だけ） |
| FEND-22 | 4,096 件の安全弁（左のビューの 4,095・4,096・4,097 件はブラウザ試験 `artifact-limit` で確認済み。`docs/testing.md` 5.295。表示は先頭の 4,095 件と状態の行で、ART-14 の文の「先頭の 4,096 件」とは 1 件違う）に当たった list は、4,096 件目以降が見えない（先頭の 4,095 件と状態の行だけを出す。ログ・復習は畳みで届かないが、届けば最新の側が隠れる。左のビューは最新の Step の行だけで 4,096 件を超えると届く）。1,000 項目を超えて畳んだ右のログ・復習の要約行は、開いて中身を見られない。章の単位のグループは無く、古い Step をまとめた集約行で代える。左のビューは古い Step の行を要約 1 行に畳む（TASK-484 1/2）が、最新の Step だけで 1,000 項目を超える場合は目安を超えたまま出る。差分の hunk 単位の畳みは決定 D-46 が触れておらず未実装（要確認）。7 種のビューの本体を製品へ結線したら、本体ごとに畳みを見直す | 未実装（TASK-360 1/2・2/2。開き方は開くと目安を超えうるため未試作。左のビューの畳みは TASK-484 1/2 で実装。世代をまたぐ畳みの固定は TASK-232 2/3・`docs/testing.md` 5.317。右のログは畳まれる行の複製を作らないが、種類の判定の走査は全ログに残る。2 周分の通しの再描画は開発機で行の数 500 なら p95 が閾値以内、1,200 以上は超える場合がある。基準端末 A の Chrome の原本 155 では、行の数 500〜2,000 の 6 段階すべてで p95 が閾値以内（最大 14,700 us。2026-11-08）で、1 グループのログは 3,000 項目以上で超える。TASK-232 3/3・`docs/testing.md` 5.319・5.483。2 周分の通し（試験用の `module-reuse-rounds`・条件 A）の右のログの項目数の最大は 56 で目安以内。native の描画で数えた値で、ブラウザの値は未確認。TASK-454 1/2・`docs/testing.md` 5.349。右のログは元の行が 4,097 件を超える入力でも 1,000 項目に畳まれ、`data-list-error`・`data-list-limit` が出ず、安全弁に届かないことをブラウザ試験 `log-limit` で確認済み。TASK-454 2/2・`docs/testing.md` 5.350） | 古い行は畳まれる前に右のログで読む。畳まれる前の行数は要約行の `data-fold-rows` に出る | `crates/web/tests/list_fold.rs`・`crates/web/tests/list_limit.rs`・`crates/web/tests/artifact_fold.rs` |
| SAVE-12 | 古いタブの保存を止める照合（起動番号）と書き込みは、タブ間で原子的ではない。照合の直後に別のタブが同じ教材を開くと、古いタブが 1 回だけ書きうる | 排他は入れないと判断（TASK-324 1/2。原子性を要件にするには仕様の決定が要る） | 同じ教材は 1 つのタブで開く。古いタブは再読み込みする | `crates/web/tests/boot_guard.rs` の `限界_` |
| SAVE-13 | 古いタブで行った操作は保存されず、新しいタブの履歴とも合流しない | 合流の規則は足さないと決定（D-56。TASK-325 2/2）。古いタブには保存されていない旨の表示を出す | 同じ教材は 1 つのタブで開く。古いタブで続けたいときは再読み込みする（新しいタブの保存済みの履歴から続く） | `tools/browser/stale-tab.test.mjs`・`crates/web/tests/boot_guard.rs` の交互 10 回ずつの試験 |
| SAFE-30 | 秘密情報の検出は固定の 15 形に限り、一般の検出率を保証しない（見逃しも過剰な検出もある）。履歴ファイルの読み込みの内容は調べない | 教材パックの `validate`（`E-SECRET-SHAPE`。TASK-420 1/2）も同じ 15 形の限界を共有する。練習データの【架空】の印（`E-FICTIONAL-MARK`。TASK-420 2/2）は印の有無だけを見て内容の真偽を判定せず、宣言のない練習データ・章の本文も調べない。実在の名前との紛らわしさは D-81 により `validate` の対象外（公開前の確認）。形を少数追加すると決定（D-45。TASK-165 1/2）。追加の 5 形の選定は 2026-10-21 にユーザーが確定（D-66）。見逃し・誤検出を減らす規則の調整は未実施 | 検出されない形の値は入力しない。誤検出は「このまま保存する」で保存できる | `crates/core/tests/secret_scan.rs`・`crates/web/tests/secret_notice.rs`・`tools/browser/secret-warning.test.mjs`・`crates/web/tests/history_import.rs`（記録は `docs/testing.md` 5.184・5.185） |
| JUDGE-24 | 上限を超える貼り付けを切った後、Ctrl+Z で貼り付けの前に戻らない。取り消しの履歴もまるごと消える | 取り消しは対象外と決定（2026-10-21。#1667） | 貼り付けを取り消したいときは、手で消すか、貼り付ける前に文字列を短くする | `tools/browser/input-limit.test.mjs` の J-1〜J-5（取り消しは試験しない。試作の記録は `docs/testing.md` 5.189） |
| PACK-33 | 1 つの確認で複数の対象を分類させ、対象ごとの正誤を取ることはできない | 足さないと決定（D-69、PACK-33） | 対象ごとに Step を分ける（`docs/pack-authoring.md` の「複数の対象を 1 つずつ分類する確認」） | `crates/pack/tests/split_answer.rs` の `pack33_` |
| H-12 | `prefers-reduced-motion: reduce` では段階の表示を出さず結果だけを出すため、処理中に段階を見て Esc で止める体験（ST-1.5。LO-3）ができない。動きの設定は読み込み時に 1 回だけ読むため、開いたままの切り替えには追随しない | 現状の方式のまま確定（D-82、2026-10-26。A11Y-12・A11Y-13・A11Y-29）。エンジンは停止を体験させる仕組みを足さず、教材内に動きの設定も置かない。`reduce` でも停止の操作の意味は変わらず、処理中の窓（進行の間隔は 300ms で `reduce` に依らない）も残る。教材の側の補い（INTRO-20）は未決（TASK-607）。教材内の動きの設定が無いこと（`E-PARSE`）と、`reduce` でも Step の文面・チェックポイントの復帰・差し戻し→再承認が同じ結果になることを確認済み（TASK-378 2/2）。再実行による再開の場面と、教材の側の補いの形（INTRO-20・TASK-607）は未確認。人による確認（実機の OS の設定の切り替え・支援技術）は 0 件 | 設定を変えたら教材を開き直す。LO-3 は ST-1.5 以外の場面で教材の側が補う | `tools/browser/reduced-motion-st15.test.mjs`・`crates/web/tests/reduced_motion_contract.rs`・`tools/browser/reduced-motion-lo3.test.mjs`（`docs/testing.md` 5.307・5.310） |
| ART-17（G-8） | 左の成果物の変化の印は行単位で、どの欄が変わったかを示さない。カードの状態が下書きからオープンに変わっても、行に【変更】と出るだけ | 足さないと決定（D-49（2026-10-12）、ART-17）。見直しの条件は、人の試行で「どの欄が変わったか分からない」という観察が出たとき。人の評価は 0 件 | 教材の本文・`do` で、変わる欄を言葉で書く。前後の切り替えで比べるよう案内する | `tools/browser/card-row-mark.test.mjs`・`crates/web/tests/card_view_a_contract.rs`・`card_view_b_contract.rs`（記録は `docs/testing.md` の 5.297） |
| ART-18 | 文書ビューの本文は、`body: shown`・文書ビュー・`fixture` つきの要素・IR の木がそろうときだけ出る。そろわないとき（`body` 省略・`hidden`、`fixture` なし、文書以外のビュー）は区画を出さず、理由の文も出さない。`.md` 以外は解釈されず `pre > code` の 1 ブロック。`replace` の前後はブロック単位で示さない | 載せる案を実装済み（D-50・D-51。TASK-489 1/2）。残る限界は現状の観察として固定（TASK-489 2/2）。IR の大きさは未測定（PACK-26）。人の評価は 0 件 | `body: shown` を宣言し、要素は `fixture` つきで規則の効果で置く。本文は `.md` で書く。前後の比較は本文・`do` で言葉で案内する | `tools/browser/doc-body-limits.test.mjs`・`doc-body.test.mjs`（記録は `docs/testing.md` の 5.300） |
| PACK-21 | 外観（`pack.appearance.theme`）は製品の画面に未結線で、`data-theme` が付かず外観ごとの CSS も無い。左のビューの変化の印がどの外観でも残ることは、代役の部品を `data-theme` つきの要素に置いた検査で確かめた | 未結線（画面全体の枠の担当）。2026-10-25 時点 | 外観に頼らず、印の記号と文字（3 手段）で変化を伝える | `tools/browser/theme-marks.test.mjs`（記録は `docs/testing.md` の 5.303）。第 2 教材（`reading`）の実測（2026-11-03）: `main` の `data-theme` なし・本文 16px・行間 1.2 倍で、SECOND-10 の 18px・1.75 倍は未達（結線されたら `choice-journey` の設定に `appearance` を足すと主張できる。5.449） |
| PACK-22 | `world_list: hidden` は世界状態の行を作らず、7 本の一覧がどれも項目 0 件になる。7 種の行はどれも世界状態の行から作るため（種類ごとの描画部品の結線の後も同じ）、指せる行と文書ビューの本文も消える | 結線済み（TASK-481 1/2）。種類ごとの描画部品の結線（#2062〜#2068）の後も変わらないことを確かめた（`engine_parts.rs` の `world_list` の分岐。2026-11-05）。SECOND-8（第 2 教材の文書ビューの 5 行）とは両立しない | 指す操作や文書の本文を使う教材では `world_list: hidden` を使わない | `crates/web/tests/left_pane_view.rs`・`tools/browser/left-pane.test.mjs`（記録は `docs/testing.md` の 5.302）。ブラウザでの完走は `tools/browser/choice-journey.test.mjs`・設定 `tools/browser/choice-journey/choice-only-pack.json`（5.436・5.437。2026-11-02。第 2 教材は設定 `review-request.json` が `main/st-2:accepted` で止まることを固定した。5.445。左の行が 0 件であることも同じ設定で固定した（5.447）。開始点の `effects` を画面が適用しないことも重なり、そのままの例は最後の Step で止まる。2026-11-16 以降は起動の入口が開始点の `effects` を適用する（#2164）ため、この前提は変わる。`main/st-2:accepted` の期待は再確認が要る）。第 3 教材（`task-breakdown`）も同じ回避をとり、行を最初の選択肢の受付で置いた。`template-workshop/examples/task-breakdown/docs/requirements.md` の 5.2 と `docs/testing.md` の 5.457。TASK-217 は未着手） |
| SECOND-6（行の文面） | 文書のビューの行に、属性（`title`・`state`・`detail`）の文字が出るようになった（#2063。2026-11-05）。第 2 教材の派生版（`world_list: shown` に直したもの）では、行の文字が受付ごとに変わる（例: `review/to` の「未入力」→「入力済み」）。残る限界: そのままの第 2 教材は `world_list: hidden` のため行そのものが出ない（PACK-22）。G-4 の回避（選択ごとに属性へ固定値を書く）の結果は、`world_list: shown` なら文書のビューで画面に出る。第 3 教材の状態の語は閉じた英語の語彙の外だが、D-101（2026-11-06）で教材の語のままバッジに出る（「ビューの状態の語彙」の行） | 見直した（TASK-799・D-100）。第 2 教材は TASK-755 で属性の形のままにしている | 文面の違いはデータ側の検査（`check-second-pack`）で確かめる | `tools/browser/choice-journey/review-request-derived.json`（`-derived-800`・`-body-shown`）の `sequence[].texts`、`task-breakdown*.json` の `texts`・`rowTexts`（記録は `docs/testing.md` 5.469）。`tools/browser/choice-journey.test.mjs`（場面 E・G。5.447） |
| ビューの状態の語彙（専用の ID なし） | タスクツリー・カード・チェック・差分・アプリのデモの状態は、閉じた英語の語彙を完全一致で読む。タスク・カード・チェックでは、語彙の外の空でない値は教材の語のままバッジに出る（D-101。2026-11-06。#2079）。空・空白だけは「不明」などの固定の表示で、差分とアプリのデモは今のまま。第 3 教材の状態（choice-journey の `task-breakdown*.json` は `expect.screenTextAbsent` で「不明」が画面に出ないことも固定する。#2086。`未着手`・`進行中`・`完了`・`未分解`・`分解済み`）はバッジに出て、状態が変わると文字も変わる。残る限界: 語彙そのものの確定は TASK-739（#1069）で、(a) のチェックの印は語彙の語 `done` でしか付かず教材の語「完了」では付かない。語彙の外の値の色は中立で、強調もない | 語彙は仮置きで、spec の判断待ち。人の画面の確認は #2060 の続き | 教材の語をそのまま使える。変化は本文と `do` でも言葉で書く | `crates/web/src/task_tree.rs` の `TaskState::parse`、`card_list_product.rs`（語彙の外の状態は値の文字のまま出る）、`check_list_product.rs`、`tools/browser/choice-journey/task-breakdown*.json` の `texts`・`rowTexts`（状態の語）。語彙は `docs/views.md` の 4 節、記録は 5.469・5.474 |
| ビューの結線の細部（専用の ID なし） | (1) ファイルツリーで途中の行が無い深い経路は、`dN` のクラス（`/` の数）と `aria-level`（実在する祖先から求める）がずれうる（#2066。未試験）。(2) アプリのデモで、内側の読み取り専用の欄にフォーカスがあるときの Enter は行を指さない（`wire_row_keys` は対象が `li` のときだけ動く。#2068。未試験）。(3) `set_attr` で `kind` が変わると、同じキーの項目の形が変わる（ART3-4 の前提の例外。#2068。未試験）。(4) 消えた行は文字のワイヤーになる（#2068） | 未対応。結線の PR が本件に渡した候補で、2026-11-05 時点でブラウザでの主張は無い | 教材は深い経路に途中の行を置く。アプリのデモの `kind` は行の作成時に決め、後から書き換えない | `crates/web/src/product_rows.rs`・`app_demo_view.rs`・`file_tree_view.rs`。記録は `docs/testing.md` 5.469 |
| A11Y-20（狭い画面。#998） | 幅 960px 未満で成果物のタブを選んでいる間は、Step が進んでも操作タブへ自動で切り替わらず、右の主操作へフォーカスが移らない。後から操作タブを選んでも、主操作へは自動でフォーカスしない（キーで選んだときのフォーカスは選んだタブ。A11Y-5） | 範囲外は、狭い画面で Step に入ったときに操作タブへ切り替えるか（常に・右に主操作があるときだけ・切り替えない）の論点と、幅 960px 未満の Tab の巡回順（選択中のタブを含めるか、ペイン内の相対順に限るか）で、#2265 で検討中（D-119 の決定 5・6 と照合して範囲外とした。spec の D-119 の改訂。2026-11-27。窓口が利用者の委任を受けて決めた）。狭い画面の 3 つの場面（操作タブが選ばれていれば通知して主操作へ移す・選ばれていなければ通知せず動かさずタブも切り替えない・後から選んでも自動では移さない）は決まっており、判定の範囲に入る | 操作タブを選んでから Tab で主操作へ移る | `docs/testing.md` 5.550（決定の写しの全項目を判定する）。試験は #2263 |
| A11Y-20（入力欄の無い教材。#998） | 入力欄の無い教材では、Tab の順が右の主操作（最初の選択肢）から始まらないことがある。選択肢の一覧を DOM の上で先頭へ並べ替えると、幅 1200px 以上の 2 列の行指定（`crates/web/static/app.css`）と見た目の順・Tab の順がずれる | 範囲外は Tab の順と回数の論点だけ（D-119 の決定 5・6 と照合して範囲外とした。spec の D-119 の改訂。2026-11-27）。並べ替えるかと行指定の合わせ方は #2266 で扱う。主操作の選び方（入力欄 → 最初の選択肢 → 最初の承認のボタン → 何もしない）は決まっており、判定の範囲に入る | Tab・Shift+Tab で選択肢へ移る | `docs/testing.md` 5.550（決定の写しの全項目を判定する。Tab の順と回数は範囲外） |
| ビューの綴り（専用の ID なし） | ビューの `kind` の綴りの誤り（例: `task-tree`・`cardlist`）が `validate`・`compile` で止まらず、画面は一覧にない綴りを黙って飛ばす。専用の ID は無い | 解消した（2026-11-03、TASK-796）。`validate`・`compile` が `E-VIEW-KIND-UNKNOWN` で止める。専用の ID は D-97 で `E-VIEW-KIND-UNKNOWN` と決まった | 不要（診断が示すビューの綴りを `docs/views.md` の 2 節の表で直す） | `crates/pack/tests/view_kind.rs`。解消前の観察は `template-workshop/examples/task-breakdown/docs/requirements.md` の 5.1（2026-11-03）、記録は `docs/testing.md` 5.457・5.459・5.461 |
| SECOND-14（依頼文の見せ方） | 第 2 教材は 5 行の属性の形のままで、4 つの選択が 1 つの依頼文に連結されて見えない。文書のビューは本文を出さない（G-4）。語彙 1.4 の `body: shown` を使えば本文は出せるが、選んだ値を文中に差し込めない（H-3）ため、選び方の組み合わせごとの練習データが要り、連結された依頼文は作れない | 属性の形のままにした（TASK-755。2026-11-03）。SECOND-14 は spec 上は検討中で、人の決定は得ていない。自動運転の安全側の選択で、人が覆せる。D-100 で左エリアの結線から切り離した | 文面の違いはデータ側の検査（`check-second-pack`）で確かめる | `tools/browser/choice-journey.test.mjs` の場面 I・J（`docs/testing.md` 5.454）。記録は `template-workshop/examples/review-request/docs/requirements.md` の 7h |
| ART-24 | 模擬ログインの画面にパスワード欄が無いことの確認は、代役のデータの上で行った。ワイヤーの変種 (b) は製品に結線され（#2068）、製品の画面でもパスワードの欄が 0 件で、`kind: password` を書いても欄が増えないことを確かめた（`app_demo_product.rs`、変異 `ART24-1`）。本物の掲示板のデモ（TASK-664）での確認と人の試行は無い | 検討中のまま（解除の判断は人の承認点。本タスクは材料の記録まで。TASK-492） | 教材は名前を選ぶ行だけを置き、パスワードに当たる行・属性を書かない | `crates/web/tests/app_demo_login_contract.rs`・`tools/browser/app-demo-login.test.mjs`（記録は `docs/testing.md` の 5.301） |
| ART-26 | 本体の画面の差分 500 行の `switch`（選択のボタンの click の同期区間）の p95 が、判定の 16,000 us を超える。開発機（i7-13700K・Playwright 同梱の Chromium 153）で、属性の無い経路の行は 18,600 us（2026-11-05。commit `10393de1`）、描画部品の実際の形の行（hunk つき）は 19,000 us（同日。commit `534407ca`）。タスク 50 件・文書 200 行は閾値内。基準端末 A（Apple M4・Chrome の原本 155）では閾値内で、p95 は属性の無い経路の行 13,700〜13,900 us・実際の形の行 13,900 us（2026-11-07・2026-11-08。commit `ef8b2407`・`b5c33bdc`） | 仕様の ART-26 は 2026-11-08 に検討中を解除して確定にした（ユーザーの判断。#1846。toggle は製品に無く switch だけ・実際の描画を含まない・端末 1 台）。改善は未着手で、判定は緩めていない。開発機の Chromium では超える | 差分のビューの行数を抑える（教材側の Step で差分の範囲を絞る）。速度を示す値として使うときは、端末とブラウザ（開発機の Chromium か、基準端末 A の Chrome の原本か）を併記する | `tools/measure/product-redraw.sh`・`tools/measure/product-redraw-shaped.sh`（記録は `docs/testing.md` の 5.471・5.472・5.481・5.483） |
| PACK-36 | 誤答の拒否に前後比較のビューを結ぶ語は無く、誤答のときに比較を自動で見せない。拒否文で前後の切り替え（ART-2）を案内するだけである。切り替えは、変化の印がある間だけ製品の画面に出る（2026-12-03。`docs/testing.md` 5.583）。拒否の後に比較のビューも「前」の表示も自動では開かない。選び直しはできる（根拠 `tools/browser/wrong-answer-compare.test.mjs`） | 足さないと決定（D-69、PACK-36）。ART-19 の証拠（拒否文の案内だけでは比較にたどり着けないという観察など）が出たら見直す | 誤答の拒否文（`message`・`next_action`）で前後の切り替えを案内する（`docs/pack-authoring.md` の「誤答の拒否で前後の比較を案内する」） | `crates/pack/tests/wrong_answer_compare.rs` の `pack36_`、`tools/browser/wrong-answer-compare.test.mjs`（`docs/testing.md` 5.429） |
| ART-19 | 誤答の後に前後の比較を自動で見せない。受講者が切り替えを押したときだけ「前」が出る。変化の印が無い場面では切り替えも出ない | 自動で開かないと決定（D-69、TASK-509（2026-10-31））。見直すかどうかは人の承認点。見直しの材料は下の ART-19 の節 | 本文・`do`・拒否文で、変わる箇所と変わらない箇所を言葉で書く | `tools/browser/wrong-answer-compare.test.mjs`（`docs/testing.md` 5.429） |
| PACK-35 | 入力のない確認だけの Step は表せない。読むだけの Step は 1 択の `choice` と `answer` で書き、受講者の操作が 1 回増える | 足さないと決定（D-69、PACK-35） | 1 択の `choice` で書く（`docs/pack-authoring.md` の「読むだけの Step」） | `crates/pack/tests/read_only_step.rs` の `pack35_`・`tools/browser/read-only-step.test.mjs`（画面の操作の回数） |
| VER-16 | `ir_format` 1 の履歴を `ir_format` 2 の教材で開くと、続きから進められず表示だけになる。エンジンは履歴の変換規則を持たない | 変換しないと決定（D-52、D-59。2026-10-12）。見直しの条件は実在する版 1 の履歴が出てきたとき。TASK-184 1/2 で見送りを記録 | 履歴を書き出して保管する。版 2 の項目を使わない教材パックは `ir_format` 1 のまま出す（PACK-24、D-59） | `crates/core/tests/history_open.rs` の `ver7_format_older_is_view_only`・`ver16_`、`crates/web/tests/ver16_unconvertible_history.rs` |
| PACK-34 | 保存・書き出しを Step の入力にする語 `env_action` のうち、`action: export` は宣言できるが、実行時にどの操作でも達成にならない。書いた教材はその Step で止まる。保存（`action: save`）の Step は、保存の成功で受付・達成になる | 語は足すと決定（D-69。語彙 1.5、TASK-64 1/2）。書き出しの実行時の結線は未実装 | 書き出しを Step の入力にしない。本文で書き出しを案内し、次へ進む Step は別の入力で達成にする（`docs/pack-authoring.md` の「保存・書き出しを入力とする Step」） | `crates/pack/tests/env_action_input.rs`・`crates/core/tests/env_action_save.rs` の `pack34_` |
| PACK-19（両方無い） | 解消した（2026-10-22、#1709）。確認も持たない、入力も `use` も無い終端でない Step も `E-STRUCTURE` で拒否する。拒否の前に試験データを直した（#1708）。経緯の実測: 全面の拒否の影響は pack crate の試験 113 件（33 ファイル）と `testdata/pack-defects` の土台（30c1ff0 での実測） | 解消 | 不要（途中の Step には入力か `use` を書く。読むだけの Step は 1 択の `choice`） | `crates/pack/tests/pack19_bare_step.rs` の `pack19_` |
| SAFE-32（DLV-12） | 埋め込み（`iframe`）を隠す対策は JS が動くときだけ効き、HTTP ヘッダ（`frame-ancestors`・`X-Frame-Options`）ほど強くない。GitHub Pages は応答のヘッダを設定できないため、ヘッダの案は採れない。meta の CSP では `frame-ancestors`・`report-uri`・`sandbox` が効かず、その代わりは決めていない。同じ起源の親でも隠す | 決めた上で受け入れた限界（D-44、2026-10-12）。最上位のウィンドウでなければ内容を表示せず、操作を受け付けない対策を `static/app.js` に実装した（TASK-167 1/2） | 教材は最上位のウィンドウ（直接のリンク・新しいタブ）で開く | `tools/browser/iframe-embed.test.mjs`（`docs/testing.md` 5.413） |
| GUIDE-18 | 前後の比較を見せたことの観測（`ComparisonShown`）の出所のイベントが無く、履歴から導いた記録の `after_comparison` は常に `false` になる | 未対応。イベントを足す版上げ（core の `CONTRACT_VERSION`）の後に写像へ足す | 記録の `after_comparison` を履歴から導いた値として読まない。比較の有無が要る集計は別の記録で持つ | `crates/core/tests/lo_observe.rs` の `wrong_then_reselect_is_recorded_without_comparison` |
| SECOND-12（条件つきの拒否） | 規則の `when` を入力の判定で評価しない（`crates/core/src/accept.rs` の `NoConditions`）。第 2 教材の場面 5（差分と関連テストの後の「明日の 17 時」）は画面でも拒否されず、受け付けられて状態が変わる | 未対応。結線するか、宣言だけと読み替えるかは人の判断 | 条件つきの拒否に頼る教材は、画面で出ることを前提にしない。第 2 教材は場面 5 を除外として記録し、合格に数えない | `tools/browser/choice-journey/review-request-reject-scenes.json`（`excluded`）。記録は `docs/testing.md` の 5.444・5.446（2026-11-02）。別の作者の再現（TASK-413。`docs/second-pack-repro/`）でも場面 5 の誤入力は書けず、除外して 8/8 になった（5.451。2026-11-03） |
| AUTHOR-13（3） | 条件 `world_attr`（`rules[].when` など）の欄の書き方が公開の資料に無い。`schema-format-b.md` は語の名前を並べて `crates/contract/src/condition.rs` を指すだけで、ソースを見ない作者は推測で書いた（TASK-413 の作者が見つけた。AUTHOR-12 の再現） | 未対応（資料の説明の欠け。2026-11-03 に記録） | 欄は `path`・`attr`・`eq` の 3 つ（いずれも文字列。`path`・`attr` は空にできず、未知の欄は拒否される）。例: `when: { world_attr: { path: review/scope, attr: detail, eq: 差分と関連テスト } }` | `docs/second-pack-repro/pack/chapters/c-review/chapter.yaml` の `r-dl-tomorrow-tight`。記録は `docs/testing.md` の 5.451 |
| AUTHOR-13（4） | 受け付けた後の確認待ちの間に入力の選択肢を送ると、規則（例: 「直す」の規則）ではなく `not_in_this_step` の既定で拒否される。この振る舞いが公開の資料に無い（`pack-authoring.md` は規則に一致しない選択が `not_in_this_step` になる、とだけ書く）。TASK-413 の作者が見つけた | 未対応（資料の説明の欠け。2026-11-03 に記録） | Step の `on_reject.not_in_this_step` に、確認待ちの間に選ぶ入力への案内の文面を書く | `docs/second-pack-repro/pack/tests/playthrough.yaml` の `e-fix-after-send`・`e-fix-after-done`（どちらも `rejected:not_in_this_step`）。記録は `docs/testing.md` の 5.451 |
| SECOND-12（上部の応答） | 読み上げ用の欄 `live-response`・`live-left` は、視覚的にだけ隠して `workshop-root` の直下に描かれる（2026-11-12。TASK-370 1/2。置き場所と文言は仮置き）。見える「上の『応答』」の配置は未決のまま | 一部対応。読み上げ用の欄は描かれた。見える欄の配置は未決で、決まったら観察を見直す | 拒否の文面は右のログの拒否の行（`line-reason`・`line-next-action`）で確かめる。`live-response` は件数と文面の有無を観察として出すだけで、合否に使わない | `tools/browser/choice-journey.test.mjs` の場面 F。記録は `docs/testing.md` の 5.446（2026-11-02） |

## H-3: 受講者が選んだ値を文中・経路に差し込めない

### 限界

- 状態変化（`put`・`remove`・`replace`・`set_attr`）の経路と値は、教材に書いた文字列そのものになります
- `${名前}` は、学習モジュールの引数をコンパイル時に置き換えるだけです。章の中に書いても置き換わらず、文字のまま残ります
- 受講者の入力の値は、規則の照合（`on.args` など）にだけ使われます。世界状態の経路や属性には入りません
- 拒否・問い返しの文面への差し込み（`{{input_head}}` など）は別の仕組みです。枠は閉じた集合で、世界状態には入りません
- 差し込みらしい欄（`value_from`・`path_from` など）を状態変化の語に足しても動きません。`on_enter` などでは未知の欄として `E-PARSE` になります。`rules[].outcome.effects` では読み込みを通過し、実行時に警告（`Event::Warning`）となって入力が拒否されます

### 理由

D-50（2026-10-12）で、足さないと決まりました。回避で書けていて、要件の不成立に直結しないこと、受講者の値を
経路に入れると、未信頼入力として守る範囲が広がることの二つが理由です。この限界は、忠実さの限界として受け入れています。

### 回避: 起こりうる入力を列挙する

候補ごとに規則を並べ、それぞれに固定の効果を書きます。

```yaml
rules:
  - id: r-alpha
    on: {command: make-item, args: {name: alpha}}
    outcome:
      kind: accept
      effects:
        - put: {path: work/alpha, attrs: {label: first}}
  - id: r-beta
    on: {command: make-item, args: {name: beta}}
    outcome:
      kind: accept
      effects:
        - put: {path: work/beta, attrs: {label: second}}
```

- 列挙にない値は、`not_in_this_step` で拒否され、世界状態は変わりません
- 引数の条件を持たない規則を最後に置けば、列挙にない値も受け付けられます。ただし効果は固定値で、入力の値は入りません
- 具体的な規則から先に書いてください。先の規則が後の規則を隠す（遮蔽）ことは `validate` が見つけません（`docs/pack-authoring.md` の「`validate` が見つけない欠陥」）
- 規則の `outcome.effects` に未知の欄を書いた場合、読み込み時には止まりません。実行時に入力ごと拒否され、世界状態は変わりません（fail-closed）。誤って差し込みの欄を書かないよう、`on_enter` などに置いた同じ欄が `E-PARSE` になることで確かめてください

## G-4 の時代の回避: 本文の代わりに属性を書き換えて見せる

文書のビューが本文を出せなかった間は、選んだ値に応じた文面を、選択ごとの規則で属性に固定値として書く回避を使いました。

- 本文を出すこと自体は、語彙 1.4 の `views.<ID>.body: shown`（EP-13）で解消しました（`docs/pack-authoring.md` の「文書のビューの本文」）
- 本文に選んだ値を差し込むことは、今もできません。書き換えた本文は、`replace` で別の練習データ（`fixture`）に差し替えて表します
- `pack.vocab` が 1.3 以下の教材では、属性の形が本文を出す代わりの回避になります
- 選んだ ID は保存され、属性値は教材に書いた固定値と等しくなります

## 離れる直前の秘密情報の検出は無警告で保存を捨てる

画面を離れる直前の保存（`crates/web/src/persist.rs` の `install_save_on_leave`）で秘密情報らしい文字列が見つかると、警告を出せないまま保存を捨てます。警告を出したまま閉じると、その間の進行は保存されず、次の再読み込みでは直前の無害な履歴に戻ります。D-44・SAFE-44 で決めた振る舞いで、ブラウザ試験で確かめました（2026-10-21。TASK-164 2/3。`docs/testing.md` 5.182）。この限界は、決めた上で受け入れています。「このまま保存する」で確認済みにした値は、離れる直前の保存でも書きます（TASK-164 3/3。`docs/testing.md` 5.183）。確認済みでない値は従来どおり無警告で捨てます。

## SAVE-12: 古いタブの保存の照合と書き込みが原子的でない

### 限界

- 同じ教材を同じブラウザの 2 つのタブで開くと、どちらも同じ保存先へ書きます。エンジンは、ページを開くたびに起動番号を書き、保存の直前に照合して、後から開いたタブがあれば古いタブの保存を止めます
- 古いタブが保存を試みると、そのタブの画面に「保存されていない」通知（`stale-notice`）が出ます（TASK-325 1/2）。出るのは保存を試みた後で、別のタブが開いた瞬間には出ません。文面は仮置きです
- 照合と書き込みは別の操作で、タブ間で原子的ではありません。古いタブが照合を通った直後（古いタブから見える起動番号が古い間）に別のタブが同じ教材を開くと、古いタブの保存が 1 回だけ届きえます
- この 1 回で、後から開いたタブの保存が消えることは通常ありません。後から開いたタブは、操作するまで保存しないためです（SAVE-28）。そのタブで操作すれば、その保存が上書きして残ります
- 残る影響は、後から開いたタブを操作しないまま再読み込みすると、古いタブの最後の 1 回分が見えることです
- 後から開いたタブの保存まで上書きするには、そのタブを開くことと最初の保存の両方が、古いタブの照合と書き込みの隙間に入る必要があります。最初の保存は人の操作の後の遅延保存か、ページを離れる直前の書き出しを待つため、通常は届きません
- 古いタブは、書いた直後にもう一度照合します。この再照合が他のタブの起動を見られるかは、実ブラウザでは確かめていません（未確認）。見られない場合も、古いタブの次の保存は、その前の照合で止まります
- 凍結されたタブや、長く塞がれたメインスレッドで隙間が広がるかは、2026-10-21 時点で確かめていません（未確認）

### 理由

- 起動番号を置く localStorage には、比べて書く操作（CAS）も排他もありません。WHATWG HTML の Web Storage 節は、"This specification does not define the interaction with other agent clusters in a multiprocess user agent, and authors are encouraged to assume that there is no locking mechanism." としています（作成者は排他の仕組みが無いと考えるべき、という趣旨）
- 排他の代わりの案は、どれも採りません。Web Locks は非同期で、ページを離れる直前の書き出しを守れず、保存の経路の大きな非同期化が要ります。IndexedDB の 1 つのトランザクションでは、localStorage への書き込みを守れません。世代つきの鍵は、保存の契約の版上げと SAVE-14 の変更が要り、仕様の決定が先に要ります
- 履歴を IndexedDB へ切り替えた後は、書き込みのトランザクションを照合と同じ同期の区間で作ります。範囲の重なるトランザクションは作成の順に処理されるため、隙間は非同期の完了までは広がりません。ただし、隙間が広がらないことと、競合そのものを防げることは別です。隙間の中で古いタブの書き込みが後のタブの書き込みより後に作られれば、古いタブが後に確定して上書きします
- 原子性を要件にする場合は、仕様の決定に回します

### 回避

- 同じ教材は 1 つのタブで開いてください
- 別のタブで開いてしまった場合は、古いタブを再読み込みしてください。再読み込みしたタブが新しい起動番号を取り、保存済みの履歴から続けます

### 根拠の試験

- `crates/web/tests/boot_guard.rs` の `限界_照合の後に別のタブが取得すると_1_回だけ書くが_後のタブの保存が残る`・`限界_照合の後に取得したタブが未操作なら_先のタブの_1_回分が残る`: 照合の読み取りの直後に別のタブの取得を割り込ませ、古いタブの 1 回分が届くこと、後のタブの保存が残ること、後のタブが未操作なら古いタブの 1 回分が残ることを固定します。試験の偽の保存領域にはタブ間の遅れが無いため、書いた直後の再照合が効きます
- 同じファイルの `限界_書いた直後の再照合が古い値を読んでも次の保存の照合で止まる`: 再照合が古い値を読む（効かない）場合を模し、古いタブの次の保存が照合で止まることを固定します
- 逐次の場面（照合の前に別のタブが開いている）で古いタブが書かないことは、同じファイルの他の試験と `tools/browser/stale-tab.test.mjs` が確かめます。隙間の競合そのものはブラウザ試験の対象外です

## 確かめていない ID

PoC の記録には、B・G・H の系統で、上の表にない ID があります。2026-10-20 時点では、今のエンジンでの状態を、この repo の実装と試験で確かめていません（未確認）。理由は、次の 2 つです。

- 仕様は private の submodule にあり、本文を転記しない運用のため、各 ID の限界の内容をこの文書の作成時に突き合わせていません
- 画面に関わる項目は、画面の実装の進み具合に依ります。左エリアの 7 種のビューは、7 種とも製品の画面へ結線済み（2026-11-05。変種 (a) は製品に無い。`docs/views.md` の 1 節）で、外観ごとの見た目も未実装です（`docs/operation-profile.md` の 2.2 節）。人が画面を見て確かめた件数は 0 件です

- SAFE-13・SAFE-14（CSP の下での計数）は、配信する設定の写しと試験の設定で、CH-0〜CH-3 の形の 20 Step と CH-4〜CH-9 の形の 17 Step の完走を数えました（2026-10-27。`docs/testing.md` の 5.285・5.321）。形だけを写した試験用の教材で数えており、本物の教材（CH-0〜CH-15）と、形の教材が無い 2 周目（CH-10〜CH-15）は未実施です。SAFE-14 の検討中は解消していません。掲示板教材は repo に無く（D-11）、「移動」の場面は CH-2 の形を写した試験用の教材で代えています（`docs/testing.md` の 5.180）

これらを「解消」と書かないのは、確かめていない事柄を成功したように要約しないためです。確かめられた ID から、この文書の表へ足していきます。

## 記録のしかた

新しい不足を見つけたら、書けなかった箇所・求める機能・ID を、この文書の表と節に足します。足さないと決まった項目は、決定の ID を状態の欄に書きます。

## SAVE-13: 古いタブの操作は合流されない

### 限界

- 同じ教材を 2 つのタブで開いて交互に操作しても、保存先に残るのは後から開いたタブの履歴だけです。古いタブで行った操作は、そのタブのメモリ上にしかなく、後から開いたタブの履歴に取り込まれません
- 古いタブを再読み込みすると、後から開いたタブの保存済みの履歴から続きます。古いタブで行った操作は戻りません

### 理由

- 2 つの履歴を和集合などで合わせる規則は、操作の順序と再生の一致（`replay_mismatch`）を壊しえます。決定 D-56（2026-10-12）で、合流は足さず、古いタブには保存されていないことを表示すると決めました（TASK-325 1/2）

### 回避

- 同じ教材は 1 つのタブで開いてください。古いタブの通知（`stale-notice`）が出たら、再読み込みしてください

### 根拠の試験

- `tools/browser/stale-tab.test.mjs` の交互 10 回ずつの試験と、`crates/web/tests/boot_guard.rs` の `交互に_10_回ずつ書いても保存先には新しいタブの最後の書き込みだけが残る`（記録は `docs/testing.md` 5.179）

## SAFE-28: 「このまま保存する」の確認済みは再読み込みで失われる

「このまま保存する」で確認済みにした値は、そのページの実行中だけ有効です（`EngineHost` のメモリ上の形と指紋。保存先にも履歴にも書きません）。再読み込みの後は、保存した履歴に値が含まれていても確認済みではなく、次の変更の保存で再び警告が出ます。旧いエンジンが書いた値や、読み込んだ履歴ファイルに含まれる値を黙って確認済みにしないための、安全側の選択です（2026-10-21。TASK-164 3/3。`docs/testing.md` 5.183）。

- 確認済みの照合は形と 32 ビットの指紋の組です。警告の後に、同じ形の別の値を入力欄へ足してから「このまま保存する」を選ぶと、足した値も確認済みになります。ボタンの action に指紋を載せないため、区別できません（形が違う値は区別します）
- 「この入力を残さない」は、ページの再読み込みではなくホストの中の読み直しです。古いタブ（SAVE-13）で選ぶと、保存先の最新の内容（他のタブの履歴）から作り直されます。これは実際の再読み込みと同じ振る舞いです
- 警告と選択の文言・配置は仮置きで、確定は TASK-534 が持ちます

## SAFE-30: 秘密情報の検出は固定の形に限る

### 限界

- 検出する形は固定の 15 形です（SAFE-27 の 10 形と、決定 D-45 で足した 5 形）。一般の秘密情報の検出率は保証しません。見逃しも過剰な検出もあります
- 追加の 5 形は、`sk-ant-`・`sk-proj-`（`sk-svcacct-`・`sk-admin-` を含む）・GitLab 風（`glpat-`）・npm 風（`npm_`）・PyPI 風（`pypi-AgEIcHlwaS5vcmc`）の接頭辞です。この選定は、D-45 に基づいて実装が案を出し、2026-10-21 にユーザーが確定しました（spec のリポジトリの決定記録 D-66）。確定は一般の検出率の保証ではなく、下の見逃し・過剰な検出は残ります。これを減らす規則の調整は行っていません
- 見逃す例: 見送った形（旧い接頭辞なしの長いキー・Slack の Webhook の URL・SendGrid・OAuth のクライアントシークレット・Discord や Twilio の資格情報・一般の高エントロピー文字列）、英数字に接した接頭辞、値を複数の入力に分けた場合、base64 などで符号化した値
- 過剰な検出の例: 接頭辞のあとに下限以上の文字種が続く説明文や試験用の値
- 履歴ファイルの読み込み（インポート）の内容は調べません。決定 D-45 で、検査の拡大を見送りました。読み込みの前には警告が出ません。読み込んだ後の最初の保存または書き出しの直前に、保存の直前の警告が出て止まります
- 追加の 5 形について、作成者が作った試料 44 件での測定では、陽性 33 件のうち 18 件を見逃し、陰性 11 件のうち 4 件を誤検出しました。見逃しは、英数字に接した接頭辞・接頭辞の大文字化・下限より短い値・ゼロ幅文字や改行で分けた値です。この件数は検出率ではありません（記録は `docs/testing.md` 5.185）
- 保存の前は、入力欄と画面に値が出ます

### 理由

- 正規表現の crate を足さず、接頭辞と文字種・長さだけで判定します。誤検出を抑えるため、接頭辞だけの説明文は検出しない長さの下限を置いています。形を増やすほど過剰な検出が増えるため、D-45 で少数に絞りました

### 回避

- 検出されない形の秘密情報は、入力しないでください。過剰に検出されたときは、警告の「このまま保存する」で保存できます
- 読み込む履歴ファイルに、秘密情報を含めないでください

### 根拠の試験

- `crates/core/tests/secret_scan.rs` の `added_` で始まる試験と、`crates/web/tests/secret_notice.rs` の `every_added_shape_`（記録は `docs/testing.md` 5.184）
- 件数（見逃しと誤検出）の測定は `crates/core/tests/secret_scan.rs` の `added_shapes_measure_` で始まる試験と `tools/browser/secret-warning.test.mjs`、読み込みの扱いは `crates/web/tests/history_import.rs` の `opening_a_history_`（記録は `docs/testing.md` 5.185）

## JUDGE-24: 上限を超える貼り付けは Ctrl+Z で取り消せない

### 限界

- 入力欄の途中へ上限を超える文字列を貼ると、エンジンは貼った分だけを切って値を書きます（`crates/web/src/glue.rs` の `wire_paste_clip`）。既定の挿入を止め、`set_value` で値を書き、合成の `input` を発火させます
- このため、Ctrl+Z を 1 回押しても貼り付けの前に戻りません。2 回押しても戻らず、取り消しの履歴がまるごと消えます
- 上限ちょうどの欄へ貼り付けると、何も挿入されません。このとき Ctrl+Z を押すと、その前の操作が取り消されます
- 末尾への超過の貼り付けと、上限での打鍵も `set_value` を通ります。このため、同じく取り消しの履歴が消えると推測します（推論・未確認）
- 確かめたのは Chromium（Playwright・Linux）だけです（2026-10-21）。Firefox・Safari・実際の IME では確かめていません

### 理由

- 取り消しは対象外とし、限界として記録すると決めました（2026-10-21。#1667）
- 超過の印（案内と `inputOverLimit`）は、はみ出した 1 文字を欄の末尾に置き、`clamp_draft` がそれを切る書き戻し（`sync_draft` の `set_value`）で立てています。この書き戻しが、取り消しの履歴を消します
- `document.execCommand('insertText')` で書く案を、Chromium の試作で 3 通り試しました（2026-10-21）。末尾にはみ出し 1 文字を置く案と、2 回に分けて挿入する案は、取り消しが効きませんでした（後者は `input` が 2 件になります）。残す分だけを挿入する案は、Ctrl+Z 1 回で値と選択範囲が戻り、やり直しも効きましたが、超過の印が立たず、ブラウザ試験 J-1〜J-5 のうち 6 件が失敗しました
- 両立させるには、欄の値を通らずに印を立てる新しい経路（`RuntimeAction` など）が要ります。判定が 2 か所に分かれ、glue に新しい種類の操作が加わり（FEND-20）、部品の契約の版上げと spec の変更が要るため、範囲に見合わないと判断しました

### 回避

- 貼り付けを取り消したいときは、貼った分を手で消してください。上限を超えそうな長い文字列は、貼り付ける前に短くしてください

### 根拠の試験

- 切り捨ての位置は `tools/browser/input-limit.test.mjs` の J-1〜J-5 と `crates/web/tests/input_limit.rs` の `judge24_` が確かめます。取り消しは試験しません。試作の結果は `docs/testing.md` 5.189 の「既知の限界」に記録しました

## A11Y-5: キーでタブを切り替えたときのフォーカスの置き方

### 限界

- 幅 960px 未満で、tablist の上の矢印・Home・End を押すと、選択とフォーカスが選ばれたタブへ移ります（`a11y::tab_key_target` の契約）。クリックではフォーカスを移しません（押した要素が既に持つため）
- フォーカスの移動は glue の `focus()` 1 か所です。glue の操作の分類（`glue_ops.rs`。FEND-20 の 7 種）には新しい種類を足さず、`Click`（要素への作用）に分類しました。実装側の契約（`glue_ops.rs` の `Click` の範囲）は記述し、部品の契約の版を 3 に上げました。spec 側（FEND-20）にも、D-117 で版 3 の中身として記録しました（2026-11-23。#2217）
- 切り替えたときのフォーカスの置き方の細部は A11Y-21 が未決です。決まった内容と食い違った場合は直します（2026-10-21。TASK-517 2/2）

### 根拠の試験

- `tools/browser/shell-tabs.test.mjs` の「キーで切り替えるとフォーカスが選んだタブへ移り、Enter で選択が戻らない」が確かめます（記録は `docs/testing.md` 5.203）
- `tools/browser/shell-boundary.test.mjs` が、Tab だけで選択中の tab に着くことと、キーで選んだタブへフォーカスが移ることを 959px で、960px では Tab が tab に着かないことを確かめます（記録は `docs/testing.md` 5.304）

## PACK-34: 書き出しを入力とする Step は達成にならない

### 限界

- `input: {kind: env_action, action: export}` を書いた Step は `validate` を通ります。しかし、今はどの操作でも達成になりません。この Step を置いた教材は、そこで先へ進めません
- 保存（`action: save`）の Step は、保存の成功で受付になります。チェックポイントの写しは達成の前の状態で控えるため、その写しへ復帰すると保存の Step に戻ります
- 保存・書き出しのボタンの画面は未実装です。保存の操作を受講者が行う入口は、2026-10-21 時点の画面にありません

### 理由

- 書き出しの成否は web が持ち、core には書き出しの成功を伝える `Op` がありません。結ぶには `Control` に新しい種類を足す必要があり、世代の表・`CONTRACT_VERSION`・契約サンプル・履歴の `ops` の形・書き出しの画面（TASK-531）に影響が及びます
- 本タスクは語と保存の結線までとし、書き出しの結線は別に扱うことにしました（2026-10-21。TASK-64 1/2）
- 保存の成功を受付にする結線は `crates/core/src/env_input.rs` に置きました。保存の分岐（`checkpoint`）は教材を読まない不変条件を持つためです

### 回避

- 書き出しを案内する Step は、`env_action` を使わず、別の入力（1 択の `choice` など）で達成にします
- 保存を入力とする Step は、`confirm: { kind: none, reason }` と組みます。画面に保存の入口が出るまで、実際の教材では使わないでください

### 根拠の試験

- `crates/pack/tests/env_action_input.rs` の `pack34_`（宣言の検査）と `crates/core/tests/env_action_save.rs` の `pack34_`（`pack34_export_step_is_not_achieved_by_save` が、書き出しの Step を保存で達成にしないことを固定する）。記録は `docs/testing.md` 5.209

## PACK-45: 実体ごとの案内レベル・本文の引数・ヒントの文面

限界: 案内レベルは実行全体で 1 つで、`use` の引数では実体ごとに変えられません。モジュールの本文の Markdown とヒントの定義の `${名前}` は置換されません。

理由: 実体ごとの案内レベル `use.guidance` は足さないと決めました（D-55、GUIDE-13）。本文への差し込みとヒントの文面を実体ごとに変えることは決まっていません（GUIDE-15）。

回避:

- 水準は章の開始点の `starts[].guidance` で渡します。`use` に `guidance` を書くと `E-PARSE` です
- ヒントは、Step の `hints` に `${名前}` で ID を書き、実体ごとに別の ID を渡します。文面と `levels` は `workshop.hints` に別々に定義します
- 本文は題材の名前を言い換えます。水準別の版は `body_levels` で書きます

注意:

- 置換後のヒント ID が定義されているかは検査しません。未定義の ID を渡すと、そのヒントは出ません
- 本文の未定義の `${名前}` は検査されず、字面のまま木に残ります。同じ字面を `do` に書くと `E-STRUCTURE` です
- 本文の `{{step_do}}` などの枠は充填されません。枠の充填は拒否・問い返しの文面だけに効きます

根拠の試験: `crates/pack/tests/per_instance_guidance_gap.rs` の `pack45_`、`crates/pack/tests/body_arg_gap.rs` の `guide15_`（TASK-302。記録は `docs/testing.md` 5.255）。

## PACK-46: Step ごとの上流の行（対応表）とヒントの括弧書き

限界: Step ごとに上流の行（repo・ファイル・行・commit）を持つ欄は教材パックにありません。参照元の版を上げたときに影響する Step の洗い出しも、エンジン（crate）はしません（`tools/upstream-impact.mjs` で代用できます。手順は `docs/upstream-bump-procedure.md`）。ヒントの 3 段目の括弧書きをコマンドの外に置く約束は、機械では確かめられません。

理由: 対応表の欄は語彙に持たないと決めました（D-70、2026-10-22。PACK-46）。対応表は教材 repo の別の文書に置き、教材テストで Step ID と突き合わせます。括弧書きの置き場は教材側の約束で、語は足しません（D-55 と同じ扱い）。

回避は `docs/pack-authoring.md` の「上流との対応表とヒントの括弧書き」を見てください。

根拠の試験: `crates/pack/tests/upstream_map_gap.rs` の `pack46_`。記録は `docs/testing.md` 5.225。

## PACK-51: モジュールの先頭の Step を省けない

限界: `use` で呼んだ実体は、必ずモジュールの先頭の Step から始まります。呼び出しごとに先頭の Step を省くことはできません。

理由: 先頭の Step を省ける語は足さず、作成者の規約として受け入れると決めました（D-43、PACK-51・MOD-17 (a)）。決定の理由は記録にありません。

回避:

- 先頭の Step を振り分けの Step にします。その `next` に `when: {param: {name: <引数>, eq: "<値>"}}` を書き、引数で後ろの Step を飛ばします（例は `testdata/module-reuse-rounds` の `issue-to-merge` の `st-3-2` と `setup`）
- 省きたい Step そのものを先頭に置きません

注意: 飛ばした Step は IR に残り、遷移で通らないだけです。実行時に未着手のまま残り、途中開始の「省略」と区別されることは、エンジンの側の担当で、本試験は見ません（MOD-17 (b)）。

引数の型と範囲（TASK-71 2/3）: `param_types`（語彙 1.7）で宣言した引数は、型と範囲に合わない既定値・呼び出しの引数を `E-STRUCTURE` で拒否します。残る限界は次のとおりです。

- `param_types` を書かない引数は、従来どおり任意の文字列で通ります（加算の変更のため）
- `condition.param` の `eq` に書く値が宣言した型・範囲に入るかは検査しません。入らない分岐は到達しないだけです
- `int` は 10 進の正準形（`"01"`・`"+1"`・`"-0"` は不可）で、`i64` の範囲だけです

根拠の試験: `crates/pack/tests/module_first_step_gap.rs`・`crates/pack/tests/module_arg_types.rs` の `pack51_`。

## PACK-50: 復元のあとの文面の再充填と案内レベル

限界: `do_levels` で水準別に書いた `do` は、判定の時点の案内レベルで次の行動に入ります。しかし再読み込みの後にログから拒否行の `message` を作り直す経路（`filled_texts_of_log`）は、案内レベルを既定の A で組み直します。`Control::SetGuidance` はイベントを出さないため、水準の変更がログに残らないからです（操作の記録 `ops` には残り、適用し直しでは再現されます）。このため `message` に `{{step_do}}` を置くと、再読み込みの後に水準 A の `do`（隠したいコマンド名を含みうる文）が出ることがあります。

理由: 案内レベルの変更を履歴に残す設計が未決です（GUIDE-16、TASK-307・TASK-308）。開始点の `starts[].guidance` は `Begin` が反映します（TASK-294 1/2）。起動の入口 `Session::begun_at` も `Begin` と同じ規則で反映します（#2164。2026-11-16）。

回避: `{{step_do}}` は `next_action` に置きます。次の行動は判定の時点で充填した値を保持するため、再読み込みの後も水準の文のままです。`message` には `{{step_title}}` など水準に依らない枠を使います。

注意: `${}` の引数で渡した `do`・`do_levels` は、置換した後の文字列を `E-GUIDANCE-LEAK` が調べます（PACK-52、TASK-71 3/3。`validate` だけ）。

根拠の試験: `crates/pack/tests/do_levels.rs` の `pack50_`。復元の経路そのものの試験は、水準の履歴への記録が決まるまで置きません。

## PACK-52: ヒントの文面と宣言の無い章の本文は漏れの検査の外

限界: `E-GUIDANCE-LEAK` は、ヒントの文面（段 2・3）と、開始点の `guidance` も `body_levels` も持たない章の本文を調べません。調べるのは、`body_levels`・`do_levels` を持つ Step と、開始点の `guidance` が B・C の章の Step（呼ぶモジュールを含む）と、引数を置換した後の `do`・`do_levels` です。部分文字列の包含による近似で、語の境界は見ません。展開が `E-LIMIT` で打ち切られた後ろは調べません。

理由: 決定 D-43（2026-10-12）は、ヒントの段ごとに隠す語を宣言する欄を足さず、宣言の無い章の本文まで広げると水準の定義と衝突する本文を誤検出するため、作成者の規約として受け入れました（GUIDE-5）。

回避: ヒントの文面に隠す語を書く場合は、ヒントの `levels` で B・C に出さないようにします。水準 B・C で使う章は、開始点の `guidance` か `body_levels` を宣言します。

根拠の試験: `crates/pack/tests/guidance_leak_scope.rs` の `pack52_b_`・`pack52_c_`（検出しないことの観察）。欠陥パックでの観察は `crates/pack/tests/guide5_limits.rs`（G04〜G06）。記録は `docs/testing.md` の 5.219・5.253。

## VER-8: 表示だけの履歴は、たどり直した結果が違うと中身を描かず、直前の未保存の下書きを保存しない

限界: 表示だけで開いた履歴（版の違いで開かないと判定した履歴）は、復習画面に中身を出します（#1111）。ただし、今の教材で操作をたどり直した結果が履歴の写しと違うときは、知らせだけを出し、中身は出しません（#2406）。題と選択肢の文字は今の教材のものです。「教材に戻る」で出る教材の画面は、起動時は教材の初期状態、読み込み時は直前の状態のままです。

理由: 版の違う IR では、履歴の Step が今の教材に存在しない場合があり、写しを今の IR で描くと誤った表示になります。

限界（保存）: 読み込みの直前に遅延保存の前の下書きが残っていた場合、表示だけに入った後は保存されません。保存領域には直前の保存の値が残るため、失われるのは未保存の下書きだけです。

回避: 履歴の中身を見たい場合は、書き出した履歴ファイルを履歴の版に合う教材で開きます。表示だけの間の書き出しは、読み込んだバイト列そのものを返します。

根拠の試験: `crates/web/tests/view_only.rs`、`tools/browser/view-only.test.mjs`、`tools/browser/view-only-storage.test.mjs`（保存先の不変と書き出しの一致）。記録は `docs/testing.md` の 5.220・5.231。

限界（開かない履歴）: 開かない履歴の理由は枠の通知欄に出しますが、文面は仮置きで、理由ごとの次の行動（SHELL-36。TASK-538）は文だけで出し、押せる部品は持ちません（マウス専用の label はキーボードで操作できないため置かない。WCAG 2.1.1）。「別の履歴ファイルを選ぶ」ときは、読み込み欄の file input へ Tab で届きます。`open_with_source_version` は別の版の教材というアプリの外の行動、`start_fresh` はどの理由にも未割り当てです。割り当てと文面は案で、ユーザーの決定は未了です。起動時の復元は、版の判定の段の拒否を `import-refused` で、壊れた履歴（他の段）を `corrupt-history` で出します（TASK-333 1/2）。壊れた履歴の通知の文面（理由の文と案内の文）は TASK-533 1/2 で確定しました。ただし理由が `too_deep`・`too_many_ops` などの 5 種以上では理由の文を持たず、コードと案内の文だけです（`docs/testing.md` 5.396）。「保存された履歴を捨てて始める」は今の鍵の履歴だけを捨てて新しく始め、保存を再開します（TASK-333 2/2。別の開始点・教材の履歴は消しません）。配信する設定の画面でも、押した後に今の鍵だけが消え次の操作から保存が再開することを確かめました（TASK-533 2/2。`docs/testing.md` 5.397）。IndexedDB の削除は確定を待たないため、押してすぐ再読み込みすると壊れた値が残っていて案内が再び出ることがあります（データは失われません）。起動時に開けなかった場合は、その回の保存が止まったままで、通知は閉じられません。

根拠の試験: `crates/web/tests/refused_history.rs`、`tools/browser/refused-history.test.mjs`。記録は `docs/testing.md` の 5.221。

限界（`?ir=` の許可）: 配信する設定は実行時に `./ir/main.json` を取得しないため、「許可した開始点で開く」は試験の設定でだけ確かめています。`?ir=` の値は読まれず、理由も出ません（SAFE-33 は読み込み先が変わらないことだけを求めます）。

SAFE-7 の「`./ir/<値>.json` の相対パスとして扱われる」は D-68 より前の観察で、`tools/browser/url-xss.test.mjs`（5.370）は読み込み先が固定で値から作ったパスを取得しないことを確かめます。

根拠の試験: `crates/web/tests/tick_interval.rs`、`tools/browser/ir-location.test.mjs`、`tools/browser/url-xss.test.mjs`。記録は `docs/testing.md` の 5.223・5.370。

限界（履歴の書き出し・読み込みの操作。TASK-531 1/2）: 操作の置き場所（root の直下の通知欄の後ろ）と、書き出せないときの 2 つの文は仮置きです。最終の配置は TASK-534・TASK-548、文面は TASK-537 などが決めます。書き出しはボタンを押した後にリンクを押す 2 段で、プログラムからの自動のダウンロードはしません。

根拠の試験: `crates/web/tests/history_ops.rs`、`tools/browser/history-ops.test.mjs`。記録は `docs/testing.md` の 5.234。

限界（別のオリジンでの読み込みと続きの操作。TASK-531 2/2）: チェックポイントの一覧の画面（TASK-529）がまだ無いため、「同じチェックポイントの一覧」は状態の `checkpoints` の一致で確かめ、チェックポイントの保存だけは試験用の口（`raw-trigger` の `{control:'save'}`）で行います。配信する設定は教材を持たないため、教材を動かす読み込みと続きの操作は試験の設定で確かめます。配布物（L2）での確認は TASK-114、macOS のファイル画面と公開サイトでの読み込みは TASK-342 が持ちます。Chromium だけです。

根拠の試験: `tools/browser/history-continue.test.mjs`。記録は `docs/testing.md` の 5.244。

## VER-16: 教材形式の版が古い履歴は変換しない

限界: 履歴の `ir_format` が開く教材より古い（たとえば 1 の履歴を 2 の教材で開く）と、続きから進められず、理由 `format_older` で表示だけになります。エンジンは履歴の変換規則を持ちません。操作の流し直しが写しと一致する場合でも変換しません。

理由: 変換しないと決定されています（D-52、D-59）。見直しの条件は、実在する版 1 の履歴が出てきたときです。変換の予定が無いため、TASK-184 は見送りを記録し、変換しないことを試験で固定する扱いにしました（2026-11-02）。

回避: 履歴を書き出して保管します。版 2 の項目を使わない教材パックは `ir_format` 1 のまま出します（PACK-24、D-59）。表示だけの履歴を続ける経路が無い点は、VER-8 の節と同じです。

根拠の試験: `crates/core/tests/history_open.rs` の `ver7_format_older_is_view_only`・`ver16_v1_history_is_not_converted_even_when_replay_would_match`・`ver16_v1_history_is_closed_before_replay`。記録は `docs/testing.md` の表（履歴の変換）です。

理由つきの表示（TASK-184 2/2。2026-11-02）: 表示だけの通知は、コード `format_older` の後ろに「古い形式の履歴は変換しないため、続きからは進められません」という趣旨の理由の文を出します（文面は仮置きで、最終は TASK-549・TASK-534）。版 1 の履歴を `ir_format` 2 の教材で開く動作を、web のホストの読み込みと起動時の復元で確かめました（試験は `crates/web/tests/ver16_unconvertible_history.rs`。記録は `docs/testing.md` の 5.435）。`replay_diverged`（VER-4）も、続きからは進められないことの理由の文を出します（2026-11-25）。`content_major` など、この 2 つ以外の表示だけの理由には、まだ理由の文がありません。

## SHELL-8: 上部の章の ID は教材の ID の綴りのまま出し、分岐のある章では M が飛ぶ

限界（綴り）: 上部の位置は、章の ID を IR の `unit`（教材に書かれた綴り。例 `ch-1`）のまま出します。spec の例の `CH-1` とは大小が違います。

理由: spec の `CH-n` は文書の中の書き方の規約で、エンジンは教材の ID を書き換える規則を持ちません（教材固有の知識を持たない）。大文字に揃えるかどうかは spec 側の判断を待つ点です。

限界（M の飛び）: M は章の定義順（IR の節点の順）での位置で、分岐の Step も K に数えます。直線の章では Step を進めると M が 1 増えますが、分岐のある章では 2 以上飛ぶことがあります。

回避: 教材の側で、分岐の Step を章の定義の末尾に置くと飛びを小さくできます。

根拠の試験: `crates/web/tests/top_position_host.rs`、`tools/browser/shell-position.test.mjs`。記録は `docs/testing.md` の 5.242。

## SHELL-30: Chrome 以外のブラウザへの案内は UA の文字列だけで判定する

限界（判定）: 案内は `navigator.userAgent` の文字列だけで判定します。Chrome と同じ UA を返す Chromium 系（Brave など）と、UA を偽装した環境は、確かめた Chrome として扱い案内しません。User-Agent Client Hints は見ません。

限界（基準）: 旧版の基準は、実時間の最新版ではなく、確かめた Chromium の主版から 1 引いた値（`MIN_CHROME_MAJOR`）です。時間が経つと、実際には古い Chrome でも案内が出なくなります。版の固定を上げたときは `crates/web/tests/browser_notice_pin.rs` が落ちるので、基準を見直します。

限界（記録）: 閉じた記録は localStorage の鍵 `fandhe-workshop/meta/browser-notice` で、オリジンの単位です。同じオリジンの別の教材・サブパスで共有されます。サイトのデータを消すと再び出ます。

限界（画面）: IR の拒否の画面では通知欄を描かないため、案内も出ません。

根拠の試験: `crates/web/tests/browser_notice.rs`・`browser_notice_pin.rs`・`browser_notice_host.rs`、`tools/browser/browser-notice.test.mjs`。記録は `docs/testing.md` の 5.246。

## SHELL-7: Step の題・do・本文の区画は仮置きで、水準は常に A である

限界（配置）: 題・`do`・本文は右の領域の先頭に仮置きしています。最終の配置は TASK-534・TASK-548 が決めます。

限界（見出し）: 題は見出しにせず（`p`）、見出しは本文の木だけが持ちます（#2292）。本文に見出しが無い Step では、区画に見出しがありません。

限界（達成の知らせ）: 前の Step を達成して入った直後は、題の前に「Step M を達成しました」が出ます（#2291）。出す・消す規則は右の「達成」と同じで、受講者が次に操作すると消えます。M は上部の位置と同じ数え方で、章をまたぐときやモジュールの中で位置が同じときは、題で「「題」を達成しました」と出します。

限界（水準）: 案内レベルの変更（`Control::SetGuidance`）は core で実装済みですが、製品の画面に切り替えの部品が無い（SHELL-37 は検討中）ため、起動時の水準は A で、`Begin`（次の章へ進む）で開始点の宣言した水準になります。B・C の表示は native の試験で状態を注入して確かめています。

限界（a11y）: 右の領域に `aria-label` を TERM の担当が付けたときは、`terminal_area::check_view` の閉じた一覧と本文の区画の関係を確かめ直す必要があります。

根拠の試験: `crates/web/tests/step_body_host.rs`、`tools/browser/step-body.test.mjs`。記録は `docs/testing.md` の 5.265。

## AUTHOR-7: `test` は画面の表示と停止（Esc）を確かめない

`fandhe-pack test` は入力を画面と同じ判定の関数で流し、鍵と分けの食い違いを `E-PLAY-INPUT-CLASS` で報告する。画面の実際の表示（ビューの行・本文の表示・外観・入力欄が隠れること・見た目）と停止（Esc）は確かめない。

限界: 上記の表示と停止は `test` の判定に入らない。空白だけの `cmd:`・`text:` を画面は送らないが `test` は適用する。

扱い: 確かめない（AUTHOR-7）。回避: 画面での確認は自動ブラウザの試験（BUILD-4・BUILD-10）で行う。

根拠の試験: `crates/pack/tests/play_input_class.rs`、`crates/pack/tests/play_input_split.rs`。記録は `docs/testing.md` の 5.294。

## AUTHOR-4: `test` の経過措置（`asserts` の未判定と最後の Step の確認）

`fandhe-pack test` は、core が章の完了（`completed`）を結線し、最終行を足すまで、次の経過措置で動く（`docs/cli.md` の 12.1 節）。

- `asserts`・`text_checks`・`guidance_checks` は判定しない。定義があるだけで、通ったと見せないために終了コードが 1 になる
- `end: complete` は、core の章の完了（`completed`）の代わりに、最後の入力が `achieved` であること、
  または最後の入力のイベントに章の終わり（`main` の根の最後の Step の達成・そこへのモジュールからの復帰）が含まれることで満たす（#2254 から）。
  章末の Step を `confirm: none` にして `accepted` で終わっても、章の終わりを通っていれば完走になる。
  途中の Step で `accepted` で終わると完走にならない

- R-21 の数は、開始点の切り替え（`Control::Begin`）の拒否を数えない（文面の ID だけで次の行動を持たないため）。R-22・R-21 の行は TASK-405 1/2 で足した

第 3 教材（`task-breakdown`）には、これに当たる照合が無い。状態の遷移の正しさは文面との突き合わせが人手になる（`set_attr` の値は `test` が見ない）。

第 2 教材は、代わりに `tests/row-asserts.json` と `scripts/check-second-pack.sh` で行の変化を照合している（`docs/testing.md` 5.442）。

扱い: 経過措置（AUTHOR-4）。回避: `asserts` などを書かない。`end: complete` の模範解答は、章末の Step まで入力を書く。
最後の Step に `point_at` などの確認を置いて `achieved` で終える形と、章末の `confirm: none` の Step を `accepted` で終える形のどちらでもよい。
`docs/examples/minimal-pack/` は前者の形である。

閉じない理由（2026-11-27 に main の `a0ce82ed` で確かめた）: `asserts` などの未判定は残っている。
`crates/pack/src/play_script.rs` の 383〜395 行が定義を `unsupported` に積み、
`crates/pack/src/play_run.rs` の `all_passed`（370〜378 行）がそれを不合格にする。
章の完了も未結線で、core が `run.completed` を真にする箇所は無い（`crates/pack/src/play_run.rs` の `end_reached` が代わりの判定を持つ）。

根拠の試験: `crates/pack/tests/examples_pack.rs`（`author12_examples_pass_test`）。記録は `docs/testing.md` の 5.296。

## ART-17: 変化の印は行単位で、どの欄が変わったかを示さない

限界: 左の成果物の変化の印（`data-mark`・記号 `~`・文字【変更】）は行に 1 か所だけ付く。行データは差のある欄の一覧を持たないため、カードの状態が下書きからオープンに変わっても、行に【変更】と出るだけで、状態の欄が変わったことは示さない。製品の画面でも、カードは変種 (b) で描かれ、印は行単位のままで欄ごとの印を持たない（`card_list_product.rs`、`docs/testing.md` 5.469）。

理由: D-49（2026-10-12）で足さないと決めた。理由はユーザーの回答に記録されていない。見直すのは、人の試行で「どの欄が変わったか分からない」という観察が出たときに限る。この観察はまだ無い（人の評価は 0 件）。

回避: 教材の本文・`do` で、変わる欄を言葉で書く。前後の切り替えで比べるよう案内する。

根拠の試験: `tools/browser/card-row-mark.test.mjs`、`crates/web/tests/card_view_a_contract.rs`、`crates/web/tests/card_view_b_contract.rs`。記録は `docs/testing.md` の 5.297。

## ART-18: 文書ビューの本文の表示の限界

限界: 製品の左エリアが練習データの本文を出すのは、文書のビューを選んでいて、そのビューが `body: shown` で、行の要素に `fixture` があり、その ID が IR の `fixture_docs` にあるときだけである。次の場合は本文の区画（`data-testid="artifact-doc-body"`）を出さない。出せない理由の文も出さず、経路の行だけが残る。

- `body` を省略した・`hidden` にした文書ビュー
- `fixture` を持たない要素（`put: {path: ...}` だけ）の行
- 文書以外のビューを選んでいるとき（文書に戻すと再び出る）

出せる場合にも、次の限界がある。

- `.md` 以外（`.txt` など）の練習データは解釈されない。区画の中は `pre > code` の 1 ブロックで、先頭が `# ` の行も見出しにならない
- `replace` で本文が替わると、替わった後の木だけを出す。ブロック単位の前後の印（`del`・`ins`・`data-mark`）は区画の中に無い（前後の切り替え（ART-2）の「前」では、替わる前の本文の木を出す）

理由: 仕様の ART-18 の「現状は『本文はこの教材の定義（IR）に載っていないため表示しません』と出る」は試作の記述で、載せる案の実装（D-50・D-51）の後の製品には無い（2026-10-24 に `crates/`・`tools/` を検索して 0 件）。理由の文を出すかは決定が無く、足すなら別の決定が要る。木の大きさの追加の上限は置いていない。IR の大きさは未測定（PACK-26）で、人の評価は 0 件である。H-3（選んだ値の差し込み）は本件で重ねて試験しない。

回避: `body: shown` を宣言し、要素は `fixture` つきで規則の効果（`put`・`replace`）で置く。本文は `.md` で書く。前後の比較は本文・`do` で言葉で案内する。

根拠の試験: `tools/browser/doc-body-limits.test.mjs`（観察 L1〜L5 と負の対照）、`doc-body.test.mjs`。記録は `docs/testing.md` の 5.300。

## ART-19: 誤答の後に前後の比較を自動で見せない

限界: 製品の画面は、誤答の拒否の後に前後の比較（差分のビューなど）を自動では開かない。前後の切り替え（ART-2）は、変化の印が 1 つ以上ある間だけ出て、受講者が押したときだけ「前」になる。「前」は印が付く前の状態で、誤答そのものの前後ではない。誤答の前後で行と印は変わらず、変えた箇所と変えていない箇所は同じ印（`add`）で見分けられない。選び直しはできる。

理由: D-69 の追認（TASK-509、2026-10-31）。自動で開く実装も語彙の追加もしない。

見直しの条件（観察として記録済みのもの）: 拒否文の案内だけでは比較にたどり着けないという観察。2026-11-01 の試験で案内の先が製品に無いことを確かめ、2026-12-03 に切り替えを入れた（#2390）。人の評価は 0 件のため、見直すかどうかは人の承認点である。

回避: 本文・`do`・拒否文で、変わる箇所と変わらない箇所を言葉で書く。`diff` のビューを宣言しておく。

根拠の試験: `tools/browser/wrong-answer-compare.test.mjs`。記録は `docs/testing.md` の 5.429。

## ART-24: 模擬ログインの画面の確認は代役のデータの上で行った

限界: ワイヤーのビュー (a)・(b) に代役の模擬ログインのデータを渡し、パスワード欄とパスワードを求める文言が 0 件であること、名前の行を指すだけで進めることを確かめた。データは教材 repo の掲示板のデモの定義（TASK-664）が無いための実装側の代役である。その後、ワイヤーの (b) は製品の `view()` へ結線され（#2068。2026-11-05）、製品の画面でもパスワードの欄が 0 件で、`kind: password` を書いても欄が増えないことを確かめた（`crates/web/tests/app_demo_product.rs`、変異 `ART24-1`）。(b) の欄は `type=text` の読み取り専用の直書きのため、0 件は構造上ほぼ自明である。(a) は製品から呼ばれず、欄は本物の `input` ではなく、検出は文言の計数に頼る。

状態: ART-24 は検討中のまま。解除の判断は人の承認点で、本記録は材料である。本節の範囲で期待に反する観察は 0 件。

回避: 教材は名前を選ぶ行だけを置き、パスワードに当たる行・属性を書かない。

根拠の試験: `crates/web/tests/app_demo_login_contract.rs`、`tools/browser/app-demo-login.test.mjs`（ML1〜ML5 と負の対照）。製品の画面では `docs/testing.md` の 5.283 が全 Step で 0 件を確かめている。記録は 5.301。

## ART-26: 本体の画面の差分 500 行の再描画が開発機の Chromium で 16ms を超える

限界: 本体の画面（製品の `view()` に 7 種の描画部品を結線した画面）で、差分 500 行を別の種類から切り替えたときの `switch` の p95 が、開発機（Playwright 同梱の Chromium）では判定の 16,000 us を超える。基準端末 A の Chrome の原本では閾値内だった（下記）。判定は `switch` だけの部分的なもの（`partial: true`）で、前後の切り替え（toggle。2026-12-03 に製品へ入れた）は測っていない。

測った値（2026-11-05。開発機 Linux x86_64・Intel Core i7-13700K。Playwright 1.63.0 同梱の Chromium。試験の設定。`SKIP_WASM_OPT=1`）:

| 固定データ | commit | p95（us） | 中央値 | 最大 |
|---|---|---|---|---|
| 属性の無い経路の行（`artifact-redraw-500`） | `10393de161b5e0da223f70fac65535ad2c04d102`（`dirty: false`） | 18,600 | 15,700 | 24,200 |
| 実際の形の行（`artifact-redraw-shaped-diff-500`。20 行ごとに hunk） | `534407ca5c7e8a897e1c3a1d938fe2381ece12fe`（`dirty: false`） | 19,000 | 16,100 | 23,400 |

5.318 の 21,300 us は `dirty: true` で、`docs/measurement.md` §6 により基点として比べられない。2 つの値は固定データの行の形が違うが、同じ桁である。

基準端末 A の値（Apple M4・macOS・Chrome の原本 155.0.8059.80。試験の設定。CPU の減速なし。1 回目は 2026-11-07・wasm-opt 適用済み、2・3 回目は 2026-11-08・commit `b5c33bdc`・wasm-opt の適用の有無と端末の欄は受け取っていない）:

| 固定データ | commit | p95（us） | 中央値 | 最大 |
|---|---|---|---|---|
| 属性の無い経路の行（`artifact-redraw-500`） | `ef8b2407561ebe2faf215e45138a1cd84eacab9a`（`dirty: false`） | 13,700 | 12,300 | 15,400 |
| 実際の形の行（`artifact-redraw-shaped-diff-500`） | `ef8b2407561ebe2faf215e45138a1cd84eacab9a`（`dirty: false`） | 13,900 | 12,700 | 14,800 |
| 属性の無い経路の行・2 回目 | `b5c33bdcb5a2e4cfd565f3146e8783cb29cb5de3`（`dirty: false`） | 13,900 | 12,500 | 15,600 |
| 属性の無い経路の行・3 回目 | 同上 | 13,800 | 12,300 | 15,100 |
| 実際の形の行・2 回目 | 同上 | 13,900 | 12,700 | 14,300 |

端末・ブラウザ・wasm-opt・commit が開発機の値と違うため、2 つの表の増減は論じない。最大は閾値との差が小さい。基準端末 A の 3 種（タスク・文書・差分）は全 5 回で閾値内だった。

状態: 仕様の ART-26 は 2026-11-08 に「検討中」を解除して確定にした（ユーザーの判断。#1846）。再描画の速さの改善は本件の範囲外で、判定は緩めていない。基準端末 A での Chrome の原本による測定は 2026-11-07 と 2026-11-08 に行い（5 回）、判定の対象の 3 種（タスク・文書・差分）とも閾値内だった（`docs/testing.md` 5.481・5.483）。確定にあたっての注意は、製品に toggle が無く `switch` だけの判定であること、実際のウィンドウの描画を含まないこと、端末 1 台であること。開発機の Chromium では超えるため、値を引用するときは端末とブラウザを併記する。

回避: 差分のビューに出す行数を教材側で絞る。値を引用するときは、端末とブラウザ（開発機の Chromium か、基準端末 A の Chrome の原本か）を併記する。

根拠の試験: `tools/measure/product-redraw.sh`・`tools/measure/product-redraw-shaped.sh`（`tools/browser/product-redraw.test.mjs` が固定データとページ内の関数を確かめる）。記録は `docs/testing.md` の 5.471・5.472・5.481・5.483・5.506（カード・チェックの形の検査、文書の全行に本文を付けた参考の変種、形つきの CPU 4 倍の記録〔`tools/measure/product-redraw-shaped-cpu4x.sh`。記録だけで判定に使わない〕。開発機の値で、ART-26 の判断は変えない）。

## SAVE-27: 全章の履歴の大きさは本物の教材で未測定

限界: 全章（CH-0〜CH-15）を通した履歴の大きさは、章の形の試験用 IR（CH-0〜CH-3・CH-4〜CH-9）と `module-reuse-rounds` の 2 周分（CH-10 以降の代役）でだけ測った。結果は条件 C の合算の目安で 5MB の約 31.6% だが、本物の教材の値ではない。CH-11〜CH-15 に当たる写しは無い。章の終わりの自動保存（SAVE-31）も未実装で、`Control::Save` で代用した。

状態: SAVE-27 は検討中のまま。解除と、縮めるかの決定（TASK-314）は人の承認点で、本記録は材料である。

回避: 本物の教材（教材 repo の CH-0〜CH-15）の実装の後に、試験の IR と操作列を差し替えて流し直す。

根拠の試験: `crates/web/tests/history_size_all_chapters.rs`。記録は `docs/testing.md` の 5.345。

## SAFE-16: 通信の計数の範囲

状態: 受講者の入力・履歴を外部へ送らないことは、試験用の教材の形（CH-0〜CH-3 の 20 Step）と静的な検査で確かめた（TASK-153。`docs/testing.md` 5.371）。次は確かめていない。

- 本物の CH-0〜CH-15 と、2 周目の形の試験用の教材での計数（教材 repo の公開後に IR と操作列を差し替えて流し直す）
- ヒントの使用回数の送信 0 件は試験の設定（`raw-trigger` の経路）だけで確かめた。配信する設定の画面のボタンの押下でヒントを開く操作は、egress-count の G4（TASK-530 2/2。`docs/testing.md` 5.393）で通信の計数を取った。3 段の合成の IR だけで、本物の教材・L2・Chrome の原本では未実施
- 履歴の削除の操作（SAVE-32・SHELL-38）での計数は、試験の設定の口で済んだ（`delete-history-scenes.test.mjs`。`docs/testing.md` 5.391）。配信する設定の画面の操作での計数も TASK-539 2/2 で確かめた（`tools/browser/delete-outcome.test.mjs`。5.406）
- L2（miniserve）の配布物での計数（`l2-run` 側の外部通信の扱いに委ねる）
- Chrome の原本での計数（CI は Chromium で流す）
- 静的な検査の限界: `web-sys` の `Navigator` の feature は拒否できず、`sendBeacon` は glue の検査と実行時の計数が受け持つ。`js_sys::Reflect` などによる動的な API の参照は静的には排除できず、実行時の計数が受け持つ。`HtmlImageElement` の `src` による画像の取得は feature では区別できず、`external`（route で abort した要求）と CSP 違反の計数が受け持つ

回避: 上の項目が揃った時点で、同じ試験へ場面を足す。

## SAFE-25: 要素数・文字列長の上限の範囲

状態: IR の読み込み口では判定する（TASK-162。`docs/testing.md` 5.377）。次は確かめていない・していない。

- 履歴の経路では要素数・文字列長を数えていない（`LoadReason` と保存先の契約の変更が要るため、別の作業で扱う）
- 100,000 要素の IR で、起動 0.3 秒・WASM のメモリ 152MB・1 回の操作 0.1 秒に収まるかの測定（ブラウザの試験は未作成）
- 低メモリ端末での測定
- 理由コード `too_many_elements`・`string_too_long` と文面は【推論】の仮置きで、spec には未反映

回避: 測定の試験を足した時点で、結果を 5.377 に記録する。

## SAFE-26: 巨大な文字列は読み込みで断り、表示の打ち切りは足さない（TASK-163 2/2）

状態:

- 表示の打ち切りなどの対策は採らない（2026-11-30。利用者の判断。#861）。1 つの文字列が 100,000 文字
  （`MAX_STRING_CHARS`。SAFE-25・D-45）を超える IR は、画面に出す前に `string_too_long` で断る。巨大な文字列が
  画面に届く経路が無いため、打ち切る対象が無い
- 基準端末 A（Apple M4・16GB・Chrome 155）の測定（2026-11-03。`docs/testing.md` 5.456）: 1,990 万文字の `pack.title`・
  `hints.text` は 3 試行とも crash 0 件で、通知 1 件の `string_too_long` で断った。renderer の RSS の最大は、普通の IR が
  465,056 KiB、断った後が 558,272 KiB（`pack_title`）・560,368 KiB（`hint_text`）

限界:

- 低メモリ端末は未確認（5.456 の「低メモリ端末」の欄）。この記録は、低メモリ端末で問題が無いことを意味しない
- 断った後でも普通の IR より約 92〜94MiB 多い理由は調べていない（5.456）
- 理由コード `string_too_long` と文面は【推論】の仮置きで、spec には未反映（上の SAFE-25 の節）

根拠の試験:

- 測定は `make measure-ir-memory`（`tools/measure/ir-memory.sh`）。記録は `docs/testing.md` の 5.456。完了条件との照合は 5.571
- 断ることは `crates/core/tests/ir_value_limits.rs`・`crates/web/tests/ir_value_limit_host.rs`（5.377）

## EXT-1〜EXT-3: 持たない機能の静的な検査の範囲

- 名前の照合は、機能が無いことの証明ではない。`js_sys::Reflect` による動的な API の参照、難読化した名前、一覧に無い crate は静的には排除できない。通信を伴うものは実行時の計数（`egress-count.test.mjs`）と CSP が受け持つ。
- crate の拒否の一覧は 2026-10-29 時点の名前の列挙で、網羅ではない。新しい依存は `Cargo.lock` の差分のレビューでも確かめる。
- L2 の miniserve 本体は sha256 で固定して信頼する。本体の機能（アップロード・認証など）自体は検査せず、起動の引数の完全一致で有効にしないことだけを固定する。
- 自然文の送信時の通信 0 件と自己確認の観点の表示は `docs/testing.md` 5.382（TASK-185 2/2）が確かめる。「次の一歩」が案内だけであること（ROUND2-24・ROUND2-25）は、この検査でも 5.382 でも確かめず、教材の内容の確認に残る。
- 人間の承認点（CI の失敗で止まる関門として足すこと）は、自動運転のため未承認。

## VER-9: 版つき URL の限界

状態: 版つき URL は「先頭区間の下に置いた旧版の配信物の写し」として成り立つ（TASK-178 1/2。`docs/testing.md` 5.379）。形・残す範囲・担当は案で、決定ではない。

- 根に配信したとき（配信の区間が `~`）は `/v1/` の先頭区間が `v1` になり、鍵が分かれる。根の配信（L2 の手元配信を含む）では、版つき URL で続けられない
- 旧版の写しは旧いエンジンのまま残り、後の修正（安全性を含む）が入らない
- 保存先の鍵の形（`STORAGE_CONTRACT_VERSION`）を将来上げると、旧版の写しは旧い鍵を読むため続けられなくなる
- 最新版の画面から旧版の URL へ案内する表示は無い（エンジンは版つき URL を知らない。案内は REVIEW-8 の範囲）
- 構造の版 0 の IR（V-iv-4）は現行のエンジンで組めず、旧版の写しで開けることを試験で再現していない
- 主版を上げない変更（副版での Step の追加・`ir_format`・エンジンの主版）で表示だけになった履歴は、D-52 の下では旧版が残らず、続ける経路が無い。表示だけの間に受講者が自分でできるのは書き出しだけで、最新版の画面からの案内は REVIEW-8 の範囲（TASK-178 2/2。`docs/testing.md` 5.381）
- 起動時の復元のブラウザでの確認は `content_major` だけで、`engine_major` の web の試験は無い（core が覆う。5.381）

回避: 残す範囲の決定（TASK-125・TASK-9 の後続）で、写しの更新方針と鍵の版上げ時の扱いを決める。

## EXT-10: 有効化の前後の比較の範囲

- 受け口の実体が無く、有効を読んで振る舞いを変える処理も無い。比較は、試験の設定で関門を切り替えた差分と、有効の結果を読む識別子の固定の件数（native の静的試験）であり、実体を足したときの安全性は、足す側が件数と試験を見直して確かめる
- 配信する設定には有効にする経路が無い。SAFE-5・SAFE-7 の既存の試験（配信する設定）はそのまま「経路が無い側」の基準で、有効の側はブラウザの `receptor-safety`（試験の設定）が比べる
- 同意は試験の設定の代役が起動時に与える。同意を求める画面は未実装で、履歴を開くと同意は消えて `no_consent` に戻る（D-53）
- ブラウザで比べたのは SAFE-5・SAFE-7 と外部通信の計数。SAFE-1〜SAFE-4・SAFE-6 は native の静的試験（消費者が 0）が支える。CSP ありの回は時間のため省いた（`docs/testing.md` 5.383）

## SAVE-32: 保存済みの履歴の削除の限界

- 削除の中核（保存先の鍵と、ホストの状態の始め直し）だけを実装した。可視のボタンと確認の通知は TASK-539 1/2 で実装した（配信する設定も 3 つの action を復号する。`docs/testing.md` 5.401）。削除の失敗では、`DELETE_FAILED_NOTICE` の文を確認の通知の前に付けて確認を再表示する（再試行できる。ブラウザでの失敗の表示の確認は未実施のまま。`docs/testing.md` 5.388）。「やめる」の不変と通信 0 件の計数は試験の設定の口で確かめ（5.391）、配信する設定の画面でも「削除する」「やめる」と再読み込みを確かめた（TASK-539 2/2。5.406）
- 開いた後に別のタブが IndexedDB にだけ書いた鍵も、削除は実鍵の一覧を非同期で取り直して対象に含め、すべての delete の確定を待ってから完了を返す。ホストは完了の通知（世代つき）を受けるまで画面と保存の停止を変えず、成功のときだけ始め直す。件数は localStorage・手元の写し・実鍵を重複なしで数える。確定しなかった鍵は手元の写しに残る
- 同じ教材を開いている別のタブは、削除の後に操作すると鍵を作り直しうる（タブ間の合流の規則は持たない。SAVE-12）
- 削除の失敗専用の文（`DELETE_FAILED_NOTICE`）は実装済みで、失敗時は確認を再表示する。失敗の理由の種別ごとの文は無い。失敗は画面の世界状態を変えない
- 「復習中」の試験（5.406）は、復習画面を開いた状態で確かめる（#1096。`docs/testing.md` 5.579）。5.391 は全 Step 達成の状態を代役にしたまま
- 失敗（`Err`）のとき、一部の鍵が消えている可能性がある。画面の状態は戻さない
- 起動番号の鍵（`fandhe-workshop/meta/boot/…`）は消さない（履歴を含まない）。起動時の初回の保存の案内（SAVE-29）の印は持ち越す
- 仕様の文面の接頭辞（`…/history/<教材の ID>/`）とは配信の区間の分だけ違い、`belongs_to` を正とする。別の配信先にある同じ ID の教材の鍵は消さない

## SHELL-31: 教材を読めない画面の読み替え（TASK-545）

- 巡回する IR は読み込みの時点では断らない。`instance_graph` の有向非巡回の確認を `load_ir` に結線する案は、契約（`IrLoadError`）に波及するため行っていない。実行時の遷移の上限が止める（`docs/testing.md` 5.402）
  - 例外: 確認を省く `wait` の Step だけで戻る輪は、1 操作の中の遷移の上限では止まらないため、`load_ir` が `IrLoadError::AutoWaitCycle`（理由のコードは `malformed`）で断る（#2219。`docs/testing.md` 5.545）
  - 例外: 実体の `caller` が `enter` を持たない節点を指す IR は、Step の状態の持ち主（`owner_of`）と
    入口の導出（`root_of`）が食い違うため、`load_ir` が `IrLoadError::CallerNotUse`（理由のコードは `malformed`）で断る。
    `caller` が節点に解決しない IR は断らない（#2244。`docs/testing.md` 5.548）
- 印の無いビルド（IR 未同梱）は、教材を読めない画面ではなく従来の IR 未同梱の枠を出す
- `./ir/main.json` が 404 のときの理由は TASK-546 で `not_found`（「教材が見つかりません」）に直した（下の SHELL-32）
- BUILD-11（TASK-82 2/2）: 印の無いビルドをクエリなしで開いても、読み込めない旨は出ない。ブラウザ試験は観察だけを残す（`docs/testing.md` 5.411）。`IR_FILE` つきで `ir/main.json` が無い配信物では `not_found` の通知が出ることを確かめた。印の無いビルドを読み込めない画面にするかは、約 80 件の試験の土台を変えるため未決（人の判断が要る）
- 文面は仮置き（TASK-549・TASK-534）

## SHELL-32: 教材が見つからないときの理由（TASK-546）

- 404 の判定は `static/app.js` が本文を読む前に行い、旗（`mount_app` の `ir_not_found`）で Rust へ渡す。`not_json` は 200 で本文が JSON として不正なとき（`{`・空）だけになった（`docs/testing.md` 5.403）
- 404 以外の失敗（5xx・通信の例外）は今も空のバイト列から `not_json` になる。決定（D-74）に記述が無く、扱いは未決である。ブラウザ試験は観察だけを残し、期待に固定していない
- 文面は仮置き（TASK-549・TASK-534）。Chromium だけで確かめた

## PACK-49: 講師資料の補助ファイルの受け口（TASK-74）

- `instructor/instructor.yaml` の中身の構文・欄は検査しない。不正な YAML でも `validate`・`compile` は通る。INSTR-18 で中身の検査が入ると、`pack49_aux_file_contents_are_not_read` は置き換わる
- `E-SECRET-SHAPE` は読み込んだ値だけを調べるため、補助ファイルは対象外。公開前の確認（`make check-internal-info-secrets`）が全ファイルを照合する
- `metrics` の CSV には補助ファイルの行が出る（`docs/cli.md` の「`toml`・`yaml` の通常ファイル」のとおり）。作成の費用の比較から外すかは未決で、本タスクでは変えていない（`pack49_metrics_lists_aux_file_observation` が現状を固定）

## MOD-18: 実体どうしの世界状態の経路の重なりを検査しない（TASK-253）

限界: 世界状態は教材全体で 1 つで、同じ経路に書く実体は上書きし合います。経路の重なりは `validate`・`compile` とも報告しません。

理由: 意図した共有（同じ README を更新する流れ）と誤った重なりを、経路だけでは見分けられないため、検査せず作成者の規約にとどめると決めました（TASK-251、2026-10-31）。

回避: 実体ごとに分けたい経路は引数で分けます。2 周分の通しを教材テストに書き、各周回の成果物の経路を確かめます。共有する経路は、復帰が持ち主と他の実体の両方の書き込みを戻すことを受け入れる場合に限ります。書き方は `docs/pack-authoring.md` の「実体どうしの世界状態の経路」を見てください。

根拠の試験: `crates/pack/tests/module_path_overlap.rs` の `mod18_`。記録は `docs/testing.md` 5.423。

## SAVE-31: 保存の数が上限に達すると、保存を入力とする Step は受付にならない

### 限界

- チェックポイントの保存の数は 200 件（章の終わりの自動保存と任意の保存の合計）が上限です。上限に達した後の保存は断られ、`CheckpointSaved` が出ません。そのため `input: {kind: env_action, action: save}` の Step は、上限の後は受付にならず、先へ進めません
- 200 件は通常の受講では届かない見込みです。届く場面は試験でしか確かめていません（2026-10-31）

### 理由

- 保存の成功を受付にする結線（`env_input`）は `CheckpointSaved` を契機にします。断った保存を受付にすると、保存されていないのに保存の Step が達成になるためです
- 上限に達した後の扱いは決定（TASK-314。2026-10-31）で「断って理由を示す」と定めており、保存の Step の扱いは決めていません

### 回避

- 保存を入力とする Step は、`confirm: { kind: none, reason }` と組み、実際の教材では `PACK-34` の回避に従って別の入力で達成にします

### 根拠の試験

- `crates/core/tests/checkpoint_limit.rs`。記録は `docs/testing.md` の 5.425

## AUTHOR-22: `preview` の限界（TASK-429 2/3）

### 内容

- 配信は gzip をかけません。手元の 127.0.0.1 の配信であり、正しさには要らないためです
- ポートは実行のたびに OS が割り当てるため、origin が実行ごとに変わります。保存済みの履歴（localStorage・IndexedDB）は実行をまたいで引き継がれず、再実行の後は新しく始まります。OS が以前のポートを再び割り当てた場合だけ、前の履歴が新しい IR と合わないときにエンジンの既存の通知（開かない履歴の通知と「捨てて始める」）が出ます
- 前の実行で開いていたタブは、サーバが止まっているため読み込めません。新しい URL を開く必要があります
- リリースの実行ファイルは macOS の Apple シリコン（aarch64-apple-darwin）だけです。Intel の macOS・Windows・x86_64 の Linux 向けは TASK-98・D-19 の後です
- 止めるときは `Ctrl+C` で、止めた終了状態は契約の 0・1・2 の外です

### 根拠の試験

- `crates/pack/tests/preview_serve.rs`・`preview_embedded.rs`。記録は `docs/testing.md` の 5.427
- `tools/browser/preview-command.test.mjs`（URL を開いた 20 Step の通し・診断ありで配らない・文章を直した再実行の反映。TASK-429 3/3）。記録は `docs/testing.md` の 5.428。同梱物は CSP の meta つきの固定の形のため、CSP なしの画面は流していません

## 本文の横にスクロールする領域（`pre`・表）に名前を付けていない（#2096）

### 内容

- 文書の本文（左エリア）と Step の本文（右エリア）の、横にスクロールする `pre` と表は、`tabindex` を足さなくても Tab で止まり、左右の矢印キーで横に動く（Chromium 153.0.8010.12 で確認。記録は `docs/testing.md` の 5.479・5.480）
- 領域に名前（`aria-label` など）は付けていない。Chromium の AX ツリーでは、`pre` は役割 `generic` で、名前は付けていないのに中身の文字から計算される（長い行なら 1,000 文字を超える名前になる）。表は役割 `table` で名前が空である。フォーカスが移ったときに「何の領域か」が読み上げで分かるかは、支援技術では確かめていない
- 付けない理由: spec の D-102（2026-11-07）で、名前を付けないと決めた。`pre` の役割 `generic` には ARIA 1.2 で名前を付けられず、付けるには `role="region"` などの包みが要って本文の `pre` ごとにランドマークが増える。web crate は DOM の値を読まないため、横にはみ出すものだけを選んで名前を付けることもできない。フォーカスしたときに読まれるのは中身そのものである。`crates/web/src/a11y.rs` の契約（閉じた一覧と `A11Y_CONTRACT_VERSION`）は変えていない
- 支援技術での確認は 1 件（2026-11-08。人が VoiceOver で確かめた。macOS 27.2・Chrome の原本 156.0.8078.48・arm64。記録は `docs/testing.md` の 5.482）。範囲は Step の本文（右エリア）の `pre` と表だけで、`pre` は Tab で移ると中身が読まれ（役割の語は読まれない）、右矢印で横に動いた。表は「操作、タブパネル表、30列、2行」と読まれた
- 文書の本文（左エリア）の `pre`、VoiceOver 以外の支援技術、ほかの版の Chrome では確かめていない。この範囲では、読み上げに問題が無いとは書かない

### 回避

- 作成者側の回避は無い。本文の長い行は、教材の側で折り返しやすい長さに収める

### 根拠の試験

- `tools/browser/step-body.test.mjs` の S1・S2、`tools/browser/doc-body-limits.test.mjs` の L8〜L10。記録は `docs/testing.md` の 5.479・5.480・5.482（VoiceOver での人の確認）

## FEND-11: 書き戻しは更新の次のタスクで行う（TASK-356 1/2）

### 状態

- 解消（2026-11-10。spec の D-112）。spec の FEND-11 は、書く時機の記述を本体の仕組みに合わせた。spec と実装の食い違いは無くなった。完了条件（欄の値が状態の下書きと一致すること、変換中に書かないこと）は変わっていない。本体の挙動も変えていない
- 2026-11-08 から 2026-11-10 までの限界（spec との食い違い）は、次のとおりだった。経緯をたどれるよう残す
  - spec の FEND-11 は「更新の後（マイクロタスク）」に状態の下書きを `<textarea>` へ書くとしていた。実装は `set_timeout(0)`（次のタスク）で書く。同じタスクの中では、欄は書き戻しの前の値のままである
  - 書き戻しは毎回の更新の後ではなく、ホストの書き戻しの要求・変換中でない `input`・`compositionend` の段で行う。変換中は書かない
  - mount の直後の書き戻しは `Runtime::mount` の後に同期で 1 回行う（マイクロタスクではない。TASK-356 2/2）。上流の初回マウントは `set_inner_html` で、HTML の読み込みが `<textarea>` 直後の先頭の改行を捨てるため、その補いである
  - spec 側の文言の更新は private の spec repo で行う要対応事項で、未了だった（D-112 で了）

### 限界

- 同じタスクの中で欄の値を読む処理は、書き戻しの前の値を見る（spec の FEND-11 の期待にも限界として書かれた振る舞い）
- 試験用の口 `rerender`（試験の設定だけ）も上流の `set_inner_html` を通るため、そこでは先頭の改行が再び欠けうる。直さない（2026-11-09）。配信する設定の振る舞いではない

### 理由

- 完了条件は値の一致と変換中に書かないことで、仕組みは問われていない。マイクロタスクへ変えると glue の DOM 呼び出しの許可一覧（`glue_contract.rs`）・FEND-20 の操作の分類・送信の試験（#1510 の保留）の順序の前提に触れるため、挙動を変えなかった（2026-11-08）。spec はこの仕組みを D-112 で採った

### 根拠の試験

- `tools/browser/draft-sync.test.mjs`。記録は `docs/testing.md` の 5.489・5.490

## FEND-12: textarea の現在値の同期は glue の反映のまま（TASK-357）

状態:

- glue の反映（`crates/web/src/glue.rs` の `sync_draft`。spec の TASK-357 が `sync_draft_to_dom` と呼ぶもの）と、
  `tools/check-deps.sh` の例外 `field.value()`（1 件）を維持する（2026-11-30。利用者の判断。#969）
- 上流からの応答は無い。応答を求める依頼を出していないため。TASK-2（#483）は、D-42（2026-10-12。glue を維持し、上流への
  追加要望を出さない）により行わなかった
- 使う上流は `fandhe-frontend-wasm-full` 0.46.0（`Cargo.toml`）。spec の TASK-357 は、0.46.0 も同期しないと書く。
  それより新しい版に同期が入ったかは、この記録では調べていない

限界:

- 初期の公開（#924）の前の記録である。TASK-357 の完了条件は、応答を待たずにこの記録で完了とする
- 見直すのは、上流の版を上げる PR（BUILD-28）で同期が入ったと分かったとき。反映を外した写しで `draft-sync` を流し、
  同じ結果で通ることを確かめてから、反映と例外を外す

根拠の試験:

- `tools/browser/draft-sync.test.mjs`（`docs/testing.md` の 5.489・5.490）。例外の件数は `make check-dom-reads`
- 完了条件との照合は `docs/testing.md` の 5.571

## FEND-9: 変換中の root の中の Esc に、新しい除外を足さない（TASK-354）

状態:

- glue に除外を足さない（2026-11-30。利用者の判断。#994）。TASK-93 の人の確認（2026-11-18〜2026-11-19。
  `docs/manual-checks/ime-sentences.md`）で、変換中の Esc での停止は 0 件だった（待機中の S-26〜S-28・処理中の I-2）。
  `isComposing` も 229 も持たない keydown が、Esc を停止・取り消しとして届けた観察は無い
- 今の経路は 2 段である。root の中の Esc は、上流（0.46.0）の `action_from_keydown` が `is_composing_keydown` で
  変換中の keydown を先に除く（`docs/testing.md` 5.503）。届いた Esc には、ホストが自前の変換中の印
  （`compositionstart`〜`compositionend`。TASK-276・JUDGE-16）を当て、印が立っていれば停止も取り消しもしない
  （`crates/web/src/host.rs` の `HostAction::Input(HelloAction::Esc)`）
- spec の TASK-354 は、補わない場合を「上流の判定だけにする（現状）」と書く。実装では、TASK-354 が補うとする自前の印の
  除外が TASK-276 で既に入っており、現状は上流の判定だけではない。spec の文言の直しは spec repo 側で行う

限界:

- 人の確認は、macOS 標準の「日本語 - ローマ字入力」（ライブ変換 入）と Chrome 157 の 1 通りだけ。Google 日本語入力・
  Windows の Microsoft IME では確かめていない
- 人の確認は keydown の欄（`isComposing`・`keyCode`）を記録していない。停止 0 件は、2 段のどちらが除いたかを区別しない
- I-2 は、後から思い出して答えた結果である。利用者自身の確認で、人の評価には数えない（記録の「区分」）
- 自動の試験は CDP の模擬で、人の評価には数えない（D-34）

根拠の試験:

- `crates/web/tests/composing_marker_host.rs` の c1〜c4（変異 `JUDGE16-2`・`JUDGE16-3`）、
  `crates/contract/tests/key_decide_contract.rs`（変異 `JUDGE16-1`）、`tools/browser/ime-sentences.test.mjs`（5.503）
- 完了条件との照合は `docs/testing.md` の 5.571

## SAVE-18: 消した下書きの残り（TASK-329）

### 状態

- 解消（2026-11-10。spec の D-111）。書き出しに未送信の下書きが入るかの口（`history_export::includes_unsent_draft`）は、入力欄の今の値だけでなく、`ops` に残る送信していない空でない `Draft` も数える。打った後に消した下書きが、間に `Engine` の操作（例: 進行の `tick`・ポインタの操作・チェックポイントの保存）や `Reload` を挟んで `ops` に残ると、入力欄が空でも口は真を返す（例: `Draft("x")`・tick・`Draft("")`）
- 記録の時点で消した値を `ops` から畳むことはしない（`ops` は追記だけで増える。D-53・EXT-5。`docs/history-format.md`）
- 2026-11-09 から 2026-11-10 までの口は、`ops` の最後の文字列の操作だけを見て、この場合に偽を返していた

### 限界

- 案内が多めに出る。`Engine` を挟んで打ち直したり消したりした下書きが一度 `ops` に残ると、その履歴を書き出す間は口が真のままで、受講者は入力欄を空にしても案内を消せない。`ops` は追記だけで増えるため、`ops` を持ち替える（履歴を削除して始め直す・別の履歴を読み込む）まで偽に戻らない（コードからの読みで、持ち替えの後に偽へ戻ることは試験していない）。spec は、案内が出ずに未送信の文字列が人に渡る誤りより安全側として受け入れている（D-111）
- 書き換える前の下書きも数える（例: `Draft("ab")`・tick・`Draft("abc")`・`Submit("abc")` の `"ab"`）
- 「送信していない」の読み（直後の文字列の操作が同じ値の `Submit` なら除く）は、spec の SAVE-18 の【推論】に従った

### 回避

- 書き出したファイルを人に渡す前に、未送信の文字列が入ってよいかを確かめる。消したい値がある場合は、履歴を削除して始め直す

### 根拠の試験

- `crates/core/tests/export_unsent_draft.rs`・`crates/web/tests/export_unsent_draft_host.rs`・`tools/browser/export-draft.test.mjs` の D-5。記録は `docs/testing.md` の 5.499・5.500

## FEND-10: 変換中の印の解除と補完の限界（#2121）

### 状態

- 解消済みの部分（2026-11-11）: `compositionend` が来ないまま欄が焦点を失ったときの印の残りは、root の `focusout` で下ろす。変換中に届いた補完は適用しない（確定した文字を消さない側へ倒す）

### 限界

- 実 IME・Firefox・Safari では確かめていない。確かめたのは Chromium の CDP の模擬だけ（TASK-93）
- ウィンドウの切り替えで変換が続く IME では、戻った後に glue の印は下りている。その間の Enter はイベント自身の `isComposing`・keyCode 229 で除外されるため誤送信はしないが、試験していない
- 補完の配送が `compositionstart` より前に適用され、書き戻しのタイマーが変換の開始より後に動く場合は、#1510 と同じく `compositionend` で保留の書き戻しが優先される
- 操作を受け付けない分岐（表示だけの履歴など）で、変換中に届いた補完が書き戻しを頼む経路は変えていない

### 根拠の試験

- `crates/web/tests/composing_marker_host.rs` の c8・c9、`tools/browser/ime-reload-flood.test.mjs` の S-M2・S-M2b・B-1・B-1n・B-2。記録は `docs/testing.md` の 5.502

## SHELL-26: `normal_speed` の Step の限界（#1043）

### 状態

- 2026-11-17: Step の欄 `normal_speed`（語彙 1.8）は、`validate`・`compile` が受け付けて IR に載り、画面（web）が今の Step の欄を読んで早送りを止める（#1043 の 2/2）。固定の Step ではボタンを出さず「この場面は通常の速さです」を出し、進行は 1 件ずつ 300ms 間隔で進む。範囲は Step 全体（入力待ちの間も含む）

### 限界

- 欄の名前は spec 側の書き直し（SHELL-26・INSTR-13 を「欄あり」に直す作業）で変わりうる。spec は 2026-11-17 時点で「欄は要らない」案のままである
- 教材側（fandhe-tutorials の `st-1-5` への `normal_speed: true`・`pack.vocab` の 1.8）は未反映。ENGINE_REV を上げる PR で行う
- 固定の Step の切り替えは、ボタンを出さない形で表す（`disabled` は使わない。フォーカスが載ったまま無効になると Esc の keydown が出ない恐れがあるため）。切り替えにフォーカスがあるまま固定の Step に入ると、ボタンが消えてフォーカスは body に戻る

## SHELL-25: 早送りの初期値 `pack.fast_forward` の限界（#1045）

### 状態

- 2026-11-17: 教材の欄 `pack.fast_forward`（語彙 1.9）は、`validate`・`compile` が受け付けて IR に載り、画面（web）が教材を開くときに早送りの初期値として読む。省略と `false` は切。受講者が切り替えた入・切は保存せず（`ops`・保存先に書かない。D-54）、読み込み直すと初期値に戻る（SESS-3）

### 限界

- 欄の名前は spec 側の書き直し（Fandhe-AI/fandhe-workshop-spec#30）で変わりうる。spec は 2026-11-17 時点で欄の名前・形を決めていない（「語彙の追加になる。Phase 4 で決める」）
- URL で早送りを指定する口 `?speed=fast`（SHELL-28）は未実装である。仕様が検討中で、配信する設定で試験用のクエリを読まない約束（SHELL-35）の例外になるため、本変更に含めない
- 履歴の読み込み・「捨てて始める」では入・切を初期値に戻さず、その時点の値のままである（読み込み直したときだけ初期値に戻る）

### 回避

- URL で早送りを入にしたい場合は、教材の `pack.fast_forward: true` を使う

### 根拠の試験

- `crates/pack/tests/fast_forward_default.rs`・`crates/web/tests/fast_forward_host.rs`・`tools/browser/fast-forward-toggle.test.mjs` の場面 I・J。記録は `docs/testing.md` の 5.529

## GUIDE-14: `{{input_head}}` は案内レベルで伏せない（#953）

### 状態

- 2026-11-21: 順序違い（`wrong_order`）の拒否の次の行動の `{{step_do}}` は、案内レベルに合う `do`（`do_levels`）を選ぶ。名前を取り除く処理はしない。名前が出るかは選ばれた文（水準 B では `do_levels.B`、無ければ `do`）で決まる。試験の教材は、名前を含まない `do_levels.B` で伏せている

### 限界

- 拒否・問い返しの文面の `{{input_head}}` は、コマンドとして字句解析できて名前が空でない入力のとき、教材の接頭辞とコマンド名（例: `/beta-cmd`）を返す。それ以外の入力（自然文・字句解析できない入力）では値が無く、代替文（`{{input_head|そのコマンド}}` の「そのコマンド」）が使われる。水準 B で伏せる種類（`pack.guidance_levels.B.hide_command_kinds`）のコマンド名でも伏せない
- `validate` の漏れの検査は、どの Step のどの水準で選ばれる文（`do`・本文。水準の文が無ければ濃い側へ倒れた文）を見るかを、開始点の水準と Step の `do_levels`・`body_levels` から決める（規則は `crates/pack/src/guidance.rs` の `definition_leak_targets`）。拒否の文面に書いた `{{input_head}}` の差し込み後の値は、どの場合も見ない（値は実行時に受講者が決めるため）
- 受講者自身が打った語が戻るだけで、教材が skill 名を先に見せることにはならない。直す（伏せる）かは決めていない

### 回避

- 伏せたい水準で使う拒否の文面には `{{input_head}}` を書かず、固定の言い方（「そのコマンド」など）にする

### 根拠の試験

- `crates/pack/tests/do_levels.rs` の `task301_input_head_echoes_the_typed_hidden_command_even_at_level_b`（観察として固定）と `pack50_level_b_wrong_order_next_action_hides_skill_name`

## A11Y-1: 右の入力欄に名前が無く、axe の `label` の違反が出る（#1021）

### 状態

- 2026-11-28: 解消した（#2284）。欄の前に見える `<label for="draft-input">`（文字「コマンドや文の入力」）を置き、欄に `id` を付けた。
  欄に aria を付けない契約は変えていない。両幅の 46 回とも違反 0 件（`docs/testing.md` 5.561）
- 2026-11-28: 配信する設定の画面を幅 1280px で axe-core 4.11.0 により検査すると、46 回の検査のすべてで `label`（critical）が
  右の入力欄 `textarea`（`data-testid="draft-input"`）に出る。ほかの違反は 0 件
- 2026-11-28: 幅 360px で両ペインを同じ 46 の時点で検査しても、違反は同じ `label` の 1 件だけ（#1022）

### 限界

- 解消の前は、入力欄が `label` 要素・`aria-label`・`aria-labelledby` のどれも持たず、読み上げで欄の名前が読まれなかった
- いまの限界: 名前の文字は教材に依らない固定の文字で、教材ごとに変えられない。人の読み上げの確認は得ていない

### 回避

- なし

### 根拠の試験

- `tools/browser/axe-1280.test.mjs` の A1・`tools/browser/axe-360.test.mjs` の A2（違反 0 件を求める。`KNOWN` は 5.561 で消した）。
  記録は `docs/testing.md` の 5.555・5.559・5.561。名前の付け方は `crates/web/src/hello.rs` の
  `入力欄は_label_for_で名前を持ち_入力欄なしでは出さない`

## A11Y-22: 左のカードの状態のバッジが文字だけで、記号が無い（#1009・#2321）

### 状態

- 2026-11-28: 解消した（#2321。PR #2322）。`crates/web/src/card_view.rs` の `CardState::glyph` で記号を足し、変種 (b) のバッジを
  チェックの (b) と同じ「記号 文字」の 1 つの `span` にした（`✎ 下書き`・`○ オープン`・`● マージ済み`・`✕ クローズ`。
  語彙の外は `◇ 値`、空は `? 不明`）。M1 の `STATE_VIEWS` にカードを入れ、全行で記号と文字の両方を求める（`docs/testing.md` 5.563）
- 2026-11-28: 解消の前。製品の画面の左の 7 種のビューの全行を数えると（`docs/testing.md` 5.563）、変化の印は全行で
  記号・文字・`data-mark` の 3 手段がそろい、タスク・チェックの状態のバッジは記号と文字の両方を出す。
  カードのビュー（`card_list`。変種 (b)）の状態のバッジだけが文字（「下書き」「オープン」など）だけで出る。直しは #2321

### 限界

- 解消の前は、A11Y-22 の「状態は、アイコンと文字の両方で示す」に対し、カードの状態は文字だけで記号が無かった
- いまの限界: spec に状態の記号の語彙の定めは無く、記号は #2321 の仮置きである。`○`・`●` はタスクの状態の記号と同じ字で、
  意味は文字で区別する。Chromium のアクセシビリティツリーでは記号が文字と同じ 1 つの文字ノード（`○ オープン`）として渡るが、
  スクリーンリーダーが記号を読むか・何と読むかは読み上げの記号の辞書と設定に依り、実機では確かめていない

### 回避

- 不要

### 根拠の試験

- `tools/browser/theme-marks.test.mjs` の M1（状態のバッジを求めるビューの一覧 `STATE_VIEWS` にカードを入れた）・M2 のカードの対照。
  `crates/web/tests/card_view_b_contract.rs` の `状態の文字と色調は固定の語彙に対応する`。記録は `docs/testing.md` の 5.563

## TERM-26: 矢印キーで候補を選ばない（TASK-463）

限界: 候補の一覧が開いていても、矢印キーで候補を選ぶ操作は無い。Tab の補完は常に先頭の候補（名前順）を使う。
矢印キーは `preventDefault` されず、下書きのキャレット移動のまま残る。

理由: TASK-258 の決定（D-60。2026-10-15）で補完の選び方を「先頭の候補だけ」とし、矢印キーで選ぶ案は採らなかった。
複数行の下書きでのキャレット移動と衝突するため。契約は #1443、実装は #1444（2026-10-16）。
この決定に従い、TASK-463 は操作を足さず、足さないことの記録に置き換えた（2026-12-06。#1249）。

回避: 先頭以外の候補を使うときは、候補が 1 つに絞れるまで文字を打ってから Tab を押す。

根拠の試験: `crates/web/tests/key_route_contract.rs` の `補完は先頭の候補を選ぶ`・`矢印キーは候補を選ばずキャレット移動を奪わない`。
変異 JUDGE21-2 の記録は `docs/testing.md` の 5.54・5.55。
