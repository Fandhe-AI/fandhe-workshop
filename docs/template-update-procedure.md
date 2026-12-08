# 雛形の更新を教材 repo に取り込む手順書

```text
手順書の版: 2
決定日: 2026-12-07
状態: 固定（契約）
```

## 1. 位置づけと版

- 本文書は、雛形（`template-workshop/`）から複製した教材 repo が、エンジンの版を上げるときに雛形の変更を差分として
  取り込む手順を 1 か所に固定する（TASK-785 1/2。対象ビヘイビアは TMPL-16。前提の決定は D-142）
- 教材 repo を雛形から作り直す手順は置かない。D-142 は差分で取り込む案を採り、作り直す案を採らなかった
- 前例は参照元の版を上げる手順書 `docs/upstream-bump-procedure.md` である。雛形の構成は `docs/template-layout.md`（版 2）、
  `ENGINE_REV` の書き替え方は同じ文書の 3.1 節が正で、本文書はそれを使う順番を決める
- 4 節の手順の本体（コードのブロック）は、回帰テスト `scripts/test-template-update.sh`（`make test-template-update`）が
  そのまま取り出して流す。旧い版の雛形から作った教材 repo が、手順どおりに新しい版へ追随することを確かめる
- 仕様は private のため、本文を転記せず ID だけで参照する
- 版の規則: 手順を変えるときは版を上げ、変更履歴に記録する

## 2. 前提

- 教材 repo は、雛形の `template-workshop/` の中身（`examples/` を除く）を直下に写して作り、`ENGINE_REV` に複製の元に
  したエンジン repo の commit を書いた（`docs/template-layout.md` の 3.1 節）。そのため、教材 repo の雛形の部分は
  「`ENGINE_REV` の commit の `template-workshop/`」から作者が変えたものになる。手順はこの対応だけに頼る
- 複製の後に `ENGINE_REV` を手で書き替えた（3.1 節の手順を使わずに版を上げた）教材 repo では、この対応が崩れ、差分が
  合わない。その場合は、最後に雛形を写した時点の commit を `ENGINE_REV` に戻してから始める
- 手元に、エンジン repo の clone があり、取り込む先の commit まで取得してあること（`git fetch`）
- 教材 repo の作業ツリーに、コミットしていない変更が無いこと（取り込みの結果と混ざらないため）

## 3. 取り込むものと取り込まないもの

| 雛形の中の場所 | 扱い | 理由 |
| --- | --- | --- |
| `README.md`・`LICENSE-*`・`rust-toolchain.toml`・`.github/`・`testdata/`・`docs/` | 差分を取り込む | 雛形が持つ構成・道具の版・CI の変更を受け取るため |
| `ENGINE_REV` | 差分を取り込まず、取り込む先の commit を書く | 雛形の中の値は雛形自身の検査に使う版で、教材 repo の値とは意味が違うため |
| `packs/` | 取り込まない | 作者の教材パックの置き場で、雛形の例（`minimal-pack`）を消した・書き替えた教材 repo では差分が合わないため |
| `examples/` | 取り込まない | エンジン repo の中だけにあり、複製の対象に含まないため（`docs/template-layout.md` の 2 節） |

雛形の例の教材パックの変更（新しい語彙の書き方など）を参考にしたいときは、エンジン repo で
`git diff "$OLD" "$NEW" -- template-workshop/packs` を読む。自動では取り込まない。

## 4. 手順

教材 repo の直下で、次の 2 つの変数を決めてから流す。

| 変数 | 値 |
| --- | --- |
| `ENGINE_DIR` | 手元のエンジン repo の clone のパス |
| `NEW` | 取り込む先のエンジン repo の commit（40 桁） |

