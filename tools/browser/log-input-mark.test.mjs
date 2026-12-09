// 右のログで、自分の入力の行が入力の種類によらず同じ印で示され、応答の行と見分けられることの画面の試験（#2523）。
//
// 呼び出し元は `make test-browser`（scripts/test-browser.sh）である。試験の設定（TEST_HOOKS=1）で次の 2 場面を開き、受付の行
// （data-kind="received"）を複数の種類出して、次を確かめる。
//   入力欄 `?fixture=ch0-3-chapters&start=s-1-1` でコマンド（`/help`）と文章（`テスト`）を送る（command・text）
//   部品 `?fixture=reload-points` の st-1〜st-4 を進め、承認・選択肢のボタンを押し、確認を画面操作で送る（choice・approval・ui を含む）
//   M1 受付の行はどれも、左に「›」の印（`::before` の content）を持ち、印の content・色・太さ・位置が種類によらず同じ
//   M2 受付の行以外（拒否・応答など）は印を持たず、本文の左端が受付の行の本文の左端とそろう（印の列だけ受付の行が左へ出る）
//   M3 受付の行の前の余白は、受付の行以外の前の余白より広い（色の差だけに頼らず、余白でも入力の行を区切る）
//   共通 ページ内のエラー・CSP 違反が 0 件。CSP あり・なしで流す
// 範囲外: 読み上げ（印は代替の文字を空にしており、読み上げに出ないことは支援技術の人の確認）。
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

const T = 30000;
const INPUT_PORTS = '?fixture=reload-points';
const SUBMIT = '[data-testid="submit-input"]';
const RAW = '[data-testid="raw-trigger"]';
const CHOICE = '[data-testid="choice-btn"]';
const NEXT_STEP = '[data-testid="next-step"]';

// 現在の Step が `uid` で、`status`（省略は入ったばかり）で、処理中でないのを待つ。
const at = (page, uid, status) => page.waitForFunction(([u, st]) => {
  const e = JSON.parse(window.__fandheTest.stateJson()).engine;
  return e.current === u && (e.stateWithoutLog.run.slices.main?.status?.[u] ?? 'entered') === st
    && window.__fandheTest.nextTick() === 'null';
}, [uid, status ?? 'entered'], { timeout: T });

// 確認の point_at を試験用の口で送る（受付の行は ui。行のクリックは本試験の対象外）。
async function sendUi(page, n) {
  const payload = JSON.stringify({ input: { ui: { view: 'v-files', path: `notes/n${n}` } } });
  await page.evaluate(([sel, p]) => {
    const el = document.querySelector(sel);
    el.setAttribute('data-payload', p);
    el.click();
  }, [RAW, payload]);
}

// 入力欄から command と text を送る。
async function viaInput(page) {
  for (const draft of ['/help', 'テスト']) {
    await page.fill(DRAFT, draft);
    await page.press(DRAFT, 'Enter');
  }
  return ['command', 'text'];
}

// reload-points の st-1〜st-4 を進め、5 種類すべての受付の行を出す（手順は input-ports.test.mjs の runPorts と同じ）。
async function viaParts(page) {
  await at(page, 'main/st-1');
  await page.fill(DRAFT, '/make-note note-1');
  await page.click(SUBMIT);
  await at(page, 'main/st-1', 'accepted');
  await sendUi(page, 1);
  await at(page, 'main/st-2');
  await page.fill(DRAFT, 'メモ 2');
  await page.click(SUBMIT);
  await at(page, 'main/st-2', 'accepted');
  await page.click(`${CHOICE}[data-choice="opt-a"]`);
  await page.click(NEXT_STEP, { timeout: T });
  await at(page, 'main/st-3');
  await page.getByRole('button', { name: 'はい', exact: true }).click();
  await at(page, 'main/st-3', 'accepted');
  await sendUi(page, 3);
  await at(page, 'main/st-4');
  await page.click(`${CHOICE}[data-choice="opt-a"]`);
  await page.click(NEXT_STEP, { timeout: T });
  await at(page, 'main/st-5');
  return ['command', 'text', 'choice', 'approval', 'ui'];
}

const SCENES = [
  { name: '入力欄の command・text', query: QUERY, run: viaInput },
  { name: '選択肢・承認のボタン', query: INPUT_PORTS, run: viaParts },
];

for (const scene of SCENES) {
  for (const csp of [true, false]) {
    const mode = `CSP ${csp ? 'あり' : 'なし'}`;
    test(`M1〜M3: 自分の入力の行は種類によらず同じ印で、応答の行と見分けられる（${scene.name}・${mode}）`, { timeout: 120000 }, async () => {
      await withCspMode({ dir: process.env.FANDHE_WEB_TEST_DIR, csp }, (d) => withServer({ dir: d, base: BASE }, async (srv) => {
        const { page, context, rec } = await openPage(browser, { origin: srv.origin, viewport: { width: 1280, height: 800 } });
        try {
          await page.goto(`${srv.url}${scene.query}`);
          await waitMounted(page);
          const kinds = await scene.run(page);
          await page.waitForFunction(([s, ks]) => {
            const inputs = [...document.querySelectorAll(s)].filter((li) => li.dataset.kind === 'received').map((li) => li.dataset.input);
            return ks.every((k) => inputs.includes(k)) && document.querySelectorAll(s).length > inputs.length;
          }, [ROWS, kinds], { timeout: T });
          const rows = await page.$$eval(ROWS, readRows);
          const received = rows.filter((r) => r.kind === 'received');
          const others = rows.filter((r) => r.kind !== 'received');
          const detail = JSON.stringify(rows);
          // 空振りの防止: 比べる種類の受付の行と、受付以外の行がある。
          for (const k of kinds) assert.ok(received.some((r) => r.input === k), `received row of ${k}: ${detail}`);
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
          // M3（先頭の行は前に行が無いので除く。比べる両側が空だと Math.min・max が空振りするため、先に数を確かめる）
          const later = rows.slice(1);
          const gapsIn = later.filter((r) => r.kind === 'received').map((r) => r.marginTop);
          const gapsOut = later.filter((r) => r.kind !== 'received').map((r) => r.marginTop);
          assert.ok(gapsIn.length > 0 && gapsOut.length > 0, `both kinds of rows follow another row: ${detail}`);
          assert.ok(Math.min(...gapsIn) > Math.max(...gapsOut), `received rows have a wider gap above: ${detail}`);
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
