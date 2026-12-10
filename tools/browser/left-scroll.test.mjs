// 左の成果物で変わった行が見えている範囲の外にあるとき、操作の後にその行へ寄せる試験（#2556。寄せる処理は crates/web/static/app.js）。
//
// 判定の範囲: 教材 crates/web/tests/data/product_view_pack を実物の `fandhe-pack compile` で IR にし、Step a・b を承認で進める。
// 印は章の中の受付の変化で付くので、b の承認の後も a で置いた行に印が残る。b の承認で最初に変わる行は work/gone
// （印が追加から削除に変わる。NEW）で、a で置いた notes/draft（OLD）より下にある。行は data-path で探す。窓の高さを SHORT にして行を範囲の外へ置く。
// - S1: 幅 1280px で、OLD が見えていて NEW が範囲の外にある位置から b を承認すると、NEW が範囲の中に入る（寄せ先が
//   印の付いた最初の行だと OLD が見えているので動かない）。フォーカスは左の中へ移らず、入力欄の値も変わらない
// - S2: 寄せる呼び出しは 1 回。reduce は behavior が instant で位置が 1 つの値だけ（途中が無い）、no-preference の対照は smooth
// - S3: 幅 360px で操作のタブが選ばれている（左が隠れている）間は、左の変化の通知が来た時点でページが動かない
// - S4: 「送信前」を見せている間に通知の欄が書き換わっても比べる元を取り直さず、送信後へ戻して S1 と同じ位置から承認すると
//   NEW が範囲の中に入る。通知は欄の文字のノードを書き換えた代役（教材の操作では「送信前」のまま通知が来ない）
// - 各試験で安全性の計数とページ内エラーが 0 件
// 限界: headless では smooth でも途中の位置が出ないことがあるため、no-preference は渡した behavior だけを見る。
// S3 は通知の MutationObserver の時点で比べる。寄せる処理の observer は試験の observer より先に作られて同じ時点に動き、
// reduce では位置を同期で変えるので、その時点で動いていなければ動かない。
// 範囲外: 幅 960px 未満で、承認の後に結果のタブへ切り替えたときの寄せ（タブの切り替えでは寄せない）。
// 入力: FANDHE_WEB_TEST_DIR（TEST_HOOKS=1）・FANDHE_PACK_BIN。未設定・不在は失敗にする。
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import {
  launchBrowser, channelFromEnv, packBinFromEnv, withServer, openPage, waitMounted, collectSafety, nonZero, summarize,
} from './harness.mjs';

const PACK = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../crates/web/tests/data/product_view_pack');
const APPROVE = '[data-testid="approval-btn"][data-decision="approve"]';
const MARKED = '[data-testid="shell-left"] [data-mark]:not([data-mark=""])';
const OLD = 'notes/draft';
const NEW = 'work/gone';
const LIVE_LEFT = '[data-testid="live-left"]';
const DRAFT = '[data-testid="draft-input"]';
const SHORT = 360;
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

// 印の付いた行のうち data-path が p の行が見えている範囲の中か（寄せた行の端の小数の位置のため 1px の余裕を見る）。
// 行が無い・描かれていないときは null。
const rowInView = (page, p) => page.evaluate(([sel, w]) => {
  const row = [...document.querySelectorAll(sel)].find((e) => e.dataset.path === w && e.getClientRects().length > 0);
  if (!row) return null;
  const r = row.getBoundingClientRect();
  return r.top >= -1 && r.bottom <= window.innerHeight + 1;
}, [MARKED, p]);

// Step a を承認して b に入り、ページを先頭へ戻してから fn を呼ぶ。印は b の承認で付く。
async function atStepB({ width, height = 800, reduced = false }, fn) {
  await withServer({ dir: process.env.FANDHE_WEB_TEST_DIR, base: '/fandhe-left-scroll/' }, async (srv) => {
    const { page, context, rec } = await openPage(browser, { origin: srv.origin, viewport: { width, height } });
    try {
      await page.emulateMedia({ reducedMotion: reduced ? 'reduce' : 'no-preference' });
      await page.goto(srv.url);
      await waitMounted(page);
      const { installCount } = await engine(page);
      assert.equal(await page.evaluate((t) => window.__fandheTest.loadIr(t), ir), true);
      await page.waitForFunction((n) => JSON.parse(window.__fandheTest.stateJson()).engine.installCount > n, installCount);
      await page.click(APPROVE);
      await page.waitForFunction(() => JSON.parse(window.__fandheTest.stateJson()).engine.current === 'main/b');
      await page.click('[data-testid="next-step"]');
      await page.locator(APPROVE).waitFor();
      await page.evaluate(() => window.scrollTo({ top: 0, behavior: 'instant' }));
      await page.waitForFunction(() => window.scrollY === 0);
      await fn(page);
      const counts = await collectSafety(page, rec);
      assert.deepEqual(nonZero(counts), [], JSON.stringify(counts));
      assert.equal(summarize(rec).pageErrors, 0);
    } finally {
      await context.close();
    }
  });
}

