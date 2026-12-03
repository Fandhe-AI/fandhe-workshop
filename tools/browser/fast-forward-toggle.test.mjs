// 早送りの入・切の切り替えと状態の文字の試験（SHELL-24・SHELL-27。TASK-540 1/2。docs/testing.md 5.526）。
//
// 試験の設定（TEST_HOOKS=1）の既定の教材で、見えない `raw-trigger` から `/make-note`（進行 5 件）を送り、早送りの切り替えを
// 実際のボタンの click・キーだけで押す。native の同一性・区切りの間の停止は crates/web/tests/fast_forward_host.rs の担当である。
// 切り替えは処理中だけ見える。処理中の操作は場面 A・B・E・C4 が本物の click・キーで確かめ、ほかの場面は、送る前に入・切を
// 決めておく前提づくりとして、隠れているボタンの `click()` を DOM から呼ぶ（`clickRaw`。受講者の操作ではない）。
//   場面 A  待機中は区画が見えない。処理中は「早送り: 切」（data-fast-forward=off）が見え、区画は shell-right の中・停止ボタンの直後・状態表示（run-status）の前
//   場面 B  処理中（動きを抑える設定で、進行 40 件）に click と Enter・Space で入・切が替わり、ボタンの要素が同じノードのまま・押した後もフォーカスがボタンに残り、読み込み直していない
//   場面 C  入で `/make-note` を送ると「早送り中」が出て消え、送ってから待機中に戻るまで 1000ms 未満（通常の速さは 5 × 300ms）
//   場面 D  入と切で、最後の状態（ログを除く）・進行の記録・書き出しの ops と snapshot が一致する（SHELL-27）
//   場面 E  処理中に切→入にすると残りがすぐ終わり、ignored が増えない（予約済みのタイマーは捨てる）
//   場面 G  通常の速さに固定した Step（SHELL-26。`normal_speed`）に入のまま入ると、ボタン 0・文言 1・「早送り中」0 で 1 件ずつ 300ms で進む
//   場面 H  入のまま固定の Step に入ると、フォーカスは右の主操作に移り（TASK-457）、処理中の Esc で止まる
//   場面 F  配信する設定（IR を同梱した写し）でも A・B が動き、試験用の口が無い
//   場面 I  試験の設定で、設定なしは切で開き、入にしても保存先が変わらず読み込み直すと切。`pack.fast_forward: true` の IR に差し替えると入（SHELL-25・SESS-3）
//   場面 J  配信する設定で、設定あり・なしの IR を同梱して開くとそれぞれ入・切で、切り替えても保存先が変わらず、読み込み直すと初期値に戻る
//   C1〜C9  動きを抑える設定（`reduce`）との組み合わせ（SHELL-29。#1049）。組み合わせ・観察の数え方・判定しないことは
//           docs/testing.md 5.564 だけに書き、ここは指すだけにする。観察の数え方（5.564 の「観察」1〜5）は OBSERVE と PROBES
//   共通    ページ内のエラー・CSP 違反が 0 件。試験の設定では安全性の計数（通信を含む）も 0 件（書き出しの場面 D を除く）
// 「早送り中」は数 ms しか出ないため、ポーリングではなく MutationObserver で出現を記録する。
// 入力: FANDHE_WEB_TEST_DIR（TEST_HOOKS=1）・FANDHE_WEB_DIR（配信する設定）。どちらも未設定・不在は skip にせず失敗にする。
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import {
  launchBrowser, channelFromEnv, withServer, withCspMode, openPage, summarize, waitMounted, collectSafety, nonZero,
  longRunIrText, startRun,
} from './harness.mjs';
import { withDeliveryCopy } from './ch4-9-journey.mjs';
import { exportByUi } from './shell-journey-trips.mjs';

const BASE = '/fandhe-fast-forward/';
const RAW = '[data-testid="raw-trigger"]';
const SECTION = '[data-testid="shell-fast-forward"]';
const STATUS = '[data-testid="fast-forward-status"]';
const TOGGLE = '[data-testid="fast-forward-toggle"]';
const ACTIVE = '[data-testid="fast-forward-active"]';
const STOP = '[data-testid="stop-btn"]';
const RUN = '[data-testid="run-status"]';
const PROGRESS = '[data-testid="part-log-list"] li[data-kind="progress"]';
const INPUT = { input: { command: '/make-note first-note' } };
const PINNED = '[data-testid="fast-forward-pinned"]';
const ROW = '[data-testid="part-artifact-view"] li[data-row="notes/draft"]';
const CHOICE = { input: { choice: 'opt-memo' } };
const TOTAL_TICKS = 5;
const PINNED_TICKS = 3;
const MIN_IR = path.join(
  path.dirname(fileURLToPath(import.meta.url)),
  '../../testdata/engine-event-consistency/test-data/min-3step.json',
);

let browser;
let tmpDir;

function assertDir(name, hint) {
  const dir = process.env[name];
  assert.ok(dir && fs.statSync(dir, { throwIfNoEntry: false })?.isDirectory(), `${name} must point to ${hint}`);
}

before(async () => {
  assertDir('FANDHE_WEB_DIR', 'a web directory built without TEST_HOOKS');
  assertDir('FANDHE_WEB_TEST_DIR', 'a web directory built with TEST_HOOKS=1');
  browser = await launchBrowser({ channel: channelFromEnv() });
  tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'fandhe-fast-forward-'));
});

after(async () => {
  if (browser) await browser.close();
  if (tmpDir) fs.rmSync(tmpDir, { recursive: true, force: true });
});

async function openScene(csp, fn, {
  dir = process.env.FANDHE_WEB_TEST_DIR, hooks = true, safety = true, motion = 'no-preference', query = '',
} = {}) {
  await withCspMode({ dir, csp }, (d) => withServer({ dir: d, base: BASE }, async (srv) => {
    const { page, context, rec } = await openPage(browser, { origin: srv.origin, viewport: { width: 1280, height: 800 } });
    await page.emulateMedia({ reducedMotion: motion });
    await page.goto(`${srv.url}${query}`);
    await waitMounted(page);
    await fn(page);
    const s = summarize(rec);
    assert.equal(s.pageErrors, 0, JSON.stringify({ rec }));
    assert.equal(s.csp, 0, JSON.stringify({ rec }));
    if (hooks && safety) assert.deepEqual(nonZero(await collectSafety(page, rec)), [], JSON.stringify({ rec }));
    await context.close();
  }));
}

