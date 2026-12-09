// 左の成果物の、操作の前と後の切り替えを製品の画面で確かめる試験（#2390。ART-2。docs/testing.md 5.583）。
//
// 判定の範囲: 教材 crates/web/tests/data/product_view_pack を実物の `fandhe-pack compile` で IR にし、4 行ある状態で
// 承認する（1 行が変わり・1 行が消え・1 行が増え・2 行はそのまま）。
// - L1: 印が付くまで切り替えは見えない。承認の後は「後」が出て、「前」で印と指せる行が 0 件・行は承認の前と同じになり、
//   「後」で元に戻る。前後を 2 往復しても、根・入力欄・そのままの行・変わった行の要素が同じまま残る
// - L2: キーボード（Tab・Shift+Tab・Enter・Space）だけで切り替えられ、フォーカスが押したボタンに残り、名前でどちらを見ているかが分かる
// - L6: 切り替えは「送信前」「送信後」の順の 2 つで、見ている側だけが塗り・太字・塗った丸の印になる（#2521）
// - L3: 幅 360px と 1280px で、前後のどちらも横にはみ出さず、24px 未満の操作対象が 0 件
// - L4: 7 種のビューのどれでも、一覧に黒丸が無く、左端がビューの選択・切り替えとそろい、木の入れ子の字下げは残る。
//   名前の位置は前後で動かず、印が消えると印の列の分だけ左へ詰まる（#2426）
// - L5: 深さ 0 の行が「後」にだけあるときも、木の一覧のそのままの行の名前は前後で動かず、一覧の左端はビューの選択とそろう（#2430）
// - 各試験で安全性の計数とページ内エラーが 0 件
// 限界: 「前」の中身と、いつ「後」に戻るかの組み合わせは native の crates/web/tests/left_phase.rs が見る。
// 入力: FANDHE_WEB_TEST_DIR（TEST_HOOKS=1）・FANDHE_PACK_BIN。未設定・不在は失敗にする。
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import {
  launchBrowser, channelFromEnv, packBinFromEnv, withServer, withCspMode, openPage, waitMounted, collectSafety, nonZero, summarize,
  observeNarrow,
} from './harness.mjs';

const PACK = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../crates/web/tests/data/product_view_pack');
const RAW = '[data-testid="raw-trigger"]';
const APPROVE = '[data-testid="approval-btn"][data-decision="approve"]';
const PHASE = '[data-testid="left-phase"]';
const BEFORE = '送信前';
const AFTER = '送信後';
const NOW = '（表示中）';
// 見ている側のボタンの名前。読み上げ用の「（表示中）」は見た目から外した要素なので、名前では空白をはさむ。
const shown = (side) => `${side} ${NOW}`;
const LIST = '#app [data-testid="view-list"]:not([hidden])';
let browser;
let ir;

before(async () => {
  assert.ok(process.env.FANDHE_WEB_TEST_DIR, 'FANDHE_WEB_TEST_DIR is required');
  const r = spawnSync(packBinFromEnv(), ['compile', PACK], { encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 });
  assert.equal(r.status, 0, `compile exit ${r.status}`);
  ir = r.stdout;
  browser = await launchBrowser({ channel: channelFromEnv() });
});

after(async () => {
  if (browser) await browser.close();
});

const engine = (page) => page.evaluate(() => JSON.parse(window.__fandheTest.stateJson()).engine);
const button = (page, name) => page.getByRole('button', { name, exact: true });
// side の側を押し、名前に「（表示中）」が付くまで待つ。
const show = async (page, side) => {
  await button(page, side).click();
  await button(page, shown(side)).waitFor();
};

// 成果物の行と印・指せる行の数。
const rows = (page) => page.evaluate((l) => {
  const list = document.querySelector(l);
  return {
    paths: [...list.querySelectorAll('[data-path]')].map((e) => e.dataset.path).sort(),
    marks: [...list.querySelectorAll('[data-mark]')].map((e) => e.dataset.mark).filter(Boolean).sort(),
    points: list.querySelectorAll('[data-action="ui"]').length,
  };
}, LIST);

// 今の Step に入り直して、印を消す。
const reenter = async (page) => {
  const { current } = await engine(page);
  await page.evaluate(([sel, op]) => {
    const el = document.querySelector(sel);
    el.setAttribute('data-payload', op);
    el.click();
  }, [RAW, JSON.stringify({ control: { go_to: current } })]);
  await page.locator(PHASE).waitFor({ state: 'hidden' });
};

