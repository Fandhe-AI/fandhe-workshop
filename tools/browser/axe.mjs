// axe-core 4.11.0 で配信する設定の画面を検査する部品（axe-1280・axe-360 が使う。TASK-367。docs/testing.md 5.555・5.559）。
//
// 数える集合: WCAG 2.0〜2.2 の A・AA（タグ `wcag2a`・`wcag2aa`・`wcag21a`・`wcag21aa`・`wcag22aa`）。重大＝critical、深刻＝serious。
// axe の差し込み: 配信物の CSP（インラインなし・`'wasm-unsafe-eval'` だけ）を外さず、`<script>` 要素も足さない。
//   axe.min.js の本文を Node の側で関数にし、`page.evaluate` に関数として渡す（CDP の Runtime.callFunctionOn）。
//   evaluate は CDP 経由で CSP の eval の制限を受けない（safety-control.test.mjs と同じ）。CSP の違反 0 の判定の対象は製品のコードで、
//   axe 自身の評価は対象外
import assert from 'node:assert/strict';
import fs from 'node:fs';
import { isDeepStrictEqual } from 'node:util';
import { fileURLToPath } from 'node:url';
import { withServer, openPage, waitMounted } from './harness.mjs';
import { journey, ledger, install } from './ch0-3-journey.mjs';
import { withDeliveryCopy } from './ch4-9-journey.mjs';
import { ORDER, domObserver03, variantOf } from './author-preview.mjs';

const BASE = '/fandhe-axe/';
const IR_03 = fileURLToPath(new URL('../../crates/web/tests/data/ch0_3/ir.json', import.meta.url));
const AXE_JS = fileURLToPath(new URL('../../node_modules/axe-core/axe.min.js', import.meta.url));
const AXE_VERSION = '4.11.0';
const TAGS = ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'];
const HINT_STEPS = new Set(['main/st-0-1', 'main/st-1-1', 'main/st-1-5']);
const VIEW_BTN = '[data-testid="view-select-button"]';
export const EXPECTED_SCANS = 46;
// 既知の違反（規則・影響度・位置）。右の入力欄（`draft-input`）は名前（label・aria-label）を持たない（hello.rs の「欄に aria は付けない」）。
// 直すのは a11y の契約の見直しと合わせて後の PR で行う（docs/testing.md 5.555・docs/known-gaps.md）。
export const KNOWN = [{ id: 'label', impact: 'critical', targets: ['textarea'] }];

// axe を画面へ入れる。本文は版の固定（package-lock.json）の node_modules から読み、版が違えば止める。
async function injectAxe(page) {
  // eslint-disable-next-line no-new-func -- ページへ関数として渡すための包み。Node の側では呼ばない
  await page.evaluate(new Function(fs.readFileSync(AXE_JS, 'utf8')));
  assert.equal(await page.evaluate(() => window.axe?.version), AXE_VERSION, 'axe-core の版');
}

// 1 回の検査。違反は規則・影響度・位置（CSS セレクタ）に、incomplete は規則の名前に縮めて返す。
export const runAxe = (page) => page.evaluate(async (tags) => {
  const r = await window.axe.run(document, { runOnly: { type: 'tag', values: tags }, resultTypes: ['violations', 'incomplete'] });
  return {
    violations: r.violations.map((v) => ({ id: v.id, impact: v.impact, targets: v.nodes.map((n) => n.target.join(' ')) })),
    incomplete: r.incomplete.map((v) => v.id),
  };
}, TAGS);

