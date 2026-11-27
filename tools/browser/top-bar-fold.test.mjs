// 上部の帯の履歴の折りたたみと、Step に入ったときに画面を動かさないことの試験（#2293・#2294。#2277 の批評の 7・8 番）。
//
// 呼び出し元は `make test-browser`（scripts/test-browser.sh）である。試験の設定（TEST_HOOKS=1）の
// `?fixture=ch0-3-chapters&start=s-1-1`（入力欄のある Step）を開き、DOM と寸法だけで観察する。
// 判定の範囲:
//   F1 幅 1280px・360px で開いた直後、履歴（書き出し・読み込み・削除）は閉じた折りたたみ（details）の中にあり、
//      開閉（summary）だけが見えて 3 操作は見えない。帯の高さは開閉の 1 行分（開閉の高さ + 24px 以下）。
//      開閉を押すと 3 操作が見え、削除は最後の子で、書き出しと枠の線の形が違う。Enter でも開く
//   F2 幅 1280px・360px で「開いたヒント N / M」とヒントのボタンの文字の縦の中心の差が 1px 以下
//   F3 幅 360px・高さ 400px（入力欄が最初の画面の外に出る高さ。前提として確かめる）で開いた直後、入力欄にフォーカスがあり、
//      scrollY が 0 のままで Step の題が画面に収まる。1 文字打つと、ブラウザが欄を画面に入れる
// 限界: Chromium だけ。試験用の教材（実教材の本文の長さではない）。F3 の高さは入力欄が画面外になる条件を作るための値で、
//   実機の高さの網羅ではない。打った後の位置はブラウザの既定の動きに任せ、どこまで動くかは判定しない（欄が画面に入るかだけ）。
// 範囲外: 帯のそれ以外の部品の並び・Step を進めた後のスクロール位置・960px 未満のタブの切り替え（shell-tabs）・
//   折りたたみを開いた後の 360px での欠け（shell-narrow の N1〜N5）。
// 入力: FANDHE_WEB_TEST_DIR（TEST_HOOKS=1）。未設定・不在は失敗にする。
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import {
  launchBrowser, channelFromEnv, withServer, openPage, summarize, waitMounted, HISTORY_OPS, HISTORY_TOGGLE,
} from './harness.mjs';

const BASE = '/fandhe-top-bar-fold/';
const QUERY = '?fixture=ch0-3-chapters&start=s-1-1';
const INPUT = '[data-testid="draft-input"]';
const TITLE = '[data-testid="step-title"]';
const OPS = ['[data-testid="shell-export"]', '.sh-import-label', '[data-testid="shell-delete"]'];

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

async function open(srv, viewport) {
  const opened = await openPage(browser, { origin: srv.origin, viewport });
  await opened.page.goto(`${srv.url}${QUERY}`);
  await waitMounted(opened.page);
  return opened;
}

function assertClean(rec) {
  const s = summarize(rec);
  const detail = JSON.stringify(rec);
  assert.equal(s.csp, 0, detail);
  assert.equal(s.pageErrors, 0, detail);
  assert.equal(s.consoleErrors, 0, detail);
}

// 閉じた details の中身は Chrome では box が残るため、getClientRects でなく checkVisibility で見えるかを測る。
const shown = (page, sel) => page.locator(sel).evaluate((el) => el.checkVisibility() && el.getClientRects().length > 0);
const height = (page, sel) => page.locator(sel).evaluate((el) => el.getBoundingClientRect().height);

