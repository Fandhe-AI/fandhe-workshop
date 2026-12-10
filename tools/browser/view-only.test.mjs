// 表示だけで開いた履歴の動作のブラウザでの確認（VER-8。TASK-176 1/2。#732）。
//
// 呼び出し元は `make test-browser`（scripts/test-browser.sh）である。履歴と開く側の教材は version-histories と同じ
// （FANDHE_VERSION_HISTORIES_DIR。表は testdata/version-histories/expectations.json を直接読む）。
//
// 確かめること（CSP あり・なしの両方）:
//   - 読み込み（V-iii-1。教材内容の主版違い）: 結果が view_only で `viewOnly` が理由のコードになり、通知欄（view-only-notice）に
//     コードを含む文が出る。実行環境の差し替えは 0 回のまま
//   - 入力（入力欄への打鍵・Enter・送信ボタン）・保存（raw の save）・停止（raw の stop・Esc）を送っても、
//     状態・ログ・世代・下書きが変わらず、入力欄の値も空のまま（打った文字が DOM に残らない）
//   - 同じ操作を、復習画面を開いたままでも送る。メニューの中で押しても何も起きない削除だけが無効で理由の文が見え、書き出し・読み込みは使える
//   - 起動時の復元（保存先に同じ主版違いの履歴を置いて再読み込み）でも同じ。保存先の値は書き換わらない
//   - 外部への要求・CSP 違反・ページのエラー・dialog・popup が 0 件
// 保存領域の不変と書き出しの一致の正式な試験は TASK-335（view-only-storage.test.mjs）である。ここは操作が何も変えないことを確かめる。
// 通知の文は crates/web/src/view_only_notice.rs（仮置き。最終の文面は TASK-549・TASK-534）。
// 失敗の文には行 ID・件数・真偽・固定のコードだけを出す（履歴の中身を出さない）。
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import {
  launchBrowser, channelFromEnv, withServer, withCspMode, openPage, waitMounted, summarize, openHistory, closeMenu, sendBehindReview,
} from './harness.mjs';

const BASE = '/fandhe-view-only/';
const FILE_INPUT = '[data-testid="history-file"]';
const RAW = '[data-testid="raw-trigger"]';
const NOTICE = '[data-testid="view-only-notice"]';
const INPUT = '[data-testid="draft-input"]';
const SUBMIT = '[data-testid="submit-input"]';
const OPERATION = '/make-note second-note';
const PACK = 'min-3step';
const START = 's-1';
const TABLE_PATH = path.join(path.dirname(fileURLToPath(import.meta.url)), '..', '..', 'testdata', 'version-histories', 'expectations.json');

let browser;
let historiesDir;
let table;

before(async () => {
  for (const name of ['FANDHE_WEB_DIR', 'FANDHE_WEB_TEST_DIR', 'FANDHE_VERSION_HISTORIES_DIR']) {
    const dir = process.env[name];
    assert.ok(dir && fs.statSync(dir, { throwIfNoEntry: false })?.isDirectory(), `${name} must point to a directory`);
  }
  historiesDir = process.env.FANDHE_VERSION_HISTORIES_DIR;
  table = JSON.parse(fs.readFileSync(TABLE_PATH, 'utf8'));
  browser = await launchBrowser({ channel: channelFromEnv() });
});

after(async () => {
  if (browser) await browser.close();
});

const call = (page, fn, ...args) => page.evaluate(([f, a]) => window.__fandheTest[f](...a), [fn, args]);
const engine = async (page) => JSON.parse(await call(page, 'stateJson')).engine;

async function settle(page) {
  await page.waitForFunction(() => window.__fandheTest.nextTick() === 'null', null, { timeout: 15000 });
}

function assertQuiet(rec, label) {
  const s = summarize(rec);
  assert.equal(s.external, 0, `${label}: no external request`);
  assert.equal(s.csp, 0, `${label}: no CSP violation`);
  assert.equal(s.pageErrors, 0, `${label}: no page error`);
  assert.equal(s.dialogs, 0, `${label}: no dialog`);
  assert.equal(s.popups, 0, `${label}: no popup`);
}

async function sendRaw(page, op) {
  await page.evaluate(([sel, json]) => {
    const el = document.querySelector(sel);
    el.setAttribute('data-payload', json);
    el.click();
  }, [RAW, JSON.stringify(op)]);
}

// 状態・ログ・世代の指紋（真偽の比較にだけ使い、内容は出さない）。
const fingerprint = (e) => JSON.stringify({ s: e.stateWithoutLog, l: e.log, g: e.generation, c: e.current });