// OLD が見えていて NEW が範囲の外にある位置から b を承認し、左の変化の通知が新しい文になるまで待つ。
// a の通知の文は b に入っても残るので、空かどうかではなく文が変わったことを待つ。
async function approveFromOld(page) {
  // OLD の下端を窓の下端の少し上に置く。NEW は OLD より下なので範囲の外になる。
  await page.evaluate(([sel, w]) => {
    const row = [...document.querySelectorAll(sel)].find((e) => e.dataset.path === w);
    window.scrollBy({ top: row.getBoundingClientRect().bottom - window.innerHeight + 4, behavior: 'instant' });
  }, [MARKED, OLD]);
  // 位置を決めたスクロールのイベントを、下で数える列に入れないため 2 フレーム待つ。
  await page.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))));
  assert.deepEqual([await rowInView(page, OLD), await rowInView(page, NEW)], [true, false], '対照: OLD は見えていて NEW は範囲の外');
  const before = await page.locator(LIVE_LEFT).textContent();
  await page.evaluate(() => {
    window.__ys = [];
    window.__ended = false;
    window.addEventListener('scroll', () => window.__ys.push(window.scrollY));
    window.addEventListener('scrollend', () => { window.__ended = true; });
  });
  // click はボタンを画面に入れるためにページを動かすので、スクロールしないフォーカスと Enter で押す。
  await page.evaluate((sel) => document.querySelector(sel).focus({ preventScroll: true }), APPROVE);
  await page.keyboard.press('Enter');
  await page.waitForFunction(([sel, t]) => document.querySelector(sel).textContent !== t, [LIVE_LEFT, before]);
}

test('S1 幅 1280px で古い印の行が見えていても、今回変わった行が範囲の外ならそこへ寄せ、フォーカスと入力欄は動かさない', { timeout: 60000 }, async () => {
  await atStepB({ width: 1280, height: SHORT, reduced: true }, async (page) => {
    await page.fill(DRAFT, 'そのまま');
    await approveFromOld(page);
    // reduce では通知の observer の中で同期に寄せるので、通知の文が変わった時点で位置が決まっている。
    assert.equal(await rowInView(page, NEW), true, 'NEW が範囲の中');
    const after = await page.evaluate((d) => ({
      inLeft: !!document.activeElement?.closest('[data-testid="shell-left"]'),
      draft: document.querySelector(d).value,
    }), DRAFT);
    assert.deepEqual(after, { inLeft: false, draft: 'そのまま' });
  });
});

test('S4 「送信前」を見せている間に通知の欄が書き換わっても比べる元を取り直さず、送信後へ戻した後の操作で今回変わった行へ寄せる', { timeout: 60000 }, async () => {
  await atStepB({ width: 1280, height: SHORT, reduced: true }, async (page) => {
    for (const side of ['first', 'last']) {
      // 送信前（先頭）を見せて通知の欄の文字を書き換え、戻してから送信後（末尾）へ。ページを動かさないよう要素の click で押す。
      const sel = `[data-testid="left-phase"] > li:${side}-child button`;
      await page.evaluate((s) => document.querySelector(s).click(), sel);
      await page.waitForFunction((s) => document.querySelector(s)?.dataset.selected === 'true', sel);
      if (side === 'first') {
        await page.evaluate((live) => {
          const node = document.querySelector(live).firstChild;
          const text = node.data;
          node.data = `${text}（代役）`;
          node.data = text;
        }, LIVE_LEFT);
      }
    }
    await approveFromOld(page);
    assert.equal(await rowInView(page, NEW), true, 'NEW が範囲の中');
  });
});

for (const reduced of [true, false]) {
  test(`S2 寄せる動き（${reduced ? 'reduce は一度に寄せる' : '対照: no-preference は滑らかに寄せる'}）`, { timeout: 60000 }, async () => {
    await atStepB({ width: 1280, height: SHORT, reduced }, async (page) => {
      await page.evaluate(() => {
        window.__behaviors = [];
        const orig = Element.prototype.scrollIntoView;
        Element.prototype.scrollIntoView = function (opts) {
          window.__behaviors.push(opts?.behavior);
          return orig.call(this, opts);
        };
      });
      await approveFromOld(page);
      // 寄せ終わる（NEW が範囲に入り、scrollend が来る）まで待つ。
      await page.waitForFunction(([sel, w]) => {
        const row = [...document.querySelectorAll(sel)].find((e) => e.dataset.path === w && e.getClientRects().length > 0);
        if (!row || !window.__ended) return false;
        const r = row.getBoundingClientRect();
        return r.top >= -1 && r.bottom <= window.innerHeight + 1;
      }, [MARKED, NEW]);
      const ys = await page.evaluate(() => window.__ys);
      assert.deepEqual(await page.evaluate(() => window.__behaviors), [reduced ? 'instant' : 'smooth']);
      if (reduced) assert.equal(new Set(ys).size, 1, `途中の位置が無い: ${JSON.stringify(ys)}`);
    });
  });
}

test('S3 幅 360px で左のタブが隠れている間は、左の変化の通知が来てもページが動かない', { timeout: 60000 }, async () => {
  await atStepB({ width: 360, reduced: true }, async (page) => {
    assert.equal(await page.getByRole('tab', { name: /入力/ }).getAttribute('aria-selected'), 'true', '操作のタブが選ばれている');
    await page.evaluate((live) => {
      window.__atNotice = null;
      window.__y0 = null;
      // 承認のボタンを画面に入れる Playwright のスクロールの後の、押した時点の位置と比べる。
      document.addEventListener('click', () => { window.__y0 = window.scrollY; }, { capture: true, once: true });
      new MutationObserver(() => {
        if (window.__atNotice === null && document.querySelector(live).textContent) window.__atNotice = window.scrollY;
      }).observe(document.querySelector(live), { childList: true, characterData: true, subtree: true });
    }, LIVE_LEFT);
    await page.click(APPROVE);
    await page.waitForFunction(() => window.__atNotice !== null);
    const [y0, atNotice] = await page.evaluate(() => [window.__y0, window.__atNotice]);
    assert.equal(atNotice, y0, `通知の時点で動いていない: ${y0} → ${atNotice}`);
    assert.equal(await rowInView(page, NEW), null, '左の行は描かれていない');
  });
});