async function sendRaw(page, op) {
  await page.evaluate(([sel, json]) => {
    const el = document.querySelector(sel);
    el.setAttribute('data-payload', json);
    el.click();
  }, [RAW, JSON.stringify(op)]);
}

const engine = async (page) => JSON.parse(await page.evaluate(() => window.__fandheTest.stateJson())).engine;

const status = (page) => page.evaluate((s) => {
  const e = [...document.querySelectorAll(s)];
  return { count: e.length, text: e[0]?.textContent ?? null, state: e[0]?.getAttribute('data-fast-forward') ?? null };
}, STATUS);

const runState = (page) => page.evaluate((s) => document.querySelector(s)?.getAttribute('data-state') ?? null, RUN);

const waitRun = (page, state) => page.waitForFunction(
  ([s, want]) => document.querySelector(s)?.getAttribute('data-state') === want, [RUN, state], { timeout: 15000 },
);

const waitStatus = (page, state) => page.waitForFunction(
  ([s, want]) => document.querySelector(s)?.getAttribute('data-fast-forward') === want, [STATUS, state], { timeout: 15000 },
);

// 「早送り中」の出現を DOM の変化ごとに記録する（数 ms しか出ないため）。
const watchActive = (page) => page.evaluate((a) => {
  window.__ffSeen = { appeared: false, now: false };
  const mark = () => {
    const on = !!document.querySelector(a);
    window.__ffSeen.now = on;
    if (on) window.__ffSeen.appeared = true;
  };
  new MutationObserver(mark).observe(document.body, { childList: true, subtree: true, characterData: true });
  mark();
}, ACTIVE);

// min-3step の st-2（選択）に処理 3 件と `normal_speed: true` を差した IR（試験の設定の `loadIr` で差し替える）。
function pinnedIrText() {
  const ir = JSON.parse(fs.readFileSync(MIN_IR, 'utf8'));
  ir.nodes[1].step.processing = ['q1', 'q2', 'q3'].map((name) => ({ name, effects: [] }));
  ir.nodes[1].step.normal_speed = true;
  return JSON.stringify(ir);
}

const clickRaw = (page, sel) => page.evaluate((x) => document.querySelector(x).click(), sel);

// 差し替え → 入 → st-1 を進めて確認し、固定の st-2 の入力待ちに入る。フォーカスは click 以外では動かさない。
async function enterPinned(page) {
  assert.equal(await page.evaluate((t) => window.__fandheTest.loadIr(t), pinnedIrText()), true, 'load-ir sent');
  await waitMounted(page);
  await clickRaw(page, TOGGLE);
  await waitStatus(page, 'on');
  await sendRaw(page, INPUT);
  await waitRun(page, 'idle');
  await page.waitForFunction((p) => document.querySelectorAll(p).length === 5, PROGRESS, { timeout: 15000 });
  await clickRaw(page, ROW);
  await page.click('[data-testid="next-step"]', { timeout: 15000 });
  await page.waitForSelector(PINNED, { state: 'attached', timeout: 15000 });
}

// `pack.fast_forward` を `on` にした min-3step の IR（SHELL-25）。`false` は省略と同じ（書き出さない）。
function ffIrText(on) {
  const ir = JSON.parse(fs.readFileSync(MIN_IR, 'utf8'));
  if (on) ir.pack.fast_forward = true;
  return JSON.stringify(ir);
}

// 保存先（localStorage）の全体の写し。鍵の順に並べる。
const storage = (page) => page.evaluate(() => JSON.stringify(Object.keys(localStorage).sort().map((k) => [k, localStorage.getItem(k)])));

// 切り替えを 1 回押し、保存の遅延（1 秒以内。SAVE-7）を過ぎても保存先が変わらないことを確かめる。
async function toggleKeepsStorage(page, want) {
  const before = await storage(page);
  await clickRaw(page, TOGGLE);
  await waitStatus(page, want);
  await page.waitForTimeout(1500);
  assert.equal(await storage(page), before, '切り替えで保存先が変わらない');
}

async function reloadMounted(page) {
  await page.reload();
  await waitMounted(page);
}

// A と B。試験の設定と配信する設定で共通（`longRunIrText` の教材を `reduce` で開いておく）。
async function checkPlaceAndToggle(page) {
  assert.equal(await page.locator(SECTION).isVisible(), false, 'A: 待機中は見えない');
  await startRun(page);
  assert.equal(await page.locator(SECTION).isVisible(), true, 'A: 処理中は見える');
  assert.deepEqual(await status(page), { count: 1, text: '早送り: 切', state: 'off' }, 'A: 開いた直後は切');
  assert.equal(await page.locator(SECTION).count(), 1);
  assert.equal(await page.locator(TOGGLE).count(), 1);
  assert.equal(await page.locator(ACTIVE).count(), 0);
  const place = await page.evaluate(([sec, stop, run]) => {
    const s = document.querySelector(sec);
    const before = (a, b) => !!(a && b && (a.compareDocumentPosition(b) & Node.DOCUMENT_POSITION_FOLLOWING));
    return {
      inRight: !!s.closest('[data-testid="shell-right"]'),
      nextToStop: document.querySelector(stop).nextElementSibling === s,
      beforeRun: before(s, document.querySelector(run)),
    };
  }, [SECTION, STOP, RUN]);
  assert.deepEqual(place, { inRight: true, nextToStop: true, beforeRun: true }, 'A: 区画の位置');

  await page.evaluate((t) => { window.__ffBtn = document.querySelector(t); window.__ffNoReload = 1; }, TOGGLE);
  await page.click(TOGGLE);
  await waitStatus(page, 'on');
  assert.equal((await status(page)).text, '早送り: 入', 'B: click で入');
  await page.click(TOGGLE);
  await waitStatus(page, 'off');
  await page.focus(TOGGLE);
  await page.keyboard.press('Enter');
  await waitStatus(page, 'on');
  await page.keyboard.press('Space');
  await waitStatus(page, 'off');
  assert.equal((await status(page)).text, '早送り: 切', 'B: Space で切');
  assert.ok(await page.evaluate((t) => window.__ffBtn === document.querySelector(t) && window.__ffBtn.isConnected, TOGGLE), 'B: ボタンは同じノード');
  assert.ok(await page.evaluate((t) => document.activeElement === document.querySelector(t), TOGGLE), 'B: フォーカスがボタンに残る');
  assert.equal(await page.evaluate(() => window.__ffNoReload), 1, 'B: 読み込み直していない');
  assert.equal(await runState(page), 'busy', 'B: ここまで処理中のまま');
}

