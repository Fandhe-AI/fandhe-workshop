// Step の題・「いまやること」・本文の表示の試験（SHELL-7。TASK-525 1/2）。CSP あり・なしの両方で流す。
//
// (1) 試験用の教材 `ch0-3`（`?fixture=ch0-3-chapters`）の 20 Step を通し、各 Step の DOM の題（step-title）と do（step-do）が
//     教材の IR（crates/web/tests/data/ch0_3/ir.json。試験の中で読む）と一致すること、章の最初の Step でも出ること、
//     Step を進めても親（step-text）が同じ要素のまま残ること（要素の同一性。FEND-3）を確かめる。
// (2) 最小教材 min-3step-pack を一時ディレクトリへ写して st-1.md を構造のある Markdown に置き換え、実物の `fandhe-pack compile`
//     で IR 版 2 を作って `loadIr` で入れ、見出し・一覧・表が構造を保って出ること、外部の画像が img にならず代替の文字になること、
//     実行・通信・CSP 違反が全区分 0 であること、幅 360px で横スクロールが無いこと、引用の字下げが左 1.25em 以内・右 0 であること
//     （既定の左右 40px にしない。#2298）、題と同じ本文の先頭の見出しを描かず、見出しが題の 1 つだけであることを確かめる。
// (3) 長い行の pre・列の多い表を Step の本文に置き、横にスクロールする pre・表に Tab で届き左右の矢印キーで横に動くこと、
//     ページと section.sh-step が横にはみ出さないことを幅 1280・360px で確かめる（S1。#2096。5.480）。負の対照: 短い本文では止まらない・
//     app.css の overflow-x の規則を外した写しでは止まらない。
// (4) 届いた pre・表のアクセシビリティツリー上の役割・名前を CDP で読んで「今こう見える」を固定する（S2。名前は付けていない。
//     付けるには spec の決定と a11y 契約の版上げが要る。docs/known-gaps.md）。対照: 固定の aria-label を付けると名前が読める。
// (5) 本文の「例」（言語名 input-example のコードブロック）の横の「入力欄に入れる」ボタンを、実クリックとキーで押す（I1・I2。
//     TERM-37。#997。docs/testing.md 5.581）。変換中に押しても、変換中の文字が例で置き換わらない（CDP の模擬。実 IME は範囲外。#2386）。
// (6) `do` のある Step では本文が「解説」に畳まれて始まり、開くと本文の例を押した後も開いたまま残る（M1。#2365）。
// (7) 幅 1280・1920px で、本文が段に割られず、手順の直後のコードブロックが手順の真下・本文の左端に続き、
//     1 行 967px ほどの式が横に送らずに収まる（C1。#2660）。式より長い行の送りは (3) が見る。
// (8) 本文のコードブロックの下の「コピー」ボタンを、実クリック・Enter・Space の 1 回で押すとクリップボードに式が入り、Tab で届き、
//     読み上げの名前があり、axe-core の違反が 0 件（CP1。#2661。5.615）。書けないときはコードが選択される（CP2。書き込みの拒否の模擬）。
// (9) 受講者が「解説」を開くと、次の Step の「解説」も開いて始まり、閉じると畳んで始まる既定に戻る（K1。#2659。5.616）。
// (10) 本文の外へのリンク（https）を押すと新しいタブで開き、名前に「（新しいタブで開きます）」が付き、教材のタブの URL が変わらない。
//      相対のリンクは target を持たない（L1。#2653。5.617）。新しいタブの中身・opener の値は見ず、rel の属性で代える。
// 対照: step-body を display: none にすると判定が不合格になる（空振りの防止）。
// 案内レベル B・C の確かめは native の試験（crates/web/tests/step_body_host.rs）が持つ（開始値の決定は TASK-294）。
// 書き込むパスは一時ディレクトリの固定のパスだけで、教材の値からパスを作らない。失敗の文面に本文の中身は出さない。
// 入力: FANDHE_WEB_TEST_DIR（TEST_HOOKS=1）・FANDHE_PACK_BIN（前提バイナリ）。未設定・不在は skip にせず失敗にする。
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import {
  launchBrowser, channelFromEnv, packBinFromEnv, withServer, withCspMode, openPage, waitMounted, collectSafety, nonZero, summarize,
  openStepBody, STEP_MORE,
} from './harness.mjs';
import { ledger, mouseDriver, journey, choiceSel, NEXT_STEP } from './ch0-3-journey.mjs';
import { installTabProbe, walkCycle } from './tab-focus.mjs';
import { openIme, assertFocused, imeCompose, settle, SIM_LABEL } from './ime.mjs';
import { injectAxe, runAxe } from './axe.mjs';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const BASE = '/fandhe-step-body/';
const QUERY = '?fixture=ch0-3-chapters';
const PACK = path.resolve(HERE, '../../testdata/engine-event-consistency/test-data/min-3step-pack');
const IR = JSON.parse(fs.readFileSync(path.join(HERE, '../../crates/web/tests/data/ch0_3/ir.json'), 'utf8'));
const MARKDOWN = [
  '# ノートを作る', // st-1 の題と同じ
  '',
  '## 小見出し',
  '',
  '- 項目 1',
  '- 項目 2',
  '',
  '1. 手順 1',
  '2. 手順 2',
  '',
  '| 列 A | 列 B |',
  '| --- | --- |',
  '| a1 | b1 |',
  '| a2 | b2 |',
  '',
  '![外部の画像](https://example.invalid/x.png)',
  '',
  '> 注意: 囲みの本文です。',
  '',
].join('\n');

