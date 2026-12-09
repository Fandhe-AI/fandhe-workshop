// 文字と背景のコントラスト比を `getComputedStyle` から計算し、WCAG 2.2 の AA を判定する試験（TASK-390・TASK-490。A11Y-24・ART-20。#986 の決定）。
//
// 判定の範囲（docs/testing.md 5.551）:
//   P1 左のビュー。試験が作った `<main data-theme="X">` の中へ代役の部品（view_fixture）をマウントし、外観 4 値 × 変種 (b) の 7 種 × 前後で測る。
//      製品の 7 種は変種 (b)（D-108）。代役の部品が描ける (a) の 5 通りは製品に出ないので判定に入れず、件数を diagnostic に残すだけにする
//   P2 製品の画面。試験の設定の `?fixture=ch0-3-chapters` で CH-0〜CH-3 の 20 Step を実クリックで通し、各 Step の入った直後・確認待ちで body の全体を測る。
//      枠の通知は、Chrome 以外の UA で開いたときの案内（browser-notice）を 1 件出して測る
//   どちらも、見えている文字のすべてが AA（通常 4.5:1、大きな文字 3:1）を満たし、組（文字色と合成後の背景色）が PAIRS（色の組の一覧）に載っていること、
//   画面に `<style>` 要素と `style` 属性が 0 件であることを確かめる
//   P3 P2 と同じ通しの各時点で、見えている指せる行（`[data-action="ui"]`）に押せる印（`::after` を clip-path で描いた ↵ の形）があり、
//      印の色と行の背景の比が 3:1 以上（1.4.11）であること（#2290）。印は生成され（content が none・normal でなく）、幅・高さが
//      0 より大きいこと。印は文字の「›」ではなく、入力欄の前の記号（`draft-label` の `::after`）とも同じでないこと（#2518）。面を持つカードは枠が見えず、ほかの行は 4 辺の枠も実線 1px 以上・外側と内側の背景との比
//      3:1 以上であること。文字ではないので PAIRS には載せない
//   C1 計算器の自己確認。既知の色の組（4.5:1・3:1 の境目、半透明の背景の合成、大きな文字の線引き）を計算し、期待の比と合否になる
// 計算: 背景は要素から html までの `background-color` を、白の上へ順に重ねる（body が不透明の地を持つため、下の色は結果に出ない）。文字色の alpha も合成する。
//   C1 の自己確認は、地（body）の上に白い箱を置いて、その中で測る（期待の比は白の上の値）。
//   相対輝度は WCAG 2.2 の式（sRGB、閾値 0.04045）。比は小数 2 桁へ切り捨てる（丸めで合格にしない）。
//   大きな文字は 24px 以上、または太字（font-weight 700 以上）で 18.66px 以上（WCAG の 18pt・14pt。1pt = 4/3px）
// 範囲外: 指せる行（P3）以外の境界線・フォーカスの輪と区切りの線（文字ではない。1.4.11 は別の基準）、無効な部品（`:disabled`。1.4.3 の例外）、
//   視覚的にだけ隠した欄（`.a11y-live`。1px に切り抜く）、祖先でない要素との重なり（この画面に重ねる配置は無い）、画像の中の文字、
//   人の目の評価（AI による代理の計算であり、人の評価には数えない）。背景画像・opacity・filter を持つ祖先は計算できないため違反にする（fail-closed）
// 入力: FANDHE_WEB_TEST_DIR（TEST_HOOKS=1）。未設定・不在は失敗にする。CSP ありだけで流す（色は CSP で変わらない）。
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import {
  launchBrowser, channelFromEnv, withServer, withCspMode, openPage, waitMounted, collectSafety, nonZero, appColors,
} from './harness.mjs';
import { CASES } from './artifact-view-check.mjs';
import { journey, ledger, mouseDriver } from './ch0-3-journey.mjs';

const BASE = '/fandhe-contrast/';
const THEMES = ['standard', 'mono', 'high_contrast', 'reading'];
const ROOT = '#view-fixture-root';
const ALLOWED_B = CASES.filter((c) => c.allowed && c.variant === 'b');
const ALLOWED_A = CASES.filter((c) => c.allowed && c.variant === 'a');
const FIREFOX = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:125.0) Gecko/20100101 Firefox/125.0';

