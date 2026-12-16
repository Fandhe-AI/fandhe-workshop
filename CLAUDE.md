# CLAUDE.md

Claude Code がこのリポジトリで作業するときの要約。人向けの詳しい説明（セットアップ・コマンド・CI・MCP）は
`README.md` に置き、ここでは重複させない。

## Overview

fandhe-workshop は、体験型教材を作成・実行する汎用 OSS エンジンの実装リポジトリ（public）。
教材作成者が章・Step・入力条件・状態変化・完了条件・ヒントをデータとして書くと、ブラウザの中で、ターミナル風の
操作に応じて成果物が変わる教材として動くことを目指す。エンジンは特定の教材の知識を持たない。

- 開発基盤は `Fandhe-AI/template-dev` から作成した。現時点の中身は Make・シェルスクリプト・lefthook・GitHub Actions
- Cargo ワークスペース（4 crate）。pack crate の CLI（`fandhe-pack`）の範囲は `docs/cli.md`、Rust のコーディング規約は
  `coding-rust.md`。エンジンの実装・Rust 向けの builder Agent は、タスクに沿って追加する
- 仕様は private の submodule `docs/spec`（`Fandhe-AI/fandhe-workshop-spec`）。取得手順は README の「仕様」

## Repository Structure

```text
.
├── CLAUDE.md / AGENTS.md / README.md / CONTRIBUTING.md
├── Cargo.toml / Cargo.lock / rust-toolchain.toml
├── crates/                   # contract / core / pack / web の 4 crate
├── template-workshop/        # 雛形（教材 repo の元。構成の定義は docs/template-layout.md）
├── testdata/                 # 試験データ（spec repo の写し）
├── package.json / package-lock.json / .npmrc  # Node・Playwright の版の固定（ブラウザ試験用）
├── Makefile / lefthook.yml   # scripts/ を呼ぶだけの薄い入口・Git hooks
├── scripts/                  # 処理の実体（検査・ビルド・試験の入口。hooks/ はフックの実体）
├── tools/                    # spec が置き場を指定したスクリプト（browser/・measure/・l2/ など）
├── .github/workflows/        # ci.yml ほか（CI・定期の検査・配布物のビルド・AI レビュー）
├── .claude/                  # agents・rules・settings.json・skills（.agents/skills/ への symlink）
├── .agents/skills/           # スキルの実体（skills-lock.json で管理する外部取得物）
├── docs/                     # 設計・契約・手順・記録（spec/ は private submodule）
└── _/                        # スキルが使うローカル状態（git 管理外）
```

ファイルごとの役割の詳しい木は `.claude/rules/repo-structure.md`（`scripts/`・`tools/`・`docs/`・`.github/` などを
触ると読み込まれる）。

<!-- update-docs:tree-details .claude/rules/repo-structure.md .agents .claude .github crates docs scripts template-workshop testdata tools -->

## コマンド

ターゲット一覧は `make help`。全一覧は `.claude/rules/make-targets.md`（`Makefile`・`scripts/`・`tools/`・
`.github/workflows/` などを触ると読み込まれる）、人向けの説明は `README.md` の「コマンド」。ブラウザ試験（`make test-browser`）は遅く、
`npm ci` と `npx playwright install chromium` が前提。

変更後は `make check` を通す。Rust を変えたら `make lint`・`make test`・`make check-deps` も通す。版の固定ファイルを変えたら `make check-toolchain` も通す。

## 委譲方針（必読）

main のコンテキストは、対話・計画・判断のために残す。調査と実装は subagent へ委譲し、結論だけを受け取る。
詳細は `.claude/rules/delegation.md`（調査・設計）と `.claude/rules/delegation-impl.md`（作成・編集）。

main の役割・委譲する基準・パスごとの調査先と実装担当・実装後の流れ（`test-runner` → `reviewer` → `security-auditor`）は
`delegation.md`・`delegation-impl.md` を参照。1 ファイル・数行で済む修正は main が直接行ってよい。

### model 配分表

| 用途 | model tier | alias |
| --- | --- | --- |
| 複雑な横断判断・アーキテクチャ設計 | 最上位 tier | `opus` |
| 調査・生成・実装・レビュー | 標準 tier | `sonnet` |
| 機械的な集計・検査の実行・ドキュメント更新 | 軽量 tier | `haiku` |