// 手順の直後に 1 行の長い式を置く本文（#2660 の再現）。
const STEPS_CODE_MARKDOWN = [
  '# 手順とコード', '',
  `段落 1 です。${'段落 1 です。'.repeat(5)}`, '',
  '1. 手順 1 です。手順 1 です。手順 1 です。手順 1 です',
  '2. 手順 2 です。手順 2 です。手順 2 です。手順 2 です',
  '3. 次の式を打ちます', '',
  '```js',
  "[[1, 2, 3], ['a', 'b', 'c']].map((xs) => xs.map((x) => String(x).padStart(4, '-')).join(' / ')).join(' | ') + ' : end'",
  '```', '',
  `段落 2 です。${'段落 2 です。'.repeat(5)}`, '',
].join('\n');

const LONG_ASCII = 'x'.repeat(600);
const LONG_JA = 'あ'.repeat(600);
const WIDE_COLS = 80;
const wideTable = () => [
  `| ${Array.from({ length: WIDE_COLS }, (_, i) => `c${i + 1}`).join(' | ')} |`,
  `|${' --- |'.repeat(WIDE_COLS)}`,
  `| ${Array.from({ length: WIDE_COLS }, (_, i) => `v${i + 1}`).join(' | ')} |`,
].join('\n');
const LONG_MARKDOWN = ['# 長い行', '', '```', LONG_ASCII, LONG_JA, '```', '', wideTable(), ''].join('\n');
const SHORT_MARKDOWN = ['# 短い行', '', '```', 'abc', '```', '', '| 列 A | 列 B |', '| --- | --- |', '| a1 | b1 |', ''].join('\n');

// 例 2 つと、印の無いコードブロック 1 つ。横に長い例は pre 自体が Tab の止まり先になる（S1）ので、はみ出しを見る別の本文に分ける。
const EXAMPLES = ['/example-one', '/example-two'];
const exampleMarkdown = (examples) => [
  '# 例', '', '```', 'plain', '```', '',
  ...examples.flatMap((e) => ['```input-example', e, '```', '']),
].join('\n');

let browser;
let irText;
let irLong;
let irShort;
let irExample;
let irExampleLong;
let irStepsCode;
let irDoSteps;

// 外のページと教材の中のリンクを 1 つずつ置く本文（#2653）。外の宛先は通信しない予約の名前にし、harness の route が止める。
const EXTERNAL_URL = 'https://example.invalid/guide';
const LINKS_MARKDOWN = ['# リンク', '', `[外の資料](${EXTERNAL_URL}) と [中の資料](./other.md) です。`, ''].join('\n');
let irLinks;

function compileMarkdown(bin, markdown) {
  const work = fs.mkdtempSync(path.join(os.tmpdir(), 'fandhe-step-body-'));
  try {
    fs.cpSync(PACK, work, { recursive: true });
    fs.writeFileSync(path.join(work, 'chapters', 'ch-min', 'st-1.md'), markdown, 'utf8');
    const r = spawnSync(bin, ['compile', work], { encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 });
    assert.equal(r.status, 0, `compile exit ${r.status}`);
    assert.equal(JSON.parse(r.stdout).format_version, 2);
    return r.stdout;
  } finally {
    fs.rmSync(work, { recursive: true, force: true });
  }
}

// `do` と本文のある選択の Step 3 つの教材（#2659 の再現の形）。パスはこの固定の名前だけ。
function doStepsPack() {
  const rj = (c, m) => `  rj-${c}: { category: ${c}, message: ${m}, next_action: 戻ります。 }`;
  const cats = ['unknown_command', 'wrong_order', 'missing_arg', 'bad_arg_shape', 'busy', 'not_in_this_step', 'not_supported', 'free_text_unjudged'];
  const step = (n) => [
    `  - id: st-${n}`,
    `    title: Step の題 ${n}`,
    '    do: 式を打って、出たものを選びます',
    '    body: st.md',
    '    views: [v-doc]',
    '    input: { kind: choice, options: [{ id: o1, label: はい }] }',
    '    rules:',
    `      - { id: r${n}, on: { option: o1 }, outcome: { kind: accept } }`,
    '    confirm: { kind: none, reason: 再現用 }',
    n < 3 ? `    next: [{ to: st-${n + 1} }]` : '    final: true',
  ];
  return {
    'workshop.yaml': [
      'pack: { id: min, title: 最小, version: 0.0.1, ir_format: 1, guidance: A, vocab: "1.4", left_pane: { view_tabs: hidden } }',
      'commands: {}',
      'views:',
      '  v-doc: { kind: document, body: shown }',
      'fixtures:',
      '  fx-a: { path: fixtures/a.md, kind: document }',
      'rejections:',
      ...cats.map((c) => rj(c, '使いません。')),
      `defaults: { ${cats.map((c) => `${c}: rj-${c}`).join(', ')} }`,
      '',
    ].join('\n'),
    'fixtures/a.md': '# 行 A\n\n本文です。\n',
    'chapters/c1/chapter.yaml': [
      'id: c-1',
      'title: 章の題 1',
      'starts:',
      '  - id: s1',
      '    node: st-1',
      '    effects:',
      '      - put: { path: doc/a.md, fixture: fx-a, attrs: { title: 行 A } }',
      'steps:',
      ...[1, 2, 3].flatMap(step),
      '',
    ].join('\n'),
    'chapters/c1/st.md': STEPS_CODE_MARKDOWN,
  };
}

function compileFiles(bin, files) {
  const work = fs.mkdtempSync(path.join(os.tmpdir(), 'fandhe-step-body-'));
  try {
    for (const [rel, body] of Object.entries(files)) {
      fs.mkdirSync(path.dirname(path.join(work, rel)), { recursive: true });
      fs.writeFileSync(path.join(work, rel), body, 'utf8');
    }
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
  irText = compileMarkdown(bin, MARKDOWN);
  irLong = compileMarkdown(bin, LONG_MARKDOWN);
  irShort = compileMarkdown(bin, SHORT_MARKDOWN);
  irExample = compileMarkdown(bin, exampleMarkdown(EXAMPLES));
  irExampleLong = compileMarkdown(bin, exampleMarkdown([LONG_ASCII]));
  irStepsCode = compileMarkdown(bin, STEPS_CODE_MARKDOWN);
  irDoSteps = compileFiles(bin, doStepsPack());
  irLinks = compileMarkdown(bin, LINKS_MARKDOWN);
  browser = await launchBrowser({ channel: channelFromEnv() });
});

