// 動きを抑える設定で、処理中の左の成果物に途中の値を出さず、処理中でなくなった時点で 1 回だけ描く試験
// （EVT-19・A11Y-29。#984 の決定。区間は RunState.busy が Some の間、結果は処理中でなくなった時点の世界状態）。
//
// 呼び出し元は `make test-browser`（scripts/test-browser.sh）である。試験の設定（TEST_HOOKS=1）の `?fixture=ch0-3-links&start=s-1-5` を
// 幅 1280px で開き（左が見える）、st-1-5（4 段。2 段目でカード cards/sample を building で置き、4 段目で saved にする）へ
// `/make-card sample` を送り、MutationObserver の変更レコードごとに左の行（data-path）と live-left の書き換えを記録する。
//   reduce         処理中はカードの行を書き換えず、処理中でなくなった時点の 1 レコードで saved の行を描く。途中の値 building が 0 回。
//                  live-left の書き換えは 1 回で、処理中に書き換えたレコード（消去を含む）が 0 件
//   no-preference  対照。途中の値 building が見え、処理中に行・live-left を書き換える（2026-11-22 に観察した今までの挙動）
//   印だけの場面   `?fixture=ch0-3-left-marks&start=s-1-5`。既存の行 cards/keep の文字に出ない属性だけが変わる
// 観察の数え方（各レコードの時点の状態の復元・対象を毎回 document から引き直すこと・レコードごとに数えること・観察の対照）は
// docs/testing.md 5.564 の「観察」1〜5 だけに書き、ここは指すだけにする。作りは fast-forward-toggle.test.mjs の OBSERVE・PROBES と同じ。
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

// 観察（5.564 の「観察」1〜4）。変更レコードごとに、その時点の状態を復元して数える。対象は毎回 document から引き直し、
// 開始の時点の要素を保持しない。`naive` は規則を外した数え方（開始の時点の要素を保持する・コールバックの時点の値の列から
// 連続する同じ値を除く）で、観察の対照（5.564 の「観察」5）が規則を外すと落ちることを確かめるためだけに持つ。
const WATCH = () => {
  const RUN_SEL = '[data-testid="run-status"]';
  const LEFT_SEL = '[data-testid="shell-left"]';
  const LIVE_SEL = '[data-testid="live-left"]';
  const CARD_SEL = '[data-testid="shell-left"] [data-path="cards/sample"]';
  // 記録には追加・削除した全ノード（文字の節を含む）を、対象を探すには要素だけを使う。
  const nodes = (r) => [...r.addedNodes, ...r.removedNodes];
  const elems = (r) => nodes(r).filter((n) => n.nodeType === 1);
  const within = (r, sel) => elems(r).flatMap((n) => [...(n.matches(sel) ? [n] : []), ...n.querySelectorAll(sel)]);
  const el = (r) => (r.target.nodeType === 1 ? r.target : r.target.parentElement);
  const hits = (r, sel) => !!el(r)?.closest(sel) || within(r, sel).length > 0;
  // 変更レコード i の後の、要素 e の data-state（後の変更レコードの旧値か、最後ならいまの値）。
  const after = (rs, i, e) => {
    const later = rs.slice(i + 1).find((x) => x.type === 'attributes' && x.target === e && x.attributeName === 'data-state');
    return later ? later.oldValue : e.getAttribute('data-state');
  };
  const pathOf = (r) => {
    const inner = el(r)?.closest('[data-path]');
    const rows = inner ? [inner] : within(r, '[data-path]');
    // 同じ行の差し替え（追加と削除の両方に同じ経路）は 1 レコード 1 件にする。
    return rows.length > 0 ? [...new Set(rows.map((e) => e.getAttribute('data-path')))] : [null];
  };
  const held = { run: document.querySelector(RUN_SEL), live: document.querySelector(LIVE_SEL), left: document.querySelector(LEFT_SEL) };
  let cur = held.run?.getAttribute('data-state') ?? null;
  const cardNow = () => document.querySelector(CARD_SEL)?.outerHTML ?? null;
  const o = {
    states: [cur], left: [], live: [],
    start: [...document.querySelectorAll(`${LEFT_SEL} [data-path]`)].map((e) => e.getAttribute('data-path')),
    naive: { states: [cur], left: [], live: 0, cardSeq: [cardNow()] },
  };
  window.__mo = o;
  let batch = 0;
  new MutationObserver((rs) => {
    batch += 1;
    rs.forEach((r, i) => {
      if (r.type === 'attributes' && r.attributeName === 'data-state' && r.target.matches?.(RUN_SEL)) {
        cur = after(rs, i, r.target);
      } else {
        const added = [...r.addedNodes].filter((n) => n.nodeType === 1)
          .flatMap((n) => [...(n.matches(RUN_SEL) ? [n] : []), ...n.querySelectorAll(RUN_SEL)]);
        if (added.length > 0) cur = after(rs, i, added[added.length - 1]);
      }
      if (o.states[o.states.length - 1] !== cur) o.states.push(cur);
      // live-left: 削除だけのレコード（通知の消去）も控え、書き換え（文字の節の追加・値の変更）を印で分ける。
      if (hits(r, LIVE_SEL)) o.live.push({ state: cur, write: r.type === 'characterData' || r.addedNodes.length > 0 });
      if (hits(r, LEFT_SEL)) {
        // 同じタスクの中の複数の更新は 1 回のコールバックにまとまるため、旧値と追加・削除した節の文字・属性も控える。
        const parts = [r.oldValue ?? '', ...nodes(r).map((n) => (n.nodeType === 1 ? n.outerHTML : (n.textContent ?? '')))];
        if (r.type === 'attributes') parts.push(`${r.attributeName}=${r.target.getAttribute(r.attributeName)}`);
        for (const path of pathOf(r)) o.left.push({ state: cur, path, batch, text: parts.join('\n') });
      }
      // 規則を外した数え方（開始の時点の要素を保持する）。
      if (r.target === held.run && r.attributeName === 'data-state') o.naive.states.push(held.run.getAttribute('data-state'));
      if (held.left?.contains(r.target)) o.naive.left.push(el(r)?.closest('[data-path]')?.getAttribute('data-path') ?? null);
      if (held.live?.contains(r.target)) o.naive.live += 1;
    });
    const card = cardNow();
    if (o.naive.cardSeq[o.naive.cardSeq.length - 1] !== card) o.naive.cardSeq.push(card);
  }).observe(document.body, {
    childList: true, subtree: true, characterData: true, attributes: true, characterDataOldValue: true, attributeOldValue: true,
  });
};

