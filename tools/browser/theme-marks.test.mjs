// 4 つの外観（standard・mono・high_contrast・reading）のどれでも、左のビューの変化の印（記号 + - ~ と文字 【追加】【削除】【変更】）が
// 残ることの試験（PACK-21。TASK-481 2/2）。CSP あり・なしの両方で流す。
//
// 製品の画面は `data-theme` を付けず、外観ごとの CSS も無い（docs/operation-profile.md の 2.2）。そのため主の検査は、試験が作った
// `<main data-theme="X">` の中へ代役の部品（TEST_HOOKS=1 の view_fixture）をマウントして行う（代役の検査）。属性は試験が作った要素に付けるので、
// 描画の同期で消えない。実物の app.css が読み込まれた状態で見るので、外観ごとの CSS が足されて印を隠せば検出する。
//   A1 外観 4 値 × 許される 12 通り × 前後で、印の宿主の記号・文字が表（MARK_TABLE）のとおりで、実際に見えている
//      （checkVisibility・display・visibility・opacity・font-size・色の alpha・寸法）。前後で 3 種の印が 1 回以上数えられる（空振りの防止）
//   A2 外観の違いで DOM が変わらない（4 値の innerHTML が同じ）。属性は前後・種類の切り替えの後も残る
//   C1 負の対照。`[data-theme="mono"]` の子孫に印を隠す規則（5 種）を足すと mono だけで期待の違反が出て、他の外観と空の規則では 0 件
//   P1 製品の画面。外観つきの教材を実物の `fandhe-pack compile` で IR にして読み込み、承認の後の左の成果物の印が表のとおりで見えている。
//      印の並びは 4 値で同じ。`#app` の `data-theme` の有無は diagnostic に残すだけで assert しない（枠の結線で落ちないため）。あれば値は教材と一致する
//   P2 CSP 違反・ページ内エラー・配信元以外への通信が 0 件
//   M1 製品の画面の全行（A11Y-22。TASK-376）。7 種の章の教材（product_view_pack）に、章を移ってから set_attr・remove・put する 2 章目を
//      足した写しを compile し、承認 → 承認 → 次の章 → 承認の 3 時点 × 7 種のビューで、見えている一覧の直下の全行を数える。
//      各行の data-mark・記号・文字が表のとおりに対応し（印なしは 3 つとも空）、印のある行は記号と文字が見えている。
//      タスク・カード・チェックのバッジは記号と文字の両方が空でなく見えている。記号は文字・数字でない 1 語、文字はその後の語。
//      件数（行・印の種類ごと・バッジ）は教材の効果から手で数えた表（M_EXPECTED）と一致する。最後の時点で 3 種の印が全ビューに出る
//   M2 M1 の検査器の負の対照。文字を空にする・data-mark を外す・状態の記号を空にする（タスク）・取る（チェック・カード）・記号を隠す規則を足すと、
//      それぞれ期待の違反が出る
// M の範囲外: 畳んだ行・上限超過の状態の行（4,096 件を超えると出る。list-fold・artifact-limit の担当）は数えない。文書の行の状態
//   （`doc-row-state`）は要素の state の文字をそのまま出す欄で、語彙と記号を持たないため数えない。語彙の外の状態（`◇`）と空の状態（`?`）は
//   記号の 1 つとして数える。色・コントラストは見ない（A11Y-24・TASK-390）。製品は変種 (b) だけを出すため (a) は代役の A1 が担う。
// 対照の規則は構成した stylesheet（adoptedStyleSheets）で足す。配信物・CSP は変えない。
// 入力: FANDHE_WEB_TEST_DIR（TEST_HOOKS=1）・FANDHE_PACK_BIN（前提バイナリ）。未設定・不在は失敗にする。
// 限界: 製品の画面に `data-theme` が付かない間、A・C は代役の検査である。`reading` の文字の大きさ・行間は確かめない（枠の担当）。
//   製品の枠の根は `div[data-testid="workshop-root"]` で `main` ではない。どの要素に付けるかは枠の担当が決める（この試験は子孫の選択子で足す）。
// AI による代理の確認であり、人の評価には数えない。
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import {
  launchBrowser, channelFromEnv, packBinFromEnv, withServer, withCspMode, openPage, waitMounted, collectSafety, nonZero, summarize,
} from './harness.mjs';
import { CASES, MARK_TABLE } from './artifact-view-check.mjs';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const BASE = '/fandhe-theme-marks/';
const PACK = path.resolve(HERE, '../../crates/web/tests/data/doc_body_limits_pack');
const PACK_LINE = "vocab: '1.4'}";
const APPROVE = '[data-testid="approval-btn"][data-decision="approve"]';
// crates/contract/src/appearance.rs の Theme の綴りの写し。
const THEMES = ['standard', 'mono', 'high_contrast', 'reading'];
const ROOT = '#view-fixture-root';
const ALLOWED = CASES.filter((c) => c.allowed);
const VIEW_KINDS = ['file_tree', 'document', 'diff', 'task_tree', 'card_list', 'check_list', 'app_demo'];
const M_PACK = path.resolve(HERE, '../../crates/web/tests/data/product_view_pack');
// 2 章目。1 章目で置いた要素を、章の移動（印の基準点）の後に変える。
const M_CHAPTER2 = `id: c2
title: 変更の章
starts: [{id: s2, node: c}]
steps:
  - id: c
    title: C
    body: c.md
    views: [v-files, v-doc, v-diff, v-tasks, v-cards, v-checks, v-demo]
    final: true
    input: {kind: approval}
    rules:
      - id: r-approve
        on: {approval: approve}
        outcome:
          kind: accept
          effects:
            - set_attr: {path: work/deep/leaf/item, attr: state, value: progress}
            - remove: work/plain
            - put: {path: work/new2, attrs: {title: 次の章の要素}}
    confirm: {kind: none, reason: 承認そのものが意思表示のため、別の確認を置かない。}
`;
// 手で数えた期待（1 章目の a で 4 件 put、b で set_attr・remove・put、2 章目の c で上の 3 つ）。
// 章の中の set_attr は置いた直後の要素なので「追加」のまま。状態のバッジを持つのはタスク・カード・チェックで、全行に 1 個。
const M_EXPECTED = {
  a: { rows: 4, marks: { add: 4 } },
  b: { rows: 5, marks: { add: 4, remove: 1 } },
  c: { rows: 5, marks: { '': 2, add: 1, remove: 1, change: 1 } },
};
const STATE_VIEWS = ['task_tree', 'card_list', 'check_list'];
const NEXT_CHAPTER = '[data-testid="shell-next-chapter"]';
const NEXT_STEP = '[data-testid="next-step"]';
let mIr;

