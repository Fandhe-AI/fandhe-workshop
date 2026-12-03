// ライブの欄 `live-response` の更新回数を、応答ごとに DOM の観察で数える試験（A11Y-6。TASK-370 1/2。#971）と、
// 左の変化の要約 `live-left` が左の変わる Step で更新される試験（A11Y-8。TASK-370 2/2。#972）。
//
// 役割: 新しい応答が右のログに出たら、読み上げ用の欄 `live-response` を、その応答の行を含めて「応答ごとにちょうど 1 回」更新し、
// 利用者自身の入力の写し（`received`）と処理の途中経過（`progress`）だけが増えた更新では触らない、という契約（`a11y::counts_for_live_response`）を
// 実際の画面で固定する。`workshop-root` に MutationObserver を 1 つ付け、コールバック 1 回（= 1 回の `update` の DOM の書き込み）を「更新の束」として、
// 束ごとに `live-response` の記録の数・束の後の欄の文字・足されたログの行の種類と部品の文字を記録して判定する。
//
// 確かめること:
//   R1  試験用 IR の CH-1（`?fixture=ch0-3-chapters&start=s-1-1`）を実クリックで通し、全部の束で
//       - 数える種類（received・progress 以外）の行が足された束は `live-response` の記録がちょうど 1 件で、束の後の文字が「応答 」で始まり
//         足された数える行の部品から組み立てた要約を本体と同じ切り方（上限 100 文字）で切った文字列と完全に一致する（`summaryProblems`。D-123）
//       - received・progress だけの束と行が足されない束は `live-response` の記録が 0 件
//       - 応答の総数と `live-response` の記録の総数が一致する
//       を満たす。2 つの欄（`live-response`・`live-left`）の属性（aria-live=polite・aria-atomic=true・role なし・子は文字だけ（空の間は 0 個）・親は
//       workshop-root・tabpanel の外）は、マウントの直後・束ごと・終わりに判定する。アクセシビリティツリー（CDP）では、拒否・問い返し・停止・終わりの各時点で
//       2 つの欄が live=polite・atomic=true の性質を持ち、`live-response` の部分木の文字が DOM と一致する。CSP あり・なし。
//   L1  R1 と同じ通しで、エンジンの事実（`stateJson` の `review[].changeCount > 0`）で左が変わった Step のどれについても、題を含む要約
//       「「<題>」: 左の画面が N 件変わりました」への `live-left` の更新が 1 回以上ある（A11Y-8 の ST-1.1・ST-1.3・ST-1.5・ST-1.6a は試験用の教材の
//       st-1-1・st-1-3・st-1-5・st-1-6 に当たり、名前を挙げて別に断言する）。文は件数の文で、経路の名前（`cards/`）を含まない。AX ツリー（CDP）の
//       `live-left` の文字が DOM と一致する。
//   L2  CH-0（`?start=s-0-1`）を通し、左を変えない Step（st-0-2b・st-0-2c）の題を名指す要約の更新が 0 回で `changeCount` も 0 であること。
//       空振りを防ぐため、左を変える st-0-2a の要約は 1 回以上あることも断言する。
//   N1  同じタスクの中で `live-response` を 2 回書くと、観察器が 2 件と数える（判定が失敗する）。
//   N2  合成した束の列（2 回・0 回・received だけの束での更新）は判定が不合格にする。
//   N3  写した属性から `aria-atomic` を外すと、属性の判定が失敗する。
//   N4  合成した束の列（左が変わったのに更新 0 回・形の違う文・変わらない Step を名指す文）は `live-left` の判定が不合格にする。
//   N5  合成した束で、上限を超える要約・切り方の違う要約・先頭から始まらない要約・上限以内の応答で部品を落とした要約・上限を超える応答で後ろを差し替えた要約は判定が不合格にする（A11Y-15。D-123 の仮の決定）。
//
// 確かめないこと: 読み上げそのもの（VoiceOver での読まれ方は TASK-381）。文の言い回しそのもの（A11Y-15 は D-123 の仮の決定で、人の確認（TASK-381）の後で見直す）。幅は 1280px だけ。
// 応答の数は固定しない（試験用の教材の CH-1 は 6 Step で、本物の教材は別の repo にある）。注記の無い受付（Accepted(None)）は契約どおり応答に数えない。
// 出力に入力した値と欄の文は出さず、件数と種類だけを出す。
//
// 入力: FANDHE_WEB_TEST_DIR（TEST_HOOKS=1）。未設定・不在は skip にせず失敗にする。
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import {
  launchBrowser, channelFromEnv, withServer, withCspMode, openPage, waitMounted, collectSafety, nonZero, cspConsoleMessages,
} from './harness.mjs';
import {
  engine, ledger, at, arrive, ports, waitCount, mouseDriver, REJECTED, CLARIFIED, T, LOG,
} from './ch0-3-journey.mjs';