// 観察の対照（5.564 の「観察」5）。処理が終わった後の画面で、規則ごとに対象を書き換える。形は fast-forward-toggle.test.mjs の
// PROBES と同じで、runStatus は 5.544 の PROBE（行の親と live-left の親の差し替え）も兼ねる。
const PROBES = {
  // 規則 3: run-status を差し替え、新しい要素の data-state を busy にしてから、行の親と live-left の親を写しに差し替える。
  runStatus: () => {
    const run = document.querySelector('[data-testid="run-status"]');
    const copy = run.cloneNode(true);
    run.replaceWith(copy);
    copy.setAttribute('data-state', 'busy');
    for (const sel of ['[data-testid="shell-left"] [data-path="cards/sample"]', '[data-testid="live-left"]']) {
      const p = document.querySelector(sel).parentElement;
      p.replaceWith(p.cloneNode(true));
    }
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
  // 規則 1: 既存の行の文字の節を、同じタスクの中で building に差し替えてから saved に差し替える（追加・削除した文字の節も記録する）。
  text: () => {
    const row = document.querySelector('[data-testid="shell-left"] [data-path="cards/sample"]');
    const mid = document.createTextNode('building');
    document.createTreeWalker(row, NodeFilter.SHOW_TEXT).nextNode().replaceWith(mid);
    mid.replaceWith(document.createTextNode('saved'));
  },
};

// 開いて観察を始め、`/make-card sample` を送り、記録した状態の列で処理中を経て idle に戻るまで待つ（標本の時刻で打ち切らない）。
// `body` は待った後の page を受ける。
async function openAndSend(srv, motion, query, body) {
  const { page, context, rec } = await openPage(browser, { origin: srv.origin, viewport: { width: 1280, height: 900 } });
  await page.emulateMedia({ reducedMotion: motion });
  await page.goto(`${srv.url}${query}`);
  await waitMounted(page);
  await page.evaluate(WATCH);
  await page.evaluate(([sel, json]) => {
    const e = document.querySelector(sel);
    e.setAttribute('data-payload', json);
    e.click();
  }, [RAW, JSON.stringify({ input: { command: '/make-card sample' } })]);
  await page.waitForFunction(() => {
    const s = window.__mo.states;
    const i = s.indexOf('busy');
    return i >= 0 && s.indexOf('idle', i) > i;
  }, null, { timeout: 20000 });
  const out = await body(page);
  const s = summarize(rec);
  await context.close();
  return { ...out, errors: s.pageErrors + s.csp };
}

async function run(srv, motion, query = QUERY) {
  return openAndSend(srv, motion, query, async (page) => {
    const o = await page.evaluate(() => window.__mo);
    const card = await page.evaluate((p) => document.querySelector(`[data-testid="shell-left"] [data-path="${p}"]`)?.textContent ?? null, CARD);
    const states = (path) => o.left.filter((r) => r.path === path).map((r) => r.state);
    const keep = o.left.filter((r) => r.path === KEEP);
    return {
      card,
      cardStates: states(CARD),
      keepStates: states(KEEP),
      // 既存の行を書き換えたコールバックの数（同じタスクの中の描画は 1 回のコールバックにまとまる）。
      keepBatches: new Set(keep.map((r) => r.batch)).size,
      keepAtStart: o.start.includes(KEEP),
      // 変更レコードの旧値・追加・削除した節のどこかに途中の値 building が出た回数。
      recordsBuilding: o.left.filter((r) => r.text.includes('building')).length,
      // 処理中（busy）の時点にいずれかの行（data-path の内側と行そのもの）を書き換えたレコードの数。行の外は数えない。
      busyRowRecords: o.left.filter((r) => r.state === 'busy' && r.path !== null).length,
      liveWrites: o.live.filter((r) => r.write).length,
      liveBusyRecords: o.live.filter((r) => r.state === 'busy').length,
    };
  });
}

test('reduce: 処理中は左に途中の値を出さず、処理中でなくなった時点で 1 回だけ描く（EVT-19）', { timeout: 120000 }, async () => {
  await withServer({ dir: process.env.FANDHE_WEB_TEST_DIR, base: BASE }, async (srv) => {
    const r = await run(srv, 'reduce');
    console.log(`diagnostic reduce: card=${JSON.stringify(r.cardStates)} liveWrites=${r.liveWrites} building=${r.recordsBuilding} busyRowRecords=${r.busyRowRecords} liveBusyRecords=${r.liveBusyRecords}`);
    assert.deepEqual(r.cardStates, ['idle'], 'カードの行の描画は処理中でなくなった時点の 1 レコード');
    assert.ok(r.card?.includes('saved') && !r.card.includes('building'), '処理中でなくなった時点の値 saved を描く');
    assert.equal(r.recordsBuilding, 0, '変更レコードの旧値・追加・削除した節にも途中の値 building が出ない');
    assert.equal(r.busyRowRecords, 0, '処理中（busy）の時点に行を書き換えたレコードが無い');
    assert.equal(r.liveWrites, 1, '左の変化の要約の書き換えは 1 回');
    assert.equal(r.liveBusyRecords, 0, '処理中（busy）の時点に live-left を書き換えたレコード（消去を含む）が無い');
    assert.equal(r.errors, 0);
  });
});

test('対照 no-preference: 処理中に途中の値 building が左に出る', { timeout: 120000 }, async () => {
  await withServer({ dir: process.env.FANDHE_WEB_TEST_DIR, base: BASE }, async (srv) => {
    const r = await run(srv, 'no-preference');
    console.log(`diagnostic no-preference: card=${JSON.stringify(r.cardStates)} liveWrites=${r.liveWrites} building=${r.recordsBuilding} busyRowRecords=${r.busyRowRecords} liveBusyRecords=${r.liveBusyRecords}`);
    assert.ok(r.cardStates.includes('busy'), '処理中（busy）の時点にカードの行を書き換える（観察の対照）');
    assert.ok(r.recordsBuilding > 0, '変更レコードに途中の値 building が出る（観察の対照）');
    assert.ok(r.busyRowRecords > 0, '処理中（busy）の時点に行を書き換えたレコードがある（観察の対照）');
    assert.ok(r.liveBusyRecords > 0, '処理中（busy）の時点に live-left を書き換えたレコードがある（観察の対照）');
    assert.ok(r.card?.includes('saved'));
    assert.equal(r.errors, 0);
  });
});

test('reduce: 既存の行の印だけが変わる場面でも、処理中は行を書き換えない（EVT-19）', { timeout: 120000 }, async () => {
  await withServer({ dir: process.env.FANDHE_WEB_TEST_DIR, base: BASE }, async (srv) => {
    const r = await run(srv, 'reduce', MARKS_QUERY);
    console.log(`diagnostic reduce marks: keep=${JSON.stringify(r.keepStates)} keepBatches=${r.keepBatches} busyRowRecords=${r.busyRowRecords} liveWrites=${r.liveWrites}`);
    assert.ok(r.keepAtStart, '送信の前の時点に既存の行がある');
    assert.ok(r.keepStates.length > 0, '既存の行は書き換わる');
    assert.ok(r.keepStates.every((st) => st === 'idle'), '既存の行は処理中でなくなった時点にだけ書き換わる');
    assert.equal(r.keepBatches, 1, '既存の行の書き換えは 1 回のコールバックにまとまる（1 回だけ描く）');
    assert.equal(r.busyRowRecords, 0, '処理中（busy）の時点に行を書き換えたレコードが無い');
    assert.equal(r.liveWrites, 1, '左の変化の要約の書き換えは 1 回');
    assert.equal(r.errors, 0);
  });
});

test('対照 no-preference: 既存の行の印が処理中に変わる', { timeout: 120000 }, async () => {
  await withServer({ dir: process.env.FANDHE_WEB_TEST_DIR, base: BASE }, async (srv) => {
    const r = await run(srv, 'no-preference', MARKS_QUERY);
    console.log(`diagnostic no-preference marks: keep=${JSON.stringify(r.keepStates)} busyRowRecords=${r.busyRowRecords} liveWrites=${r.liveWrites}`);
    assert.ok(r.keepAtStart, '送信の前の時点に既存の行がある');
    assert.ok(r.keepStates.includes('busy'), '処理中（busy）の時点に既存の行を書き換えたレコードがある（観察の対照）');
    assert.equal(r.errors, 0);
  });
});

test('観察の対照: 規則 2〜4 を外した数え方では、差し替え・同じ内容の差し替えを取り逃す', { timeout: 120000 }, async () => {
  await withServer({ dir: process.env.FANDHE_WEB_TEST_DIR, base: BASE }, async (srv) => {
    await openAndSend(srv, 'reduce', QUERY, async (page) => {
      await page.waitForSelector(`[data-testid="shell-left"] [data-path="${CARD}"]`);
      const tick = () => page.evaluate(() => new Promise((r) => setTimeout(r, 0)));
      const reset = () => page.evaluate(() => {
        const o = window.__mo;
        o.left = []; o.live = []; o.naive.left = []; o.naive.live = 0;
        o.naive.cardSeq = [o.naive.cardSeq[o.naive.cardSeq.length - 1]];
      });
      const cards = (o) => o.left.filter((r) => r.path === CARD).map((r) => r.state);
      // 規則 2
      await reset();
      await page.evaluate(PROBES.same);
      await tick();
      let o = await page.evaluate(() => window.__mo);
      assert.deepEqual(cards(o), ['idle'], '規則 2: 同じ内容の差し替えを数える');
      assert.equal(o.naive.cardSeq.length, 1, '規則 2 を外すと取り逃す');
      // 規則 4
      await page.evaluate(PROBES.replace);
      await tick();
      await reset();
      await page.evaluate(PROBES.rewrite);
      await tick();
      o = await page.evaluate(() => window.__mo);
      assert.ok(cards(o).length === 1 && o.live.length === 1, `規則 4: 差し替えの後の書き換えを数える ${JSON.stringify(cards(o))} ${o.live.length}`);
      assert.deepEqual([o.naive.left.length, o.naive.live], [0, 0], '規則 4 を外すと取り逃す');
      // 規則 3
      await reset();
      await page.evaluate(PROBES.runStatus);
      await tick();
      o = await page.evaluate(() => window.__mo);
      assert.ok(cards(o).length > 0 && cards(o).every((st) => st === 'busy'), `規則 3: 差し替えた run-status の busy の時点の行の書き換えとして数える ${JSON.stringify(cards(o))}`);
      assert.ok(o.live.length > 0 && o.live.every((x) => x.state === 'busy'), '規則 3: 親ごと差し替えた live-left も busy の時点として数える');
      assert.equal(o.naive.states[o.naive.states.length - 1], 'idle', '規則 3 を外すと busy を取り逃す');
      // 規則 1（文字の節の差し替え）
      await reset();
      await page.evaluate(PROBES.text);
      await tick();
      o = await page.evaluate(() => window.__mo);
      const mid = o.left.filter((r) => r.path === CARD && r.text.includes('building')).length;
      assert.equal(mid, 2, `規則 1: 追加・削除した文字の節の途中の値 building を数える ${mid}`);
      return {};
    });
  });
});
