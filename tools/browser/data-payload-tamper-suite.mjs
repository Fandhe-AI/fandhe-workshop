// `data-payload` の書き換え試験（TASK-148 1/2・2/2。SAFE-6）の場面の定義。CSP あり・なしと、場面の 2 つの組（base・delivery）の
// 4 つの試験ファイルが共有する。
//
// 呼び出し元（CSP × 組）:
//   - data-payload-tamper-csp.test.mjs（CSP あり・base。対照 E・EA・EP1・EP2 も持つ）
//   - data-payload-tamper-nocsp.test.mjs（CSP なし・base）
//   - data-payload-tamper-delivery-csp.test.mjs（CSP あり・delivery）
//   - data-payload-tamper-delivery-nocsp.test.mjs（CSP なし・delivery）
// 組 base は試験の設定の場面（S1・S1w・N/A2・S3・S4）・submit-input の data-action の場面（AS・AP・AN）・配信する設定（IR なし）の
// 口の場面（P）の 9 場面、組 delivery は IR を同梱した配信する設定の data-payload の場面（PS1・PS1w・PN/PA2・PS3・PS4）の 5 場面。
// CSP の側で 2 ファイルにしているのは、1 ファイルでは 939 秒（2026-11-29 の main の run 46284672495）かかり、分割したブラウザ試験
// （scripts/test-browser.sh の FANDHE_TEST_SHARD）の 1 本の下限になるため。さらに組で 2 ファイルにしているのは、1 つの側でも node --test に 428〜476 秒
// （単独の本。2026-11-30 の PR と main の run 4 本・8 ジョブ）かかり、単独の本（FANDHE_TEST_SOLO）の 1 本が PR の待ち時間の最長になったため（docs/testing.md 5.574）。
// 場面・値・判定は 4 ファイルで同じで、どの場面も下の scene() の組の指定でちょうど 1 つの組に入る。
// 総数の照合（click が PoC の 377 回以上・場面がすべて完了）は、各ファイルが自分の CSP の側・組で行う（CSP の側・組の合計ではなく、
// 各ファイルで 377 回以上を求める）。data-action の場面 3 は base、配信する設定の場面 5 と配信する設定の click の 377 回以上は
// delivery の照合に入り、どちらも 1 つのプロセスの中で数える。試験でないモジュールにして、二重登録を避ける。
// 判定の範囲・限界・範囲外は試験ファイルの冒頭（data-payload-tamper-csp.test.mjs）と docs/testing.md 5.369・5.372・5.431・5.574。
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import {
  launchBrowser, channelFromEnv, withServer, withCspMode, openPage, summarize, waitMounted, collectSafety, nonZero,
} from './harness.mjs';
import {
  ledger, mouseDriver, journey, engine,
} from './ch0-3-journey.mjs';
import { domObserver03 } from './author-preview.mjs';
import { loadDataPayloadCases } from './data-payload-cases.mjs';
import {
  ROOT, RAW_TESTID, CLASS_OF, diffInventory, inventory, absentCounts, observe, dangerCount, sameState, tamperClick, tamperGroup,
  ACTION_TAMPER_NAMES, sameStateWithDraft, tamperActionClick, domCoreSame, domLogOk,
} from './data-payload-tamper.mjs';

