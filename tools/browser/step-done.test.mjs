// 完了の表示と「次へ」の画面の試験（#2365。docs/testing.md 5.587）。CSP あり・なし、幅 1280px・360px で流す。
//
// - 判定の範囲: 達成した Step の題のまま「次へ」が出てフォーカスが入ること（360px の「結果」のタブでは、見えるだけで動かさない。
//   spec の D-119）、表示の間の操作でログが増えないこと、復習の間は教材の画面ごと隠れ、閉じると残っていること、「次へ」の後の題と
//   フォーカス、再読み込みで消えて次の Step から始まること、「次へ」が「完了」と同じ行のすぐ右にあり、題の下・結果と端末の枠
//   （360px はタブ）のすぐ上にあること（#2516）、「次へ」を押した処理の中で右の主操作へ移り終え、その後に利用者が
//   自分で移ったフォーカスを奪わないこと（#2597）
// - 限界: Chromium だけ
// - 範囲外: 出す場面と出さない場面・保存と復帰と読み込み（crates/web/tests/step_done_host.rs）
//
// 入力: FANDHE_WEB_TEST_DIR（TEST_HOOKS=1）。未設定・不在は失敗にする。
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import {
  launchBrowser, channelFromEnv, withServer, withCspMode, openPage, waitMounted, collectSafety, nonZero, openReview,
} from './harness.mjs';
import {
  NEXT_STEP, DRAFT, CHOICE, T, choiceSel, rowSel, engine, activeMatches,
} from './ch0-3-journey.mjs';

const TITLE = '[data-testid="step-title"]';
let browser;

before(async () => {
  const dir = process.env.FANDHE_WEB_TEST_DIR;
  assert.ok(dir && fs.statSync(dir, { throwIfNoEntry: false })?.isDirectory(),
    'FANDHE_WEB_TEST_DIR must point to a web directory built with TEST_HOOKS=1');
  browser = await launchBrowser({ channel: channelFromEnv() });
});

after(async () => {
  if (browser) await browser.close();
});

// 「次へ」の置き場（#2516）。操作した場所（結果の行・端末の枠）の近くに出す。間の上限 48px は、行の余白とタブの上の空きの和より大きい値。
async function placement(page, narrow) {
  const r = await page.evaluate((n) => {
    const box = (q) => document.querySelector(q).getBoundingClientRect().toJSON();
    return {
      title: box('[data-testid="step-title"]'), done: box('[data-testid="step-done"] > p'), next: box('[data-testid="next-step"]'),
      panes: box(n ? '[data-testid="pane-tabs"]' : '.sh-panes'),
    };
  }, narrow);
  const detail = JSON.stringify(r);
  assert.ok(Math.min(r.next.bottom, r.done.bottom) - Math.max(r.next.top, r.done.top) > 0, `「完了」と同じ行: ${detail}`);
  assert.ok(r.next.left >= r.done.right && r.next.left - r.done.right <= 32, `「完了」のすぐ右: ${detail}`);
  assert.ok(r.title.bottom <= r.next.top && r.next.bottom <= r.panes.top && r.panes.top - r.next.bottom <= 48, `題の下・操作の領域のすぐ上: ${detail}`);
}

const focused = (page, sel) => page.waitForFunction((s) => document.activeElement?.matches(s), sel, { timeout: T });

async function scene(page, narrow) {
  const tab = (name) => (narrow ? page.click(`#pane-tab-${name}`, { timeout: T }) : null);
  await tab('ops');
  const first = await page.textContent(TITLE);
  await page.click(choiceSel('opt-right'), { timeout: T });
  await tab('artifacts');
  await page.click(rowSel('cards/notice'), { timeout: T });
  await page.waitForSelector(NEXT_STEP, { state: 'attached', timeout: T });
  assert.equal((await engine(page)).current, 'main/st-0-2a', '記録は次の Step にいる');
  if (narrow) {
    assert.equal(await page.isVisible(NEXT_STEP), true, '「結果」のタブのまま見える');
    assert.equal(await activeMatches(page, NEXT_STEP), false, '「結果」のタブではフォーカスを動かさない');
    await tab('ops');
    await page.focus(NEXT_STEP);
  } else {
    await focused(page, NEXT_STEP);
  }
  assert.equal(await page.textContent(TITLE), first, '題は達成した Step のまま');
  await placement(page, narrow);

  // 受け付けない操作の後に状態を読み、ログが同じことで確かめる。
  const { logLen } = await engine(page);
  await page.keyboard.press('Escape');
  await page.fill(DRAFT, '/help');
  await page.press(DRAFT, 'Enter');
  assert.equal((await engine(page)).logLen, logLen, 'ログが増えない');
  await page.fill(DRAFT, '');

  await openReview(page);
  const lesson = page.locator('[data-testid="step-text"], .sh-panes, .sh-chapter-end, .sh-checkpoint, .sh-hint, [data-testid="pane-tabs"]');
  const leaked = await lesson.evaluateAll((els) => els.flatMap((el) => [el, ...el.querySelectorAll('*')]).filter((el) => el.checkVisibility()).map((el) => el.outerHTML.slice(0, 80)));
  assert.deepEqual(leaked, [], '復習の間は教材の画面が見えない');
  await page.keyboard.press('Escape');
  await page.waitForSelector(NEXT_STEP, { state: 'visible', timeout: T });
  assert.equal(await activeMatches(page, NEXT_STEP), false, '復習を閉じるとフォーカスは開閉のボタンへ戻る');

  await page.focus(NEXT_STEP);
  await page.keyboard.press('Enter');
  await page.waitForSelector(NEXT_STEP, { state: 'detached', timeout: T });
  const second = await page.textContent(TITLE);
  assert.notEqual(second, first);
  await focused(page, `${DRAFT}, ${CHOICE}`);
  return second;
}