// make-note を送って待機中に戻るまで流し、ログを除いた状態・進行の記録・書き出しを返す。
async function runToIdle(page, { on }) {
  if (on) {
    await clickRaw(page, TOGGLE);
    await waitStatus(page, 'on');
  }
  await sendRaw(page, INPUT);
  await page.waitForFunction(([p, n]) => document.querySelectorAll(p).length === n, [PROGRESS, TOTAL_TICKS], { timeout: 15000 });
  await waitRun(page, 'idle');
  const eng = await engine(page);
  const file = await exportByUi(page, tmpDir);
  const h = JSON.parse(fs.readFileSync(file, 'utf8'));
  fs.rmSync(file, { force: true });
  return { state: JSON.stringify(eng.stateWithoutLog), kinds: eng.log.map((x) => x.kind), ticks: eng.ticks, ops: h.ops, snapshot: h.snapshot };
}

for (const csp of [true, false]) {
  const mode = `CSP ${csp ? 'あり' : 'なし'}`;

  test(`A・B: 状態の文字と区画の位置、click とキーで切り替わる（${mode}）`, { timeout: 300000 }, async () => {
    await openScene(csp, async (page) => {
      assert.equal(await page.evaluate((t) => window.__fandheTest.loadIr(t), longRunIrText()), true, 'load-ir sent');
      await waitMounted(page);
      await checkPlaceAndToggle(page);
    }, { motion: 'reduce' });
  });

  test(`C: 入で「早送り中」が出て消え、1000ms 未満で終わる（${mode}）`, { timeout: 300000 }, async () => {
    await openScene(csp, async (page) => {
      await clickRaw(page, TOGGLE);
      await waitStatus(page, 'on');
      assert.equal(await page.locator(ACTIVE).count(), 0, '処理中でなければ出ない');
      await watchActive(page);
      const t0 = Date.now();
      await sendRaw(page, INPUT);
      await page.waitForFunction(([p, n]) => document.querySelectorAll(p).length === n, [PROGRESS, TOTAL_TICKS], { timeout: 15000 });
      await waitRun(page, 'idle');
      const elapsed = Date.now() - t0;
      assert.ok(elapsed < 1000, `送ってから待機中まで ${elapsed}ms`);
      const seen = await page.evaluate(() => window.__ffSeen);
      assert.deepEqual(seen, { appeared: true, now: false }, '「早送り中」が出て消えた');
      assert.equal((await status(page)).text, '早送り: 入', '終わった後も入のまま');
    });
  });

  test(`D: 入と切で最後の状態・進行・書き出しの ops が一致する（${mode}）`, { timeout: 300000 }, async () => {
    const results = [];
    for (const on of [false, true]) {
      await openScene(csp, async (page) => { results.push(await runToIdle(page, { on })); }, { safety: false });
    }
    const [off, on] = results;
    assert.equal(off.ticks.length, TOTAL_TICKS);
    assert.deepEqual(on, off, 'SHELL-27');
    assert.ok(!JSON.stringify(on.ops).includes('fast'), '入・切は ops に入らない');
  });

  test(`E: 処理中に切→入にすると残りがすぐ終わり、ignored が増えない（${mode}）`, { timeout: 300000 }, async () => {
    await openScene(csp, async (page) => {
      await sendRaw(page, INPUT);
      await page.waitForFunction((p) => document.querySelectorAll(p).length >= 1, PROGRESS, { timeout: 15000 });
      const done = await page.locator(PROGRESS).count();
      assert.ok(done < TOTAL_TICKS && (await runState(page)) === 'busy', `処理中の途中で切り替える（${done} 件）`);
      const t0 = Date.now();
      await page.click(TOGGLE);
      await waitRun(page, 'idle');
      const elapsed = Date.now() - t0;
      // 通常の速さなら残り（4 件以下）に少なくとも 300ms × 残りの件数かかる。
      assert.ok(elapsed < 300 * (TOTAL_TICKS - done), `切り替えから待機中まで ${elapsed}ms（残り ${TOTAL_TICKS - done} 件）`);
      const eng = await engine(page);
      assert.equal(eng.ticks.length, TOTAL_TICKS);
      assert.equal(eng.log.filter((x) => x.kind === 'ignored').length, 0, '捨てたタイマーは届かない');
    });
  });

  test(`G: 固定の Step は入のままでも 1 件ずつ進み、ボタン 0・文言 1・早送り中 0（${mode}）`, { timeout: 300000 }, async () => {
    await openScene(csp, async (page) => {
      await enterPinned(page);
      assert.equal(await page.locator(PINNED).textContent(), 'この場面は通常の速さです');
      assert.equal(await page.locator(TOGGLE).count(), 0, 'ボタンは出ない');
      assert.deepEqual(await status(page), { count: 1, text: '早送り: 入', state: 'on' });
      await watchActive(page);
      const before = await page.locator(PROGRESS).count();
      const t0 = Date.now();
      await sendRaw(page, CHOICE);
      await page.waitForSelector(PINNED, { state: 'visible', timeout: 15000 });
      await page.waitForFunction(([p, n]) => document.querySelectorAll(p).length === n, [PROGRESS, before + PINNED_TICKS], { timeout: 15000 });
      await waitRun(page, 'idle');
      const elapsed = Date.now() - t0;
      // 通常の速さは 3 × 300ms。連続適用なら数 ms で終わる。
      assert.ok(elapsed >= 600, `1 件ずつ進んだ（${elapsed}ms）`);
      assert.deepEqual(await page.evaluate(() => window.__ffSeen), { appeared: false, now: false }, '「早送り中」は出ない');
    });
  });

  test(`H: 入のまま固定の Step に入り、Esc で止まる（${mode}）`, { timeout: 300000 }, async () => {
    await openScene(csp, async (page) => {
      await enterPinned(page);
      assert.equal(await page.locator(TOGGLE).count(), 0);
      // Step に入るとフォーカスは右の主操作（入力欄、無ければ最初の選択肢）へ移る（TASK-457。TASK-379 の決定）。glue は描画の後のタイマーで移す。
      await page.waitForFunction((sels) => {
        const main = sels.map((s) => document.querySelector(s)).find((e) => e);
        return !!main && document.activeElement === main;
      }, ['[data-testid="draft-input"]', '[data-testid="choice-btn"]'], { timeout: 15000 });
      const before = await page.locator(PROGRESS).count();
      await sendRaw(page, CHOICE);
      await page.waitForFunction(([p, n]) => document.querySelectorAll(p).length >= n, [PROGRESS, before + 1], { timeout: 15000 });
      assert.equal(await runState(page), 'busy');
      await page.keyboard.press('Escape');
      await waitRun(page, 'stopped');
      // 止まる件数は native の「固定の step の処理中の停止は通常の速さと同じ結果」が持つ（CI の待ちで件数が揺れるため判定しない）。
      const eng = await engine(page);
      assert.ok(eng.log.some((x) => x.kind === 'stopped'), '停止が記録される');
    });
  });

  test(`I: 試験の設定で初期値が教材の設定に従い、切り替えは保存されない（${mode}）`, { timeout: 300000 }, async () => {
    await openScene(csp, async (page) => {
      assert.equal((await status(page)).state, 'off', '設定なしは切');
      // 履歴を作り、保存が落ち着いてから切り替える（切り替えが保存を起こさないこと）。
      await sendRaw(page, INPUT);
      await waitRun(page, 'idle');
      await page.waitForFunction(() => localStorage.length > 0, null, { timeout: 15000 });
      await page.waitForTimeout(1500);
      await toggleKeepsStorage(page, 'on');
      await reloadMounted(page);
      assert.equal((await status(page)).state, 'off', '読み込み直すと切に戻る');
      assert.equal(await page.evaluate((t) => window.__fandheTest.loadIr(t), ffIrText(true)), true, 'load-ir sent');
      await waitStatus(page, 'on');
      assert.equal((await status(page)).text, '早送り: 入', '設定ありの教材は入');
      await toggleKeepsStorage(page, 'off');
    });
  });

  test(`J: 配信する設定で設定あり・なしの初期値に、読み込み直すと戻る（${mode}）`, { timeout: 300000 }, async () => {
    for (const on of [true, false]) {
      await withDeliveryCopy(async (copy) => {
        fs.writeFileSync(path.join(copy, 'ir', 'main.json'), ffIrText(on));
        await openScene(csp, async (page) => {
          assert.equal(await page.evaluate(() => typeof window.__fandheTest), 'undefined', '試験用の口が無い');
          const [first, flipped] = on ? ['on', 'off'] : ['off', 'on'];
          assert.equal((await status(page)).state, first, `開いた直後（設定 ${on}）`);
          await toggleKeepsStorage(page, flipped);
          await reloadMounted(page);
          assert.equal((await status(page)).state, first, `読み込み直すと初期値（設定 ${on}）`);
        }, { dir: copy, hooks: false });
      });
    }
  });

  test(`F: 配信する設定でも状態の文字と切り替えが動く（${mode}）`, { timeout: 300000 }, async () => {
    await withDeliveryCopy(async (copy) => {
      fs.writeFileSync(path.join(copy, 'ir', 'main.json'), longRunIrText());
      await openScene(csp, async (page) => {
        assert.equal(await page.evaluate(() => typeof window.__fandheTest), 'undefined', '試験用の口が無い');
        assert.equal(await page.locator(RAW).count(), 0);
        await checkPlaceAndToggle(page);
      }, { dir: copy, hooks: false, motion: 'reduce' });
    });
  });
}

