// 雛形の成果物の資源がサブパスの下で解決することの試験（TMPL-11 のうち資源の解決。#1190）。
//
// 確かめること: scripts/build-template.sh の出力（教材 IR を同梱した配信する設定）を名前の違う 2 つのサブパスで開き、
// 参照が相対で構成要素だけを指し、取得した資源（ir/main.json を含む）が全部その base の下・status 200・表どおりの型で、
// 外部通信・ページ内エラー・CSP の違反が 0 件、画面に教材 IR の題が出ること。
// 負の対照: ルート絶対の参照に書き換えた写しで、静的な検査と取得資源の判定の両方が不合格になる。
// 範囲外: 直接リンクで章の開始点へ入ること（#1191）、ホスティング固有の設定（404.html・MIME・キャッシュ）。
// 入力: FANDHE_TEMPLATE_WEB_DIR（make test-template-subpath が渡す）。未設定・不在は skip にせず失敗にする。
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { launchBrowser, channelFromEnv, withServer, openPage, waitMounted } from './harness.mjs';
import { inspectDeliveryRefs, pageRequestProblems, componentFromUrl } from './delivery.mjs';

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

const packTitle = () => JSON.parse(fs.readFileSync(path.join(DIR, 'ir', 'main.json'), 'utf8')).pack.title;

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
