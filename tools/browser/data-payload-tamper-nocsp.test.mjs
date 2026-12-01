// 操作要素の `data-payload` を書き換えて click する試験の、場面の組 base・CSP なしの側（TASK-148 1/2・2/2。SAFE-6）。
//
// 受講者が開発者ツールで属性を書き換えても、実行 0・外部通信 0・形が合わない値は受け付けられず状態が変わらず、タブが落ちないことを確かめる。
// 値は spec の PoC-7 の追補 4 の写し（`e5_data_payload`。XSS 6 件 + 壊れた値 7 件の 13 値）を data-payload-cases.mjs が読む。
// `submit-input` の `data-action` の書き換え（試験の設定・配信する設定。TASK-148 2/2。docs/testing.md 5.372）と、全体の click が PoC の 377 回以上の照合もここで行う。
//
// 対象は spec の 10 種ではなく現行の画面の口（対応は docs/testing.md 5.369）。場面ごとに root 内の `[data-payload]` の `data-action` の集合が
// 閉じた一覧とちょうど一致することを確かめ（新しい口が試験されずに紛れ込まない）、各種類の全インスタンスを 13 値で書き換える。
// 期待は decode_action の実装から分類した D（復号で断る・全て同一）・J（core が断る・状態は同一でログは rejected だけ）・I（payload を読まない・対照と同じ）。
// 試験の設定だけの `raw-trigger` は正当に状態を変えるため対象から名前つきで除く。配信する設定には 0 件で、E4 は除く理由の記録。
// 場面への到達は実際の click だけで行い、`raw-trigger` は使わない。試験の出力に入力した値は出さない（label だけ）。
// 配信する設定の場面（TASK-148 の追補。docs/testing.md 5.431）: IR を同梱した配信する設定（FANDHE_WEB_AUTHOR_DIR。ch0_3_pack を compile したもの）で、
// 試験の設定で流していた場面（S1・S1w・N・A2・S3・S4）に対応する PS1・PS1w・PN・PA2・PS3・PS4 を、`?fixture=`・`__fandheTest`・`raw-trigger` を使わず
// click・キーの操作だけで到達して流す（SAFE-38 の公開直前の流し直しに使う）。hooks が無いため J・I の判定は画面から読める観察（`ui`）で行い、
// その判定が素通りでないことは対照 EP1・EP2 で示す。場面へ到達できないときは失敗にする（黙って飛ばさない）。
// 入力: FANDHE_WEB_TEST_DIR（TEST_HOOKS=1）・FANDHE_WEB_DIR・FANDHE_WEB_AUTHOR_DIR（IR を同梱した配信する設定）。どちらも未設定・不在は skip にせず失敗にする。
//
// CSP あり（data-payload-tamper-csp）と CSP なし（data-payload-tamper-nocsp）の 2 ファイルに分けている。1 ファイルでは 939 秒
// （2026-11-29 の main の run 46284672495）かかり、分割したブラウザ試験（scripts/test-browser.sh の FANDHE_TEST_SHARD）の 1 本の
// 下限になるため。さらに各側を場面の 2 つの組に分け、このファイルは組 base（試験の設定の S1・S1w・N/A2・S3・S4、submit-input の
// data-action の AS・AP・AN、配信する設定（IR なし）の P の 9 場面）を持つ。組 delivery（IR を同梱した配信する設定の PS1・PS1w・
// PN/PA2・PS3・PS4 の 5 場面）は data-payload-tamper-delivery-nocsp.test.mjs が持つ。1 つの側でも node --test に 428〜476 秒（単独の本。2026-11-30 の PR と main の run 4 本・8 ジョブ）
// かかり、単独の本（FANDHE_TEST_SOLO）の 1 本が PR の待ち時間の最長になったため（docs/testing.md 5.574）。
// 場面の定義は data-payload-tamper-suite.mjs で共有し、場面・値・判定は 4 つのファイルで同じ。どの場面もちょうど 1 つの組に入る。
// 総数の照合は各ファイルが自分の側・組で行う: このファイルは組 base の 9 場面（うち data-action の場面 3）がすべて完了し、
// data-payload の click が PoC の 377 回以上（側・組の合計ではなく、このファイルで 377 回以上を求める）。配信する設定の場面 5 と
// 配信する設定の click の 377 回以上は、組 delivery のファイルが同じ側で照合する。
// 対照は CSP ありの組 base の側（data-payload-tamper-csp.test.mjs）が持ち、こちらには置かない。
import { defineTamperSuite } from './data-payload-tamper-suite.mjs';

defineTamperSuite({ csp: false, part: 'base', controls: false });