<!-- template-update:begin -->
```bash
OLD="$(cat ENGINE_REV)"
git -C "$ENGINE_DIR" cat-file -e "$OLD^{commit}"
git -C "$ENGINE_DIR" cat-file -e "$NEW^{commit}"
PATCH="$(mktemp)"
git -C "$ENGINE_DIR" diff --binary --relative=template-workshop "$OLD" "$NEW" -- template-workshop \
  ':(exclude)template-workshop/ENGINE_REV' \
  ':(exclude)template-workshop/packs' \
  ':(exclude)template-workshop/examples' >"$PATCH"
printf '%s\n' "$OLD:template-workshop" | git -C "$ENGINE_DIR" pack-objects --revs --stdout -q | git unpack-objects -q
if [ -s "$PATCH" ]; then
  git apply --3way "$PATCH"
fi
rm -f "$PATCH"
printf '%s\n' "$NEW" >ENGINE_REV
git add ENGINE_REV
```
<!-- template-update:end -->

- `set -e` の下で流す（回帰テストは `bash -euo pipefail` で流す）。どれかが失敗すると、`ENGINE_REV` は書き替わらない
- `pack-objects` と `unpack-objects` の行は、`OLD` の雛形のファイルの中身（blob）を教材 repo に写す。
  `git apply --3way` は、差分が元にした中身を適用先の repo から探す。前の取り込みの後に作者が変えたファイルでは、
  その中身が教材 repo のどのコミットにも無く（特に別の clone では）、写さないと 3 方向で当てられず衝突の印も残らない
- 取り込む差分が 0 件（エンジンだけの更新など）のときは、適用を飛ばして `ENGINE_REV` だけを書き替える
- `git apply --3way` は、作者が変えた行と雛形が変えた行が重ならなければ、両方の変更を残して取り込む。重なると
  衝突の印を残して失敗する（5 節）
- 取り込んだ結果は index に載る。`git diff --cached` で見直し、6 節の教材テストを通してから 1 つのコミットにする

## 5. 衝突したとき

- 衝突したファイルは `git status` で unmerged と出る。印（`<<<<<<<`・`>>>>>>>`）の間を直し、`git add` する
- 衝突を直し終えたら、4 節の最後の 2 行（`ENGINE_REV` の書き替えと `git add`）だけを流す
- 雛形が消したファイルを作者が変えていた場合も衝突になる。雛形がそのファイルを要らなくした理由を変更の PR で確かめ、
  残すか消すかを決める
- 取り込みをやめるときは `git reset --hard HEAD` で戻す（コミットしていない変更が無いことが 2 節の前提）

## 6. 教材テスト

取り込んだ後、教材 repo の各教材パックで次を流す。どれも終了コード 0 で通るまでコミットしない。

1. `fandhe-pack validate "$PACK_DIR"` が診断 0 件。`pack.vocab` の宣言より新しい語彙を使う教材は `E-VOCAB-MISMATCH` に
    なる（`docs/pack-authoring.md` の「`pack.vocab` の宣言と使用の一致」）。取り込んだ版で新しい語彙を使い始めたら、
    宣言も上げる
2. `fandhe-pack test "$PACK_DIR"` が全件合格
3. 教材 repo の CI の `build + test` のジョブが通る

- `fandhe-pack` は、取り込む先の `ENGINE_REV` の版を使う。エンジン repo の手元では `make check-template-engine` が、
  その版で雛形の例の教材パックが通るかを先に確かめる（`docs/template-layout.md` の 3.1 節）
- 語彙の版の一致の検査は、`pack.vocab` を書いた教材だけに働く。雛形の例（`minimal-pack`）は `"1.0"` を宣言しており、
  そこから作った教材パックは宣言を消さない。`make check-template-engine` は、宣言の無い教材パックを R4 で落とし、
  `validate`・`test` の診断の行（`E-VOCAB-MISMATCH` など）をそのまま出す
- 雛形の CI のジョブの中身は TASK-776 の範囲で、本文書の版 2 では 1・2 を手で流す

## 7. 保存済みの履歴の互換が崩れるときの理由の見方

エンジンの版を上げた配信物は、受講者が前の版で保存した履歴を、版の違う履歴として判定する（TASK-174。理由コードの
一覧の正は `crates/contract/src/load_reason.rs`、判定の説明は `crates/core/src/history_open.rs` の冒頭）。履歴の
形式そのものの版が上がった場合の変換は `docs/history-format.md` の 7 節（TASK-184）に従う。公開の前に、どの理由に
当たりうるかを次の表で見る。

