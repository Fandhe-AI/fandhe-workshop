// 左の成果物で今回の操作で変わった行が範囲の外にあるとき、その行へ寄せる試験（寄せる処理は crates/web/static/app.js。docs/testing.md 5.608）。
//
// 判定の範囲: 教材 crates/web/tests/data/product_view_pack を実物の `fandhe-pack compile` で IR にし、配信する設定の写しに同梱する
// （試験の設定は同梱の IR を無視するため。試験用の口は使わず、Step は上部の位置で見る）。a を承認して b に入り、b を承認する。a で置いた notes/draft（OLD）は b の後も印が残り、
// b で変わる行は OLD より下にある。寄せ先は承認の後に描かれている最初の `data-left-focus` の行（TARGET）で、行は data-path で比べる。
// 窓の高さを SHORT にし、OLD が見えていて b で変わる行が範囲の外にある位置から承認する。
// - S1: 1280px・reduce。TARGET が OLD でなく、承認の前は範囲の外で、後は範囲の中。フォーカスは左の外、入力欄の値は不変
// - S2: 寄せる呼び出しは 1 回。reduce は instant で位置が 1 値、no-preference の対照は smooth
// - S3: 360px・入力のタブ。通知の時点でページが動かず、左の行は描かれない
// - S4: 「前」を見せたまま b を承認する。同じ更新で「後」へ戻り TARGET が範囲に入る
// - S5: b を承認して属性の行を範囲の外に置き、操作なしの「前」→「後」→「前」で scrollY が変わらず寄せる呼び出しが 0 回。「後」は属性 1 件以上、「前」は 0 件
// - S6: a の時点の履歴を書き出し、b を承認してから読み込む。直後は通知が空で属性 0 件・寄せる呼び出し 0 回、b の再承認で TARGET が範囲に入る
// - S7: b に入った時点で再読み込み（離れる直前の書き出しで保存し、保存先から起動）。直後は属性 0 件、承認で TARGET が範囲に入る
// - S8: チェックポイントの復帰の後は通知が空で属性 0 件（印も消える）・寄せる呼び出し 0 回、その後の承認で TARGET が範囲に入る
// - S9: 各場面の観察の時点で、属性の行がある ⇒ live-left が非空、「前」では 0 件、属性の行は data-mark が非空
// - S10: 教材 root_scroll_pack（v-files の root が notes/）で、root の外の行だけを変える b を承認する。live-left は非空、
//   属性 0 件、scrollY が不変で寄せる呼び出し 0 回
// - 各場面で安全性の計数とページ内エラーが 0 件
// 限界: headless では smooth でも途中の位置が出ないことがあるため、no-preference は渡した behavior だけを見る。
// reduce では通知の observer の中で同期に寄せるので、通知の文が変わった時点で位置が決まっている。
// 範囲外: 畳みで要約された行・960px 未満で結果のタブへ切り替えたときの寄せ。
// 入力: FANDHE_WEB_DIR（配信設定）・FANDHE_PACK_BIN。未設定・不在は失敗にする。
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import {
  launchBrowser, channelFromEnv, packBinFromEnv, withServer, openPage, waitMounted, collectSafety, nonZero, summarize,
  openMenu, closeMenu, openHistory,
} from './harness.mjs';

const DATA = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../crates/web/tests/data');
const APPROVE = '[data-testid="approval-btn"][data-decision="approve"]';
const LEFT = '[data-testid="shell-left"]';
const FOCUS = `${LEFT} [data-left-focus]`;
const LIVE_LEFT = '[data-testid="live-left"]';
const DRAFT = '[data-testid="draft-input"]';
const PHASE = (side) => `[data-testid="left-phase"] > li:${side}-child button`;
const OLD = 'notes/draft';
const SHORT = 360;
let browser;
let web;
let rootWeb;