Agent の `model:` には、この表の alias だけを書く。最上位 tier は、大規模な設計や複数領域にまたがる判断に限って使う。

## Sub-agents

定義は `.claude/agents/<category>/<name>.md`。

| カテゴリ | subagent_type | model | 役割 |
| --- | --- | --- | --- |
| research | `explorer` | `sonnet` | コードベース横断の調査（読み取り専用） |
| research | `reference-researcher` | `sonnet` | 外部仕様・リファレンススキルの調査（読み取り専用） |
| implement | `infra-builder` | `sonnet` | Makefile・scripts・lefthook・GitHub Actions の実装 |
| implement | `dotclaude-author` | `sonnet` | `.claude/rules`・`.claude/agents`・`settings.json`・`.mcp.json` の作成・編集 |
| testing | `test-runner` | `haiku` | `make check`・`make test-hooks` の実行と結果の要約 |
| quality | `reviewer` | `sonnet` | 差分のレビュー（読み取り専用） |
| quality | `security-auditor` | `sonnet` | 秘密情報・インジェクション・CI の権限と供給網の監査（読み取り専用） |
| docs | `docs-writer` | `haiku` | `README.md`・`CLAUDE.md` の更新 |
| specialists | `designer-*`（6 件） | `sonnet` | デザイン系の相談役（読み取りと Web 検索だけ）。一覧は下の「Specialist Agents」 |

エンジンの実装に対応する builder（`rust-builder` 等）と `e2e-runner` は未定義。実装着手時に追加する。

## Specialist Agents

デザイン系のスペシャリスト skill（「スペシャリストスキル」節）を 1 agent 1 skill で包んだ相談役。定義は
`.claude/agents/specialists/<name>.md` で、上流の `init-claude-specialist`（「スペシャリストスキル」節）で生成した。起動時に
frontmatter の `skills` で対応 skill の本文を読み込み、専門領域の質問・相談に答える。`tools` は
`Read`・`Glob`・`Grep`・`WebFetch`・`WebSearch` だけで、編集はしない。main が直接答えず委譲する規約は
`.claude/rules/specialist-delegation.md`。

skill の実体は `make install-skills` で `.agents/skills/` に置く。流す前は `.claude/skills/designer-*` が切れた
symlink のため、sub-agent は skill を読み込めず、一般論で答えずに止まる。

| subagent_type | model | effort | 対応 skill | 相談領域 |
| --- | --- | --- | --- | --- |
| `designer-ux-research` | `sonnet` | `low` | `designer-ux-research` | ユーザビリティテスト・インタビュー・ヒューリスティック評価 |
| `designer-interaction` | `sonnet` | `low` | `designer-interaction` | 操作感・動き・`prefers-reduced-motion` |
| `designer-web` | `sonnet` | `low` | `designer-web` | 見た目の方向性・色と書体・構図 |
| `designer-typography` | `sonnet` | `low` | `designer-typography` | 和文の組版・行長と行送り |
| `designer-ux-writing` | `sonnet` | `low` | `designer-ux-writing` | 画面の文言 |
| `designer-accessibility` | `sonnet` | `low` | `designer-accessibility` | WCAG 2.2 の監査・キーボードとスクリーンリーダー |

## Rules

定義は `.claude/rules/*.md`。「読み込み」が「常時」のものは毎セッション読み込まれ、それ以外は該当パスの編集時のみ
読み込まれる。

