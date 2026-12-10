---
paths:
  - ".github/workflows/**"
description: >
  GitHub Actions ワークフローを編集する際の方針。public リポジトリの runner 方針、Rust の toolchain（stable に追従）、必須チェックと
  集約ジョブ、発火条件・concurrency・paths の扱い、ジョブ追加チェックリスト、キャッシュ方針（保存は main のみ・
  キー設計・容量）、所要時間の計測方法と
  2026-10-11 時点の棚卸し結果を規定する。
---

# GitHub Actions 編集ルール

PR の待ち時間（PR の CI の最長経路）を最優先する（オーナー判断 2026-11-23・2026-11-30 改訂。組織の CI 方針
Fandhe-AI/actions#227 の「CI の待ち時間が開発速度を下げている」への対処）。フックとの役割分担は
`.claude/rules/git-hooks.md`、Makefile・scripts は `.claude/rules/makefile.md` を参照する。

- 最長経路のジョブは、必須チェックの context が増えても並列のジョブに分ける（同じ試験の列を分割して複数の runner で流す
  matrix と、分割の結果をまとめて照合する集約のジョブを含む）。並列のジョブが待ち時間を縮めない場面で無駄に走ることも許容する
- 待ち時間を縮めない変更では、従来どおりワークフロー数・ジョブ数・実行時間（課金分数）を増やさない。同じ検査の重複は消す
- 分けても検査を弱めない。分割の取りこぼし（どの分割にも入らない試験）が起きない構成にし、集約のジョブで確かめる。
  分けたジョブも `ci-complete` の `needs` と ruleset の必須チェックに入れ、`ci-complete` の skipped の許容は広げない
- PR では macOS・Windows のジョブを動かさない（2026-12-08 の利用者の決定「PR の CI は全 repo で ubuntu だけにし、ubuntu 以外は
  main への push ごとに実行する」。public repo で macOS の待ちによりマージできない PR が多数出たため）。`test-hooks-macos` は
  ジョブ単位の `if:` で PR では skipped にし、main への push でだけ動かす。PR で macOS 固有の検証が 0 になることは利用者が受容済み。
  main で落ちれば `main-red-notify.yml` が Issue にする。Windows の runner は不可欠なときだけ使う

## runner 方針

- 本リポジトリは **public**。runner は原則 GitHub-hosted（`ubuntu-latest`）を使う。軽量の job だけは、下の別枠の許可で `gha-light-public` を使える（組織方針: Fandhe-AI/actions の `docs/runner-policy.md`）
- OS 要件による例外: `ci.yml` の `test-hooks-macos` は macOS（BSD 系コマンド・bash 3.2 の挙動検証が目的）で `macos-latest` を使う（main への push でだけ動く）。`release.yml` の `build-pack-macos-arm64` も `macos-latest` を使う（Apple シリコン用の実行ファイルを作るのが目的。`uname -m` が `arm64` でなければ失敗する）
- 例外（組織承認済み。codex は 2026-08-07、antigravity は 2026-12-05、local LLM は 2026-12-06）: `ai-review.yml` が呼ぶ
  reusable workflow（`ai-review-multi.yml`）の review ジョブ（provider: codex・antigravity・local LLM）は、
  provider ごとの self-hosted の専用 runner（非 root・sudo なし・docker.sock なし・PAT なし・1 ランナー 1 provider。
  ラベルは provider 名、local LLM は `llm`）。fork PR は reusable workflow 側が fail-closed で拒否する前提で受容している。
  適用条件・例外が及ばない範囲は Fandhe-AI/actions の `ai-review/docs/runner-exception.md` に従い、ここへ書き写さない。
  provider 専用 runner の例外は review ジョブに閉じる。
- 別枠の限定的な許可（上の review ジョブの例外とは別で、その範囲を広げない）。light-public（ラベル `gha-light-public`。
  資格情報を持たない public 専用の軽量なセルフホストランナー）を、次の 2 つに限って使える。条件は Fandhe-AI/actions の
  `docs/runner-policy.md` §3（本 org の public リポジトリでの `gha-light-public`）に従い、ここへ書き写さない
  - AI レビューの `preflight`・`post_feedback`・集約の `ai-review-gate`（ユーザー承認済み 2026-12-09）: wrapper（`ai-review.yml`）に書く値は
    `post-feedback-runner`（preflight と post_feedback）と `gate-runner`（gate）の `ubuntu-latest` または `gha-light-public` だけで、
    `runs-on`・`runner`・`runner-label`・`runner-json` など他の runner 宣言は従来どおり GitHub ホステッドだけ
  - 軽量の job（ユーザー承認済み 2026-12-10）: `ci.yml` と `main-red-notify.yml` の、§3 の条件を満たす job は、`runs-on` を
    `${{ github.repository == 'Fandhe-AI/fandhe-workshop' && 'gha-light-public' || 'ubuntu-latest' }}` の式の形で書いてよい
    （fork・派生ではホステッドに落ち、fork の CI が待ち続けない。`gha-light-public` の直書き、`self-hosted`、
    `[self-hosted, gha-light-public]` のような配列、他の式は不可）。
    cargo・ブラウザ・docker・apt を使うビルドや試験の本体、配信・release・タグの付け替えを行う job は対象外。fork PR のコードは動かない
    （§3 の条件のとおり、PR の作成を `collaborators_only` にした repo に限る）。`scripts/check-fork-ci.sh` の A6 は本 repo の `ci.yml`（`--ci`）に限って
    この式の形（repo 名が本 repo・値が `gha-light-public` と `ubuntu-latest`）だけを許す（外部向けの雛形の `ci.yml`〔`--template-ci`〕・
    `deploy.yml`・`release.yml`・`clean-room.yml`・`mutations.yml` は従来どおり GitHub ホステッドの標準ラベルだけ）。
    検査は job が軽量かどうかを確かめない（人が §3 の条件に照らして見る）
- public リポジトリで self-hosted を新規に使わない（上の許可を除く。`self-hosted` ラベルなど他のセルフホストのラベルは不可）。
  fork PR 経由で任意コードが実行されるリスクがある。やむを得ない場合は fork PR の拒否を実装し、理由をワークフローのコメントに残す

## Rust の toolchain

- Rust の toolchain（rustc・cargo・clippy・rustfmt）は版を固定しない。`rust-toolchain.toml` の `channel = "stable"` で
  最新に追従する（2026-11-28・オーナー判断。Fandhe-AI/actions の `docs/runner-policy.md`「6. Rust の版」）。新しい stable で CI が失敗したら、そのときに直す
