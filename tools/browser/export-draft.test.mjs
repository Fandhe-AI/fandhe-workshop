// 書き出しに未送信の下書きが入ることの層 3 ブラウザ試験（TASK-329。SAVE-18・D-52・D-111）。
//
// 入力: FANDHE_WEB_TEST_DIR（TEST_HOOKS=1 の試験の設定）。未設定・不在は skip にせず失敗にする。CSP あり・なしで流す。
// 方針: 画面の操作だけで書き出す（入力欄へ入力 → 「履歴を書き出す」→ リンクの Download）。観察は engine の口
//   `exportIncludesUnsentDraft`（真偽だけ。配信する設定には無い）と、保存したファイルの JSON の構造を比べる。
// 確かめること:
//   D-1 送信しない下書きがあると口が真で、書き出したファイルの `ops` の最後の文字列の操作が同じ値の `draft`、
//       `snapshot.drafts` にも同じ値があり、ファイルから求めた真偽と口が一致する。
//   D-2 下書きを変えると出ていたリンクが外れ、もう一度書き出すと新しい値が入る。
//   D-3（負の対照）送信した後は口が偽で、ファイルの `snapshot.drafts` に空でない値が無い。
//   D-4（負の対照）欄を空にした後は口が偽（連続する下書きは畳まれ、消した値は `ops` に残らない）。
//   D-5 打った後にチェックポイントの保存（エンジンの操作）を挟んで欄を空にすると、欄も `snapshot.drafts` も空のまま、
//       `ops` に値が残り口が真で、ファイルから求めた真偽と口が一致する（D-111）。対照: 保存を挟んでも送った下書きは偽。
//   各場面で外部への要求・CSP 違反・ページのエラーが 0 件。URL に状態が載らない。
//   各書き出しで、リンクが出た時点の枠の通知欄の案内（SHELL-22。TASK-537）が口の真偽どおりに 1 件か 0 件（D-3 が負の対照）。
// 限界: Chromium だけ。実 IME ではない。挟む操作は保存の 1 種だけ（進行・ポインタの
//   操作は core・web の試験）。
// 下書きの値は平文の試験値（秘密情報の形に当たらない）。失敗の文・診断には値を出さず、長さと真偽だけを出す。
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { launchBrowser, channelFromEnv, withServer, withCspMode, openPage, waitMounted, summarize, openHistory, closeMenu } from './harness.mjs';

const BASE = '/fandhe-export-draft/';
const INPUT = '[data-testid="draft-input"]';
const SUBMIT = '[data-testid="submit-input"]';
const EXPORT_BTN = '[data-testid="shell-export"]';
const SAVE_BTN = '[data-testid="checkpoint-save"]';
const LINK = '[data-testid="export-download"]';
const DRAFT_NOTICE = '[data-testid="shell-notice"] [data-notice-kind="export-draft"]';
const DRAFT = 'memo draft text';
const DRAFT2 = 'second memo text';
const ACCEPTED = '/make-note first-note';
const T = 30000;

let browser;
let tmpDir;

before(async () => {
  const dir = process.env.FANDHE_WEB_TEST_DIR;
  assert.ok(dir && fs.statSync(dir, { throwIfNoEntry: false })?.isDirectory(), 'FANDHE_WEB_TEST_DIR must point to a web directory built with TEST_HOOKS=1');
  browser = await launchBrowser({ channel: channelFromEnv() });
  tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'fandhe-export-draft-'));
});

after(async () => {
  if (browser) await browser.close();
  if (tmpDir) fs.rmSync(tmpDir, { recursive: true, force: true });
});

const call = (page, fn, ...args) => page.evaluate(([f, a]) => window.__fandheTest[f](...a), [fn, args]);
const engine = async (page) => JSON.parse(await call(page, 'stateJson')).engine;
const urlState = (page) => page.evaluate(() => ({ href: location.href, hash: location.hash, length: history.length }));
const settle = (page) => page.evaluate(() => new Promise((resolve) => { setTimeout(() => setTimeout(resolve, 0), 0); }));

async function open(srv) {
  const opened = await openPage(browser, { origin: srv.origin });
  await opened.page.goto(srv.url);
  await waitMounted(opened.page);
  await settle(opened.page);
  return opened;
}

// 口が期待の真偽になるまで待つ（描画の次のタスクで揃う）。
async function waitFlag(page, expected, label) {
  await page.waitForFunction(
    (want) => JSON.parse(window.__fandheTest.stateJson()).engine.exportIncludesUnsentDraft === want,
    expected,
    { timeout: T },
  ).catch(() => assert.fail(`${label}: exportIncludesUnsentDraft did not become ${expected}`));
}