// 対照の規則（固定の表）。expect は pageViolations の固定の名前と対応する。
const NEGATIVE = [
  { rule: '.mk-glyph { display: none }', expect: 'display' },
  { rule: '.mk-text { visibility: hidden }', expect: 'visibility' },
  { rule: '.mk-glyph { color: transparent }', expect: 'color-alpha' },
  { rule: '.mk-text { font-size: 0 }', expect: 'font-size' },
  { rule: '.mk-glyph { opacity: 0 }', expect: 'opacity' },
];

let browser;
const irs = new Map();

function compile(bin, theme) {
  const work = fs.mkdtempSync(path.join(os.tmpdir(), 'fandhe-theme-marks-'));
  try {
    fs.cpSync(PACK, work, { recursive: true });
    const y = path.join(work, 'workshop.yaml');
    const text = fs.readFileSync(y, 'utf8');
    const next = text.replace(PACK_LINE, `vocab: '1.4', appearance: {theme: ${theme}}}`);
    assert.notEqual(next, text, 'mutation applied');
    fs.writeFileSync(y, next, 'utf8');
    const r = spawnSync(bin, ['compile', work], { encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 });
    assert.equal(r.status, 0, `compile exit ${r.status}`);
    assert.equal(JSON.parse(r.stdout).pack.appearance?.theme, theme, 'IR carries the theme');
    return r.stdout;
  } finally {
    fs.rmSync(work, { recursive: true, force: true });
  }
}

