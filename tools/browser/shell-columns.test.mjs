// 画面の枠の 2 列の骨格の試験（SHELL-1。TASK-517 1/2）。
//
// 配信する設定の web をサブパスで配り、幅 1280px と 960px で成果物（shell-left）と操作（shell-right）が横に並んで同時に見え、
// tablist（pane-tabs）が隠れることを確かめる。対照として 959px では tablist が見え、見える領域がちょうど 1 つで
// 横に並ばない。切り替えの操作は shell-tabs（TASK-517 2/2）の担当で、ここでは確かめない。
//
// 幅 960px 以上の配置（#2365）も確かめる。上から題・2 つの領域の順で、端末の枠の中は「状態の行 → ログ → 入力」の順に並び、
// 「ここまでを保存」が枠の右上に入り、見えている文字と操作が互いに重ならない。幅 960px・1280px と、文字を 200% にした 1280px で見る。
// 幅 960px 未満（900px・360px・320px と、文字を 200% にした 360px）では、題 → ヒント → 入力と結果のタブ → 端末の枠の順に 1 列に並び、
// 押す所が 44px 以上で、Tab の順が見た目の上から下への順と同じことを見る。
// どの幅でも、いまやることの文字が題の 1.5 倍以上の大きさで、題より細くないことを見る（#2516）。
// 長い行（空白が無く、折り返す位置の無い 300 文字）を、題・選択肢・ログ・左の 7 種のビューの行に足しても、ページとログが横にはみ出さないことも見る。
// 足すのは表示した後の DOM の文字で、教材のデータからは作らない。文書の本文の pre と表は doc-body-limits の担当。
// 確かめが承認の Step の確認待ちで、幅 320px・360px の状態の語と「ここまでを保存」が重ならず、幅 320px のいまやることが 1 文字だけ次の行に落ちないことも見る（#2366・#2516）。
// 限界: 部品の重なりは CH-1 を開いた直後と、承認の確認待ちの状態の語だけ。処理中・完了の画面は見ない。文字の 200% は html の font-size で作る。
//
// 入力: 環境変数 FANDHE_WEB_DIR（tools/build-web.sh が出力した配信設定のディレクトリ）と FANDHE_WEB_TEST_DIR（TEST_HOOKS=1。題のある教材を
// 開く）。未設定・不在は失敗にする。
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import {
  launchBrowser, channelFromEnv, withServer, openPage, summarize, waitMounted,
} from './harness.mjs';

const BASE = '/fandhe-columns/';
let browser;

before(async () => {
  const dir = process.env.FANDHE_WEB_DIR;
  assert.ok(dir && fs.statSync(dir, { throwIfNoEntry: false })?.isDirectory(), 'FANDHE_WEB_DIR must point to a built web directory');
  const hooks = process.env.FANDHE_WEB_TEST_DIR;
  assert.ok(hooks && fs.statSync(hooks, { throwIfNoEntry: false })?.isDirectory(), 'FANDHE_WEB_TEST_DIR must point to a web directory built with TEST_HOOKS=1');
  browser = await launchBrowser({ channel: channelFromEnv() });
});

after(async () => {
  if (browser) await browser.close();
});

// 枠の配置を 1 回で測る。要素が無ければ null を返し、呼び出し側が失敗にする。
async function measure(page) {
  return page.evaluate(() => {
    const box = (id) => {
      const e = document.querySelector(`[data-testid="${id}"]`);
      if (!e) return null;
      const r = e.getBoundingClientRect();
      const cs = getComputedStyle(e);
      return { left: r.left, right: r.right, top: r.top, bottom: r.bottom, width: r.width, height: r.height, display: cs.display, visibility: cs.visibility };
    };
    return {
      left: box('shell-left'),
      right: box('shell-right'),
      tabs: box('pane-tabs'),
      scrollWidth: document.documentElement.scrollWidth,
      innerWidth: window.innerWidth,
    };
  });
}

