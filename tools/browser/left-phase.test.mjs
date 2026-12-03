// 左の成果物の、操作の前と後の切り替えを製品の画面で確かめる試験（#2390。ART-2。docs/testing.md 5.583）。
//
// 判定の範囲: 教材 crates/web/tests/data/product_view_pack を実物の `fandhe-pack compile` で IR にし、4 行ある状態で
// 承認する（1 行が変わり・1 行が消え・1 行が増え・2 行はそのまま）。
// - L1: 印が付くまで切り替えは見えない。承認の後は「後」が出て、「前」で印と指せる行が 0 件・行は承認の前と同じになり、
//   「後」で元に戻る。前後を 2 往復しても、根・入力欄・そのままの行・変わった行の要素が同じまま残る
// - L2: キーボード（Tab・Enter・Space）だけで切り替えられ、フォーカスがボタンに残り、名前でどちらを見ているかが分かる
// - L3: 幅 360px と 1280px で、前後のどちらも横にはみ出さず、24px 未満の操作対象が 0 件
// - 各試験で安全性の計数とページ内エラーが 0 件
// 限界: 「前」の中身と、いつ「後」に戻るかの組み合わせは native の crates/web/tests/left_phase.rs が見る。
// 入力: FANDHE_WEB_TEST_DIR（TEST_HOOKS=1）・FANDHE_PACK_BIN。未設定・不在は失敗にする。
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import {
  launchBrowser, channelFromEnv, packBinFromEnv, withServer, withCspMode, openPage, waitMounted, collectSafety, nonZero, summarize,
  observeNarrow,
} from './harness.mjs';

const PACK = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../crates/web/tests/data/product_view_pack');
const RAW = '[data-testid="raw-trigger"]';
const APPROVE = '[data-testid="approval-btn"][data-decision="approve"]';
const PHASE = '[data-testid="left-phase"]';
const COMPARE = '送信前と比べる';
const BACK = '送信後に戻る';
const LIST = '#app [data-testid="view-list"]:not([hidden])';
let browser;
let ir;

before(async () => {
  assert.ok(process.env.FANDHE_WEB_TEST_DIR, 'FANDHE_WEB_TEST_DIR is required');
  const r = spawnSync(packBinFromEnv(), ['compile', PACK], { encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 });
  assert.equal(r.status, 0, `compile exit ${r.status}`);
  ir = r.stdout;
  browser = await launchBrowser({ channel: channelFromEnv() });
});

after(async () => {
  if (browser) await browser.close();
});

const engine = (page) => page.evaluate(() => JSON.parse(window.__fandheTest.stateJson()).engine);
const button = (page, name) => page.getByRole('button', { name, exact: true });

// 成果物の行と印・指せる行の数。
const rows = (page) => page.evaluate((l) => {
  const list = document.querySelector(l);
  return {
    paths: [...list.querySelectorAll('[data-path]')].map((e) => e.dataset.path).sort(),
    marks: [...list.querySelectorAll('[data-mark]')].map((e) => e.dataset.mark).filter(Boolean).sort(),
    points: list.querySelectorAll('[data-action="ui"]').length,
  };
}, LIST);