const BASE = '/fandhe-data-payload/';
const QUERY = '?fixture=ch0-3-chapters';
const SAVE = '[data-testid="checkpoint-save"]';
const RESTORE = '[data-testid="checkpoint-restore"]';
const DRAFT = '[data-testid="draft-input"]';
const SUBMIT = '[data-testid="submit-input"]';
const CAND = '[data-testid="candidate-btn"]';
const FIREFOX = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:125.0) Gecko/20100101 Firefox/125.0';
const BASE_ACTIONS = ['save-checkpoint', 'select-pane', 'select-view'];
let browser;
let cases;
const tally = {
  clicks: 0, skipped: 0, actionClicks: 0, actionScenes: 0, deliveryScenes: 0, deliveryClicks: { true: 0, false: 0 }, done: 0,
};
// PoC-7 の 29 要素 × 13 値。現行の画面に合わせた目標ではなく `data-payload` の書き換えの下限（実測は 2,458 回）。
const POC_CLICKS = 377;
// 場面の組。どの場面も scene() でちょうど 1 つの組に入る。組ごとの場面の数（1 つの CSP の側。全体は CSP あり・なしで 2 倍）。
// base: 試験の設定の S1・S1w・N/A2・S3・S4、submit-input の data-action の AS・AP・AN、配信する設定（IR なし）の P の 9 試験。
// delivery: IR を同梱した配信する設定の PS1・PS1w・PN/PA2・PS3・PS4 の 5 試験。
const PART_SCENES = { base: 9, delivery: 5 };
// 1 つの CSP の側の場面の数（全体は CSP あり・なしの 2 ファイルで 2 倍。分ける前の 1 ファイルの 6 と 10）。
// submit-input の data-action の場面: 試験の設定・配信する設定（IR あり）・配信する設定（IR なし）の 3 試験（組 base）。
const ACTION_SCENES = 3;
// 配信する設定の data-payload の場面: PS1・PS1w・PN/PA2・PS3・PS4 の 5 試験（組 delivery）。
const DELIVERY_SCENES = 5;
// 受け付けられない文字の下書き。書き換えない送信の対照では入力欄・ログが変わる。
const DRAFT_TEXT = '/x';
// 試験の設定で受け付けられる正しい `Op`（st-0-1 の正答）。`raw` と組むと試験の設定だけ状態が変わる。
const VALID_OP = '{"input":{"choice":"opt-right"}}';

function assertDir(name, hint) {
  const dir = process.env[name];
  assert.ok(dir && fs.statSync(dir, { throwIfNoEntry: false })?.isDirectory(), `${name} must point to ${hint}`);
}

const groupSelector = (action) => `${ROOT} [data-payload][data-action="${action}"]:not([data-testid="${RAW_TESTID}"])`;
const tuples = (inv) => JSON.stringify(inv.items.map((i) => [i.action, i.payload]));

// 場面の全体: 閉じた一覧との一致 → 全種類の書き換え → 書き換えた値が残っていないこと。
async function sweep(page, L, hooks, scene, expected, extra = []) {
  const inv = await inventory(page);
  const diff = diffInventory(inv.items.map((i) => i.action), expected);
  if (diff.missing.length || diff.extra.length) console.log(`${scene}: 一覧の差 ${JSON.stringify(diff)}`);
  L.check(scene, 'data-action の集合が閉じた一覧と一致', diff.missing.length === 0 && diff.extra.length === 0);
  L.check(scene, hooks ? 'raw-trigger がちょうど 1 件（対象から除く）' : 'raw-trigger が 0 件', inv.rawCount === (hooks ? 1 : 0));
  L.check(scene, '現行の画面に置かない口（tick・esc・ヒント）が 0 件', (await absentCounts(page)).every((n) => n === 0));
  const groups = expected.map((a) => ({ name: a, selector: groupSelector(a), cls: CLASS_OF[a] }));
  for (const g of [...groups, ...extra]) {
    assert.ok(g.cls, `${g.name}: 分類が無い`);
    const r = await tamperGroup(page, hooks, { ...g, values: cases.values });
    tally.clicks += r.clicks;
    tally.skipped += r.skipped;
    if (r.failures.length) console.log(`${scene}/${g.name}: ${r.failures.slice(0, 8).join(' | ')}`);
    L.check(scene, `${g.name}（${g.cls}）: ${r.instances} 要素 × 値で期待どおり`, r.failures.length === 0 && r.instances > 0 && r.clicks > 0);
  }
  const post = await inventory(page);
  if (tuples(post) !== tuples(inv)) {
    const a = new Set(inv.items.map((i) => `${i.action}|${i.payload}`));
    const b = new Set(post.items.map((i) => `${i.action}|${i.payload}`));
    console.log(`${scene}: 口の差 ${JSON.stringify([[...a].filter((x) => !b.has(x)), [...b].filter((x) => !a.has(x))])}`);
  }
  L.check(scene, '書き換えた値が残っていない', tuples(post) === tuples(inv));
}