// 承認して 4 行を出し、入り直して印を消してから、もう一度承認する。戻り値は 2 回目の承認の前の行。
async function withMarks({ csp = true, width = 1280, edit = (s) => s }, fn) {
  await withCspMode({ dir: process.env.FANDHE_WEB_TEST_DIR, csp }, (dir) => withServer({ dir, base: '/fandhe-left-phase/' }, async (srv) => {
    const { page, context, rec } = await openPage(browser, { origin: srv.origin, viewport: { width, height: 800 } });
    try {
      await page.goto(srv.url);
      await waitMounted(page);
      const { installCount } = await engine(page);
      assert.equal(await page.evaluate((t) => window.__fandheTest.loadIr(t), edit(ir)), true);
      await page.waitForFunction((n) => JSON.parse(window.__fandheTest.stateJson()).engine.installCount > n, installCount);
      const first = (await engine(page)).current;
      const phase = page.locator(PHASE);
      assert.equal(await phase.isVisible(), false, '印が無い間は見えない');
      await page.click(APPROVE);
      await page.waitForFunction((c) => JSON.parse(window.__fandheTest.stateJson()).engine.current !== c, first);
      await reenter(page);
      if (width < 960) await page.getByRole('tab', { name: /結果/ }).click();
      await page.locator(`${LIST} [data-path]`).first().waitFor();
      const base = await rows(page);
      assert.deepEqual([base.paths.length, base.marks], [4, []]);
      if (width < 960) await page.getByRole('tab', { name: /入力/ }).click();
      await page.click(APPROVE);
      if (width < 960) await page.getByRole('tab', { name: /結果/ }).click();
      await button(page, shown(AFTER)).waitFor();
      await fn(page, base);
      const counts = await collectSafety(page, rec);
      assert.deepEqual(nonZero(counts), [], JSON.stringify(counts));
      assert.equal(summarize(rec).pageErrors, 0);
    } finally {
      await context.close();
    }
  }));
}

for (const csp of [true, false]) {
  test(`L1 前は印の無い元の行だけを出し、後に戻り、行の要素が残る（CSP ${csp ? 'あり' : 'なし'}）`, { timeout: 60000 }, async () => {
    await withMarks({ csp }, async (page, base) => {
      const after = await rows(page);
      assert.deepEqual(after.marks, ['add', 'change', 'remove']);
      assert.ok(after.points > 0, '対照: 後には指せる行がある');
      await page.evaluate((l) => {
        const row = (p) => document.querySelector(`${l} [data-path="${p}"]`).closest('li');
        window.__held = {
          root: () => document.querySelector('#app [data-testid="workshop-root"]'),
          draft: () => document.querySelector('[data-testid="draft-input"]'),
          part: () => document.querySelector('#app [data-testid="part-artifact-view"]'),
          same: () => row('work/plain'),
          changed: () => row('work/deep/leaf/item'),
        };
        window.__refs = Object.fromEntries(Object.entries(window.__held).map(([k, f]) => [k, f()]));
      }, LIST);
      const replaced = () => page.evaluate(() => Object.keys(window.__held).filter((k) => window.__held[k]() !== window.__refs[k]));
      for (let i = 0; i < 2; i += 1) {
        await show(page, BEFORE);
        assert.deepEqual(await rows(page), { paths: base.paths, marks: [], points: 0 });
        assert.deepEqual(await replaced(), []);
        await show(page, AFTER);
        assert.deepEqual(await rows(page), after);
        assert.deepEqual(await replaced(), []);
      }
    });
  });
}

test('L2 キーボードだけで切り替えられ、フォーカスが残る', { timeout: 60000 }, async () => {
  await withMarks({}, async (page) => {
    // 行の最後の操作対象から Tab で「送信前」に届き、もう 1 回の Tab で「送信後」に届く。押した後もフォーカスは押したボタンに残る。
    await page.locator(`${LIST} [data-action="ui"]`).last().focus();
    const focused = () => page.evaluate(() => document.activeElement.textContent);
    await page.keyboard.press('Tab');
    for (const [move, key, side] of [[null, 'Enter', BEFORE], ['Tab', 'Space', AFTER], ['Shift+Tab', 'Enter', BEFORE]]) {
      if (move) await page.keyboard.press(move);
      assert.equal(await focused(), side, `${key} の前`);
      await page.keyboard.press(key);
      await button(page, shown(side)).waitFor();
      assert.equal(await focused(), side + NOW);
    }
  });
});

