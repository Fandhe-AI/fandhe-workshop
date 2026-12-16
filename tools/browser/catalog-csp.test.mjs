// 教材一覧の試験用の写しで、通信 0 件・CSP 違反 0 件を数える試験（INDEX-15。TASK-600。D-156。docs/testing.md 5.612）。
//
// 判定の範囲（SAFE-13・SAFE-16 の方式。リンクは DOM の `a[href]` から取り、一覧の中身に依らない）:
//   S 一覧の index.html の CSP の meta が `<meta charset>` の直後にちょうど 1 つあり、内容が SAFE-13 と同じ（inspectCspMeta）
//   R 一覧を開き、全リンクを DOM の順に 1 回ずつ実クリックで辿って戻る間、CSP あり・なしの両方で、配信元以外への通信・
//     通信の API の呼び出し・CSP の違反・コンソールの CSP 警告・ページ内エラー・HTTP の失敗が 0 件。配信元への要求の種類が
//     CSP の有無で同じで、各リンクの行き先の文書を 1 回以上取得している
//   C 外部の画像を入れた欠陥の写し: CSP ありでは配信元以外への通信 0 件（試み 1 件は CSP が止める）・img-src の違反 1 件で、
//     画像の代わりに代替の文字が出る。
//     CSP なしでは同じ画像が配信元以外への通信 1 件に数えられる（計数が空振りでないことの対照）
// 限界: Chromium だけ。egress.mjs の許可するパスの一覧（offAllowlist）はエンジンの配信物の構成要素なので当てず、
//   配信元の中のパスは R の要求の種類で見る。リンクの行き先は代役の静的なページで、教材の画面は開かない。
// 範囲外: Pages の実物での `<meta>` の CSP の効き（TASK-603。D-156）、教材 repo の実物の一覧、
//   キーボード・幅・axe（INDEX-14。catalog-a11y.test.mjs）。呼び出し元は scripts/test-browser.sh（make test-browser）。
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import {
  launchBrowser, channelFromEnv, openPage, inspectCspMeta, stripCspMeta, cspConsoleMessages, requestKinds, summarize,
} from './harness.mjs';
import { attachEgress, egressCounts, egressFailures, EGRESS_KEYS } from './egress.mjs';
import { withCatalog, CATALOG_DIR, CATALOG_BASE } from './catalog-copy.mjs';

// offAllowlist はエンジンの配信物の構成要素の一覧に照らす区分で、一覧の写しには当たらない（上の「限界」）。
const KEYS = EGRESS_KEYS.filter((k) => k !== 'offAllowlist');
const EXTERNAL_IMG = '<img class="shot" src="https://example.invalid/pack.png" alt="サンプル教材の画面">';
const IMG_EDIT = { 'index.html': [['<h2>サンプル教材</h2>', `<h2>サンプル教材</h2>${EXTERNAL_IMG}`]] };

let browser;

before(async () => {
  browser = await launchBrowser({ channel: channelFromEnv() });
});

after(async () => {
  if (browser) await browser.close();
});

// 写しを開き、fn(page, srv) の後の記録（rec・egress の件数・要求の種類）を返す。
async function runList(edits, csp, fn) {
  return withCatalog(edits, async (srv) => {
    const { page, context, rec } = await openPage(browser, { origin: srv.origin, viewport: { width: 1280, height: 800 } });
    try {
      const eg = await attachEgress(context, { origin: srv.origin, base: CATALOG_BASE });
      await page.goto(srv.url);
      const extra = await fn(page, srv);
      return { rec, counts: egressCounts(eg, rec), kinds: requestKinds(rec, { origin: srv.origin, base: CATALOG_BASE, exclude: [] }), extra };
    } finally {
      await context.close();
    }
  }, { csp });
}

