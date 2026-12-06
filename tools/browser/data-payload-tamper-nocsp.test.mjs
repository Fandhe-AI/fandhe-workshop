// 操作要素の `data-payload` を書き換えて click する試験の、場面の組 base・CSP なしの側（TASK-148 1/2・2/2。SAFE-6）。
//
// 判定の範囲（書き換える値・D・J・I の分類・root 内の口の一致・出力に値を出さないこと）と、配信する設定の場面（SAFE-38 の
// 公開直前の流し直しに使う）の定義は data-payload-tamper-csp.test.mjs の冒頭と同じ。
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
