// 「練習用」の常時表示の試験（SHELL-6・D-72。TASK-523）。
//
// 画面の枠の上部（shell-top）の「練習用」（shell-mock）が、どの場面でも 1 個だけ見えており、アクセシビリティツリーにも
// 出ることを確かめる。場面: CH-0 から CH-3 の 20 Step の通しと章の移動（CSP あり・なし）、幅 360px・959px・1280px の
// タブの切り替え、通知が出ている間、再読み込みの後、配信する設定（FANDHE_WEB_DIR）。
// 解釈: spec の検証方法は「全 22 Step」だが、試験用の教材 `ch0-3` は 20 Step（本物の CH-0〜CH-3 は TASK-642）。
// 長いページ（#2705。docs/testing.md 5.625）: 教材 point_target_pack を一時の写しで左 120 行に増やし、配信する設定で開く。
// 判定の範囲: 1280×800・360×800・640×400（1280×800 の 200% の拡大に当たる）× 動きを減らす設定の有無で、一番下までスクロールしても「練習用」が画面の中にあり、何にも覆われない。
// Tab・Shift+Tab の一巡が DOM の順のままで、フォーカスした要素の焦点の輪が「練習用」と重ならない。スクロール 0 では上部の行の中にある。
// 限界: Chromium だけ。範囲外: 復習の画面（ページがスクロールしない）・右の操作の欄が画面の外へ出ること。
// 対照: 「練習用」を display: none にすると、可視の判定とアクセシビリティツリーの判定の両方が不合格になる。
// 試験の出力に、入力した値は出さない。入力: FANDHE_WEB_TEST_DIR（TEST_HOOKS=1）・FANDHE_WEB_DIR（配信する設定）・FANDHE_PACK_BIN（前提バイナリ）。
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import {
  launchBrowser, channelFromEnv, packBinFromEnv, withServer, withCspMode, openPage, summarize, waitMounted,
} from './harness.mjs';
import { withDeliveryCopy } from './ch4-9-journey.mjs';
import { listFocusables, focusAt, focusIndex } from './tab-focus.mjs';
import {
  ledger, mouseDriver, journey,
} from './ch0-3-journey.mjs';

const BASE = '/fandhe-shell-mock/';
const QUERY = '?fixture=ch0-3-chapters';
const MOCK = '[data-testid="shell-mock"]';
const PACK = fileURLToPath(new URL('../../crates/web/tests/data/point_target_pack', import.meta.url));
const ROWS = 120;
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

// 「練習用」の判定。返すのは失敗した項目の名前の配列（空なら合格）。
async function probe(page) {
  const failed = [];
  const dom = await page.evaluate((sel) => {
    const all = document.querySelectorAll(sel);
    if (all.length !== 1) return { count: all.length };
    const e = all[0];
    const r = e.getBoundingClientRect();
    const cs = getComputedStyle(e);
    return {
      count: 1,
      text: e.textContent,
      visible: r.width > 0 && r.height > 0 && cs.display !== 'none' && cs.visibility !== 'hidden',
      inPanel: !!e.closest('#pane-ops, #pane-artifacts, [role="tabpanel"]'),
      inTop: !!e.closest('[data-testid="shell-top"]'),
    };
  }, MOCK);
  if (dom.count !== 1) failed.push('個数が 1');
  else {
    if (dom.text !== '練習用') failed.push('文字が「練習用」');
    if (!dom.visible) failed.push('見えている');
    if (dom.inPanel) failed.push('tabpanel の外');
    if (!dom.inTop) failed.push('shell-top の中');
    const tree = await page.locator(MOCK).ariaSnapshot().catch(() => '');
    if (!tree.includes('練習用')) failed.push('アクセシビリティツリーに出る');
  }
  return failed;
}

function check(L, scene, name, failed) {
  L.check(scene, `${name}: 「練習用」の表示`, failed.length === 0);
  if (failed.length) console.log(`失敗 ${scene} ${name}: ${failed.join(' / ')}`);
}

async function openScene(csp, viewport, fn) {
  await withCspMode({ dir: process.env.FANDHE_WEB_TEST_DIR, csp }, (dir) => withServer({ dir, base: BASE }, async (srv) => {
    const { page, context, rec } = await openPage(browser, { origin: srv.origin, viewport });
    const L = ledger();
    await page.goto(`${srv.url}${QUERY}`);
    await waitMounted(page);
    assert.equal(await page.evaluate(() => typeof window.__fandheTest?.stateJson), 'function', 'test hooks are missing');
    await fn(page, L, srv);
    const s = summarize(rec);
    L.check('共通', 'ページ内のエラーが 0 件', s.pageErrors === 0);
    L.check('共通', 'CSP 違反が 0 件', s.csp === 0);
    console.log(`練習用 (CSP ${csp ? 'あり' : 'なし'}, ${viewport.width}px): ${L.summary()} 項目`);
    assert.deepEqual(L.failed(), [], JSON.stringify({ rec }));
    await context.close();
  }));
}