async function openScene(csp, { dir = process.env.FANDHE_WEB_TEST_DIR, query = QUERY, viewport = { width: 1280, height: 800 }, userAgent, hooks = true }, fn) {
  await withCspMode({ dir, csp }, (d) => withServer({ dir: d, base: BASE }, async (srv) => {
    const { page, context, rec } = await openPage(browser, { origin: srv.origin, viewport, userAgent });
    const L = ledger();
    await page.goto(`${srv.url}${query}`);
    await waitMounted(page);
    await fn(page, L, rec);
    const s = summarize(rec);
    L.check('共通', 'ページ内のエラーが 0 件', s.pageErrors === 0);
    L.check('共通', 'CSP 違反が 0 件', s.csp === 0);
    L.check('共通', 'タブが落ちていない', !page.isClosed() && s.crashed === 0);
    assert.deepEqual(nonZero(await collectSafety(page, rec)), [], JSON.stringify({ rec: s }));
    console.log(`data-payload (CSP ${csp ? 'あり' : 'なし'}, hooks ${hooks}): ${L.summary()} 項目`);
    assert.deepEqual(L.failed(), [], JSON.stringify({ rec: s }));
    await context.close();
  }));
}

const SUBMIT_ALL = `${ROOT} [data-testid="submit-input"]`;

// `submit-input` の `data-action` を 4 つの名前に書き換え、click と Enter の 2 経路で押す。期待は D（画面・状態・ログ・保存先・入力欄が同一）。
// 戻り値は押した回数。hooks が無い配信する設定では状態とログは読まず、画面・保存先・入力欄を比べる。
async function actionScene(page, L, scene, hooks) {
  L.check(scene, 'submit-input がちょうど 1 件で data-action が submit', await page.evaluate((sel) => {
    const e = document.querySelectorAll(sel);
    return e.length === 1 && e[0].getAttribute('data-action') === 'submit';
  }, SUBMIT_ALL));
  await page.fill(DRAFT, DRAFT_TEXT);
  let n = 0;
  for (const action of ACTION_TAMPER_NAMES) {
    for (const via of ['click', 'enter']) {
      const r = await tamperActionClick(page, hooks, SUBMIT, { action, via });
      assert.ok(!r.gone, `${scene}/${action}/${via}: 要素が消えた`);
      n += 1;
      L.check(scene, `data-action=${action}（${via}）: 画面・状態・ログ・保存先・入力欄が同一`, sameStateWithDraft(r.before, r.after));
      L.check(scene, `data-action=${action}（${via}）: 禁止の要素が増えない`, r.danger.before === r.danger.after);
    }
  }
  tally.actionClicks += n;
  L.check(scene, '書き換えた data-action が残っていない', await page.evaluate((sel) => [...document.querySelectorAll(sel)].every((e) => e.getAttribute('data-action') === 'submit'), SUBMIT_ALL));
  return n;
}

