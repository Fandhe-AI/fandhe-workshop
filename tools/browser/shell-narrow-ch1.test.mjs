// 幅 360px で CH-1 の 6 Step を開始点 s-1-1 から模範解答で通し、操作の欠けを数える試験（SHELL-3・A11Y-4。TASK-518 2/2。#1019）。
//
// 呼び出し元は `make test-browser`（scripts/test-browser.sh）である。試験の設定（TEST_HOOKS=1）の `?fixture=ch0-3-chapters&start=s-1-1` を
// 幅 360px・高さ 900px で開き、ch0-3-journey.mjs の journey（from: 'main/st-1-1'）を実クリックで流し、st-1-6 の達成の後に
// 「次の章へ進む」を押して main/st-2-1 に入るまで進める。操作の前のタブは paneAware が要るときだけ選ぶ（タブの契約は shell-tabs が持つ）。
// 加えて (2)(3) の 11 時点で、測るために成果物・操作の順に両方のタブを押し、操作のタブを選んだ状態で通しを再開する。
// 確かめること:
//   (1) 操作の欠け: 模範解答の操作の対象（選択肢・指す行・入力欄・送信ボタン・「次の章へ進む」）を、Playwright のクリック
//       （表示・安定・有効・ポインターを受ける・自動スクロールの判定の後に押す）を 3 秒の上限で行い、通らないものを（Step, 対象）で数えて
//       その時点で通しを止める（PoC-12 の手順 2 の「通常のクリック（3 秒の待ち）が失敗する」）。クリックで進む対象は実クリックそのものを、
//       入力欄（後続が fill・キー）は `click({ trial: true })`（判定だけで押さない）を判定にする。「次の章へ進む」は、章の最後の達成の直後から
//       `trial` のクリック 1 回（出るのを待つのも含めて期限 1 つ）を判定にし、(2)(3) を測った後に押す（押す前のボタンがある画面を測るため）
//   (2) 入力待ち・確認待ちの 10 時点と章の終わりの 1 時点で、両方のタブを開き、ページの scrollWidth が clientWidth と 360 以下
//   (3) 同じ時点・同じタブで、24×24 CSS ピクセル未満の操作対象（a11y::TARGET_SIZE_SELECTOR と同じ集合）が 0 件
//   流れの確認は journey の台帳と、開始点・終わりの確かめを合わせたもの。
// 送信は入力を済ませた後に送信ボタンを実クリックで押す（Enter は glue がボタンの click() を呼び、ポインターで押せなくても通るため）。
// 負の対照: 送信ボタンを覆う要素を足すと、(1) が st-1-1 の送信ボタンを欠けに数えて止まる。
// 限界（docs/testing.md 5.532）: 判定は Playwright の actionability に任せる。opacity: 0 の要素は Playwright が見えるとみなすため欠けにならない。
// 範囲外: 模範解答の対象でない要素の押せる・見える（枠の部品は shell-narrow）、4 幅の観察（TASK-368）、縦の長さ・読みやすさ（TASK-387）。
// 出力には Step・selector・件数・合否だけを出す（入力した値は出さない）。
// 入力: FANDHE_WEB_TEST_DIR（TEST_HOOKS=1）。未設定・不在は失敗にする。
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import {
  launchBrowser, channelFromEnv, withServer, openPage, summarize, waitMounted, observeNarrow,
} from './harness.mjs';
import {
  ledger, journey, paneAware, engine, choiceSel, rowSel, decideSel, reviseSel, DRAFT, SUBMIT, NEXT, T,
} from './ch0-3-journey.mjs';

const BASE = '/fandhe-shell-narrow-ch1/';
const QUERY = '?fixture=ch0-3-chapters&start=s-1-1';
const WIDTH = 360;
const HEIGHT = 900;
const TRIAL = 3000;
let browser;

before(async () => {
  const dir = process.env.FANDHE_WEB_TEST_DIR;
  assert.ok(
    dir && fs.statSync(dir, { throwIfNoEntry: false })?.isDirectory(),
    'FANDHE_WEB_TEST_DIR must point to a web directory built with TEST_HOOKS=1',
  );
  browser = await launchBrowser({ channel: channelFromEnv() });
});

after(async () => {
  if (browser) await browser.close();
});


// (1) で通らなかったときに通しを止める印。
class Fault extends Error {}

// 1 回の通し。`sabotage` はページを開いた直後に、送信ボタンの selector を引数にページの中で動かす関数（負の対照）。
async function run(srv, sabotage = null) {
  const { page, context, rec } = await openPage(browser, { origin: srv.origin, viewport: { width: WIDTH, height: HEIGHT } });
  try {
    return await walk(srv, page, rec, sabotage);
  } finally {
    await context.close();
  }
}