// 色の組の一覧（#1007 の成果物。docs/testing.md 5.551 の表の写し）。キーは「文字色 on 合成後の背景色」を app.css の :root の変数の名前で書き、
// 値は出所。ここに無い組が画面に出たら失敗する（一覧の更新漏れの検出）。VIEW_PAIRS は左のビューの組で、P1 で全件が現れることも確かめる。
// P1 の代役の部品は body の直下に置くため、地は --paper になる。
const VIEW_PAIRS = {
  'ink on paper': '文字と地。左の印なしの行・ボタン・通知',
  'ink on marked': '変化の印の行の文字',
  'head on marked': '変化の印の記号と文字',
  'on-accent on accent': '届いた結果のカードと送信',
  'sub on card': 'カードの題と補足',
  'ink on card': 'カードの状態',
  'sub on term': '入力欄の placeholder とラベル',
  'ink on term': 'OS を選ぶ欄の文字',
};
const PAIRS = {
  ...VIEW_PAIRS,
  'ink on surface': '右の領域と復習の面の文字',
  'sub on surface': '右の領域の補いの文字。キーの説明',
  'sub on paper': '上部の補いの文字。位置・開いたヒントの数・選んでいない札',
  'head on paper': '教材名と復習の見出し',
  'head on surface': 'Step の題・いまやること・本文の見出し',
  'head on term': '端末の枠のログの受け付けた入力',
  'sel on surface': '本文のリンク',
  'sel on paper': '上部のヒントのボタン',
  'on-alert on alert': '処理中の停止',
  'ink on code-bg': '本文のコードとキー',
  'on-sel on sel': '選んでいる札',
  'on-accent on line': '「次へ」が出ている間の送信',
};

// 名前の組を、配る app.css の値の組（measure が返す形）にする。
const hexPair = (name) => {
  const colors = appColors(process.env.FANDHE_WEB_TEST_DIR);
  return name.split(' on ').map((v) => colors[v] ?? assert.fail(`no --${v} in :root`)).join(' on ');
};

let browser;

before(async () => {
  const dir = process.env.FANDHE_WEB_TEST_DIR;
  assert.ok(dir && fs.statSync(dir, { throwIfNoEntry: false })?.isDirectory(), 'FANDHE_WEB_TEST_DIR must point to a web directory built with TEST_HOOKS=1');
  browser = await launchBrowser({ channel: channelFromEnv() });
});

after(async () => {
  if (browser) await browser.close();
});