// 教材を compile し、配信する設定の写しに IR を同梱したディレクトリを返す。
function bundle(name) {
  const r = spawnSync(packBinFromEnv(), ['compile', path.join(DATA, name)], { encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 });
  assert.equal(r.status, 0, `compile ${name} exit ${r.status}`);
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'fandhe-left-scroll-'));
  fs.cpSync(process.env.FANDHE_WEB_DIR, dir, { recursive: true });
  const index = path.join(dir, 'index.html');
  const html = fs.readFileSync(index, 'utf8');
  assert.ok(!/name\s*=\s*["']?fandhe-ir/i.test(html), 'delivery index has no fandhe-ir meta');
  fs.writeFileSync(index, html.replace('</head>', '<meta name="fandhe-ir" content="1"></head>'));
  fs.mkdirSync(path.join(dir, 'ir'), { recursive: true });
  fs.writeFileSync(path.join(dir, 'ir', 'main.json'), r.stdout);
  return dir;
}

before(async () => {
  assert.ok(process.env.FANDHE_WEB_DIR, 'FANDHE_WEB_DIR is required');
  web = bundle('product_view_pack');
  rootWeb = bundle('root_scroll_pack');
  browser = await launchBrowser({ channel: channelFromEnv() });
});

after(async () => {
  if (browser) await browser.close();
  for (const d of [web, rootWeb]) if (d) fs.rmSync(d, { recursive: true, force: true });
});

const atB = (page) => page.waitForFunction(() => /Step 2 \/ 2/.test(document.querySelector('[data-testid="shell-position"]')?.textContent ?? ''));
const frames = (page) => page.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))));

// 描かれている行ごとに、見えている範囲の中か（端の小数の位置のため 1px の余裕を見る）。
const inView = (page) => page.evaluate((left) => {
  const out = {};
  for (const e of document.querySelectorAll(`${left} [data-path]`)) {
    if (e.getClientRects().length === 0) continue;
    const r = e.getBoundingClientRect();
    out[e.dataset.path] = r.top >= -1 && r.bottom <= window.innerHeight + 1;
  }
  return out;
}, LEFT);

// 描かれている最初の data-left-focus の行の経路（寄せ先）。無ければ null。
const target = (page) => page.evaluate((sel) => [...document.querySelectorAll(sel)].find((e) => e.getClientRects().length > 0)?.dataset.path ?? null, FOCUS);

// scrollIntoView の呼び出しの behavior を window.__scrolls に記録し始める（寄せる呼び出しの数を見るため）。
const recordScrolls = (page) => page.evaluate(() => {
  window.__scrolls = [];
  if (window.__scrollsHooked) return;
  window.__scrollsHooked = true;
  const orig = Element.prototype.scrollIntoView;
  Element.prototype.scrollIntoView = function (opts) {
    window.__scrolls.push(opts?.behavior);
    return orig.call(this, opts);
  };
});
const scrolls = (page) => page.evaluate(() => window.__scrolls);

// S9 の見張り。観察の時点ごとに呼ぶ。
async function invariant(page, where) {
  const s = await page.evaluate(([focus, live, first]) => {
    const rows = [...document.querySelectorAll(focus)];
    return {
      n: rows.length,
      live: document.querySelector(live).textContent,
      before: document.querySelector(first)?.dataset.selected === 'true',
      unmarked: rows.filter((e) => !e.dataset.mark).length,
      values: rows.filter((e) => e.getAttribute('data-left-focus') !== '').length,
    };
  }, [FOCUS, LIVE_LEFT, PHASE('first')]);
  if (s.n > 0) assert.notEqual(s.live, '', `${where}: 属性の行がある ⇒ live-left が非空`);
  if (s.before) assert.equal(s.n, 0, `${where}: 「前」では属性 0 件`);
  assert.deepEqual([s.unmarked, s.values], [0, 0], `${where}: 属性の行は印が非空で値が空`);
  return s;
}

// 配信物の写しを開き、a を承認して b に入り、ページを先頭へ戻してから fn を呼ぶ。
async function scene({ width, height = SHORT, reduced = true, dir = web }, fn) {
  await withServer({ dir, base: '/fandhe-left-scroll/' }, async (srv) => {
    const { page, context, rec } = await openPage(browser, { origin: srv.origin, viewport: { width, height } });
    try {
      await page.emulateMedia({ reducedMotion: reduced ? 'reduce' : 'no-preference' });
      await page.goto(srv.url);
      await waitMounted(page);
      await page.click(APPROVE);
      await page.click('[data-testid="next-step"]');
      await atB(page);
      await page.locator(APPROVE).waitFor();
      await page.evaluate(() => window.scrollTo({ top: 0, behavior: 'instant' }));
      await page.waitForFunction(() => window.scrollY === 0);
      await invariant(page, 'b に入った時点');
      await fn(page, srv);
      const counts = await collectSafety(page, rec);
      assert.deepEqual(nonZero(counts), [], JSON.stringify(counts));
      assert.equal(summarize(rec).pageErrors, 0);
    } finally {
      await context.close();
    }
  });
}

