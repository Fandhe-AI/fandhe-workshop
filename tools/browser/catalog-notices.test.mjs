// 教材一覧の試験用の写しの非公式表示・ライセンス・対象環境・ブラウザの案内の試験（INDEX-5・INDEX-7〜INDEX-9。TASK-591〜TASK-594。
// D-160。docs/testing.md 5.621・5.622）。
//
// 判定の範囲:
//   U 非公式表示が見出しの直後・一覧（.packs）より前に見えて出て、文言が LIC-7 の形と一致する（社名は「○○」に伏せた写し）
//   L 一覧より後のライセンスの欄に、エンジン（MIT OR Apache-2.0）・教材（コードは MIT OR Apache-2.0、文章・画像は CC BY 4.0）・
//     第三者の素材の 3 行が見えてあり、各リンクの行き先が配信元の一覧の下で、開くと指した節がある。D-99 は public のエンジン repo の
//     ファイルも許すが、写しは配信物の中のページだけを使い、外への行き先は通信なしで開けないため範囲外として落とす
//   E 対象環境と未確認の環境の文が、どの UA でも見えて出る
//   B Chrome 以外（UA の模擬）・旧版の Chrome でも一覧の項目が出て、案内が 1 件だけ見えて出る。閉じると消え、再読み込みでも
//     出ない。閉じずに再読み込みすれば再び出る。確かめた Chrome（153）と既定の HeadlessChrome では出ない（SHELL-30 と同じ定義）
//   J 写しの判定が、Rust の verdict の規則から決めた UA 18 件の期待値（案内を出す・出さない）と一致する
//   P 写しの判定の基準（旧版の主版・閉じた記録の鍵と値）がエンジンの browser_notice.rs と同じ
//   C 欠陥の写し（文言・display・visibility・opacity・リンクの崩し・閉じた記録の欠け）で U・L・E・B がそれぞれ失敗する
// 限界: Chromium だけ。Chrome 以外は UA の差し替えの模擬で、実機は確かめない。非公式表示の本物の社名は public の写しに入れない
//   （教材 repo の一覧で入れる）。範囲外: 教材 repo の実物の一覧、文面の読みやすさの人の確認。
//   呼び出し元は scripts/test-browser.sh（make test-browser）。
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import vm from 'node:vm';
import { launchBrowser, channelFromEnv, openPage } from './harness.mjs';
import { withCatalog, CATALOG_DIR, CATALOG_BASE } from './catalog-copy.mjs';

const LIC7 = '本教材は ○○ の公式教材ではありません。画面は模擬で、実際の製品と異なります';
const ENV_TEXT = ['macOS と Windows', 'Chrome の最新版', '確かめた環境は Apple シリコンの macOS の Chrome、ほかは未確認'];
const LICENSE_TEXT = [['エンジン', 'MIT OR Apache-2.0'], ['教材', 'MIT OR Apache-2.0', 'CC BY 4.0'], ['第三者の素材']];
const NOTICE = '.browser-notice';
const NOTICE_TEXT = 'この教材は Chrome の最新版で確かめています';

const CHROME = 'AppleWebKit/537.36 (KHTML, like Gecko) Chrome/153.0.0.0 Safari/537.36';
const OTHERS = {
  edge: `Mozilla/5.0 (Windows NT 10.0; Win64; x64) ${CHROME} Edg/153.0.0.0`,
  safari: 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.4 Safari/605.1.15',
  firefox: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:125.0) Gecko/20100101 Firefox/125.0',
  oldChrome: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36',
};
const VERIFIED = {
  winChrome: `Mozilla/5.0 (Windows NT 10.0; Win64; x64) ${CHROME}`,
  macChrome: `Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) ${CHROME}`,
  headless: undefined,
};

let browser;

before(async () => {
  browser = await launchBrowser({ channel: channelFromEnv() });
});

after(async () => {
  if (browser) await browser.close();
});