function compileTwoChapters(bin) {
  const work = fs.mkdtempSync(path.join(os.tmpdir(), 'fandhe-mark-rows-'));
  try {
    fs.cpSync(M_PACK, work, { recursive: true });
    fs.mkdirSync(path.join(work, 'chapters/c2'));
    fs.copyFileSync(path.join(work, 'chapters/c1/a.md'), path.join(work, 'chapters/c2/c.md'));
    fs.writeFileSync(path.join(work, 'chapters/c2/chapter.yaml'), M_CHAPTER2, 'utf8');
    const r = spawnSync(bin, ['compile', work], { encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 });
    assert.equal(r.status, 0, `compile exit ${r.status}`);
    return r.stdout;
  } finally {
    fs.rmSync(work, { recursive: true, force: true });
  }
}

before(async () => {
  const dir = process.env.FANDHE_WEB_TEST_DIR;
  assert.ok(dir && fs.statSync(dir, { throwIfNoEntry: false })?.isDirectory(), 'FANDHE_WEB_TEST_DIR must point to a web directory built with TEST_HOOKS=1');
  const bin = packBinFromEnv();
  for (const t of THEMES) irs.set(t, compile(bin, t));
  mIr = compileTwoChapters(bin);
  browser = await launchBrowser({ channel: channelFromEnv() });
});

after(async () => {
  if (browser) await browser.close();
});

// ページ内で使う固定の検査。選択子は引数で渡し、文字列から組み立てない。違反は固定の英語の名前の配列で返す。
// 対象は data-mark が空でない宿主のうち、hidden の祖先を持たないものの記号・文字。
function pageViolations([scope, table]) {
  const out = { marks: [], violations: [] };
  const hosts = [...document.querySelectorAll(`${scope} [data-mark]`)]
    .filter((h) => h.getAttribute('data-mark') !== '' && !h.closest('[hidden]'));
  const alpha = (c) => {
    const m = /^rgba?\(([^)]*)\)$/.exec(c);
    if (m) {
      const p = m[1].split(/[,/\s]+/).filter(Boolean);
      return p.length >= 4 ? Number(p[3]) : 1;
    }
    const k = /\/\s*([\d.]+)\s*\)$/.exec(c);
    return k ? Number(k[1]) : 1;
  };
  for (const h of hosts) {
    const mark = h.getAttribute('data-mark');
    out.marks.push(mark);
    const glyphs = h.querySelectorAll('[data-testid="mark-glyph"]');
    const texts = h.querySelectorAll('[data-testid="mark-text"]');
    if (glyphs.length !== 1 || texts.length !== 1) { out.violations.push('structure'); continue; }
    const want = table[mark];
    if (!want) { out.violations.push('unknown-mark'); continue; }
    if (glyphs[0].textContent !== want[0]) out.violations.push('glyph-text');
    if (texts[0].textContent !== want[1]) out.violations.push('mark-text');
    for (const el of [glyphs[0], texts[0]]) {
      const cs = getComputedStyle(el);
      const r = el.getBoundingClientRect();
      if (!el.checkVisibility({ opacityProperty: true, visibilityProperty: true, contentVisibilityAuto: true })) out.violations.push('check-visibility');
      if (cs.display === 'none') out.violations.push('display');
      if (cs.visibility !== 'visible') out.violations.push('visibility');
      if (!(Number(cs.opacity) > 0)) out.violations.push('opacity');
      if (!(parseFloat(cs.fontSize) > 0)) out.violations.push('font-size');
      if (!(alpha(cs.color) > 0)) out.violations.push('color-alpha');
      if (!(r.width > 0 && r.height > 0)) out.violations.push('size');
    }
  }
  out.violations = [...new Set(out.violations)];
  return out;
}