// ページ内で使う固定の計算器。選択子は引数で渡す。違反は固定の英語の名前で返す。
function measure(scope) {
  const out = { items: [], violations: [] };
  if (document.querySelectorAll('style, [style]').length > 0) out.violations.push('inline-style');
  const parse = (s) => {
    let m = /^rgba?\(([^)]*)\)$/.exec(s);
    let k = 1;
    if (!m) { m = /^color\(srgb ([^)]*)\)$/.exec(s); k = 255; }
    if (!m) return null;
    const p = m[1].split(/[\s,/]+/).filter(Boolean).map(Number);
    return { r: p[0] * k, g: p[1] * k, b: p[2] * k, a: p.length > 3 ? p[3] : 1 };
  };
  const over = (t, u) => ({ r: t.r * t.a + u.r * (1 - t.a), g: t.g * t.a + u.g * (1 - t.a), b: t.b * t.a + u.b * (1 - t.a), a: 1 });
  const lum = (c) => {
    const f = (v) => { const x = v / 255; return x <= 0.04045 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4; };
    return 0.2126 * f(c.r) + 0.7152 * f(c.g) + 0.0722 * f(c.b);
  };
  const hex = (c) => `#${[c.r, c.g, c.b].map((v) => Math.round(v).toString(16).padStart(2, '0')).join('')}`;
  const bearsText = (el) => {
    if (el.localName === 'option' || el.localName === 'optgroup') return false;
    // checkbox・file などの input は文字の欄でないため数えない（file の名前の表示はブラウザの部品で、色を読めない）。
    if (el.localName === 'input' && !['text', 'search', 'email', 'url', 'tel', 'password', 'number'].includes(el.type)) return false;
    if (el.localName === 'textarea' || el.localName === 'input') return el.value !== '' || el.placeholder !== '';
    if (el.localName === 'select') return true;
    return [...el.childNodes].some((n) => n.nodeType === Node.TEXT_NODE && n.textContent.trim() !== '');
  };
  for (const el of document.querySelectorAll(`${scope}, ${scope} *`)) {
    if (!bearsText(el) || el.closest('.a11y-live') || el.matches(':disabled')) continue;
    const r = el.getBoundingClientRect();
    if (!el.checkVisibility({ opacityProperty: true, visibilityProperty: true }) || r.width <= 1 || r.height <= 1) continue;
    let bg = { r: 255, g: 255, b: 255, a: 1 };
    const chain = [];
    for (let a = el; a; a = a.parentElement) chain.unshift(a);
    let bad = false;
    for (const a of chain) {
      const cs = getComputedStyle(a);
      if (cs.backgroundImage !== 'none') { out.violations.push('background-image'); bad = true; }
      if (cs.opacity !== '1') { out.violations.push('opacity'); bad = true; }
      if (cs.filter !== 'none') { out.violations.push('filter'); bad = true; }
      const c = parse(cs.backgroundColor);
      if (!c) { out.violations.push('unparsed-color'); bad = true; } else bg = over(c, bg);
    }
    const cs = getComputedStyle(el);
    const usePh = (el.localName === 'textarea' || el.localName === 'input') && el.value === '';
    const raw = parse(usePh ? getComputedStyle(el, '::placeholder').color : cs.color);
    if (!raw) { out.violations.push('unparsed-color'); continue; }
    if (bad) continue;
    const fg = over(raw, bg);
    const [hi, lo] = [lum(fg), lum(bg)].sort((x, y) => y - x);
    const ratio = Math.floor(((hi + 0.05) / (lo + 0.05)) * 100) / 100;
    const px = parseFloat(cs.fontSize);
    const large = px >= 24 || (Number(cs.fontWeight) >= 700 && px >= 18.66);
    const where = `${el.localName}${usePh ? '::placeholder' : ''}@${el.closest('[data-testid]')?.getAttribute('data-testid') ?? ''}`;
    out.items.push({ pair: `${hex(fg)} on ${hex(bg)}`, ratio, large, where });
  }
  out.violations = [...new Set(out.violations)];
  return out;
}

const pass = (it) => it.ratio >= (it.large ? 3 : 4.5);

// 測った結果を組ごとにまとめ、AA を満たさない文字と一覧に無い組を返す。
function judge(results, log = false) {
  const pairs = new Map();
  const fails = [];
  const violations = new Set();
  for (const { label, items, violations: v } of results) {
    for (const x of v) violations.add(`${label}: ${x}`);
    for (const it of items) {
      const p = pairs.get(it.pair) ?? { min: Infinity, count: 0, where: new Set() };
      p.min = Math.min(p.min, it.ratio);
      p.count += 1;
      p.where.add(it.where);
      pairs.set(it.pair, p);
      if (!pass(it)) fails.push(`${label}: ${it.where} ${it.pair} ${it.ratio}${it.large ? ' (large)' : ''}`);
    }
  }
  const known = new Set(Object.keys(PAIRS).map(hexPair));
  const unknown = [...pairs.keys()].filter((k) => !known.has(k));
  if (log) for (const [k, p] of pairs) console.log(`# pair: ${k} min=${p.min} count=${p.count} where=${[...p.where].slice(0, 6).join(',')}`);
  return { pairs, fails, unknown, violations: [...violations] };
}

async function dispatch(page, name, payload) {
  const r = JSON.parse(await page.evaluate(([n, p]) => window.__fandheTest.viewFixtureDispatch(n, p), [name, payload]));
  assert.equal(r.outcome, 'applied', `${name} ${payload}`);
}

async function withPage({ query = '', userAgent, theme = null }, fn) {
  await withCspMode({ dir: process.env.FANDHE_WEB_TEST_DIR, csp: true }, (dir) => withServer({ dir, base: BASE }, async (srv) => {
    const { page, context, rec } = await openPage(browser, { origin: srv.origin, viewport: { width: 1280, height: 800 }, userAgent });
    try {
      await page.goto(`${srv.url}${query}`);
      await waitMounted(page);
      assert.equal(await page.evaluate(() => typeof window.__fandheTest?.viewFixtureMount), 'function', 'test hooks are missing');
      if (theme !== null) {
        await page.evaluate((t) => {
          const main = document.createElement('main');
          main.setAttribute('data-theme', t);
          const box = document.createElement('div');
          box.id = 'view-fixture-root';
          main.append(box);
          document.body.append(main);
        }, theme);
        assert.deepEqual(JSON.parse(await page.evaluate(() => window.__fandheTest.viewFixtureMount('view-fixture-root'))), { ok: true });
      }
      await fn(page);
      assert.deepEqual(nonZero(await collectSafety(page, rec)), [], 'CSP 違反・ページ内エラー・外部通信');
    } finally {
      await context.close();
    }
  }));
}

