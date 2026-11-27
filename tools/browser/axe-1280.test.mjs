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
// 数える集合: WCAG 2.0〜2.2 の A・AA（タグ `wcag2a`・`wcag2aa`・`wcag21a`・`wcag21aa`・`wcag22aa`）。重大＝critical、深刻＝serious。
//   全影響度で 0 件を求めるので、重大・深刻の 0 件はその内側にある
// axe の差し込み: 配信物の CSP（インラインなし・`'wasm-unsafe-eval'` だけ）を外さず、`<script>` 要素も足さない。
//   axe.min.js の本文を Node の側で関数にし、`page.evaluate` に関数として渡す（CDP の Runtime.callFunctionOn）。
//   evaluate は CDP 経由で CSP の eval の制限を受けない（safety-control.test.mjs と同じ）。CSP の違反 0 の判定の対象は製品のコードで、
//   axe 自身の評価は対象外
// 範囲外・限界:
//   - `color-contrast` は axe が背景を確定できず `incomplete` になる（PoC-12 の A8）。incomplete は合否に使わず件数を diagnostic に残す。
//     コントラストは contrast.test.mjs（docs/testing.md 5.551）が計算で確かめている
//   - 幅 360px の両ペイン（#1022）と、左のビューの項目の対応づけ（ART-10。#1031）は扱わない
//   - spec の「CH-0〜CH-3 の全 22 Step」は PoC-12 の試作の教材の数で、試験用の教材 `ch0_3` は 20 Step（本物は教材 repo の TASK-642）。
//     46 回の内訳は上のとおりこの教材で数え直したもので、PoC-12 の 46 回と時点が一致するわけではない
//   - Chromium だけ。自動の検査で、人の評価・読み上げの確認には数えない
// 入力: FANDHE_WEB_DIR（配信する設定）。未設定・不在は skip にせず失敗にする。呼び出し元は scripts/test-browser.sh（make test-browser）。
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import { isDeepStrictEqual } from 'node:util';
import { fileURLToPath } from 'node:url';
import { launchBrowser, channelFromEnv, withServer, openPage, waitMounted } from './harness.mjs';
import { journey, ledger, mouseDriver, install } from './ch0-3-journey.mjs';
import { withDeliveryCopy } from './ch4-9-journey.mjs';
import { ORDER, domObserver03, variantOf } from './author-preview.mjs';

const BASE = '/fandhe-axe/';
const VIEWPORT = { width: 1280, height: 900 };
const IR_03 = fileURLToPath(new URL('../../crates/web/tests/data/ch0_3/ir.json', import.meta.url));
const AXE_JS = fileURLToPath(new URL('../../node_modules/axe-core/axe.min.js', import.meta.url));
const AXE_VERSION = '4.11.0';
const TAGS = ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'];
const HINT_STEPS = new Set(['main/st-0-1', 'main/st-1-1', 'main/st-1-5']);
const VIEW_BTN = '[data-testid="view-select-button"]';
const EXPECTED_SCANS = 46;
// 既知の違反（規則・影響度・位置）。右の入力欄（`draft-input`）は名前（label・aria-label）を持たない（hello.rs の「欄に aria は付けない」）。
// 直すのは a11y の契約の見直しと合わせて後の PR で行う（docs/testing.md 5.555・docs/known-gaps.md）。
const KNOWN = [{ id: 'label', impact: 'critical', targets: ['textarea'] }];

let browser;

before(async () => {
  const dir = process.env.FANDHE_WEB_DIR;
  assert.ok(dir && fs.statSync(dir, { throwIfNoEntry: false })?.isDirectory(), 'FANDHE_WEB_DIR must point to a delivery web directory');
  browser = await launchBrowser({ channel: channelFromEnv() });
});

after(async () => {
  if (browser) await browser.close();
});

// axe を画面へ入れる。本文は版の固定（package-lock.json）の node_modules から読み、版が違えば止める。
async function injectAxe(page) {
  // eslint-disable-next-line no-new-func -- ページへ関数として渡すための包み。Node の側では呼ばない
  await page.evaluate(new Function(fs.readFileSync(AXE_JS, 'utf8')));
  assert.equal(await page.evaluate(() => window.axe?.version), AXE_VERSION, 'axe-core の版');
}

// 1 回の検査。違反は規則・影響度・位置（CSS セレクタ）に、incomplete は規則の名前に縮めて返す。
const runAxe = (page) => page.evaluate(async (tags) => {
  const r = await window.axe.run(document, { runOnly: { type: 'tag', values: tags }, resultTypes: ['violations', 'incomplete'] });
  return {
    violations: r.violations.map((v) => ({ id: v.id, impact: v.impact, targets: v.nodes.map((n) => n.target.join(' ')) })),
    incomplete: r.incomplete.map((v) => v.id),
  };
}, TAGS);