- GitHub-hosted runner には古い stable が入っていることがある。引数なしの `rustup toolchain install` は既存の stable を
  更新しないため、名前を指定した `rustup toolchain install stable` で更新してから使う
- 依存クレートの固定（`Cargo.lock`）、サードパーティ action の SHA 固定、その他の CLI ツールの版・SHA256 固定は従来どおり
- ビルド成果物をキャッシュするときは、キーに `rustc -vV` の `release`・`commit-hash` を入れる（「キャッシュ方針」）。
  stable の更新で版が変わるため、版を入れないと古い成果物に exact hit し続ける

## 必須チェック

- 2026-10-11 に ruleset `main-protection`（id 24879606）を適用した。対象は既定ブランチ、enforcement は active、
  bypass は無し。classic branch protection は使っていない。変更は `setup-repo-guards` スキルの手順に従う
- ruleset の内容: ブランチの削除と force push の禁止、PR 必須（承認数 0・レビュースレッドの解決必須・マージ方式は
  squash のみ）、必須チェック 25 件（下表）。`main` へ直接 push はできず、すべて PR を経由する
- 承認数を 0 にしているのは、人の承認者を置かない運用のため。レビューのゲートは ai-review の必須チェック
  （provider ごとの review は P0・P1 の指摘で失敗し、集約の `ai-review / ai-review-gate` が失敗する）と、レビュースレッドの解決必須で担保する

| 必須チェック | 発行元 App（`integration_id`） |
| --- | --- |
| `ci-complete` | github-actions（15368） |
| `changes (test-hooks macOS)` | github-actions（15368） |
| `make check (editorconfig-checker + shellcheck)` | github-actions（15368） |
| `hook script tests (ubuntu-latest)` | github-actions（15368） |
| `hook script tests (macos-latest)` | github-actions（15368） |
| `PR title (Conventional Commits)` | github-actions（15368） |
| `ai-review / ai-review-gate`（集約。provider ごとのチェックは必須に入れない） | github-actions（15368） |
| `rust lint (fmt + clippy + check-deps)` | github-actions（15368） |
| `rust build + test (--workspace)` | github-actions（15368） |
| `rust pack checks (check-*-pack)` | github-actions（15368） |
| `rust test (core)` | github-actions（15368） |
| `rust test (others)` | github-actions（15368） |
| `browser test (Chromium)` | github-actions（15368） |
| `browser test (Chromium, shard 1/4)` | github-actions（15368） |
| `browser test (Chromium, shard 2/4)` | github-actions（15368） |
| `browser test (Chromium, shard 3/4)` | github-actions（15368） |
| `browser test (Chromium, shard 4/4)` | github-actions（15368） |
| `browser test results (Chromium)` | github-actions（15368） |
| `browser test (Chromium, solo 1)` | github-actions（15368） |
| `browser test (Chromium, solo 2)` | github-actions（15368） |
| `browser test (Chromium, solo 3)` | github-actions（15368） |
| `browser test (Chromium, solo 4)` | github-actions（15368） |
| `browser test (Chromium, solo 5)` | github-actions（15368） |
| `browser test (Chromium, solo 6)` | github-actions（15368） |
| `browser test (Chromium, solo 7)` | github-actions（15368） |

- ジョブ名（`name:`）を変えると required check の参照が切れて pending のままマージ不能になる。名前を変える場合は ruleset 側も同時に更新する
- implement-issue-tree の自動マージ（`autoMerge: true`）を使うため、ruleset の必須チェックには PR HEAD に報告される
  全チェック（`ci.yml` の全ジョブ・ai-review の集約ジョブ `ai-review / ai-review-gate`）を、発行元 App の
  `integration_id` を束縛して登録する。自動マージの事前検証（G0）は、必須に無いチェックが HEAD に 1 件でもある場合と、
  必須のチェックが HEAD に報告されない場合の両方で辞退するため。`ci-complete` は全ジョブの結果を集約する必須チェックとして残す
- **ai-review の必須は集約ジョブ `ai-review / ai-review-gate`（integration_id 15368）1 本だけ**（オーナー決定 2026-12-06・12-07）。
  provider ごとの `ai-review / codex / *`・`ai-review / antigravity / *`・`ai-review / local-llm / *` は必須に入れない
  （provider の追加・削除は `Fandhe-AI/actions` 側の変更だけで起き、列挙すると追随のたびに ruleset の PUT が要るため。gate は codex・antigravity が通り、かつ local LLM が P0/P1 を出していないときに成功する。local LLM の判定は下の「除外の根拠」のとおり）。
  上の「全チェックを登録する」の例外はこの provider 別だけで、implement-issue-tree の args `coveredChecks` で
  「gate が代表するチェック」として宣言し G0 の判定から外す（Fandhe-AI/agent-cli-skills#1126）。それ以外のジョブを `coveredChecks` で外さない
  - autoMerge で実行するときの宣言: `"externalChecks": []` と `"coveredChecks": [{"gate": {"app": "github-actions", "context": "ai-review / ai-review-gate"}, "covers": ["ai-review / codex / *", "ai-review / antigravity / *", "ai-review / local-llm / *"]}]`
  - 除外が効く条件: gate が必須に App ID 束縛で載り、HEAD で success し、PR が `.github` を変えていないとき。どれかを満たさなければ従来どおり辞退する（fail-closed）。
    宣言の無い実行と、`coveredChecks` を持たない版の implement-issue-tree でも止まる（スキルは `update-external.yml` の「エージェントスキルを最新に更新」PR で入る）
  - 除外の根拠は人の判断: gate は codex・antigravity を `needs` で集約し、local LLM は `needs` に入れず、gate のステップが同じ run の local LLM の結果を最大 30 分待って読む。local LLM が最後まで完走して P0/P1 を出したときだけ gate を落とし、時間切れ・接続不可・未完了・失敗・取り消し・skipped・結果が読めない場合と、codex・antigravity の終了後 30 分以内に結果が出ない場合は「未実施」として通す（30 分を過ぎてから出た P0/P1 は止めない）。local LLM の個別チェックはそのため必須に入れず、`coveredChecks` で gate の代表として宣言する。
    gate の `needs` の中身は呼び出し先（`ai-review-multi.yml@latest`）の版で変わり G0 は検出できない。その変更は Fandhe-AI/actions 側のレビューと `multi-gate.test.mjs` で扱う
- 条件付きのジョブは、ワークフロー単位の `paths` や動的 matrix ではなく、ジョブ単位の `if:` で制御し、チェック自体は
  常に報告させる（不要時は skipped。例: `test-hooks-macos`）。matrix ジョブを `if:` でスキップするとチェック名の
  `${{ matrix.* }}` が展開されないため、静的な名前の別ジョブにする
