---
paths:
  - ".github/workflows/ci.yml"
description: >
  ci.yml のジョブで必須チェックへ加えたチェックの記録と、同時に直す箇所（TASK-79 以降）。
---

# GitHub Actions 編集ルール（ci.yml のジョブで追加した必須チェック）

`github-actions.md` の「必須チェック」から移した節。方針・一覧の表・ruleset の確かめ方のコマンドはそちらにある。

### TASK-79 で追加したチェック（2026-10-18 に ruleset へ反映済み）

`ci.yml` に `browser-test`（チェック名 `browser test (Chromium)`、発行元は github-actions の 15368）を追加した。
`make test-browser` を同梱の Chromium で流し、1 本でも失敗すれば `ci-complete` ごと失敗する。ruleset の
必須チェックへの追加は、この変更（#1577）のマージ直後の 2026-10-18 に行った（`github-actions.md` の「TASK-33 で追加したチェック」と同じ順序の理由）。
必須チェックは 12 件から 13 件になった。strict は false、bypass は無しのまま、他の rule は変えていない。

- 2/2（#434）で、観察の記録の試験 `tools/browser/safety-observe.test.mjs` を `make test-browser` の列に加えた。ジョブ・
  チェック名・`ci-complete` の `needs`・ruleset は変えていない（新たな承認も不要）
- 手順: GET した JSON の必須チェックに `browser test (Chromium)`（`integration_id` 15368）を足して PUT し、
  `github-actions.md` の「必須チェック」のコマンドで `unbound` が空（total 13）であることを確かめた

### ブラウザ試験の分割で追加したチェック（2026-11-30 に ruleset へ反映済み）

`browser-test` の試験の本体（`make test-browser`）を、PR の最長経路を縮めるため `browser-test-shard`（matrix 4 本）に分け、
結果をまとめる `browser-test-results` を足した（2026-11-30。`github-actions.md` の冒頭の方針）。`browser test (Chromium)` の名前は変えず、
choice-journey・`make test-build-web`・L2・WASM・初回表示の step を受け持つ。追加するチェック（発行元は github-actions の 15368）:

- `browser test (Chromium, shard 1/4)`・`browser test (Chromium, shard 2/4)`・`browser test (Chromium, shard 3/4)`・
  `browser test (Chromium, shard 4/4)`（`name:` は当時 `browser test (Chromium, shard ${{ matrix.shard }}/${{ strategy.job-total }})`。
  単独の本を足した後は `browser test (Chromium, ${{ matrix.label }})` で、名前は matrix の `include` の `label` に固定で書く。
  下の「ブラウザ試験の単独の本で追加するチェック」）
- `browser test results (Chromium)`

- 3 つとも `ci-complete` の `needs` に入れた。jq の skipped の許容は広げていない（どれも skipped を許容しない）
- ruleset への登録は、`github-actions.md` の「TASK-33 で追加したチェック」と同じ順序の理由で、この変更（#2334）のマージの直後の 2026-11-30 に行った。必須チェックは
  13 件から 18 件になった。strict は false、bypass は無しのまま、他の rule は変えていない
- 登録の後、`github-actions.md` の「必須チェック」のコマンドで 5 件とも `integration_id` 15368 に束縛され、`unbound` が空（total 18）であることを確かめた
- 本数を変えるときは、`scripts/test-browser.sh` の `BROWSER_SHARDS`・`ci.yml` の matrix の `include` の行・ruleset のチェック名を
  同時に直す（本数が食い違うと `make test-browser` が終了コード 2 で止まり、`browser-test-results` が欠けを拾う）

### 教材の関門の分離で追加したチェック（2026-11-30 に ruleset へ反映済み）

`rust-test` の `make test` の後に続けて流していた教材の関門（`make check-third-pack`・`make check-second-pack`・
`make check-second-pack-repro` と各回帰テスト）を、PR の最長経路を縮めるため別ジョブ `rust-pack-checks` に分けた（2026-11-30。
`github-actions.md` の冒頭の方針）。分ける前の `rust-test` は 735〜1,116 秒で、うちこの 3 step が 181〜285 秒（PR と main の run 8 本）。
`rust build + test (--workspace)` の名前は変えず、`make test` と件数の照合を受け持つ。追加するチェック（発行元は github-actions の 15368）:

- `rust pack checks (check-*-pack)`

- `ci-complete` の `needs` に入れた。jq の skipped の許容は広げていない（skipped を許容しない）
- PR の差分による省略（`scripts/ci-changes.sh` の `run`）は使わない。分ける前と同じく、どの step も省かない
- ruleset への登録は、`github-actions.md` の「TASK-33 で追加したチェック」と同じ順序の理由で、この変更（#2347）のマージの後、main の run で成功してから 2026-11-30 に
  行った。必須チェックは 18 件から 19 件になった。strict は false、bypass は無しのまま、他の rule は変えていない
- 登録の後、`github-actions.md` の「必須チェック」のコマンドで `integration_id` 15368 に束縛され、`unbound` が空（total 19）であることを確かめた

### Rust の試験の分割で追加したチェック（2026-11-30 に ruleset へ反映済み）

`rust-test` の試験の本体（`make test`）を、PR の最長経路を縮めるため `rust-test-part`（matrix 2 本）に分け、`rust-test` を
結果をまとめるジョブにした（2026-11-30。`github-actions.md` の冒頭の方針）。分ける前の `make test` は 526〜812 秒で、試験の実行の約 7 割が
`fandhe-workshop-core` だった（PR と main の run 8 本）。`rust build + test (--workspace)` の名前は変えず、組のログのまとめ
（`scripts/merge-rust-test-parts.sh`）と版上げ PR の件数の照合を受け持つ。追加するチェック（発行元は github-actions の 15368）:

- `rust test (core)`・`rust test (others)`（`name:` は `rust test (${{ matrix.part }})`）

- 組は `scripts/test.sh` の `RUST_TEST_PARTS`（`core` = `fandhe-workshop-core`、`others` = それ以外の workspace の crate すべて）。
  crate を足しても `others` に入るため、どの組にも入らない crate は構成上できない。`rust-test` がまとめのときに、組がそろい、
  組の crate が重ならず、和が workspace の crate と一致することを確かめる（回帰テストは `make test-rust-test-parts`）
- チェック名に `k/n` を入れないのは、組の釣り合いを見直しても名前（必須チェック）を変えずに済ませるため
- 限界: 組ごとに依存の feature を解決するため、`core` の組は workspace 全体と依存の feature が少し違う（`scripts/test.sh` の冒頭。
  2026-11-30 の時点の差は serde の `alloc`・memchr の `default` だけで、試験の対象のコードは変わらない）
- `rust-test` は `needs: rust-test-part` を持つ。1 本でも失敗すると `rust-test` は skipped になり、必須チェックとしては通るが、
  `ci-complete` が skipped を許容しないため CI 全体が失敗する（`browser-test-results` と同じ）。jq の skipped の許容は広げていない
- `rust-test-part` を `ci-complete` の `needs` に入れた。ruleset への登録は、`github-actions.md` の「TASK-33 で追加したチェック」と同じ順序の理由で、この変更（#2348）のマージの
  後、main の run で 2 本とも成功してから 2026-11-30 に行った。必須チェックは 19 件から 21 件になった。strict は false、bypass は
  無しのまま、他の rule は変えていない
- 登録の後、`github-actions.md` の「必須チェック」のコマンドで 2 件とも `integration_id` 15368 に束縛され、`unbound` が空（total 21）であることを確かめた
- 組を足す・改名するときは、`scripts/test.sh` の `RUST_TEST_PARTS`・`ci.yml` の matrix・ruleset のチェック名を同時に直す
  （食い違うと `rust-test` のまとめが組の欠け・不明な組で失敗する）

### ブラウザ試験の単独の本で追加したチェック（2026-11-30 に ruleset へ反映済み）