test('L6 切り替えは前・後の順の 2 つで、見ている側だけが塗り・太字・塗った丸になる', { timeout: 60000 }, async () => {
  await withMarks({}, async (page) => {
    const look = () => page.locator('[data-testid="left-phase-button"]').evaluateAll((bs) => bs.map((b) => {
      const s = getComputedStyle(b);
      return [b.dataset.payload, getComputedStyle(b, '::before').content, s.fontWeight, s.backgroundColor !== 'rgba(0, 0, 0, 0)'];
    }));
    // 印の代替の文字は空（"●" / ""）で、名前には出ない。
    const on = ['"●" / ""', '700', true];
    const off = ['"○" / ""', '400', false];
    assert.deepEqual(await look(), [['before', ...off], ['after', ...on]]);
    await show(page, BEFORE);
    assert.deepEqual(await look(), [['before', ...on], ['after', ...off]]);
  });
});

for (const width of [360, 1280]) {
  test(`L3 幅 ${width}px で前も後も横にはみ出さない`, { timeout: 60000 }, async () => {
    await withMarks({ width }, async (page) => {
      const check = async (side) => {
        const o = await observeNarrow(page, '[data-testid="shell-left"]');
        assert.deepEqual([o.scrollWidth <= o.clientWidth, o.small], [true, []], `${side} ${JSON.stringify(o)}`);
      };
      await check('after');
      await show(page, BEFORE);
      await check('before');
    });
  });
}

// 見えている一覧の、黒丸のある行の数・行の左端・そのままの行の名前の左端。
const layout = (page) => page.evaluate((l) => {
  const list = document.querySelector(l);
  const left = (e) => e.getBoundingClientRect().left;
  const lis = [...list.children];
  const plain = lis.find((li) => li.matches('[data-path="work/plain"]') || li.querySelector('[data-path="work/plain"]'));
  const name = document.createRange();
  name.selectNodeContents(plain.querySelector(':scope > .mk-text ~ *'));
  return {
    bullets: lis.filter((li) => getComputedStyle(li).display === 'list-item' && getComputedStyle(li).listStyleType !== 'none').length,
    rows: lis.map(left),
    name: left(name),
    list: left(list),
    select: left(document.querySelector('[data-testid="view-select"]')),
  };
}, LIST);

test('L4 どのビューも黒丸が無く、左端がビューの選択とそろい、印の列は比べられる間だけ空く', { timeout: 60000 }, async () => {
  await withMarks({}, async (page) => {
    const views = await page.locator('[data-testid="view-select-button"]').evaluateAll((bs) => bs.map((b) => b.dataset.payload));
    assert.equal(views.length, 7);
    const measure = async () => {
      const out = {};
      for (const v of views) {
        await page.click(`[data-testid="view-select-button"][data-payload="${v}"]`);
        await page.waitForSelector(`${LIST}[data-view="${v}"]`);
        out[v] = await layout(page);
        assert.equal(out[v].bullets, 0, `${v}: 黒丸`);
        assert.ok(Math.abs(Math.min(...out[v].rows) - out[v].select) < 1, `${v}: 左端 ${JSON.stringify(out[v])}`);
      }
      assert.ok(Math.max(...out.file_tree.rows) > out.file_tree.select + 10, '入れ子の字下げは残る');
      return out;
    };
    const marked = await measure();
    await show(page, BEFORE);
    const past = await measure();
    await reenter(page);
    const unmarked = await measure();
    // 印が行の中で名前の左に並ぶビューで見る。指せる行の枠と余白（5px）の分は、前後で動く。
    for (const v of ['file_tree', 'document', 'task_tree']) {
      assert.ok(Math.abs(marked[v].name - past[v].name) < 6, `${v}: 前後で名前が動かない`);
      assert.ok(past[v].name - unmarked[v].name > 40, `${v}: 印が無ければ詰まる`);
    }
  });
});

test('L5 深さ 0 の行が後にだけあっても、木の一覧の名前は前後で動かない', { timeout: 60000 }, async () => {
  const edit = (s) => s.replaceAll('"work/new"', '"new"');
  await withMarks({ edit }, async (page) => {
    for (const v of ['file_tree', 'task_tree']) {
      await page.click(`[data-testid="view-select-button"][data-payload="${v}"]`);
      await page.waitForSelector(`${LIST}[data-view="${v}"]`);
      const root = page.locator(`${LIST} > .d0`);
      assert.equal(await root.count(), 1, `${v}: 対照: 後には深さ 0 の行がある`);
      const marked = await layout(page);
      await show(page, BEFORE);
      assert.equal(await root.count(), 0, `${v}: 対照: 前には無い`);
      const past = await layout(page);
      // 指せる行の枠と余白（5px）の分は、前後で動く（L4 と同じ）。
      assert.ok(Math.abs(marked.name - past.name) < 6, `${v}: ${marked.name} → ${past.name}`);
      for (const l of [marked, past]) assert.ok(Math.abs(l.list - l.select) < 1, `${v}: 一覧の左端`);
      await show(page, AFTER);
    }
  });
});