// ---- C1〜C9: 早送り × 動きを抑える設定（SHELL-29。docs/testing.md 5.564） ----

const ST15 = '?fixture=ch0-3-links&start=s-1-5';
const ST15_TICKS = 4;
const CARD_INPUT = { input: { command: '/make-card sample' } };
const REDUCED = '[data-testid="fast-forward-reduced"]';
const REDUCED_TEXT = '動きを抑える設定のため、通常の速さです';
const CH03_IR = path.join(path.dirname(fileURLToPath(import.meta.url)), '../../crates/web/tests/data/ch0_3/ir.json');

// ST-1.5 だけを開始点に持つ ch0_3 の IR。`pinned` なら st-1-5 に `normal_speed: true` を差し（5.528 の G と同じ差し方）、
// `ff` なら `pack.fast_forward: true` にする。pack.id は他の試験の鍵と分ける。
function st15IrText({ pinned = false, ff = false } = {}) {
  const ir = JSON.parse(fs.readFileSync(CH03_IR, 'utf8'));
  ir.pack.id = `ff-reduce-${pinned ? 'pinned' : 'plain'}-${ff ? 'on' : 'off'}`;
  ir.starts = [{ id: 's-1-5', node: 'main/st-1-5', effects: [] }];
  if (ff) ir.pack.fast_forward = true;
  if (pinned) ir.nodes.find((n) => n.uid === 'main/st-1-5').step.normal_speed = true;
  return JSON.stringify(ir);
}