async function dispatch(page, name, payload) {
  const r = JSON.parse(await page.evaluate(([n, p]) => window.__fandheTest.viewFixtureDispatch(n, p), [name, payload]));
  assert.equal(r.outcome, 'applied', `${name} ${payload}`);
}

// 試験が作った main[data-theme] の中へ代役の部品をマウントして fn に渡す。
async function withThemedFixture(csp, theme, fn) {
  await withCspMode({ dir: process.env.FANDHE_WEB_TEST_DIR, csp }, (dir) => withServer({ dir, base: BASE }, async (srv) => {
    const { page, context, rec } = await openPage(browser, { origin: srv.origin, viewport: { width: 1280, height: 800 } });
    try {
      await page.goto(srv.url);
      await waitMounted(page);
      assert.equal(await page.evaluate(() => typeof window.__fandheTest?.viewFixtureMount), 'function', 'test hooks are missing');
      await page.evaluate((t) => {
        const main = document.createElement('main');
        main.setAttribute('data-theme', t);
        const box = document.createElement('div');
        box.id = 'view-fixture-root';
        main.append(box);
        document.body.append(main);
      }, theme);
      assert.deepEqual(JSON.parse(await page.evaluate(() => window.__fandheTest.viewFixtureMount('view-fixture-root'))), { ok: true });
      await fn(page, rec);
    } finally {
      await context.close();
    }
  }));
}

const inspect = (page, scope) => page.evaluate(pageViolations, [scope, MARK_TABLE]);
const themeAttr = (page) => page.evaluate(() => document.querySelector('main[data-theme]')?.getAttribute('data-theme') ?? null);

// 12 通り × 前後を流し、違反と印の種類と DOM の写しを返す。
async function sweep(page, theme) {
  const violations = [];
  const seen = new Set();
  const dom = [];
  for (const { kind, variant } of ALLOWED) {
    await dispatch(page, 'fixture_select', `${kind}:${variant}`);
    for (const phase of ['before', 'after']) {
      await dispatch(page, 'fixture_phase', phase);
      const o = await inspect(page, ROOT);
      for (const v of o.violations) violations.push(`${kind}/${variant}/${phase}: ${v}`);
      if (phase === 'after') for (const m of o.marks) seen.add(m);
      dom.push(await page.evaluate((s) => document.querySelector(s).innerHTML, ROOT));
      assert.equal(await themeAttr(page), theme, `${kind}/${variant}/${phase}: theme attribute stays`);
    }
  }
  return { violations, seen: [...seen].sort(), dom };
}

async function addRule(page, text) {
  await page.evaluate((t) => {
    const s = new CSSStyleSheet();
    s.replaceSync(t);
    document.adoptedStyleSheets = [...document.adoptedStyleSheets, s];
  }, text);
}