after(async () => {
  if (browser) await browser.close();
});

const visible = (sel) => `(() => { const e = document.querySelector('${sel}'); if (!e) return false; const r = e.getBoundingClientRect(); const c = getComputedStyle(e); return r.width > 0 && r.height > 0 && c.display !== 'none' && c.visibility !== 'hidden'; })()`;

async function stepTexts(page) {
  return page.evaluate(() => ({
    titles: [...document.querySelectorAll('[data-testid="step-title"]')].map((e) => e.textContent),
    dos: [...document.querySelectorAll('[data-testid="step-do"]')].map((e) => e.textContent),
    parents: document.querySelectorAll('[data-testid="step-text"]').length,
  }));
}

for (const csp of [true, false]) {
  const mode = `CSP ${csp ? 'あり' : 'なし'}`;

  test(`20 Step の題と do が IR のとおり出て、親の要素が同じまま残る（${mode}）`, { timeout: 300000 }, async () => {
    await withCspMode({ dir: process.env.FANDHE_WEB_TEST_DIR, csp }, (dir) => withServer({ dir, base: BASE }, async (srv) => {
      const { page, context, rec } = await openPage(browser, { origin: srv.origin, viewport: { width: 1280, height: 800 } });
      const L = ledger();
      await page.goto(`${srv.url}${QUERY}`);
      await waitMounted(page);
      const parent = await page.evaluateHandle(() => document.querySelector('[data-testid="step-text"]'));
      let seen = 0;
      const onStep = async (uid, status) => {
        if (status !== 'entered') return;
        const cur = await page.evaluate(() => JSON.parse(window.__fandheTest.stateJson()).engine.current);
        const node = IR.nodes.find((n) => n.uid === cur);
        const t = await stepTexts(page);
        seen += 1;
        L.check(uid, '親が 1 個', t.parents === 1);
        L.check(uid, '題が IR のとおり', t.titles.length === 1 && t.titles[0] === node.step.title);
        L.check(uid, 'do が IR のとおり', t.dos.length === 1 && t.dos[0] === `いまやること${node.step.do}`);
        L.check(uid, '題が見える', await page.evaluate(visible('[data-testid="step-title"]')));
      };
      await journey(page, mouseDriver(page), '通し', L, null, { chaptered: true, onStep });
      L.check('通し', '20 Step を訪れた', seen === 20);
      L.check('通し', '親の要素が同じまま', await parent.evaluate((e) => e.isConnected && e === document.querySelector('[data-testid="step-text"]')));
      L.check('共通', 'ページ内のエラーが 0 件', summarize(rec).pageErrors === 0);
      assert.deepEqual(L.failed(), []);
      await context.close();
    }));
  });

  test(`最小教材の本文が見出し・一覧・表の構造を保って出て、実行・通信が 0 件（${mode}）`, { timeout: 120000 }, async () => {
    await withCspMode({ dir: process.env.FANDHE_WEB_TEST_DIR, csp }, (dir) => withServer({ dir, base: BASE }, async (srv) => {
      for (const width of [1280, 360]) {
        const { page, context, rec } = await openPage(browser, { origin: srv.origin, viewport: { width, height: 800 } });
        try {
          await page.goto(srv.url);
          await waitMounted(page);
          const n0 = await page.evaluate(() => JSON.parse(window.__fandheTest.stateJson()).engine.installCount);
          assert.equal(await page.evaluate((t) => window.__fandheTest.loadIr(t), irText), true, 'load-ir sent');
          await page.waitForFunction((n) => JSON.parse(window.__fandheTest.stateJson()).engine.installCount > n, n0, { timeout: 15000 });
          await page.waitForSelector('[data-testid="step-body"]', { timeout: 10000 });
          if (width === 360) await page.locator('[role="tab"]').first().click();
          const c = await page.evaluate(() => {
            const b = document.querySelector('[data-testid="step-body"]');
            const n = (s) => b.querySelectorAll(s).length;
            return {
              h1: n('h1'), h2: n('h2'), ul: n('ul'), ol: n('ol'), li: n('li'), th: n('th'), td: n('td'), img: n('img'), blockquote: n('blockquote'),
              level: b.getAttribute('data-body-level'),
              hasAlt: b.textContent.includes('外部の画像'),
              overflow: document.documentElement.scrollWidth > document.documentElement.clientWidth,
            };
          });
          assert.deepEqual(
            { ...c, overflow: undefined },
            { h1: 0, h2: 1, ul: 1, ol: 1, li: 4, th: 2, td: 4, img: 0, blockquote: 1, level: 'A', hasAlt: true, overflow: undefined },
            `width ${width}`,
          );
          // 引用（「注意」の囲み。#2298）の字下げ。中身は左へ 1.25em 以内、右は 0（既定は左右 40px）。広い幅の本文は段組みなので、余白で測る。
          const q = await page.evaluate(() => {
            const st = getComputedStyle(document.querySelector('[data-testid="step-body"] blockquote'));
            const left = parseFloat(st.marginLeft) + parseFloat(st.borderLeftWidth) + parseFloat(st.paddingLeft);
            return { leftEm: left / parseFloat(st.fontSize), rightGap: parseFloat(st.marginRight) };
          });
          assert.ok(q.leftEm >= 0 && q.leftEm <= 1.25, `width ${width}: blockquote left indent ${q.leftEm}em`);
          assert.ok(Math.abs(q.rightGap) <= 1, `width ${width}: blockquote right indent ${q.rightGap}px`);
          // 題と同じ先頭の見出しは描かず、見出しは題の 1 つだけにする（#2365）。
          const heading = page.getByRole('heading', { level: 1, name: 'ノートを作る', exact: true });
          assert.equal(await heading.count(), 1, `width ${width}: heading in the AX tree`);
          assert.equal(await heading.getAttribute('data-testid'), 'step-title', `width ${width}: the title is the heading`);
          assert.equal(c.overflow, false, `width ${width}: horizontal scroll`);
          assert.equal(await page.evaluate(visible('[data-testid="step-body"]')), true, `width ${width}: visible`);
          const counts = await collectSafety(page, rec);
          assert.deepEqual(nonZero(counts), [], JSON.stringify({ width, csp, counts }));

          // 対照: 本文を hidden にすると「見える」の判定は不合格になる（style 属性を使わないので CSP ありでも流せる）。
          await page.evaluate(() => { document.querySelector('[data-testid="step-body"]').hidden = true; });
          assert.equal(await page.evaluate(visible('[data-testid="step-body"]')), false, 'control: hidden body must fail the visibility check');
        } finally {
          await context.close();
        }
      }
    }));
  });
}