// 観察（5.564 の「観察」1〜4）。変更レコードごとに、その時点の状態を復元して数える。対象は毎回 document から引き直し、
// 開始の時点の要素を保持しない。`naive` は規則を外した数え方（開始の時点の要素を保持する・コールバックの時点の値の列から
// 連続する同じ値を除く）で、観察の対照（5.564 の「観察」5）が規則を外すと落ちることを確かめるためだけに持つ。
const OBSERVE = () => {
  const RUN_SEL = '[data-testid="run-status"]';
  const ROW_SEL = '[data-testid="shell-left"] [data-path="cards/sample"]';
  const LIVE_SEL = '[data-testid="live-left"]';
  const STAGE_SEL = 'li[data-kind="progress"], progress, [data-testid="line-stage"]';
  const ff = () => ({
    status: document.querySelectorAll('[data-testid="fast-forward-status"]').length,
    toggle: document.querySelectorAll('[data-testid="fast-forward-toggle"]').length,
    reduced: document.querySelectorAll('[data-testid="fast-forward-reduced"]').length,
    reducedText: document.querySelector('[data-testid="fast-forward-reduced"]')?.textContent ?? null,
    pinned: document.querySelectorAll('[data-testid="fast-forward-pinned"]').length,
    active: document.querySelectorAll('[data-testid="fast-forward-active"]').length,
  });
  // 記録には追加・削除した全ノード（文字の節を含む）を、対象を探すには要素だけを使う。
  const nodes = (r) => [...r.addedNodes, ...r.removedNodes];
  const elems = (r) => nodes(r).filter((n) => n.nodeType === 1);
  const within = (r, sel) => elems(r).flatMap((n) => [...(n.matches(sel) ? [n] : []), ...n.querySelectorAll(sel)]);
  const hits = (r, sel) => {
    const t = r.target.nodeType === 1 ? r.target : r.target.parentElement;
    return !!t?.closest(sel) || within(r, sel).length > 0;
  };
  // 変更レコード i の後の、要素 el の data-state（後の変更レコードの旧値か、最後ならいまの値）。
  const after = (rs, i, el) => {
    const later = rs.slice(i + 1).find((x) => x.type === 'attributes' && x.target === el && x.attributeName === 'data-state');
    return later ? later.oldValue : el.getAttribute('data-state');
  };
  const held = { run: document.querySelector(RUN_SEL), live: document.querySelector(LIVE_SEL), left: document.querySelector('[data-testid="shell-left"]') };
  let cur = held.run?.getAttribute('data-state') ?? null;
  const rowNow = () => { const e = document.querySelector(ROW_SEL); return e ? e.outerHTML : null; };
  const o = {
    states: [cur], t0: null, tBusy: null, tIdle: null, stage: document.querySelectorAll(STAGE_SEL).length, mid: 0,
    left: [], live: 0, ff: { [cur]: [ff()] }, activeSeen: ff().active > 0,
    naive: { states: [cur], left: 0, live: 0, rowSeq: [rowNow()] },
  };
  window.__mo = o;
  new MutationObserver((rs) => {
    rs.forEach((r, i) => {
      if (r.type === 'attributes' && r.attributeName === 'data-state' && r.target.matches?.(RUN_SEL)) {
        cur = after(rs, i, r.target);
      } else {
        const added = [...r.addedNodes].filter((n) => n.nodeType === 1)
          .flatMap((n) => [...(n.matches(RUN_SEL) ? [n] : []), ...n.querySelectorAll(RUN_SEL)]);
        if (added.length > 0) cur = after(rs, i, added[added.length - 1]);
      }
      if (o.states[o.states.length - 1] !== cur) {
        o.states.push(cur);
        if (cur === 'busy' && o.tBusy === null) o.tBusy = performance.now();
        // 処理中から始めた観察（読み込み直しの後）では、最初の idle を処理中でなくなった時刻にする。
        if (cur === 'idle' && (o.tBusy !== null || o.states[0] === 'busy') && o.tIdle === null) o.tIdle = performance.now();
      }
      if ([...r.addedNodes].some((n) => n.nodeType === 1 && (n.matches(STAGE_SEL) || n.querySelector(STAGE_SEL)))) o.stage += 1;
      if (hits(r, ROW_SEL)) {
        const parts = [r.oldValue ?? '', ...nodes(r).map((n) => (n.nodeType === 1 ? n.outerHTML : (n.textContent ?? ''))), r.target.textContent ?? ''];
        if (r.type === 'attributes') parts.push(r.target.getAttribute(r.attributeName) ?? '');
        if (parts.some((x) => x.includes('building'))) o.mid += 1;
        o.left.push(cur);
      }
      if (hits(r, LIVE_SEL)) o.live += 1;
      // 規則を外した数え方（開始の時点の要素を保持する）。
      if (r.target === held.run && r.attributeName === 'data-state') o.naive.states.push(held.run.getAttribute('data-state'));
      const t = r.target.nodeType === 1 ? r.target : r.target.parentElement;
      if (held.left?.contains(r.target) && t?.closest('[data-path="cards/sample"]')) o.naive.left += 1;
      if (held.live?.contains(r.target)) o.naive.live += 1;
    });
    const f = ff();
    (o.ff[cur] ??= []).push(f);
    if (f.active > 0) o.activeSeen = true;
    const row = rowNow();
    if (o.naive.rowSeq[o.naive.rowSeq.length - 1] !== row) o.naive.rowSeq.push(row);
  }).observe(document.body, {
    childList: true, subtree: true, characterData: true, attributes: true, characterDataOldValue: true, attributeOldValue: true,
  });
};

const observed = (page) => page.evaluate(() => window.__mo);

// 送ってから、記録した状態の列で処理中を経て `settle` に至るまで待つ（標本の時刻で打ち切らない）。`settle` が busy なら処理中に
// 入った時点で返す。`ui` は配信する設定の写し（試験用の口が無い）で、入力欄に打って Enter で送る。
async function sendAndSettle(page, { settle = 'idle', ui = false } = {}) {
  if (ui) {
    await page.fill('[data-testid="draft-input"]', CARD_INPUT.input.command);
    await page.evaluate(() => { window.__mo.t0 = performance.now(); });
    await page.keyboard.press('Enter');
  } else {
    await page.evaluate(([sel, json]) => {
      window.__mo.t0 = performance.now();
      const el = document.querySelector(sel);
      el.setAttribute('data-payload', json);
      el.click();
    }, [RAW, JSON.stringify(CARD_INPUT)]);
  }
  await page.waitForFunction((want) => {
    const s = window.__mo.states;
    const i = s.indexOf('busy');
    return i >= 0 && (want === 'busy' || s.indexOf(want, i) > i);
  }, settle, { timeout: 20000 });
}