for (const csp of [true, false]) {
  const mode = `CSP ${csp ? 'あり' : 'なし'}`;

  test(`A1・A2 4 つの外観の 12 通り × 前後で印の記号・文字が残り見えている。DOM は外観で変わらない（${mode}）`, { timeout: 300000 }, async () => {
    let baseline;
    for (const theme of THEMES) {
      await withThemedFixture(csp, theme, async (page, rec) => {
        const r = await sweep(page, theme);
        assert.deepEqual(r.violations, [], `${theme}: 印の違反`);
        assert.deepEqual(r.seen, ['add', 'change', 'remove'], `${theme}: 3 種の印が出る`);
        baseline ??= r.dom;
        assert.deepEqual(r.dom, baseline, `${theme}: DOM が standard と同じ`);
        assert.deepEqual(nonZero(await collectSafety(page, rec)), [], `${theme}: ${mode}`);
      });
    }
  });

  test(`C1 負の対照。mono の子孫に印を隠す規則を足すと mono だけで期待の違反が出る（${mode}）`, { timeout: 300000 }, async () => {
    for (const { rule, expect } of NEGATIVE) {
      await withThemedFixture(csp, 'mono', async (page) => {
        await dispatch(page, 'fixture_select', 'card_list:b');
        await dispatch(page, 'fixture_phase', 'after');
        assert.deepEqual((await inspect(page, ROOT)).violations, [], 'precondition');
        await addRule(page, `[data-theme="mono"] ${rule}`);
        const v = (await inspect(page, ROOT)).violations;
        assert.ok(v.includes(expect), `${rule}: ${expect} を検出する: ${v}`);
      });
      await withThemedFixture(csp, 'standard', async (page) => {
        await dispatch(page, 'fixture_select', 'card_list:b');
        await dispatch(page, 'fixture_phase', 'after');
        await addRule(page, `[data-theme="mono"] ${rule}`);
        assert.deepEqual((await inspect(page, ROOT)).violations, [], `${rule}: standard では 0 件`);
      });
    }
    await withThemedFixture(csp, 'mono', async (page) => {
      await dispatch(page, 'fixture_select', 'card_list:b');
      await dispatch(page, 'fixture_phase', 'after');
      await addRule(page, '');
      assert.deepEqual((await inspect(page, ROOT)).violations, [], '空の規則では 0 件');
    });
  });

  test(`P1・P2 製品の画面で外観つきの教材の左の成果物に印が残る（${mode}）`, { timeout: 300000 }, async () => {
    let baseline;
    for (const theme of THEMES) {
      await withCspMode({ dir: process.env.FANDHE_WEB_TEST_DIR, csp }, (dir) => withServer({ dir, base: BASE }, async (srv) => {
        const { page, context, rec } = await openPage(browser, { origin: srv.origin, viewport: { width: 1280, height: 800 } });
        try {
          await page.goto(srv.url);
          await waitMounted(page);
          const n0 = await page.evaluate(() => JSON.parse(window.__fandheTest.stateJson()).engine.installCount);
          assert.equal(await page.evaluate((t) => window.__fandheTest.loadIr(t), irs.get(theme)), true, 'load-ir sent');
          await page.waitForFunction((n) => JSON.parse(window.__fandheTest.stateJson()).engine.installCount > n, n0, { timeout: 15000 });
          await page.waitForSelector(APPROVE, { timeout: 10000 });
          await page.click(APPROVE);
          await page.waitForSelector('#app li[data-path="notes/md"]', { timeout: 10000 });
          const o = await inspect(page, '#app');
          assert.deepEqual(o.violations, [], `${theme}: 印の違反`);
          assert.ok(o.marks.length >= 1, `${theme}: 印が 1 件以上出る`);
          baseline ??= JSON.stringify(o.marks);
          assert.equal(JSON.stringify(o.marks), baseline, `${theme}: 印の並びが外観で変わらない`);
          // 枠が data-theme を結線したかは diagnostic に残すだけ。付いていれば値は教材と一致する。
          const attrs = await page.evaluate(() => [...document.querySelectorAll('#app [data-theme]')].map((e) => e.getAttribute('data-theme')));
          console.log(`# diagnostic: ${theme}: #app 内の data-theme は ${attrs.length} 件 ${JSON.stringify(attrs)}`);
          for (const a of attrs) assert.equal(a, theme, 'data-theme matches the pack');
          const counts = await collectSafety(page, rec);
          assert.deepEqual(nonZero(counts), [], JSON.stringify({ csp, counts }));
          assert.equal(summarize(rec).pageErrors, 0);
        } finally {
          await context.close();
        }
      }));
    }
  });
}