- ジョブの追加・改名・削除は、`ci-complete` の `needs` と ruleset の必須チェックを同じタイミングで更新する。改名は
  マージ前に ruleset を新しい名前へ更新する（旧名のままだと「Expected」のままマージできない）
- `strict_required_status_checks_policy` は false にする（true だと 1 件マージするたびに他の open PR の base が古くなり、
  並列実行が収束しない）
- ruleset を API の PUT で更新すると、必須チェックの一覧が丸ごと置き換わり、`integration_id` の束縛が落ちることがある。
  GET した JSON の必須チェックだけを差し替えて送り、更新後に下記で未束縛が 0 件であることを確かめる

```bash
# 件数・strict・bypass・integration_id が未束縛の必須チェック（unbound は空配列であること）
gh api repos/Fandhe-AI/fandhe-workshop/rulesets/24879606 --jq '{
  enforcement, bypass: (.bypass_actors | length),
  strict: ([.rules[] | select(.type=="required_status_checks") | .parameters.strict_required_status_checks_policy] | first),
  total: ([.rules[] | select(.type=="required_status_checks") | .parameters.required_status_checks[]] | length),
  unbound: [.rules[] | select(.type=="required_status_checks") | .parameters.required_status_checks[] | select(.integration_id == null) | .context]
}'
```

### TASK-33 で追加したチェック（2026-10-14 に ruleset へ反映済み）

`ci.yml` に追加した `rust-lint`・`rust-test` の 2 件（上の表の `rust ...`）を、2026-10-14 に必須チェックへ加えた。
必須チェックは 10 件から 12 件になった。strict は false、bypass は無しのまま、他の rule は変えていない。

- `deploy.yml` の `deploy` は `workflow_dispatch` だけで動き、PR に報告されないため、必須に入れない
- `release.yml` の `build-pack-macos-arm64`（TASK-415）も同じ理由で必須に入れない。ruleset の変更は要らない
- `clean-room.yml` の `clean-room`（#2040）も PR に報告されないため必須に入れない。ruleset の変更は要らない
- `mutations.yml` の `mutations`（crate ごとの matrix）も PR に報告されないため必須に入れない。ruleset の変更は要らない
- `main-red-notify.yml` の `notify`（main の CI の赤の通知）も、`workflow_run` で既定ブランチの commit にだけ報告され
  PR の HEAD に報告されないため必須に入れない。ruleset の変更は要らない
- 反映は、ジョブを追加した変更のマージ直後に行った。マージ前に追加すると、古い `ci.yml` を持つ他の open PR で
  新しいチェックが「Expected」のまま残りマージできなくなるため。今後ジョブを追加するときも同じ順序で行う

### TASK-79 で追加したチェック（2026-10-18 に ruleset へ反映済み）

`ci.yml` に `browser-test`（チェック名 `browser test (Chromium)`、発行元は github-actions の 15368）を追加した。
`make test-browser` を同梱の Chromium で流し、1 本でも失敗すれば `ci-complete` ごと失敗する。ruleset の
必須チェックへの追加は、この変更（#1577）のマージ直後の 2026-10-18 に行った（上の TASK-33 と同じ順序の理由）。
必須チェックは 12 件から 13 件になった。strict は false、bypass は無しのまま、他の rule は変えていない。

- 2/2（#434）で、観察の記録の試験 `tools/browser/safety-observe.test.mjs` を `make test-browser` の列に加えた。ジョブ・
  チェック名・`ci-complete` の `needs`・ruleset は変えていない（新たな承認も不要）
- 手順: GET した JSON の必須チェックに `browser test (Chromium)`（`integration_id` 15368）を足して PUT し、
  上記のコマンドで `unbound` が空（total 13）であることを確かめた

### ブラウザ試験の分割で追加したチェック（2026-11-30 に ruleset へ反映済み）

`browser-test` の試験の本体（`make test-browser`）を、PR の最長経路を縮めるため `browser-test-shard`（matrix 4 本）に分け、
結果をまとめる `browser-test-results` を足した（2026-11-30。冒頭の方針）。`browser test (Chromium)` の名前は変えず、
choice-journey・`make test-build-web`・L2・WASM・初回表示の step を受け持つ。追加するチェック（発行元は github-actions の 15368）:

- `browser test (Chromium, shard 1/4)`・`browser test (Chromium, shard 2/4)`・`browser test (Chromium, shard 3/4)`・
  `browser test (Chromium, shard 4/4)`（`name:` は当時 `browser test (Chromium, shard ${{ matrix.shard }}/${{ strategy.job-total }})`。
  単独の本を足した後は `browser test (Chromium, ${{ matrix.label }})` で、名前は matrix の `include` の `label` に固定で書く。
  下の「ブラウザ試験の単独の本で追加するチェック」）
- `browser test results (Chromium)`

- 3 つとも `ci-complete` の `needs` に入れた。jq の skipped の許容は広げていない（どれも skipped を許容しない）
- ruleset への登録は、上の TASK-33 と同じ順序の理由で、この変更（#2334）のマージの直後の 2026-11-30 に行った。必須チェックは
  13 件から 18 件になった。strict は false、bypass は無しのまま、他の rule は変えていない
- 登録の後、上記のコマンドで 5 件とも `integration_id` 15368 に束縛され、`unbound` が空（total 18）であることを確かめた
- 本数を変えるときは、`scripts/test-browser.sh` の `BROWSER_SHARDS`・`ci.yml` の matrix の `include` の行・ruleset のチェック名を
  同時に直す（本数が食い違うと `make test-browser` が終了コード 2 で止まり、`browser-test-results` が欠けを拾う）

### 教材の関門の分離で追加したチェック（2026-11-30 に ruleset へ反映済み）

`rust-test` の `make test` の後に続けて流していた教材の関門（`make check-third-pack`・`make check-second-pack`・
`make check-second-pack-repro` と各回帰テスト）を、PR の最長経路を縮めるため別ジョブ `rust-pack-checks` に分けた（2026-11-30。
冒頭の方針）。分ける前の `rust-test` は 735〜1,116 秒で、うちこの 3 step が 181〜285 秒（PR と main の run 8 本）。
`rust build + test (--workspace)` の名前は変えず、`make test` と件数の照合を受け持つ。追加するチェック（発行元は github-actions の 15368）:

- `rust pack checks (check-*-pack)`

- `ci-complete` の `needs` に入れた。jq の skipped の許容は広げていない（skipped を許容しない）
- PR の差分による省略（`scripts/ci-changes.sh` の `run`）は使わない。分ける前と同じく、どの step も省かない
- ruleset への登録は、上の TASK-33 と同じ順序の理由で、この変更（#2347）のマージの後、main の run で成功してから 2026-11-30 に
  行った。必須チェックは 18 件から 19 件になった。strict は false、bypass は無しのまま、他の rule は変えていない