// 「`reduce` の表示」が、記録したすべての時点で成り立つか（5.564）。`on` は状態の文字の入・切。
function assertReducedShown(o, on, at) {
  for (const [state, list] of Object.entries(o.ff)) {
    for (const f of list) {
      assert.deepEqual(
        { status: f.status, toggle: f.toggle, reduced: f.reduced, reducedText: f.reducedText, active: f.active },
        { status: 1, toggle: 1, reduced: 1, reducedText: REDUCED_TEXT, active: 0 },
        `${at}: ${state} の時点の reduce の表示`,
      );
    }
  }
  assert.ok(o.ff.busy?.length > 0 && o.ff.idle?.length > 0, `${at}: 処理中と処理の後を記録した`);
  assert.equal(o.activeSeen, false, `${at}: 「早送り中」が出た`);
  void on;
}

// 比べる結果（5.564 の「観察」6）。表示だけの差は比べない。
async function st15Outcome(page) {
  const eng = await engine(page);
  const file = await exportByUi(page, tmpDir);
  const h = JSON.parse(fs.readFileSync(file, 'utf8'));
  fs.rmSync(file, { force: true });
  return { state: JSON.stringify(eng.stateWithoutLog), kinds: eng.log.map((x) => x.kind), ticks: eng.ticks, ops: h.ops, snapshot: h.snapshot };
}

// 試験の設定の ST-1.5 を `motion` で開き、`on` なら入にして完了まで流し、観察と結果を返す。
async function runSt15(motion, on) {
  let out;
  await openScene(true, async (page) => {
    assert.equal((await engine(page)).reducedMotion, motion === 'reduce');
    if (on) {
      await clickRaw(page, TOGGLE);
      await waitStatus(page, 'on');
    }
    await page.evaluate(OBSERVE);
    await sendAndSettle(page);
    const o = await observed(page);
    out = { o, elapsed: o.tIdle - o.t0, status: await status(page), outcome: await st15Outcome(page) };
  }, { motion, query: ST15, safety: false });
  return out;
}

// 通常の進み方のブラウザの層: 送ってから処理中でなくなるまでが 300ms × (進行の件数 − 1) 以上。
const assertNormalPace = (r, at, ticks = ST15_TICKS) => assert.ok(r.elapsed >= 300 * (ticks - 1), `${at}: ${r.elapsed}ms`);

test('C1・C2: reduce は入でも通常の進み方で段階の表示 0 件・左は処理の後の 1 回・結果が切と一致', { timeout: 300000 }, async () => {
  const off = await runSt15('reduce', false);
  const on = await runSt15('reduce', true);
  for (const [r, at, want] of [[off, 'C1', 'off'], [on, 'C2', 'on']]) {
    assert.equal(r.o.stage, 0, `${at}: 段階の行・progress が足された`);
    assert.equal(r.o.mid, 0, `${at}: 左に途中の値 building が出た`);
    assert.deepEqual(r.o.left, ['idle'], `${at}: 左の描画は処理中でなくなった時点の 1 回`);
    assertNormalPace(r, at);
    assertReducedShown(r.o, want === 'on', at);
    assert.equal(r.status.state, want);
  }
  assert.equal(off.o.live, on.o.live, 'live-left の更新の回数');
  assert.deepEqual(on.outcome, off.outcome, 'SHELL-29: 最後の状態・進行・ops・snapshot');
  assert.equal(off.outcome.ticks.length, ST15_TICKS);
});

test('C3: reduce の normal_speed の Step は SHELL-26 の表示だけで、通常の進み方・入切で同じ結果', { timeout: 300000 }, async () => {
  const runs = {};
  for (const [motion, on] of [['reduce', true], ['reduce', false], ['no-preference', true]]) {
    await openScene(true, async (page) => {
      assert.equal(await page.evaluate((t) => window.__fandheTest.loadIr(t), st15IrText({ pinned: true })), true);
      await page.waitForSelector(PINNED, { state: 'attached', timeout: 15000 });
      assert.equal((await engine(page)).reducedMotion, motion === 'reduce', 'loadIr の後も動きの設定を保つ');
      // 固定の Step では切り替えのボタンが無い。入は教材の初期値ではなく、固定の前（差し替えの直後）に決まらないため、
      // 入の行は `pack.fast_forward: true` の IR で開き直す。
      if (on) {
        assert.equal(await page.evaluate((t) => window.__fandheTest.loadIr(t), st15IrText({ pinned: true, ff: true })), true);
        await waitStatus(page, 'on');
      }
      await page.evaluate(OBSERVE);
      await sendAndSettle(page);
      const o = await observed(page);
      const shown = Object.values(o.ff).flat();
      assert.ok(shown.every((f) => f.pinned === 1 && f.toggle === 0 && f.active === 0 && f.reduced === 0), JSON.stringify(shown));
      assert.equal(await page.locator(PINNED).textContent(), 'この場面は通常の速さです');
      const r = { elapsed: o.tIdle - o.t0 };
      assertNormalPace(r, `C3 ${motion} ${on}`);
      if (motion === 'reduce') assert.equal(o.stage, 0, 'C3: 段階の表示');
      const out = await st15Outcome(page);
      runs[`${motion}-${on}`] = { state: out.state, kinds: out.kinds, ticks: out.ticks, world: out.snapshot.run.world };
    }, { motion: motion, query: ST15, safety: false });
  }
  assert.deepEqual(runs['reduce-true'].world, runs['reduce-false'].world, 'C3: 入と切で最後の世界状態が一致');
  assert.deepEqual(runs['reduce-true'].kinds, runs['reduce-false'].kinds);
  assert.deepEqual(runs['reduce-true'].ticks, runs['reduce-false'].ticks);
});

