// axe-core 4.11.0 で配信する設定の画面を検査する部品（axe-1280・axe-360 が使う。TASK-367。docs/testing.md 5.555・5.559・5.570）。
//
// 数える集合: WCAG 2.0〜2.2 の A・AA（タグ `wcag2a`・`wcag2aa`・`wcag21a`・`wcag21aa`・`wcag22aa`）。重大＝critical、深刻＝serious。
// axe の差し込み: 配信物の CSP（インラインなし・`'wasm-unsafe-eval'` だけ）を外さず、`<script>` 要素も足さない。
//   axe.min.js の本文を Node の側で関数にし、`page.evaluate` に関数として渡す（CDP の Runtime.callFunctionOn）。
//   evaluate は CDP 経由で CSP の eval の制限を受けない（safety-control.test.mjs と同じ）。CSP の違反 0 の判定の対象は製品のコードで、
//   axe 自身の評価は対象外
import assert from 'node:assert/strict';
import fs from 'node:fs';
import { fileURLToPath } from 'node:url';
import { withServer, openPage, waitMounted, observeNarrow, openMenu } from './harness.mjs';
import { journey, ledger, install } from './ch0-3-journey.mjs';
import { withDeliveryCopy } from './ch4-9-journey.mjs';
import { ORDER, TITLES, domObserver03, variantOf } from './author-preview.mjs';

const BASE = '/fandhe-axe/';
export const IR_03 = fileURLToPath(new URL('../../crates/web/tests/data/ch0_3/ir.json', import.meta.url));
const AXE_JS = fileURLToPath(new URL('../../node_modules/axe-core/axe.min.js', import.meta.url));
const AXE_VERSION = '4.11.0';
export const TAGS = ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'];
const HINT_STEPS = new Set(['main/st-0-1', 'main/st-1-1', 'main/st-1-5']);
const VIEW_BTN = '[data-testid="view-select-button"]';
// 左の成果物エリアの取り付け点（正は crates/web/src/shell.rs の PaneMount::Left）。ART-10 の抽出はこの子孫に絞る。
export const LEFT = '[data-testid="shell-left"]';
// 「tablist の誤り」に数える axe の規則（tab・tablist の親子・属性・役割の検査）。PoC-12 の A5 はアプリのデモの親の role=tablist で
// aria-required-children が出た。target-size（wcag22aa）は 24px の測り（observeNarrow）と別に数える。
export const TABLIST_RULES = ['aria-required-children', 'aria-required-parent', 'aria-allowed-attr', 'aria-required-attr',
  'aria-valid-attr-value', 'aria-allowed-role', 'aria-roles'];
export const EXPECTED_SCANS = 46;
// 左のビューの 7 種（正は crates/web/src/artifact_view.rs の ViewKind）。最後の時点と選択のボタンの 6 回で 1 回ずつ表示する。
const VIEW_KINDS = ['app_demo', 'card_list', 'check_list', 'diff', 'document', 'file_tree', 'task_tree'];
// チェックポイントの時点（#2342。docs/testing.md 5.570）。46 回とは別に数える。保存する Step は仕様の ST-1.6（チェックポイントの練習）に
// 当たる `st-1-6`。保存の直後・次の Step に入った直後・最後の検査の後にその保存へ復帰した直後の 3 回。
const CK_SAVE = '[data-testid="checkpoint-save"]';
const CK_RESTORE = '[data-testid="checkpoint-restore"]';
const CK_STEP = 'main/st-1-6';
export const CHECKPOINT_POINTS = ['checkpoint:saved', 'checkpoint:advanced', 'checkpoint:restored'];
const ckIds = (page) => page.$$eval(CK_RESTORE, (bs) => bs.map((b) => b.dataset.checkpoint));

// axe を画面へ入れる。本文は版の固定（package-lock.json）の node_modules から読み、版が違えば止める。
export async function injectAxe(page) {
  // eslint-disable-next-line no-new-func -- ページへ関数として渡すための包み。Node の側では呼ばない
  await page.evaluate(new Function(fs.readFileSync(AXE_JS, 'utf8')));
  assert.equal(await page.evaluate(() => window.axe?.version), AXE_VERSION, 'axe-core の版');
}