for (const csp of [true, false]) {
  const mode = `CSP ${csp ? 'あり' : 'なし'}`;

  test(`CH-0 から CH-3 の全 Step と章の移動で「練習用」が残る（${mode}）`, { timeout: 300000 }, async () => {
    await openScene(csp, { width: 1280, height: 800 }, async (page, L) => {
      const seen = new Set();
      check(L, '開いた直後', '初期', await probe(page));
      const onStep = async (uid, status) => {
        seen.add(uid);
        check(L, `${uid}`, status, await probe(page));
      };
      await journey(page, mouseDriver(page), '通し', L, null, { chaptered: true, onStep });
      L.check('通し', '20 Step を訪れた', seen.size === 20);
      check(L, '通しの後', '終了', await probe(page));
    });
  });
}

for (const width of [360, 959, 1280]) {
  test(`幅 ${width}px でタブを切り替えても「練習用」が残る`, async () => {
    await openScene(true, { width, height: 800 }, async (page, L) => {
      const scene = `${width}px`;
      check(L, scene, '初期', await probe(page));
      const tabs = page.locator('[data-testid="pane-tabs"]');
      if (await tabs.isVisible()) {
        await page.click('#pane-tab-artifacts');
        check(L, scene, '成果物のタブ', await probe(page));
        await page.click('#pane-tab-ops');
        check(L, scene, '操作のタブ', await probe(page));
        for (const key of ['ArrowRight', 'Home', 'End']) {
          await page.focus('[data-testid="pane-tab"][aria-selected="true"]');
          await page.keyboard.press(key);
          check(L, scene, key, await probe(page));
        }
      } else {
        L.check(scene, '1280px では tablist が見えない', width >= 960);
      }
    });
  });
}

test('通知が出ている間と閉じた後も「練習用」が残る', async () => {
  await openScene(true, { width: 360, height: 800 }, async (page, L) => {
    const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'shell-mock-'));
    try {
      const file = path.join(tmp, 'broken.history.json');
      fs.writeFileSync(file, '{"broken":');
      await page.evaluate(() => window.__fandheTest.importInstall());
      await page.setInputFiles('[data-testid="history-file"]', file);
      await page.waitForSelector('[data-testid="shell-notice-item"]');
      check(L, '通知', '表示中', await probe(page));
      const dismiss = page.locator('[data-testid="shell-dismiss"]');
      if (await dismiss.count()) {
        await dismiss.first().click();
        check(L, '通知', '閉じた後', await probe(page));
      }
    } finally {
      fs.rmSync(tmp, { recursive: true, force: true });
    }
  });
});

test('再読み込みの後も「練習用」が残る', async () => {
  await openScene(true, { width: 1280, height: 800 }, async (page, L) => {
    await journey(page, mouseDriver(page), '途中', L, 'main/st-1-4', { chaptered: true });
    await page.reload();
    await waitMounted(page);
    check(L, '再読み込み', '後', await probe(page));
  });
});

test('配信する設定でも「練習用」が出る', async () => {
  const dir = process.env.FANDHE_WEB_DIR;
  assert.ok(dir && fs.statSync(dir, { throwIfNoEntry: false })?.isDirectory(), 'FANDHE_WEB_DIR must point to a delivery build');
  await withServer({ dir, base: BASE }, async (srv) => {
    const { page, context } = await openPage(browser, { origin: srv.origin });
    await page.goto(srv.url);
    await page.waitForSelector(MOCK);
    const failed = await probe(page);
    assert.deepEqual(failed, []);
    await context.close();
  });
});

test('対照: display を none にすると判定が不合格になる', async () => {
  await openScene(true, { width: 1280, height: 800 }, async (page, L) => {
    check(L, '対照', '付ける前', await probe(page));
    await page.evaluate((sel) => document.querySelector(sel).style.setProperty('display', 'none'), MOCK);
    const failed = await probe(page);
    console.log(`対照の不合格の項目: ${failed.join(' / ')}`);
    L.check('対照', '見えている が不合格になる', failed.includes('見えている'));
    L.check('対照', 'アクセシビリティツリーに出る が不合格になる', failed.includes('アクセシビリティツリーに出る'));
  });
});

// 左の行が ROWS 行を超え、どの行もフォーカスできる教材の IR を作る。
function longPageIr() {
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'shell-mock-pack-'));
  try {
    fs.cpSync(PACK, tmp, { recursive: true });
    const edit = (rel, pairs) => {
      const file = path.join(tmp, rel);
      let text = fs.readFileSync(file, 'utf8');
      for (const [from, to] of pairs) {
        assert.equal(text.split(from).length, 2, `${rel}: exactly one ${from}`);
        text = text.replace(from, to);
      }
      fs.writeFileSync(file, text);
    };
    // `doc/n000` の形は使わない。上流の一覧の鍵のハッシュが連番だけで衝突し、一覧が出なくなる（docs/testing.md 5.625）。
    const paths = Array.from({ length: ROWS }, (_, i) => `doc/row-${String(i).padStart(3, '0')}`);
    const put = '      - put: { path: doc/b.md, fixture: fx-a, attrs: { title: 指さない行 } }\n';
    const targets = 'input: { kind: ui_action, targets: [{ view: v-doc, path: doc/a.md }';
    edit('workshop.yaml', [['{ kind: document, body: shown }', '{ kind: file_tree }']]);
    edit('chapters/c1/chapter.yaml', [
      [put, put + paths.map((p) => `      - put: { path: ${p}, attrs: { title: ${p} } }\n`).join('')],
      [targets, targets + paths.map((p) => `, { view: v-doc, path: ${p} }`).join('')],
    ]);
    const r = spawnSync(packBinFromEnv(), ['compile', tmp], { encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 });
    assert.equal(r.status, 0, `compile exit ${r.status}: ${r.stderr}`);
    return r.stdout;
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
}