test('M1 do のある Step の本文は「解説」に畳まれ、開くと本文の描き直しの後も開いたまま残る', { timeout: 60000 }, async () => {
  await withServer({ dir: process.env.FANDHE_WEB_TEST_DIR, base: BASE }, async (srv) => {
    const { page, context } = await openPage(browser, { origin: srv.origin });
    try {
      await page.goto(srv.url);
      await waitMounted(page);
      const ir = JSON.parse(irExample);
      ir.nodes[0].step.do = '例を送ります';
      assert.equal(await page.evaluate((t) => window.__fandheTest.loadIr(t), JSON.stringify(ir)), true, 'load-ir sent');
      await page.locator('[data-testid="step-do"]').waitFor();
      const more = page.locator(STEP_MORE);
      const body = page.locator('[data-testid="step-body"]');
      assert.equal(await body.isVisible(), false, 'folded at first');
      assert.equal(await more.locator('summary').innerText(), '解説');
      await openStepBody(page);
      assert.equal(await body.isVisible(), true, 'shown after opening');
      assert.equal(await more.locator('summary').innerText(), '解説を閉じる');
      // 例を押すと本文の束縛が描き直される（理由の文が見える）。
      await page.locator('[data-testid="insert-example"]').first().click();
      await page.locator('[data-testid="insert-example-reason"]').first().waitFor({ state: 'visible' });
      assert.equal(await body.isVisible(), true, 'still open after the body is updated');
    } finally {
      await context.close();
    }
  });
});

// 範囲: 開いた・閉じたの押下が次の Step の「解説」の始まりに効くこと。限界: 覚えるのはページの間だけで、再読み込みの後は見ない。
test('K1 受講者が「解説」を開くと次の Step でも開いて始まり、閉じると畳んで始まる既定に戻る（#2659）', { timeout: 60000 }, async () => {
  await withServer({ dir: process.env.FANDHE_WEB_TEST_DIR, base: BASE }, async (srv) => {
    const { page, context, rec } = await openPage(browser, { origin: srv.origin, viewport: { width: 1280, height: 900 } });
    try {
      await page.goto(srv.url);
      await waitMounted(page);
      assert.equal(await page.evaluate((t) => window.__fandheTest.loadIr(t), irDoSteps), true, 'load-ir sent');
      const more = page.locator(STEP_MORE);
      const isOpen = () => more.evaluate((d) => d.open);
      const enter = async (n) => {
        await page.locator('[data-testid="step-title"]', { hasText: `Step の題 ${n}` }).waitFor();
      };
      const pass = async (n) => {
        await page.click(choiceSel('o1'));
        await page.click(NEXT_STEP);
        await enter(n + 1);
      };
      await enter(1);
      assert.equal(await isOpen(), false, 'step 1 starts folded');
      await more.locator('summary').click();
      await pass(1);
      assert.equal(await isOpen(), true, 'step 2 starts open after the learner opened step 1');
      await more.locator('summary').press('Enter');
      assert.equal(await isOpen(), false, 'closed by Enter');
      await pass(2);
      assert.equal(await isOpen(), false, 'step 3 starts folded after the learner closed step 2');
      assert.equal(summarize(rec).pageErrors, 0);
    } finally {
      await context.close();
    }
  });
});

for (const width of [1280, 1920]) {
  test(`C1 本文は段に割られず、手順の真下にコードが続き、式が横に送らずに収まる（${width}px）`, { timeout: 60000 }, async () => {
    await withServer({ dir: process.env.FANDHE_WEB_TEST_DIR, base: BASE }, async (srv) => {
      const { page, context } = await openPage(browser, { origin: srv.origin, viewport: { width, height: 900 } });
      try {
        await page.goto(srv.url);
        await waitMounted(page);
        assert.equal(await page.evaluate((t) => window.__fandheTest.loadIr(t), irStepsCode), true, 'load-ir sent');
        await page.locator('[data-testid="step-body"] pre').waitFor();
        const m = await page.evaluate(() => {
          const b = document.querySelector('[data-testid="step-body"]');
          const li = [...b.querySelectorAll('ol > li')].at(-1).getBoundingClientRect();
          const pre = b.querySelector('pre');
          const p = pre.getBoundingClientRect();
          const br = b.getBoundingClientRect();
          return { below: Math.round(p.top - li.bottom), leftGap: Math.round(p.left - br.left), sw: pre.scrollWidth, cw: pre.clientWidth };
        });
        // 同じ段なら、コードは最後の手順より下にあり、左端が本文の左端にそろう。別の段に割られると上に戻り、右へずれる。
        assert.ok(m.below >= 0, `width ${width}: code is not below the last step ${JSON.stringify(m)}`);
        assert.ok(Math.abs(m.leftGap) <= 1, `width ${width}: code is not at the body's left edge ${JSON.stringify(m)}`);
        assert.ok(m.sw <= m.cw, `width ${width}: code needs horizontal scroll ${JSON.stringify(m)}`);
      } finally {
        await context.close();
      }
    });
  });
}