// 1 回の検査。違反は規則・影響度・位置（CSS セレクタ）に、incomplete は規則の名前に縮めて返す。
// checkpoints は検査の時点のチェックポイントの一覧の項目数（復帰のボタンの数。合否には使わず diagnostic に残す）。
// left は ART-10 の抽出: 同じ axe の結果のうち左のエリアの子孫のノードの違反（leftViolations）、左のエリアの 24×24 CSS ピクセル未満の
// 操作対象（small。harness.mjs の observeNarrow。TASK-368 の測り）、いま表示しているビューの「種類:項目数」（view）。
export async function runAxe(page) {
  const r = await page.evaluate(async ([tags, left]) => {
    const root = document.querySelector(left);
    const res = await window.axe.run(document, {
      runOnly: { type: 'tag', values: tags }, resultTypes: ['violations', 'incomplete'], elementRef: true,
    });
    const shape = (v, nodes) => ({ id: v.id, impact: v.impact, targets: nodes.map((n) => n.target.join(' ')) });
    const list = root.querySelector('[data-testid="view-list"]:not([hidden])');
    return {
      violations: res.violations.map((v) => shape(v, v.nodes)),
      incomplete: res.incomplete.map((v) => v.id),
      leftViolations: res.violations.flatMap((v) => {
        const nodes = v.nodes.filter((n) => n.element && root.contains(n.element));
        return nodes.length ? [shape(v, nodes)] : [];
      }),
      view: list ? `${list.dataset.view}:${list.children.length}` : '-',
      checkpoints: document.querySelectorAll('[data-testid="checkpoint-restore"]').length,
    };
  }, [TAGS, LEFT]);
  const { small } = await observeNarrow(page, LEFT);
  const { leftViolations, view, ...rest } = r;
  return { ...rest, left: { violations: leftViolations, small, view } };
}

// ART-10 の対応づけ。1 回の検査の左の項目を、tablist の誤り・24px 未満の操作対象・重大と深刻・その他の違反に分けて数える。
export function art10Of(left) {
  const vs = left.violations;
  return {
    tablist: vs.filter((v) => TABLIST_RULES.includes(v.id)),
    small: left.small,
    severe: vs.filter((v) => v.impact === 'critical' || v.impact === 'serious'),
    other: vs.filter((v) => !TABLIST_RULES.includes(v.id) && v.impact !== 'critical' && v.impact !== 'serious'),
  };
}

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

