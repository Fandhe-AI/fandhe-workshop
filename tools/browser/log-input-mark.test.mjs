// 右のログで、自分の入力の行が入力の種類によらず同じ印で示され、応答の行と見分けられることの画面の試験（#2523）。
//
// 呼び出し元は `make test-browser`（scripts/test-browser.sh）である。試験の設定（TEST_HOOKS=1）の `?fixture=ch0-3-chapters&start=s-1-1` を開き、
// 入力欄からコマンド（`/help`）と文章（`テスト`）を送って、受付の行（data-kind="received"）を command と text の 2 種類出し、次を確かめる。
//   M1 受付の行はどれも、左に「›」の印（`::before` の content）を持ち、印の content・色・太さ・位置が種類によらず同じ
//   M2 受付の行以外（拒否・応答など）は印を持たず、本文の左端が受付の行の本文の左端とそろう（印の列だけ受付の行が左へ出る）
//   M3 受付の行の前の余白は、受付の行以外の前の余白より広い（色の差だけに頼らず、余白でも入力の行を区切る）
//   共通 ページ内のエラー・CSP 違反が 0 件。CSP あり・なしで流す
// 範囲外: 読み上げ（印は代替の文字を空にしており、読み上げに出ないことは支援技術の人の確認）・選択肢・承認・画面操作の受付の行
// （同じ規則 `li[data-kind="received"]` が当たる。本試験は入力欄から送れる 2 種類で見る）。
// 入力: FANDHE_WEB_TEST_DIR（TEST_HOOKS=1）。未設定・不在は skip にせず失敗にする。
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import {
  launchBrowser, channelFromEnv, withServer, withCspMode, openPage, summarize, waitMounted,
} from './harness.mjs';

const BASE = '/fandhe-log-input-mark/';
const QUERY = '?fixture=ch0-3-chapters&start=s-1-1';
const DRAFT = '[data-testid="draft-input"]';
const ROWS = '[data-testid="part-log-list"] > li';
let browser;

before(async () => {
  const dir = process.env.FANDHE_WEB_TEST_DIR;
  assert.ok(dir && fs.statSync(dir, { throwIfNoEntry: false })?.isDirectory(), 'FANDHE_WEB_TEST_DIR must point to a web directory built with TEST_HOOKS=1');
  browser = await launchBrowser({ channel: channelFromEnv() });
});

after(async () => {
  if (browser) await browser.close();
});

// ログの各行の印（::before）と本文の左端・前の余白を写す。本文の左端は、行の最初の文字の矩形の左端で測る。
function readRows(rows) {
  return rows.map((li) => {
    const mark = getComputedStyle(li, '::before');
    const walker = document.createTreeWalker(li, NodeFilter.SHOW_TEXT, { acceptNode: (n) => (n.data.trim() ? NodeFilter.FILTER_ACCEPT : NodeFilter.FILTER_SKIP) });
    const first = walker.nextNode();
    let textLeft = null;
    if (first) {
      const r = document.createRange();
      r.setStart(first, first.data.search(/\S/));
      r.setEnd(first, first.data.search(/\S/) + 1);
      textLeft = r.getBoundingClientRect().left;
    }
    return {
      kind: li.dataset.kind ?? '',
      input: li.dataset.input ?? '',
      content: mark.content,
      color: mark.color,
      weight: mark.fontWeight,
      markLeft: li.getBoundingClientRect().left + parseFloat(getComputedStyle(li).paddingLeft) + parseFloat(mark.marginLeft || '0'),
      textLeft,
      marginTop: parseFloat(getComputedStyle(li).marginTop),
    };
  });
}

for (const csp of [true, false]) {
  const mode = `CSP ${csp ? 'あり' : 'なし'}`;
  test(`M1〜M3: 自分の入力の行は種類によらず同じ印で、応答の行と見分けられる（${mode}）`, { timeout: 120000 }, async () => {
    await withCspMode({ dir: process.env.FANDHE_WEB_TEST_DIR, csp }, (d) => withServer({ dir: d, base: BASE }, async (srv) => {
      const { page, context, rec } = await openPage(browser, { origin: srv.origin, viewport: { width: 1280, height: 800 } });
      try {
        await page.goto(`${srv.url}${QUERY}`);
        await waitMounted(page);
        for (const draft of ['/help', 'テスト']) {
          await page.fill(DRAFT, draft);
          await page.press(DRAFT, 'Enter');
        }
        await page.waitForFunction((s) => {
          const inputs = [...document.querySelectorAll(s)].filter((li) => li.dataset.kind === 'received').map((li) => li.dataset.input);
          return inputs.includes('command') && inputs.includes('text') && document.querySelectorAll(s).length > inputs.length;
        }, ROWS, { timeout: 30000 });
        const rows = await page.$$eval(ROWS, readRows);
        const received = rows.filter((r) => r.kind === 'received');
        const others = rows.filter((r) => r.kind !== 'received');
        const detail = JSON.stringify(rows);
        // 空振りの防止: 比べる 2 種類の受付の行と、受付以外の行がある。
        assert.ok(received.some((r) => r.input === 'command') && received.some((r) => r.input === 'text'), detail);
        assert.ok(others.length > 0, detail);
        // M1
        for (const r of received) {
          assert.match(r.content, /›/, `received row has the mark: ${detail}`);
          for (const k of ['content', 'color', 'weight', 'markLeft', 'textLeft']) {
            assert.equal(r[k], received[0][k], `received rows share ${k}: ${detail}`);
          }
        }
        // M2
        for (const r of others) {
          assert.equal(r.content, 'none', `non-received row has no mark: ${detail}`);
          assert.equal(r.textLeft, received[0].textLeft, `text left edges align: ${detail}`);
        }
        assert.ok(received[0].markLeft < received[0].textLeft, `the mark sits left of the text: ${detail}`);
        // M3（先頭の行は前に行が無いので除く）
        const later = rows.slice(1);
        const gapIn = Math.min(...later.filter((r) => r.kind === 'received').map((r) => r.marginTop));
        const gapOut = Math.max(...later.filter((r) => r.kind !== 'received').map((r) => r.marginTop));
        assert.ok(gapIn > gapOut, `received rows have a wider gap above: ${detail}`);
        const s = summarize(rec);
        assert.equal(s.pageErrors, 0, JSON.stringify(s));
        assert.equal(s.csp, 0, JSON.stringify(s));
      } finally {
        await context.close();
      }
    }));
  });
}