for (const width of [1280, 960]) {
  test(`幅 ${width}px で成果物と操作が横に並び、tablist が隠れる`, async () => {
    await withServer({ dir: process.env.FANDHE_WEB_DIR, base: BASE }, async (srv) => {
      const { page, context, rec } = await openPage(browser, { origin: srv.origin, viewport: { width, height: 800 } });
      await page.goto(srv.url);
      await waitMounted(page);
      const m = await measure(page);
      assert.ok(m.left && m.right && m.tabs, JSON.stringify(m));
      assert.ok(m.left.width > 0 && m.left.height > 0, 'shell-left must be visible');
      assert.ok(m.right.width > 0 && m.right.height > 0, 'shell-right must be visible');
      assert.ok(m.left.right <= m.right.left + 0.5, `left must be left of right: ${JSON.stringify(m)}`);
      assert.ok(Math.abs(m.left.top - m.right.top) <= 1, `tops must align: ${JSON.stringify(m)}`);
      assert.equal(m.tabs.display, 'none');
      assert.ok(m.scrollWidth <= m.innerWidth, `no horizontal scroll: ${JSON.stringify(m)}`);
      const s = summarize(rec);
      const detail = JSON.stringify(rec);
      assert.equal(s.csp, 0, detail);
      assert.equal(s.pageErrors, 0, detail);
      assert.equal(s.consoleErrors, 0, detail);
      await context.close();
    });
  });
}

test('対照: 幅 959px では tablist が見え、見える領域はちょうど 1 つ', async () => {
  await withServer({ dir: process.env.FANDHE_WEB_DIR, base: BASE }, async (srv) => {
    const { page, context } = await openPage(browser, { origin: srv.origin, viewport: { width: 959, height: 800 } });
    await page.goto(srv.url);
    await waitMounted(page);
    const m = await measure(page);
    assert.ok(m.left && m.right && m.tabs, JSON.stringify(m));
    assert.notEqual(m.tabs.display, 'none');
    assert.ok(m.tabs.width > 0 && m.tabs.height > 0, 'pane-tabs must be visible');
    // 選ばれていない領域は display: none で矩形が 0 になるため、「縦に積む」の判定は空振りで通る。見える領域の数で見る。
    const shown = [m.left, m.right].filter((b) => b.display !== 'none' && b.width > 0 && b.height > 0);
    assert.equal(shown.length, 1, `exactly one pane must be visible: ${JSON.stringify(m)}`);
    await context.close();
  });
});