- 登録の後、上記のコマンドで `integration_id` 15368 に束縛され、`unbound` が空（total 19）であることを確かめた

### Rust の試験の分割で追加したチェック（2026-11-30 に ruleset へ反映済み）

`rust-test` の試験の本体（`make test`）を、PR の最長経路を縮めるため `rust-test-part`（matrix 2 本）に分け、`rust-test` を
結果をまとめるジョブにした（2026-11-30。冒頭の方針）。分ける前の `make test` は 526〜812 秒で、試験の実行の約 7 割が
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
- `rust-test-part` を `ci-complete` の `needs` に入れた。ruleset への登録は、上の TASK-33 と同じ順序の理由で、この変更（#2348）のマージの
  後、main の run で 2 本とも成功してから 2026-11-30 に行った。必須チェックは 19 件から 21 件になった。strict は false、bypass は
  無しのまま、他の rule は変えていない
- 登録の後、上記のコマンドで 2 件とも `integration_id` 15368 に束縛され、`unbound` が空（total 21）であることを確かめた
- 組を足す・改名するときは、`scripts/test.sh` の `RUST_TEST_PARTS`・`ci.yml` の matrix・ruleset のチェック名を同時に直す
  （食い違うと `rust-test` のまとめが組の欠け・不明な組で失敗する）

### ブラウザ試験の単独の本で追加したチェック（2026-11-30 に ruleset へ反映済み）

`browser-test-shard` の分割の 4 本は、割り当てを直した後も 611〜763 秒（PR と main の run 7 本。2026-11-30）で、PR の最長経路だった。
長い本は、中の試験が直列で 1 ファイルが数百秒かかる重いファイル（`data-payload-tamper-csp`・`-nocsp` 456〜502 秒、`structure-xss`
417〜427 秒、`practice-data-xss` 299〜307 秒。ファイルの秒は run 4 本）が実時間の下限を決めていた。そこで、この 4 ファイルを
分割から外し、同じ `browser-test-shard` の matrix に 1 ファイルずつ単独で流す本を足した（2026-11-30。冒頭の方針。`docs/testing.md` 5.573）。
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
- ruleset への登録は、上の TASK-33 と同じ順序の理由で、この変更（#2351）のマージの後、main の run（46442769613）で 5 件とも成功してから
  2026-11-30 に行った。必須チェックは 21 件から 26 件になった。strict は false、bypass は無しのまま、他の rule は変えていない
- 登録の後、上記のコマンドで 5 件とも `integration_id` 15368 に束縛され、`unbound` が空（total 26）であることを確かめた
- 分けた後の実測（2026-11-30）: PR の run 46440653470 は `ci-complete` まで run の作成から 646 秒（分割の本 493〜626 秒・単独の本
  212〜622 秒）、main の run 46442769613 は 631 秒（分割の本 487〜578 秒・単独の本 155〜613 秒）。分ける前は PR 745〜803 秒・main 776〜830 秒
  （run 7 本）。単独の本の `ops-limit` の 19,990 件のマウントまでは 565・571ms（PR の run）
- 単独で流すファイルを足す・外すときは、`scripts/test-browser.sh` の `SOLO_FILES`・`ci.yml` の matrix の `solo` の行・ruleset のチェック名を
  同時に直す（本数が食い違うと `make test-browser` が終了コード 2 で止まる）
- 2026-12-01（#2353）: `data-payload-tamper` の各側のファイルを場面の 2 つの組（base・delivery）に分け、組 delivery の 2 ファイルを
  `SOLO_FILES` の末尾に足した（7 本。`docs/testing.md` 5.574）。既存の `solo 1`〜`solo 5` の名前は変えていない（`solo 1`・`solo 2` は
  同じ側の組 base を流す）。追加したチェックは `browser test (Chromium, solo 6)`・`browser test (Chromium, solo 7)`（発行元は
  github-actions の 15368）。ruleset への登録は、このマージの後、main の run（46554089865）で 2 件とも成功してから 2026-12-01 に行った。
  必須チェックは 26 件から 28 件になった。strict は false、bypass は無しのまま、他の rule は変えていない。登録の後、上記のコマンドで
  2 件とも `integration_id` 15368 に束縛され、`unbound` が空（total 28）であることを確かめた

## リポジトリ設定（2026-10-11 適用）

ワークフローの書き方に影響する設定。変更は `setup-repo-guards` スキルの手順に従う。

- `GITHUB_TOKEN` の既定権限は read。ワークフローはトップレベルで `permissions:` を明示し、書き込みが要るジョブだけ
  ジョブ単位で付与する（明示が無いワークフローは、書き込みが必要な処理で失敗する）
- Actions による PR の作成・承認は許可している（`update-external.yml` の日次の同期 PR のため）
- マージ方式は squash のみ。squash のコミット件名は PR タイトル、本文は PR 本文になる。マージ後のブランチは自動で削除される
- secret scanning と push protection、Dependabot の alerts と自動修正 PR、private vulnerability reporting が有効
- wiki と projects は無効

## 発火条件