// 「練習用」が画面の中にあり、ほかの要素に覆われていないか（押下を通す設定は、覆いを見る間だけ外す）。
const mockOnScreen = (page) => page.evaluate((sel) => {
  const e = document.querySelector(sel);
  const r = e.getBoundingClientRect();
  e.style.setProperty('pointer-events', 'auto');
  const top = document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2);
  e.style.removeProperty('pointer-events');
  return { inside: r.top >= 0 && r.left >= 0 && r.bottom <= window.innerHeight && r.right <= window.innerWidth, onTop: top === e };
}, MOCK);

// フォーカス中の要素（焦点の輪を含む）が「練習用」と重なるか、画面の外なら、その要素の名前を返す。問題なければ null。
const focusHidden = (page) => page.evaluate((sel) => {
  const a = document.activeElement;
  const cs = getComputedStyle(a);
  const ring = parseFloat(cs.outlineWidth) + parseFloat(cs.outlineOffset);
  const f = a.getBoundingClientRect();
  const m = document.querySelector(sel).getBoundingClientRect();
  const over = f.left - ring < m.right && f.right + ring > m.left && f.top - ring < m.bottom && f.bottom + ring > m.top;
  const out = f.bottom <= 0 || f.top >= window.innerHeight;
  return over || out ? `${a.dataset.testid ?? a.tagName} ${a.dataset.path ?? ''} ${Math.round(f.top)}` : null;
}, MOCK);

test('左が 100 行を超えるページを一番下までスクロールしても「練習用」が画面の中に残り、フォーカスを隠さない', { timeout: 120000 }, async () => {
  const ir = longPageIr();
  await withDeliveryCopy(async (dir) => {
    fs.writeFileSync(path.join(dir, 'ir', 'main.json'), ir);
    await withServer({ dir, base: BASE }, async (srv) => {
      for (const [width, height] of [[1280, 800], [360, 800], [640, 400]]) {
        for (const reducedMotion of ['no-preference', 'reduce']) {
          const where = `${width}px・${reducedMotion}`;
          const { page, context, rec } = await openPage(browser, { origin: srv.origin, viewport: { width, height } });
          await page.emulateMedia({ reducedMotion });
          await page.goto(srv.url);
          await waitMounted(page);
          if (width < 960) await page.click('#pane-tab-artifacts');
          const rows = await page.locator('[data-testid="shell-left"] [data-path]:visible').count();
          assert.ok(rows > 100, `${where}: 左の行が 100 行を超える: ${rows}`);

          const { ids, positive } = await listFocusables(page);
          assert.equal(positive, 0, `${where}: 正の tabindex が無い`);
          assert.ok(ids.length > 100, `${where}: フォーカスできる要素が 100 を超える: ${ids.length}`);
          const inRow = await page.evaluate((sel) => {
            const m = document.querySelector(sel).getBoundingClientRect();
            const t = document.querySelector('[data-testid="menu-toggle"]').getBoundingClientRect();
            return window.scrollY === 0 && m.top >= t.top && m.bottom <= t.bottom;
          }, MOCK);
          assert.ok(inRow, `${where}: スクロール 0 では上部の行の中にある`);

          await page.evaluate(() => window.scrollTo({ top: document.documentElement.scrollHeight, behavior: 'instant' }));
          assert.ok(await page.evaluate(() => window.scrollY > window.innerHeight), `${where}: 画面 1 つ分を超えてスクロールした`);
          assert.deepEqual(await probe(page), [], where);
          assert.deepEqual(await mockOnScreen(page), { inside: true, onTop: true }, `${where}: 一番下`);

          for (const [key, start, step] of [['Shift+Tab', ids.length - 1, -1], ['Tab', 0, 1]]) {
            await focusAt(page, start);
            const hidden = [];
            for (let i = start + step; i >= 0 && i < ids.length; i += step) {
              await page.keyboard.press(key);
              assert.equal(await focusIndex(page), i, `${where}: ${key} の順`);
              const h = await focusHidden(page);
              if (h) hidden.push(h);
            }
            assert.deepEqual(hidden, [], `${where}: ${key} で移った先が「練習用」に隠れない`);
          }
          const s = summarize(rec);
          assert.deepEqual([s.pageErrors, s.csp], [0, 0], where);
          await context.close();
        }
      }
    });
  });
});