// 写しを 1 つの context で開いて fn(page, srv) を呼ぶ。userAgent が undefined なら既定の HeadlessChrome。
async function withList(edits, userAgent, fn) {
  return withCatalog(edits, async (srv) => {
    const { page, context } = await openPage(browser, { origin: srv.origin, viewport: { width: 1280, height: 800 }, userAgent });
    try {
      await page.goto(srv.url);
      return await fn(page, srv);
    } finally {
      await context.close();
    }
  });
}

// 見えて出ているか。display・visibility・opacity のどれで隠しても偽（isVisible は visibility・opacity を見ない）。
// U・L・E・B の判定はすべてこれを通す。locator.evaluate に渡す。
const shown = (el) => el.checkVisibility({ visibilityProperty: true, opacityProperty: true }) === true;

// U: 非公式表示の欠け。空なら合格。
async function unofficialProblems(page) {
  const out = await page.evaluate((lic7) => {
    const el = document.querySelector('.unofficial');
    if (!el) return ['missing'];
    const out = [];
    if (el.textContent.trim() !== lic7) out.push(`text: ${el.textContent.trim()}`);
    if (el.previousElementSibling?.tagName !== 'H1') out.push('not right after h1');
    const list = document.querySelector('.packs');
    if (!list || !(el.compareDocumentPosition(list) & Node.DOCUMENT_POSITION_FOLLOWING)) out.push('not before the list');
    return out;
  }, LIC7);
  if (out.includes('missing')) return out;
  if (!(await page.locator('.unofficial').evaluate(shown))) out.push('not visible');
  return out;
}

// L: ライセンスの欄の欠け。行き先は開いて節の id を確かめる。
async function licenseProblems(page, srv) {
  const rows = await page.evaluate(() => {
    const list = document.querySelector('.packs');
    const footer = document.querySelector('footer');
    if (!footer || !list || !(list.compareDocumentPosition(footer) & Node.DOCUMENT_POSITION_FOLLOWING)) return null;
    return [...footer.querySelectorAll('li')].map((li) => ({ text: li.textContent, hrefs: [...li.querySelectorAll('a[href]')].map((a) => a.href) }));
  });
  if (!rows) return ['no license section after the list'];
  const out = [];
  for (const [i, row] of (await page.locator('footer li').all()).entries()) {
    if (!(await row.evaluate(shown))) out.push(`row ${i}: not visible`);
  }
  if (rows.length !== LICENSE_TEXT.length) out.push(`rows: ${rows.length}`);
  LICENSE_TEXT.forEach((words, i) => {
    const row = rows[i];
    if (!row || !words.every((w) => row.text.includes(w))) out.push(`row ${i}: text`);
    if (!row || row.hrefs.length !== 1) out.push(`row ${i}: links`);
  });
  const local = new URL(CATALOG_BASE, srv.origin).href;
  for (const href of rows.flatMap((r) => r.hrefs)) {
    if (!href.startsWith(local)) {
      out.push(`out of range: ${href}`);
      continue;
    }
    await page.goto(srv.url); // 同じ文書の中の移動は応答を返さないため、毎回一覧から開く
    const res = await page.goto(href);
    const id = new URL(href).hash.slice(1);
    if (res?.status() !== 200 || !id || (await page.locator(`[id="${id}"]`).count()) !== 1) out.push(`target: ${href}`);
  }
  return out;
}

// E: 対象環境の文の欠け。
async function envProblems(page) {
  const env = page.locator('.env');
  if ((await env.count()) !== 1 || !(await env.evaluate(shown))) return ['missing or hidden'];
  const text = await env.textContent();
  return ENV_TEXT.filter((w) => !text.includes(w)).map((w) => `lacks: ${w}`);
}

// B: 見えている案内の件数と一覧の項目の件数。
const countShown = async (loc) => (await Promise.all((await loc.all()).map((el) => el.evaluate(shown)))).filter(Boolean).length;
const observe = async (page) => ({
  notices: await countShown(page.locator(NOTICE)),
  packs: await countShown(page.locator('.pack')),
});

