# 雛形に教材を足してもエンジンの差分が 0 であることの記録（TMPL-4・TASK-771）

雛形の最小の教材パック（`packs/minimal-pack`）を複製し、教材定義・説明・練習データ・テストを書き足した教材
「会議メモのまとめ方」（`meeting-notes`）が、エンジンの Rust を変えずに成立することを、数えて示す記録です。

## 結論

- 足した教材は、`ENGINE_REV` のエンジンで `validate` が診断 0 件、`test` が全件合格でした
- 教材を足した窓で、エンジンの crate（`crates/`・直下の `Cargo.toml`・`Cargo.lock`）の差分は 0 行でした
- 差分が 0 のため、分類の表に埋める行はなく、人の承認が要る分類はありません

## 足した教材

| 項目 | 内容 |
| --- | --- |
| 題材 | 週の定例の後に会議メモをまとめる（Claude Code・GitHub・6 工程・2 周・掲示板を使わない通常の教材） |
| 構成 | 章 1・Step 3（選択肢で受け付け、文書のビューの行を指すか問いに答えて確かめる） |
| 複製した元 | `packs/minimal-pack` の `workshop.yaml` の拒否の文面と既定の割り当ての骨格 |
| 足したもの | 教材定義（`workshop.yaml`・`chapters/ch-notes/chapter.yaml`）、説明（`st-1.md`〜`st-3.md`）、練習データ（`fixtures/memo.md`）、テスト（`tests/playthrough.yaml`） |
| 使った拡張点 | EP-6（確認の選択肢の `on_wrong`）・EP-7・EP-10（`pack.profile`）。`fandhe-pack vocab` の数え方。すべて公開の一覧（`docs/vocabulary/README.md`）にある |

## 試験の流れ

`scripts/test-template-add-pack.sh`（`make test-template-add-pack`）が、次を流します。

1. 雛形の写し（`examples/` を除く。複製する範囲）を兄弟の無い一時ディレクトリに置き、この教材を写しの `packs/` に足す
2. 写しに `scripts/check-template-engine.sh` を流す（構成の検査と、`ENGINE_REV` のエンジンでの `validate`・`test`）
3. 教材を最初に足した commit の親を base、教材に最後に触れた commit を head として、差分の行数と SHA-256 の一覧を
    `scripts/check-engine-zero-diff.sh`（TASK-752 の道具）で照合する

窓は教材の追加だけで決まるため、差分が 0 になる窓を選べません。
squash でマージした後は、窓がマージの commit 1 件になり、同じ試験で再現できます。

## 実測の結果（2026-12-07）

| 項目 | 値 |
| --- | --- |
| base | `79846c6e43074b2e1e019da234cd9c0940b32984`（#2485） |
| head | 教材を足した PR の commit（窓の中の commit 1 件） |
| `validate` | `packs/minimal-pack`・`packs/meeting-notes` とも診断 0 件 |
| `test` | `meeting-notes` は模範解答 1/1・誤入力 2/2・入った Step の実体 3/3 |
| 差分の行数 | `crates/`・`Cargo.toml`・`Cargo.lock`・`crates/*/Cargo.toml` とも 0 行 |
| SHA-256 の一覧 | 1,814 件が base と head で全件一致 |

負の対照として、次の 2 つを流し、どちらも不合格になることを確かめました。

- 試験の模範解答を壊した教材: `check-template-engine.sh` が R3 で失敗し、終了コード 1
- `crates/core/src/lib.rs` に未コミットの 1 行を足した作業ツリー: `worktree-clean` が FAIL し、`result: FAIL`

## 分類の表の枠

差分が 0 のため、今回は行がありません。差分が出た場合は、1 件ずつ分類（汎用性不足／妥当な新拡張）と根拠を書き、
採否は人の承認に送ります（TASK-771 の人間の承認点）。判断の基準は TASK-752 と同じです。

| 変更（commit・パス） | 分類 | 根拠 |
| --- | --- | --- |
| （なし） | — | — |

## 限界

- 1 つの教材で差分が 0 でも、すべての教材で 0 とは言えません（SECOND-20）
- 作者はエンジンのソースを読める環境の AI で、人の作成者の評価は含みません
- 同じ repo の中に置くため、「エンジンを外から使う」実証としては弱いです（SECOND-18）