// 画面を開いて fn を流し、配信元以外への通信・CSP の違反・ページ内エラーが 0 件であることを確かめる。
async function withDeliveryPage(fn) {
  await withDeliveryCopy(async (copy) => {
    fs.writeFileSync(`${copy}/ir/main.json`, JSON.stringify(variantOf(JSON.parse(fs.readFileSync(IR_03, 'utf8')))));
    await withServer({ dir: copy, base: BASE }, async (srv) => {
      const { page, context, rec } = await openPage(browser, { origin: srv.origin, viewport: VIEWPORT });
      try {
        await page.goto(srv.url);
        await waitMounted(page);
        assert.equal(await page.evaluate(() => typeof window.__fandheTest), 'undefined', '配信する設定に試験用の口がある');
        await injectAxe(page);
        await fn(page);
        assert.deepEqual(
          { external: rec.external, csp: rec.csp, pageErrors: rec.pageErrors, crashed: rec.crashed },
          { external: [], csp: [], pageErrors: [], crashed: false },
        );
      } finally {
        await context.close();
      }
    });
  });
}

test('A1: 幅 1280px で CH-0〜CH-3 の 20 Step を通し、46 回の axe の検査で既知の違反のほかは全影響度で 0 件', { timeout: 600000 }, async () => {
  await withDeliveryPage(async (page) => {
    const scans = [];
    const scan = async (point) => scans.push({ point, ...(await runAxe(page)) });
    const L = ledger();
    await install(page);
    await journey(page, mouseDriver(page), 'axe-1280', L, null, {
      chaptered: true,
      observe: domObserver03(),
      onStep: async (uid, phase) => {
        await scan(`${uid}/${phase}`);
        if (phase !== 'entered' || !HINT_STEPS.has(uid)) return;
        await page.click('[data-testid="hint-open"]');
        await page.waitForFunction(() => document.querySelectorAll('[data-testid="hint-stage"]').length === 1);
        await scan(`${uid}/hint`);
      },
    });
    assert.deepEqual(L.failed(), []);
    await scan('final');
    const kinds = await page.evaluate((b) => [...document.querySelectorAll(b)]
      .filter((x) => x.dataset.selected !== 'true').map((x) => x.dataset.payload), VIEW_BTN);
    for (const kind of kinds) {
      await page.click(`${VIEW_BTN}[data-payload="${kind}"]`);
      await page.waitForFunction(([b, k]) => document.querySelector(`${b}[data-payload="${k}"]`)?.dataset.selected === 'true', [VIEW_BTN, kind]);
      await scan(`view:${kind}`);
    }
    assert.equal((await page.evaluate(() => window.__run)).raw, 0, 'raw-trigger の click が 0 回');
    const incomplete = {};
    for (const s of scans) for (const id of s.incomplete) incomplete[id] = (incomplete[id] ?? 0) + 1;
    console.log(`diagnostic axe-1280 scans=${scans.length} views=${kinds.length} incomplete=${JSON.stringify(incomplete)}`);
    const isKnown = (v) => KNOWN.some((k) => isDeepStrictEqual(k, v));
    const found = scans.map((s) => ({ point: s.point, violations: s.violations.filter((v) => !isKnown(v)) })).filter((s) => s.violations.length > 0);
    for (const f of found) console.log(`diagnostic axe-1280 violation ${f.point} ${JSON.stringify(f.violations)}`);
    const knownSeen = scans.filter((s) => KNOWN.every((k) => s.violations.some((v) => isDeepStrictEqual(v, k)))).length;
    console.log(`diagnostic axe-1280 known=${JSON.stringify(KNOWN)} seen=${knownSeen}/${scans.length}`);
    assert.equal(scans.length, EXPECTED_SCANS, `検査の回数: ${scans.map((s) => s.point).join(' ')}`);
    assert.ok(ORDER.every((u) => scans.some((s) => s.point === `${u}/entered`)), '全 Step の入った直後を検査した');
    assert.deepEqual(found, [], '既知の違反（KNOWN）以外の違反が全影響度で 0 件');
    assert.equal(knownSeen, scans.length, '既知の違反が 46 回とも出る（直したら KNOWN を消す）');
  });
});

test('C1: 自己確認。代替文の無い画像を足すと image-alt が critical で検出される', { timeout: 120000 }, async () => {
  await withDeliveryPage(async (page) => {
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