async function reloaded(page, narrow, second) {
  if (narrow) await page.click('#pane-tab-ops', { timeout: T });
  await page.click(choiceSel('opt-right'), { timeout: T });
  if (narrow) await page.click('#pane-tab-artifacts', { timeout: T });
  await page.click(rowSel('cards/notice'), { timeout: T });
  await page.waitForSelector(NEXT_STEP, { state: 'attached', timeout: T });
  await page.reload();
  await waitMounted(page);
  assert.equal(await page.locator(NEXT_STEP).count(), 0, '再読み込みで消える');
  assert.equal(await page.textContent(TITLE), second, '次の Step の画面から始まる');
}

// 「次へ」を押した処理（click の配送と描画と、その中で積んだ microtask）が終わった時点で右の主操作へ移り終え、
// その後に自分で左の行へ移ったフォーカスが、遅れて奪われないこと（#2597）。
// microtask は積んだ順に走るため、click の後に積んだ待ちが解けた時点で、画面が積んだ移動は済んでいる。
// 後のタイマーの待ちは、遅延 0 で予約された移動が残っていれば走らせるためのもの（「起きない」の時間は決めない）。
async function keepsOwnFocus(page) {
  await page.click(choiceSel('opt-right'), { timeout: T });
  await page.click(rowSel('cards/notice'), { timeout: T });
  await focused(page, NEXT_STEP);
  return page.evaluate(async ([next, row]) => {
    const name = () => document.activeElement?.dataset.row ?? document.activeElement?.dataset.testid;
    document.querySelector(next).click();
    await Promise.resolve();
    const entered = name();
    document.querySelector(row).focus();
    await new Promise((resolve) => { setTimeout(resolve, 0); });
    return { entered, later: name() };
  }, [NEXT_STEP, rowSel('cards/notice')]);
}

for (const csp of [true, false]) {
  test(`「次へ」の後に自分で移ったフォーカスを奪わない（CSP ${csp ? 'あり' : 'なし'}）`, async () => {
    await withCspMode({ dir: process.env.FANDHE_WEB_TEST_DIR, csp }, (dir) => withServer({ dir, base: '/fandhe-step-done/' }, async (srv) => {
      const { page, context, rec } = await openPage(browser, { origin: srv.origin, viewport: { width: 1280, height: 800 } });
      await page.goto(`${srv.url}?fixture=ch0-3`);
      await waitMounted(page);
      assert.deepEqual(await keepsOwnFocus(page), { entered: 'choice-btn', later: 'cards/notice' },
        '押した処理の中で右の主操作へ移り、その後に自分で移った行に残る');
      assert.deepEqual(nonZero(await collectSafety(page, rec)), []);
      await context.close();
    }));
  });

  for (const width of [1280, 360]) {
    test(`完了の表示と「次へ」（幅 ${width}px・CSP ${csp ? 'あり' : 'なし'}）`, async () => {
      await withCspMode({ dir: process.env.FANDHE_WEB_TEST_DIR, csp }, (dir) => withServer({ dir, base: '/fandhe-step-done/' }, async (srv) => {
        const run = async (fn) => {
          const { page, context, rec } = await openPage(browser, { origin: srv.origin, viewport: { width, height: 800 } });
          await page.goto(`${srv.url}?fixture=ch0-3`);
          await waitMounted(page);
          const out = await fn(page);
          assert.deepEqual(nonZero(await collectSafety(page, rec)), []);
          await context.close();
          return out;
        };
        const second = await run((page) => scene(page, width === 360));
        await run((page) => reloaded(page, width === 360, second));
      }));
    });
  }
}
