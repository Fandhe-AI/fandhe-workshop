// 操作要素の `data-payload` を書き換えて click する試験の、IR を同梱した配信する設定の場面の組（delivery）・CSP なしの側（TASK-148 1/2・2/2。SAFE-6）。
//
// 判定の範囲（書き換える値・D・J・I の分類・root 内の口の一致・出力に値を出さないこと）は data-payload-tamper-csp.test.mjs の冒頭と同じ。
// 配信する設定の場面（TASK-148 の追補。docs/testing.md 5.431）: IR を同梱した配信する設定（FANDHE_WEB_AUTHOR_DIR。ch0_3_pack を compile したもの）で、
// 試験の設定で流していた場面（S1・S1w・N・A2・S3・S4）に対応する PS1・PS1w・PN・PA2・PS3・PS4 を、`?fixture=`・`__fandheTest`・`raw-trigger` を使わず
// click・キーの操作だけで到達して流す（SAFE-38 の公開直前の流し直しに使う）。hooks が無いため J・I の判定は画面から読める観察（`ui`）で行い、
// その判定が素通りでないことは対照 EP1・EP2 で示す。場面へ到達できないときは失敗にする（黙って飛ばさない）。
// 入力: FANDHE_WEB_TEST_DIR（TEST_HOOKS=1）・FANDHE_WEB_DIR・FANDHE_WEB_AUTHOR_DIR（IR を同梱した配信する設定）。どちらも未設定・不在は skip にせず失敗にする。
//
// CSP なしの側の組 delivery（IR を同梱した配信する設定の PS1・PS1w・PN/PA2・PS3・PS4 の 5 場面）を持つ。同じ側の組 base（試験の設定の
// S1・S1w・N/A2・S3・S4、submit-input の data-action の AS・AP・AN、配信する設定（IR なし）の P の 9 場面）は
// data-payload-tamper-nocsp.test.mjs が持つ。分けたのは、1 つの側の 1 ファイルでも node --test に 428〜476 秒（単独の本。2026-11-30 の PR と main の run 4 本・8 ジョブ）
// かかり、単独の本（scripts/test-browser.sh の FANDHE_TEST_SOLO）の 1 本が PR の待ち時間の最長になったため（docs/testing.md 5.574）。
// 場面の定義は data-payload-tamper-suite.mjs で共有し、場面・値・判定は 4 つのファイルで同じ。どの場面もちょうど 1 つの組に入る。
// 総数の照合はこのファイルが自分の側・組で行う: 配信する設定の場面 5 がすべて完了し、配信する設定の click と data-payload の click が
// それぞれ PoC の 377 回以上（側・組の合計ではなく、このファイルで 377 回以上を求める）。data-action の場面 3 は組 base のファイルが照合する。
// 対照は CSP ありの組 base の側（data-payload-tamper-csp.test.mjs）が持ち、こちらには置かない。
import { defineTamperSuite } from './data-payload-tamper-suite.mjs';

defineTamperSuite({ csp: false, part: 'delivery', controls: false });