for (const width of [1280, 360]) {
  test(`F1 幅 ${width}px: 履歴は閉じた折りたたみで、開くと 3 操作が見え削除が最後になる（#2293）`, async () => {
    await withServer({ dir: process.env.FANDHE_WEB_TEST_DIR, base: BASE }, async (srv) => {
      const { page, context, rec } = await open(srv, { width, height: 800 });
      assert.equal(await page.locator(HISTORY_OPS).evaluate((el) => el.tagName), 'DETAILS', '履歴の入れ物は details');
      assert.equal(await page.locator(HISTORY_OPS).evaluate((el) => el.open), false, '開いた直後は閉じている');
      assert.equal(await page.locator(HISTORY_TOGGLE).innerText(), '履歴');
      assert.equal(await shown(page, HISTORY_TOGGLE), true, '開閉は見える');
      for (const sel of OPS) assert.equal(await shown(page, sel), false, `${sel} は閉じている間は見えない`);
      const bar = await height(page, HISTORY_OPS);
      const toggle = await height(page, HISTORY_TOGGLE);
      assert.ok(bar <= toggle + 24, `閉じた帯の高さ ${bar} が開閉の 1 行分（${toggle} + 24）以下`);

      await page.locator(HISTORY_TOGGLE).click();
      await page.locator(OPS[0]).waitFor({ state: 'visible' });
      for (const sel of OPS) assert.equal(await shown(page, sel), true, `${sel} は開くと見える`);
      assert.equal(
        await page.locator('.sh-history-body').evaluate((el) => el.lastElementChild?.getAttribute('data-testid')),
        'shell-delete',
        '削除は最後の子',
      );
      const border = (sel) => page.locator(sel).evaluate((el) => getComputedStyle(el).borderTopStyle);
      assert.notEqual(await border(OPS[2]), await border(OPS[0]), '削除と書き出しの枠の線の形が違う');

      await page.locator(HISTORY_TOGGLE).click();
      await page.locator(OPS[0]).waitFor({ state: 'hidden' });
      await page.locator(HISTORY_TOGGLE).focus();
      await page.keyboard.press('Enter');
      await page.locator(OPS[0]).waitFor({ state: 'visible' });
      assertClean(rec);
      await context.close();
    });
  });

  test(`F2 幅 ${width}px: 開いたヒントの数とヒントのボタンの文字の縦の中心がそろう（#2293）`, async () => {
    await withServer({ dir: process.env.FANDHE_WEB_TEST_DIR, base: BASE }, async (srv) => {
      const { page, context, rec } = await open(srv, { width, height: 800 });
      // 入れ物の箱は flex の既定（stretch）でボタンの高さに伸びるため、箱でなく文字（Range）の位置で測る。
      const mid = (sel) => page.locator(sel).evaluate((el) => {
        const range = document.createRange();
        range.selectNodeContents(el);
        const r = range.getBoundingClientRect();
        return r.top + r.height / 2;
      });
      const status = await mid('[data-testid="hint-status"]');
      const button = await mid('[data-testid="hint-open"]');
      assert.ok(Math.abs(status - button) <= 1, `縦の中心の差 ${Math.abs(status - button)}px が 1px 以下`);
      assertClean(rec);
      await context.close();
    });
  });
}

test('F3 幅 360px: Step に入ってフォーカスが欄へ移っても画面は動かず、題が見え、打つと欄が画面に入る（#2294）', async () => {
  await withServer({ dir: process.env.FANDHE_WEB_TEST_DIR, base: BASE }, async (srv) => {
    const { page, context, rec } = await open(srv, { width: 360, height: 400 });
    await page.waitForFunction((sel) => document.activeElement === document.querySelector(sel), INPUT);
    const at = () => page.evaluate(({ input, title }) => {
      const i = document.querySelector(input).getBoundingClientRect();
      const t = document.querySelector(title).getBoundingClientRect();
      return { y: window.scrollY, h: window.innerHeight, inTop: i.top, inBottom: i.bottom, tTop: t.top, tBottom: t.bottom };
    }, { input: INPUT, title: TITLE });
    const opened = await at();
    // 前提: 動かさなければ欄は最初の画面の外にある（ここが崩れると判定が素通りになる）。
    assert.ok(opened.y > 0 || opened.inTop >= opened.h, `前提: 欄が最初の画面の外 ${JSON.stringify(opened)}`);
    assert.equal(opened.y, 0, `開いた直後に画面が動かない ${JSON.stringify(opened)}`);
    assert.ok(opened.tTop >= 0 && opened.tBottom <= opened.h, `Step の題が画面に収まる ${JSON.stringify(opened)}`);

    await page.keyboard.type('/');
    await page.waitForFunction((sel) => {
      const r = document.querySelector(sel).getBoundingClientRect();
      return r.top < window.innerHeight && r.bottom > 0;
    }, INPUT);
    assert.equal(await page.inputValue(INPUT), '/');
    assertClean(rec);
    await context.close();
  });
});
