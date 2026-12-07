// 雛形の成果物がサブパスの下で解決し、直接リンクで章の開始点へ入れることの試験（TMPL-11）。
//
// 確かめること: scripts/build-template.sh の出力（教材 IR を同梱した配信する設定）を名前の違う 2 つのサブパスで開き、
// 参照が相対で構成要素だけを指し、取得した資源（ir/main.json を含む）が全部その base の下・status 200・表どおりの型で、
// 外部通信・ページ内エラー・CSP の違反が 0 件、画面に教材 IR の題が出ること。
// 直接リンク: IR の開始点すべての `?start=<ID>` を新しい文脈で開き、開始点の Step の題・入力待ちの状態・位置で開き、WASM を読む。
// 負の対照: ルート絶対の参照に書き換えた写しで不合格になる。開始点を足した写しで、`?start=` が既定と違う Step を開く。
// 限界: 雛形の教材パックの開始点は 1 件（試作の 10 件ではない）で、その 1 件は既定の開始点と同じ節点。
// 範囲外: ホスティング固有の設定（404.html・MIME・キャッシュ）。
// 入力: FANDHE_TEMPLATE_WEB_DIR（make test-template-subpath が渡す）。未設定・不在は skip にせず失敗にする。
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { launchBrowser, channelFromEnv, withServer, openPage, waitMounted } from './harness.mjs';
import { inspectDeliveryRefs, pageRequestProblems, componentFromUrl, directLinkUrl } from './delivery.mjs';
import { inspectDom49 } from './ch4-9-journey.mjs';
import { positionOf } from './author-preview.mjs';
import { irFetchCheck } from './l1-l2-runner.mjs';

const DIR = process.env.FANDHE_TEMPLATE_WEB_DIR;
const BASES = ['/my-workshop/', '/org/another-name/'];
const TITLE = '[data-testid="shell-title"]';
let browser;

before(async () => {
  assert.ok(DIR && fs.statSync(DIR, { throwIfNoEntry: false })?.isDirectory(), 'FANDHE_TEMPLATE_WEB_DIR must point to the output of scripts/build-template.sh');
  browser = await launchBrowser({ channel: channelFromEnv() });
});

after(async () => {
  if (browser) await browser.close();
});

const readIr = (dir) => JSON.parse(fs.readFileSync(path.join(dir, 'ir', 'main.json'), 'utf8'));
const packTitle = () => readIr(DIR).pack.title;

// 開始点 start を新しい文脈で開き、開始点の Step に入力待ちで入ったことと、取得資源の問題の一覧を返す。
async function openStart(srv, base, ir, start) {
  const node = ir.nodes.find((n) => n.uid === start.node);
  assert.ok(node, `start ${start.id}: node exists in the IR`);
  const titles = { [node.uid]: node.step.title };
  const { page, context, rec } = await openPage(browser, { origin: srv.origin });
  try {
    const url = directLinkUrl(srv.url, { start: start.id }, 'query');
    const res = await page.goto(url);
    await waitMounted(page);
    await page.waitForFunction(inspectDom49, [titles, node.uid, 'entered', true], { timeout: 10000 })
      .catch(() => { throw new Error(`start ${start.id}: ${node.uid} is not shown as entered`); });
    await page.waitForLoadState('networkidle');
    const irUrl = `${srv.origin}${base}ir/main.json`;
    const chk = irFetchCheck(rec, irUrl);
    const problems = pageRequestProblems({ ...rec, failed: chk.failed }, { origin: srv.origin, base });
    if (chk.failed.length > 0) problems.push(`failed requests: ${chk.failed.length}`);
    if (!chk.irOk || chk.irCount !== 1) problems.push(`ir/main.json requests: ${chk.irCount}`);
    const wasm = rec.requests.filter((q) => q.url.endsWith('.wasm'));
    if (wasm.length !== 1 || wasm[0].status !== 200 || wasm[0].contentType !== 'application/wasm') problems.push('wasm request');
    if (res?.status() !== 200) problems.push(`entry status ${res?.status()}`);
    if (page.url() !== url) problems.push('redirected or rewritten');
    const pos = await page.locator('[data-testid="shell-position"]').textContent();
    if (pos !== positionOf(ir, node.uid)) problems.push(`position: ${pos}`);
    const notices = await page.locator('[data-testid="shell-notice-item"]').count();
    if (notices !== 0) problems.push(`notices: ${notices}`);
    return problems;
  } finally {
    await context.close();
  }
}

