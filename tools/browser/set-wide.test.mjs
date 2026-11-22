// 画面の幅が 960px 以上かを web に届ける口の試験（#2214。SHELL-1・BUILD-6）。
//
// 試験の設定の web をサブパスで配り、`?fixture=ch0-3-chapters` で開いて、ホストに届いた値（`stateJson` の engine.wide）が
// 開いた時点の幅と、959px・960px をまたぐ両方向の変化のたびに app.css の境目（960px 以上で 2 列）と一致することを確かめる。
// 配送は set_timeout(0) を通るため、値が揃うまで待つ。ページ内エラー・CSP の違反は 0 件。
//
// 入力: 環境変数 FANDHE_WEB_TEST_DIR（TEST_HOOKS=1 で tools/build-web.sh が出力したディレクトリ）。未設定・不在は失敗にする。
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import {
  launchBrowser, channelFromEnv, withServer, openPage, summarize, waitMounted,
} from './harness.mjs';

const BASE = '/fandhe-set-wide/';
const QUERY = '?fixture=ch0-3-chapters';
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

// ホストに届いた幅が want になるまで待つ。2 列の見た目（tablist が隠れるか）も同じ側であることを確かめる。
async function expectWide(page, want, label) {
  await page.waitForFunction(
    (w) => JSON.parse(window.__fandheTest.stateJson()).engine?.wide === w,
    want,
    { timeout: 10000 },
  ).catch(() => {});
  const got = await page.evaluate(() => ({
    wide: JSON.parse(window.__fandheTest.stateJson()).engine?.wide,
    tabsHidden: getComputedStyle(document.querySelector('[data-testid="pane-tabs"]')).display === 'none',
  }));
  assert.deepEqual(got, { wide: want, tabsHidden: want }, label);
}

for (const [start, steps] of [
  [1280, [[959, false], [960, true], [360, false], [1280, true]]],
  [959, [[960, true], [959, false]]],
]) {
  test(`幅 ${start}px で開いた値と、959px・960px をまたぐ変化のたびの値がホストに届く`, async () => {
    await withServer({ dir: process.env.FANDHE_WEB_TEST_DIR, base: BASE }, async (srv) => {
      const { page, context, rec } = await openPage(browser, { origin: srv.origin, viewport: { width: start, height: 800 } });
      try {
        await page.goto(`${srv.url}${QUERY}`);
        await waitMounted(page);
        await expectWide(page, start >= 960, `open at ${start}px`);
        for (const [w, want] of steps) {
          await page.setViewportSize({ width: w, height: 800 });
          await expectWide(page, want, `resize to ${w}px`);
        }
        const s = summarize(rec);
        assert.equal(s.pageErrors, 0, JSON.stringify(s));
        assert.equal(s.csp, 0, JSON.stringify(s));
      } finally {
        await context.close();
      }
    });
  });
}