// 見えている一覧の直下の全行を数える固定の検査（M1・M2）。違反は固定の英語の名前で、行の値を埋め込まない。
function rowsInPage([table, stateViews]) {
  const list = document.querySelector('#app [data-testid="view-list"]:not([hidden])');
  const out = { view: list?.getAttribute('data-view') ?? null, rows: 0, marks: {}, states: 0, violations: [] };
  if (!list) {
    out.violations.push('no-list');
    return out;
  }
  const seen = (el) => el.checkVisibility({ opacityProperty: true, visibilityProperty: true })
    && el.getBoundingClientRect().width > 0 && parseFloat(getComputedStyle(el).fontSize) > 0;
  // 記号は文字・数字を含まない空白なしの 1 語。文字は空白でない字を含む。
  const isGlyph = (g) => /^\S+$/u.test(g) && !/[\p{L}\p{N}]/u.test(g);
  const isWord = (w) => /\S/u.test(w);
  for (const li of list.children) {
    out.rows += 1;
    const mark = li.getAttribute('data-mark');
    const own = (id) => [...li.children].filter((c) => c.getAttribute('data-testid') === id);
    const [g, t] = [own('mark-glyph'), own('mark-text')];
    if (mark === null || li.querySelector('[data-mark]') || g.length !== 1 || t.length !== 1) {
      out.violations.push('mark-structure');
      continue;
    }
    const want = table[mark];
    if (!want) {
      out.violations.push('unknown-mark');
      continue;
    }
    out.marks[mark] = (out.marks[mark] ?? 0) + 1;
    if (g[0].textContent !== want[0]) out.violations.push('mark-glyph');
    if (t[0].textContent !== want[1]) out.violations.push('mark-text');
    if (mark !== '' && !(seen(g[0]) && seen(t[0]))) out.violations.push('mark-hidden');
    if (!stateViews.includes(out.view)) continue;
    // タスクは記号と文字の 2 つの span、カードとチェックは marker の 1 つの span に「記号 文字」。
    let parts;
    if (out.view === 'task_tree') {
      const b = li.querySelectorAll('[data-testid="state-badge"]');
      const sg = b.length === 1 ? b[0].querySelectorAll('[data-testid="state-glyph"]') : [];
      const st = b.length === 1 ? b[0].querySelectorAll('[data-testid="state-text"]') : [];
      parts = sg.length === 1 && st.length === 1 ? [[sg[0], st[0]], sg[0].textContent, st[0].textContent] : null;
    } else {
      const c = li.querySelectorAll('[data-scope="marker"][data-part="content"]');
      const m = c.length === 1 ? /^(\S+) (.*)$/su.exec(c[0].textContent) : null;
      parts = m ? [[c[0]], m[1], m[2]] : null;
    }
    if (!parts) {
      out.violations.push('state-structure');
      continue;
    }
    out.states += 1;
    if (!isGlyph(parts[1])) out.violations.push('state-glyph');
    if (!isWord(parts[2])) out.violations.push('state-text');
    if (!parts[0].every(seen)) out.violations.push('state-hidden');
  }
  out.violations = [...new Set(out.violations)];
  return out;
}

const inspectRows = (page) => page.evaluate(rowsInPage, [MARK_TABLE, STATE_VIEWS]);
const showView = (page, kind) => page.locator(`#app [data-testid="view-select-button"][data-payload="${kind}"]`).click();

