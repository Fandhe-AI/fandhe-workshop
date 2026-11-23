// 動きを抑える設定で、処理中の左の成果物に途中の値を出さず、処理中でなくなった時点で 1 回だけ描く試験
// （EVT-19・A11Y-29。#984 の決定。区間は RunState.busy が Some の間、結果は処理中でなくなった時点の世界状態）。
//
// 呼び出し元は `make test-browser`（scripts/test-browser.sh）である。試験の設定（TEST_HOOKS=1）の `?fixture=ch0-3-links&start=s-1-5` を
// 幅 1280px で開き（左が見える）、st-1-5（4 段。2 段目でカード cards/sample を building で置き、4 段目で saved にする）へ
// `/make-card sample` を送り、MutationObserver で左の各行（data-path）の文字と属性を変化のたびに記録する。
//   reduce         処理中はカードの行が出ず（処理の前のまま）、処理中でなくなった時点で saved の行が 1 回で出る。途中の値 building が 0 回。
//                  左の変化の要約（live-left）の文字の更新は 1 回。run-status・左・live-left の変更を 1 つの observer で順序つきに受け、
//                  各レコードの時点の data-state を復元して、busy の時点にカードが出ず、live-left が busy の間に書き換わらない（消去を含む）
//                  ことを確かめる。同じタスクの中の複数の更新を取り逃さないよう、左は変更レコードの旧値・追加・削除した節も、
//                  live-left は変更レコードごとの書き換えも数える
//   no-preference  対照。途中の値 building が見える（2026-11-22 に観察した今までの挙動）
// 設定は読み込み時に 1 回読むため、emulateMedia は goto より前に呼ぶ。出力には経路と件数だけを出す。
// 入力: FANDHE_WEB_TEST_DIR（TEST_HOOKS=1）。未設定・不在は失敗にする。
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import {
  launchBrowser, channelFromEnv, withServer, openPage, waitMounted, summarize,
} from './harness.mjs';

const BASE = '/fandhe-reduced-motion-left/';
const QUERY = '?fixture=ch0-3-links&start=s-1-5';
const RAW = '[data-testid="raw-trigger"]';
const CARD = 'cards/sample';
// 既存の行の印だけが変わる教材（試験の設定だけ）。開始点で KEEP を置き、1 段目で文字に出ない属性 note だけを変える。
const MARKS_QUERY = '?fixture=ch0-3-left-marks&start=s-1-5';
const KEEP = 'cards/keep';
let browser;

before(async () => {
  const dir = process.env.FANDHE_WEB_TEST_DIR;
  assert.ok(dir && fs.statSync(dir, { throwIfNoEntry: false })?.isDirectory(), 'FANDHE_WEB_TEST_DIR must point to a web directory built with TEST_HOOKS=1');
  browser = await launchBrowser({ channel: channelFromEnv() });
});

after(async () => {
  if (browser) await browser.close();
});

