// 復習画面を配信する設定の画面で開いて戻る試験（#1096。docs/testing.md 5.579）。呼び出し元は make test-browser。
//
// 判定の範囲: CH-0〜CH-3 の 20 Step を画面の操作だけで通した後、幅 1280px・360px で上部の「復習」を押すと
//   1. Step ごとに 3 つの枠（入力・左の変化・確認結果）が並び、教材の画面は見えず、「教材に戻る」が見える
//   2. axe の違反が 0 件、ページの横スクロールが無く、ボタンが 24×24 CSS ピクセル以上
//   3. 「教材に戻る」と Esc のどちらでも、開く前の教材の画面に戻り、フォーカスはボタンに残る
//   4. 本文へ Tab で移ってから Esc で閉じると、フォーカスはボタンに戻る
// CH-1 の終わりでは、1280px・360px で「この章を振り返る」を押すと
//   5. 同じ復習画面が、CH-1 の最初の枠の頭が見える位置から始まる
//   6. 「教材に戻る」と Esc のどちらでも、押したボタンが画面内にあってフォーカスを持つ
// 限界: Chromium だけ。枠の中の文字は crates/web/tests/review_screen_host.rs が確かめる。
// 範囲外: 復習を開いたままの削除（delete-outcome.test.mjs の「復習中」）。
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import { launchBrowser, channelFromEnv } from './harness.mjs';
import { runAxe, withDeliveryPage } from './axe.mjs';
import { NEXT, journey, ledger, install, mouseDriver } from './ch0-3-journey.mjs';
import { ORDER, domObserver03 } from './author-preview.mjs';

const TOGGLE = '[data-testid="review-toggle"]';
const STEP = '[data-testid="review-step"]';
const PANES = '.sh-panes';
const CHAPTER = '[data-testid="review-chapter"]';
let browser;

before(async () => { browser = await launchBrowser({ channel: channelFromEnv() }); });
after(async () => { await browser?.close(); });

// CH-1 の終わりで「この章を振り返る」を押して戻る。journey の章の境目（「次の章へ進む」を押す前）で呼ぶ。
async function reviewChapter(page) {
  for (const width of [1280, 360]) {
    await page.setViewportSize({ width, height: 800 });
    if (width === 360) await page.getByRole('tab', { name: '操作' }).click();
    assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth), `${width}px で横スクロールが無い`);
    const box = await page.locator(CHAPTER).boundingBox();
    assert.ok(box.width >= 24 && box.height >= 24, JSON.stringify(box));
    assert.deepEqual((await runAxe(page)).violations, [], `${width}px`);
    for (const close of [() => page.click(TOGGLE), () => page.keyboard.press('Escape')]) {
      await page.click(CHAPTER);
      await page.locator(STEP).first().waitFor();
      const seen = await page.evaluate(([step, n]) => {
        const s = document.querySelectorAll(step)[n];
        const top = s.parentElement.getBoundingClientRect().top;
        return { from: s.getBoundingClientRect().top - top, height: s.parentElement.clientHeight, scrolled: s.parentElement.scrollTop };
      }, [STEP, ORDER.indexOf('main/st-1-1')]);
      assert.ok(seen.scrolled > 0 && seen.from > -1 && seen.from < seen.height / 2, `${width}px で章の最初の枠から始まる: ${JSON.stringify(seen)}`);
      await close();
      await page.locator(PANES).waitFor();
      await page.waitForFunction((sel) => {
        const el = document.querySelector(sel);
        const b = el.getBoundingClientRect();
        return el === document.activeElement && b.top >= 0 && b.bottom <= window.innerHeight;
      }, CHAPTER, { timeout: 5000 }).catch(() => assert.fail(`${width}px で閉じた後、押したボタンの位置に戻らない`));
    }
  }
  await page.setViewportSize({ width: 1280, height: 800 });
}

test('復習を開くと Step ごとに 3 つの枠が並び、教材に戻れる（#1096）', { timeout: 300000 }, async () => {
  await withDeliveryPage(browser, { width: 1280, height: 800 }, async (page) => {
    await install(page);
    await journey(page, mouseDriver(page), 'review-screen', ledger(), null, {
      chaptered: true,
      observe: domObserver03(),
      beforeNext: async (last) => {
        await page.locator(NEXT).waitFor();
        if (last === 'main/st-1-6') await reviewChapter(page);
      },
    });
    for (const width of [1280, 360]) {
      await page.setViewportSize({ width, height: 800 });
      const lesson = await page.locator(PANES).innerText();
      await page.click(TOGGLE);
      await page.locator(STEP).first().waitFor();
      assert.deepEqual(
        await page.$$eval(STEP, (els) => els.map((el) => [...el.querySelectorAll('dt')].map((t) => t.textContent))),
        ORDER.map(() => ['入力', '左の変化', '確認結果']),
      );
      assert.equal(await page.locator(PANES).isVisible(), false, '教材の画面は見えない');
      assert.equal(await page.innerText(TOGGLE), '教材に戻る');
      assert.deepEqual((await runAxe(page)).violations, [], `${width}px`);
      assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth), `${width}px で横スクロールが無い`);
      const box = await page.locator(TOGGLE).boundingBox();
      assert.ok(box.width >= 24 && box.height >= 24, JSON.stringify(box));

      for (const key of ['Enter', 'Escape']) {
        if (key === 'Escape') await page.keyboard.press('Enter');
        await page.locator(STEP).first().waitFor();
        await page.keyboard.press(key);
        await page.locator(PANES).waitFor();
        assert.equal(await page.locator(STEP).count(), 0);
        assert.equal(await page.locator(PANES).innerText(), lesson, `${key} で開く前の画面に戻る`);
        assert.ok(await page.locator(TOGGLE).evaluate((el) => el === document.activeElement), `${key} の後もフォーカスがボタンに残る`);
      }

      await page.keyboard.press('Enter');
      const body = page.locator('[data-testid="review-screen"] > [tabindex="0"]');
      await body.waitFor();
      // ボタンと本文の間にある上部の操作の数は場面で変わるため、本文に着くまで Tab を押す。
      const inBody = () => body.evaluate((el) => el === document.activeElement);
      for (let i = 0; i < 30 && !(await inBody()); i += 1) await page.keyboard.press('Tab');
      assert.ok(await inBody(), 'Tab で本文に着く');
      await page.keyboard.press('Escape');
      await page.locator(PANES).waitFor();
      await page.waitForFunction((sel) => document.activeElement === document.querySelector(sel), TOGGLE, { timeout: 5000 })
        .catch(() => assert.fail(`${width}px で本文から Esc で閉じた後、フォーカスがボタンに戻らない`));
    }
  });
});
