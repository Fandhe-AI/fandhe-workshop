// 4 つの幅（1280px・960px・959px・360px）で CH-1 の 6 Step を通す試験（SHELL-1。TASK-517 2/2）。
//
// 解釈: CH-1 から始める口（直接リンク。TASK-109）がまだ無いため、試験用の教材（`?fixture=ch0-3`）を CH-0 から通し、
// CH-1 の最後（`main/st-1-6`）を終えて `main/st-2-1` に入るまで進める（`main/st-1-1`〜`st-1-6` が CH-1 の 6 Step）。
// 操作は実クリックと実キーだけで行う。960px 未満では、操作の前に要るタブ（指す・見るのは成果物、答える・入力する・
// 決めるのは操作）を、tablist が見えているときだけクリックして選ぶ。見えているかは幅ではなく計算された display で判定する。
//
// 確かめること:
//   - 台帳がすべて合格（各方式の口の数・確認待ちの口）で、エンジンの警告・無視が 0 件、ページ内のエラーが 0 件
//   - 959px・360px では、通しの途中でタブを 1 回以上切り替えた。1280px・960px では 0 回（tablist が見えない）
//   - 24×24 CSS px 未満の操作対象が 0 件（A11Y-3。TASK-368 1/2。#1024）。CH-1 に入った時点から通しの終わりまで、
//     各 Step の入った直後と確認待ちの時点ごとに、描画ボックスのある操作対象（`observeNarrow` の集合。
//     a11y::TARGET_SIZE_SELECTOR）の外枠を幅・高さとも 24px と比べる。WCAG 2.5.8 の間隔の例外（24px の円が
//     重ならなければ可）は使わない。文中のリンクは集合に入らない（`a` は数えない。画面に文中のリンクは無い）
//   - 測った集合に、左の指せる行（`[data-action="ui"]`）と OS の選択（`os-select`）が 1 回以上入っている
//     （集合が空振りで 0 件にならないことの確かめ。960px 未満では隠れたパネルを数えないため、通しのタブの切り替えで両方の面を測る）
// 確かめないこと:
//   - 360px の横スクロール（TASK-518 の担当。diagnostic に残す）。CH-1 の通しでの操作の欠け（#1025）・320px（#1033）
//   - 試験の出力に、入力した値は出さない（名前・件数・合否だけ）
//
// 入力: FANDHE_WEB_TEST_DIR（TEST_HOOKS=1）。未設定・不在は失敗にする。
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import {
  launchBrowser, channelFromEnv, withServer, openPage, summarize, waitMounted, observeNarrow, openMenu, MENU_TOGGLE,
} from './harness.mjs';
import {
  ledger, mouseDriver, journey, engine, paneAware,
} from './ch0-3-journey.mjs';

const BASE = '/fandhe-shell-widths/';
const QUERY = '?fixture=ch0-3';
const WIDTHS = [1280, 960, 959, 360];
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

for (const width of WIDTHS) {
  test(`幅 ${width}px で CH-1 の 6 Step を通せる`, async () => {
    await withServer({ dir: process.env.FANDHE_WEB_TEST_DIR, base: BASE }, async (srv) => {
      const { page, context, rec } = await openPage(browser, { origin: srv.origin, viewport: { width, height: 800 } });
      const L = ledger();
      const counter = { clicks: 0 };
      await page.goto(`${srv.url}${QUERY}`);
      await waitMounted(page);
      assert.equal(await page.evaluate(() => typeof window.__fandheTest?.stateJson), 'function', 'test hooks are missing');
      const scene = `${width}px`;
      // CH-1 に入ってからの各時点で、24px 未満の操作対象と、測った集合に左の行・OS の選択が入ったかを集める。
      const small = new Set();
      const seen = { rows: 0, os: 0 };
      let measured = false;
      const onStep = async (uid) => {
        if (!measured && uid !== 'main/st-1-1') return;
        // OS の選択は「…」のメニューの中なので、最初の 1 回はメニューを開いて測る。
        const menu = !measured;
        if (menu) await openMenu(page);
        measured = true;
        const measure = async () => {
          const o = await observeNarrow(page);
          for (const t of o.small) small.add(`${uid} ${t.tag}[${t.id}] ${t.w}x${t.h}`);
          const c = await page.evaluate(() => {
            const shown = (sel) => [...document.querySelectorAll(sel)].filter((el) => el.getClientRects().length > 0).length;
            return { rows: shown('[data-action="ui"]'), os: shown('[data-testid="os-select"]') };
          });
          seen.rows += c.rows;
          seen.os += c.os;
        };
        await measure();
        if (menu) await page.click(MENU_TOGGLE);
        // Step に入った時点は「入力」の側なので、狭い幅では左の行を出してもう一度測る。
        if (width < 960) {
          await page.click('#pane-tab-artifacts');
          await measure();
          await page.click('#pane-tab-ops');
        }
      };
      await journey(page, paneAware(page, mouseDriver(page), counter), scene, L, 'main/st-2-1', { onStep });
      L.check(scene, `24px 未満の操作対象が 0 件${small.size ? `（${[...small].join(', ')}）` : ''}`, measured && small.size === 0);
      L.check(scene, '測った集合に左の指せる行が入った', seen.rows > 0);
      L.check(scene, '測った集合に OS の選択が入った', seen.os > 0);
      const e = await engine(page);
      L.check(scene, 'main/st-2-1 に入った', e.current === 'main/st-2-1');
      L.check(scene, 'エンジンの警告が 0 件', e.log.filter((r) => r.kind === 'warning').length === 0);
      L.check(scene, 'エンジンの無視が 0 件', e.log.filter((r) => r.kind === 'ignored').length === 0);
      const narrow = width < 960;
      L.check(scene, narrow ? 'タブを 1 回以上切り替えた' : 'タブの切り替えが 0 回', narrow ? counter.clicks >= 1 : counter.clicks === 0);
      const s = summarize(rec);
      L.check(scene, 'ページ内のエラーが 0 件', s.pageErrors === 0);
      L.check(scene, 'CSP 違反が 0 件', s.csp === 0);
      const overflowX = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
      console.log(`diagnostic ${scene}: tab clicks=${counter.clicks} overflowX=${overflowX} rows-seen=${seen.rows} os-seen=${seen.os} ledger=${L.summary()}`);
      assert.deepEqual(L.failed(), [], JSON.stringify({ rec }));
      await context.close();
    });
  });
}