| ファイル | 読み込み | 内容 |
| --- | --- | --- |
| `delegation.md` | 常時 | 調査・設計フェーズの委譲原則・パスベース切り替え・編集しないパス |
| `delegation-impl.md` | 常時 | 作成・編集フェーズの委譲マッピング・実装後の流れ |
| `security.md` | 常時 | 秘密情報の混入防止・インジェクション・供給網 |
| `japanese-style.md` | 常時 | 日本語の文体・表記 |
| `conventional-commits.md` | 常時 | コミット件名・PR タイトルの形式と検証の仕組み |
| `out-of-scope-tracking.md` | 常時 | スコープ外の事項を Issue に記録する流れ |
| `specialist-delegation.md` | 常時 | デザイン系の専門領域の相談を、該当する specialists の sub-agent へ委譲する対応表と起動判断 |
| `pr-scope.md` | 常時 | PR の大きさの目安（レビュアーが一度で判断できる大きさ）・分け方 |
| `context-budget.md` | 常時 | 常時ロードの予算（CLAUDE.md・`paths:` の無い rules・agents）・書き足すときの原則 |
| `coding-shell.md` | `**/*.sh`・`.shellcheckrc` | bash 3.2 互換・クォート・エラー処理・shellcheck |
| `security-owasp.md` | `crates/**`・`Cargo.toml`・`**/Cargo.toml`・`Cargo.lock`・`**/Cargo.lock` | エンジンの実装コードの OWASP Top 10 の確認観点（PR 作成前の監査で `security-auditor` が読む） |
| `coding-rust.md` | `**/*.rs`・`**/Cargo.toml` | workspace lint・unsafe と `#[allow]` の理由・エラー処理・依存の版固定と向き・検証コマンド |
| `code-comment-style.md` | `**/*.sh`・`Makefile`・`lefthook.yml`・`.github/workflows/**`・`**/*.rs`・`**/*.toml` | コメントに残す内容とファイル種別ごとの形式 |
| `makefile.md` | `Makefile`・`scripts/*.sh` | 薄い入口の方針・ターゲット追加手順・スクリプトの規約 |
| `git-hooks.md` | `lefthook.yml`・`lefthook-local.yml`・`scripts/hooks/**` | フックの時間予算・CI との役割分担・fail-closed |
| `github-actions.md` | `.github/workflows/**` | runner 方針・Rust の toolchain（stable に追従）・必須チェック・発火条件・キャッシュ方針 |
| `github-actions-ci-checks.md` | `.github/workflows/ci.yml` | `ci.yml` のジョブで必須チェックへ加えたチェックの記録と同時に直す箇所 |
| `rust-build-profile.md` | `Cargo.toml`・`**/Cargo.toml`・`.cargo/**`・`rust-toolchain`・`rust-toolchain.toml` | Rust 導入時の dev プロファイル・`target/` の掃除・CI キャッシュへの影響・toolchain の版（stable に追従） |
| `repo-structure.md` | `Makefile`・`scripts/**`・`tools/**`・`.github/**`・`.claude/**`・`docs/**`・`template-workshop/**` など | リポジトリの構成の詳しい木（ファイルごとの役割） |
| `make-targets.md` | `Makefile`・`scripts/**`・`tools/*`・`tools/l2/**`・`.github/workflows/**`・`crates/web/**`・`docs/testing.md` など | make ターゲットの全一覧（内容と CI・フックで流すか） |
| `make-targets-browser.md`・`make-targets-browser-2.md` | `tools/browser/**`・`scripts/test-browser.sh`・`docs/testing.md` など | `make test-browser` のブラウザ試験の一覧（前半・後半） |

## Current Skills

`skills-lock.json` で管理する外部取得物（実体は `.agents/skills/`）。直接編集せず、更新は `update-external.yml`
の日次 PR に任せる。

### 作業スキル（`Fandhe-AI/agent-cli-skills`・16 件）

| 用途 | スキル |
| --- | --- |
| 計画 | `create-plan` |
| Issue | `create-issue`・`create-issue-tree`・`update-issue-tree` |
| 実装 | `implement-issue`・`implement-issue-tree` |
| レビュー | `implement-review`・`implement-review-pr` |
| コミット・PR | `create-commit`・`create-pr` |
| ドキュメント・コメント | `update-docs`・`comment-code` |
| `.claude/` 体系・リポジトリ設定 | `init-claude`・`update-claude`・`setup-repo-guards` |
| スキルの upstream への貢献 | `contribute-skill` |

### リファレンススキル（`Fandhe-AI/agent-reference-skills`・10 件）

`rust`・`fandhe-frontend`・`playwright`・`make`・`lefthook`・`github-docs`・`editorconfig`・`commitlint`・
`anthropic-claude-code`・`openai-codex`

### スペシャリストスキル（`Fandhe-AI/agent-specialist-skills`・6 件）

画面の使い勝手と見た目の見直し（#2277）に使う、デザイン系の相談役。物理製品・ロゴ・グラフ・WebGL・管理画面・
各社のデザインシステム向けの `designer-*` は、この教材の画面に当たらないため入れていない。

`designer-*` の 6 件は中身が大きいため repo に入れていない（`.gitignore` で追跡外）。使う前に最初に
`scripts/install-skills.sh`（`make install-skills`）を流す。固定した commit から取り、`skills-lock.json` の
`computedHash` と一致したときだけ `.agents/skills/` に置く。流す前の `.claude/skills/designer-*` は切れた symlink
になり、対応する sub-agent（「Specialist Agents」）も skill を読み込めない。