for (const [width, scale] of [[1280, 1], [960, 1], [1280, 2], [900, 1], [360, 1], [320, 1], [360, 2]]) {
  const wide = width >= 960;
  test(`幅 ${width}px・文字 ${scale * 100}% で、題の下に${wide ? '結果と端末の枠' : 'タブと端末の枠'}が並び、部品が重ならない（#2365）`, async () => {
    await withServer({ dir: process.env.FANDHE_WEB_TEST_DIR, base: BASE }, async (srv) => {
      const { page, context } = await openPage(browser, { origin: srv.origin, viewport: { width, height: 800 } });
      await page.goto(`${srv.url}?fixture=ch0-3-chapters&start=s-1-1`);
      await waitMounted(page);
      await page.evaluate((k) => { document.documentElement.style.fontSize = `${k * 100}%`; }, scale);
      const m = await page.evaluate(() => {
        // 文字のある要素は、箱でなく文字の矩形で測る（箱は隣の余白まで広がるため）。
        const rect = (sel) => {
          const e = document.querySelector(sel);
          const range = document.createRange();
          range.selectNodeContents(e);
          const r = (e.matches('button, textarea, section, #pane-ops, [data-testid^="shell-"]') ? e : range).getBoundingClientRect();
          return { left: r.left, right: r.right, top: r.top, bottom: r.bottom };
        };
        const id = (t) => rect(`[data-testid="${t}"]`);
        return {
          parts: {
            title: rect('.sh-title'), mock: rect('.sh-mock'), menu: rect('.sh-menu-toggle'), step: id('step-title'), doText: id('step-do'),
            hint: id('hint-open'), status: id('run-status'), save: id('checkpoint-save'), log: rect('.sh-log'), input: id('draft-input'),
          },
          frame: id('shell-right'),
          left: id('shell-left'),
          tabs: id('pane-tabs'),
          controls: [...document.querySelectorAll('button, summary, textarea')]
            .filter((e) => e.getClientRects().length > 0 && e.dataset.testid !== 'keydown-probe')
            .map((e) => ({ name: e.dataset.testid ?? e.tagName, tab: e.tabIndex >= 0, ...e.getBoundingClientRect().toJSON() })),
          scrollWidth: document.documentElement.scrollWidth,
          size: Object.fromEntries(['step-title', 'step-do'].map((t) => [t, getComputedStyle(document.querySelector(`[data-testid="${t}"]`))])
            .map(([t, cs]) => [t, { px: parseFloat(cs.fontSize), weight: Number(cs.fontWeight) }])),
        };
      });
      const detail = JSON.stringify(m);
      // いまやることが主役で、題より大きく、細くない（#2516）。
      const { 'step-title': t, 'step-do': d } = m.size;
      assert.ok(d.px >= t.px * 1.5 && d.weight >= t.weight, `いまやることが題より目立つ: ${JSON.stringify(m.size)}`);
      const p = m.parts;
      const hits = Object.entries(p).flatMap(([a, x], i, all) => all.slice(i + 1)
        .filter(([, y]) => Math.min(x.right, y.right) - Math.max(x.left, y.left) > 0.5 && Math.min(x.bottom, y.bottom) - Math.max(x.top, y.top) > 0.5)
        .map(([b]) => `${a} x ${b}`));
      assert.deepEqual(hits, [], detail);
      if (wide) {
        assert.ok(p.doText.bottom <= m.frame.top && m.left.right <= m.frame.left, detail);
      } else {
        assert.ok(p.doText.bottom <= m.tabs.top && p.hint.bottom <= m.tabs.top && m.tabs.bottom <= m.frame.top, detail);
        assert.deepEqual(m.controls.filter((c) => Math.min(c.width, c.height) < 44), [], '押す所は 44px 以上');
        const order = m.controls.filter((c) => c.tab);
        assert.deepEqual(order.filter((c, i) => i > 0 && c.bottom <= order[i - 1].top), [], 'Tab の順に上へ戻らない');
        assert.ok(scale > 1 || p.input.bottom <= 800, `最初に見える範囲に入力がある: ${detail}`);
      }
      assert.ok(p.status.bottom <= p.log.bottom && p.log.bottom <= p.input.top, detail);
      const inside = (r) => r.left >= m.frame.left && r.right <= m.frame.right && r.top >= m.frame.top && r.bottom <= m.frame.bottom;
      assert.ok(inside(p.save) && inside(p.input), detail);
      assert.ok(m.scrollWidth <= width, detail);
      await context.close();
    });
  });
}

test('狭い幅で、確認待ちの語が「ここまでを保存」と重ならず、いまやることが 1 文字だけ次の行に落ちない（#2366・#2516）', async () => {
  await withServer({ dir: process.env.FANDHE_WEB_TEST_DIR, base: BASE }, async (srv) => {
    const { page, context } = await openPage(browser, { origin: srv.origin, viewport: { width: 320, height: 800 } });
    await page.goto(`${srv.url}?fixture=ch0-3-chapters&start=s-2-1`);
    await waitMounted(page);
    const lines = await page.evaluate(() => {
      // 大きな文字で出すのは、いまやること（#2516）。題は小さな見出しで 1 行に収まる。
      const text = document.querySelector('[data-testid="step-do"] > span:last-child').firstChild;
      const range = document.createRange();
      const tops = [...text.data].map((_, i) => {
        range.setStart(text, i);
        range.setEnd(text, i + 1);
        return Math.round(range.getBoundingClientRect().top);
      });
      return [...new Set(tops)].map((top) => tops.filter((t) => t === top).length);
    });
    assert.ok(lines.length > 1 && lines.at(-1) > 1, `いまやることの行ごとの文字数: ${lines}`);

    await page.goto(`${srv.url}?fixture=ch0-3-reapprove&start=s-2-6`);
    await waitMounted(page);
    await page.locator('[data-testid="approval-btn"][data-revise-target="t-expect"]').click();
    const status = page.locator('[data-testid="step-status"]');
    await status.getByText('受付済み（確認待ち）').waitFor();
    for (const width of [320, 360]) {
      await page.setViewportSize({ width, height: 800 });
      const [a, b] = await Promise.all([status, page.locator('[data-testid="checkpoint-save"]')].map((l) => l.evaluate((e) => {
        const range = document.createRange();
        range.selectNodeContents(e);
        return range.getBoundingClientRect().toJSON();
      })));
      assert.ok(a.width > 0 && b.width > 0 && (a.right <= b.left || a.top >= b.bottom), `${width}px: ${JSON.stringify([a, b])}`);
    }
    await context.close();
  });
});