- `ci.yml`: `pull_request`（`branches: [main]`。main へ向けた PR だけ）と `push`（`main` のみ）。`pull_request` を main 向けに限るのは、試験の本体を省いた PR の check-run が head commit に付き、main 以外へ向けた PR の結果が同じ commit の main 向けの必須チェックを満たさないようにするため。main へ付け替えた PR は `edited` のため CI が起動しない（push か close / reopen で起動する）。`types` に `edited` を足さない。push を全ブランチにしない（PR との二重実行になる）。`ci.yml` は secret を参照しない（`scripts/check-workflow-secrets.sh` が `check` ジョブで強制する）
- 例外: `deploy.yml` は `workflow_dispatch` だけで動く。配信は secret・書き込み権限・`environment` を要するため、PR の起点を持たない別ワークフローに置く（ジョブ追加チェックリストの「新しいワークフローを作らない」の例外）。`pull_request`・`pull_request_target`・`push` を足さない。トップレベルとジョブの `permissions` は `{}` から始め、必要な権限だけをジョブ単位で付ける
- 例外: `release.yml`（TASK-415。`fandhe-pack` の実行ファイルのビルドと配布）も `workflow_dispatch` だけで動く。PR に報告されず、macOS の runner の費用を PR のたびに払わないため、`ci.yml` に置かない。トップレベルの `permissions` は `{}`、ジョブは `contents: read` だけ。Release はワークフローで作らず、成果物は workflow artifact として残す。ユーザーが公開前の確認の承認の後に手で draft の Release を作る（`docs/publish-checks.md`）。書き込み権限のジョブは足さない。`uses` は `actions` の所有者の 40 桁 SHA 固定だけにする
- 例外: `clean-room.yml`（#2040。`make clean-room` の定期実行）は `schedule`（週 1 回）と `workflow_dispatch` だけで動く。docker と通信が要り所要時間も長いため、PR の必須チェックにしない。`workflow_dispatch` に `inputs` を置かず、`pull_request`・`pull_request_target`・`push` を足さない。トップレベルの `permissions` は `{}`、ジョブは `contents: read` だけで、secret を参照しない。`uses` は `actions` の所有者の 40 桁 SHA 固定だけにする。`schedule` と `workflow_dispatch` は既定ブランチにあるときだけ動き、public repo で 60 日間活動が無いと `schedule` は無効になる
- 例外: `mutations.yml`（`make check-mutations` と同じ `scripts/check-mutations.sh` の定期実行）も `schedule`（週 1 回。土曜 17:37 UTC）と `workflow_dispatch` だけで動く。1 件ごとに試験を複数回コンパイルして流すため遅く、PR の必須チェックにしない。`clean-room.yml` と同じく、`workflow_dispatch` に `inputs` を置かず、`pull_request`・`pull_request_target`・`push` を足さない。トップレベルの `permissions` は `{}`、ジョブは `contents: read` だけで、secret を参照しない。全ジョブに `if: github.repository == 'Fandhe-AI/fandhe-workshop'` を付けて fork では動かさない。`make check-fork-ci` の C6 がこれらの規則を機械で検査する
- 例外: `main-red-notify.yml`（main の CI が赤になったら Issue で知らせ、緑に戻ったら close する。Fandhe-AI/actions の `main-red-issue`）は `workflow_run`（`ci.yml` の `CI` の `completed`・`branches: [main]`）だけで動く。action が `workflow_run` の起点を前提とし、`ci.yml` は `Fandhe-AI/*` の参照とトップレベル・ジョブの書き込み権限を持てない（`check-fork-ci` の B3・C1）。`ci.yml` のジョブは PR の HEAD に skipped として報告されて必須チェックと `ci-complete` の skipped の許容が増え、取り消された run の結果も見届けられないため、`ci.yml` のジョブにしない。トップレベルの `permissions` は `{}`、ジョブは `actions: read`・`contents: read`・`issues: write` だけで、checkout をせず secret を参照しない。`concurrency` は付けない（完了通知を取りこぼすため）。監視する workflow の ID をジョブの `if` と `workflow-id` の両方に固定で書き、`ci.yml` の `name:` を変えたら `workflows` と `workflow-name` も同時に直す。`if` に `github.repository == 'Fandhe-AI/fandhe-workshop'` を付けて fork では動かさない（`check-fork-ci` の検査の対象外で、`if` だけで守る）。`uses` は `Fandhe-AI/actions/main-red-issue@latest`（自組織の `@latest`）
- 配信のジョブ（`deploy.yml`）と `release.yml`・`clean-room.yml`・`mutations.yml` の全ジョブは fork では動かさない。全ジョブに `if: github.repository == 'Fandhe-AI/fandhe-workshop'` を付け、`ci.yml` が secret・private な依存・submodule の取得に依存しないことと合わせて、`make check-fork-ci` が `check` ジョブで検査する（`release.yml` は C4、`clean-room.yml` は C5、`mutations.yml` は C6（どちらも発火の起点が `schedule` と `workflow_dispatch` のちょうど 2 つで、secret の参照が 0 件であることも見る）。パーサで復号した値で判定する。検査の限界は `scripts/check-fork-ci.sh` の冒頭と README の「fork の CI」）。教材 repo の版の固定（`ENGINE_REV` の正準の形）は、同じスクリプトの D（`--pack-workflow`・`--engine-rev` の指定時のみ）が見る
- `concurrency` の `cancel-in-progress` を true にしてよいのは、次の 1 つの起点の古い実行だけ。置き換えてよい実行だけが
  同じ `group` に入るように分ける
  - PR（`pull_request`）: 同じ PR の古い実行を止める。`group` は PR 単位（workflow + ref、または workflow + PR 番号の `pr-<番号>`）
  - 2026-11-28 から 2026-12-08 までは、`ci.yml` の `main` への `push` の実行も、後から来た `main` への `push` の実行で取り消してよい例外があった
    （オーナー判断 2026-11-28（組織の CI 方針 Fandhe-AI/actions#227））。2026-12-08 に終わった（利用者の決定。`test-hooks-macos` を
    `main` への push でだけ流すため、実行中の実行を取り消すとその commit の macOS の結果が残らない）。今は `main` への `push` の実行を取り消さず、
    実行中の 1 本 + 待ちの最新の 1 本にする（待ちの実行は後から来た実行に置き換えられる）
  - 上の 1 つ以外では `cancel-in-progress` を true にしない。`ci.yml` のそれ以外の実行は `run_id` で分け（`run-<run_id>` の形も可）、
    待機中の実行が置き換えられないようにする。`deploy.yml`・`release.yml`・`clean-room.yml`・`mutations.yml`・
    `update-external.yml` の実行と、`schedule`・`workflow_dispatch`・タグの push の実行は取り消さない
  - `ci.yml` は次の式にする（`group: ci-${{ github.workflow }}-${{ github.event_name == 'pull_request' && format('pr-{0}', github.event.pull_request.number) || github.event_name == 'push' && github.ref || format('run-{0}', github.run_id) }}`・
    `cancel-in-progress: ${{ github.event_name == 'pull_request' }}`）。
    `group` は PR では ref・それ以外は `run_id` の式も、この条件の内側にある
  - 条件を外れるもの（`main` の実行の取り消し、`main` 以外への push・`schedule`・
    `workflow_dispatch` の実行の取り消し、`main` への `push` の実行を PR や他の起点と同じ `group` に入れることなど）は従来どおり指摘する
- 必須チェックを含む workflow に workflow 単位の `paths` / `paths-ignore` を付けない
  （未実行の必須チェックが pending のままマージ不能になる）。変更検知はジョブ内で行い、対象のジョブをジョブ単位の
  `if:` でスキップして、`ci-complete` で skipped を許容する（例: `test-hooks-macos` の `if:` は `pull_request` で skip し、
  `ci-complete` は `pull_request` のときだけ許容する。2026-12-08 から。それまでは `changes` ジョブの出力 `test-hooks-os` で判定していた）