相談役（`.claude/agents/specialists/`）と `.claude/rules/specialist-delegation.md` は、上流の
`init-claude-specialist`（agent-specialist-skills の `a911e1a`）で生成した。生成に一度使うだけなので repo には入れていない。
入れる `designer-*` を変えて作り直すときは、`make install-skills` の後に上流を固定した commit で一時的に取り込んで流し、
取り込んだものは commit しない。

| 観点 | スキル |
| --- | --- |
| ユーザビリティ・ヒューリスティック評価 | `designer-ux-research` |
| 操作感・動き・`prefers-reduced-motion` | `designer-interaction` |
| 見た目の方向性・色と書体・構図 | `designer-web` |
| 和文の組版・行長と行送り | `designer-typography` |
| 画面の文言 | `designer-ux-writing` |
| WCAG 2.2 の監査・キーボードとスクリーンリーダー | `designer-accessibility` |

## Conventions

- **言語**: ユーザーとのやりとり・ドキュメント・コメントは日本語（`japanese-style.md`）
- **Conventional Commits**: コミット件名と PR タイトルは `<type>[(<scope>)][!]: <要約>`（`conventional-commits.md`）
- **フックを回避しない**: `--no-verify`・`LEFTHOOK=0` は使わない。拒否されたら原因を直す
- **承認フロー**: `implement-issue` は計画（`_/local-plans/`）の承認後に実装する。コミット・push・PR・Issue の
  作成は、ユーザーが依頼した場合に行う
- **セキュリティ**: PR 作成前にセキュリティレビューを行い、問題があれば PR を作らない（`security.md`）。
  `.env` は読まない・出力しない
- **二重定義をしない**: 処理の実体は `scripts/` に置き、Makefile・lefthook・CI からはそれを呼ぶ
- **スコープ**: 依頼の範囲外で見つけた問題は直さず、Issue に記録する（`out-of-scope-tracking.md`）
- **検証**: 変更後は `make check` を通す。`scripts/hooks/` を変更したら `make test-hooks` も通す
- **ドキュメントの同期**: 構成・コマンド・CI・ルール・Agent を変えたら、`README.md` と本ファイルの表も更新する。
  構成の詳しい木は `.claude/rules/repo-structure.md`、make ターゲットの全一覧は `.claude/rules/make-targets.md` にある

## hooks（settings.json）

内容は `.claude/settings.json` を参照（SessionStart のリマインダーのみ。PostToolUse の自動整形は未導入）。個人用の設定は
`.claude/settings.local.json`（git 管理外）に置く。

## implement-issue-tree の前提

- `gh` CLI が認証済みであること（`gh auth status`）
- `.claude/workflows/implement-issue-tree.js` は、スキル側の実体
  （`../skills/implement-issue-tree/scripts/implement-issue-tree.js`）への相対 symlink。コピーに置き換えない
  （スキルの更新が届かなくなる）
- 一時 worktree は `.claude/worktrees/`、ツリーの状態は `_/issue-trees/` に置かれる（どちらも git 管理外）
- 自動マージ（`autoMerge: true`）は、ruleset `main-protection` が PR HEAD の全チェックを必須にしていることを前提に
  成立する（`.claude/rules/github-actions.md` の「必須チェック」）。起動時は外部 App のチェックを `externalChecks` で宣言する（現在は外部 App が無いため `[]`）。
  ai-review の provider 別チェックだけは必須に入れず、`coveredChecks` の宣言も足す（宣言の全文・条件・根拠は同じ節の 1 か所にだけ書く）

    ```json
    { "parent": 42, "repo": "Fandhe-AI/fandhe-workshop", "autoMerge": true,
      "externalChecks": [] }
    ```

- CI のジョブを追加・改名・削除すると、必須チェックと HEAD のチェックがずれて自動マージが辞退する。ruleset を同じ
  タイミングで更新する

## main ブランチの保護

- `main` へ直接 push はできない（ruleset `main-protection`）。変更は必ずブランチを切り、PR を経由する
- マージ条件（squash のみ・必須チェック・スレッドの解決）、ruleset・リポジトリ設定の内容は `.claude/rules/github-actions.md`、
  変更手順は `setup-repo-guards` スキル
