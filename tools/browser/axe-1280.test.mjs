// 配信する設定の画面を幅 1280px で axe-core 4.11.0 により検査する試験（TASK-367 1/2。A11Y-1。A11Y-2 の幅 360px は #1022。#1021）。
//
// 判定の範囲（docs/testing.md 5.555）:
//   A1 配信する設定の写しに CH-0〜CH-3 の形の 20 Step の IR（csp-runs の D3 と同じ author-preview の variantOf）を置き、幅 1280px・CSP ありで
//      DOM だけの観察で最後まで通す。検査する時点は次の 46 回で、各回の違反（violations）が全影響度で KNOWN（既知の違反）だけであること
//        - 各 Step の入った直後 20 回と、確認待ち（受付済み）16 回
//        - ヒントを持つ Step（main/st-0-1・main/st-1-1・main/st-1-5）の入った直後に「ヒントを開く」を押した後の 3 回
//        - 最後の達成の後の 1 回と、そこで左のビューの選択のボタンを 1 つずつ押した後の、選ばれていなかった種類の 6 回
//      あわせて、配信元以外への通信 0・CSP の違反 0・ページ内エラー 0・`window.__fandheTest` が無いこと
//      KNOWN は 2026-11-28 の初回の実行で見つけ、この PR では直さずに固定した違反（A11Y-1 の 0 件は未達）。KNOWN が 46 回とも出ることも
//      求めるので、直した時点でこの試験が落ち、KNOWN を消す変更を促す（黙って残らない）。KNOWN 以外の違反が 1 件でも出れば落ちる
//   C1 道具の自己確認。同じ画面に代替文の無い画像を 1 個足すと、足す前に無かった `image-alt` が critical で検出される
// 数える集合・axe の差し込みは axe.mjs の冒頭。全影響度で 0 件を求めるので、重大・深刻の 0 件はその内側にある
// 範囲外・限界:
//   - `color-contrast` は axe が背景を確定できず `incomplete` になる（PoC-12 の A8）。incomplete は合否に使わず件数を diagnostic に残す。
//     コントラストは contrast.test.mjs（docs/testing.md 5.551）が計算で確かめている
//   - 幅 360px の両ペインは axe-360.test.mjs（#1022）。左のビューの項目の対応づけ（ART-10。#1031）は扱わない
//   - spec の「CH-0〜CH-3 の全 22 Step」は PoC-12 の試作の教材の数で、試験用の教材 `ch0_3` は 20 Step（本物は教材 repo の TASK-642）。
//     46 回の内訳は上のとおりこの教材で数え直したもので、PoC-12 の 46 回と時点が一致するわけではない
//   - Chromium だけ。自動の検査で、人の評価・読み上げの確認には数えない
// 入力: FANDHE_WEB_DIR（配信する設定）。未設定・不在は skip にせず失敗にする。呼び出し元は scripts/test-browser.sh（make test-browser）。
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import { launchBrowser, channelFromEnv } from './harness.mjs';
import { mouseDriver } from './ch0-3-journey.mjs';
import { runAxe, withDeliveryPage, scanJourney } from './axe.mjs';

const VIEWPORT = { width: 1280, height: 900 };

let browser;

before(async () => {
  const dir = process.env.FANDHE_WEB_DIR;
  assert.ok(dir && fs.statSync(dir, { throwIfNoEntry: false })?.isDirectory(), 'FANDHE_WEB_DIR must point to a delivery web directory');
  browser = await launchBrowser({ channel: channelFromEnv() });
});

after(async () => {
  if (browser) await browser.close();
});

test('A1: 幅 1280px で CH-0〜CH-3 の 20 Step を通し、46 回の axe の検査で既知の違反のほかは全影響度で 0 件', { timeout: 600000 }, async () => {
  await withDeliveryPage(browser, VIEWPORT, (page) => scanJourney(page, 'axe-1280', { driver: mouseDriver(page) }));
});

test('C1: 自己確認。代替文の無い画像を足すと image-alt が critical で検出される', { timeout: 120000 }, async () => {
  await withDeliveryPage(browser, VIEWPORT, async (page) => {
    const ids = (r) => r.violations.map((v) => v.id);
    assert.ok(!ids(await runAxe(page)).includes('image-alt'), '足す前は image-alt が無い');
    await page.evaluate(() => {
      const img = document.createElement('img');
      img.src = 'icon.svg';
      img.width = 24;
      img.height = 24;
      document.querySelector('[data-testid="workshop-root"]').append(img);
    });
    const r = await runAxe(page);
    const hit = r.violations.find((v) => v.id === 'image-alt');
    assert.ok(hit, `image-alt が検出されない: ${JSON.stringify(ids(r))}`);
    assert.equal(hit.impact, 'critical');
  });
});