async function sweep(page, theme, cases) {
  const results = [];
  for (const { kind, variant } of cases) {
    await dispatch(page, 'fixture_select', `${kind}:${variant}`);
    for (const phase of ['before', 'after']) {
      await dispatch(page, 'fixture_phase', phase);
      results.push({ label: `${theme}/${kind}/${variant}/${phase}`, ...(await page.evaluate(measure, ROOT)) });
    }
  }
  return results;
}

async function addRule(page, text) {
  await page.evaluate((t) => {
    const s = new CSSStyleSheet();
    s.replaceSync(t);
    document.adoptedStyleSheets = [...document.adoptedStyleSheets, s];
  }, text);
}

test('P1 左のビューの変種 (b) 7 種 × 前後 × 外観 4 値で、文字が AA を満たし組が一覧に載る', { timeout: 300000 }, async () => {
  const all = [];
  for (const theme of THEMES) {
    await withPage({ theme }, async (page) => {
      const results = await sweep(page, theme, ALLOWED_B);
      const r = judge(results, theme === 'standard');
      assert.deepEqual(r.violations, [], `${theme}: 計算できない祖先・インラインのスタイル`);
      assert.deepEqual(r.fails, [], `${theme}: AA を満たさない文字`);
      assert.deepEqual(r.unknown, [], `${theme}: 一覧に無い組`);
      assert.ok(Object.keys(VIEW_PAIRS).every((k) => r.pairs.has(hexPair(k))), `${theme}: 左のビューの組がすべて現れる（空振りの防止）`);
      all.push(JSON.stringify([...r.pairs.keys()].sort()));
      // 変種 (a) は製品に出ない（D-108）。判定せず diagnostic に残す。
      const a = judge(await sweep(page, theme, ALLOWED_A));
      console.log(`# diagnostic: ${theme}: 変種 (a) の対照 fails=${a.fails.length} unknown=${JSON.stringify(a.unknown)}`);
    });
  }
  console.log(`# diagnostic: 外観 4 値の組の集合は ${new Set(all).size} 通り（外観ごとの CSS が無い間は 1）`);
});

test('P2 製品の画面で CH-0〜CH-3 の 20 Step の各時点と枠の通知の文字が AA を満たし組が一覧に載る', { timeout: 300000 }, async () => {
  const results = [];
  await withPage({ query: '?fixture=ch0-3-chapters' }, async (page) => {
    const L = ledger();
    let steps = 0;
    results.push({ label: 'start', ...(await page.evaluate(measure, 'body')) });
    const d = mouseDriver(page);
    const { nextStep } = d;
    d.nextStep = async () => {
      results.push({ label: 'done', ...(await page.evaluate(measure, 'body')) });
      await nextStep();
    };
    await journey(page, d, 'contrast', L, null, {
      chaptered: true,
      onStep: async (uid, phase) => { steps += 1; results.push({ label: `${uid}/${phase}`, ...(await page.evaluate(measure, 'body')) }); },
    });
    assert.deepEqual(L.failed(), []);
    assert.ok(steps >= 20, `Step の時点の数 ${steps}`);
  });
  await withPage({ userAgent: FIREFOX }, async (page) => {
    await page.waitForSelector('[data-testid="shell-notice-item"][data-notice-kind="browser-notice"]', { timeout: 10000 });
    results.push({ label: 'browser-notice', ...(await page.evaluate(measure, 'body')) });
  });
  const r = judge(results, true);
  assert.deepEqual(r.violations, [], '計算できない祖先・インラインのスタイル');
  assert.deepEqual(r.fails, [], 'AA を満たさない文字');
  assert.deepEqual(r.unknown, [], '一覧に無い組');
  assert.ok(r.pairs.has(hexPair('ink on surface')), '既定の組が現れる');
  assert.ok(r.pairs.has(hexPair('on-accent on accent')), '送信の塗りの組が現れる（#2296。空振りの防止）');
  assert.ok(r.pairs.has(hexPair('on-accent on line')), '完了の表示の間の送信の組が現れる（空振りの防止）');
  assert.ok(r.pairs.has(hexPair('ink on term')), 'OS を選ぶ欄の文字の組が現れる（空振りの防止）');
  assert.ok(r.pairs.has(hexPair('on-sel on sel')), '選んでいるビューの丸いタブの組が現れる（空振りの防止）');
});