// OLD の下端を窓の下端の少し上に置く（b で変わる行は OLD より下なので範囲の外になる）。置いた後の inView を返す。
async function placeOld(page) {
  await page.evaluate(([left, w]) => {
    const row = [...document.querySelectorAll(`${left} [data-path]`)].find((e) => e.dataset.path === w && e.getClientRects().length > 0);
    window.scrollBy({ top: row.getBoundingClientRect().bottom - window.innerHeight + 4, behavior: 'instant' });
  }, [LEFT, OLD]);
  // 位置を決めたスクロールのイベントを、下で数える列に入れないため 2 フレーム待つ。
  await frames(page);
  const seen = await inView(page);
  assert.equal(seen[OLD], true, '対照: OLD が見えている');
  return seen;
}

// ページを動かさずに承認し、通知の文が変わるまで待つ（click はボタンを画面に入れるためにページを動かす）。
async function approve(page) {
  const was = await page.locator(LIVE_LEFT).textContent();
  await page.evaluate(() => {
    window.__ys = [];
    window.__ended = false;
    window.addEventListener('scroll', () => window.__ys.push(window.scrollY));
    window.addEventListener('scrollend', () => { window.__ended = true; });
  });
  await page.evaluate((sel) => document.querySelector(sel).focus({ preventScroll: true }), APPROVE);
  await page.keyboard.press('Enter');
  await page.waitForFunction(([sel, t]) => document.querySelector(sel).textContent !== t, [LIVE_LEFT, was]);
}

// OLD が見えている位置から承認し、寄せ先が OLD でなく、承認の前は範囲の外で後は範囲の中であることを確かめる。
async function approveAndExpectScroll(page, where) {
  const seen = await placeOld(page);
  await approve(page);
  await invariant(page, `${where}: 承認の後`);
  const t = await target(page);
  assert.ok(t && t !== OLD, `${where}: 寄せ先が OLD でない: ${t}`);
  assert.notEqual(seen[t], true, `${where}: 対照: 寄せ先 ${t} は承認の前に範囲の外`);
  assert.equal((await inView(page))[t], true, `${where}: 寄せ先 ${t} が範囲の中`);
}

// 通知が空で属性 0 件になるまで待つ（読み込み・起動・復帰の直後）。
async function expectCleared(page, where) {
  await page.waitForFunction((sel) => document.querySelector(sel).textContent === '', LIVE_LEFT);
  assert.equal((await invariant(page, where)).n, 0, `${where}: 属性 0 件`);
}

test('S1 古い印の行が見えていても、今回変わった行が範囲の外ならそこへ寄せ、フォーカスと入力欄は動かさない', { timeout: 60000 }, async () => {
  await scene({ width: 1280 }, async (page) => {
    await page.fill(DRAFT, 'そのまま');
    await approveAndExpectScroll(page, 'S1');
    const after = await page.evaluate((d) => ({
      inLeft: !!document.activeElement?.closest('[data-testid="shell-left"]'),
      draft: document.querySelector(d).value,
    }), DRAFT);
    assert.deepEqual(after, { inLeft: false, draft: 'そのまま' });
  });
});

for (const reduced of [true, false]) {
  test(`S2 寄せる動き（${reduced ? 'reduce は一度に寄せる' : '対照: no-preference は滑らかに寄せる'}）`, { timeout: 60000 }, async () => {
    await scene({ width: 1280, reduced }, async (page) => {
      await recordScrolls(page);
      await placeOld(page);
      await approve(page);
      await invariant(page, 'S2: 承認の後');
      const t = await target(page);
      // 寄せ終わる（寄せ先が範囲に入り、scrollend が来る）まで待つ。
      await page.waitForFunction(([left, w]) => {
        const row = [...document.querySelectorAll(`${left} [data-path]`)].find((e) => e.dataset.path === w && e.getClientRects().length > 0);
        if (!row || !window.__ended) return false;
        const r = row.getBoundingClientRect();
        return r.top >= -1 && r.bottom <= window.innerHeight + 1;
      }, [LEFT, t]);
      assert.deepEqual(await scrolls(page), [reduced ? 'instant' : 'smooth']);
      const ys = await page.evaluate(() => window.__ys);
      if (reduced) assert.equal(new Set(ys).size, 1, `途中の位置が無い: ${JSON.stringify(ys)}`);
    });
  });
}