- PR の差分による試験の本体の省略は step 単位で行い、ジョブ単位の `if:`・`needs` は使わない（ジョブは success で終わり、
  チェックは必ず報告される。`ci-complete` の skipped の許容は広げない）。`rust-test-part`・`rust-test`・`browser-test-shard`・`browser-test-results` の step「Detect changed
  paths」が `scripts/ci-changes.sh` を呼び、出力 `run` が `false` のとき（`pull_request` で、変更が `SKIP_PATHS` だけ）に、
  `make test`・`make test-browser` とその出力を読む step（件数の照合・所要時間の集計・分割の結果の保存とまとめ）だけを `if: steps.paths.outputs.run != 'false'`
  で省く（`== 'true'` にしない。出力が欠けたときに省く側へ倒れるため）。`SKIP_PATHS` は試験が一切読まないパスだけ
  （`.agents/`・`.claude/`〔`hooks/` と `settings*.json` を除く〕・`skills-lock.json`・ルートの `CLAUDE.md`・`AGENTS.md`）で、
  `docs/`・`README.md` は試験が読むため入れない。main への push・判定不能・symlink や submodule の変更は常に全体を流す。HEAD が PR の merge commit であること（`github.sha` と一致・親が 2 つ・第 2 親が `github.event.pull_request.head.sha`）を確かめ、外れたら判定不能として全体を流す（PR の head だと最後の 1 commit の差分しか見ないため）。ジョブ単位の `if:` にしないのは、`ci-complete` の skipped の許容を広げないため（`AGENTS.md` 観点 1 の `ci-complete` の弱体化は P0）。
  ツールの導入・関門（教材の check-*-pack・配信物の検査・WASM の大きさ・版上げの guard）・セキュリティの検査は省かない。
  判定の回帰テストは `make test-ci-changes`（`check` ジョブ）。弱める変更の扱いは `AGENTS.md` の観点 1「検査・ゲートの無効化」
- draft PR をスキップする場合は `types` に `ready_for_review` を含める
- `schedule` は必要最小限の頻度にする（`update-external.yml` は日次 1 回、`clean-room.yml` は週 1 回、`mutations.yml` は週 1 回）

## ジョブ追加チェックリスト

- [ ] 新しいワークフローを作らず、既存ワークフローへのジョブ追加を優先する
- [ ] `ci-complete` の `needs` と ruleset の必須チェックに追加した（`needs` から漏れると未検査のままマージ可能になり、
      ruleset から漏れると自動マージが辞退する）。skipped を許容する場合は jq の条件も更新する
- [ ] 実処理は `make <target>` / `scripts/*.sh` を呼ぶ（CI 独自にロジックを書かない）
- [ ] lefthook と同じ検査を同じ範囲で重複させない（`git-hooks.md`）
- [ ] 不要な `needs` を作らない（独立ジョブは並列に走らせる）。逆にセットアップ時間が支配的な小ジョブは統合する。
      ただし、並列に分けたジョブの結果をまとめて照合する集約のジョブは、分けたジョブと統合しない（冒頭の方針）
- [ ] `actions/checkout` は `persist-credentials: false`、深さは必要最小限（既定の 1。差分が要る場合のみ 2）
- [ ] ツール導入はバージョン固定 + SHA256 検証（`ci.yml` の `check` ジョブの方式）。Rust の toolchain（rustc・cargo・
      clippy・rustfmt）はこの固定の対象外で、`rust-toolchain.toml` の `channel = "stable"` で最新に追従する（下の「Rust の
      toolchain」）
- [ ] キャッシュを使う場合は「キャッシュ方針」に従う（効果を実測し、保存は main への push のみ。`setup-*` 系 action の
      一体型キャッシュは PR でも保存するため使わない。確認結果はキャッシュの step の直前（再利用ワークフローなら
      `uses:` の直前）のコメントに書く。
      レビューの判定の正本は `AGENTS.md` の観点 2 の「CI」）
- [ ] サードパーティ action は既存と同じピン止め方式（コミット SHA + バージョンコメント）。自組織の reusable workflow は `@latest`
- [ ] macOS・Windows の runner は PR では実行せず、main への push でだけ実行する（`test-hooks-macos` のジョブ単位の
      `if:` を参照。チェック自体は skipped として常に報告させ、`ci-complete` で `pull_request` のときだけ許容する）
- [ ] `timeout-minutes` を設定した
- [ ] `actionlint` を通した

## キャッシュ方針

現状（2026-10-12）: GitHub Actions のキャッシュは使っていない。`ci.yml` の `rust-lint`・`rust-test` もキャッシュなしで
導入した。「入れる前に効果を測る」を満たすため、まずキャッシュなしの所要時間・依存のダウンロード件数・ビルド件数を
計測する。キャッシュは、足す前後の復元秒数・ダウンロード件数・再ビルド数を比べて効果を確認できた後に、別の変更で
追加する（`Swatinem/rust-cache` を使う場合は下記の保存条件とキーの設計に従う）。

### 前提（容量と課金）

- リポジトリあたりの上限は 10GB（Org 設定も 10GB）。超えると最終アクセスの古い順に追い出され、7 日間アクセスの無い
  キャッシュは削除される
- Org の Actions 予算は $0（超過時は停止）のため、10GB を超える上限は使えない。上げると 10GB を超えた時点で
  キャッシュが読み取り専用になる。上限・予算の変更はユーザー判断

### 入れる前に効果を測る

- 本リポは GitHub-hosted runner で毎回まっさらな VM から始まるため、キャッシュが効く余地はある。ただし現状の
  各ジョブの実処理は 5〜15 秒で、復元にかかる時間の方が長くなり得る。足す前後でジョブログの復元秒数・依存の
  ダウンロード件数・再ビルド数を比べ、キャッシュなしとキャッシュが当たったとき（復元の時間を含む）のジョブの
  所要時間を同じ条件で比べて、効果を確かめてから入れる。件数が減っても、所要時間が延びれば効果は無い
- self-hosted runner ではツールチェーンや pnpm store・`CARGO_TARGET_DIR` 等がジョブをまたいで残り、キャッシュが
  無意味になることがある（他リポの実例: ある Node の repo は pnpm キャッシュの復元に 1 ジョブ平均 75 秒かけていたが
  `downloaded 0` で効果ゼロだったため撤去。ある Rust の repo は `Swatinem/rust-cache` が `./target` を保存対象にしていたが
  runner の `CARGO_TARGET_DIR` が別の場所で registry しか保存されておらず、後処理が共有 `CARGO_HOME` の crate を
  消していたため撤去）。runner の種類を変えるときも測り直す

### 保存は main への push だけ

- PR から保存したキャッシュは `refs/pull/<N>/merge` スコープに入り、その PR からしか読めないのに上限を共有して
  main のキャッシュを追い出す