// 全リンクを DOM の順に 1 回ずつ実クリックで辿り、行き先の読み込みを待って一覧へ戻る。辿った行き先のパスの一覧を返す。
async function followAll(page, srv) {
  const hrefs = await page.$$eval('a[href]', (as) => as.map((a) => a.getAttribute('href')));
  assert.ok(hrefs.length >= 1, 'the list has at least one link');
  const visited = [];
  for (let i = 0; i < hrefs.length; i += 1) {
    await Promise.all([page.waitForURL((u) => u.href !== srv.url), page.locator('a[href]').nth(i).click()]);
    visited.push(new URL(page.url()).pathname);
    await page.goBack();
    assert.equal(page.url(), srv.url, 'back to the list');
  }
  return { hrefs, visited };
}

test('S: 一覧の index.html の CSP の meta が charset の直後にちょうど 1 つあり、内容が SAFE-13 と同じ', () => {
  const html = fs.readFileSync(path.join(CATALOG_DIR, 'index.html'), 'utf8');
  assert.deepEqual(inspectCspMeta(html), { ok: true, problems: [] });
  // 対照: 除いた写しは不合格になる（検査が空振りでない）
  assert.equal(inspectCspMeta(stripCspMeta(html).html).ok, false);
});

test('R: 全リンクを辿る間、CSP あり・なしとも通信・違反・CSP 警告・エラーが 0 件で、要求の種類が同じ', async (t) => {
  const runs = {};
  for (const csp of [true, false]) {
    const r = await runList({}, csp, followAll);
    t.diagnostic(`CSP ${csp ? 'あり' : 'なし'}: kinds=${JSON.stringify(r.kinds)} visited=${JSON.stringify(r.extra.visited)}`);
    assert.deepEqual(egressFailures(r.counts, KEYS), [], `CSP ${csp}`);
    assert.deepEqual(cspConsoleMessages(r.rec), [], `CSP ${csp}: console`);
    assert.deepEqual(r.rec.pageErrors, [], `CSP ${csp}: page errors`);
    const s = summarize(r.rec);
    assert.deepEqual([s.failed, s.httpErrors], [0, 0], `CSP ${csp}: failed/httpErrors`);
    // 各リンクの行き先の文書を取得している（辿った列が href の順と一致し、要求の種類に載る）
    const expected = r.extra.hrefs.map((h) => new URL(h, `http://x${CATALOG_BASE}`).pathname);
    assert.deepEqual(r.extra.visited, expected, `CSP ${csp}: visited`);
    for (const p of expected) {
      assert.ok(r.kinds.includes(`${p.slice(CATALOG_BASE.length)} document 200`), `CSP ${csp}: ${p} in ${JSON.stringify(r.kinds)}`);
    }
    runs[csp] = r.kinds;
  }
  assert.deepEqual(runs.true, runs.false);
});

// 欠陥の写しの画像の状態（読めたか・代替の文字が描かれる幅があるか）。
const imgState = (page) => page.$eval('img.shot', (img) => ({
  loaded: img.complete && img.naturalWidth > 0, alt: img.alt, width: img.getBoundingClientRect().width,
}));

test('C: 外部の画像を入れた写しは、CSP ありで配信元以外への通信 0 件・代替の文字が出て、CSP なしでは通信 1 件に数えられる', async (t) => {
  const on = await runList(IMG_EDIT, true, imgState);
  t.diagnostic(`CSP あり: counts=${JSON.stringify(on.counts)} img=${JSON.stringify(on.extra)} csp=${JSON.stringify(on.rec.csp)}`);
  // CSP が止めた読み込みも request の事象には出る（試み 1 件）が、配信元の外への経路（route）には届かない（通信 0 件）。
  assert.deepEqual([on.counts.external, on.counts.offOriginRequests], [0, 1]);
  assert.deepEqual(on.rec.csp.map((v) => v.violatedDirective), ['img-src']);
  assert.equal(on.extra.loaded, false);
  assert.equal(on.extra.alt, 'サンプル教材の画面');
  assert.ok(on.extra.width > 0, 'the alt text is laid out');
  const off = await runList(IMG_EDIT, false, imgState);
  t.diagnostic(`CSP なし: counts=${JSON.stringify(off.counts)}`);
  assert.equal(off.counts.external, 1);
});