test('S3 幅 360px で左のタブが隠れている間は、左の変化の通知が来てもページが動かない', { timeout: 60000 }, async () => {
  await scene({ width: 360, height: 800 }, async (page) => {
    assert.equal(await page.getByRole('tab', { name: /入力/ }).getAttribute('aria-selected'), 'true', '操作のタブが選ばれている');
    await page.evaluate((live) => {
      window.__atNotice = null;
      window.__y0 = null;
      // 承認のボタンを画面に入れる Playwright のスクロールの後の、押した時点の位置と比べる。
      document.addEventListener('click', () => { window.__y0 = window.scrollY; }, { capture: true, once: true });
      const el = document.querySelector(live);
      const was = el.textContent;
      new MutationObserver(() => {
        if (window.__atNotice === null && el.textContent && el.textContent !== was) window.__atNotice = window.scrollY;
      }).observe(el, { childList: true, characterData: true, subtree: true });
    }, LIVE_LEFT);
    await page.click(APPROVE);
    await page.waitForFunction(() => window.__atNotice !== null);
    const [y0, atNotice] = await page.evaluate(() => [window.__y0, window.__atNotice]);
    await invariant(page, 'S3: 通知の後');
    assert.equal(atNotice, y0, `通知の時点で動いていない: ${y0} → ${atNotice}`);
    assert.equal(await target(page), null, '左の行は描かれていない');
  });
});

test('S4 「前」を見せたまま承認すると、同じ更新で「後」へ戻り今回変わった行へ寄せる', { timeout: 60000 }, async () => {
  await scene({ width: 1280 }, async (page) => {
    const seen = await placeOld(page);
    // ページを動かさないよう要素の click で押す。
    await page.evaluate((s) => document.querySelector(s).click(), PHASE('first'));
    await page.waitForFunction((s) => document.querySelector(s)?.dataset.selected === 'true', PHASE('first'));
    assert.equal((await invariant(page, 'S4: 「前」')).n, 0);
    await approve(page);
    await invariant(page, 'S4: 承認の後');
    assert.equal(await page.locator(PHASE('last')).getAttribute('data-selected'), 'true', '「後」へ戻る');
    const t = await target(page);
    assert.ok(t && t !== OLD && seen[t] !== true, `寄せ先 ${t}`);
    assert.equal((await inView(page))[t], true, `寄せ先 ${t} が範囲の中`);
  });
});

test('S5 属性の行が範囲の外にあるまま「前」→「後」→「前」と切り替えてもページが動かない', { timeout: 60000 }, async () => {
  await scene({ width: 1280 }, async (page) => {
    await approveAndExpectScroll(page, 'S5');
    const t = await target(page);
    // 承認で寄った位置から先頭へ戻し、寄せ先を範囲の外に置く。
    await page.evaluate(() => window.scrollTo({ top: 0, behavior: 'instant' }));
    await page.waitForFunction(() => window.scrollY === 0);
    await frames(page);
    assert.notEqual((await inView(page))[t], true, `対照: 寄せ先 ${t} が範囲の外`);
    await recordScrolls(page);
    for (const side of ['first', 'last', 'first']) {
      await page.evaluate((s) => document.querySelector(s).click(), PHASE(side));
      await page.waitForFunction((s) => document.querySelector(s)?.dataset.selected === 'true', PHASE(side));
      await frames(page);
      const s = await invariant(page, `S5: ${side}`);
      if (side === 'first') assert.equal(s.n, 0, '「前」の間は属性 0 件');
      else assert.ok(s.n >= 1, `「後」は属性 1 件以上: ${s.n}`);
      assert.equal(await page.evaluate(() => window.scrollY), 0, `S5: ${side} で scrollY が不変`);
      assert.deepEqual(await scrolls(page), [], `S5: ${side} で寄せる呼び出し 0 回`);
    }
  });
});

