// 同じオリジンの別の配信先で、同じ教材の履歴が混ざらないことの試験（TASK-327。SAVE-15・D-56。#925）。
//
// 保存の鍵は配信先のパスの先頭 1 区間を含む（contract の `DeliveryScope`）。1 つの配信元に、同じ配信物（教材の ID・版・開始点が同じ）を
// `/alpha/`・`/beta/` と根 `/` の 3 か所に並べ、1 つの browser context（同じ保存領域）で順に開く。
//
// 確かめること（CSP あり・なし。配信する設定。試験用の口なし。DOM と保存先の鍵だけの観察）:
//   1. ある配信先に記録が無ければ、別の配信先に同じ教材の記録があっても最初の Step から始まり、開いただけでは何も書かない。
//   2. 進めると、その配信先の鍵が 1 本だけ増え、別の配信先の値は 1 バイトも変わらない。
//   3. 鍵の文字列は `<接頭辞>/<先頭 1 区間（根は ~）>/<教材の ID>/<最初の開始点の ID>` のまま（変えると、保存済みの記録が見えなくなる）。
//   4. それぞれの配信先に戻る・再読み込みすると、その配信先で進めた Step が出る。
//
// 範囲外: 先頭 1 区間より後ろだけが違う配信（versioned-url）・削除が別の配信先に届かないこと（delete-outcome）・公開サイトでの確認。
// 失敗の文に保存した値を出さない。入力: FANDHE_WEB_AUTHOR_DIR（IR_FILE つき・TEST_HOOKS なしの配信物）。未設定・不在は失敗にする。
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import {
  launchBrowser, channelFromEnv, withServer, withCspMode, openPage, waitMounted, summarize,
} from './harness.mjs';
import { choiceSel, NEXT_STEP, T } from './ch0-3-journey.mjs';
import { domObserver03, TITLES } from './author-preview.mjs';

const PREFIX = 'fandhe-workshop/history/';
const FIRST = 'main/st-0-1';
const SECOND = 'main/st-0-2a';
const THIRD = 'main/st-0-2b';
// 配信先のパス・鍵の区間・その配信先で進める先の Step。続けて開く 2 つは別の Step にして、混ざれば表示で分かるようにする。
const SITES = [
  { url: '/alpha/', segment: 'alpha', goal: SECOND },
  { url: '/beta/', segment: 'beta', goal: THIRD },
  { url: '/', segment: '~', goal: SECOND },
];

let browser;
let authorDir;

before(async () => {
  authorDir = process.env.FANDHE_WEB_AUTHOR_DIR;
  assert.ok(authorDir && fs.statSync(authorDir, { throwIfNoEntry: false })?.isDirectory(), 'FANDHE_WEB_AUTHOR_DIR must point to a web directory built with IR_FILE and without TEST_HOOKS');
  browser = await launchBrowser({ channel: channelFromEnv() });
});

after(async () => {
  if (browser) await browser.close();
});

const observe = domObserver03();

// 保存先の履歴の { 鍵: 値 }。値は比較にだけ使い、失敗の文に出さない。
const saved = async (page) => Object.fromEntries((await page.evaluate((p) => Object.entries(localStorage)
  .filter(([k]) => k.startsWith(p)), PREFIX)).sort());

const titleOf = (page) => page.locator('[data-testid="step-title"]').textContent();

async function open(page, srv, url) {
  await page.goto(`${srv.origin}${url}`);
  await waitMounted(page);
}

async function advance(page, goal) {
  await page.click(choiceSel('opt-right'), { timeout: T });
  await observe.at(page, FIRST, 'accepted');
  await page.click('[data-testid="part-artifact-view"] [data-row="cards/notice"]', { timeout: T });
  await page.click(NEXT_STEP, { timeout: T });
  await observe.at(page, SECOND, 'entered');
  if (goal === SECOND) return;
  await page.click(choiceSel('opt-read-a'), { timeout: T });
  await observe.at(page, SECOND, 'accepted');
  await page.click(choiceSel('ans-a-ok'), { timeout: T });
  await observe.at(page, THIRD, 'entered');
}

for (const csp of [true, false]) {
  test(`同じオリジンの別の配信先で同じ教材の履歴が混ざらない（CSP ${csp ? 'あり' : 'なし'}）`, { timeout: 300000 }, async () => {
    const root = fs.mkdtempSync(path.join(os.tmpdir(), 'fandhe-delivery-keys-'));
    try {
      await withCspMode({ dir: authorDir, csp }, async (dir) => {
        for (const { url } of SITES) fs.cpSync(dir, path.join(root, url), { recursive: true });
      });
      const ir = JSON.parse(fs.readFileSync(path.join(root, 'ir', 'main.json'), 'utf8'));
      const keyOf = ({ segment }) => `${PREFIX}${segment}/${ir.pack.id}/${ir.starts[0].id}`;

      await withServer({ dir: root, base: '/' }, async (srv) => {
        const { page, context, rec } = await openPage(browser, { origin: srv.origin });
        try {
          for (const [i, site] of SITES.entries()) {
            await open(page, srv, site.url);
            assert.equal(await titleOf(page), TITLES[FIRST], `${site.url}: starts fresh, not from another delivery`);
            const others = await saved(page);
            assert.equal(Object.keys(others).length, i, `${site.url}: opening writes nothing`);
            await advance(page, site.goal);
            await page.waitForFunction(([p, n]) => Object.keys(localStorage).filter((k) => k.startsWith(p)).length > n, [PREFIX, i], { timeout: T });
            const now = await saved(page);
            assert.equal(Object.keys(now).length, i + 1, `${site.url}: exactly one new key`);
            for (const k of Object.keys(others)) assert.ok(now[k] === others[k], `${site.url}: the other delivery is unchanged`);
          }
          for (const site of SITES) {
            await open(page, srv, site.url);
            for (const how of ['navigated', 'reloaded']) {
              if (how === 'reloaded') {
                await page.reload();
                await waitMounted(page);
              }
              assert.equal(await titleOf(page), TITLES[site.goal], `${site.url} (${how}): its own step`);
            }
          }
          assert.deepEqual(Object.keys(await saved(page)), SITES.map(keyOf).sort(), 'one key per delivery, in the form saved so far');
          const s = summarize(rec);
          assert.deepEqual([s.csp, s.pageErrors, s.consoleErrors], [0, 0, 0], 'csp, page errors, console errors');
        } finally {
          await context.close();
        }
      });
    } finally {
      fs.rmSync(root, { recursive: true, force: true });
    }
  });
}