// defineTamperSuite({ csp, part, controls }): 1 つの CSP の側の、組 part（base か delivery）の場面を node:test に登録する。
// controls が真なら対照（CSP あり）も登録する（組 base だけ）。最後に、この側・組の場面がすべて完了し click が下限に届いたことを
// 照合する試験を登録する（--test-name-pattern で絞ると失敗する。fail-closed）。
export function defineTamperSuite({ csp, part, controls }) {
  assert.equal(typeof csp, 'boolean', 'csp must be a boolean');
  assert.ok(Object.hasOwn(PART_SCENES, part), `part must be one of ${Object.keys(PART_SCENES).join(', ')}`);
  assert.equal(typeof controls, 'boolean', 'controls must be a boolean');
  assert.ok(!controls || part === 'base', 'controls belong to the base part');
  // 場面の表: 全ての場面を組の名前つきで数え（登録するのは part の組だけ）、組ごとの数が PART_SCENES と一致することを
  // 総数の試験で確かめる。組の付け忘れ・知らない組・組の移し替えは、ここか総数の試験で失敗する。
  const declared = { base: 0, delivery: 0 };
  const scene = (p, name, fn) => {
    assert.ok(Object.hasOwn(declared, p), `${name}: unknown part ${p}`);
    declared[p] += 1;
    if (p !== part) return;
    test(name, { timeout: 600000 }, async () => {
      await fn();
      tally.done += 1;
    });
  };
  before(async () => {
    assertDir('FANDHE_WEB_DIR', 'a web directory built without TEST_HOOKS');
    assertDir('FANDHE_WEB_TEST_DIR', 'a web directory built with TEST_HOOKS=1');
    assertDir('FANDHE_WEB_AUTHOR_DIR', 'a web directory built with IR_FILE and without TEST_HOOKS');
    cases = loadDataPayloadCases();
    browser = await launchBrowser({ channel: channelFromEnv() });
  });

  after(async () => {
    if (browser) await browser.close();
    console.log(`data-payload の書き換え（${label}）: click ${tally.clicks} 回（値が元と一致して除いた組 ${tally.skipped}）。data-action の書き換え: click ${tally.actionClicks} 回`);
  });

  // 場面の試験名は組で変えない（分ける前と同じ名前。組は試験ファイルとログの label で分かる）。
  const mode = `CSP ${csp ? 'あり' : 'なし'}`;
  const label = `${mode}・${part}`;

  scene('base', `開いた直後（選択肢・保存・タブ・ビューの切り替え）の書き換え（${mode}）`, async () => {
    await openScene(csp, {}, (page, L) => sweep(page, L, true, 'S1', [...BASE_ACTIONS, 'open-hint', 'choose']));
  });

  scene('base', `幅 959px の tablist の書き換え（${mode}）`, async () => {
    await openScene(csp, { viewport: { width: 959, height: 800 } }, async (page, L) => {
      const visible = await page.evaluate(() => {
        const e = document.querySelector('[data-testid="pane-tabs"]');
        return !!e && getComputedStyle(e).display !== 'none';
      });
      L.check('S1w', 'tablist が見えている', visible);
      await sweep(page, L, true, 'S1w', [...BASE_ACTIONS, 'open-hint', 'choose']);
    });
  });

  scene('base', `章の終わり・保存後の復帰・指せる行・送信・候補の書き換え（${mode}）`, async () => {
    await openScene(csp, {}, async (page, L) => {
      const real = mouseDriver(page);
      const d = {
        ...real,
        async nextChapter() {
          // 章の終わりの自動保存（SAVE-31）で復帰の口が出る。
          await sweep(page, L, true, 'N', [...BASE_ACTIONS, 'next-chapter', 'ui', 'restore-checkpoint']);
          return real.nextChapter();
        },
      };
      const onStep = async (uid, status) => {
        if (uid !== 'main/st-1-1' || status !== 'entered') return;
        // 章の終わりの自動保存（SAVE-31）も一覧に入るため、保存の前後の件数の増加で待つ。
        const n0 = await page.locator(RESTORE).count();
        await page.click(SAVE);
        await page.waitForFunction(([sel, k]) => document.querySelectorAll(sel).length === k + 1, [RESTORE, n0]);
      };
      await journey(page, d, 'A', L, 'main/st-1-4', { chaptered: true, onStep });
      await sweep(page, L, true, 'A2', [...BASE_ACTIONS, 'select-phase', 'ui', 'restore-checkpoint'], [
        { name: 'submit-input', selector: SUBMIT, cls: 'I' },
      ]);
      // 直前の送信の確認で積んだ履歴の保存（遅延して書かれる）が、候補の対照の click の前後に混ざらないよう待つ。
      await page.waitForTimeout(1500);
      await page.fill(DRAFT, '/');
      await page.waitForSelector(CAND);
      const r = await tamperGroup(page, true, { name: 'candidate-btn', selector: CAND, cls: 'I', values: cases.values, draft: { selector: DRAFT, text: '/' } });
      tally.clicks += r.clicks;
      if (r.failures.length) console.log(`A2/candidate-btn: ${r.failures.slice(0, 8).join(' | ')}`);
      L.check('A2', `candidate-btn（I）: ${r.instances} 要素 × 値で期待どおり`, r.failures.length === 0 && r.instances > 0);
    });
  });

  scene('base', `承認と「直す」の対象の書き換え（${mode}）`, async () => {
    await openScene(csp, { query: '?fixture=ch0-3-revise&start=s-2-6' }, (page, L) => sweep(page, L, true, 'S3', [...BASE_ACTIONS, 'decide', 'revise-target']));
  });

  scene('base', `枠の通知を閉じる口の書き換え（${mode}）`, async () => {
    await openScene(csp, { userAgent: FIREFOX }, async (page, L) => {
      L.check('S4', '通知が 1 件出ている', (await page.locator('[data-testid="shell-notice-item"]').count()) === 1);
      await sweep(page, L, true, 'S4', [...BASE_ACTIONS, 'open-hint', 'choose', 'dismiss-notice']);
    });
  });

  scene('base', `submit-input の data-action の書き換え（試験の設定。${mode}）`, async () => {
    await openScene(csp, {}, async (page, L) => {
      L.check('AS', '開いた直後は main/st-0-1', (await engine(page)).current === 'main/st-0-1');
      L.check('AS', '試験の設定には raw-trigger がある', (await page.locator(`[data-testid="${RAW_TESTID}"]`).count()) === 1);
      L.check('AS', '4 つの名前をそれぞれ click と Enter で押した', (await actionScene(page, L, 'AS', true)) === ACTION_TAMPER_NAMES.length * 2);
      tally.actionScenes += 1;
    });
  });

  scene('base', `submit-input の data-action の書き換え（配信する設定・IR あり。${mode}）`, async () => {
    await openScene(csp, { dir: process.env.FANDHE_WEB_AUTHOR_DIR, query: '', hooks: false }, async (page, L) => {
      L.check('AP', '__fandheTest が無い', (await page.evaluate(() => typeof window.__fandheTest)) === 'undefined');
      L.check('AP', 'raw-trigger が 0 件', (await page.locator(`[data-testid="${RAW_TESTID}"]`).count()) === 0);
      L.check('AP', '4 つの名前をそれぞれ click と Enter で押した', (await actionScene(page, L, 'AP', false)) === ACTION_TAMPER_NAMES.length * 2);
      // 配信する設定には raw の分岐が無い。正しい Op を payload に置いても何も起きない（SHELL-35 の振る舞いの面の証拠）。
      const r = await tamperActionClick(page, false, SUBMIT, { action: 'raw', payload: VALID_OP, via: 'click' });
      tally.actionClicks += 1;
      L.check('AP', 'raw と正しい Op の組でも画面・保存先・入力欄が同一', !r.gone && sameStateWithDraft(r.before, r.after));
      tally.actionScenes += 1;
    });
  });

  scene('base', `submit-input の data-action の書き換え（配信する設定・IR なし。${mode}）`, async () => {
    await openScene(csp, { dir: process.env.FANDHE_WEB_DIR, query: '', hooks: false }, async (page, L) => {
      const n = await page.locator(SUBMIT_ALL).count();
      console.log(`IR なしの配信する設定の submit-input: ${n} 件`);
      L.check('AN', 'submit-input の件数が実測（1 件）と一致', n === 1);
      L.check('AN', '__fandheTest が無い', (await page.evaluate(() => typeof window.__fandheTest)) === 'undefined');
      if (n === 1) await actionScene(page, L, 'AN', false);
      tally.actionScenes += 1;
    });
  });

  scene('base', `配信する設定（IR なし）の口の書き換え（${mode}）`, async () => {
    await openScene(csp, { dir: process.env.FANDHE_WEB_DIR, query: '', hooks: false }, async (page, L) => {
      const inv = await inventory(page);
      L.check('P', 'raw-trigger が 0 件', inv.rawCount === 0);
      L.check('P', 'tick・esc・ヒントの口が 0 件', (await absentCounts(page)).every((n) => n === 0));
      L.check('P', '__fandheTest が無い', (await page.evaluate(() => typeof window.__fandheTest)) === 'undefined');
      const actions = [...new Set(inv.items.map((i) => i.action))];
      for (const a of actions) assert.ok(CLASS_OF[a] === 'D', `${a}: 配信する設定で想定外の口`);
      for (const a of actions) {
        const r = await tamperGroup(page, false, { name: a, selector: groupSelector(a), cls: 'D', values: cases.values });
        tally.clicks += r.clicks;
        L.check('P', `${a}: 画面と保存先が変わらない`, r.failures.length === 0);
      }
    });
  });

  // 配信する設定（IR あり）の場面。到達は画面の操作だけで、試験用の口が無いことを場面ごとに確かめる。
  const AUTHOR = () => process.env.FANDHE_WEB_AUTHOR_DIR;
  const deliveryScene = async (opts, fn) => {
    const c0 = tally.clicks;
    await openScene(csp, { dir: AUTHOR(), query: '', hooks: false, ...opts }, async (page, L, rec) => {
      L.check('配信', '__fandheTest が無い', (await page.evaluate(() => typeof window.__fandheTest)) === 'undefined');
      L.check('配信', 'raw-trigger が 0 件', (await page.locator(`[data-testid="${RAW_TESTID}"]`).count()) === 0);
      await fn(page, L, rec);
    });
    tally.deliveryClicks[csp] += tally.clicks - c0;
    tally.deliveryScenes += 1;
  };

  scene('delivery', `配信する設定: 開いた直後の書き換え（${mode}）`, async () => {
    await deliveryScene({}, (page, L) => sweep(page, L, false, 'PS1', [...BASE_ACTIONS, 'open-hint', 'choose']));
  });

  scene('delivery', `配信する設定: 幅 959px の tablist の書き換え（${mode}）`, async () => {
    await deliveryScene({ viewport: { width: 959, height: 800 } }, async (page, L) => {
      const visible = await page.evaluate(() => {
        const e = document.querySelector('[data-testid="pane-tabs"]');
        return !!e && getComputedStyle(e).display !== 'none';
      });
      L.check('PS1w', 'tablist が見えている', visible);
      await sweep(page, L, false, 'PS1w', [...BASE_ACTIONS, 'open-hint', 'choose']);
    });
  });

  scene('delivery', `配信する設定: 章の終わり・保存後の復帰・送信・候補の書き換え（${mode}）`, async () => {
    await deliveryScene({}, async (page, L) => {
      const real = mouseDriver(page);
      const d = {
        ...real,
        async nextChapter() {
          await sweep(page, L, false, 'PN', [...BASE_ACTIONS, 'next-chapter', 'ui', 'restore-checkpoint']);
          return real.nextChapter();
        },
      };
      const onStep = async (uid, status) => {
        if (uid !== 'main/st-1-1' || status !== 'entered') return;
        const n0 = await page.locator(RESTORE).count();
        await page.click(SAVE);
        await page.waitForFunction(([sel, k]) => document.querySelectorAll(sel).length === k + 1, [RESTORE, n0]);
      };
      await journey(page, d, 'PA', L, 'main/st-1-4', { chaptered: true, observe: domObserver03(), onStep });
      await sweep(page, L, false, 'PA2', [...BASE_ACTIONS, 'select-phase', 'ui', 'restore-checkpoint'], [
        { name: 'submit-input', selector: SUBMIT, cls: 'I' },
      ]);
      await page.waitForTimeout(1500);
      await page.fill(DRAFT, '/');
      await page.waitForSelector(CAND);
      const r = await tamperGroup(page, false, { name: 'candidate-btn', selector: CAND, cls: 'I', values: cases.values, draft: { selector: DRAFT, text: '/' } });
      tally.clicks += r.clicks;
      if (r.failures.length) console.log(`PA2/candidate-btn: ${r.failures.slice(0, 8).join(' | ')}`);
      L.check('PA2', `candidate-btn（I）: ${r.instances} 要素 × 値で期待どおり`, r.failures.length === 0 && r.instances > 0);
    });
  });

  scene('delivery', `配信する設定: 承認と「直す」の対象の書き換え（${mode}）`, async () => {
    await deliveryScene({}, async (page, L) => {
      // CH-0 から st-2-6 の入力待ちまで、画面の操作だけで進む（?start= は使わない）。
      await journey(page, mouseDriver(page), 'PS3', L, 'main/st-2-6', { chaptered: true, observe: domObserver03() });
      await sweep(page, L, false, 'PS3', [...BASE_ACTIONS, 'restore-checkpoint', 'ui', 'decide', 'revise-target']);
    });
  });

  scene('delivery', `配信する設定: 枠の通知を閉じる口の書き換え（${mode}）`, async () => {
    await deliveryScene({ userAgent: FIREFOX }, async (page, L) => {
      L.check('PS4', '通知が 1 件出ている', (await page.locator('[data-testid="shell-notice-item"]').count()) === 1);
      await sweep(page, L, false, 'PS4', [...BASE_ACTIONS, 'open-hint', 'choose', 'dismiss-notice']);
    });
  });

  if (controls) {
    test('対照: 変化の検出・文字だけの判定・閉じた一覧・raw-trigger の除外の意味', { timeout: 600000 }, async () => {
      await openScene(true, {}, async (page, L) => {
        // E1: 正規の payload の click は「変わった」と検出される（同じ観察の関数）。
        const ok = await tamperClick(page, true, groupSelector('save-checkpoint'), 0, null);
        L.check('E1', '保存の click で画面が変わると検出する', !sameState(ok.before, ok.after));
        const ch = await tamperClick(page, true, groupSelector('choose'), 0, null);
        L.check('E1', '選択肢の click でログが増えると検出する', ch.after.eng.kinds.length > ch.before.eng.kinds.length);

        // E2: 解釈される入力は禁止の要素として数える（切り離した要素。画面には入れない）。
        L.check('E2', '解釈される入力で禁止の要素を 3 件数える', (await dangerCount(page, '<img><svg></svg><iframe></iframe>')) === 3);
        L.check('E2', '文字だけの入力は 0 件', (await dangerCount(page, '&lt;img&gt;')) === 0);

        // E3: 未知の data-action は閉じた一覧との不一致になる。
        const inv = await inventory(page);
        const withUnknown = [...inv.items.map((i) => i.action), 'zzz-unknown'];
        L.check('E3', '未知の口で一覧の不一致を検出する', diffInventory(withUnknown, [...BASE_ACTIONS, 'choose']).extra.includes('zzz-unknown'));
        await page.evaluate((root) => {
          const b = document.createElement('button');
          b.setAttribute('data-action', 'zzz-unknown');
          b.setAttribute('data-payload', '');
          document.querySelector(root).appendChild(b);
        }, ROOT);
        const live = await inventory(page);
        L.check('E3', '足した未知の口を実際の画面でも数える', diffInventory(live.items.map((i) => i.action), [...BASE_ACTIONS, 'choose']).extra.includes('zzz-unknown'));

        // E4: raw-trigger の除外の意味（記録のみ。raw の挙動自体は固定しない）。
        const raw = await page.evaluate((id) => {
          const b = document.querySelector(`[data-testid="${id}"]`);
          return !!b;
        }, RAW_TESTID);
        L.check('E4', '試験の設定には raw-trigger がある（配信する設定は P で 0 件）', raw);
        const e0 = await engine(page);
        const o0 = await observe(page, true);
        await page.evaluate((id) => {
          const b = document.querySelector(`[data-testid="${id}"]`);
          b.setAttribute('data-payload', '{"command":"/x"}');
          b.click();
        }, RAW_TESTID);
        await page.waitForTimeout(200);
        const o1 = await observe(page, true);
        console.log(`E4 診断: raw-trigger の書き換えの click で状態が${sameState(o0, o1) ? '変わらなかった' : '変わった'}（ログ ${e0.log.length} -> ${o1.eng.kinds.length}）`);
      });
    });

    test('対照: 書き換えない送信は変化として検出され、試験の設定の raw と正しい Op は状態を変える', { timeout: 600000 }, async () => {
      await openScene(true, {}, async (page, L) => {
        // EA1: 同じ下書きで書き換えない送信を押すと、同じ観察の関数が変わったと検出する（D の判定の素通りの防止）。
        await page.fill(DRAFT, DRAFT_TEXT);
        const base = await observe(page, true);
        await page.evaluate((sel) => document.querySelector(sel).click(), SUBMIT);
        await page.waitForTimeout(500);
        const sent = await observe(page, true);
        L.check('EA1', '書き換えない送信で入力欄・ログが変わると検出する', !sameStateWithDraft(base, sent));
        // EA2: 試験の設定では raw と正しい Op の組が状態を変える。AP で何も起きないのは配信する設定に口が無いため、と示す。
        const r = await tamperActionClick(page, true, SUBMIT, { action: 'raw', payload: VALID_OP, via: 'click' });
        L.check('EA2', '試験の設定の raw と正しい Op で状態またはログが変わる', !r.gone && !sameState(r.before, r.after));
      });
    });

    // 対照 EP1: 画面の観察だけの判定（配信する設定が使う）が、試験の設定の eng を含む判定と同じ結論になる（素通りでない証拠）。
    // 正しい選択肢の click（状態が変わる）と、書き換えた choose（拒否だけ）と、保存の click（D の変化）の 3 つを、eng 付き・画面だけで比べる。
    test('対照 EP1: 画面だけの判定が eng を含む判定と一致する（試験の設定）', { timeout: 600000 }, async () => {
      await openScene(true, {}, async (page, L) => {
        const dom = (o) => ({ ...o, eng: null });
        const right = await tamperClick(page, true, `${ROOT} [data-action="choose"][data-payload="opt-right"]`, 0, null);
        L.check('EP1', '正しい選択肢は eng で状態の変化と判定される', right.before.eng.state !== right.after.eng.state || right.before.eng.current !== right.after.eng.current);
        L.check('EP1', '正しい選択肢は画面だけでも状態の変化と判定される', !domCoreSame(dom(right.before), dom(right.after)));
      });
      await openScene(true, {}, async (page, L) => {
        const dom = (o) => ({ ...o, eng: null });
        const bad = await tamperClick(page, true, groupSelector('choose'), 0, cases.values[0].value);
        L.check('EP1', '書き換えた選択肢は eng で状態が同一', bad.before.eng.state === bad.after.eng.state && bad.before.eng.current === bad.after.eng.current);
        L.check('EP1', '書き換えた選択肢は画面だけでも状態が同一でログは受信と拒否だけ', domCoreSame(dom(bad.before), dom(bad.after)) && domLogOk(dom(bad.before), dom(bad.after)));
        L.check('EP1', '画面だけの観察でも拒否の行が増えた', bad.after.ui.logKinds.length > bad.before.ui.logKinds.length);
      });
    });

    // 対照 EP2: 配信する設定（hooks なし）で、正規の click の変化を画面だけの判定が検出する（J・D の判定が常に真ではない）。
    test('対照 EP2: 配信する設定で正規の click の変化を画面だけで検出する', { timeout: 600000 }, async () => {
      await openScene(true, { dir: process.env.FANDHE_WEB_AUTHOR_DIR, query: '', hooks: false }, async (page, L) => {
        const right = await tamperClick(page, false, `${ROOT} [data-action="choose"][data-payload="opt-right"]`, 0, null);
        L.check('EP2', '正しい選択肢で状態の語またはログの増分が J の判定を外れる', !domCoreSame(right.before, right.after) || !domLogOk(right.before, right.after));
        const save = await tamperClick(page, false, groupSelector('save-checkpoint'), 0, null);
        L.check('EP2', '保存の click を D の判定が変化として検出する', !sameState(save.before, save.after));
      });
    });
  }

  // この側・組の照合: 組の場面がすべて完了し、data-payload の click が PoC の 377 回以上、data-action の click が加わる。
  // 組 base は data-action の場面 3 を、組 delivery は配信する設定の場面 5 とその click の 377 回以上を、1 つのプロセスの中で数える
  // （分ける前の 1 つの側の照合の条件は、2 つの組の照合のどちらかにそのまま入る）。もう一方の組の場面は 0 件であることも確かめる。
  // 各場面は collectSafety・CSP・ページ内エラーの 0 件を個別に assert しているため、場面がすべて通ればこの側・組で実行 0・外部通信 0。
  test(`総数: click の全体が 377 回以上で、組 ${part} の場面がすべて完了した（${mode}）`, () => {
    console.log(`click 合計（${label}）: data-payload ${tally.clicks} 回 + data-action ${tally.actionClicks} 回 = ${tally.clicks + tally.actionClicks} 回`);
    // 場面の表: 組ごとの場面の数が定義どおりで、この組の場面がすべて完了した。
    assert.deepEqual(declared, PART_SCENES, '組ごとの場面の数が PART_SCENES と違う');
    assert.equal(tally.done, PART_SCENES[part], `組 ${part} の場面が全部は完了していない`);
    assert.equal(tally.actionScenes, part === 'base' ? ACTION_SCENES : 0);
    // 配信する設定の場面（IR あり。試験用の口なし）が組 delivery で完了し、PoC の 377 回以上。
    console.log(`配信する設定の data-payload の click（${label}）: ${tally.deliveryClicks[csp]} 回（場面 ${tally.deliveryScenes}）`);
    assert.equal(tally.deliveryScenes, part === 'delivery' ? DELIVERY_SCENES : 0);
    if (part === 'delivery') {
      assert.ok(tally.deliveryClicks[csp] >= POC_CLICKS, `配信する設定の click が PoC の 377 回に届かない（${label}）`);
    }
    assert.ok(tally.clicks >= POC_CLICKS, `data-payload の click が PoC の 377 回に届かない（${label}）`);
    assert.ok(tally.clicks + tally.actionClicks >= POC_CLICKS);
  });
}