// B: 案内の一巡（初回・閉じた後・閉じた後の再読み込み）と、閉じずに再読み込みした別の context の結果。
async function noticeRun(edits, ua) {
  return withCatalog(edits, async (srv) => {
    const run = async (dismiss) => {
      const { page, context } = await openPage(browser, { origin: srv.origin, userAgent: ua });
      try {
        await page.goto(srv.url);
        const first = await observe(page);
        const text = first.notices === 1 ? (await page.locator(`${NOTICE} p`).textContent()).trim() : null;
        if (dismiss && first.notices === 1) await page.locator(`${NOTICE} button`).click();
        const closed = await observe(page);
        await page.reload();
        return { first, text, closed, reloaded: await observe(page) };
      } finally {
        await context.close();
      }
    };
    return { dismissed: await run(true), kept: await run(false) };
  });
}

function noticeProblems(r) {
  const out = [];
  const { dismissed: d, kept: k } = r;
  for (const [name, o] of [['first', d.first], ['closed', d.closed], ['reloaded', d.reloaded], ['kept', k.reloaded]]) {
    if (o.packs !== 2) out.push(`${name}: packs ${o.packs}`);
  }
  if (d.first.notices !== 1) out.push(`first: ${d.first.notices}`);
  if (d.text !== NOTICE_TEXT) out.push('text');
  if (d.closed.notices !== 0) out.push(`closed: ${d.closed.notices}`);
  if (d.reloaded.notices !== 0) out.push(`reloaded after dismiss: ${d.reloaded.notices}`);
  if (k.reloaded.notices !== 1) out.push(`reloaded without dismiss: ${k.reloaded.notices}`);
  return out;
}

test('U: 非公式表示が見出しの直後・一覧より前に見えて出て、文言が LIC-7 の形と一致する', async () => {
  assert.deepEqual(await withList({}, undefined, unofficialProblems), []);
});

test('L: 一覧の後に 3 種類のライセンスがあり、リンクの行き先が決めた範囲にあって指した節がある', async () => {
  assert.deepEqual(await withList({}, undefined, licenseProblems), []);
});

test('E: 対象環境と未確認の環境の文が、どの UA でも見えて出る', async () => {
  for (const [name, ua] of Object.entries({ ...OTHERS, ...VERIFIED })) {
    assert.deepEqual(await withList({}, ua, envProblems), [], name);
  }
});

for (const [name, ua] of Object.entries(OTHERS)) {
  test(`B: ${name} では一覧が出て、案内が 1 件だけ出て閉じると再読み込みでも出ない`, async () => {
    assert.deepEqual(noticeProblems(await noticeRun({}, ua)), []);
  });
}

test('B: 確かめた Chrome と既定の HeadlessChrome では案内が出ない', async () => {
  for (const [name, ua] of Object.entries(VERIFIED)) {
    const seen = await withList({}, ua, observe);
    assert.deepEqual(seen, { notices: 0, packs: 2 }, name);
  }
});

test('P: 写しの旧版の基準と閉じた記録の鍵が、エンジンの browser_notice.rs と同じ', () => {
  const rs = fs.readFileSync(new URL('../../crates/web/src/browser_notice.rs', import.meta.url), 'utf8');
  const js = fs.readFileSync(`${CATALOG_DIR}notice.js`, 'utf8');
  const pick = (text, re) => {
    const got = text.match(re)?.[1];
    assert.ok(got !== undefined, `no match: ${re}`);
    return got;
  };
  assert.equal(pick(js, /MIN_CHROME_MAJOR = (\d+);/), pick(rs, /MIN_CHROME_MAJOR: u32 = (\d+);/));
  assert.equal(pick(js, /KEY = '([^']+)';/), pick(rs, /BROWSER_NOTICE_KEY: &str = "([^"]+)";/));
  assert.equal(pick(js, /DISMISSED = '([^']+)';/), pick(rs, /DISMISSED: &str = "([^"]+)";/));
});

