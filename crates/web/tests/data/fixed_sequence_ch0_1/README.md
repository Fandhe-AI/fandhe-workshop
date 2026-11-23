# fixed_sequence_ch0_1

TASK-114 2/2 の固定の入力列と、それを流す IR の凍結した写しです。`tools/browser/l1-l2-fixed.test.mjs` が使います。

| ファイル | 内容 |
|---|---|
| `ir.json` | 凍結した IR。凍結時点（2026-10-22）の `../ch0_3/ir.json` のバイト写し |
| `sequence.json` | 固定の入力列（版 1）。`ir.json` の SHA-256・凍結時の `content_hash`・項目（`op`・`expect`・`still`）・凍結時の `ops` |

## 位置づけ

- 配信する木の `ir/main.json` をこの `ir.json` に差し替えて流すため、`ch0_3` や本物の教材が後で変わっても、列は同じ IR で再生できます
- 列は手で書かず、`tools/browser/ch0-3-journey.mjs` の `journey` を記録用の包みに通して一度だけ導きました。`journey` や `ch0_3` が後で変わっても追随させません
- 画面の語は列に入れていません（Step・状態・口の数・`ops` だけ）。入力の値はすべて試験データの架空の語です

## 凍結と作り直し

- 凍結: `FANDHE_FREEZE_SEQUENCE=<このディレクトリの絶対パス> L2_SERVER=<miniserve> make test-l2-run`。列と IR の写しを書き出し、書き出した後は必ず失敗で終わります（凍結の実行が合格に数えられないため）。通常の実行・CI では指定しません
- 既存の列は書き換えません。IR の形式が変わって再生できなくなったときだけ、版つきの新しいディレクトリ（例: `fixed_sequence_ch0_1_v2`）を足し、`docs/testing.md` に理由を記録します

## 再凍結の記録

- 2026-11-16: 起動の入口が開始点に `Control::Begin` と同じ規則で入るようになり（#2164）、起動時の世代が 1 から 2 になった。列（`entries`）・IR・`content_hash` は変わらず、`expected_ops` の `tick` 4 件の `generation` だけが 1 から 2 に変わった（凍結の実行の出力と旧版の差分で確かめた）。IR の形式が変わったわけではないため、新しいディレクトリは作らず、同じディレクトリを同じ手順で凍結し直した（`frozen_on` も更新）
- 2026-11-23: 進行の宛先に処理の回（`started`）が加わり（#2217）、`expected_ops` の `tick` 4 件に `"started":82` が付いた。列（`entries`）・IR・`content_hash` は変わらず、ほかの `ops` も同じ（凍結の実行の出力と旧版の差分で確かめた）。同じディレクトリを同じ手順で凍結し直した（`frozen_on` も更新）。`make test-l2-run` の前段の `l2-run` は手元の macOS で非 loopback の接続の判定が通らないため、凍結の段だけを同じ環境変数で直接流した