// 左の行（経路 → 文字）と、行とその子孫の全属性（data-mark・class など。印は属性にも出る）を変化のたびに記録する。
// live-left の書き換えも数える。
const WATCH = () => {
  // 行とあわせて、同じ時点の実行の状態（run-status の data-state）も控える。
  const state = () => document.querySelector('[data-testid="run-status"]')?.getAttribute('data-state') ?? null;
  const rows = () => [...document.querySelectorAll('[data-testid="shell-left"] [data-path]')];
  const attrs = (el) => [el, ...el.querySelectorAll('*')]
    .map((n) => `${n.tagName}[${[...n.attributes].map((a) => `${a.name}=${a.value}`).sort().join(' ')}]`).join('/');
  const snap = () => ({
    __state: state(),
    __attrs: Object.fromEntries(rows().map((el) => [el.getAttribute('data-path'), attrs(el)])),
    ...Object.fromEntries(rows()
      .map((el) => [el.getAttribute('data-path'), (el.textContent ?? '').replace(/\s+/g, ' ').trim()])),
  });
  window.__left = [snap()];
  // 実行の状態・左・live-left の変更を 1 つの observer で順序つきに受け、各レコードの時点の状態を復元する。
  // コールバックの時点の data-state を付けると、同じタスクの中で busy の間に書き換えてから idle に戻った変更も
  // idle に分類されるため。data-state の変更レコードの後の値は、次の変更レコードの旧値か、最後ならいまの値。
  const status = document.querySelector('[data-testid="run-status"]');
  const leftRoot = document.querySelector('[data-testid="shell-left"]');
  const live = document.querySelector('[data-testid="live-left"]');
  let cur = state();
  window.__states = [cur];
  window.__leftRecords = [];
  window.__liveLeft = 0;
  window.__liveLeftStates = [];
  window.__liveRecordStates = [];
  const nodeText = (n) => (n.nodeType === Node.ELEMENT_NODE ? n.outerHTML : (n.textContent ?? ''));
  const isState = (r) => r.type === 'attributes' && r.target === status && r.attributeName === 'data-state';
  // 追加・削除した節と、その部分木の中で sel に合う要素（親ごと差し替えたレコードも、配下の行・欄を拾う）。
  const moved = (r) => [...r.addedNodes, ...r.removedNodes].filter((n) => n.nodeType === Node.ELEMENT_NODE);
  const within = (r, sel) => moved(r).flatMap((n) => [...(n.matches(sel) ? [n] : []), ...n.querySelectorAll(sel)]);
  const LIVE = '[data-testid="live-left"]';
  new MutationObserver((records) => {
    const stateRecords = records.filter(isState);
    for (const r of records) {
      if (isState(r)) {
        const next = stateRecords[stateRecords.indexOf(r) + 1];
        cur = next ? next.oldValue : state();
        if (window.__states[window.__states.length - 1] !== cur) window.__states.push(cur);
      } else if (live.contains(r.target) || within(r, LIVE).length > 0) {
        // 削除だけのレコード（通知の消去）も含めて、書き換えた時点の状態を控える。
        window.__liveRecordStates.push(cur);
        // 書き換えの回数は、文字の節の差し替え（追加の節）と値の変更（characterData）で数える。
        if (r.type === 'characterData' || r.addedNodes.length > 0) {
          window.__liveLeft += 1;
          window.__liveLeftStates.push(cur);
        }
      }
      if (leftRoot.contains(r.target) || within(r, '[data-testid="shell-left"]').length > 0) {
        // 同じタスクの中の複数の更新は 1 回のコールバックにまとまるため、旧値と追加・削除した節の文字・属性も控える。
        const parts = [r.oldValue ?? '', ...[...r.addedNodes, ...r.removedNodes].map(nodeText)];
        if (r.type === 'attributes') parts.push(`${r.attributeName}=${r.target.getAttribute(r.attributeName)}`);
        // 行の内側の変更は対象の祖先から、行そのものや一覧の親ごとの追加・削除は追加・削除した部分木から、行の経路を
        // 求める（1 つのレコードが複数の行に当たれば、行ごとに控える）。
        const inner = (r.target.nodeType === Node.ELEMENT_NODE ? r.target : r.target.parentElement)?.closest('[data-path]');
        const rows = inner ? [inner] : within(r, '[data-path]');
        const paths = rows.length > 0 ? rows.map((el) => el.getAttribute('data-path')) : [null];
        for (const path of paths) window.__leftRecords.push({ state: cur, path, text: parts.join('\n') });
      }
    }
    if (records.some((r) => !isState(r))) window.__left.push(snap());
  }).observe(document.body, {
    childList: true, subtree: true, characterData: true, attributes: true, characterDataOldValue: true, attributeOldValue: true,
  });
};