const BASE = '/fandhe-live-response/';
const QUERY = '?fixture=ch0-3-chapters&start=s-1-1';
const PLAIN = [0, 0, 1, 1];
const CHOICES2 = [2, 0, 1, 1];
const STAGES = 4;
const STATUS = '[data-testid="run-status"]';
const PROGRESS = `${LOG} li[data-kind="progress"]`;
const STOPPED = `${LOG} li[data-kind="stopped"]`;
const EXCLUDED = ['received', 'progress'];
const REGIONS = ['live-response', 'live-left'];

let browser;

before(async () => {
  const dir = process.env.FANDHE_WEB_TEST_DIR;
  assert.ok(dir && fs.statSync(dir, { throwIfNoEntry: false })?.isDirectory(), 'FANDHE_WEB_TEST_DIR must point to a web directory built with TEST_HOOKS=1');
  browser = await launchBrowser({ channel: channelFromEnv() });
});

after(async () => {
  if (browser) await browser.close();
});

// ---- ページ内の観察器。束ごとの記録を window.__lr に積む。
const OBSERVER = ({ regions, excluded }) => {
  const root = document.querySelector('[data-testid="workshop-root"]');
  const state = { batches: [] };
  window.__lr = state;
  const attrsOk = () => regions.every((id) => {
    const els = document.querySelectorAll(`[data-testid="${id}"]`);
    if (els.length !== 1) return false;
    const el = els[0];
    return el.getAttribute('aria-live') === 'polite' && el.getAttribute('aria-atomic') === 'true'
      && !el.hasAttribute('role') && el.childNodes.length <= 1 && [...el.childNodes].every((c) => c.nodeType === 3)
      && el.parentElement === root && !el.closest('#pane-ops, #pane-artifacts, [role="tabpanel"]');
  });
  const within = (id, node) => {
    const el = document.querySelector(`[data-testid="${id}"]`);
    return !!el && (el === node || el.contains(node));
  };
  const obs = new MutationObserver((records) => {
    const added = [];
    let live = 0;
    let left = 0;
    for (const r of records) {
      if (within('live-response', r.target)) live += 1;
      if (within('live-left', r.target)) left += 1;
      if (r.target instanceof Element && r.target.matches('[data-testid="part-log-list"]')) {
        for (const n of r.addedNodes) {
          if (n instanceof Element && n.matches('li[data-kind]')) {
            added.push({
              kind: n.getAttribute('data-kind'),
              parts: [...n.querySelectorAll('[data-testid^="line-"]')].map((p) => p.textContent ?? ''),
            });
          }
        }
      }
    }
    const el = document.querySelector('[data-testid="live-response"]');
    const leftEl = document.querySelector('[data-testid="live-left"]');
    state.batches.push({ live, left, after: el?.textContent ?? null, leftAfter: leftEl?.textContent ?? null, added, attrsOk: attrsOk(), counting: added.filter((a) => !excluded.includes(a.kind)).length });
  });
  obs.observe(root, { subtree: true, childList: true, characterData: true });
  state.attrsOk = attrsOk;
  state.disconnect = () => obs.disconnect();
  return attrsOk();
};

// 要約の上限（`live_region::SUMMARY_MAX_CHARS`。A11Y-15 の D-123 の仮の決定。接頭辞「応答 N: 」は数えない）。
const SUMMARY_MAX = 100;
const ELLIPSIS = '…';

// 要約を上限に収める（`live_region::clamp_summary` と同じ切り方。D-123）。上限以内ならそのまま。超えたら先頭の上限の文字の中の
// 最後の「。」の直後で切り（その位置が上限の半分以上のときだけ）、切れなければ上限より 1 文字少なく切って「…」を付ける。
export function clampSummary(full) {
  const chars = [...full];
  if (chars.length <= SUMMARY_MAX) return full;
  const head = chars.slice(0, SUMMARY_MAX);
  const end = head.lastIndexOf('。') + 1;
  if (end > 0 && end >= SUMMARY_MAX / 2) return head.slice(0, end).join('');
  return `${head.slice(0, SUMMARY_MAX - 1).join('')}${ELLIPSIS}`;
}

