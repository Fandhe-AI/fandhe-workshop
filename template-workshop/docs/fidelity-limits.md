# 文書のビューの本文と、選んだ値の差し込み（G-4・H-3）

教材を書いていて「文書のビューに本文を出したい」「受講者が選んだ値を文中に入れたい」と思ったときの案内です。
エンジンを直さずに、使える書き方か、回避の書き方か、諦める範囲かを決めるために読みます。

| ID | 求めること | 扱い（D-50） | この案内の節 |
| --- | --- | --- | --- |
| G-4 | 文書のビューに練習データの本文を出す | 語彙 1.4 で足されました | 「G-4: 本文を出す（使い方）」 |
| H-3 | 受講者が選んだ値を、文中・経路・属性に差し込む | 足しません。忠実さの限界として受け入れます | 「H-3: 選んだ値は差し込めない（限界と回避）」 |

例はどちらも、第 2 教材「レビューの頼み方」の教材定義
（[`examples/review-request/`](../examples/review-request/workshop.yaml)）を元にしています。

## G-4: 本文を出す（使い方）

文書のビューに `body: shown` を書くと、行の要素が持つ練習データ（`fixtures/` のファイル）の本文が、その行の中に出ます。
第 2 教材は本文を出さない形（語彙 1.3）で書いてあり、[`workshop.yaml`](../examples/review-request/workshop.yaml) の
次の 3 か所を替えると本文を出す形になります。

```yaml
pack:
  vocab: "1.4"                  # 1.3 から上げる。古いままだと E-VOCAB-MISMATCH
  left_pane:
    world_list: shown           # hidden のままだと行そのものが出ない
views:
  v-doc: { kind: document, body: shown }
```

- 出る本文は、要素の `fixture` が指す練習データで決まります。第 2 教材では、開始点の `put` が 5 行に `fixture: fx-draft` を付けています
- 本文を書き換えて見せるときは、書き換えた後の本文を別の練習データとして用意し、`replace` で `fixture` を差し替えます
- `.md` 以外の練習データは解釈されず、そのままの文字で出ます。`replace` の前後の違いは、Step の本文や `do` で言葉で案内します
- 細かい規則は、エンジン repo の
  [教材の作成者向けの文書の「文書のビューの本文」](https://github.com/Fandhe-AI/fandhe-workshop/blob/dc47b939bc9beacd1a216dcfad54f773041292ee/docs/pack-authoring.md)
  にあります

## H-3: 選んだ値は差し込めない（限界と回避）

### 限界

- 状態変化（`put`・`remove`・`replace`・`set_attr`）の経路と値は、教材に書いた文字列そのものになります
- 受講者の入力は規則の照合にだけ使われ、文中・経路・属性には入りません。`body: shown` で出す本文にも入りません
- 差し込みらしい欄（`value_from` など）を書いても動きません。`on_enter` などでは `E-PARSE` になり、
  規則の `effects` では実行時にその入力が拒否されます

### 回避: 選べる値を列挙し、それぞれに固定の値を書く

選択肢ごとに規則を 1 つ置き、規則ごとに固定の値を書きます。第 2 教材の st-2「宛先を選ぶ」
（[`chapter.yaml`](../examples/review-request/chapters/ch-request/chapter.yaml)）の書き方です。

```yaml
rules:
  - id: r-owner
    on: { option: opt-owner }
    outcome:
      kind: accept
      effects:
        - set_attr: { path: review/to, attr: detail, value: この部分に詳しい 1 人に頼みます }
        - set_attr: { path: review/to, attr: state, value: 入力済み }
  - id: r-pair
    on: { option: opt-pair }
    outcome:
      kind: accept
      effects:
        - set_attr: { path: review/to, attr: detail, value: 同じチームの 1 人に頼みます }
        - set_attr: { path: review/to, attr: state, value: 入力済み }
```

- 選択肢（`input.kind: choice`）なら、選べる値は教材に書いた分だけなので、列挙で漏れなく書けます
- 本文を替えて見せたいときは、選択肢ごとに練習データを用意し、規則の効果で `replace` します
- 列挙に無い値は `not_in_this_step` で拒否され、世界状態は変わりません

### 諦める範囲

次は、回避でも書けないか、書く量が現実的でなくなります。教材の作りを変えるか、諦めてください。

- 自由に打ち込んだ値（名前・文章など）を、そのまま画面に出すこと
- いくつもの選択をつないだ 1 つの文。組み合わせの数だけ練習データが要ります。第 2 教材は、4 つの選択を 1 つの依頼文に
  つながず、5 行の属性で見せています（SECOND-14）

限界の詳しい内容と根拠の試験は、エンジン repo の
[既知の不足（忠実さの限界）](https://github.com/Fandhe-AI/fandhe-workshop/blob/dc47b939bc9beacd1a216dcfad54f773041292ee/docs/known-gaps.md)
の H-3 の節にあります。

## 例を確かめる

例は、どちらも `fandhe-pack validate` が診断 0 件です。

```bash
fandhe-pack validate examples/review-request
```

G-4 の例は、`examples/review-request` を別の場所に写し、写しの `workshop.yaml` を上の 3 か所のとおりに替えてから
同じコマンドで確かめます。エンジン repo では、第 2 教材の `validate` を `make check-second-pack` が、3 か所を替えた写しの
`validate` を `make check-choice-journey`（`review-request-body-shown`）が確かめています。