// 配信物を写し、IR を mutate で書き換えて fn に渡し、必ず消す。
async function withIrCopy(mutate, fn) {
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'fandhe-template-'));
  try {
    const dir = path.join(tmp, 'web');
    fs.cpSync(DIR, dir, { recursive: true });
    const ir = readIr(dir);
    mutate(ir);
    fs.writeFileSync(path.join(dir, 'ir', 'main.json'), JSON.stringify(ir));
    return await fn(dir, ir);
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
}

test('雛形の成果物の参照がすべて相対で、構成要素だけを指す', () => {
  assert.ok(fs.existsSync(path.join(DIR, 'ir', 'main.json')), 'ir/main.json is missing');
  assert.deepEqual(inspectDeliveryRefs(DIR), []);
});

for (const base of BASES) {
  test(`サブパス ${base} で全資源がその下で解決し、教材 IR が読まれる`, async () => {
    await withServer({ dir: DIR, base }, async (srv) => {
      const { page, context, rec } = await openPage(browser, { origin: srv.origin });
      await page.goto(srv.url);
      await waitMounted(page);
      await page.locator(TITLE).filter({ hasText: packTitle() }).waitFor();
      assert.deepEqual(pageRequestProblems(rec, { origin: srv.origin, base }), []);
      const got = rec.requests.map((r) => componentFromUrl(r.url, { origin: srv.origin, base })?.path);
      assert.ok(got.includes('ir/main.json'), `ir/main.json was not requested: ${JSON.stringify(got)}`);
      await context.close();
    });
  });
}

for (const base of BASES) {
  test(`サブパス ${base} で直接リンクが章の開始点の題と状態で開き、WASM が読まれる`, { timeout: 120000 }, async () => {
    const ir = readIr(DIR);
    assert.ok(ir.starts.length >= 1, 'the template IR has at least one start');
    await withServer({ dir: DIR, base }, async (srv) => {
      for (const start of ir.starts) {
        assert.deepEqual(await openStart(srv, base, ir, start), [], `start ${start.id}`);
      }
    });
  });
}

test('負の対照: 既定と違う節点の開始点を足すと `?start=` がその Step を開く', { timeout: 120000 }, async () => {
  const base = BASES[0];
  await withIrCopy((ir) => {
    const used = new Set(ir.starts.map((s) => s.node));
    const other = ir.nodes.find((n) => !used.has(n.uid) && n.unit === ir.nodes.find((m) => m.uid === ir.starts[0].node).unit);
    assert.ok(other, 'a node that no start points to');
    ir.starts.push({ id: 's-control', node: other.uid, effects: [] });
  }, async (dir, ir) => withServer({ dir, base }, async (srv) => {
    for (const start of ir.starts) {
      assert.deepEqual(await openStart(srv, base, ir, start), [], `start ${start.id}`);
    }
  }));
});

test('負の対照: ルート絶対の参照にした写しは不合格になる', async () => {
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'fandhe-template-'));
  try {
    const dir = path.join(tmp, 'web');
    fs.cpSync(DIR, dir, { recursive: true });
    const html = path.join(dir, 'index.html');
    const src = fs.readFileSync(html, 'utf8');
    assert.ok(src.includes('./app.css'));
    fs.writeFileSync(html, src.replace('./app.css', '/app.css'));
    assert.ok(inspectDeliveryRefs(dir).some((p) => /root-absolute/.test(p)));
    const base = BASES[0];
    await withServer({ dir, base }, async (srv) => {
      const { page, context, rec } = await openPage(browser, { origin: srv.origin });
      await page.goto(srv.url);
      await waitMounted(page);
      const problems = pageRequestProblems(rec, { origin: srv.origin, base });
      assert.ok(problems.includes('missing request: app.css'), JSON.stringify(problems));
      await context.close();
    });
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
});
