// 案内レベルの切り替えが、画面の再読み込みの後も同じ水準で続くことの試験（TASK-308 2/2。GUIDE-16・D-158）。
//
// 判定の範囲: 試験の設定（TEST_HOOKS=1。教材 `min-3step`）の画面で、試験用の口 `raw-trigger` から `Control::SetGuidance` を
//   B → C の順に送り、(1) 再読み込みの後の水準が C、(2) その後に本物の入力欄から 1 手を送っても C、(3) もう一度再読み込みしても C で、
//   保存先の履歴に切り替えが 2 件残ることを、CSP あり・なしで確かめる。対照として、切り替えの前の水準が A であることを見る。
// 限界: 画面に切り替えの部品は無い（D-135）ため、切り替えだけは試験用の口で送る。水準は試験用の状態の書き出し（`stateJson`）で読み、
//   水準による表示の違いは見ない（`step-body.test.mjs` と native の `step_body_host.rs` の担当）。Chromium だけ。
// 範囲外: 書き出し・読み込みの経路（core の `guidance_history.rs`）、host の層の同じ往復（web の `guidance_reload_host.rs`）。
// 入力: FANDHE_WEB_TEST_DIR（TEST_HOOKS=1）。未設定・不在は skip にせず失敗にする。
// 試験の出力・失敗の文に、保存した値を出さない（件数と水準の記号だけを出す）。
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import {
  launchBrowser, channelFromEnv, withServer, withCspMode, openPage, waitMounted, summarize,
} from './harness.mjs';

const BASE = '/fandhe-guidance-reload/';
const PACK = 'min-3step';
const START = 's-1';
const RAW = '[data-testid="raw-trigger"]';
const INPUT = '[data-testid="draft-input"]';
const SUBMIT = '[data-testid="submit-input"]';
const ACCEPTED = '/make-note first-note';

let browser;

before(async () => {
  const dir = process.env.FANDHE_WEB_TEST_DIR;
  assert.ok(dir && fs.statSync(dir, { throwIfNoEntry: false })?.isDirectory(), 'FANDHE_WEB_TEST_DIR must point to a web directory built with TEST_HOOKS=1');
  browser = await launchBrowser({ channel: channelFromEnv() });
});

after(async () => {
  if (browser) await browser.close();
});

const engine = async (page) => JSON.parse(await page.evaluate(() => window.__fandheTest.stateJson())).engine;
const level = async (page) => (await engine(page)).stateWithoutLog.run.guidance_level;

async function setGuidance(page, l) {
  await page.evaluate(([sel, json]) => {
    const el = document.querySelector(sel);
    el.setAttribute('data-payload', json);
    el.click();
  }, [RAW, JSON.stringify({ control: { set_guidance: l } })]);
  await page.waitForFunction((want) => JSON.parse(window.__fandheTest.stateJson()).engine.stateWithoutLog.run.guidance_level === want, l);
}

async function reload(page) {
  await page.reload();
  await waitMounted(page);
  assert.equal((await engine(page)).bootKind, 'restored');
}

// 保存先の履歴に残る切り替えの件数（値は出さない）。
const savedSwitches = (page) => page.evaluate(([p, s]) => {
  const v = localStorage.getItem(window.__fandheTest.storageKey(p, s));
  return v === null ? null : v.split('"set_guidance"').length - 1;
}, [PACK, START]);

function clean(rec) {
  const s = summarize(rec);
  const detail = JSON.stringify(s);
  assert.equal(s.csp, 0, detail);
  assert.equal(s.pageErrors, 0, detail);
  assert.equal(s.consoleErrors, 0, detail);
}

for (const csp of [true, false]) {
  const label = csp ? 'あり' : 'なし';

  test(`切り替えた案内レベルが再読み込みと次の操作の後も続く（CSP ${label}）`, async () => {
    await withCspMode({ dir: process.env.FANDHE_WEB_TEST_DIR, csp }, (dir) => withServer({ dir, base: BASE }, async (srv) => {
      const { page, context, rec } = await openPage(browser, { origin: srv.origin });
      await page.goto(srv.url);
      await waitMounted(page);
      assert.equal(await level(page), 'A', 'control: the level before switching');

      await setGuidance(page, 'B');
      await setGuidance(page, 'C');
      await reload(page);
      assert.equal(await level(page), 'C', 'after the first reload');

      await page.fill(INPUT, ACCEPTED);
      await page.click(SUBMIT);
      await page.waitForFunction((sel) => document.querySelector(sel).value === '', INPUT);
      await page.waitForFunction(() => window.__fandheTest.nextTick() === 'null');
      assert.equal(await level(page), 'C', 'after an input');

      await reload(page);
      assert.equal(await level(page), 'C', 'after the second reload');
      assert.equal(await savedSwitches(page), 2, 'both switches stay in ops');
      clean(rec);
      await context.close();
    }));
  });
}