test('C4: reduce の処理中の切り替えは文字だけを替え、通常の進み方のまま ignored が増えず結果が C1 と一致', { timeout: 300000 }, async () => {
  const base = await runSt15('reduce', false);
  for (const on of [false, true]) {
    await openScene(true, async (page) => {
      if (on) {
        await clickRaw(page, TOGGLE);
        await waitStatus(page, 'on');
      }
      await page.evaluate(OBSERVE);
      await sendAndSettle(page, { settle: 'busy' });
      // 切り替えの時点の進行の件数と時刻を、押下と同じタスクで控える。
      const at = await page.evaluate((t) => {
        const done = JSON.parse(window.__fandheTest.stateJson()).engine.ticks.length;
        window.__mo.tToggle = performance.now();
        document.querySelector(t).click();
        return done;
      }, TOGGLE);
      await waitStatus(page, on ? 'off' : 'on');
      await page.waitForFunction(() => window.__mo.tIdle !== null, null, { timeout: 20000 });
      const o = await observed(page);
      const rest = ST15_TICKS - at;
      assert.ok(o.tIdle - o.tToggle >= 300 * (rest - 1), `C4: 残り ${rest} 件が ${o.tIdle - o.tToggle}ms`);
      assert.equal(o.stage, 0, 'C4: 段階の表示');
      assertReducedShown(o, !on, 'C4');
      const out = await st15Outcome(page);
      assert.equal(out.kinds.filter((k) => k === 'ignored').length, 0, 'C4: ignored');
      assert.deepEqual(out, base.outcome, `C4: 結果が C1 と一致（${on ? '入→切' : '切→入'}）`);
    }, { motion: 'reduce', query: ST15, safety: false });
  }
});

// 処理中に止める（停止ボタン・Esc）。止めた後の比べる値を返す。
async function stopSt15(page, how) {
  const before0 = await engine(page);
  await page.evaluate(OBSERVE);
  await sendAndSettle(page, { settle: 'busy' });
  if (how === 'esc') {
    await page.focus('[data-testid="draft-input"]');
    await page.keyboard.press('Escape');
  } else {
    await page.click(STOP);
  }
  await waitRun(page, 'stopped');
  const e = await engine(page);
  const o = await observed(page);
  assert.equal(o.stage, 0, '段階の表示');
  assert.equal(o.mid, 0, '左の途中の値');
  assert.equal(await page.locator('[data-testid="part-log-list"] li[data-kind="stopped"]').count(), 1, '停止の行');
  assert.equal(e.generation, before0.generation + 1, '世代 +1');
  assert.deepEqual(e.artifacts, before0.artifacts, '左は処理の前の値');
  const strip = ({ generation, ...rest }) => rest;
  assert.deepEqual(strip(e.stateWithoutLog.run), strip(before0.stateWithoutLog.run), '入口の状態');
  return { generation: e.generation, runStatus: e.runStatus, artifacts: e.artifacts };
}

for (const how of ['button', 'esc']) {
  test(`C5: reduce で入の処理中に${how === 'esc' ? ' Esc' : '停止ボタン'}で止めると、切のときの停止と一致する`, { timeout: 300000 }, async () => {
    const res = {};
    for (const on of [true, false]) {
      await openScene(true, async (page) => {
        if (on) {
          await clickRaw(page, TOGGLE);
          await waitStatus(page, 'on');
        }
        res[on] = await stopSt15(page, how);
      }, { motion: 'reduce', query: ST15, safety: false });
    }
    assert.deepEqual(res.true, res.false);
  });
}

test('C6: reduce で入の normal_speed の Step の処理中に Esc で止まる', { timeout: 300000 }, async () => {
  await openScene(true, async (page) => {
    assert.equal(await page.evaluate((t) => window.__fandheTest.loadIr(t), st15IrText({ pinned: true, ff: true })), true);
    await page.waitForSelector(PINNED, { state: 'attached', timeout: 15000 });
    await waitStatus(page, 'on');
    const r = await stopSt15(page, 'esc');
    assert.equal(r.runStatus, 'stopped');
  }, { motion: 'reduce', query: ST15, safety: false });
});

test('C7: reduce で教材の初期値が入の教材を切にして処理中に読み込み直すと、入・reduce の表示・通常の進み方で残りを終える', { timeout: 300000 }, async () => {
  await withDeliveryCopy(async (copy) => {
    fs.writeFileSync(path.join(copy, 'ir', 'main.json'), st15IrText({ ff: true }));
    const finals = [];
    for (const reload of [false, true]) {
      await openScene(true, async (page) => {
        await page.evaluate(() => localStorage.clear());
        await reloadMounted(page);
        assert.equal((await status(page)).state, 'on', '教材の初期値は入');
        await clickRaw(page, TOGGLE);
        await waitStatus(page, 'off');
        await page.evaluate(OBSERVE);
        if (!reload) {
          await sendAndSettle(page, { ui: true });
          const o1 = await observed(page);
          assertNormalPace({ elapsed: o1.tIdle - o1.t0 }, 'C7 読み込み直さない');
        } else {
          await sendAndSettle(page, { settle: 'busy', ui: true });
          await reloadMounted(page);
          await page.evaluate(OBSERVE);
          const o0 = await observed(page);
          assert.equal(o0.states[0], 'busy', '処理中から始まる');
          assert.equal((await status(page)).state, 'on', 'SHELL-25: 開き直すと初期値の入');
          await page.waitForFunction(() => window.__mo.states.includes('idle'), null, { timeout: 20000 });
        }
        const o = await observed(page);
        assert.equal(o.stage, 0, '段階の表示');
        assert.equal(o.mid, 0, '左の途中の値');
        assert.ok(o.left.every((s) => s !== 'busy') && o.left.length === 1, `左は終わりに 1 回: ${JSON.stringify(o.left)}`);
        for (const f of Object.values(o.ff).flat()) {
          assert.deepEqual([f.status, f.toggle, f.reduced, f.reducedText, f.active], [1, 1, 1, REDUCED_TEXT, 0], 'reduce の表示');
        }
        const file = await exportByUi(page, tmpDir);
        const h = JSON.parse(fs.readFileSync(file, 'utf8'));
        fs.rmSync(file, { force: true });
        if (reload) {
          // 読み込み直した後の残りの件数は、書き出しの `ops` の最後の `reload` の後の進行の数。時刻は開き直した文書の
          // performance.now()（起点は読み込み直しの開始で、復元の後の進行より前）で、残りが 1 件ずつ進めば 300ms × (残り − 1) 以上。
          const rest = h.ops.slice(h.ops.lastIndexOf('reload') + 1).filter((x) => x && typeof x === 'object' && 'tick' in x).length;
          assert.ok(rest >= 2, `C7: 読み込み直した時点の残り ${rest} 件（下限の判定に 2 件以上が要る）`);
          assert.ok(o.tIdle >= 300 * (rest - 1), `C7: 読み込み直した後の残り ${rest} 件が ${o.tIdle}ms で終わった`);
        }
        finals.push({ world: h.snapshot.run.world, current: h.snapshot.run.current, slices: h.snapshot.run.slices });
      }, { dir: copy, hooks: false, motion: 'reduce' });
    }
    assert.deepEqual(finals[1], finals[0], 'C7: 結果が読み込み直さない C1 と一致');
  });
});