// 復習画面を開いたまま操作を送っても何も変わらず、メニューの中では削除だけが無効に見えることを確かめる。
async function assertReviewFrozen(page, label) {
  const before = fingerprint(await engine(page));
  const same = async (name) => {
    await settle(page);
    assert.equal(fingerprint(await engine(page)) === before, true, `${label}: ${name} changed nothing`);
    assert.equal(await page.locator(INPUT).inputValue(), '', `${label}: ${name} left the input empty`);
  };
  await sendBehindReview(page, OPERATION, same);
  for (const control of ['save', 'stop']) {
    await sendRaw(page, { control });
    await same(`review raw-${control}`);
  }
  await openHistory(page);
  const remove = page.locator('[data-testid="shell-delete"]');
  assert.equal(await remove.isDisabled(), true, `${label}: delete is disabled`);
  assert.equal(await page.locator('.sh-history-delete > p').isVisible(), true, `${label}: the reason is shown in words`);
  assert.equal(await page.locator('[data-testid="top-menu"] :is(button, input):disabled').count(), 1, `${label}: only delete is disabled`);
  await closeMenu(page);
}

// 4 種の操作を送り、どれも状態・ログ・世代を変えず、入力欄の値が空のままであることを確かめる。
// 表示だけで開くと、知らせつきの復習画面がすぐ開く（#1111）。「教材に戻る」で教材の画面に戻る。
async function assertReviewThenBack(page, label, { oldLink }) {
  const notice = page.locator('[data-testid="review-screen"] [data-mode="view_only"]');
  assert.equal(await notice.isVisible(), true, `${label}: the review screen opens with the notice`);
  // 記録の主版が開く版より古いときだけ、旧版の URL へのリンクが付く（REVIEW-8。試験の本体は versioned-url）。
  const link = notice.locator('a[data-testid="review-old-version"]');
  const text = '前の版の教材で作った記録です。見るだけで、続きはできません。';
  // 旧版の有無の案内は、リンクがあれば「無いときは開けない」、無ければ「続きを開ける版が無い」（#1115）。
  const expected = oldLink
    ? `${text} 記録を作った版の教材で続きを開く その版が残っていないときは開けず、この記録は見るだけになります。`
    : `${text} この記録の続きを開ける版はありません。`;
  assert.equal(await notice.textContent(), expected, `${label}: notice text`);
  assert.equal(await link.count(), oldLink ? 1 : 0, `${label}: old version link`);
  if (oldLink) assert.match(await link.getAttribute('href'), /^\/fandhe-view-only\/v\d+\/\?start=s-1$/, `${label}: old version href`);
  assert.equal(await page.locator(INPUT).isVisible(), false, `${label}: the workshop screen is hidden`);
  await page.locator('[data-testid="review-toggle"]').click();
  await settle(page);
  assert.equal(await notice.count(), 0, `${label}: back to the workshop screen`);
  assert.equal(await page.locator(INPUT).isVisible(), true, `${label}: the workshop screen is shown`);
}

async function assertFrozen(page, label) {
  const before = fingerprint(await engine(page));
  const step = async (name, fn) => {
    await fn();
    await settle(page);
    assert.equal(fingerprint(await engine(page)) === before, true, `${label}: ${name} changed nothing`);
    assert.equal(await page.locator(INPUT).inputValue(), '', `${label}: ${name} left the input empty`);
  };
  await step('typing', async () => { await page.locator(INPUT).fill(OPERATION); });
  await step('enter', async () => { await page.locator(INPUT).press('Enter'); });
  await step('submit-click', async () => {
    await page.locator(INPUT).fill(OPERATION);
    await page.locator(SUBMIT).click({ force: true });
  });
  await step('esc', async () => { await page.locator(INPUT).press('Escape'); });
  await step('raw-save', async () => { await sendRaw(page, { control: 'save' }); });
  await step('raw-stop', async () => { await sendRaw(page, { control: 'stop' }); });
}

async function assertNoticeShown(page, label) {
  const e = await engine(page);
  assert.equal(typeof e.viewOnly, 'string', `${label}: viewOnly is a reason code`);
  assert.equal(await page.locator(NOTICE).count(), 1, `${label}: one view-only notice`);
  assert.equal(await page.locator(NOTICE).getAttribute('role'), 'status', `${label}: role=status`);
  const text = await page.locator(NOTICE).textContent();
  assert.equal(text.includes(e.viewOnly), true, `${label}: notice carries the reason code`);
}