// 承認して 4 行を出し、入り直して印を消してから、もう一度承認する。戻り値は 2 回目の承認の前の行。
async function withMarks({ csp = true, width = 1280 }, fn) {
  await withCspMode({ dir: process.env.FANDHE_WEB_TEST_DIR, csp }, (dir) => withServer({ dir, base: '/fandhe-left-phase/' }, async (srv) => {
    const { page, context, rec } = await openPage(browser, { origin: srv.origin, viewport: { width, height: 800 } });
    try {
      await page.goto(srv.url);
      await waitMounted(page);
      const { installCount } = await engine(page);
      assert.equal(await page.evaluate((t) => window.__fandheTest.loadIr(t), ir), true);
      await page.waitForFunction((n) => JSON.parse(window.__fandheTest.stateJson()).engine.installCount > n, installCount);
      const first = (await engine(page)).current;
      const phase = page.locator(PHASE);
      assert.equal(await phase.isVisible(), false, '印が無い間は見えない');
      await page.click(APPROVE);
      await page.waitForFunction((c) => JSON.parse(window.__fandheTest.stateJson()).engine.current !== c, first);
      const { current } = await engine(page);
      await page.evaluate(([sel, op]) => {
        const el = document.querySelector(sel);
        el.setAttribute('data-payload', op);
        el.click();
      }, [RAW, JSON.stringify({ control: { go_to: current } })]);
      await phase.waitFor({ state: 'hidden' });
      if (width < 960) await page.getByRole('tab', { name: /成果物/ }).click();
      await page.locator(`${LIST} [data-path]`).first().waitFor();
      const base = await rows(page);
      assert.deepEqual([base.paths.length, base.marks], [4, []]);
      if (width < 960) await page.getByRole('tab', { name: /操作/ }).click();
      await page.click(APPROVE);
      if (width < 960) await page.getByRole('tab', { name: /成果物/ }).click();
      await button(page, COMPARE).waitFor();
      await fn(page, base);
      const counts = await collectSafety(page, rec);
      assert.deepEqual(nonZero(counts), [], JSON.stringify(counts));
      assert.equal(summarize(rec).pageErrors, 0);
    } finally {
      await context.close();
    }
  }));
}

for (const csp of [true, false]) {
  test(`L1 前は印の無い元の行だけを出し、後に戻り、行の要素が残る（CSP ${csp ? 'あり' : 'なし'}）`, { timeout: 60000 }, async () => {
    await withMarks({ csp }, async (page, base) => {
      const after = await rows(page);
      assert.deepEqual(after.marks, ['add', 'change', 'remove']);
      assert.ok(after.points > 0, '対照: 後には指せる行がある');
      await page.evaluate((l) => {
        const row = (p) => document.querySelector(`${l} [data-path="${p}"]`).closest('li');
        window.__held = {
          root: () => document.querySelector('#app [data-testid="workshop-root"]'),
          draft: () => document.querySelector('[data-testid="draft-input"]'),
          part: () => document.querySelector('#app [data-testid="part-artifact-view"]'),
          same: () => row('work/plain'),
          changed: () => row('work/deep/leaf/item'),
        };
        window.__refs = Object.fromEntries(Object.entries(window.__held).map(([k, f]) => [k, f()]));
      }, LIST);
      const replaced = () => page.evaluate(() => Object.keys(window.__held).filter((k) => window.__held[k]() !== window.__refs[k]));
      for (let i = 0; i < 2; i += 1) {
        await button(page, COMPARE).click();
        await button(page, BACK).waitFor();
        assert.deepEqual(await rows(page), { paths: base.paths, marks: [], points: 0 });
        assert.deepEqual(await replaced(), []);
        await button(page, BACK).click();
        await button(page, COMPARE).waitFor();
        assert.deepEqual(await rows(page), after);
        assert.deepEqual(await replaced(), []);
      }
    });
  });
}

test('L2 キーボードだけで切り替えられ、フォーカスが残る', { timeout: 60000 }, async () => {
  await withMarks({}, async (page) => {
    // 行の最後の操作対象から Tab で届く。押した後はフォーカスがボタンに残るので、そのまま押せる。
    await page.locator(`${LIST} [data-action="ui"]`).last().focus();
    await page.keyboard.press('Tab');
    for (const [key, name] of [['Enter', BACK], ['Space', COMPARE]]) {
      await page.keyboard.press(key);
      await button(page, name).waitFor();
      assert.equal(await page.evaluate(() => document.activeElement.textContent), name);
    }
  });
});

for (const width of [360, 1280]) {
  test(`L3 幅 ${width}px で前も後も横にはみ出さない`, { timeout: 60000 }, async () => {
    await withMarks({ width }, async (page) => {
      const check = async (side) => {
        const o = await observeNarrow(page, '[data-testid="shell-left"]');
        assert.deepEqual([o.scrollWidth <= o.clientWidth, o.small], [true, []], `${side} ${JSON.stringify(o)}`);
      };
      await check('after');
      await button(page, COMPARE).click();
      await button(page, BACK).waitFor();
      await check('before');
    });
  });
}
