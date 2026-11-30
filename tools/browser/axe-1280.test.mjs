// 配信する設定の画面を幅 1280px で axe-core 4.11.0 により検査する試験（TASK-367 1/2。A11Y-1。A11Y-2 の幅 360px は #1022。#1021）。
//
// 判定の範囲（docs/testing.md 5.555）:
//   A1 配信する設定の写しに CH-0〜CH-3 の形の 20 Step の IR（csp-runs の D3 と同じ author-preview の variantOf）を置き、幅 1280px・CSP ありで
//      DOM だけの観察で最後まで通す。検査する時点は次の 46 回で、各回の違反（violations）が全影響度で 0 件であること
//        - 各 Step の入った直後 20 回と、確認待ち（受付済み）16 回
//        - ヒントを持つ Step（main/st-0-1・main/st-1-1・main/st-1-5）の入った直後に「ヒントを開く」を押した後の 3 回
//        - 最後の達成の後の 1 回と、そこで左のビューの選択のボタンを 1 つずつ押した後の、選ばれていなかった種類の 6 回
//      あわせて、配信元以外への通信 0・CSP の違反 0・ページ内エラー 0・`window.__fandheTest` が無いこと
//      初回（2026-11-28）に出た右の入力欄の `label`（critical）は、見える `<label for>` を付けて直した（#2284）
//      ART-10（#1031。docs/testing.md 5.560）: 同じ 46 回の結果から左のエリア（shell-left）の子孫のノードの違反と、左のエリアの
//      24×24 CSS ピクセル未満の操作対象（harness.mjs の observeNarrow）を取り出し、tablist の誤り（axe.mjs の TABLIST_RULES）・
//      24px 未満・重大と深刻・その他の 4 区分がどれも 0 件で、7 種のビュー（アプリのデモを含む）がそれぞれ項目つきで検査されたこと
//      チェックポイントの 3 時点（#2342。docs/testing.md 5.570）: 46 回とは別に、`main/st-1-6` に入った直後に上部の
//      「チェックポイントを保存」を押した後・次の Step（`main/st-2-1`）に入った直後・最後の検査の後にその保存へ復帰した後の 3 回を
//      検査し、違反が全影響度で 0 件・ART-10 の 4 区分が 0 件で、3 回とも一覧に 1 件以上あること。各回の一覧の件数は diagnostic に残す
//   C1 道具の自己確認。同じ画面に代替文の無い画像を 1 個足すと、足す前に無かった `image-alt` が critical で検出される
//   C3 ART-10 の抽出の自己確認。右のエリアに親の無い role=tab を足すとページ全体では出るが左の抽出には入らず、左のエリアに同じものと
//      高さ 20px のボタンを足すと、tablist の誤り（aria-required-parent）・重大と深刻・24px 未満の各 1 件として出る
// 数える集合・axe の差し込みは axe.mjs の冒頭。全影響度で 0 件を求めるので、重大・深刻の 0 件はその内側にある
// 範囲外・限界:
//   - `color-contrast` は axe が背景を確定できず `incomplete` になる（PoC-12 の A8）。incomplete は合否に使わず件数を diagnostic に残す。
//     コントラストは contrast.test.mjs（docs/testing.md 5.551）が計算で確かめている
//   - 幅 360px の両ペインは axe-360.test.mjs（#1022）
//   - ART-10: 試験用の教材 ch0_3 の行は属性 kind を持たないので、アプリのデモの行はすべて文字（text）で、タブ・ボタン・欄の行は
//     この通しに出ない。親の role=tablist（PoC-12 の A5）の再発はこの通しで拾えるが、タブの行の属性は app_demo_view_b_contract
//     （native）と app-demo-view の AD7 が持つ。本物の教材での確認は教材 repo の TASK-643
//   - spec の「CH-0〜CH-3 の全 22 Step」は PoC-12 の試作の教材の数で、試験用の教材 `ch0_3` は 20 Step（本物は教材 repo の TASK-642）。
//     46 回の内訳は上のとおりこの教材で数え直したもので、PoC-12 の 46 回と時点が一致するわけではない
//   - Chromium だけ。自動の検査で、人の評価・読み上げの確認には数えない
// 入力: FANDHE_WEB_DIR（配信する設定）。未設定・不在は skip にせず失敗にする。呼び出し元は scripts/test-browser.sh（make test-browser）。
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import { launchBrowser, channelFromEnv } from './harness.mjs';
import { mouseDriver } from './ch0-3-journey.mjs';
import {
  runAxe, withDeliveryPage, scanJourney, art10Of, LEFT,
} from './axe.mjs';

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

test('A1: 幅 1280px で CH-0〜CH-3 の 20 Step を通し、46 回とチェックポイントの 3 回の axe の検査で違反が全影響度で 0 件', { timeout: 600000 }, async () => {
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

test('C3: 自己確認。左のエリアの抽出（ART-10）が tablist の誤りと 24px 未満の操作対象を拾い、右のエリアの同じ誤りは拾わない', { timeout: 120000 }, async () => {
  await withDeliveryPage(browser, VIEWPORT, async (page) => {
    const before = art10Of((await runAxe(page)).left);
    assert.deepEqual(before, { tablist: [], small: [], severe: [], other: [] }, '足す前は左の項目が 0 件');
    // 右のエリアに親の tablist の無い role=tab を足す。ページ全体では出るが、左の抽出には入らない。
    await page.evaluate(() => {
      const tab = document.createElement('span');
      tab.setAttribute('role', 'tab');
      tab.textContent = 'x';
      document.querySelector('[data-testid="shell-right"]').append(tab);
    });
    const right = await runAxe(page);
    assert.ok(right.violations.some((v) => v.id === 'aria-required-parent'), `右に足した role=tab がページ全体で出ない: ${JSON.stringify(right.violations)}`);
    assert.deepEqual(art10Of(right.left).tablist, [], '右のエリアの誤りは左の抽出に入らない');
    // 左のエリアに同じ role=tab と、高さ 20px のボタンを足す（CSSOM の el.style。CSP の下でも動く）。
    await page.evaluate((left) => {
      const root = document.querySelector(left);
      const tab = document.createElement('span');
      tab.setAttribute('role', 'tab');
      tab.textContent = 'y';
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.textContent = 'z';
      btn.style.height = '20px';
      btn.style.minHeight = '0';
      root.append(tab, btn);
    }, LEFT);
    const a = art10Of((await runAxe(page)).left);
    assert.deepEqual(a.tablist.map((v) => v.id), ['aria-required-parent'], `左の tablist の誤りが 1 規則で出る: ${JSON.stringify(a.tablist)}`);
    assert.ok(a.severe.some((v) => v.id === 'aria-required-parent'), '重大・深刻にも数える');
    assert.deepEqual(a.small.map((x) => [x.tag, x.h]), [['button', 20]], `左の 24px 未満の操作対象が 1 件: ${JSON.stringify(a.small)}`);
  });
});