async function walk(srv, page, rec, sabotage) {
  const L = ledger();
  const faults = [];
  const screen = [];
  let current = 'main/st-1-1';
  let probes = 0;
  let points = 0;
  await page.goto(`${srv.url}${QUERY}`);
  await waitMounted(page);
  L.check('open', '開始点 s-1-1 の CH-1 の先頭で開く', (await engine(page)).current === 'main/st-1-1');
  if (sabotage) await page.evaluate(sabotage, SUBMIT);

  // 模範解答の対象を 3 秒の上限で操作し、通らなければ（Step, 対象）で数えて止める。クリックで進む対象は実クリックそのものを、
  // 入力欄（後続がクリックでない）は `trial` を判定にする。対象が出るのを待つのも押すのも、この 1 回のクリック（期限 1 つ）が行う。
  const attempt = async (sel, opts = {}) => {
    probes += 1;
    await press(sel, opts);
  };
  // 判定を済ませた対象（「次の章へ進む」）を押す。押せなければ欠けに数えるが、判定の数には足さない。
  const press = async (sel, opts = {}) => {
    try {
      await page.locator(sel).click({ ...opts, timeout: TRIAL });
    } catch (err) {
      faults.push(`${current} ${sel}`);
      // 理由（Call log。`intercepts pointer events` など）を残す。
      throw new Fault(err.message);
    }
  };
  const draft = () => attempt(DRAFT, { trial: true });
  const d = paneAware(page, {
    choose: (id) => attempt(choiceSel(id)),
    point: (path) => attempt(rowSel(path)),
    // CH-1 では使わない。stopAt を延ばしたときに判定なしで押されないよう同じ形にする。
    decide: (x) => attempt(decideSel(x)),
    revise: (t) => attempt(reviseSel(t)),
    async send(text) {
      await draft();
      await page.fill(DRAFT, text);
      await attempt(SUBMIT);
    },
    async sendMultiline(first, second) {
      await draft();
      await page.fill(DRAFT, first);
      await page.press(DRAFT, 'Shift+Enter');
      await page.keyboard.type(second);
      await attempt(SUBMIT);
    },
    async completeAndSend(prefix, completed) {
      await draft();
      await page.fill(DRAFT, prefix);
      await page.press(DRAFT, 'Tab');
      await page.waitForFunction(([sel, v]) => document.querySelector(sel)?.value === v, [DRAFT, completed], { timeout: T });
      await attempt(SUBMIT);
    },
    async esc() {
      await draft();
      await page.press(DRAFT, 'Escape');
    },
    nextChapter: () => press(NEXT),
  }, { clicks: 0 });

  // 両方のタブで (2)(3) を測り、操作のタブで終える。
  // 指す行の前は paneAware が成果物のタブを選び直す。タブを押した後、対応するパネル（PaneTab::panel_id）が表示されてから測る。
  async function measure(uid, status) {
    points += 1;
    for (const pane of ['artifacts', 'ops']) {
      await page.click(`#pane-tab-${pane}`, { timeout: T });
      await page.locator(`#pane-${pane}`).waitFor({ state: 'visible', timeout: T });
      const o = await observeNarrow(page);
      const at = `${uid}/${status}/${pane}`;
      if (!(o.scrollWidth <= o.clientWidth && o.scrollWidth <= WIDTH)) screen.push(`${at} scrollWidth=${o.scrollWidth}`);
      for (const s of o.small) screen.push(`${at} small ${s.tag}[${s.id}] ${s.w}x${s.h}`);
    }
  }
  const onStep = async (uid, status) => {
    current = uid;
    await measure(uid, status);
  };
  // 章の終わり: journey は beforeNext があると達成を待たずに渡す。章の最後の Step の達成（status が achieved）を観測した時点で
  // 3 秒の期限を 1 つ決め、処理の終わり（nextTick が null）の待ち・操作のタブの確認と切り替え・「次の章へ進む」の `trial` のクリックに
  // その残りを渡す（出るのを待つのも押せる状態になるのを待つのもこの期限の中）。期限が切れるか通らなければ（Step, 対象）の欠けに数えて止める。
  // ボタンは操作のパネルの末尾にあるので、paneAware の nextChapter と同じく操作のタブを選んでから判定する。
  // 返った後（押せるボタンがある画面）で (2)(3) を測り、nextChapter の press で押す。測るのと押すのは期限の外。
  const beforeNext = async (uid) => {
    current = uid;
    probes += 1;
    // 達成までは模範解答の最後の操作の後の処理で、journey の at と同じ上限 T で待つ（ここは判定の期限の外）。
    await page.waitForFunction((u) => {
      const e = JSON.parse(window.__fandheTest.stateJson()).engine;
      return e.current === u && e.stateWithoutLog.run.slices.main?.status?.[u] === 'achieved';
    }, uid, { timeout: T });
    const end = Date.now() + TRIAL;
    // Playwright の timeout: 0 は「上限なし」なので、残りが 0 以下なら操作に渡さず期限切れにする。
    const left = () => {
      const r = end - Date.now();
      if (r <= 0) throw new Error(`deadline ${TRIAL}ms exceeded`);
      return r;
    };
    try {
      await page.waitForFunction(() => window.__fandheTest.nextTick() === 'null', null, { timeout: left() });
      if ((await page.getAttribute('#pane-tab-ops', 'aria-selected', { timeout: left() })) !== 'true') {
        await page.click('#pane-tab-ops', { timeout: left() });
      }
      await page.locator(NEXT).click({ trial: true, timeout: left() });
    } catch (err) {
      faults.push(`${current} ${NEXT}`);
      throw new Fault(err.message);
    }
    await measure(current, 'chapter-end');
  };

  let stopped = null;
  try {
    await journey(page, d, '360px', L, 'main/st-2-1', { chaptered: true, onStep, beforeNext, from: 'main/st-1-1' });
  } catch (err) {
    if (!(err instanceof Fault)) {
      assert.fail(`journey stopped at ${current}: ${err.message.split('\n')[0]}; screen=${JSON.stringify(screen)}`);
    }
    stopped = err.message;
  }
  if (stopped === null) {
    const e = await engine(page);
    L.check('end', 'main/st-2-1 に入った', e.current === 'main/st-2-1');
    L.check('end', 'CH-1 の 6 Step がすべて達成', ['1', '2', '3', '4', '5', '6']
      .every((n) => e.stateWithoutLog.run.slices.main?.status?.[`main/st-1-${n}`] === 'achieved'));
    L.check('end', 'エンジンの警告・無視が 0 件', e.log.filter((r) => r.kind === 'warning' || r.kind === 'ignored').length === 0);
    const s = summarize(rec);
    L.check('end', 'ページ内のエラー・CSP 違反が 0 件', s.pageErrors === 0 && s.csp === 0);
  }
  return {
    L, faults, screen, probes, points, stopped,
  };
}