// 予約済みの進行が無くなる（送信の後の処理が終わる）まで待つ。
async function waitIdle(page) {
  await page.waitForFunction(() => window.__fandheTest.nextTick() === 'null', null, { timeout: T })
    .catch(() => assert.fail('processing did not finish'));
}

// 画面の操作だけで書き出し、ファイルの JSON を返す。リンクが出た時点（ダウンロードの前）に、枠の通知欄の案内
// （SHELL-22。TASK-537）が口の真偽どおりに 1 件か 0 件で、出るときは見えていて下書きの値を含まないことも確かめる。
// 処理中の進行は履歴を変えて出ていたリンクを外すため、処理が終わってから書き出す（#2432）。
async function exportByUi(page) {
  await waitIdle(page);
  await openHistory(page);
  await page.locator(EXPORT_BTN).click();
  const link = page.locator(LINK);
  await link.waitFor({ state: 'visible', timeout: 10000 });
  await settle(page);
  const flag = (await engine(page)).exportIncludesUnsentDraft;
  const notice = page.locator(DRAFT_NOTICE);
  assert.equal(await notice.count(), flag ? 1 : 0, `SHELL-22 notice count follows the port (${flag})`);
  if (flag) {
    assert.ok(await notice.isVisible(), 'SHELL-22 notice is visible before the download');
    const text = await notice.innerText();
    assert.ok(text.includes('送信していない入力の文字'), 'SHELL-22 notice says unsent text is included');
    assert.ok(![DRAFT, DRAFT2].some((d) => text.includes(d)), 'SHELL-22 notice does not echo the draft');
  }
  const [download] = await Promise.all([page.waitForEvent('download'), link.click()]);
  const file = path.join(tmpDir, `${Date.now()}-${Math.random().toString(16).slice(2)}.json`);
  await download.saveAs(file);
  const parsed = JSON.parse(fs.readFileSync(file, 'utf8'));
  fs.rmSync(file, { force: true });
  return parsed;
}

// 書き出したファイルの判定（試験の側で JSON から求める。実装の関数は使わない）。
// 規則は spec の SAVE-18（D-111）の読み: 写しに空でない下書きがある、または、空でない `draft` のうち、直後の文字列の操作
// （`draft`・`submit`。ほかは飛ばす）が同じ値の `submit` でないものがある（末尾の `draft` を含む）。
function lastStringOp(ops) {
  for (let i = ops.length - 1; i >= 0; i -= 1) {
    const op = ops[i];
    if (op && typeof op === 'object' && 'draft' in op) return { kind: 'draft', value: op.draft };
    if (op && typeof op === 'object' && 'submit' in op) return { kind: 'submit', value: op.submit };
  }
  return null;
}
function stringOps(ops) {
  const out = [];
  for (const op of ops) {
    if (op && typeof op === 'object' && 'draft' in op) out.push({ kind: 'draft', value: op.draft });
    else if (op && typeof op === 'object' && 'submit' in op) out.push({ kind: 'submit', value: op.submit });
  }
  return out;
}
function fileVerdict(file) {
  const drafts = Object.values(file.snapshot.drafts);
  if (drafts.some((v) => v.length > 0)) return true;
  const seq = stringOps(file.ops);
  return seq.some((op, i) => {
    if (op.kind !== 'draft' || op.value.length === 0) return false;
    const next = seq[i + 1];
    return !(next && next.kind === 'submit' && next.value === op.value);
  });
}

function assertQuiet(rec, label) {
  const s = summarize(rec);
  assert.equal(s.external, 0, `${label}: no external request`);
  assert.equal(s.csp, 0, `${label}: no CSP violation`);
  assert.equal(s.pageErrors, 0, `${label}: no page error`);
}