// 指せる行の計算器（#2290）。見えている `[data-action="ui"]` ごとに、押せる印（`::after`）の content と行の背景との比、
// 4 辺の線の種類・太さ・見えるか（alpha）・外側（親までの合成の背景）と内側（行の背景を重ねた色）との比を返す。式は measure と同じ。
function measureRows() {
  const parse = (s) => {
    const m = /^rgba?\(([^)]*)\)$/.exec(s);
    if (!m) return null;
    const p = m[1].split(/[\s,/]+/).filter(Boolean).map(Number);
    return { r: p[0], g: p[1], b: p[2], a: p.length > 3 ? p[3] : 1 };
  };
  const over = (t, u) => ({ r: t.r * t.a + u.r * (1 - t.a), g: t.g * t.a + u.g * (1 - t.a), b: t.b * t.a + u.b * (1 - t.a), a: 1 });
  const lum = (c) => {
    const f = (v) => { const x = v / 255; return x <= 0.04045 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4; };
    return 0.2126 * f(c.r) + 0.7152 * f(c.g) + 0.0722 * f(c.b);
  };
  const ratio = (x, y) => { const [hi, lo] = [lum(x), lum(y)].sort((a, b) => b - a); return Math.floor(((hi + 0.05) / (lo + 0.05)) * 100) / 100; };
  const bgOf = (el) => {
    const chain = [];
    for (let a = el; a; a = a.parentElement) chain.unshift(a);
    return chain.reduce((bg, a) => over(parse(getComputedStyle(a).backgroundColor) ?? { r: 0, g: 0, b: 0, a: 0 }, bg), { r: 255, g: 255, b: 255, a: 1 });
  };
  const out = [];
  const label = document.querySelector('[data-testid="draft-label"]');
  for (const el of document.querySelectorAll('[data-action="ui"]')) {
    if (!el.checkVisibility({ opacityProperty: true, visibilityProperty: true })) continue;
    const cs = getComputedStyle(el);
    const outer = bgOf(el.parentElement);
    const inner = bgOf(el);
    const sides = ['top', 'right', 'bottom', 'left'].map((side) => {
      const c = parse(cs.getPropertyValue(`border-${side}-color`));
      const width = parseFloat(cs.getPropertyValue(`border-${side}-width`));
      const style = cs.getPropertyValue(`border-${side}-style`);
      const line = c ? over(c, outer) : null;
      return { side, width, style, shown: c?.a !== 0, outer: line ? ratio(line, outer) : 0, inner: line ? ratio(line, inner) : 0 };
    });
    const after = getComputedStyle(el, '::after');
    const ink = parse(after.backgroundColor);
    out.push({
      row: el.getAttribute('data-row'),
      card: el.getAttribute('data-kind') === 'card',
      sides,
      mark: after.content,
      shape: after.clipPath,
      size: [parseFloat(after.width) || 0, parseFloat(after.height) || 0],
      prompt: label ? getComputedStyle(label, '::after').content : null,
      markRatio: ink ? ratio(over(ink, inner), inner) : 0,
    });
  }
  return out;
}