- `actions/cache` は `actions/cache/restore`（全イベント）と `actions/cache/save` に分け、save には
  `if: github.event_name == 'push' && github.ref == 'refs/heads/main' && steps.<id>.outputs.cache-hit != 'true'` を付け、
  `key: ${{ steps.<id>.outputs.cache-primary-key }}` で保存する（`<id>` は restore ステップの `id`）
- `actions/setup-node` の `cache: pnpm` など、`setup-*` 系 action の一体型キャッシュは PR でも保存する。使うなら
  保存を main に限れる restore / save の分離に置き換える
- Rust を追加する場合: `Swatinem/rust-cache` なら `save-if: ${{ github.event_name == 'push' && github.ref == 'refs/heads/main' }}`
  を渡す。Fandhe-AI/actions の `rust-base-ci.yml` を `cache: true` で呼ぶなら
  `cache-save: ${{ github.event_name == 'push' && github.ref == 'refs/heads/main' }}` も渡す（共通側の `cache-save` の
  既定は true で、PR からも保存する）。どちらも `github.ref` だけの式は main 上の `schedule`・`workflow_dispatch`
  でも保存するため、`github.event_name` も判定する

### キーの設計

- キーは中身のハッシュ（lockfile 等）にする。`github.sha`・`github.run_id` など毎回変わる値は入れない。入れる場合は
  `restore-keys` の前方一致で直近を拾う設計にし、保存は main に限る
- `hashFiles('**/pnpm-lock.yaml')` `hashFiles('**/Cargo.lock')` のような再帰 glob は使わず、ルートの lockfile
  （ビルド対象に本当に入るものだけ）を指定する。本リポにも `.agents/skills/make/samples/projects/` 配下にスキルの
  サンプル（`Cargo.lock` 3 件・`pnpm-lock.yaml` 2 件）があり、再帰 glob はこれを拾う。依存が変わらないのにスキル
  更新でキーが変わり全キャッシュを作り直す事故が fandhe-browser・fandhe-frontend・fandhe-db・fandhe-container・
  template-frontend-react_router で起きた
- ビルド成果物（Rust の `target/` 等）をキャッシュするなら、キーにツールチェーンの版（Rust なら `rustc -vV` の
  `release`・`commit-hash`）を入れる。入れないと toolchain 更新後も古い成果物に exact hit し続け、exact hit では
  再保存されないため依存を毎回全再ビルドする（fandhe-db で依存 135 crate を毎回再ビルドしていた）
- `restore-keys` で前方一致を許し、キーが変わっても cold にならないようにする
- キーが捕捉しない変更で保存内容が変わるときは、キーの版セグメント（`-v2-` 等）を上げる。`restore-keys` の版も同時に
  上げ、版セグメントが無ければ追加する。対象はルートの `Cargo.toml` の `[profile]`、`RUSTFLAGS`・`CARGO_PROFILE_*` 等の
  env、`.cargo/config.toml`、ビルドコマンド・フラグなど（Rust の具体例は `.claude/rules/rust-build-profile.md`）。上げないと
  ツールチェーンの版と同じく古い成果物に exact hit し続ける。キーが `Cargo.toml` を含んで変わる場合も、`restore-keys` で
  旧世代を部分復元すると新旧の依存成果物が混ざった大きな初回保存になるため、版を上げて旧世代を拾わないようにする
- `Swatinem/rust-cache` はキーに `CARGO`・`RUST` 等で始まる env（action を実行した時点の値）・`.cargo/config.toml`・
  `rust-toolchain(.toml)`・**workspace メンバーの** `Cargo.toml` を含める（上流 `src/config.ts` は `cargo metadata --no-deps`
  の packages の manifest だけをハッシュする）。ルートが仮想 manifest（`[package]` なし）だとルートの `Cargo.toml` は
  ハッシュされず、ルートの `[profile]` の変更はキーに入らない。これや、後続のステップで設定する env・ビルドコマンドの
  フラグを変えたときは、`prefix-key` の版（既定 `v0-rust`）を上げる（fandhe-edge-model #530）
- Fandhe-AI/actions の `rust-base-ci.yml` を `cache: true` で呼ぶ場合、clippy・test のキーは
  `<cache-key-prefix>-<OS>-{clippy,test}-v4-<rustc の版>-<Cargo.lock のハッシュ>`（`cache-key-prefix` の既定は `rust-base-ci`）で、
  版セグメントは呼び出し側から変えられない（`cache-key-prefix` を変えると deny ジョブを含む全キャッシュが cold になる）。
  キーに入らない変更をしたら、**マージ後に** main スコープの `<prefix>-<OS>-{clippy,test}-v4-*` を削除する。
  マージ前に消すと、その間の main への push が旧設定の内容を同じキーで保存し直す

    ```bash
    # clippy・test それぞれ、OS（runner.os: Linux 等）ごとに一覧して id で消す
    gh cache list -R Fandhe-AI/fandhe-workshop -L 100 --ref refs/heads/main --key <prefix>-Linux-clippy-v4- --json id,key
    gh cache delete -R Fandhe-AI/fandhe-workshop <id>
    ```

### サイズを抑える

- 1 世代の合計が 10GB に余裕をもって収まるようにする。キャッシュの種類を増やすときは 1 件のサイズ × 種類 × OS
  （本リポの `test-hooks`・`test-hooks-macos` のような ubuntu / macOS の組）を見積もる
- ビルド成果物は保存前に自リポの成果物を除くなど必要な分だけに絞る（Rust なら workspace メンバーの成果物の prune、
  `CARGO_INCREMENTAL=0`、CI 限定の `CARGO_PROFILE_DEV_DEBUG=line-tables-only` 等）
- 上限に達しても、毎回読まれる main の最新キャッシュは最後まで残る（LRU）。キーの切り替えで古い世代が追い出されても
  新しい世代が保存済みならミスにならない。この状態を保てていれば上限を上げる必要はない

### 計測

```bash
gh api repos/Fandhe-AI/fandhe-workshop/actions/cache/usage                      # 件数・合計サイズ
gh cache list -R Fandhe-AI/fandhe-workshop -L 100                                # key・サイズ・最終アクセス
gh cache list -R Fandhe-AI/fandhe-workshop -L 100 --json id,key,ref,sizeInBytes  # ref（main か PR か）
```

- ジョブログの `Cache restored from key:`（primary key と一致なら exact、それ以外は partial）・`Cache not found`・
  `Cache saved with key:` で hit / miss と保存を確かめる
- 不要なキャッシュは `gh cache delete <id>` で消せるが、共有状態なので対象（key・ref）を確認してから消す