for (const csp of [true, false]) {
  const cspLabel = csp ? 'あり' : 'なし';
  const run = (fn) => withCspMode({ dir: process.env.FANDHE_WEB_TEST_DIR, csp }, (dir) => withServer({ dir, base: BASE }, fn));

  test(`D-1 送信しない下書きが書き出しのファイルに入り、口と一致する（CSP ${cspLabel}）`, async () => {
    await run(async (srv) => {
      const { page, context, rec } = await open(srv);
      await waitFlag(page, false, 'D-1 初期');
      await page.fill(INPUT, DRAFT);
      await waitFlag(page, true, 'D-1');
      const urlBefore = await urlState(page);
      const file = await exportByUi(page);
      const last = lastStringOp(file.ops);
      assert.ok(last !== null && last.kind === 'draft', 'last string op is a draft');
      assert.equal(last.value === DRAFT, true, 'last draft op equals the typed value');
      const held = Object.values(file.snapshot.drafts).filter((v) => v === DRAFT).length;
      assert.equal(held, 1, 'snapshot.drafts holds the value once');
      assert.equal(fileVerdict(file), (await engine(page)).exportIncludesUnsentDraft, 'file verdict equals the port');
      assert.deepEqual(await urlState(page), urlBefore, 'URL does not carry the state');
      assertQuiet(rec, 'D-1');
      await context.close();
    });
  });

  test(`D-2 下書きを変えるとリンクが外れ、書き出し直すと新しい値が入る（CSP ${cspLabel}）`, async () => {
    await run(async (srv) => {
      const { page, context, rec } = await open(srv);
      await page.fill(INPUT, DRAFT);
      await waitFlag(page, true, 'D-2 first');
      await exportByUi(page);
      await page.fill(INPUT, DRAFT2);
      await page.locator(LINK).waitFor({ state: 'detached', timeout: 10000 });
      await waitFlag(page, true, 'D-2 second');
      const file = await exportByUi(page);
      const last = lastStringOp(file.ops);
      assert.equal(last !== null && last.value === DRAFT2, true, 'second export holds the new value');
      assert.equal(Object.values(file.snapshot.drafts).includes(DRAFT2), true, 'snapshot holds the new value');
      assertQuiet(rec, 'D-2');
      await context.close();
    });
  });

  test(`D-3 負の対照: 送信した後は口が偽で、ファイルに空でない下書きが無い（CSP ${cspLabel}）`, async () => {
    await run(async (srv) => {
      const { page, context, rec } = await open(srv);
      await page.fill(INPUT, ACCEPTED);
      await waitFlag(page, true, 'D-3 before');
      await page.click(SUBMIT);
      await page.waitForFunction((sel) => document.querySelector(sel).value === '', INPUT, { timeout: T });
      await waitFlag(page, false, 'D-3 after');
      const file = await exportByUi(page);
      assert.equal(Object.values(file.snapshot.drafts).filter((v) => v.length > 0).length, 0, 'no non-empty draft in the file');
      assert.equal(fileVerdict(file), false, 'file verdict is false');
      assertQuiet(rec, 'D-3');
      await context.close();
    });
  });

  test(`D-4 負の対照: 欄を空にした後は口が偽（CSP ${cspLabel}）`, async () => {
    await run(async (srv) => {
      const { page, context, rec } = await open(srv);
      await page.fill(INPUT, DRAFT);
      await waitFlag(page, true, 'D-4 before');
      await page.fill(INPUT, '');
      await waitFlag(page, false, 'D-4 after');
      assertQuiet(rec, 'D-4');
      await context.close();
    });
  });

  test(`D-5 保存を挟んで消した下書きは ops に残り口が真、送った下書きは偽（CSP ${cspLabel}）`, async () => {
    await run(async (srv) => {
      const { page, context, rec } = await open(srv);
      await page.fill(INPUT, DRAFT);
      await waitFlag(page, true, 'D-5 typed');
      const opsBefore = (await exportByUi(page)).ops.length;
      // 開いた「…」のメニューは保存のボタンに重なる。
      await closeMenu(page);
      await page.click(SAVE_BTN);
      await page.fill(INPUT, '');
      await page.locator(LINK).waitFor({ state: 'detached', timeout: 10000 });
      await waitFlag(page, true, 'D-5 erased');
      assert.equal(await page.inputValue(INPUT), '', 'control: the field is empty');
      const file = await exportByUi(page);
      assert.ok(file.ops.length >= opsBefore + 2, 'control: the save and the empty draft were appended');
      assert.equal(Object.values(file.snapshot.drafts).filter((v) => v.length > 0).length, 0, 'control: no non-empty draft in the snapshot');
      assert.equal(file.ops.filter((op) => op && typeof op === 'object' && op.draft === DRAFT).length, 1, 'the erased value stays in ops once');
      const last = lastStringOp(file.ops);
      assert.equal(last !== null && last.kind === 'draft' && last.value === '', true, 'control: the last string op is the empty draft');
      assert.equal(fileVerdict(file), true, 'file verdict is true');
      assert.equal(fileVerdict(file), (await engine(page)).exportIncludesUnsentDraft, 'file verdict equals the port');
      assertQuiet(rec, 'D-5 erased');
      await context.close();

      const sent = await open(srv);
      await sent.page.fill(INPUT, ACCEPTED);
      await waitFlag(sent.page, true, 'D-5 control typed');
      await sent.page.click(SAVE_BTN);
      await sent.page.click(SUBMIT);
      await sent.page.waitForFunction((sel) => document.querySelector(sel).value === '', INPUT, { timeout: T });
      await waitFlag(sent.page, false, 'D-5 control sent');
      const sentFile = await exportByUi(sent.page);
      assert.equal(fileVerdict(sentFile), false, 'control: file verdict is false');
      assertQuiet(sent.rec, 'D-5 sent');
      await sent.context.close();
    });
  });
}