// 観察の対照: 同じタスクの中で data-state を busy にし、左の行の親と live-left の親を同じ写しに差し替えてから元に戻し、
// idle に戻す。部分木ごとの差し替えでも、busy の時点の行・live-left の書き換えとして記録されることを確かめる。
const PROBE = () => {
  const status = document.querySelector('[data-testid="run-status"]');
  const swap = (el) => { const copy = el.cloneNode(true); el.replaceWith(copy); copy.replaceWith(el); };
  const before = status.getAttribute('data-state');
  status.setAttribute('data-state', 'busy');
  swap(document.querySelector('[data-testid="shell-left"] [data-path]').parentElement);
  swap(document.querySelector('[data-testid="live-left"]').parentElement);
  status.setAttribute('data-state', before);
};

async function run(srv, motion, query = QUERY, { probe = false } = {}) {
  const { page, context, rec } = await openPage(browser, { origin: srv.origin, viewport: { width: 1280, height: 900 } });
  await page.emulateMedia({ reducedMotion: motion });
  await page.goto(`${srv.url}${query}`);
  await waitMounted(page);
  await page.evaluate(WATCH);
  await page.evaluate(([sel, json]) => {
    const el = document.querySelector(sel);
    el.setAttribute('data-payload', json);
    el.click();
  }, [RAW, JSON.stringify({ input: { command: '/make-card sample' } })]);
  // 記録した状態の列で、busy を経て idle に戻ったことを判定する。
  const done = () => page.evaluate(() => {
    const i = window.__states.indexOf('busy');
    return i >= 0 && window.__states.indexOf('idle', i) > i;
  });
  const deadline = Date.now() + 20000;
  while (!(await done())) {
    const states = await page.evaluate(() => window.__states);
    assert.ok(Date.now() < deadline, `processing did not finish (states=${JSON.stringify(states)})`);
    await new Promise((r) => setTimeout(r, 20));
  }
  const sawBusy = true;
  if (probe) {
    await page.evaluate(() => { window.__leftRecords = []; window.__liveRecordStates = []; });
    await page.evaluate(PROBE);
    await page.evaluate(() => new Promise((r) => setTimeout(r, 0)));
  }
  const seq = await page.evaluate(() => window.__left);
  const liveLeft = await page.evaluate(() => window.__liveLeft);
  const liveLeftStates = await page.evaluate(() => window.__liveLeftStates);
  const leftRecords = await page.evaluate(() => window.__leftRecords);
  // 処理中（busy）の時点に live-left を書き換えたレコード（消去を含む）の数。
  const liveBusyRecords = (await page.evaluate(() => window.__liveRecordStates)).filter((st) => st === 'busy').length;
  // 変更レコードの旧値・追加・削除した節のどこかに途中の値 building が出た回数と、処理中（busy）の時点に
  // KEEP の行・いずれかの行（data-path の内側）が変わったレコードの数。行の外（受け付けた入力の数の隠れた欄など）は数えない。
  const recordsBuilding = leftRecords.filter((r) => r.text.includes('building')).length;
  const keepBusyRecords = leftRecords.filter((r) => r.state === 'busy' && r.path === KEEP).length;
  const busyRowRecords = leftRecords.filter((r) => r.state === 'busy' && r.path !== null).length;
  // 処理中（busy）の時点の左にカードが出ていた回数。
  const shownWhileBusy = seq.filter((x) => x.__state === 'busy' && x[CARD] !== undefined).length;
  const values = [];
  for (const s of seq) {
    const v = s[CARD] ?? null;
    if (values[values.length - 1] !== v) values.push(v);
  }
  // 処理中（busy）の時点の左（文字と属性）が、処理の前の左と違った回数。既存の行の印だけの変化もここで数える。
  const { __state: _s, ...first } = seq[0];
  const same = (x) => {
    const { __state: _t, ...rest } = x;
    return JSON.stringify(rest) === JSON.stringify(first);
  };
  const busyDiffers = seq.filter((x) => x.__state === 'busy' && !same(x)).length;
  // 処理中の時点で、既存の行 KEEP の属性が処理の前と違った回数。
  const keepBusyDiffers = seq
    .filter((x) => x.__state === 'busy' && (x.__attrs[KEEP] ?? null) !== (first.__attrs[KEEP] ?? null)).length;
  // 既存の行 KEEP の属性の列（連続する同じ値はまとめる）と、文字の列。
  const keepAttrs = [];
  const keepTexts = [];
  for (const x of seq) {
    const a = x.__attrs[KEEP] ?? null;
    if (keepAttrs[keepAttrs.length - 1] !== a) keepAttrs.push(a);
    const t = x[KEEP] ?? null;
    if (keepTexts[keepTexts.length - 1] !== t) keepTexts.push(t);
  }
  // 記録の最初（送信の前）の時点に既存の行 KEEP があったか。
  const keepAtStart = Object.hasOwn(first.__attrs, KEEP);
  const s = summarize(rec);
  await context.close();
  return {
    sawBusy, values, liveLeft, liveLeftStates, shownWhileBusy, busyDiffers, keepBusyDiffers, keepAtStart, keepAttrs, keepTexts,
    recordsBuilding, keepBusyRecords, busyRowRecords, liveBusyRecords,
    errors: s.pageErrors + s.csp,
  };
}