// J: Rust の verdict の規則（split_once('/')・主版の parse::<u32>・152 未満は旧版）から決めた期待値。true は案内を出す。
const RUST_NEEDS_NOTICE = [
  [`Mozilla/5.0 (X11) ${CHROME}`, false],
  ['HeadlessChrome/152.0.0.0', false],
  ['Chrome/0153.0', false],
  ['Chrome/+153.0', false],
  ['Chrome/4294967295', false],
  ['Chrome/4294967296', true],
  ['Chrome/99999999999999999999', true],
  ['Chrome/153/extra', true],
  ['Chrome/151.9', true],
  ['Chrome/', true],
  ['Chrome', true],
  ['Chrome/-153', true],
  ['Chrome/153a', true],
  ['Chrome/ 153', true],
  ['Mozilla/5.0 (X11 Chrome/153', true],
  ['Safari/605', true],
  [`${CHROME} Edg/153.0`, true],
  ['', true],
];

// J: notice.js を DOM の代役の上で評価し、案内を出したか（hidden を外したか）を返す。
function jsNeedsNotice(src, ua) {
  const box = { hidden: true, querySelector: () => ({ addEventListener() {} }) };
  const document = { querySelector: () => box };
  vm.runInNewContext(src, { document, navigator: { userAgent: ua }, window: { localStorage: null } });
  return box.hidden === false;
}

test('J: 写しの判定が、同じ UA の一覧でエンジンの browser_notice.rs の規則と同じ結果になる', () => {
  const src = fs.readFileSync(`${CATALOG_DIR}notice.js`, 'utf8');
  const diff = RUST_NEEDS_NOTICE.filter(([ua, want]) => jsNeedsNotice(src, ua) !== want).map(([ua]) => ua);
  assert.deepEqual(diff, []);
});

test('C: 自己確認。文言・表示・範囲外のリンク・無い節・環境の文・閉じた記録を崩した写しで、それぞれの判定が失敗する', async () => {
  const unofficial = '<p class="unofficial">本教材は ○○ の公式教材ではありません。';
  const cases = [
    ['U wording', { 'index.html': [[unofficial, unofficial.replace('公式教材', '公認教材')]] }, unofficialProblems],
    ['U hidden', { 'index.html': [['<p class="unofficial">', '<p class="unofficial" hidden>']] }, unofficialProblems],
    ['U invisible', { 'list.css': [['.unofficial,\n.browser-notice {', '.unofficial,\n.browser-notice {\n  visibility: hidden;']] }, unofficialProblems],
    ['U transparent', { 'list.css': [['.unofficial,\n.browser-notice {', '.unofficial,\n.browser-notice {\n  opacity: 0;']] }, unofficialProblems],
    ['L invisible', { 'list.css': [['footer {', 'footer {\n  visibility: hidden;']] }, licenseProblems],
    ['L transparent', { 'list.css': [['footer {', 'footer {\n  opacity: 0;']] }, licenseProblems],
    ['L range', { 'index.html': [['./licenses/#pack', 'https://example.invalid/#pack']] }, licenseProblems],
    ['L target', { 'index.html': [['./licenses/#engine', './licenses/#missing']] }, licenseProblems],
    ['E invisible', { 'list.css': [['footer {', '.env {\n  visibility: hidden;\n}\n\nfooter {']] }, envProblems],
    ['E transparent', { 'list.css': [['footer {', '.env {\n  opacity: 0;\n}\n\nfooter {']] }, envProblems],
    ['E', { 'index.html': [['確かめた環境は Apple シリコンの macOS の Chrome、ほかは未確認', '']] }, envProblems],
  ];
  for (const [name, edits, judge] of cases) {
    const problems = await withList(edits, undefined, judge);
    assert.ok(problems.length > 0, name);
  }
  // 閉じた記録を書かない写しでは、閉じた後の再読み込みで再び出る
  const noRecord = { 'notice.js': [['store?.setItem(KEY, DISMISSED);', '']] };
  assert.ok(noticeProblems(await noticeRun(noRecord, OTHERS.firefox)).some((p) => p.startsWith('reloaded after dismiss')));
  const transparent = { 'list.css': [['.browser-notice[hidden] {', '.browser-notice {\n  opacity: 0;\n}\n\n.browser-notice[hidden] {']] };
  assert.ok(noticeProblems(await noticeRun(transparent, OTHERS.firefox)).length > 0, 'B transparent');
});