// 画面を開いて fn を流し、配信元以外への通信・CSP の違反・ページ内エラーが 0 件であることを確かめる。
export async function withDeliveryPage(browser, viewport, fn) {
  await withDeliveryCopy(async (copy) => {
    fs.writeFileSync(`${copy}/ir/main.json`, JSON.stringify(variantOf(JSON.parse(fs.readFileSync(IR_03, 'utf8')))));
    await withServer({ dir: copy, base: BASE }, async (srv) => {
      const { page, context, rec } = await openPage(browser, { origin: srv.origin, viewport });
      try {
        await page.goto(srv.url);
        await waitMounted(page);
        assert.equal(await page.evaluate(() => typeof window.__fandheTest), 'undefined', '配信する設定に試験用の口がある');
        await injectAxe(page);
        await fn(page);
        assert.deepEqual(
          { external: rec.external, csp: rec.csp, pageErrors: rec.pageErrors, crashed: rec.crashed },
          { external: [], csp: [], pageErrors: [], crashed: false },
        );
      } finally {
        await context.close();
      }
    });
  });
}

// 20 Step を通して 46 の時点で scanAt を呼び、KNOWN 以外の違反 0 件・KNOWN が毎回出ることを確かめる。
// driver は操作のドライバ、beforeViewClick は左のビューの選択のボタンを押す前に要る準備（360px の成果物のタブの選択）。
export async function scanJourney(page, name, { driver, scanAt = runAxe, beforeViewClick = async () => {} }) {
  const scans = [];
  const scan = async (point) => scans.push({ point, ...(await scanAt(page)) });
  const L = ledger();
  await install(page);
  await journey(page, driver, name, L, null, {
    chaptered: true,
    observe: domObserver03(),
    onStep: async (uid, phase) => {
      await scan(`${uid}/${phase}`);
      if (phase !== 'entered' || !HINT_STEPS.has(uid)) return;
      await page.click('[data-testid="hint-open"]');
      await page.waitForFunction(() => document.querySelectorAll('[data-testid="hint-stage"]').length === 1);
      await scan(`${uid}/hint`);
    },
  });
  assert.deepEqual(L.failed(), []);
  await scan('final');
  await beforeViewClick(page);
  const kinds = await page.evaluate((b) => [...document.querySelectorAll(b)]
    .filter((x) => x.dataset.selected !== 'true').map((x) => x.dataset.payload), VIEW_BTN);
  for (const kind of kinds) {
    await page.click(`${VIEW_BTN}[data-payload="${kind}"]`);
    await page.waitForFunction(([b, k]) => document.querySelector(`${b}[data-payload="${k}"]`)?.dataset.selected === 'true', [VIEW_BTN, kind]);
    await scan(`view:${kind}`);
  }
  assert.equal((await page.evaluate(() => window.__run)).raw, 0, 'raw-trigger の click が 0 回');
  const incomplete = {};
  for (const s of scans) for (const id of s.incomplete) incomplete[id] = (incomplete[id] ?? 0) + 1;
  console.log(`diagnostic ${name} scans=${scans.length} views=${kinds.length} incomplete=${JSON.stringify(incomplete)}`);
  const isKnown = (v) => KNOWN.some((k) => isDeepStrictEqual(k, v));
  const found = scans.map((s) => ({ point: s.point, violations: s.violations.filter((v) => !isKnown(v)) })).filter((s) => s.violations.length > 0);
  for (const f of found) console.log(`diagnostic ${name} violation ${f.point} ${JSON.stringify(f.violations)}`);
  const knownSeen = scans.filter((s) => KNOWN.every((k) => s.violations.some((v) => isDeepStrictEqual(v, k)))).length;
  console.log(`diagnostic ${name} known=${JSON.stringify(KNOWN)} seen=${knownSeen}/${scans.length}`);
  assert.equal(scans.length, EXPECTED_SCANS, `検査の回数: ${scans.map((s) => s.point).join(' ')}`);
  assert.ok(ORDER.every((u) => scans.some((s) => s.point === `${u}/entered`)), '全 Step の入った直後を検査した');
  assert.deepEqual(found, [], '既知の違反（KNOWN）以外の違反が全影響度で 0 件');
  assert.equal(knownSeen, scans.length, `既知の違反が ${EXPECTED_SCANS} 回とも出る（直したら KNOWN を消す）`);
}