test('C8・C9: no-preference では入で早送りが効き、切では段階の表示が出る。reduce の文言は 0 個で結果は C2 と一致', { timeout: 300000 }, async () => {
  const off = await runSt15('no-preference', false);
  const on = await runSt15('no-preference', true);
  const reducedOn = await runSt15('reduce', true);
  assert.ok(off.o.stage > 0 && off.o.mid > 0, `C9: 段階の表示が出る（stage=${off.o.stage} mid=${off.o.mid}）`);
  assert.ok(on.elapsed < 300 * (ST15_TICKS - 1), `C8: 早送りが効く ${on.elapsed}ms`);
  assert.ok(reducedOn.elapsed >= 300 * (ST15_TICKS - 1), `C2 の対照: ${reducedOn.elapsed}ms`);
  assert.equal(on.o.activeSeen, true, 'C8: 「早送り中」が出る');
  for (const r of [off, on]) assert.ok(Object.values(r.o.ff).flat().every((f) => f.reduced === 0), 'reduce の文言は 0 個');
  assert.deepEqual(on.outcome, off.outcome, 'C8: 入と切で一致');
  assert.deepEqual(on.outcome, reducedOn.outcome, 'C8: reduce の入と一致');
});

// 観察の対照（5.564 の「観察」5）。処理が終わった後の画面で、規則ごとに対象を書き換え、規則どおりの数え方は拾い、
// 規則を外した数え方（naive）は落とすことを確かめる。
const PROBES = {
  // 規則 3: run-status を差し替え、新しい要素の data-state を busy にしてから左の行を同じ内容で差し替える。
  runStatus: () => {
    const run = document.querySelector('[data-testid="run-status"]');
    const copy = run.cloneNode(true);
    run.replaceWith(copy);
    copy.setAttribute('data-state', 'busy');
    const row = document.querySelector('[data-testid="shell-left"] [data-path="cards/sample"]');
    row.replaceWith(row.cloneNode(true));
  },
  // 規則 4: shell-left・live-left を差し替えた後に、新しい要素の文字・属性だけを書き換える（差し替えは前のタスク）。
  replace: () => {
    for (const t of ['shell-left', 'live-left']) {
      const e = document.querySelector(`[data-testid="${t}"]`);
      e.replaceWith(e.cloneNode(true));
    }
  },
  rewrite: () => {
    document.querySelector('[data-testid="shell-left"] [data-path="cards/sample"]').setAttribute('data-probe', '1');
    document.querySelector('[data-testid="live-left"]').append(document.createTextNode('probe'));
  },
  // 規則 2: 処理中でなくなった後に、行を同じ内容で差し替える。
  same: () => {
    const row = document.querySelector('[data-testid="shell-left"] [data-path="cards/sample"]');
    row.replaceWith(row.cloneNode(true));
  },
};

test('観察の対照: 規則 2〜4 を外した数え方では、差し替え・同じ内容の差し替えを取り逃す', { timeout: 300000 }, async () => {
  await openScene(true, async (page) => {
    await page.evaluate(OBSERVE);
    await sendAndSettle(page);
    const tick = () => page.evaluate(() => new Promise((r) => setTimeout(r, 0)));
    const reset = () => page.evaluate(() => {
      const o = window.__mo;
      o.left = []; o.live = 0; o.naive.left = 0; o.naive.live = 0;
      o.naive.rowSeq = [o.naive.rowSeq[o.naive.rowSeq.length - 1]];
    });
    // 規則 2
    await reset();
    await page.evaluate(PROBES.same);
    await tick();
    let o = await observed(page);
    assert.deepEqual(o.left, ['idle'], '規則 2: 同じ内容の差し替えを数える');
    assert.equal(o.naive.rowSeq.length, 1, '規則 2 を外すと取り逃す');
    // 規則 4
    await page.evaluate(PROBES.replace);
    await tick();
    await reset();
    await page.evaluate(PROBES.rewrite);
    await tick();
    o = await observed(page);
    assert.ok(o.left.length === 1 && o.live === 1, `規則 4: 差し替えの後の書き換えを数える ${JSON.stringify(o.left)} ${o.live}`);
    assert.deepEqual([o.naive.left, o.naive.live], [0, 0], '規則 4 を外すと取り逃す');
    // 規則 3
    await reset();
    await page.evaluate(PROBES.runStatus);
    await tick();
    o = await observed(page);
    assert.deepEqual(o.left, ['busy'], '規則 3: 差し替えた run-status の busy の時点の描画として数える');
    assert.equal(o.naive.states[o.naive.states.length - 1], 'idle', '規則 3 を外すと busy を取り逃す');
  }, { motion: 'reduce', query: ST15, safety: false });
});
