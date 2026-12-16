// 教材一覧の試験用の写しに、キーボード・幅・axe-core の自動の確認を当てる試験（INDEX-14。TASK-599。D-156。docs/testing.md 5.611）。
//
// 判定の範囲（数える対象のリンクは DOM の `a[href]` から取り、一覧の中身に依らない）:
//   A axe-core 4.11.0（A11Y-1・A11Y-2 と同じ WCAG 2.0〜2.2 の A・AA）を幅 1280px・360px で当て、重大（critical）・深刻（serious）が 0 件。
//     それ以外の影響度と `incomplete` は合否に使わず diagnostic に残す（`incomplete` は合格に数えず、人の確認に回す）
//   K body から Tab だけで、DOM の `a[href]` のすべてに DOM の順に 1 回ずつ到達し、最後のリンクの次の Tab で文書の外へ出る（A11Y-16 の定義）
//   W 幅 360px・959px・960px・1280px で、横スクロールが 0（scrollWidth が clientWidth と幅の両方以下）、各リンクが 3 秒の上限の
//     Playwright の判定（click の trial。表示・安定・有効・ポインターを受ける）を通り、横にはみ出さない（A11Y-4 の定義）
//   C 欠陥の写しの自己確認: 代替文の無い画像で A が、tabindex の -1・正の値で K が、幅の広い要素・隠したリンクで W が失敗する
// 限界: Chromium だけ。opacity: 0 は Playwright が見えるとみなすため欠けにならない。リンク先の中身・遷移は見ない。
// 範囲外: アクセシビリティツリーの観察（D-156）、VoiceOver・実機のキーボードの人の確認（TASK-602）、教材 repo の実物の一覧、
//   通信・CSP の計数（INDEX-15）。呼び出し元は scripts/test-browser.sh（make test-browser）。
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import { launchBrowser, channelFromEnv, openPage } from './harness.mjs';
import { injectAxe, TAGS } from './axe.mjs';
import { withCatalog } from './catalog-copy.mjs';

const WIDTHS = [360, 959, 960, 1280];
const HEIGHT = 800;
const SEVERE = new Set(['critical', 'serious']);
const OUT = 'OUT';

let browser;

before(async () => {
  browser = await launchBrowser({ channel: channelFromEnv() });
});

after(async () => {
  if (browser) await browser.close();
});

// 写しを幅 width で開いて fn(page) を呼ぶ。配信元以外への要求は openPage が止める。
async function withListPage(edits, width, fn) {
  return withCatalog(edits, async (srv) => {
    const { page, context } = await openPage(browser, { origin: srv.origin, viewport: { width, height: HEIGHT } });
    try {
      await page.goto(srv.url);
      return await fn(page);
    } finally {
      await context.close();
    }
  });
}

// A: 違反（全影響度）と incomplete の規則名。重大・深刻の件数は呼び出し側が数える。
async function axeScan(page) {
  await injectAxe(page);
  return page.evaluate(async (tags) => {
    const res = await window.axe.run(document, { runOnly: { type: 'tag', values: tags }, resultTypes: ['violations', 'incomplete'] });
    return {
      violations: res.violations.map((v) => ({ id: v.id, impact: v.impact, targets: v.nodes.map((n) => n.target.join(' ')) })),
      incomplete: res.incomplete.map((v) => v.id),
    };
  }, TAGS);
}

const severeOf = (scan) => scan.violations.filter((v) => SEVERE.has(v.impact));

// K: body から Tab を（リンクの数 + 1）回押し、押すたびのフォーカスの位置（`a[href]` の DOM の順の番号・文書の外は OUT・
// リンク以外は -1）を返す。期待は [0, 1, …, n - 1, OUT]。
async function tabWalk(page) {
  const n = await page.evaluate(() => {
    window.__links = [...document.querySelectorAll('a[href]')];
    return window.__links.length;
  });
  assert.ok(n >= 1, 'the list has at least one link');
  assert.equal(await page.evaluate(() => document.activeElement === document.body), true, 'walk starts from body');
  const seq = [];
  for (let i = 0; i <= n; i += 1) {
    await page.keyboard.press('Tab');
    seq.push(await page.evaluate((out) => {
      const a = document.activeElement;
      return !a || a === document.body ? out : window.__links.indexOf(a);
    }, OUT));
  }
  return { n, seq, expected: [...Array(n).keys(), OUT] };
}