| 何を上げたか | 受講者の履歴 | 理由コード | 作者の対応 |
| --- | --- | --- | --- |
| エンジンの commit だけ（版の数字は同じ） | 同じ版として開く。適用し直しが写しと一致しなければ開かない | `replay_mismatch` | 2026-12-07 時点のエンジンの版は全 commit で `0.1.0` のため、多くの更新はこの行に当たる。エンジンの変更の記録で、同じ入力の結果が変わるかを確かめる |
| エンジンの副版・修正版だけ | 適用し直して写しと一致すれば変換して開く。一致しなければ表示だけ | `replay_diverged` | 表示だけになるのは、エンジンの変更で同じ入力の結果が変わったとき。エンジンの変更の記録を見る |
| エンジンの主版 | 表示だけ | `engine_major` | 続きから進められない旨を受講者に案内する |
| 教材の IR の形式の版 | 表示だけ（エンジンが変換の規則を持たない） | `format_older` | 同上 |
| `pack.vocab`（語彙の版） | 適用し直して一致すれば変換して開く | `replay_diverged` | 語彙の版を上げるだけなら主版は上げない（`docs/pack-authoring.md`） |
| 取り込みに合わせて教材の流れを変えた | 主版を上げれば表示だけ。上げ忘れると先へ進んだ履歴だけが表示だけ | `content_major`・`replay_diverged` | `docs/pack-authoring.md` の「主版を上げる条件」に従う |

- 受講者の側が新しい版の履歴（エンジンを戻した配信物で開いた場合など）は開かない（`engine_newer`・`format_newer`）。
  エンジンの版を戻して公開しない
- `vocab_newer` は、履歴または開く教材の語彙の版が、配信物のエンジンが読める語彙の上限（`VOCAB_MAX`）を超えたときに
  開かない理由である。上限の内なら、履歴の語彙の版が開く教材より新しくても、上の表の `pack.vocab` の行のとおり
  適用し直して判定する。`pack.vocab` を、`ENGINE_REV` のエンジンが読めない版に上げて公開しない。
  この条件の正は `crates/core/src/history_open.rs` の `open_before_replay` の判定（`vocab_max` との比較）と
  同じファイルの冒頭の説明である（VER-7・TASK-174）。2026-12-08 に、手順書の記述をこの実装に合わせた（#2483）
- 「表示だけ」と「開かない」は、理由つきの通知が画面に出る。保存先の履歴は書き換えない（SAFE-40）
- 理由を受講者の手元で確かめるには、前の版の配信物で書き出した履歴を、新しい版の `fandhe-pack preview` の画面で読み込む

## 8. 限界

- 回帰テストは、見本の repo（雛形の写しから作った旧い版と新しい版）で手順の本体を流す。実際のエンジン repo の過去の
  commit からの追随と、`fandhe-pack` のビルドを伴う 6 節は流さない（ビルドが遅いため。`make check-template-engine` に任せる）
- 2 節の前提（教材 repo の雛形の部分が `ENGINE_REV` の commit の雛形から作られた）が崩れている教材 repo は、
  手順では見抜けない。差分が合わずに失敗するか、合っても意図しない行に当たりうる
- 7 節の表は、どの理由に当たりうるかの見方であり、個々の履歴が開くかは配信物で読み込むまで分からない
- 雛形が独立 repo に移った後（TMPL-2）は、4 節の `--relative=template-workshop` と除外のパスが変わる。移るときに版を上げる

## 9. 変更履歴

| 版 | 日付 | 内容 | タスク |
| --- | --- | --- | --- |
| 1 | 2026-12-07 | 初版 | TASK-785 1/2 |
| 2 | 2026-12-07 | 6 節に語彙の版の一致の検査が働く条件（`pack.vocab` の宣言）と `make check-template-engine` の R4 を書く | TASK-785 2/2 |
