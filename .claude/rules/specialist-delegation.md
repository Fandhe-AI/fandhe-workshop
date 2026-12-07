---
description: >
  スペシャリスト（デザイン系の相談役）への委譲規約。専門領域の質問・相談を main が直接答えず、該当する
  sub-agent へ委譲する対応表と起動判断を規定する。一般の調査・実装の委譲は delegation.md・delegation-impl.md の担当。
---

# スペシャリスト委譲規約

ユーザーがスペシャリストの専門領域に該当する質問・相談をしたら、main が直接回答せず
該当 sub-agent を起動して回答させる。main の役割はユーザーとの対話・領域判定・sub-agent
への委譲・回答の統合と報告に徹し、専門知識に基づく回答生成そのものは sub-agent に委ねる。

## 委譲先マッピング

| subagent_type | model | effort | 対応 skill | 相談領域 |
|---|---|---|---|---|
| `designer-ux-research` | sonnet | low | `designer-ux-research` | ユーザビリティテスト・インタビュー・ヒューリスティック評価・カードソートの計画と読み方 |
| `designer-interaction` | sonnet | low | `designer-interaction` | 操作感・マイクロインタラクション・動きの長さ・ローディングの見せ方・`prefers-reduced-motion` |
| `designer-web` | sonnet | low | `designer-web` | 見た目の方向性・色と書体の組み合わせ・構図・ムードボード・年配の利用者への配慮 |
| `designer-typography` | sonnet | low | `designer-typography` | 和文の組版・行間と字間・行長と行送り・フォント選び |
| `designer-ux-writing` | sonnet | low | `designer-ux-writing` | 画面の文言・マイクロコピー・エラーメッセージ・用語の統一・やさしい日本語 |
| `designer-accessibility` | sonnet | low | `designer-accessibility` | WCAG 2.2 の監査・キーボード操作・スクリーンリーダー・ARIA |

この表は上流の `init-claude-specialist` が `.claude/agents/specialists/` の生成結果から埋めたもの。手で足し引きせず、
再実行した結果と食い違わないようにする。`CLAUDE.md` の「Specialist Agents」の表と同じ内容に保つ。

## 前提

対応 skill の実体は `.agents/skills/` にあり、repo には入っていない。`make install-skills` を流す前は
`.claude/skills/designer-*` が切れた symlink で、sub-agent は `skills` を読み込めない。その場合は
sub-agent が一般論で答えず止まる（各 agent の手順 1）ので、main は `make install-skills` を流すよう案内する。

## 起動判断

- ユーザーの質問・相談文が上表いずれかの「相談領域」に該当する場合、該当 `subagent_type` を
  `Agent` ツールで起動する
- 独立した複数領域にまたがる質問は、**同一メッセージ内で複数 Agent を並列起動**する
  （依存関係がある場合のみ逐次実行）
- どの専門領域にも該当しない一般的な質問は main が直接回答してよい
- sub-agent は相談用で、読み取りと Web 検索だけを行う。画面・文言・CSS の編集は sub-agent に頼まず、
  回答を受けて `delegation-impl.md` の実装担当へ依頼する

## main がやってはいけないこと

- 上表に該当する専門領域の質問に、sub-agent を起動せず main が直接専門的な回答を組み立てること
  （main のトークン消費を抑える設計のため）
- sub-agent の回答を改変せずにそのまま転送する以上の追加解釈を加えること（統合・要約は可）