// 7 種の章の写しを読み込み、承認 → 承認 → 次の章 → 承認と進めて、各時点の後に fn(page, 時点) を呼ぶ。
async function withMarkJourney(csp, fn) {
  await withCspMode({ dir: process.env.FANDHE_WEB_TEST_DIR, csp }, (dir) => withServer({ dir, base: BASE }, async (srv) => {
    const { page, context, rec } = await openPage(browser, { origin: srv.origin, viewport: { width: 1280, height: 800 } });
    try {
      await page.goto(srv.url);
      await waitMounted(page);
      const n0 = await page.evaluate(() => JSON.parse(window.__fandheTest.stateJson()).engine.installCount);
      assert.equal(await page.evaluate((t) => window.__fandheTest.loadIr(t), mIr), true, 'load-ir sent');
      await page.waitForFunction((n) => JSON.parse(window.__fandheTest.stateJson()).engine.installCount > n, n0, { timeout: 15000 });
      for (const [at, path0] of [['a', 'work/plain'], ['b', 'work/new'], ['c', 'work/new2']]) {
        if (at !== 'a') await page.click(at === 'b' ? NEXT_STEP : NEXT_CHAPTER);
        await page.waitForSelector(APPROVE, { timeout: 10000 });
        await page.click(APPROVE);
        await page.waitForSelector(`#app li[data-path="${path0}"][data-mark="add"]`, { timeout: 10000 });
        await fn(page, at);
      }
      assert.deepEqual(nonZero(await collectSafety(page, rec)), [], JSON.stringify({ csp }));
      assert.equal(summarize(rec).pageErrors, 0);
    } finally {
      await context.close();
    }
  }));
}

for (const csp of [true, false]) {
  const mode = `CSP ${csp ? 'あり' : 'なし'}`;

  test(`M1 製品の画面の 7 種のビューの全行で印の 3 手段が対応し、状態のバッジに記号と文字がある（${mode}）`, { timeout: 300000 }, async () => {
    await withMarkJourney(csp, async (page, at) => {
      for (const kind of VIEW_KINDS) {
        await showView(page, kind);
        const o = await inspectRows(page);
        const tag = `${at}/${kind}`;
        assert.equal(o.view, kind, tag);
        assert.deepEqual(o.violations, [], `${tag}: 違反`);
        assert.equal(o.rows, M_EXPECTED[at].rows, `${tag}: 行数`);
        assert.deepEqual(o.marks, M_EXPECTED[at].marks, `${tag}: 印の種類ごとの行数`);
        assert.equal(o.states, STATE_VIEWS.includes(kind) ? o.rows : 0, `${tag}: バッジは全行に 1 個`);
      }
    });
  });

  test(`M2 負の対照。印・状態の 1 手段を壊すと M1 の検査器が期待の違反を出す（${mode}）`, { timeout: 300000 }, async () => {
    const BREAKS = [
      ['task_tree', () => { document.querySelector('#app [data-view="task_tree"] > li[data-mark="change"] > [data-testid="mark-text"]').textContent = ''; }, 'mark-text'],
      ['card_list', () => { document.querySelector('#app [data-view="card_list"] > li[data-mark="remove"]').removeAttribute('data-mark'); }, 'mark-structure'],
      ['task_tree', () => { document.querySelector('#app [data-view="task_tree"] [data-testid="state-glyph"]').textContent = ''; }, 'state-glyph'],
      ['check_list', () => { const c = document.querySelector('#app [data-view="check_list"] [data-part="content"]'); c.textContent = c.textContent.replace(/^\S+ /u, ''); }, 'state-structure'],
      ['card_list', () => { const c = document.querySelector('#app [data-view="card_list"] [data-part="content"]'); c.textContent = c.textContent.replace(/^\S+ /u, ''); }, 'state-structure'],
      ['file_tree', () => { const s = new CSSStyleSheet(); s.replaceSync('.mk-glyph { display: none }'); document.adoptedStyleSheets = [...document.adoptedStyleSheets, s]; }, 'mark-hidden'],
    ];
    for (const [kind, breakIt, expect] of BREAKS) {
      await withMarkJourney(csp, async (page, at) => {
        if (at !== 'c') return;
        await showView(page, kind);
        assert.deepEqual((await inspectRows(page)).violations, [], `${kind}: precondition`);
        await page.evaluate(breakIt);
        const v = (await inspectRows(page)).violations;
        assert.ok(v.includes(expect), `${kind}: ${expect} を検出する: ${v}`);
      });
    }
  });
}