// 欄の要約の判定（D-123）。足された数える行の部品から元の要約（`response_summary` と同じ組み立て: 行の中の部品を空白、
// 行どうしを「／」でつなぐ）を組み、本体と同じ切り方で導いた期待の文字列と、欄の本文が完全に一致することを見る。
// 前方一致や長さの条件で近似しない（後ろの欠落や差し替えを見逃すため）。全文は右のログに残るので、ここでは欄の形だけを見る。
export function summaryProblems(i, counting, after) {
  const body = after.replace(/^応答 \d+: /, '');
  const full = counting.map((a) => a.parts.filter((p) => p.trim() !== '').join(' ')).filter((t) => t !== '').join('／');
  return body === clampSummary(full) ? [] : [`束 ${i}: 要約が部品から導いた期待の文字列と一致しない`];
}

// 束の列の判定。問題の説明の配列を返す（空なら合格）。入力した値は載せない。
export function judgeBatches(batches) {
  const problems = [];
  batches.forEach((b, i) => {
    const counting = b.added.filter((a) => !EXCLUDED.includes(a.kind));
    if (counting.length > 0) {
      if (b.live !== 1) problems.push(`束 ${i}: 応答の行が足されたのに live-response の更新が ${b.live} 回`);
      if (!(typeof b.after === 'string' && b.after.startsWith('応答 '))) problems.push(`束 ${i}: 束の後の文字が「応答 」で始まらない`);
      problems.push(...summaryProblems(i, counting, b.after ?? ''));
    } else if (b.live !== 0) {
      problems.push(`束 ${i}: 応答の行が無いのに live-response の更新が ${b.live} 回（足された行 ${b.added.map((a) => a.kind).join(',') || 'なし'}）`);
    }
    if (!b.attrsOk) problems.push(`束 ${i}: 欄の属性の判定が不合格`);
  });
  const responses = batches.filter((b) => b.added.some((a) => !EXCLUDED.includes(a.kind))).length;
  const liveTotal = batches.reduce((s, b) => s + b.live, 0);
  if (responses !== liveTotal) problems.push(`応答の総数 ${responses} と更新の総数 ${liveTotal} が違う`);
  return problems;
}

// `live-left` の判定（A11Y-8）。`titles` は Step の uid から題、`changedSteps` は左が変わった Step、`unchangedSteps` は変わらなかった Step。
// 更新は「束の中の `live-left` の書き込みが 1 回以上で、束の後の文字が要約の形」の束。題は出力に載せず、Step の uid だけを載せる。
const LEFT_RE = /^(?:左 \d+: )?「(.+)」: 左の画面が (\d+) 件変わりました$/;
export function leftUpdates(batches) {
  const out = [];
  batches.forEach((b, i) => {
    const m = b.left >= 1 ? LEFT_RE.exec(b.leftAfter ?? '') : null;
    if (m) out.push({ batch: i, title: m[1], count: Number(m[2]) });
  });
  return out;
}