// 本文の式（STEPS_CODE_MARKDOWN の js のコードブロック）。
const STEPS_CODE = STEPS_CODE_MARKDOWN.split('\n```js\n')[1].split('\n```')[0];
const COPY = '[data-testid="code-copy"]';

for (const csp of [true, false]) {
  test(`CP1 本文のコードをコピーのボタンの 1 回の操作でクリップボードへ写せる（マウス・Enter・Space。CSP ${csp ? 'あり' : 'なし'}）`, { timeout: 120000 }, async () => {
    await withCspMode({ dir: process.env.FANDHE_WEB_TEST_DIR, csp }, (dir) => withServer({ dir, base: BASE }, async (srv) => {
      for (const width of [1280, 360]) {
        const { page, context, rec } = await openPage(browser, { origin: srv.origin, viewport: { width, height: 900 } });
        try {
          await context.grantPermissions(['clipboard-read', 'clipboard-write'], { origin: srv.origin });
          await page.goto(srv.url);
          await waitMounted(page);
          assert.equal(await page.evaluate((t) => window.__fandheTest.loadIr(t), irStepsCode), true, 'load-ir sent');
          const button = page.locator(COPY);
          await button.waitFor({ state: 'attached', timeout: 10000 });
          if (width < 960) await page.locator('#pane-tab-ops').click();
          // 読み上げの名前は見える文字のまま。コードの下・右端に置き、24px 以上で、ページを横にはみ出させない。
          assert.equal(await page.getByRole('button', { name: 'コピー', exact: true }).count(), 1, `width ${width}: accessible name`);
          const box = await button.evaluate((e) => {
            const r = e.getBoundingClientRect();
            const p = e.previousElementSibling.getBoundingClientRect();
            return { below: r.top >= p.bottom, right: Math.abs(r.right - p.right) <= 1, small: r.width < 24 || r.height < 24,
              page: document.documentElement.scrollWidth > document.documentElement.clientWidth };
          });
          assert.deepEqual(box, { below: true, right: true, small: false, page: false }, `width ${width}`);
          const copied = async (how) => {
            await page.evaluate(() => navigator.clipboard.writeText(''));
            await how();
            await page.waitForFunction((s) => document.querySelector(s).textContent === 'コピーしました', COPY, { timeout: 10000 });
            assert.equal(await page.evaluate(() => navigator.clipboard.readText()), STEPS_CODE, `width ${width}`);
          };
          await copied(() => button.click());
          for (const key of ['Enter', 'Space']) {
            await page.waitForFunction((s) => document.querySelector(s).textContent === 'コピー', COPY, { timeout: 10000 });
            await copied(async () => { await button.focus(); await page.keyboard.press(key); });
          }
          // Tab で届く。
          await page.locator('[data-testid="step-body"] p').first().click();
          let reached = false;
          for (let i = 0; i < 20 && !reached; i += 1) {
            await page.keyboard.press('Tab');
            reached = await button.evaluate((e) => e === document.activeElement);
          }
          assert.equal(reached, true, `width ${width}: Tab reaches the button`);
          await injectAxe(page);
          // 横にスクロールする pre の scrollable-region-focusable は、Chromium では Tab で届くため数えない（doc-body-limits の L10）。
          const axe = (await runAxe(page)).violations.filter((v) => !(v.id === 'scrollable-region-focusable' && v.targets.every((x) => x === 'pre')));
          assert.deepEqual(axe, [], `width ${width}: axe`);
          const counts = await collectSafety(page, rec);
          assert.deepEqual(nonZero(counts), [], JSON.stringify({ width, csp, counts }));
        } finally {
          await context.close();
        }
      }
    }));
  });
}

test('CP2 クリップボードに書けないときは、コードを選択して受講者のキーに任せる', { timeout: 60000 }, async () => {
  await withServer({ dir: process.env.FANDHE_WEB_TEST_DIR, base: BASE }, async (srv) => {
    const { page, context } = await openPage(browser, { origin: srv.origin });
    try {
      await page.addInitScript(() => {
        Clipboard.prototype.writeText = () => Promise.reject(new DOMException('denied', 'NotAllowedError'));
      });
      await page.goto(srv.url);
      await waitMounted(page);
      assert.equal(await page.evaluate((t) => window.__fandheTest.loadIr(t), irStepsCode), true, 'load-ir sent');
      await page.locator(COPY).click();
      await page.waitForFunction((s) => document.querySelector(s).textContent.startsWith('選択しました'), COPY, { timeout: 10000 });
      assert.equal((await page.evaluate(() => window.getSelection().toString())).replace(/\n+$/, ''), STEPS_CODE);
    } finally {
      await context.close();
    }
  });
});

for (const csp of [true, false]) {
  test(`L1 本文の外へのリンクは別のタブで開き、そのことが名前に出て、教材のタブは動かない。中のリンクは同じタブのまま（CSP ${csp ? 'あり' : 'なし'}）`, { timeout: 60000 }, async () => {
    await withCspMode({ dir: process.env.FANDHE_WEB_TEST_DIR, csp }, (dir) => withServer({ dir, base: BASE }, async (srv) => {
      const { page, context, rec } = await openPage(browser, { origin: srv.origin });
      try {
        await page.goto(srv.url);
        await waitMounted(page);
        assert.equal(await page.evaluate((t) => window.__fandheTest.loadIr(t), irLinks), true, 'load-ir sent');
        const external = page.getByRole('link', { name: '外の資料（新しいタブで開きます）', exact: true });
        await external.waitFor({ state: 'visible', timeout: 10000 });
        const attrs = (l) => l.evaluate((a) => ({ target: a.getAttribute('target'), rel: a.getAttribute('rel') }));
        assert.deepEqual(await attrs(external), { target: '_blank', rel: 'noopener noreferrer' });
        assert.deepEqual(await attrs(page.getByRole('link', { name: '中の資料', exact: true })), { target: null, rel: 'noopener noreferrer' });
        const before = page.url();
        const popup = context.waitForEvent('page', { timeout: 10000 });
        // route が外への要求を rec.external に記録して abort した後に requestfailed が来る。タブの生成だけを待つと記録の前に確かめうる。
        const aborted = context.waitForEvent('requestfailed', { predicate: (r) => r.url() === EXTERNAL_URL, timeout: 10000 });
        await external.click();
        await Promise.all([popup, aborted]);
        assert.equal(page.url(), before, 'the course tab stays');
        // 新しいタブは 1 つで、その取得だけが外へ出る（route が止めるので、タブの URL はエラーのページになる）。
        assert.equal(rec.popups.length, 1);
        assert.deepEqual(rec.external, [EXTERNAL_URL]);
        assert.deepEqual([rec.pageErrors.length, rec.csp.length], [0, 0]);
      } finally {
        await context.close();
      }
    }));
  });
}