### PR のチェックリスト

ワークフローにキャッシュを追加・変更する PR では、次を確認したことをキャッシュの step の直前（再利用ワークフローなら
呼び出すジョブの `uses:` の直前）のコメントに書く（PR 本文は ai-review から読めない。レビューの判定の正本は `AGENTS.md` の観点 2 の「CI」）。

- [ ] 効果を実測した（復元秒数・依存のダウンロード件数・再ビルド数と、キャッシュなし・当たったとき（復元の時間を
  含む）のジョブの所要時間の比較。効果が無ければ入れない・残さない）
- [ ] 保存は main への push に限っている
- [ ] キーはルートの lockfile のハッシュで、成果物を含むならツールチェーンの版を含み、`restore-keys` がある
- [ ] 1 世代の合計サイズを見積もり、10GB に余裕をもって収まる

## 計測方法

```bash
gh run list --workflow ci.yml --limit 30 --json databaseId,conclusion,createdAt,updatedAt,event
gh run view <run-id> --json jobs --jq '.jobs[]|[.name,.conclusion,.startedAt,.completedAt]|@tsv'
```

ブラウザ試験の試験ファイルごとの所要時間は、`browser-test-shard` の各本の run のログの step「Summarize browser test durations per file」で読める（`node tools/browser-durations.mjs <junit.xml> --top N`。junit は `FANDHE_TEST_JUNIT_OUT` で書く。#2037）。timeout は所要時間の 1.5 倍以上にする。

## 棚卸し結果（2026-10-11。ci.yml の rust-lint・rust-test・browser-test と clean-room.yml は 2026-11-04 に更新）

| ワークフロー | ジョブ | 実測（直近の実行） |
| --- | --- | --- |
| `ci.yml` | check・test-hooks（ubuntu / macOS）・pr-title・ci-complete | wall-clock 約 2〜3 分。各ジョブの実処理は 5〜15 秒で、大半は macOS ランナーの起動待ち（約 2 分） |
| `ci.yml` | rust-lint・rust-test | rust-lint 約 3 分（192 秒）、rust-test 約 17 分（1,002 秒）（main の run 41831522092・2026-11-04）。rust-test のうち `make test` は 642 秒、`make check-second-pack` は 271 秒、2026-11-04 に足した `check-second-pack-repro` と回帰テストは合わせて 3 秒（PR の run 41825483180）。2026-11-30 の run 8 本は 735〜1,116 秒（`make test` 526〜812 秒・教材の関門の 3 step 181〜285 秒）で、教材の関門を `rust-pack-checks` に分け、`make test` を `rust-test-part` の 2 本に分けた（上の「教材の関門の分離で追加したチェック」「Rust の試験の分割で追加したチェック」）。分けた後の実測は `rust test (core)` 303〜546 秒・`rust test (others)` 196〜315 秒・まとめの rust-test 6〜10 秒（PR と main の run 5 本）、`rust-pack-checks` 202〜311 秒（run 7 本。2026-11-30） |
| `ci.yml` | browser-test | 約 40 分（2,393 秒。main の run 41831522092・2026-11-04）。うち `make test-browser` が 2,118 秒、`make test-l2-run` が 135 秒、2026-11-04 に足した `check-generic-words` と回帰テストは合わせて 11 秒（PR の run 41825483180）。直近 10 run は 2,175〜2,432 秒。timeout は 90 分（#2037。最大 2,432 秒に対する余裕は約 122%）。変えた後の main の run は 2,205 秒（41891141515）と 2,431 秒（41908143064） |
| `ai-review.yml` | codex の preflight・review・post_feedback | 約 1〜2 分 |
| `clean-room.yml` | clean-room（まっさらなコンテナの試験） | 約 22 分（1,336 秒。main の手動実行の run 41908467901・2026-11-04）。うち cargo の `[default]` が 610 秒、`[workspace]` が 678 秒、`[pack]` は 1 秒未満。timeout は 60 分（余裕は約 169%）。初回の run 41891672614（1,222 秒）は、無視してよい試験の一覧が古く失敗した（#2045 で修正） |
| `mutations.yml` | mutations（crate ごとの変異注入の検査。core・contract・pack・web の 4 つの matrix） | 実績なし（未計測）。timeout は 300 分 |
| `update-external.yml` | 日次の外部ソース追従（reusable） | 実績なし（未計測） |
| `main-red-notify.yml` | notify（main の CI の赤の通知。2026-11-28 追加） | 実績なし（未計測）。timeout は 5 分 |

施策: macOS のフック回帰テスト（`test-hooks-macos`）は PR では実行せず、main への push でだけ実行する（2026-12-08 の利用者の決定。PR では skipped として報告。それまではフック関連の変更時のみ実行していた）。`ci.yml` の `main` への push の実行は取り消さない（2026-11-28 から 2026-12-08 までは後から来た `main` への push の実行で取り消してよかった。条件は上の「発火条件」の `concurrency`）。`deploy.yml`・`release.yml` などそれ以外の workflow の実行は取り消さない。2026-11-28 から、skip の対象（`.agents/`・`.claude/` 等）だけの PR では `rust-test`・`browser-test` の試験の本体の step を省く（上の「発火条件」。2026-11-11〜11-28 にマージした PR 100 件のうち 21 件がこの形〔symlink の変更を含むものは省かないため上限〕）。`browser-test` の所要時間の集計は全ファイル（`--top 300`）を出す。2026-11-30 から、ブラウザ試験の本体を `browser-test-shard` の 4 本に分けた（上の「ブラウザ試験の分割で追加したチェック」。分ける前の `make test-browser` は 2,237 秒〔main の run 46284672495・2026-11-29〕、分けた後の実測は、割り当てを実測の秒数で釣り合わせた後の各本 611〜763 秒・`browser-test` 297〜366 秒・`browser-test-results` 7〜12 秒〔PR と main の run 7 本。2026-11-30〕）。割り当ての重みは `tools/browser/shard-weights.txt` で、各本の所要時間の集計から測り直す。

## fork の CI（2026-10-19）

- 現状の実装は、ビルドと試験を `ci.yml` の中で完結させ、共通 workflow（`Fandhe-AI/actions`）を使っていない
- 2026-10-18 に `gh api` で読んだ事実: public・license 無し・`rust-base-ci.yml` は呼び出し側の `rust-toolchain.toml` を前提とする・
  `pages-deploy.yml` は self-hosted が前提・参照は可変の `@latest`
- この構成の方針の採否は TASK-96 の人間の承認点であり、未承認である
- fork での実行はしていない（D-29 の行わない確認）。検査は静的な構成の確認（`scripts/check-fork-ci.sh`）に限る