test('reduce: 処理中は左に途中の値を出さず、処理中でなくなった時点で 1 回だけ描く（EVT-19）', { timeout: 120000 }, async () => {
  await withServer({ dir: process.env.FANDHE_WEB_TEST_DIR, base: BASE }, async (srv) => {
    const r = await run(srv, 'reduce');
    console.log(`diagnostic reduce: changes=${r.values.length - 1} liveLeft=${r.liveLeft} building=${r.recordsBuilding} busyRowRecords=${r.busyRowRecords} liveBusyRecords=${r.liveBusyRecords}`);
    assert.ok(r.sawBusy, '処理中を観察できなかった');
    assert.equal(r.values.length, 2, `カードの行は 1 回だけ変わる: ${r.values.length - 1} 回`);
    assert.equal(r.values[0], null, '処理の前はカードが無い');
    assert.ok(r.values[1]?.includes('saved') && !r.values[1].includes('building'), '処理中でなくなった時点の値 saved を描く');
    assert.equal(r.liveLeft, 1, '左の変化の要約の更新は 1 回');
    assert.equal(r.shownWhileBusy, 0, '処理中（busy）の時点の左にはカードが出ない');
    assert.equal(r.busyDiffers, 0, '処理中（busy）の時点の左は、文字も属性も処理の前と同じ');
    assert.equal(r.recordsBuilding, 0, '変更レコードの旧値・追加・削除した節にも途中の値 building が出ない');
    assert.equal(r.busyRowRecords, 0, '処理中（busy）の時点に行を書き換えたレコードが無い');
    assert.ok(r.liveLeftStates.every((st) => st !== 'busy'), `左の変化の要約は処理中に更新しない: ${JSON.stringify(r.liveLeftStates)}`);
    assert.equal(r.liveBusyRecords, 0, '処理中（busy）の時点に live-left を書き換えたレコード（消去を含む）が無い');
    assert.equal(r.errors, 0);
  });
});

test('対照 no-preference: 処理中に途中の値 building が左に出る', { timeout: 120000 }, async () => {
  await withServer({ dir: process.env.FANDHE_WEB_TEST_DIR, base: BASE }, async (srv) => {
    const r = await run(srv, 'no-preference');
    console.log(`diagnostic no-preference: changes=${r.values.length - 1} liveLeft=${r.liveLeft} building=${r.recordsBuilding} busyRowRecords=${r.busyRowRecords} liveBusyRecords=${r.liveBusyRecords}`);
    assert.ok(r.sawBusy);
    assert.ok(r.values.some((v) => v?.includes('building')), '途中の値が出る');
    assert.ok(r.shownWhileBusy > 0, '処理中（busy）の時点の左にカードが出る（観察の対照）');
    assert.ok(r.recordsBuilding > 0, '変更レコードにも途中の値 building が出る（観察の対照）');
    assert.ok(r.busyRowRecords > 0, '処理中（busy）の時点に行を書き換えたレコードがある（観察の対照）');
    assert.ok(r.liveBusyRecords > 0, '処理中（busy）の時点に live-left を書き換えたレコードがある（観察の対照）');
    assert.ok(r.values[r.values.length - 1]?.includes('saved'));
    assert.equal(r.errors, 0);
  });
});