// S1・S2 用の固定のページ内関数。教材の文字列は返さない。
function stepOverflowProbe() {
  const b = document.querySelector('[data-testid="step-body"]');
  const sec = b.closest('section.sh-step') ?? b;
  const sr = sec.getBoundingClientRect();
  const m = (sel) => [...b.querySelectorAll(sel)].map((e) => ({ scroll: e.scrollWidth > e.clientWidth, out: e.getBoundingClientRect().right > sr.right + 1 }));
  const pre = m('pre');
  const table = m('table');
  return {
    pre: pre.length, preScroll: pre.filter((x) => x.scroll).length, preOut: pre.filter((x) => x.out).length,
    table: table.length, tableScroll: table.filter((x) => x.scroll).length, tableOut: table.filter((x) => x.out).length,
    page: document.documentElement.scrollWidth > document.documentElement.clientWidth + 1,
  };
}
function stepFocusProbe() {
  const a = document.activeElement;
  return {
    tag: a ? a.tagName : '',
    inBody: !!(a && a.closest && a.closest('[data-testid="step-body"]')),
    left: a ? Math.round(a.scrollLeft) : -1,
    sw: a ? a.scrollWidth : -1,
    cw: a ? a.clientWidth : -1,
    outline: a ? getComputedStyle(a).outlineStyle : '',
  };
}

// Tab の回数。右エリアは左エリアの後ろにあるので、画面の部品が一巡する以上を押す。
const STEP_MAX_TABS = 70;

// フォーカス中の要素の AX の役割・名前。名前は本文を出さないよう、空か・長さ・要素の文字と同じかだけを返す。
async function readAx(page) {
  const cdp = await page.context().newCDPSession(page);
  try {
    await cdp.send('Accessibility.enable');
    const { result } = await cdp.send('Runtime.evaluate', { expression: 'document.activeElement' });
    const { node } = await cdp.send('DOM.describeNode', { objectId: result.objectId });
    const { nodes } = await cdp.send('Accessibility.getPartialAXTree', { backendNodeId: node.backendNodeId, fetchRelatives: false });
    const n = nodes[0] ?? {};
    const name = String(n.name?.value ?? '');
    const text = await page.evaluate(() => document.activeElement.textContent ?? '');
    return { role: String(n.role?.value ?? ''), ignored: !!n.ignored, nameEmpty: name === '', nameLen: name.length, nameIsText: name !== '' && name === text.trim() };
  } finally {
    await cdp.detach().catch(() => {});
  }
}

// 先頭から Tab を繰り返し、本文の中の PRE・TABLE に初めて届いた回数と、そこでの矢印キーの効きを種類ごとに記録する。
// ax が真なら、届いた時点で AX の役割・名前も読む。
async function stepTabThrough(page, ax) {
  await page.evaluate(() => { document.activeElement?.blur(); window.scrollTo(0, 0); });
  const reached = new Map();
  for (let i = 1; i <= STEP_MAX_TABS; i += 1) {
    await page.keyboard.press('Tab');
    const f = await page.evaluate(stepFocusProbe);
    if (!f.inBody || !['PRE', 'TABLE'].includes(f.tag) || reached.has(f.tag)) continue;
    const rec = { tabs: i, outline: f.outline };
    if (ax) rec.ax = await readAx(page);
    await page.keyboard.press('ArrowRight');
    await page.waitForFunction(() => document.activeElement.scrollLeft > 0, null, { timeout: 5000 }).catch(() => {});
    const right = await page.evaluate(stepFocusProbe);
    await page.keyboard.press('ArrowLeft');
    await page.waitForFunction(() => document.activeElement.scrollLeft === 0, null, { timeout: 5000 }).catch(() => {});
    const back = await page.evaluate(stepFocusProbe);
    Object.assign(rec, { right: right.left, back: back.left, max: right.sw - right.cw });
    reached.set(f.tag, rec);
  }
  return reached;
}