export function judgeLeft(batches, { titles, changedSteps, unchangedSteps = [] }) {
  const problems = [];
  const known = new Set(Object.values(titles));
  batches.forEach((b, i) => {
    const t = b.leftAfter ?? '';
    if (b.left >= 1 && t !== '') {
      const m = LEFT_RE.exec(t);
      if (!m) problems.push(`束 ${i}: live-left の文の形が違う`);
      else if (!known.has(m[1])) problems.push(`束 ${i}: live-left の題が教材のどの Step の題でもない`);
      else if (/cards\//.test(t)) problems.push(`束 ${i}: live-left の文に経路の名前が入っている`);
    }
  });
  const ups = leftUpdates(batches);
  for (const uid of changedSteps) {
    if (!ups.some((u) => u.title === titles[uid] && u.count >= 1)) problems.push(`${uid}: 左が変わったのに要約の更新が 0 回`);
  }
  for (const uid of unchangedSteps) {
    if (ups.some((u) => u.title === titles[uid])) problems.push(`${uid}: 左が変わらないのに要約が更新された`);
  }
  return problems;
}

const IR_TITLES = (() => {
  const ir = JSON.parse(fs.readFileSync(new URL('../../crates/web/tests/data/ch0_3/ir.json', import.meta.url), 'utf8'));
  return Object.fromEntries(ir.nodes.map((n) => [n.uid, n.step.title]));
})();
const SPEC_LEFT_STEPS = ['main/st-1-1', 'main/st-1-3', 'main/st-1-5', 'main/st-1-6'];

// 属性の写しの判定。写しは OBSERVER の attrsOk と同じ条件を、要素ごとの値で持つ。
const snapAttrs = (page) => page.evaluate((regions) => {
  const root = document.querySelector('[data-testid="workshop-root"]');
  return regions.map((id) => {
    const els = document.querySelectorAll(`[data-testid="${id}"]`);
    const el = els[0];
    return {
      id,
      count: els.length,
      live: el?.getAttribute('aria-live') ?? null,
      atomic: el?.getAttribute('aria-atomic') ?? null,
      role: el?.getAttribute('role') ?? null,
      textChild: !!el && el.childNodes.length <= 1 && [...el.childNodes].every((c) => c.nodeType === 3),
      rootChild: !!el && el.parentElement === root,
      inTabpanel: !!el?.closest('#pane-ops, #pane-artifacts, [role="tabpanel"]'),
    };
  });
}, REGIONS);

export function attrProblems(snap) {
  const out = [];
  for (const s of snap) {
    if (s.count !== 1) out.push(`${s.id} が ${s.count} 個`);
    if (s.live !== 'polite') out.push(`${s.id} の aria-live が polite でない`);
    if (s.atomic !== 'true') out.push(`${s.id} の aria-atomic が true でない`);
    if (s.role !== null) out.push(`${s.id} に role がある`);
    if (!s.textChild) out.push(`${s.id} の子が文字だけでない`);
    if (!s.rootChild) out.push(`${s.id} の親が workshop-root でない`);
    if (s.inTabpanel) out.push(`${s.id} が tabpanel の中にある`);
  }
  return out;
}

// アクセシビリティツリー（CDP）から、欄のノードの性質と部分木の文字を求める。
async function axOf(cdp, page) {
  const { root } = await cdp.send('DOM.getDocument', { depth: -1 });
  const ids = {};
  for (const id of REGIONS) {
    const { nodeId } = await cdp.send('DOM.querySelector', { nodeId: root.nodeId, selector: `[data-testid="${id}"]` });
    const { node } = await cdp.send('DOM.describeNode', { nodeId });
    ids[id] = node.backendNodeId;
  }
  const { nodes } = await cdp.send('Accessibility.getFullAXTree');
  const byId = new Map(nodes.map((n) => [n.nodeId, n]));
  const prop = (n, name) => n.properties?.find((p) => p.name === name)?.value?.value;
  const textOf = (n) => {
    if (n.role?.value === 'StaticText' || n.role?.value === 'InlineTextBox') return n.name?.value ?? '';
    return (n.childIds ?? []).map((c) => textOf(byId.get(c))).join('');
  };
  const out = {};
  for (const id of REGIONS) {
    const n = nodes.find((x) => x.backendDOMNodeId === ids[id]);
    out[id] = n ? { live: prop(n, 'live'), atomic: prop(n, 'atomic'), text: textOf(n) } : null;
  }
  return out;
}

async function openCh1(csp, fn, query = QUERY) {
  let L;
  await withCspMode({ dir: process.env.FANDHE_WEB_TEST_DIR, csp }, (dir) => withServer({ dir, base: BASE }, async (srv) => {
    const { page, context, rec } = await openPage(browser, { origin: srv.origin, viewport: { width: 1280, height: 900 } });
    L = ledger();
    await page.goto(`${srv.url}${query}`);
    await waitMounted(page);
    assert.equal(await page.evaluate(() => typeof window.__fandheTest?.stateJson), 'function', 'test hooks are missing');
    const cdp = await context.newCDPSession(page);
    await cdp.send('DOM.enable');
    await cdp.send('Accessibility.enable');
    await fn({ page, rec, L, cdp });
    await context.close();
  }));
  return L;
}

const statusOf = async (page, uid) => (await engine(page)).stateWithoutLog.run.slices.main.status[uid];
const batches = (page) => page.evaluate(() => window.__lr.batches);

// 束が落ち着くまで（観察器の記録が 2 回続けて同じ件数）待つ。
async function settle(page) {
  let last = -1;
  for (let i = 0; i < 20; i += 1) {
    const n = (await batches(page)).length;
    if (n === last) return;
    last = n;
    await page.waitForTimeout(60);
  }
}

for (const csp of [true, false]) {
  const mode = `CSP ${csp ? 'あり' : 'なし'}`;
  test(`R1: CH-1 を通し、応答の束ごとに live-response がちょうど 1 回更新される（${mode}）`, { timeout: 300000 }, async () => {
    const L = await openCh1(csp, async ({ page, rec, L: led, cdp }) => {
      const S = 'R1';
      await at(page, 'main/st-1-1', 'entered');
      const mounted = await page.evaluate(OBSERVER, { regions: REGIONS, excluded: EXCLUDED });
      led.check(S, 'マウントの直後に 2 つの欄の属性が正しい', mounted === true);
      led.check(S, 'マウントの直後の属性の写しが合格', attrProblems(await snapAttrs(page)).length === 0);
      const d = mouseDriver(page);
      const axChecks = [];
      const checkAx = async (name) => {
        await settle(page);
        const ax = await axOf(cdp, page);
        const dom = await page.evaluate(() => document.querySelector('[data-testid="live-response"]').textContent);
        const ok = REGIONS.every((id) => ax[id]?.live === 'polite' && ax[id]?.atomic === true) && ax['live-response']?.text === dom;
        led.check(S, `AX ツリー（${name}）で 2 つの欄が polite・atomic で文字が DOM と一致`, ok);
        axChecks.push(name);
      };
      let rejected = 0;
      let clarified = 0;
      const reject = async (uid) => {
        rejected += 1;
        await waitCount(page, REJECTED, rejected);
        led.check(S, `${uid} 拒否で進まない`, (await engine(page)).current === uid);
      };
      const clarify = async (uid) => {
        clarified += 1;
        await waitCount(page, CLARIFIED, clarified);
        led.check(S, `${uid} 問い返しで進まない`, (await engine(page)).current === uid);
      };
      const confirmFlow = async (uid, expectedPorts, act, next) => {
        await at(page, uid, 'accepted');
        led.check(S, `${uid} 確認待ちの口`, JSON.stringify(await ports(page)) === JSON.stringify(expectedPorts));
        await act();
        if (next) await arrive(page, d, () => at(page, next, 'entered'));
        else await at(page, uid, 'achieved');
        led.check(S, `${uid} 確認で達成`, (await statusOf(page, uid)) === 'achieved');
      };

      // st-1-1: 拒否（応答）→ 受付（received だけ）→ 左の行を指す。
      await d.send('/hepl');
      await reject('main/st-1-1');
      await checkAx('拒否');
      await d.send('/help');
      await confirmFlow('main/st-1-1', PLAIN, () => d.point('cards/help-1'), 'main/st-1-2');
      await d.completeAndSend('/he', '/help');
      await arrive(page, d, () => at(page, 'main/st-1-3', 'entered'));
      await d.sendMultiline('memo line 1', 'memo line 2');
      await arrive(page, d, () => at(page, 'main/st-1-4', 'entered'));
      // st-1-4: 問い返し → 順序違いの拒否 → Esc → 選択肢。
      await d.send('/new-idea');
      await clarify('main/st-1-4');
      await checkAx('問い返し');
      await d.send('/advance-phase');
      await reject('main/st-1-4');
      await d.esc();
      await confirmFlow('main/st-1-4', CHOICES2, () => d.choose('asked-back'), 'main/st-1-5');
      // st-1-5: 処理中（progress だけの束が続く）に Esc で停止 → 送り直し。
      await at(page, 'main/st-1-5', 'entered');
      await d.send('/make-card sample');
      await page.waitForFunction(([st, pr, n]) => document.querySelector(st)?.getAttribute('data-state') === 'busy'
        && document.querySelectorAll(pr).length >= 1 && document.querySelectorAll(pr).length < n, [STATUS, PROGRESS, STAGES], { timeout: T });
      await d.esc();
      await page.waitForFunction((s) => document.querySelector(s)?.getAttribute('data-state') === 'stopped', STATUS, { timeout: T });
      led.check(S, '停止の行が 1 件', (await page.locator(STOPPED).count()) === 1);
      await checkAx('停止');
      await d.send('/make-card sample');
      await confirmFlow('main/st-1-5', PLAIN, () => d.point('cards/sample'), 'main/st-1-6');
      // st-1-6: 選択肢。
      await at(page, 'main/st-1-6', 'entered');
      await d.choose('opt-right');
      await confirmFlow('main/st-1-6', CHOICES2, () => d.choose('ans-restored'), null);
      await settle(page);
      await checkAx('終わり');

      const bs = await batches(page);
      const problems = judgeBatches(bs);
      for (const p of problems) led.check(S, p, false);
      led.check(S, '束の判定が合格', problems.length === 0);
      led.check(S, '終わりの属性の写しが合格', attrProblems(await snapAttrs(page)).length === 0);

      // L1: 左が変わった Step の要約。
      const eng = await engine(page);
      const changedSteps = eng.review.filter((r) => r.changeCount > 0).map((r) => r.step);
      const unchangedSteps = eng.review.filter((r) => r.changeCount === 0).map((r) => r.step);
      const leftProblems = judgeLeft(bs, { titles: IR_TITLES, changedSteps, unchangedSteps });
      for (const p of leftProblems) led.check('L1', p, false);
      led.check('L1', 'live-left の判定が合格', leftProblems.length === 0);
      for (const uid of SPEC_LEFT_STEPS) led.check('L1', `${uid} は左が変わった Step で要約が出る`, changedSteps.includes(uid) && leftUpdates(bs).some((u) => u.title === IR_TITLES[uid]));
      const axLeft = await axOf(cdp, page);
      const domLeft = await page.evaluate(() => document.querySelector('[data-testid="live-left"]').textContent);
      led.check('L1', 'AX ツリーの live-left の文字が DOM と一致', axLeft['live-left']?.text === domLeft);

      // 空振りの防止。種類ごとの束の数。
      const kindsOf = (b) => b.added.map((a) => a.kind);
      const responses = bs.filter((b) => b.counting > 0);
      const has = (k) => responses.some((b) => kindsOf(b).includes(k));
      led.check(S, '応答が 3 回以上', responses.length >= 3);
      led.check(S, 'rejected の応答が 1 回以上', has('rejected'));
      led.check(S, 'clarified の応答が 1 回以上', has('clarified'));
      led.check(S, 'stopped の応答が 1 回以上', has('stopped'));
      const receivedOnly = bs.filter((b) => b.added.length > 0 && b.added.every((a) => a.kind === 'received'));
      const progressOnly = bs.filter((b) => b.added.length > 0 && b.added.every((a) => a.kind === 'progress'));
      led.check(S, 'received だけの束が 1 回以上で、どれも更新 0 回', receivedOnly.length >= 1 && receivedOnly.every((b) => b.live === 0));
      led.check(S, 'progress だけの束が 1 回以上で、どれも更新 0 回', progressOnly.length >= 1 && progressOnly.every((b) => b.live === 0));
      led.check('L1', '左の変化の要約の更新が 1 回以上', leftUpdates(bs).length >= 1);

      const counts = await collectSafety(page, rec);
      for (const k of nonZero(counts)) led.check(S, `安全の計数 ${k} が 0`, false);
      led.check(S, 'ページ内エラーが 0 件', rec.pageErrors.length === 0 && !rec.crashed);
      led.check(S, 'コンソールの CSP 警告が 0 件', cspConsoleMessages(rec).length === 0);
      led.check(S, '配信元の外への通信が 0 件', rec.external.length === 0);

      // 実測の記録（入力・欄の文は出さない。件数と種類だけ）。
      const perKind = {};
      for (const b of responses) for (const k of new Set(kindsOf(b))) perKind[k] = (perKind[k] ?? 0) + 1;
      console.log(`L1 (${mode}): 左が変わった Step ${changedSteps.length} 件・要約の更新 ${leftUpdates(bs).length} 回・変わらない Step ${unchangedSteps.length} 件`);
      console.log(`R1 (${mode}): 束 ${bs.length}・応答 ${responses.length}（種類別 ${JSON.stringify(perKind)}）・received だけ ${receivedOnly.length}・progress だけ ${progressOnly.length}・live-response の更新 ${bs.reduce((s, b) => s + b.live, 0)}・AX 確認 ${axChecks.length} 回`);
    });
    console.log(`R1 (${mode}): ${L.summary()} 項目`);
    assert.deepEqual(L.failed(), []);
  });
}

for (const csp of [true, false]) {
  const mode = `CSP ${csp ? 'あり' : 'なし'}`;
  test(`L2: 左を変えない Step では要約が更新されない（${mode}）`, { timeout: 300000 }, async () => {
    const L = await openCh1(csp, async ({ page, L: led }) => {
      const S = 'L2';
      await at(page, 'main/st-0-1', 'entered');
      await page.evaluate(OBSERVER, { regions: REGIONS, excluded: EXCLUDED });
      const d = mouseDriver(page);
      await d.choose('opt-right');
      await at(page, 'main/st-0-1', 'accepted');
      await d.point('cards/notice');
      await arrive(page, d, () => at(page, 'main/st-0-2a', 'entered'));
      await d.choose('opt-read-a');
      await at(page, 'main/st-0-2a', 'accepted');
      await d.choose('ans-a-ok');
      await arrive(page, d, () => at(page, 'main/st-0-2b', 'entered'));
      await d.choose('opt-read-b');
      await at(page, 'main/st-0-2b', 'accepted');
      await d.choose('ans-b-ok');
      await arrive(page, d, () => at(page, 'main/st-0-2c', 'entered'));
      await d.choose('opt-read-c');
      await at(page, 'main/st-0-2c', 'accepted');
      await d.choose('ans-c-ok');
      await at(page, 'main/st-0-2c', 'achieved');
      await settle(page);
      const bs = await batches(page);
      const eng = await engine(page);
      const count = (uid) => eng.review.find((r) => r.step === uid)?.changeCount;
      led.check(S, 'st-0-2b・st-0-2c の changeCount が 0', count('main/st-0-2b') === 0 && count('main/st-0-2c') === 0);
      led.check(S, 'st-0-2a の changeCount が 1 以上', count('main/st-0-2a') >= 1);
      const problems = judgeLeft(bs, {
        titles: IR_TITLES,
        changedSteps: ['main/st-0-1', 'main/st-0-2a'],
        unchangedSteps: ['main/st-0-2b', 'main/st-0-2c'],
      });
      for (const p of problems) led.check(S, p, false);
      led.check(S, '判定が合格（変わらない Step の更新 0 回・変わる Step の更新 1 回以上）', problems.length === 0);
      console.log(`L2 (${mode}): 要約の更新 ${leftUpdates(bs).length} 回・changeCount st-0-2a=${count('main/st-0-2a')}・st-0-2b=${count('main/st-0-2b')}・st-0-2c=${count('main/st-0-2c')}`);
    }, '?fixture=ch0-3-chapters&start=s-0-1');
    console.log(`L2 (${mode}): ${L.summary()} 項目`);
    assert.deepEqual(L.failed(), []);
  });
}

// ---- 負の対照 ----
const synth = (added, live, after = '応答 1: x', attrsOk = true) => ({ live, left: 0, leftAfter: '', after, added, attrsOk, counting: added.length });

test('N1: 同じタスクで live-response を 2 回書くと、観察器が 2 件と数える', { timeout: 120000 }, async () => {
  let two;
  await withCspMode({ dir: process.env.FANDHE_WEB_TEST_DIR, csp: true }, (dir) => withServer({ dir, base: BASE }, async (srv) => {
    const { page, context } = await openPage(browser, { origin: srv.origin, viewport: { width: 1280, height: 900 } });
    await page.goto(`${srv.url}${QUERY}`);
    await waitMounted(page);
    await page.evaluate(OBSERVER, { regions: REGIONS, excluded: EXCLUDED });
    await page.evaluate(() => {
      const el = document.querySelector('[data-testid="live-response"]');
      el.textContent = '応答 9: a';
      el.textContent = '応答 10: b';
    });
    await settle(page);
    two = await batches(page);
    await context.close();
  }));
  assert.equal(two.length, 1, '1 つの束');
  assert.equal(two[0].live, 2, '2 回の書き込みは 2 件');
  assert.ok(judgeBatches([{ ...two[0], added: [{ kind: 'rejected', parts: ['b'] }], counting: 1 }]).length > 0, '2 回は不合格');
});

test('N2: 合成した束の列（2 回・0 回・received だけの束での更新）は不合格になる', () => {
  const rejected = [{ kind: 'rejected', parts: ['理由'] }];
  const received = [{ kind: 'received', parts: ['/x'] }];
  assert.deepEqual(judgeBatches([synth(rejected, 1, '応答 1: 理由')]), [], '基準は合格');
  assert.ok(judgeBatches([synth(rejected, 2, '応答 1: 理由')]).length > 0, '2 回');
  assert.ok(judgeBatches([synth(rejected, 0, '応答 1: 理由')]).length > 0, '0 回');
  assert.ok(judgeBatches([synth(received, 1, '応答 1: ')]).length > 0, 'received だけで更新');
  assert.ok(judgeBatches([synth([{ kind: 'progress', parts: ['s'] }], 1)]).length > 0, 'progress だけで更新');
  assert.ok(judgeBatches([synth(rejected, 1, '応答 1: 別の文')]).length > 0, '行の部品の文字が欄に無い');
  assert.deepEqual(judgeBatches([synth(received, 0, '')]), [], 'received だけで更新 0 回は合格');
});

test('N5: 合成した束で、要約の上限（D-123）を外れる形は不合格になる', () => {
  const long = `${'長'.repeat(69)}。${'続'.repeat(200)}`;
  const rej = (reason) => [{ kind: 'rejected', parts: [reason] }];
  assert.deepEqual(judgeBatches([synth(rej(long), 1, `応答 1: ${'長'.repeat(69)}。`)]), [], '文の切れ目で切った形は合格');
  const plain = '無'.repeat(150);
  assert.deepEqual(judgeBatches([synth(rej(plain), 1, `応答 1: ${'無'.repeat(99)}…`)]), [], '「…」で切った形は合格');
  assert.ok(judgeBatches([synth(rej(plain), 1, `応答 1: ${plain}`)]).length > 0, '全文を出すと上限超え');
  assert.ok(judgeBatches([synth(rej(plain), 1, `応答 1: ${'無'.repeat(98)}…`)]).length > 0, '「…」の位置が違う');
  assert.ok(judgeBatches([synth(rej(long), 1, `応答 1: ${'続'.repeat(60)}。`)]).length > 0, '先頭から始まらない');
  assert.ok(judgeBatches([synth(rej(long), 1, `応答 1: ${'長'.repeat(20)}。`)]).length > 0, '半分より前の「。」で切る');
  const short = [{ kind: 'rejected', parts: [`${'あ'.repeat(49)}。`, '次の操作'] }];
  assert.deepEqual(judgeBatches([synth(short, 1, `応答 1: ${'あ'.repeat(49)}。 次の操作`)]), [], '上限以内の全文は合格');
  assert.ok(judgeBatches([synth(short, 1, `応答 1: ${'あ'.repeat(49)}。`)]).length > 0, '上限以内の応答で部品を落とす');
  // 長い応答で先頭の部品だけを残し、後ろを別の文字に差し替えた形（前方一致では見逃していた。codex の指摘 4769192519）。
  const tail = [{ kind: 'rejected', parts: ['理由', '続'.repeat(150)] }];
  assert.deepEqual(judgeBatches([synth(tail, 1, `応答 1: 理由 ${'続'.repeat(96)}…`)]), [], '本体と同じ切り方は合格');
  assert.ok(judgeBatches([synth(tail, 1, `応答 1: 理由 ${'別'.repeat(96)}…`)]).length > 0, '長い応答で後ろを差し替える');
});

test('N3: 写した属性から aria-atomic を外すと、属性の判定が失敗する', () => {
  const ok = REGIONS.map((id) => ({ id, count: 1, live: 'polite', atomic: 'true', role: null, textChild: true, rootChild: true, inTabpanel: false }));
  assert.deepEqual(attrProblems(ok), []);
  const bad = ok.map((s, i) => (i === 0 ? { ...s, atomic: null } : s));
  assert.ok(attrProblems(bad).some((p) => p.includes('aria-atomic')));
  assert.ok(attrProblems(ok.map((s) => ({ ...s, role: 'status' }))).length > 0, 'role が付くと失敗');
  assert.ok(attrProblems(ok.map((s) => ({ ...s, inTabpanel: true }))).length > 0, 'tabpanel の中は失敗');
});

test('N4: 合成した束の列は live-left の判定が不合格にする', () => {
  const titles = { 'main/a': '題 A', 'main/b': '題 B' };
  const base = { titles, changedSteps: ['main/a'], unchangedSteps: ['main/b'] };
  const upd = (text) => ({ ...synth([], 0), left: 1, leftAfter: text });
  assert.deepEqual(judgeLeft([upd('「題 A」: 左の画面が 2 件変わりました')], base), [], '基準は合格');
  assert.ok(judgeLeft([synth([], 0)], base).length > 0, '左が変わったのに更新 0 回');
  assert.ok(judgeLeft([upd('左が変わりました')], base).length > 0, '形の違う文');
  assert.ok(judgeLeft([upd('「題 A」: 左の画面が cards/x 件変わりました')], base).length > 0, '件数でない文');
  assert.ok(judgeLeft([upd('「題 A」: 左の画面が 1 件変わりました'), upd('「題 B」: 左の画面が 1 件変わりました')], base).length > 0, '変わらない Step を名指す');
  assert.ok(judgeLeft([upd('「別の題」: 左の画面が 1 件変わりました')], base).length > 0, '教材にない題');
  assert.ok(judgeLeft([{ ...synth([], 0), left: 0, leftAfter: '「題 A」: 左の画面が 1 件変わりました' }], base).length > 0, '書き込みが無い束の文は更新に数えない');
});