// W: 1 つの幅の欠けの一覧。空なら欠け 0 件。
async function widthProblems(page, width) {
  const problems = [];
  const { scrollWidth, clientWidth } = await page.evaluate(() => ({
    scrollWidth: document.documentElement.scrollWidth, clientWidth: document.documentElement.clientWidth,
  }));
  if (scrollWidth > clientWidth || scrollWidth > width) problems.push(`horizontal scroll: ${scrollWidth} > ${clientWidth}`);
  const links = page.locator('a[href]');
  const n = await links.count();
  assert.ok(n >= 1, 'the list has at least one link');
  for (let i = 0; i < n; i += 1) {
    const link = links.nth(i);
    try {
      await link.click({ trial: true, timeout: 3000 });
    } catch (e) {
      problems.push(`link ${i}: not operable (${String(e.message).split('\n')[0]})`);
      continue;
    }
    const box = await link.evaluate((el) => {
      const r = el.getBoundingClientRect();
      return { left: r.left + window.scrollX, right: r.right + window.scrollX };
    });
    if (box.left < 0 || box.right > clientWidth) problems.push(`link ${i}: overflows ${JSON.stringify(box)} / ${clientWidth}`);
  }
  return problems;
}

for (const width of [1280, 360]) {
  test(`A: 幅 ${width}px の axe の検査で重大・深刻が 0 件`, async (t) => {
    const scan = await withListPage({}, width, axeScan);
    t.diagnostic(`violations=${JSON.stringify(scan.violations)} incomplete=${JSON.stringify(scan.incomplete)}`);
    assert.deepEqual(severeOf(scan), []);
  });
}

test('K: Tab だけで全リンクに DOM の順に 1 回ずつ到達し、最後のリンクの次の Tab で一覧の外へ出る', async (t) => {
  const { n, seq, expected } = await withListPage({}, 1280, tabWalk);
  t.diagnostic(`links=${n} seq=${JSON.stringify(seq)}`);
  assert.deepEqual(seq, expected);
});

for (const width of WIDTHS) {
  test(`W: 幅 ${width}px で項目の欠け（見えない・押せない・はみ出す・横スクロール）が 0 件`, async () => {
    assert.deepEqual(await withListPage({}, width, (page) => widthProblems(page, width)), []);
  });
}

const FIRST_LINK = '<a href="./sample/?start=s-0-1">';
const SECOND_LINK = '<a href="./breakdown/?start=s-0-1">';

test('C1: 自己確認。代替文の無い画像を足すと、axe が image-alt を重大・深刻で出す', async () => {
  const edits = { 'index.html': [['<h1>教材の一覧</h1>', '<h1>教材の一覧</h1><img src="./missing.png">']] };
  for (const width of [1280, 360]) {
    const ids = severeOf(await withListPage(edits, width, axeScan)).map((v) => v.id);
    assert.ok(ids.includes('image-alt'), `${width}px: ${JSON.stringify(ids)}`);
  }
});

test('C2: 自己確認。リンクに tabindex="-1"・正の tabindex を付けると、K の列が期待と違う', async () => {
  const cases = {
    unreachable: { 'index.html': [[FIRST_LINK, FIRST_LINK.replace('<a ', '<a tabindex="-1" ')]] },
    reordered: { 'index.html': [[SECOND_LINK, SECOND_LINK.replace('<a ', '<a tabindex="1" ')]] },
  };
  for (const [name, edits] of Object.entries(cases)) {
    const { seq, expected } = await withListPage(edits, 1280, tabWalk);
    assert.notDeepEqual(seq, expected, `${name}: ${JSON.stringify(seq)}`);
  }
});

test('C3: 自己確認。幅の広い要素は 360px で横スクロールに、隠したリンクは全幅で押せない欠けに数える', async () => {
  const wide = { 'list.css': [['main {', 'main {\n  min-width: 1000px;']] };
  const wideProblems = await withListPage(wide, 360, (page) => widthProblems(page, 360));
  assert.ok(wideProblems.some((p) => p.startsWith('horizontal scroll')), JSON.stringify(wideProblems));
  const hidden = { 'list.css': [['a {', 'a[href^="./breakdown/"] {\n  visibility: hidden;\n}\n\na {']] };
  for (const width of WIDTHS) {
    const problems = await withListPage(hidden, width, (page) => widthProblems(page, width));
    assert.ok(problems.some((p) => p.startsWith('link 1: not operable')), `${width}px: ${JSON.stringify(problems)}`);
  }
});