test('reduce: 既存の行の印だけが変わる場面でも、処理中は行の属性を処理の前のまま保つ（EVT-19）', { timeout: 120000 }, async () => {
  await withServer({ dir: process.env.FANDHE_WEB_TEST_DIR, base: BASE }, async (srv) => {
    const r = await run(srv, 'reduce', MARKS_QUERY);
    console.log(`diagnostic reduce marks: keepAttrs=${r.keepAttrs.length - 1} keepTexts=${r.keepTexts.length - 1} busyDiffers=${r.busyDiffers} keepBusyDiffers=${r.keepBusyDiffers} keepBusyRecords=${r.keepBusyRecords} busyRowRecords=${r.busyRowRecords} liveLeft=${r.liveLeft}`);
    assert.ok(r.keepAtStart, '送信の前の時点に既存の行がある');
    assert.equal(r.keepBusyDiffers, 0, '処理中（busy）の時点の既存の行の属性は処理の前と同じ');
    assert.equal(r.keepBusyRecords, 0, '処理中（busy）の時点に既存の行を書き換えたレコードが無い');
    assert.equal(r.busyDiffers, 0, '処理中（busy）の時点の左は、文字も属性も処理の前と同じ');
    assert.equal(r.keepAttrs.length, 2, '既存の行の属性は処理中でなくなった時点で 1 回だけ変わる');
    assert.equal(r.liveLeft, 1, '左の変化の要約の更新は 1 回');
    assert.equal(r.errors, 0);
  });
});

test('対照 no-preference: 既存の行の印が処理中に変わり、属性の比較で見つかる', { timeout: 120000 }, async () => {
  await withServer({ dir: process.env.FANDHE_WEB_TEST_DIR, base: BASE }, async (srv) => {
    const r = await run(srv, 'no-preference', MARKS_QUERY);
    console.log(`diagnostic no-preference marks: keepAttrs=${r.keepAttrs.length - 1} keepTexts=${r.keepTexts.length - 1} busyDiffers=${r.busyDiffers} keepBusyDiffers=${r.keepBusyDiffers} keepBusyRecords=${r.keepBusyRecords} busyRowRecords=${r.busyRowRecords} liveLeft=${r.liveLeft}`);
    assert.ok(r.keepAtStart, '送信の前の時点に既存の行がある');
    assert.ok(r.keepAttrs.length >= 2, `既存の行の属性が変わる: ${r.keepAttrs.length - 1} 回`);
    assert.ok(r.keepBusyDiffers > 0, '処理中（busy）の時点で既存の行の属性が処理の前と違う（観察の対照）');
    assert.ok(r.keepBusyRecords > 0, '処理中（busy）の時点に既存の行を書き換えたレコードがある（観察の対照）');
    assert.equal(r.errors, 0);
  });
});

test('観察の対照: 部分木ごとの差し替えも、その時点の状態つきで行・live-left の書き換えとして記録する', { timeout: 120000 }, async () => {
  await withServer({ dir: process.env.FANDHE_WEB_TEST_DIR, base: BASE }, async (srv) => {
    const r = await run(srv, 'reduce', MARKS_QUERY, { probe: true });
    console.log(`diagnostic probe: busyRowRecords=${r.busyRowRecords} keepBusyRecords=${r.keepBusyRecords} liveBusyRecords=${r.liveBusyRecords}`);
    assert.ok(r.keepBusyRecords > 0, '親ごと差し替えた行が busy の時点の書き換えとして記録される');
    assert.ok(r.liveBusyRecords > 0, '親ごと差し替えた live-left が busy の時点の書き換えとして記録される');
  });
});
