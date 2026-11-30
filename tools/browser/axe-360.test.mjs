// 配信する設定の画面を幅 360px で、「操作」「成果物」の両ペインについて axe-core 4.11.0 により検査する試験（TASK-367 2/2。A11Y-2。#1022）。
//
// 判定の範囲（docs/testing.md 5.559）:
//   A2 axe-1280 の A1 と同じ画面・教材・46 の時点を、幅 360px・CSP ありで、操作の前に要るタブを選ぶドライバ（paneAware）で通す。
//      960px 未満では選んでいない tabpanel が display: none で axe の対象から外れるため、1 回の検査は「いま選んでいるペインで axe を流し、
//      もう一方のタブを押してもう一度流し、元のタブに戻す」とし、2 回の違反の和（重複を除く）を 1 回の結果とする。
//      各回の違反が全影響度で 0 件であること（1280px と同じ）。
//      ART-10（#1031。docs/testing.md 5.560）の左のエリアの抽出も 2 回の和で数え、axe-1280 の A1 と同じ 4 区分が 0 件であること。
//      チェックポイントの 3 時点（#2342。docs/testing.md 5.570）も axe-1280 の A1 と同じ時点を両ペインで検査する。
//      あわせて、配信元以外への通信 0・CSP の違反 0・ページ内エラー 0・`window.__fandheTest` が無いこと
//   C2 道具の自己確認。選んでいないペインに代替文の無い画像を 1 個足すと、いまのペインだけの検査では出ず、両ペインの検査では
//      `image-alt` が critical で出る（隠れたペインを見落とさないことの確認）
// 範囲外・限界:
//   - タブの切り替えそのものの契約は shell-tabs が持つ。ここでは検査のために押すだけ
//   - `color-contrast` の incomplete・Chromium だけ・自動の検査であることは axe-1280 と同じ
//   - ART-10 の抽出の自己確認は axe-1280 の C3 が持つ
// 入力: FANDHE_WEB_DIR（配信する設定）。未設定・不在は skip にせず失敗にする。呼び出し元は scripts/test-browser.sh（make test-browser）。
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import { launchBrowser, channelFromEnv } from './harness.mjs';
import { mouseDriver, paneAware } from './ch0-3-journey.mjs';
import { runAxe, withDeliveryPage, scanJourney } from './axe.mjs';

const VIEWPORT = { width: 360, height: 800 };
const TABS = '[data-testid="pane-tabs"]';

let browser;

before(async () => {
  const dir = process.env.FANDHE_WEB_DIR;
  assert.ok(dir && fs.statSync(dir, { throwIfNoEntry: false })?.isDirectory(), 'FANDHE_WEB_DIR must point to a delivery web directory');
  browser = await launchBrowser({ channel: channelFromEnv() });
});

after(async () => {
  if (browser) await browser.close();
});

// ペインを選ぶ（タブを押し、tablist の data-pane が写るまで待つ）。tablist が見えていなければ止める（2 列では両ペインが見えている）。
async function selectPane(page, pane) {
  const shown = await page.evaluate((s) => getComputedStyle(document.querySelector(s)).display !== 'none', TABS);
  assert.ok(shown, '幅 360px で tablist が見えている');
  if ((await page.getAttribute(TABS, 'data-pane')) === pane) return;
  await page.click(`#pane-tab-${pane}`);
  await page.waitForFunction(([s, p]) => document.querySelector(s)?.dataset.pane === p, [TABS, pane]);
}

// 両ペインの検査。いまのペイン → もう一方 → 元に戻す。違反・incomplete と左の項目（ART-10）は重複を除いた和。
// 左のビューの種類と項目数・チェックポイントの一覧の項目数は DOM から読むのでペインによらず同じ値になる。
async function scanBothPanes(page) {
  const cur = await page.getAttribute(TABS, 'data-pane');
  const a = await runAxe(page);
  await selectPane(page, cur === 'ops' ? 'artifacts' : 'ops');
  const b = await runAxe(page);
  await selectPane(page, cur);
  const uniq = (xs) => [...new Map(xs.map((x) => [JSON.stringify(x), x])).values()];
  return {
    violations: uniq([...a.violations, ...b.violations]),
    incomplete: uniq([...a.incomplete, ...b.incomplete]),
    checkpoints: a.checkpoints,
    left: { violations: uniq([...a.left.violations, ...b.left.violations]), small: uniq([...a.left.small, ...b.left.small]), view: a.left.view },
  };
}

test('A2: 幅 360px で CH-0〜CH-3 の 20 Step を通し、両ペインの 46 回とチェックポイントの 3 回の axe の検査で違反が全影響度で 0 件', { timeout: 600000 }, async () => {
  await withDeliveryPage(browser, VIEWPORT, async (page) => {
    const counter = { clicks: 0 };
    await scanJourney(page, 'axe-360', {
      driver: paneAware(page, mouseDriver(page), counter),
      scanAt: scanBothPanes,
      beforeViewClick: (p) => selectPane(p, 'artifacts'),
    });
    assert.ok(counter.clicks >= 1, '通しの中でタブを 1 回以上切り替えた');
  });
});

test('C2: 自己確認。選んでいないペインの代替文の無い画像は、いまのペインだけでは出ず両ペインの検査で image-alt が critical で出る', { timeout: 120000 }, async () => {
  await withDeliveryPage(browser, VIEWPORT, async (page) => {
    await selectPane(page, 'ops');
    await page.evaluate(() => {
      const img = document.createElement('img');
      img.src = 'icon.svg';
      img.width = 24;
      img.height = 24;
      document.getElementById('pane-artifacts').append(img);
    });
    const ids = (r) => r.violations.map((v) => v.id);
    assert.ok(!ids(await runAxe(page)).includes('image-alt'), 'いまのペインだけの検査では image-alt が出ない');
    const r = await scanBothPanes(page);
    const hit = r.violations.find((v) => v.id === 'image-alt');
    assert.ok(hit, `両ペインの検査で image-alt が出ない: ${JSON.stringify(ids(r))}`);
    assert.equal(hit.impact, 'critical');
    assert.equal(await page.getAttribute(TABS, 'data-pane'), 'ops', '検査の後は元のペインに戻る');
  });
});