// 20 Step を通して 46 の時点とチェックポイントの 3 時点で scanAt を呼び、違反が全影響度で 0 件・左のエリアの ART-10 の 4 区分が 0 件を確かめる。
// driver は操作のドライバ、beforeViewClick は左のビューの選択のボタンを押す前に要る準備（360px の成果物のタブの選択）。
export async function scanJourney(page, name, { driver, scanAt = runAxe, beforeViewClick = async () => {} }) {
  const scans = [];
  const ckScans = [];
  const scan = async (point, into = scans) => into.push({ point, ...(await scanAt(page)) });
  const L = ledger();
  const observe = domObserver03();
  let ckId = null;
  await install(page);
  await journey(page, driver, name, L, null, {
    chaptered: true,
    observe,
    onStep: async (uid, phase) => {
      await scan(`${uid}/${phase}`);
      if (phase === 'entered' && uid === CK_STEP) {
        const before = await ckIds(page);
        await page.click(CK_SAVE);
        await page.waitForFunction(([s, n]) => document.querySelectorAll(s).length === n, [CK_RESTORE, before.length + 1]);
        ckId = (await ckIds(page)).find((id) => !before.includes(id));
        await scan(CHECKPOINT_POINTS[0], ckScans);
      } else if (phase === 'entered' && ckId && ckScans.length === 1) {
        await scan(CHECKPOINT_POINTS[1], ckScans);
      }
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
  assert.ok(ckId, `${CK_STEP} で保存したチェックポイントの ID`);
  await openMenu(page);
  await page.click(`${CK_RESTORE}[data-checkpoint="${ckId}"]`);
  // 復帰の後の右のログは CH-1 の行だけで、最後の行が前に通った CK_STEP の行になる（#2656）。ログでなく題と語で待つ。
  assert.ok(TITLES[CK_STEP], `${CK_STEP} の題がある`);
  await page.waitForFunction((title) => document.querySelector('[data-testid="step-title"]')?.textContent === title
    && document.querySelector('[data-testid="run-status"]')?.getAttribute('data-state') === 'idle'
    && document.querySelector('[data-testid="step-status"]')?.textContent !== '受付済み（確認待ち）', TITLES[CK_STEP]);
  await scan(CHECKPOINT_POINTS[2], ckScans);
  assert.equal((await page.evaluate(() => window.__run)).raw, 0, 'raw-trigger の click が 0 回');
  const incomplete = {};
  for (const s of scans) for (const id of s.incomplete) incomplete[id] = (incomplete[id] ?? 0) + 1;
  console.log(`diagnostic ${name} scans=${scans.length} views=${kinds.length} incomplete=${JSON.stringify(incomplete)}`);
  console.log(`diagnostic ${name} checkpoints-per-scan ${scans.map((s) => `${s.point}=${s.checkpoints}`).join(' ')}`);
  console.log(`diagnostic ${name} checkpoint-scans ${ckScans.map((s) => `${s.point}=${s.checkpoints}`).join(' ')}`);
  const all = [...scans, ...ckScans];
  const found = all.filter((s) => s.violations.length > 0).map((s) => ({ point: s.point, violations: s.violations }));
  for (const f of found) console.log(`diagnostic ${name} violation ${f.point} ${JSON.stringify(f.violations)}`);
  // ART-10: 左のエリアの項目。全時点で 4 区分とも 0 件で、7 種のビューがそれぞれ項目を持って検査されたこと。
  const art10 = all.map((s) => ({ point: s.point, view: s.left.view, ...art10Of(s.left) }));
  const art10Bad = art10.filter((a) => a.tablist.length + a.small.length + a.severe.length + a.other.length > 0);
  const views = [...new Set(scans.filter((s) => s.point.startsWith('view:') || s.point === 'final').map((s) => s.left.view))].sort();
  const count = (k) => art10.reduce((n, a) => n + a[k].length, 0);
  console.log(`diagnostic ${name} art10 scans=${art10.length} tablist=${count('tablist')} small=${count('small')} severe=${count('severe')} other=${count('other')} views=${views.join(',')}`);
  for (const a of art10Bad) console.log(`diagnostic ${name} art10-violation ${a.point} ${JSON.stringify(a)}`);
  assert.equal(scans.length, EXPECTED_SCANS, `検査の回数: ${scans.map((s) => s.point).join(' ')}`);
  assert.ok(ORDER.every((u) => scans.some((s) => s.point === `${u}/entered`)), '全 Step の入った直後を検査した');
  assert.deepEqual(ckScans.map((s) => s.point), CHECKPOINT_POINTS, 'チェックポイントの 3 時点を検査した');
  assert.ok(ckScans.every((s) => s.checkpoints >= 1), 'チェックポイントの 3 時点で一覧に 1 件以上ある');
  assert.deepEqual(found, [], '違反が全影響度で 0 件');
  assert.deepEqual(art10Bad, [], 'ART-10: 左のエリアで tablist の誤り・24px 未満の操作対象・重大と深刻・その他の違反が 0 件');
  for (const kind of VIEW_KINDS) {
    assert.ok(views.some((v) => v.startsWith(`${kind}:`) && Number(v.split(':')[1]) > 0), `ART-10: ${kind} のビューを項目つきで検査した: ${views}`);
  }
}