const SCROLL_RULES = {
  pre: /\.sh-step pre \{ overflow-x: auto; \}\n/g,
  table: /(\.sh-step table \{ display: block; max-width: 100%; )overflow-x: auto; /g,
};

// cssEdit を適用した配信物の写しで ir を開き、Step の本文の pre・表のはみ出しと Tab の到達を測る。
async function stepKeyboardAt(ir, width, cssEdit, ax) {
  const src = process.env.FANDHE_WEB_TEST_DIR;
  const copy = fs.mkdtempSync(path.join(os.tmpdir(), 'fandhe-step-body-kbd-'));
  try {
    fs.cpSync(src, copy, { recursive: true });
    if (cssEdit) {
      const f = path.join(copy, 'app.css');
      fs.writeFileSync(f, cssEdit(fs.readFileSync(f, 'utf8')));
    }
    let out;
    await withServer({ dir: copy, base: BASE }, async (srv) => {
      const { page, context, rec } = await openPage(browser, { origin: srv.origin, viewport: { width, height: 800 } });
      try {
        await page.goto(srv.url);
        await waitMounted(page);
        const n0 = await page.evaluate(() => JSON.parse(window.__fandheTest.stateJson()).engine.installCount);
        assert.equal(await page.evaluate((t) => window.__fandheTest.loadIr(t), ir), true, 'load-ir sent');
        await page.waitForFunction((n) => JSON.parse(window.__fandheTest.stateJson()).engine.installCount > n, n0, { timeout: 15000 });
        await page.waitForSelector('[data-testid="step-body"]', { timeout: 10000 });
        if (width < 960) await page.locator('#pane-tab-ops').click();
        const overflow = await page.evaluate(stepOverflowProbe);
        const reached = await stepTabThrough(page, ax);
        out = { overflow, reached: Object.fromEntries(reached) };
        if (ax) {
          // 対照: 固定の aria-label を付けると同じ読み方で名前が読める（判定の空振りの防止）。付けた属性はその場で外す。
          await page.locator('[data-testid="step-body"] pre').focus();
          await page.evaluate(() => { document.activeElement.setAttribute('aria-label', '対照'); });
          out.control = await readAx(page);
          await page.evaluate(() => { document.activeElement.removeAttribute('aria-label'); });
        }
        const counts = await collectSafety(page, rec);
        assert.deepEqual(nonZero(counts), [], JSON.stringify({ width, counts }));
      } finally {
        await context.close();
      }
    });
    return out;
  } finally {
    fs.rmSync(copy, { recursive: true, force: true });
  }
}

for (const w of [1280, 360]) {
  test(`S1 Step の本文の横にスクロールする pre と表に Tab で届き、左右の矢印キーで横に動く（${w}px）`, { timeout: 180000 }, async (t) => {
    const m = await stepKeyboardAt(irLong, w);
    t.diagnostic(`browser=${browser.version()} channel=${channelFromEnv() ?? 'default'} width=${w} reached=${JSON.stringify(m.reached)} overflow=${JSON.stringify(m.overflow)}`);
    assert.ok(m.overflow.preScroll >= 1 && m.overflow.tableScroll >= 1, `${w}px: 横にスクロールする pre・表を測った（空振りの防止）`);
    assert.equal(m.overflow.page, false, `${w}px: ページが横にはみ出さない`);
    assert.equal(m.overflow.preOut + m.overflow.tableOut, 0, `${w}px: pre・表が section を越えない`);
    for (const tag of ['PRE', 'TABLE']) {
      const r = m.reached[tag];
      assert.ok(r && r.tabs > 0, `${w}px: ${tag} に Tab で届く`);
      assert.ok(r.max > 0 && r.right > 0, `${w}px: ${tag} 右矢印で横に動く`);
      assert.equal(r.back, 0, `${w}px: ${tag} 左矢印で元に戻る`);
    }
  });
}

test('S1 負の対照: はみ出さない短い本文の pre と表には Tab で止まらない', { timeout: 120000 }, async () => {
  const m = await stepKeyboardAt(irShort, 1280);
  assert.ok(m.overflow.pre >= 1 && m.overflow.table >= 1, '短い本文でも pre・表を測った（空振りの防止）');
  assert.equal(m.overflow.preScroll + m.overflow.tableScroll, 0, '短い本文の pre・表は横にはみ出さない');
  assert.deepEqual(m.reached, {}, '本文の pre・表に Tab で止まらない');
});

for (const [tag, re] of Object.entries(SCROLL_RULES)) {
  test(`S1 負の対照: ${tag} の overflow-x の規則を外すと長い行の ${tag} に Tab で止まらない`, { timeout: 120000 }, async () => {
    const cssEdit = (css) => {
      assert.equal((css.match(re) ?? []).length, 1, 'rule must match exactly once');
      return css.replace(re, tag === 'pre' ? '' : '$1');
    };
    const m = await stepKeyboardAt(irLong, 1280, cssEdit);
    assert.equal(m.reached[tag.toUpperCase()], undefined, `${tag} に Tab で止まらない`);
  });
}

test('S2 Step の本文のスクロールする pre と表の AX の役割・名前を観察する（1280px）', { timeout: 180000 }, async (t) => {
  const m = await stepKeyboardAt(irLong, 1280, null, true);
  t.diagnostic(`browser=${browser.version()} channel=${channelFromEnv() ?? 'default'} ax=${JSON.stringify(Object.fromEntries(Object.entries(m.reached).map(([k, v]) => [k, v.ax])))} control=${JSON.stringify(m.control)}`);
  const pre = m.reached.PRE?.ax;
  const table = m.reached.TABLE?.ax;
  assert.ok(pre && table, 'PRE・TABLE に届いて AX を読んだ');
  // 観察（Chromium 153。5.480）: pre は役割 generic で、名前は付けていないのに中身の文字から計算される（長い行なら長い名前になる）。表は役割 table で名前なし。
  assert.deepEqual([pre.role, pre.ignored, pre.nameEmpty], ['generic', false, false], 'PRE の役割と名前');
  assert.deepEqual([table.role, table.ignored, table.nameEmpty], ['table', false, true], 'TABLE の役割と名前');
  assert.equal(m.control.role, 'generic');
  assert.equal(m.control.nameLen, '対照'.length, '対照: 固定の aria-label を付けると名前が読める');
});

// クリップボードへの書き込みの経路を数える。API の呼び出しと copy・cut のイベントを分け、元の動きは変えない。
function installClipboardProbe() {
  window.__clip = { api: 0, event: 0 };
  for (const name of ['write', 'writeText']) {
    const orig = Clipboard.prototype[name];
    Clipboard.prototype[name] = function counted(...args) { window.__clip.api += 1; return orig.apply(this, args); };
  }
  const exec = Document.prototype.execCommand;
  Document.prototype.execCommand = function counted(...args) { window.__clip.api += 1; return exec.apply(this, args); };
  for (const type of ['copy', 'cut']) document.addEventListener(type, () => { window.__clip.event += 1; }, true);
}

const INSERT = '[data-testid="insert-example"]';
const REASON = '[data-testid="insert-example-reason"]';
const DRAFT = '[data-testid="draft-input"]';
const LOG_ROWS = '[data-testid="part-log-list"] li';

for (const csp of [true, false]) {
  for (const width of [1280, 360]) {
    test(`I1・I2 例の横のボタンで入力欄に文字が入り、送信もクリップボードへの書き込みも起きない（${width}px・CSP ${csp ? 'あり' : 'なし'}）`, { timeout: 120000 }, async () => {
      await withCspMode({ dir: process.env.FANDHE_WEB_TEST_DIR, csp }, (dir) => withServer({ dir, base: BASE }, async (srv) => {
        const { page, context, rec } = await openPage(browser, { origin: srv.origin, viewport: { width, height: 800 } });
        try {
          await context.grantPermissions(['clipboard-read', 'clipboard-write'], { origin: srv.origin });
          await page.addInitScript(installClipboardProbe);
          await page.goto(srv.url);
          await waitMounted(page);
          const load = async (ir) => {
            const n0 = await page.evaluate(() => JSON.parse(window.__fandheTest.stateJson()).engine.installCount);
            assert.equal(await page.evaluate((t) => window.__fandheTest.loadIr(t), ir), true, 'load-ir sent');
            await page.waitForFunction((n) => JSON.parse(window.__fandheTest.stateJson()).engine.installCount > n, n0, { timeout: 15000 });
            await page.waitForSelector(INSERT, { state: 'attached', timeout: 10000 });
          };
          await load(irExample);
          if (width < 960) await page.locator('#pane-tab-ops').click();
          const buttons = page.locator(INSERT);
          const reason = page.locator(REASON);
          const value = (want) => page.waitForFunction(([s, w]) => document.querySelector(s).value === w, [DRAFT, want], { timeout: 10000 });
          const rows = await page.locator(LOG_ROWS).count();

          // I1 実クリック。印の無いコードブロックにはボタンが付かない。
          assert.equal(await buttons.count(), EXAMPLES.length);
          assert.equal(await reason.first().isVisible(), false, 'no reason while the draft is empty');
          await buttons.nth(1).click();
          await value(EXAMPLES[1]);
          // 下書きがある間は置き換えず、理由の文が見える。フォーカスは押したボタンに残る。
          await reason.first().waitFor({ state: 'visible', timeout: 10000 });
          await buttons.nth(0).click();
          assert.equal(await page.inputValue(DRAFT), EXAMPLES[1], 'the draft is not replaced');
          assert.equal(await buttons.nth(0).evaluate((e) => e === document.activeElement), true, 'focus stays on the button');
          // 変換中に押しても、変換中の文字が確定して残る（#2386）。押す前は状態の下書きが空（理由の文が出ていない）。
          await page.fill(DRAFT, '');
          await reason.first().waitFor({ state: 'hidden', timeout: 10000 });
          await page.locator(DRAFT).focus();
          await assertFocused(page, DRAFT);
          await imeCompose(await openIme(page), 'にほん');
          await value('にほん');
          assert.equal(await reason.first().isVisible(), false, `the draft is still empty while composing ${SIM_LABEL}`);
          await buttons.nth(0).click();
          await reason.first().waitFor({ state: 'visible', timeout: 10000 });
          await settle(page);
          assert.equal(await page.inputValue(DRAFT), 'にほん', `the composing text is not replaced ${SIM_LABEL}`);
          // 欄を空にすると、キーで押せる。
          for (const key of ['Enter', 'Space']) {
            await page.fill(DRAFT, '');
            await reason.first().waitFor({ state: 'hidden', timeout: 10000 });
            await buttons.nth(0).focus();
            await page.keyboard.press(key);
            await value(EXAMPLES[0]);
          }
          assert.equal(await page.locator(LOG_ROWS).count(), rows, 'nothing is sent');

          // I2 ここまでクリップボードへの書き込みは 0 回。受講者がコピーのキーを押して初めて 1 回起きる。
          assert.deepEqual(await page.evaluate(() => window.__clip), { api: 0, event: 0 });
          await page.locator(DRAFT).focus();
          await page.keyboard.press('ControlOrMeta+A');
          await page.keyboard.press('ControlOrMeta+C');
          await page.waitForFunction(() => window.__clip.event === 1, null, { timeout: 10000 });
          assert.equal(await page.evaluate(() => navigator.clipboard.readText()), EXAMPLES[0]);
          assert.equal(await page.evaluate(() => window.__clip.api), 0, 'the page never calls the clipboard API');

          // Tab・Shift+Tab の一巡に罠が無い。
          await page.fill(DRAFT, '');
          await installTabProbe(page);
          for (const key of ['Tab', 'Shift+Tab']) {
            await buttons.nth(0).focus();
            assert.deepEqual((await walkCycle(page, key, { require: ['insert-example'] })).problems, [], key);
          }
          // 横に長い例でも、ボタンは 24px 以上で、ページが横にはみ出さない（理由の文が出ている状態で測る）。
          await load(irExampleLong);
          await page.waitForFunction((s) => document.querySelectorAll(s).length === 1, INSERT, { timeout: 10000 });
          await buttons.click();
          await reason.waitFor({ state: 'visible', timeout: 10000 });
          const box = await buttons.evaluate((e) => {
            const r = e.getBoundingClientRect();
            return {
              small: r.width < 24 || r.height < 24,
              scroll: e.parentElement.querySelector('pre').scrollWidth > e.parentElement.querySelector('pre').clientWidth,
              page: document.documentElement.scrollWidth > document.documentElement.clientWidth,
            };
          });
          assert.deepEqual(box, { small: false, scroll: true, page: false });
          const s = summarize(rec);
          assert.equal(s.pageErrors, 0, JSON.stringify(s));
          assert.equal(s.csp, 0, JSON.stringify(s));
        } finally {
          await context.close();
        }
      }));
    });
  }
}