// 選択子に合う要素の中の文字へ長い行を足し、足した数を返す。変化の印と行番号は長くならないので除く。
const lengthen = (page, sel) => page.evaluate((q) => {
  let n = 0;
  for (const e of document.querySelectorAll(q)) {
    const w = document.createTreeWalker(e, NodeFilter.SHOW_TEXT);
    while (w.nextNode()) {
      if (!w.currentNode.data.trim() || w.currentNode.parentElement.closest('.mk-glyph, .mk-text, .df-old, .df-new, .df-sign')) continue;
      w.currentNode.data += 'x'.repeat(300);
      n += 1;
    }
  }
  return n;
}, sel);

// 幅を変えながら、横にはみ出したもの（ページ・ログ）を集める。
async function overflowing(page, name) {
  const bad = [];
  for (const width of [320, 360, 800, 959, 960, 1280]) {
    await page.setViewportSize({ width, height: 800 });
    const over = await page.evaluate(() => ['html', '.sh-log'].filter((q) => {
      const e = document.querySelector(q);
      return e.scrollWidth > e.clientWidth + 1;
    }));
    bad.push(...over.map((q) => `${name} ${width}px ${q}`));
  }
  return bad;
}

test('長い行があっても、どの幅でもページとログが横にはみ出さない（#2365）', { timeout: 120000 }, async () => {
  await withServer({ dir: process.env.FANDHE_WEB_TEST_DIR, base: BASE }, async (srv) => {
    const { page, context } = await openPage(browser, { origin: srv.origin, viewport: { width: 360, height: 800 } });
    await page.goto(`${srv.url}?fixture=ch0-3-chapters`);
    await waitMounted(page);
    await page.locator('[data-testid="choice-btn"]').first().click();
    await page.waitForSelector('[data-testid="part-log-list"] > li');
    const bad = [];
    for (const sel of ['[data-testid="step-title"]', '[data-testid="choice-btn"]', '[data-testid="part-log-list"] > li']) {
      assert.ok(await lengthen(page, sel) > 0, `${sel}: 長い行を足した`);
      bad.push(...await overflowing(page, sel));
    }
    for (const [kind, rows] of [['file_tree', 200], ['document', 200], ['diff', 500], ['task_tree', 50], ['card_list', 20], ['check_list', 20], ['app_demo', 9]]) {
      await page.setViewportSize({ width: 360, height: 800 });
      await page.goto(`${srv.url}?fixture=artifact-redraw-shaped-${kind}-${rows}`);
      await waitMounted(page);
      await page.locator('#pane-tab-artifacts').click();
      await page.locator(`[data-testid="view-select-button"][data-payload="${kind}"]`).click();
      await page.waitForSelector(`[data-view="${kind}"] > li`);
      assert.ok(await lengthen(page, `[data-view="${kind}"] > li:nth-child(-n+12)`) > 0, `${kind}: 長い行を足した`);
      bad.push(...await overflowing(page, kind));
    }
    assert.deepEqual(bad, []);
    await context.close();
  });
});
