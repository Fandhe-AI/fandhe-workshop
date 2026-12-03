// 上部の「…」のメニューと履歴の折りたたみと、Step に入ったときに画面を動かさないことの試験（#2293・#2294。#2277 の批評の 7・8 番）。
//
// 呼び出し元は `make test-browser`（scripts/test-browser.sh）である。試験の設定（TEST_HOOKS=1）の
// `?fixture=ch0-3-chapters&start=s-1-1`（入力欄のある Step）を開き、DOM と寸法だけで観察する。
// 判定の範囲:
//   F0 幅 1280px・360px で「…」のメニューは閉じていて中が見えず、開くと 復習・履歴・OS の選択・チェックポイントの一覧 が
//      この順に画面の幅に収まって並び、「復習」にフォーカスが入る。中の Esc はメニューを閉じて開くボタンへフォーカスを戻すだけで、
//      エンジンのログを増やさない（停止・取り消しにしない）。外側を押しても閉じる
//   F1 メニューを開いた直後、履歴（書き出し・読み込み・削除）は閉じた折りたたみ（details）の中にあり、
//      開閉（summary）だけが見えて 3 操作は見えない。開閉を押すと 3 操作が見え、削除は最後の子で、書き出しと枠の線の形が違う。Enter でも開く
//   F2 幅 360px で「開いたヒント N / M」とヒントのボタンの文字の縦の中心の差が 1px 以下。幅 1280px では、開くまで数を出さず、開くと出る（#2365）
//   F3 幅 360px・高さ 400px（入力欄が最初の画面の外に出る高さ。前提として確かめる）で開いた直後、入力欄にフォーカスがあり、
//      scrollY が 0 のままで Step の題が画面に収まる。1 文字打つと、ブラウザが欄を画面に入れる
//   F4 強制の配色（forced-colors）でも、「…」のボタンに絵が描かれる（隠したときと画像が違う）
// 限界: Chromium だけ。試験用の教材（実教材の本文の長さではない）。F3 の高さは入力欄が画面外になる条件を作るための値で、
//   実機の高さの網羅ではない。打った後の位置はブラウザの既定の動きに任せ、どこまで動くかは判定しない（欄が画面に入るかだけ）。
// 範囲外: 帯のそれ以外の部品の並び・Step を進めた後のスクロール位置・960px 未満のタブの切り替え（shell-tabs）・
//   折りたたみを開いた後の 360px での欠け（shell-narrow の N1〜N5）。
// 入力: FANDHE_WEB_TEST_DIR（TEST_HOOKS=1）。未設定・不在は失敗にする。
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import {
  launchBrowser, channelFromEnv, withServer, openPage, summarize, waitMounted, HISTORY_OPS, HISTORY_TOGGLE, openMenu, MENU, MENU_TOGGLE,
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

for (const width of [1280, 360]) {
  test(`F0 幅 ${width}px: メニューは閉じていて、開くと 4 つが並び、Esc と外側のクリックで閉じる（#2365）`, async () => {
    await withServer({ dir: process.env.FANDHE_WEB_TEST_DIR, base: BASE }, async (srv) => {
      const { page, context, rec } = await open(srv, { width, height: 800 });
      const engineLog = () => page.evaluate(() => JSON.parse(window.__fandheTest.stateJson()).engine.log.length);
      const focused = (sel) => page.waitForFunction((q) => document.activeElement === document.querySelector(q), sel, { timeout: 5000 });
      await page.click('[data-testid="checkpoint-save"]');
      const items = ['review-open', 'history-toggle', 'os-select', 'checkpoint-restore'];
      for (const id of items) assert.equal(await page.locator(`[data-testid="${id}"]`).isVisible(), false, `${id} は閉じている間は見えない`);

      await openMenu(page, { keyboard: true });
      await focused('[data-testid="review-open"]');
      const boxes = await Promise.all(items.map((id) => page.locator(`${MENU} [data-testid="${id}"]`).boundingBox()));
      assert.ok(boxes.every((b) => b && b.x >= 0 && b.x + b.width <= width), JSON.stringify(boxes));
      const tops = boxes.map((b) => b.y);
      assert.deepEqual([...tops].sort((a, b) => a - b), tops, '並びの順');

      const log = await engineLog();
      await page.keyboard.press('Escape');
      await page.locator(MENU).waitFor({ state: 'hidden' });
      await focused(MENU_TOGGLE);
      assert.equal(await engineLog(), log, 'メニューの中の Esc はエンジンに届かない');

      await openMenu(page);
      await page.mouse.click(2, 790);
      await page.locator(MENU).waitFor({ state: 'hidden' });
      assertClean(rec);
      await context.close();
    });
  });

  test(`F1 幅 ${width}px: 履歴は閉じた折りたたみで、開くと 3 操作が見え削除が最後になる（#2293）`, async () => {
    await withServer({ dir: process.env.FANDHE_WEB_TEST_DIR, base: BASE }, async (srv) => {
      const { page, context, rec } = await open(srv, { width, height: 800 });
      await openMenu(page);
      assert.equal(await page.locator(HISTORY_OPS).evaluate((el) => el.tagName), 'DETAILS', '履歴の入れ物は details');
      assert.equal(await page.locator(HISTORY_OPS).evaluate((el) => el.open), false, '開いた直後は閉じている');
      assert.equal(await page.locator(HISTORY_TOGGLE).innerText(), '履歴');
      assert.equal(await shown(page, HISTORY_TOGGLE), true, '開閉は見える');
      for (const sel of OPS) assert.equal(await shown(page, sel), false, `${sel} は閉じている間は見えない`);

      await page.locator(HISTORY_TOGGLE).click();
      await page.locator(OPS[0]).waitFor({ state: 'visible' });
      for (const sel of OPS) assert.equal(await shown(page, sel), true, `${sel} は開くと見える`);
      assert.equal(
        await page.locator('.sh-history-body').evaluate((el) => el.lastElementChild?.querySelector('button')?.getAttribute('data-testid')),
        'shell-delete',
        '削除は最後の子',
      );
      const border = (sel) => page.locator(sel).evaluate((el) => getComputedStyle(el).borderTopStyle);
      assert.notEqual(await border('.sh-history-delete'), await border(OPS[0]), '削除と書き出しの枠の線の形が違う');

      await page.locator(HISTORY_TOGGLE).click();
      await page.locator(OPS[0]).waitFor({ state: 'hidden' });
      await page.locator(HISTORY_TOGGLE).focus();
      await page.keyboard.press('Enter');
      await page.locator(OPS[0]).waitFor({ state: 'visible' });
      assertClean(rec);
      await context.close();
    });
  });

  test(`F2 幅 ${width}px: ${width >= 960 ? '開いたヒントの数は、開くまで出さない（#2365）' : '開いたヒントの数とヒントのボタンの文字の縦の中心がそろう（#2293）'}`, async () => {
    await withServer({ dir: process.env.FANDHE_WEB_TEST_DIR, base: BASE }, async (srv) => {
      const { page, context, rec } = await open(srv, { width, height: 800 });
      // 入れ物の箱は flex の既定（stretch）でボタンの高さに伸びるため、箱でなく文字（Range）の位置で測る。
      const mid = (sel) => page.locator(sel).evaluate((el) => {
        const range = document.createRange();
        range.selectNodeContents(el);
        const r = range.getBoundingClientRect();
        return r.top + r.height / 2;
      });
      if (width >= 960) {
        assert.equal(await page.locator('[data-testid="hint-status"]').isVisible(), false);
        await page.locator('[data-testid="hint-open"]').click();
        await page.locator('[data-testid="hint-status"]').waitFor({ state: 'visible' });
        assertClean(rec);
        await context.close();
        return;
      }
      const status = await mid('[data-testid="hint-status"]');
      const button = await mid('[data-testid="hint-open"]');
      assert.ok(Math.abs(status - button) <= 1, `縦の中心の差 ${Math.abs(status - button)}px が 1px 以下`);
      assertClean(rec);
      await context.close();
    });
  });
}

test('F4 強制の配色でも「…」のボタンが見える（#2365）', async () => {
  await withServer({ dir: process.env.FANDHE_WEB_TEST_DIR, base: BASE }, async (srv) => {
    const { page, context, rec } = await open(srv, { width: 1280, height: 800 });
    await page.emulateMedia({ forcedColors: 'active' });
    const clip = await page.locator(MENU_TOGGLE).boundingBox();
    const drawn = await page.screenshot({ clip });
    await page.locator(MENU_TOGGLE).evaluate((e) => { e.style.visibility = 'hidden'; });
    assert.equal(drawn.equals(await page.screenshot({ clip })), false, 'the button draws nothing in forced colors');
    assertClean(rec);
    await context.close();
  });
});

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