test('S6 a の時点の履歴を読み込み直した後の再承認でも、今回変わった行へ寄せる', { timeout: 90000 }, async () => {
  await scene({ width: 1280 }, async (page) => {
    await openHistory(page);
    await page.click('[data-testid="shell-export"]');
    const link = page.locator('[data-testid="export-download"]');
    await link.waitFor();
    const [download] = await Promise.all([page.waitForEvent('download'), link.click()]);
    const file = path.join(web, 'a.json');
    await download.saveAs(file);
    await page.keyboard.press('Escape');
    await page.evaluate(() => window.scrollTo({ top: 0, behavior: 'instant' }));
    await approveAndExpectScroll(page, 'S6: 1 回目');
    await recordScrolls(page);
    await page.setInputFiles('[data-testid="shell-import"] input[type="file"]', file);
    await atB(page);
    await page.locator(APPROVE).waitFor();
    await expectCleared(page, 'S6: 読み込みの直後');
    await frames(page);
    assert.deepEqual(await scrolls(page), [], 'S6: 読み込みの直後に寄せる呼び出し 0 回');
    await page.evaluate(() => window.scrollTo({ top: 0, behavior: 'instant' }));
    await approveAndExpectScroll(page, 'S6: 再承認');
  });
});

test('S7 保存先から起動した後の承認で、OLD でなく今回変わった行へ寄せる', { timeout: 90000 }, async () => {
  await scene({ width: 1280 }, async (page) => {
    await page.reload();
    await waitMounted(page);
    await atB(page);
    await page.locator(APPROVE).waitFor();
    await expectCleared(page, 'S7: 起動の直後');
    await approveAndExpectScroll(page, 'S7');
  });
});

test('S8 チェックポイントの復帰の後は寄せず、その後の承認で今回変わった行へ寄せる', { timeout: 90000 }, async () => {
  await scene({ width: 1280 }, async (page) => {
    await openMenu(page);
    const restore = '[data-testid="checkpoint-restore"]';
    const ids = () => page.evaluate((s) => [...document.querySelectorAll(s)].map((b) => b.getAttribute('data-checkpoint')), restore);
    const was = await ids();
    await page.click('[data-testid="checkpoint-save"]');
    await page.waitForFunction(([s, n]) => document.querySelectorAll(s).length === n + 1, [restore, was.length]);
    const [cp] = (await ids()).filter((i) => !was.includes(i));
    await closeMenu(page);
    await page.evaluate(() => window.scrollTo({ top: 0, behavior: 'instant' }));
    await approveAndExpectScroll(page, 'S8: 1 回目');
    await openMenu(page);
    await recordScrolls(page);
    await page.click(`${restore}[data-checkpoint="${cp}"]`);
    await atB(page);
    await page.locator(APPROVE).waitFor();
    await expectCleared(page, 'S8: 復帰の直後');
    await frames(page);
    assert.deepEqual(await scrolls(page), [], 'S8: 復帰の直後に寄せる呼び出し 0 回');
    await page.keyboard.press('Escape');
    await page.evaluate(() => window.scrollTo({ top: 0, behavior: 'instant' }));
    await approveAndExpectScroll(page, 'S8: 復帰の後');
  });
});

// live-left の件数も root の下だけを数える（#2595。見えない行の変化は読み上げない）ため、通知も空のまま。
test('S10 今回変わった行がすべてビューの root の外なら、通知も寄せも無くページが動かない', { timeout: 60000 }, async () => {
  await scene({ width: 1280, dir: rootWeb }, async (page) => {
    const paths = await page.evaluate((left) => [...document.querySelectorAll(`${left} [data-path]`)]
      .filter((e) => e.getClientRects().length > 0).map((e) => e.dataset.path), LEFT);
    assert.ok(paths.includes('notes/n12'), `対照: root の中の行が描かれている: ${paths}`);
    assert.ok(!paths.some((p) => p.startsWith('work/')), `対照: root の外の行は描かれない: ${paths}`);
    // 先頭でも末尾でもない位置に置き、寄せれば動くようにする。
    const y = await page.evaluate(() => {
      const top = Math.floor((document.documentElement.scrollHeight - window.innerHeight) / 2);
      window.scrollTo({ top, behavior: 'instant' });
      return window.scrollY;
    });
    assert.ok(y > 0, `対照: ページが動かせる: ${y}`);
    await frames(page);
    await recordScrolls(page);
    await approve(page);
    const s = await invariant(page, 'S10: 承認の後');
    await frames(page);
    assert.equal(s.live, '', 'live-left が空（root の外の変化は数えない）');
    assert.equal(s.n, 0, '属性 0 件');
    assert.equal(await page.evaluate(() => window.scrollY), y, 'scrollY が不変');
    assert.deepEqual(await scrolls(page), [], '寄せる呼び出し 0 回');
  });
});