for (const csp of [true, false]) {
  const label = csp ? 'あり' : 'なし';

  test(`読み込みで表示だけになると理由が出て、操作は何も変えない（CSP ${label}）`, async () => {
    await withCspMode({ dir: process.env.FANDHE_WEB_TEST_DIR, csp }, (dir) => withServer({ dir, base: BASE }, async (srv) => {
      const row = table.rows.find((r) => r.id === 'V-iii-1');
      assert.equal(row.expect.result, 'view_only', 'table result');
      const opened = await openPage(browser, { origin: srv.origin });
      const { page } = opened;
      await page.goto(srv.url);
      await waitMounted(page);
      await settle(page);
      const irText = fs.readFileSync(path.join(historiesDir, 'packs', `${row.opening.pack}.ir.json`), 'utf8');
      const n0 = (await engine(page)).installCount;
      assert.equal(await call(page, 'loadIr', irText), true, 'load-ir sent');
      await page.waitForFunction((n) => JSON.parse(window.__fandheTest.stateJson()).engine.installCount > n, n0, { timeout: 15000 });
      assert.equal(await call(page, 'openingOverride', JSON.stringify({ engine: row.opening.engine, vocab_max: row.opening.vocab_max })), true, 'override sent');
      await settle(page);
      assert.equal(await page.locator(NOTICE).textContent(), '', 'no notice before the import');
      const installBefore = (await engine(page)).installCount;
      await call(page, 'importInstall');
      await page.setInputFiles(FILE_INPUT, path.join(historiesDir, 'V-iii-1.history.json'));
      await page.waitForFunction(() => {
        const e = JSON.parse(window.__fandheTest.stateJson()).engine;
        return e && e.lastImport != null && e.viewOnly != null;
      }, null, { timeout: 15000 });
      await settle(page);
      const e = await engine(page);
      assert.equal(e.lastImport.verdict, 'view_only');
      assert.equal(e.viewOnly, e.lastImport.reason, 'viewOnly is the import reason');
      assert.equal(e.installCount, installBefore, 'no environment was built');
      await assertNoticeShown(page, 'load');
      await assertReviewFrozen(page, 'load');
      await assertReviewThenBack(page, 'load', { oldLink: true });
      await assertFrozen(page, 'load');
      assertQuiet(opened.rec, 'load');
      await opened.context.close();
    }));
  });

  test(`起動時の復元でも表示だけになり、保存先の値は変わらない（CSP ${label}）`, async () => {
    await withCspMode({ dir: process.env.FANDHE_WEB_TEST_DIR, csp }, (dir) => withServer({ dir, base: BASE }, async (srv) => {
      const opened = await openPage(browser, { origin: srv.origin });
      const { page } = opened;
      await page.goto(srv.url);
      await waitMounted(page);
      await settle(page);
      // 開ける包みの content の主版だけを上げた履歴を保存先へ置く（結果は view_only の content_major）。
      const current = JSON.parse(await call(page, 'loadableHistoryText'));
      const parts = current.versions.content.split('.').map(Number);
      parts[0] += 1;
      const stored = { ...current, versions: { ...current.versions, content: parts.join('.') } };
      const storedText = JSON.stringify(stored);
      await call(page, 'storageOpen');
      await page.waitForFunction(([p, s]) => JSON.parse(window.__fandheTest.storageState(p, s)).opened === true, [PACK, START], { timeout: 10000 });
      assert.equal(JSON.parse(await call(page, 'storageWrite', PACK, START, storedText)).ok, true, 'stored history written');

      await page.reload();
      await waitMounted(page);
      await settle(page);
      const e = await engine(page);
      assert.equal(e.bootKind, 'not_opened', 'boot did not open the history');
      assert.equal(e.viewOnly, 'content_major');
      await assertNoticeShown(page, 'boot');
      await assertReviewFrozen(page, 'boot');
      // 記録の主版が開く版より新しいので、旧版のリンクは出ない。
      await assertReviewThenBack(page, 'boot', { oldLink: false });
      await assertFrozen(page, 'boot');

      await call(page, 'storageOpen');
      await page.waitForFunction(([p, s]) => JSON.parse(window.__fandheTest.storageState(p, s)).opened === true, [PACK, START], { timeout: 10000 });
      assert.equal((await call(page, 'storageRead', PACK, START)) === storedText, true, 'the stored value is untouched');
      assertQuiet(opened.rec, 'boot');
      await opened.context.close();
    }));
  });
}