`browser-test-shard` の分割の 4 本は、割り当てを直した後も 611〜763 秒（PR と main の run 7 本。2026-11-30）で、PR の最長経路だった。
長い本は、中の試験が直列で 1 ファイルが数百秒かかる重いファイル（`data-payload-tamper-csp`・`-nocsp` 456〜502 秒、`structure-xss`
417〜427 秒、`practice-data-xss` 299〜307 秒。ファイルの秒は run 4 本）が実時間の下限を決めていた。そこで、この 4 ファイルを
分割から外し、同じ `browser-test-shard` の matrix に 1 ファイルずつ単独で流す本を足した（2026-11-30。`github-actions.md` の冒頭の方針。`docs/testing.md` 5.573）。
重いファイルを外した後の分割では短いファイルが 3 並列で次々に起動して負荷が上がり、1 秒の時間の判定（SAFE-19）を持つ `ops-limit` が
落ちた（マウントまで 972ms・1,077ms、流し直しで 991ms・877ms。前は 565〜813ms）ため、`ops-limit` も単独の本にした。基準は変えていない。
対象は `scripts/test-browser.sh` の `SOLO_FILES`（5 本）。分割の 4 本の名前（`browser test (Chromium, shard <k>/4)`）は変えない。
追加したチェック（発行元は github-actions の 15368）:

- `browser test (Chromium, solo 1)`・`browser test (Chromium, solo 2)`・`browser test (Chromium, solo 3)`・`browser test (Chromium, solo 4)`・
  `browser test (Chromium, solo 5)`

- 同じジョブ（`browser-test-shard`）の matrix の行なので、`ci-complete` の `needs` は変わらない。jq の skipped の許容は広げていない
- 名前に本数を入れないのは、単独の本を足しても既存の名前（必須チェック）を変えずに済ませるため（`rust test (<組>)` と同じ）
- 取りこぼしの確かめは分割と同じ `browser-test-results`（`scripts/merge-browser-shards.sh`）が行う。単独の本は `files.txt` の先頭が
  `# solo <k>/<n>` で、種類ごとに 1〜n がそろい、分割と合わせた和が全体の列と一致することを確かめる（回帰テストは `make test-browser-shards`）
- ruleset への登録は、`github-actions.md` の「TASK-33 で追加したチェック」と同じ順序の理由で、この変更（#2351）のマージの後、main の run（46442769613）で 5 件とも成功してから
  2026-11-30 に行った。必須チェックは 21 件から 26 件になった。strict は false、bypass は無しのまま、他の rule は変えていない
- 登録の後、`github-actions.md` の「必須チェック」のコマンドで 5 件とも `integration_id` 15368 に束縛され、`unbound` が空（total 26）であることを確かめた
- 分けた後の実測（2026-11-30）: PR の run 46440653470 は `ci-complete` まで run の作成から 646 秒（分割の本 493〜626 秒・単独の本
  212〜622 秒）、main の run 46442769613 は 631 秒（分割の本 487〜578 秒・単独の本 155〜613 秒）。分ける前は PR 745〜803 秒・main 776〜830 秒
  （run 7 本）。単独の本の `ops-limit` の 19,990 件のマウントまでは 565・571ms（PR の run）
- 単独で流すファイルを足す・外すときは、`scripts/test-browser.sh` の `SOLO_FILES`・`ci.yml` の matrix の `solo` の行・ruleset のチェック名を
  同時に直す（本数が食い違うと `make test-browser` が終了コード 2 で止まる）
- 2026-12-01（#2353）: `data-payload-tamper` の各側のファイルを場面の 2 つの組（base・delivery）に分け、組 delivery の 2 ファイルを
  `SOLO_FILES` の末尾に足した（7 本。`docs/testing.md` 5.574）。既存の `solo 1`〜`solo 5` の名前は変えていない（`solo 1`・`solo 2` は
  同じ側の組 base を流す）。追加したチェックは `browser test (Chromium, solo 6)`・`browser test (Chromium, solo 7)`（発行元は
  github-actions の 15368）。ruleset への登録は、このマージの後、main の run（46554089865）で 2 件とも成功してから 2026-12-01 に行った。
  必須チェックは 26 件から 28 件になった。strict は false、bypass は無しのまま、他の rule は変えていない。登録の後、`github-actions.md` の「必須チェック」のコマンドで
  2 件とも `integration_id` 15368 に束縛され、`unbound` が空（total 28）であることを確かめた