test('P3 製品の画面で CH-0〜CH-3 の 20 Step の各時点の指せる行が、背景との比 3:1 以上の、入力欄の記号と違う押せる印を持つ（#2290・#2518）', { timeout: 300000 }, async () => {
  const rows = [];
  await withPage({ query: '?fixture=ch0-3-chapters' }, async (page) => {
    const L = ledger();
    await journey(page, mouseDriver(page), 'contrast-rows', L, null, {
      chaptered: true,
      onStep: async (uid, phase) => { for (const r of await page.evaluate(measureRows)) rows.push({ at: `${uid}/${phase}`, ...r }); },
    });
    assert.deepEqual(L.failed(), []);
  });
  assert.ok(rows.length > 0, '指せる行が 1 つ以上現れる（空振りの防止）');
  assert.ok(rows.some((r) => r.card) && rows.some((r) => !r.card), 'カードとほかの行の両方が現れる（空振りの防止）');
  const fails = [];
  assert.ok(rows.some((r) => r.prompt !== null), '入力欄の記号が 1 つ以上の時点で現れる（空振りの防止）');
  for (const { at, row, card, sides, mark, shape, size, prompt, markRatio } of rows) {
    for (const s of sides) {
      if (card) { if (s.shown) fails.push(`${at} ${row} ${s.side}: card border is visible`); }
      else if (s.style !== 'solid' || s.width < 1 || s.outer < 3 || s.inner < 3) fails.push(`${at} ${row} ${s.side}: ${s.style} ${s.width}px outer=${s.outer} inner=${s.inner}`);
    }
    // content が none・normal だと疑似要素が生成されず、clip-path と塗りの計算値だけが残る。寸法 0 も描かれない。
    if (mark === 'none' || mark === 'normal' || mark.includes('›') || !shape.startsWith('polygon(') || !(size[0] > 0 && size[1] > 0) || markRatio < 3) {
      fails.push(`${at} ${row}: mark ${mark} ${shape} ${size.join('x')} ratio=${markRatio}`);
    }
    if (prompt !== null && (prompt === mark || !prompt.includes('›'))) fails.push(`${at} ${row}: prompt ${prompt} vs mark ${mark}`);
  }
  const min = Math.min(...rows.map((r) => r.markRatio), ...rows.filter((r) => !r.card).flatMap((r) => r.sides.flatMap((s) => [s.outer, s.inner])));
  console.log(`# diagnostic: 指せる行 ${rows.length} 件（時点ごとの延べ）・印と枠の比の最小 ${min}`);
  assert.deepEqual(fails, [], '押せる印・比・枠の違反');
});

test('C1 計算器の自己確認。既知の組が期待の比と合否になり、半透明の背景を祖先から合成し、計算できない祖先を違反にする', { timeout: 120000 }, async () => {
  // [id, 規則, 期待の比, 大きな文字か]。比は WebAIM の計算器と同じ式で手で求めた値。
  const PROBES = [
    ['p1', 'color: #767676', 4.54, false],
    ['p2', 'color: #777777', 4.47, false],
    ['p3', 'color: #949494; font-size: 24px', 3.03, true],
    ['p4', 'color: #949494; font-size: 23px', 3.03, false],
    ['p5', 'color: #949494; font-size: 19px; font-weight: 700', 3.03, true],
    ['p6', 'color: #949494; font-size: 18px; font-weight: 700', 3.03, false],
    ['p7', 'color: #ffffff', 3.97, false],
    ['p8', 'color: rgba(0, 0, 0, 0.5)', 3.97, false],
  ];
  await withPage({}, async (page) => {
    await page.evaluate((ids) => {
      const box = document.createElement('div');
      box.id = 'contrast-probe';
      for (const id of ids) {
        const d = document.createElement('div');
        d.id = id;
        d.textContent = 'Aa';
        if (id === 'p7') {
          const w = document.createElement('div');
          w.id = 'p7-wrap';
          w.append(d);
          box.append(w);
        } else box.append(d);
      }
      document.body.append(box);
    }, PROBES.map(([id]) => id));
    await addRule(page, [...PROBES.map(([id, rule]) => `#${id} { ${rule} }`), '#p7-wrap { background: rgba(0, 0, 0, 0.5) }', '#contrast-probe { background: #fff }'].join('\n'));
    const { items, violations } = await page.evaluate(measure, '#contrast-probe');
    assert.deepEqual(violations, []);
    assert.equal(items.length, PROBES.length);
    PROBES.forEach(([id, , ratio, large], i) => {
      assert.ok(Math.abs(items[i].ratio - ratio) <= 0.01, `${id}: ratio ${items[i].ratio} ≒ ${ratio}`);
      assert.equal(items[i].large, large, `${id}: large`);
    });
    assert.deepEqual(items.map(pass), [true, false, true, false, true, false, false, false]);
    await addRule(page, '#p1 { opacity: 0.9 } #p2 { background-image: linear-gradient(#fff, #fff) }');
    assert.deepEqual((await page.evaluate(measure, '#contrast-probe')).violations.sort(), ['background-image', 'opacity']);
  });
});