test('幅 360px で CH-1 を s-1-1 から模範解答で通すと、操作の欠けが 0 件で流れの確認がすべて通る', { timeout: 300000 }, async () => {
  await withServer({ dir: process.env.FANDHE_WEB_TEST_DIR, base: BASE }, async (srv) => {
    const r = await run(srv);
    console.log(`diagnostic 360px CH-1: flow=${r.L.summary()} probes=${r.probes} points=${r.points} faults=${r.faults.length} screen=${r.screen.length}`);
    assert.deepEqual(r.faults, [], `operation faults (step, target): ${r.stopped}`);
    assert.deepEqual(r.L.failed(), [], 'flow checks');
    // journey の CH-1 の 18 項目と、開始点・終わりの 5 項目（docs/testing.md 5.532）。
    assert.equal(r.L.items.length, 23, 'flow checks count');
    // 模範解答の操作の対象 21 個（送信 7 回は入力欄と送信ボタンの 2 個ずつ・指す行 2・選択肢 3・Esc の前の入力欄 1・「次の章へ進む」1）。判定が素通りで減っていないこと。
    assert.equal(r.probes, 21, 'probed targets');
    // 入力待ち 6 時点・確認待ち 4 時点・章の終わり 1 時点。
    assert.equal(r.points, 11, 'measured screen states');
    assert.deepEqual(r.screen, [], 'horizontal scroll and targets smaller than 24x24');
  });
});

// 負の対照: (1) が素通りでないこと。送信ボタンと同じ位置・大きさの覆いを置くと、表示はされていてもポインターを受けないため、
// st-1-1 の最初の送信で欠けに数えて止まる。
test('対照: 送信ボタンを覆うと、st-1-1 の送信ボタンが操作の欠けになる', { timeout: 120000 }, async () => {
  await withServer({ dir: process.env.FANDHE_WEB_TEST_DIR, base: BASE }, async (srv) => {
    const r = await run(srv, (sel) => {
      const btn = document.querySelector(sel);
      btn.parentElement.style.position = 'relative';
      const cover = document.createElement('div');
      cover.style.position = 'absolute';
      cover.style.zIndex = '10';
      cover.style.left = `${btn.offsetLeft}px`;
      cover.style.top = `${btn.offsetTop}px`;
      cover.style.width = `${btn.offsetWidth}px`;
      cover.style.height = `${btn.offsetHeight}px`;
      btn.parentElement.append(cover);
    });
    assert.deepEqual(r.faults, [`main/st-1-1 ${SUBMIT}`], `covered submit button: ${r.stopped}`);
    // 見えない・無効・不在ではなく、ポインターを受けない理由で止まったこと。
    assert.match(r.stopped, /intercepts pointer events/, 'stopped because the cover intercepts pointer events');
  });
});
