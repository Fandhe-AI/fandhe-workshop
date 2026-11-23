// 幅 360px で CH-1 の 6 Step を開始点 s-1-1 から模範解答で通し、操作の欠けを数える試験（SHELL-3。TASK-518 2/2。#1019）。
//
// 呼び出し元は `make test-browser`（scripts/test-browser.sh）である。試験の設定（TEST_HOOKS=1）の `?fixture=ch0-3-chapters&start=s-1-1` を
// 幅 360px・高さ 900px で開き、ch0-3-journey.mjs の journey（from: 'main/st-1-1'）を実クリックで流し、CH-1 の最後（st-1-6）の達成の後に
// 「次の章へ進む」を押して main/st-2-1 に入るまで進める。タブは paneAware が要るときだけ選び、選んだ後も走査と同じパネル待ちと両タブの照合をする。
// 数え方は PoC-12 の手順 2（`docs/spec/03-poc/screen-reader-narrow/test-data/measurement-definitions.md`）に合わせる:
//   (1) 模範解答の操作の対象（選択肢・指す行・入力欄と送信ボタン・「次の章へ進む」）は、操作の直前に、見えない・押せない・はみ出すを数える
//       （見えない = 描画されていないか、自身か祖先が透明か、スクロールで入れた後も表示領域と重ならない。押せない = 中心の elementFromPoint が自身か子孫でない。
//       はみ出す = 左端が 0 より左か、右端が 360px を 0.5px 超える）
//   (2) 各 Step に入った時点と確認待ちになった時点で、操作・成果物の両方のタブを開き、描画されている操作可能な要素の全部について、
//       はみ出す・押せない（覆われている）を数える（(3)(4) も両方のタブで測る）
//       枠の表示が要る部品（保存・書き出し・削除・読み込みの label・2 つのタブ）が描画されていなければ「欠落」に数える（走査は描画されていない要素を除くため）
//   (3) 同じ時点で、ページの scrollWidth が 360 以下（横スクロール。1 つの時点につき 1 件）
//   (4) 同じ時点で、24×24 CSS ピクセル未満の操作対象（a11y::TARGET_SIZE_SELECTOR と同じ集合）が 0 件
//   欠けの 1 件は（Step, 要素, 種類）の組を重複なしで数える。流れの確認は journey の台帳（入力待ち・確認待ちの口、拒否・問い返しで
//   進まないこと、章の境目）と、開始点・終わりの確かめを合わせたもの。
// 送信は入力を済ませた後に送信ボタンを測ってから実クリックで押す（Enter は glue がボタンの click() を呼び、ポインターで押せなくても通るため）。
// 負の対照（CSSOM の el.style だけで変える）: 幅 500px の要素は (3) を、送信ボタンの覆いは (1)・(2) の押せないを、
// `pointer-events: none` のボタン（中心で祖先が返る）は (2) の押せないを、透明にしたボタンは (1) の見えないを、高さ 20px のボタンは (4) を出す。
// 範囲外: 4 幅の観察（TASK-368）、縦の長さ・読みやすさ（人の評価。TASK-387）、Tab の出入り（tab-exit・shell-boundary）。
// 前提: 操作要素が、受講者がスクロールできない枠（overflow: hidden・clip）に切り取られていない。切り取られていれば「前提外」の欠けとして
//   数えて失敗させる（枠の中に収まるだけなら数えない。2026-11-22 の CH-1 の通しの全 21 時点で 0 件）。前提の外の画面の判定は扱わない（docs/testing.md の限界）。
// 出力には testid・件数・合否だけを出す（入力した値は出さない）。
// 入力: FANDHE_WEB_TEST_DIR（TEST_HOOKS=1）。未設定・不在は失敗にする。
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import {
  launchBrowser, channelFromEnv, withServer, openPage, summarize, waitMounted,
} from './harness.mjs';
import {
  ledger, mouseDriver, journey, paneAware, engine, choiceSel, rowSel, decideSel, reviseSel, DRAFT, SUBMIT, NEXT, T,
} from './ch0-3-journey.mjs';

const BASE = '/fandhe-shell-narrow-ch1/';
const QUERY = '?fixture=ch0-3-chapters&start=s-1-1';
const WIDTH = 360;
const HEIGHT = 900;
// a11y::TARGET_SIZE_SELECTOR の写し（正は crates/web/src/a11y.rs）。
const TARGETS = 'button, select, input:not([type="hidden"]), [data-action]';
// 幅 959px 以下の tablist の 2 つのタブ（DOM の id）。
const PANES = ['pane-tab-ops', 'pane-tab-artifacts'];
// タブとパネルの対応（crates/web/src/a11y.rs の PaneTab::tab_id・panel_id）。タブの aria-controls を信じず、この対応で照合する。
const PANEL_OF = { 'pane-tab-ops': 'pane-ops', 'pane-tab-artifacts': 'pane-artifacts' };
// PoC-12 の (2) の「操作可能な要素」。
// 読み込みのファイル選択を開く label（`.sh-import-label`）も含める（shell-narrow と同じく、ファイル入力とは別に測る）。
// 指せる行など `data-action` だけを持つ要素も、ポインターの操作の対象として含める（`tabindex` が外れても押せるため）。
const OPERABLE = 'button, textarea, select, input:not([type="hidden"]), a[href], [role="tab"], [tabindex]:not([tabindex^="-"]), [data-action], .sh-import-label';
// SHELL-3 の枠の契約で、どの時点でも表示が要る部品（shell-narrow.test.mjs の FRAME と同じ。ファイル入力は label で測る）。
// 走査は描画されていない要素を除くため、これらは別に、どのタブでも描画されていることを確かめる（隠れると「欠落」に数える）。
const REQUIRED = ['[data-testid="checkpoint-save"]', '[data-testid="shell-export"]', '[data-testid="shell-delete"]', '.sh-import-label', '#pane-tab-ops', '#pane-tab-artifacts'];
let browser;

before(async () => {
  const dir = process.env.FANDHE_WEB_TEST_DIR;
  assert.ok(
    dir && fs.statSync(dir, { throwIfNoEntry: false })?.isDirectory(),
    'FANDHE_WEB_TEST_DIR must point to a web directory built with TEST_HOOKS=1',
  );
  browser = await launchBrowser({ channel: channelFromEnv() });
});

after(async () => {
  if (browser) await browser.close();
});

// 要素が、祖先の受講者がスクロールできない枠（overflow: hidden・clip）の表示範囲（境界線とスクロールバーを除いた内側）から
// 0.5px を超えてはみ出しているか（その軸の overflow が hidden・clip のときだけ見る）。枠があっても中に収まっていれば偽
// （装飾の枠を前提外に数えない）。ページの中で動かす。
const CLIPPED_BY_FRAME = (el) => {
  const r = el.getBoundingClientRect();
  const cut = (v) => v === 'hidden' || v === 'clip';
  for (let n = el.parentElement; n instanceof Element; n = n.parentElement) {
    const o = getComputedStyle(n);
    const c = n.getBoundingClientRect();
    const l = c.left + n.clientLeft;
    const t = c.top + n.clientTop;
    if (cut(o.overflowX) && (r.left < l - 0.5 || r.right > l + n.clientWidth + 0.5)) return true;
    if (cut(o.overflowY) && (r.top < t - 0.5 || r.bottom > t + n.clientHeight + 0.5)) return true;
  }
  return false;
};

// (1) 操作の対象 1 つの観察。スクロールで表示領域に入れてから測る。識別子と欠けの種類の列を返す。
async function targetFaults(page, sel) {
  const loc = page.locator(sel).first();
  if ((await loc.count()) === 0 || !(await loc.isVisible())) return { id: sel, kinds: ['見えない'] };
  // 前提: 受講者がスクロールできない枠（overflow: hidden・clip）に切り取られていない。スクロールで入れる前に測る
  // （入れると、その枠の中も動いて届かない位置が見えるに数えうる）。画面全体の走査と同じ判定。
  const outside = await loc.evaluate(CLIPPED_BY_FRAME);
  await loc.scrollIntoViewIfNeeded();
  const r = await loc.evaluate((node, [w, h]) => {
    // 要素の識別子。testid に、選択肢・行・承認の決定・直す対象の値を足す（同じ testid の要素を区別する）。2 つの観察で同じ形にする。
    const id = (el) => {
      const extra = ['data-choice', 'data-row', 'data-decision', 'data-revise-target']
        .map((a) => el.getAttribute(a)).filter((v) => v !== null);
      return `${el.tagName.toLowerCase()}[${el.getAttribute('data-testid') ?? '-'}${el.id ? `#${el.id}` : ''}${extra.length ? `:${extra.join(':')}` : ''}]`;
    };
    const b = node.getBoundingClientRect();
    const kinds = [];
    // 自身か祖先が透明（opacity 0）なら、寸法があり押せても見えない。
    let transparent = false;
    for (let n = node; n instanceof Element; n = n.parentElement) {
      if (Number(getComputedStyle(n).opacity) === 0) transparent = true;
    }
    if (transparent || b.width === 0 || b.height === 0 || b.bottom <= 0 || b.top >= h || b.right <= 0 || b.left >= w) kinds.push('見えない');
    if (b.left < 0 || b.right > w + 0.5) kinds.push('はみ出す');
    const top = document.elementFromPoint(b.left + b.width / 2, b.top + b.height / 2);
    if (!(top !== null && (top === node || node.contains(top)))) kinds.push('押せない');
    return { id: id(node), kinds };
  }, [WIDTH, HEIGHT]);
  if (outside) r.kinds.unshift('前提外');
  return r;
}

// (2)〜(4) その時点の画面全体の観察。要素の識別子は (1) と同じ形。
const screenFaults = (page) => page.evaluate(([operable, targets, w, required]) => {
  // 要素の識別子。testid に、選択肢・行・承認の決定・直す対象の値を足す（同じ testid の要素を区別する）。2 つの観察で同じ形にする。
  const id = (el) => {
    const extra = ['data-choice', 'data-row', 'data-decision', 'data-revise-target']
      .map((a) => el.getAttribute(a)).filter((v) => v !== null);
    return `${el.tagName.toLowerCase()}[${el.getAttribute('data-testid') ?? '-'}${el.id ? `#${el.id}` : ''}${extra.length ? `:${extra.join(':')}` : ''}]`;
  };
  // 描画されているか。選ばれていない領域（display: none の祖先）・box を持たない要素（display: contents）・visibility: hidden は除く。
  // 寸法が 0 に潰れていても描画されている要素は除かず、下で見えない・24px 未満に数える（選択中の領域で潰れた操作対象を見逃さない）。
  const shown = (el) => el.checkVisibility({ visibilityProperty: true });
  const faults = [];
  // 表示が要る枠の部品が、描画されている要素として 1 つ以上ある（無い・隠れたは「欠落」。描画されていれば下の走査で測る）。
  for (const sel of required) {
    if (![...document.querySelectorAll(sel)].some(shown)) faults.push({ id: sel, kind: '欠落' });
  }
  // 縦に画面の外の要素は、スクロールで表示領域に入れてから測る（最後に元のスクロール位置へ戻す）。
  const sx = window.scrollX;
  const sy = window.scrollY;
  // CLIPPED_BY_FRAME の写し（ページの中の関数は引数で渡せず、CSP が eval を禁じるため複製する。2 か所で同じ形にする）。
  const clippedByAncestor = (el) => {
    const r = el.getBoundingClientRect();
    const cut = (v) => v === 'hidden' || v === 'clip';
    for (let n = el.parentElement; n instanceof Element; n = n.parentElement) {
      const o = getComputedStyle(n);
      const c = n.getBoundingClientRect();
      const l = c.left + n.clientLeft;
      const t = c.top + n.clientTop;
      if (cut(o.overflowX) && (r.left < l - 0.5 || r.right > l + n.clientWidth + 0.5)) return true;
      if (cut(o.overflowY) && (r.top < t - 0.5 || r.bottom > t + n.clientHeight + 0.5)) return true;
    }
    return false;
  };
  // 自身か祖先が透明（opacity 0）なら、寸法があっても見えない。
  const transparent = (el) => {
    for (let n = el; n instanceof Element; n = n.parentElement) {
      if (Number(getComputedStyle(n).opacity) === 0) return true;
    }
    return false;
  };
  for (const el of document.querySelectorAll(operable)) {
    if (!shown(el)) continue;
    // 前提: 受講者がスクロールできない枠（overflow: hidden・clip）に切り取られていない。切り取られていれば「前提外」の欠けにして失敗させる
    // （スクロールで入れる測り方が、受講者の届かない位置を見えるに数えうるため。2026-11-22 の CH-1 の通しの 21 時点で 0 件）。
    // スクロールで入れる前（祖先の位置は前の要素の分を戻した後）に測る。
    if (clippedByAncestor(el)) faults.push({ id: id(el), kind: '前提外' });
    if (transparent(el)) faults.push({ id: id(el), kind: '見えない' });
    const r0 = el.getBoundingClientRect();
    if (r0.width === 0 || r0.height === 0) {
      faults.push({ id: id(el), kind: '見えない' });
      continue;
    }
    // 無効の要素は押せない（CH-1 の通しの時点で無効にするボタンは無い。2026-11-22 の観察）。無効な fieldset の中のように
    // 祖先から効く無効も `:disabled` で拾い、`aria-disabled` は祖先に付いたものも見る。
    if (el.matches(':disabled') || el.closest('[aria-disabled="true"]') !== null) faults.push({ id: id(el), kind: '押せない' });
    let r = el.getBoundingClientRect();
    if (r.left < 0 || r.right > w + 0.5) faults.push({ id: id(el), kind: 'はみ出す' });
    // 表示されている範囲は、ウィンドウと切り取る祖先（overflow が visible 以外）の表示範囲の重なり。祖先の表示範囲は
    // 境界線とスクロールバーを除いた内側（clientLeft・clientTop から clientWidth・clientHeight）。祖先は切り取る軸だけで狭める
    // （`overflow-x: clip; overflow-y: visible` のように片軸だけの祖先で、もう一方の軸を狭めない）。
    const scrollers = [];
    for (let n = el.parentElement; n instanceof Element; n = n.parentElement) {
      const o = getComputedStyle(n);
      const x = o.overflowX !== 'visible';
      const y = o.overflowY !== 'visible';
      if (x || y) scrollers.push({ n, x, y });
    }
    const clip = (rect) => scrollers.reduce((a, { n, x, y }) => {
      const c = n.getBoundingClientRect();
      const l = c.left + n.clientLeft;
      const t = c.top + n.clientTop;
      return {
        l: x ? Math.max(a.l, l) : a.l,
        r: x ? Math.min(a.r, l + n.clientWidth) : a.r,
        t: y ? Math.max(a.t, t) : a.t,
        b: y ? Math.min(a.b, t + n.clientHeight) : a.b,
      };
    }, { l: Math.max(rect.left, 0), r: Math.min(rect.right, window.innerWidth), t: Math.max(rect.top, 0), b: Math.min(rect.bottom, window.innerHeight) });
    // スクロールで動かす祖先の位置を控え、測った後に戻す（次の要素の測定に持ち越さない）。
    const saved = scrollers.map(({ n }) => [n, n.scrollLeft, n.scrollTop]);
    let v = clip(r);
    if (!(v.r > v.l && v.b > v.t)) {
      el.scrollIntoView({ block: 'center', inline: 'nearest', behavior: 'instant' });
      r = el.getBoundingClientRect();
      v = clip(r);
    }
    // 覆われているかは、表示されている範囲の中心で判定する（一部だけ見えている要素も測る。外の部分は elementFromPoint が引けない）。
    const vl = v.l;
    const vr = v.r;
    const vt = v.t;
    const vb = v.b;
    const cx = (vl + vr) / 2;
    const cy = (vt + vb) / 2;
    if (!(vr > vl && vb > vt)) {
      // スクロールで入れても表示領域と重ならない（届かない）要素は見えない。
      faults.push({ id: id(el), kind: '見えない' });
    } else {
      const top = document.elementFromPoint(cx, cy);
      // 祖先が返る（`pointer-events: none` など）のも押せないに数える。
      if (!(top !== null && (top === el || el.contains(top)))) faults.push({ id: id(el), kind: '押せない' });
    }
    // 次の要素の測定に前の要素のスクロール（縦・横。ページとスクロールできる祖先）を持ち越さない。
    for (const [n, l, t] of saved) {
      n.scrollLeft = l;
      n.scrollTop = t;
    }
    window.scrollTo(sx, sy);
  }
  window.scrollTo(sx, sy);
  const small = [...document.querySelectorAll(targets)]
    .filter((el) => shown(el) && (el.getBoundingClientRect().width < 24 || el.getBoundingClientRect().height < 24))
    .map(id);
  const de = document.documentElement;
  return { faults, small, scrollWidth: de.scrollWidth };
}, [OPERABLE, TARGETS, WIDTH, REQUIRED]);

// 操作の直前に対象を測る包み。`point` は成果物のタブ、それ以外は操作のタブを paneAware が選んだ後に測る。
// 送信は、入力（改行・補完を含む）を済ませた後に送信ボタンを測ってから実クリックで押す（Enter は glue がボタンの click() を
// 呼ぶため、ポインターで押せないボタンでも通ってしまう）。
// `beforeNext` は「次の章へ進む」を押す直前に呼ぶ口（章の終わりの画面を走査する。ボタンの大きさは (4) で測る）。
// `afterSelect` は paneAware がタブを押した後に呼ぶ口（走査の selectPane と同じパネル待ちと両タブの照合をする）。
function measuringDriver(page, inner, record, beforeNext, afterSelect) {
  const measure = async (sel) => {
    const { id, kinds } = await targetFaults(page, sel);
    for (const kind of kinds) record(id, kind);
  };
  const before = (sels, fn) => async (...args) => {
    for (const sel of sels(...args)) await measure(sel);
    return fn(...args);
  };
  const clickSubmit = async () => {
    await measure(SUBMIT);
    await page.click(SUBMIT, { timeout: T });
  };
  return paneAware(page, {
    ...inner,
    choose: before((id) => [choiceSel(id)], inner.choose),
    point: before((path) => [rowSel(path)], inner.point),
    decide: before((d) => [decideSel(d)], inner.decide),
    revise: before((t) => [reviseSel(t)], inner.revise),
    async send(text) {
      await measure(DRAFT);
      await page.fill(DRAFT, text);
      await clickSubmit();
    },
    async sendMultiline(first, second) {
      await measure(DRAFT);
      await page.fill(DRAFT, first);
      await page.press(DRAFT, 'Shift+Enter');
      await page.keyboard.type(second);
      await clickSubmit();
    },
    async completeAndSend(prefix, completed) {
      await measure(DRAFT);
      await page.fill(DRAFT, prefix);
      await page.press(DRAFT, 'Tab');
      await page.waitForFunction(([sel, v]) => document.querySelector(sel)?.value === v, [DRAFT, completed], { timeout: T });
      await clickSubmit();
    },
    esc: before(() => [DRAFT], inner.esc),
    // 章の終わりの画面を走査（タブの選び直しでスクロールが変わりうる）してから、押す直前のボタンを測る。
    nextChapter: async () => {
      await beforeNext();
      await measure(NEXT);
      return inner.nextChapter();
    },
  }, { clicks: 0, afterSelect });
}

// タブを押し、対応するパネル（PANEL_OF）が表示され、もう一方が隠れるのを待つ（押しただけでは切り替わった保証がなく、
// タブの aria-controls だけを信じると、違うパネルを指していても通る）。戻りは、切り替えた後の両方のタブの状態が
// 正しいか（tabsMatch）。
async function selectPane(page, pane) {
  await page.click(`#${pane}`, { timeout: T });
  await waitPane(page, pane, T);
  return tabsMatch(page, pane);
}

// 押したタブの対応のパネルが表示され、もう一方が DOM にあって隠れるまで待つ。`timeout` を過ぎると Playwright の TimeoutError で失敗する。
async function waitPane(page, pane, timeout) {
  const want = PANEL_OF[pane];
  const other = PANEL_OF[PANES.find((p) => p !== pane)];
  await page.waitForFunction(([panelId, otherId]) => {
    const panel = document.getElementById(panelId);
    const rest = document.getElementById(otherId);
    if (!panel || panel.hidden) return false;
    const cs = getComputedStyle(panel);
    const shown = cs.display !== 'none' && cs.visibility === 'visible' && Number(cs.opacity) > 0 && panel.getBoundingClientRect().height > 0;
    // もう一方のパネルも DOM にあり、隠れている（無いと、そのタブの aria-controls が存在しないパネルを指したまま通る）。
    const restHidden = rest !== null && getComputedStyle(rest).display === 'none';
    return shown && restHidden;
  }, [want, other], { timeout });
}

// 切り替えた後の両方のタブが、aria-controls で対応のパネル（PaneTab::panel_id）を指し、押したタブだけが
// aria-selected="true" で、もう一方が "false" か（排他の選択。shell-tabs.test.mjs の expectSelected と同じ）。
async function tabsMatch(page, pane) {
  return page.evaluate(([panelOf, selected]) => Object.entries(panelOf).every(([id, panelId]) => {
    const tab = document.getElementById(id);
    return tab?.getAttribute('aria-controls') === panelId
      && tab.getAttribute('aria-selected') === (id === selected ? 'true' : 'false');
  }), [PANEL_OF, pane]);
}

// 1 回の通し。欠けの組と台帳を返す。
async function run(srv) {
  const { page, context, rec } = await openPage(browser, { origin: srv.origin, viewport: { width: WIDTH, height: HEIGHT } });
  const L = ledger();
  // 欠けの組（Step, 要素, 種類）。
  const faults = new Set();
  const add = (key) => faults.add(key);
  const overflow = new Set();
  const small = new Set();
  let current = 'main/st-1-1';
  let points = 0;
  await page.goto(`${srv.url}${QUERY}`);
  await waitMounted(page);
  L.check('open', '開始点 s-1-1 の CH-1 の先頭で開く', (await engine(page)).current === 'main/st-1-1');
  // タブの aria-controls が対応のパネルを指さなかったことが一度でもあれば偽（終わりに台帳の 1 項目で確かめる）。
  let controlsOk = true;
  const select = async (pane) => {
    if (!(await selectPane(page, pane))) controlsOk = false;
  };
  const scan = async (uid, status, pane) => {
    const o = await screenFaults(page);
    for (const f of o.faults) add(`${uid} ${f.id} ${f.kind}`);
    if (o.scrollWidth > WIDTH) overflow.add(`${uid}/${status}/${pane}`);
    for (const s of o.small) small.add(`${uid} ${s}`);
  };
  // 各時点で、操作・成果物の両方のタブを開いて走査し、元のタブに戻す（見えている側だけでは片方の欠けを見逃す）。
  const onStep = async (uid, status) => {
    current = uid;
    points += 1;
    const selected = await page.getAttribute('[data-testid="pane-tab"][aria-selected="true"]', 'id');
    for (const pane of PANES) {
      await select(pane);
      await scan(uid, status, pane);
    }
    if (selected) await select(selected);
  };
  const record = (id, kind) => add(`${current} ${id} ${kind}`);
  // 章の終わり（st-1-6 の達成の後。「次の章へ進む」が出ている）の画面も、操作のタブで (2)〜(4) を走査する。
  const beforeNext = async () => {
    await select('pane-tab-ops');
    await scan(current, 'chapter-end', 'pane-tab-ops');
    points += 1;
  };
  // 指す行の操作などで paneAware がタブを切り替えたときも、走査と同じパネル待ちと両タブの照合をする。
  const afterSelect = async (pane) => {
    await waitPane(page, pane, T);
    if (!(await tabsMatch(page, pane))) controlsOk = false;
  };
  const d = measuringDriver(page, mouseDriver(page), record, beforeNext, afterSelect);
  // 操作が失敗して通しが止まっても、それまでに数えた欠けと止まった Step を出してから失敗させる。
  try {
    await journey(page, d, '360px', L, 'main/st-2-1', { chaptered: true, onStep, from: 'main/st-1-1' });
  } catch (err) {
    await context.close();
    assert.fail(`journey stopped at ${current}: ${err.message.split('\n')[0]}; faults=${JSON.stringify([...faults])}`
      + ` overflow=${JSON.stringify([...overflow])} small=${JSON.stringify([...small])}`);
  }
  const e = await engine(page);
  L.check('end', 'main/st-2-1 に入った', e.current === 'main/st-2-1');
  L.check('end', 'CH-1 の 6 Step がすべて達成', ['1', '2', '3', '4', '5', '6']
    .every((n) => e.stateWithoutLog.run.slices.main?.status?.[`main/st-1-${n}`] === 'achieved'));
  L.check('end', '切り替えた後の両方のタブが対応のパネル（PaneTab::panel_id）を指し、選択が排他', controlsOk);
  L.check('end', 'エンジンの警告・無視が 0 件', e.log.filter((r) => r.kind === 'warning' || r.kind === 'ignored').length === 0);
  const s = summarize(rec);
  L.check('end', 'ページ内のエラー・CSP 違反が 0 件', s.pageErrors === 0 && s.csp === 0);
  await context.close();
  return {
    L, faults: [...faults], overflow: [...overflow], small: [...small], points,
  };
}

test('幅 360px で CH-1 を s-1-1 から模範解答で通すと、操作の欠けが 0 件で流れの確認がすべて通る', { timeout: 300000 }, async () => {
  await withServer({ dir: process.env.FANDHE_WEB_TEST_DIR, base: BASE }, async (srv) => {
    const r = await run(srv);
    console.log(`diagnostic 360px CH-1: flow=${r.L.summary()} points=${r.points} faults=${r.faults.length} overflow=${r.overflow.length} small=${r.small.length}`);
    assert.deepEqual(r.L.failed(), [], 'flow checks');
    // journey の CH-1 の 18 項目と、開始点・終わりの 6 項目（docs/testing.md 5.532）。
    assert.equal(r.L.items.length, 24, 'flow checks count');
    // 入力待ち 6 時点（st-1-1〜st-1-6）と確認待ち 4 時点（st-1-1・st-1-4・st-1-5・st-1-6）と章の終わり 1 時点。
    assert.equal(r.points, 11, 'measured 11 screen states');
    assert.deepEqual(r.faults, [], 'operation faults (step, element, kind)');
    assert.deepEqual(r.overflow, [], 'horizontal scroll (scrollWidth > 360)');
    assert.deepEqual(r.small, [], 'targets smaller than 24x24');
  });
});

// 負の対照: 数え方が素通りでないこと。開いた直後の画面に CSSOM（el.style）だけで手を入れ、(1)・(2)・(3) を別々に確かめる。
// 送信ボタンを覆うと実クリックで通しが進まないため、通しは流さず、測る関数を直接呼ぶ。
test('対照: 幅 500px の要素・送信ボタンの覆い・pointer-events の無いボタンを検出する', async () => {
  await withServer({ dir: process.env.FANDHE_WEB_TEST_DIR, base: BASE }, async (srv) => {
    const { page, context } = await openPage(browser, { origin: srv.origin, viewport: { width: WIDTH, height: HEIGHT } });
    await page.goto(`${srv.url}${QUERY}`);
    await waitMounted(page);
    const clean = await screenFaults(page);
    assert.deepEqual(clean.faults, [], 'baseline screen has no fault');
    assert.ok(clean.scrollWidth <= WIDTH, 'baseline has no horizontal scroll');
    assert.deepEqual((await targetFaults(page, SUBMIT)).kinds, [], 'baseline submit button is fine');

    await page.evaluate((sel) => {
      const wide = document.createElement('div');
      wide.style.width = '500px';
      wide.style.height = '1px';
      document.body.append(wide);
      const btn = document.querySelector(sel);
      btn.parentElement.style.position = 'relative';
      const cover = document.createElement('div');
      cover.style.position = 'absolute';
      cover.style.zIndex = '10';
      cover.style.inset = '0';
      btn.parentElement.append(cover);
    }, SUBMIT);
    const covered = (faults) => faults.some((f) => f.id.includes('[submit-input]') && f.kind === '押せない');
    const t = await targetFaults(page, SUBMIT);
    assert.ok(t.id.includes('[submit-input]') && t.kinds.includes('押せない'), '(1) covered submit button');
    const o = await screenFaults(page);
    assert.ok(covered(o.faults), '(2) covered submit button on the screen scan');
    assert.ok(o.scrollWidth > WIDTH, '(3) wide element makes horizontal scroll');

    // 高さ 20px のボタンは (4) の 24px 未満に数える。
    await page.evaluate(() => {
      const small = document.createElement('button');
      small.type = 'button';
      small.setAttribute('data-testid', 'small-probe');
      small.textContent = 'x';
      small.style.cssText = 'min-height: 0; height: 20px; width: 40px;';
      document.body.prepend(small);
    });
    assert.ok((await screenFaults(page)).small.some((id) => id.includes('[small-probe]')), '(4) a 20px-high button is a small target');
    // 内側のスクロール領域の外にあるが、スクロールで届くボタンは欠けにならない。測った後に領域の位置は元に戻る。
    await page.evaluate(() => {
      const box = document.createElement('div');
      box.setAttribute('data-testid', 'scroll-probe-box');
      box.style.cssText = 'height: 60px; overflow: auto;';
      const pad = document.createElement('div');
      pad.style.cssText = 'height: 300px;';
      const b = document.createElement('button');
      b.type = 'button';
      b.setAttribute('data-testid', 'scroll-probe');
      b.textContent = 'scroll probe';
      b.style.cssText = 'min-height: 32px;';
      box.append(pad, b);
      document.body.prepend(box);
    });
    const inner = await screenFaults(page);
    assert.ok(!inner.faults.some((f) => f.id.includes('[scroll-probe]')), `(2) a button reachable by an inner scroll: ${JSON.stringify(inner.faults)}`);
    assert.equal(await page.evaluate(() => document.querySelector('[data-testid="scroll-probe-box"]').scrollTop), 0, 'inner scroll restored');
    // overflow: hidden の領域に切り取られたボタンは、前提外として数える（前提の検査が素通りでないこと）。領域に収まるボタンは数えない。境界線のあるスクロール領域で
    // 端だけが見えるボタンは、境界線を除いた内側で中心を取るので欠けにならない。
    await page.evaluate(() => {
      const probe = (testid, box) => {
        const wrap = document.createElement('div');
        wrap.style.cssText = box;
        const pad = document.createElement('div');
        pad.style.cssText = 'height: 300px;';
        const b = document.createElement('button');
        b.type = 'button';
        b.setAttribute('data-testid', testid);
        b.textContent = testid;
        b.style.cssText = 'min-height: 32px;';
        wrap.append(pad, b);
        document.body.prepend(wrap);
        return wrap;
      };
      probe('hidden-probe', 'height: 60px; overflow: hidden;');
      // 枠の中に収まる装飾の枠（overflow: hidden。中の余白を 0 にしてボタンが収まる）は切り取っていない。
      probe('frame-probe', 'overflow: hidden; border-radius: 8px;').firstChild.style.height = '0';
      const edge = probe('border-probe', 'box-sizing: content-box; height: 316px; overflow: auto; border-bottom: 40px solid;');
      // ボタンの上端の 16px だけが内側に見え、残りは下の境界線の裏に隠れる位置。
      edge.scrollTop = 0;
    });
    // 横だけ切り取る祖先（overflow-x: clip・overflow-y: visible）の下へはみ出して見えるボタンは、縦の範囲を狭めないので欠けにならない。
    await page.evaluate(() => {
      const wrap = document.createElement('div');
      wrap.style.cssText = 'height: 10px; overflow-x: clip; overflow-y: visible; margin-bottom: 60px;';
      const b = document.createElement('button');
      b.type = 'button';
      b.setAttribute('data-testid', 'axis-probe');
      b.textContent = 'axis probe';
      b.style.cssText = 'min-height: 32px; margin-top: 20px;';
      wrap.append(b);
      document.body.prepend(wrap);
    });
    const clipped = await screenFaults(page);
    assert.ok(!clipped.faults.some((f) => f.id.includes('[axis-probe]')), `(2) a button below an ancestor that clips only the x axis: ${JSON.stringify(clipped.faults)}`);
    assert.ok(clipped.faults.some((f) => f.id.includes('[hidden-probe]') && f.kind === '前提外'), `(2) a button inside overflow: hidden is out of the precondition: ${JSON.stringify(clipped.faults)}`);
    assert.ok(!clipped.faults.some((f) => f.id.includes('[border-probe]')), `(2) a button partly visible above a scroll border: ${JSON.stringify(clipped.faults)}`);
    assert.ok(!clipped.faults.some((f) => f.id.includes('[frame-probe]')), `(2) a button that fits inside an overflow: hidden frame: ${JSON.stringify(clipped.faults)}`);
    // (1) も同じ判定: 切り取られたボタンは前提外、枠に収まるボタンは前提外にしない。
    assert.ok((await targetFaults(page, '[data-testid="hidden-probe"]')).kinds.includes('前提外'), '(1) a button clipped by overflow: hidden');
    assert.ok(!(await targetFaults(page, '[data-testid="frame-probe"]')).kinds.includes('前提外'), '(1) a button that fits inside an overflow: hidden frame');

    // 隠した書き出しのボタン（display: none）は、走査から除かれても、枠の表示が要る部品の「欠落」に数える。
    await page.evaluate(() => { document.querySelector('[data-testid="shell-export"]').style.display = 'none'; });
    assert.ok((await screenFaults(page)).faults.some((f) => f.id === '[data-testid="shell-export"]' && f.kind === '欠落'), '(2) a hidden export button is missing');
    // 無効にした書き出しのボタンは、画面全体の走査 (2) で押せないに数える。
    const disabled = await openPage(browser, { origin: srv.origin, viewport: { width: WIDTH, height: HEIGHT } });
    await disabled.page.goto(`${srv.url}${QUERY}`);
    await waitMounted(disabled.page);
    await disabled.page.evaluate(() => { document.querySelector('[data-testid="shell-export"]').disabled = true; });
    assert.ok((await screenFaults(disabled.page)).faults.some((f) => f.id.includes('[shell-export]') && f.kind === '押せない'), '(2) disabled export button');
    // 祖先から効く無効: 親の aria-disabled と、無効な fieldset の中へ移したボタン（どちらもボタン自身の disabled は偽）。
    const exportLocked = async (label, lock) => {
      await disabled.page.evaluate(lock);
      assert.ok((await screenFaults(disabled.page)).faults.some((f) => f.id.includes('[shell-export]') && f.kind === '押せない'), label);
    };
    await exportLocked('(2) aria-disabled on the parent', () => {
      const b = document.querySelector('[data-testid="shell-export"]');
      b.disabled = false;
      b.parentElement.setAttribute('aria-disabled', 'true');
    });
    await exportLocked('(2) inside a disabled fieldset', () => {
      const b = document.querySelector('[data-testid="shell-export"]');
      b.parentElement.removeAttribute('aria-disabled');
      const fs = document.createElement('fieldset');
      fs.disabled = true;
      b.before(fs);
      fs.append(b);
    });
    // 描画されているのに寸法が 0 に潰れた操作対象は、(2) の見えないと (4) の 24px 未満に数える（選ばれていない領域の要素とは区別する）。
    await disabled.page.evaluate(() => {
      const b = document.querySelector('[data-testid="shell-export"]');
      b.closest('fieldset')?.replaceWith(b);
      b.style.cssText = 'height: 0; min-height: 0; padding: 0; border: 0; overflow: hidden;';
    });
    const collapsed = await screenFaults(disabled.page);
    assert.ok(collapsed.faults.some((f) => f.id.includes('[shell-export]') && f.kind === '見えない'), '(2) a collapsed export button');
    assert.ok(collapsed.small.some((id) => id.includes('[shell-export]')), '(4) a collapsed export button is a small target');
    await disabled.context.close();

    // 透明な送信ボタンは (1) で見えないに数え、画面全体の走査 (2) でも見えないに数える。
    const faded = await openPage(browser, { origin: srv.origin, viewport: { width: WIDTH, height: HEIGHT } });
    await faded.page.goto(`${srv.url}${QUERY}`);
    await waitMounted(faded.page);
    await faded.page.evaluate((sel) => { document.querySelector(sel).parentElement.style.opacity = '0'; }, SUBMIT);
    assert.ok((await targetFaults(faded.page, SUBMIT)).kinds.includes('見えない'), '(1) transparent submit button');
    assert.ok((await screenFaults(faded.page)).faults.some((f) => f.id.includes('[submit-input]') && f.kind === '見えない'), '(2) transparent submit button');
    await faded.context.close();

    // 祖先が返る形（pointer-events: none）も (2) で押せないに数える。
    const reload = await openPage(browser, { origin: srv.origin, viewport: { width: WIDTH, height: HEIGHT } });
    await reload.page.goto(`${srv.url}${QUERY}`);
    await waitMounted(reload.page);
    await reload.page.evaluate((sel) => { document.querySelector(sel).style.pointerEvents = 'none'; }, SUBMIT);
    assert.ok(covered((await screenFaults(reload.page)).faults), '(2) submit button without pointer events');
    await reload.context.close();
    await context.close();
  });
});

// 負の対照: タブの選択の確認が、PaneTab::panel_id の対応と排他の選択を、切り替えた後の両方のタブで照合していること。
test('対照: タブが違うパネルを指す・反対側のタブも選ばれたまま・選ばれていないパネルが無い・押しても操作のパネルが見えたままなら、タブの選択の確認が通らない', { timeout: 120000 }, async () => {
  await withServer({ dir: process.env.FANDHE_WEB_TEST_DIR, base: BASE }, async (srv) => {
    const { page, context } = await openPage(browser, { origin: srv.origin, viewport: { width: WIDTH, height: HEIGHT } });
    await page.goto(`${srv.url}${QUERY}`);
    await waitMounted(page);
    assert.equal(await selectPane(page, 'pane-tab-artifacts'), true, 'unchanged tabs point at their panels');
    assert.equal(await selectPane(page, 'pane-tab-ops'), true);
    // 選ばれている間だけ違うパネルを指す・反対側のタブにも aria-selected="true" が残る回帰を、属性の監視で作る。
    await page.evaluate(() => {
      const art = document.getElementById('pane-tab-artifacts');
      const ops = document.getElementById('pane-tab-ops');
      window.__break = 'controls';
      new MutationObserver(() => {
        if (art.getAttribute('aria-selected') !== 'true') return;
        if (window.__break === 'controls' && art.getAttribute('aria-controls') !== 'pane-ops') art.setAttribute('aria-controls', 'pane-ops');
        if (window.__break === 'selected' && ops.getAttribute('aria-selected') !== 'true') ops.setAttribute('aria-selected', 'true');
      }).observe(document.body, { subtree: true, attributes: true, attributeFilter: ['aria-selected', 'aria-controls'] });
    });
    assert.equal(await selectPane(page, 'pane-tab-artifacts'), false, 'aria-controls wrong only while selected is detected');
    await page.evaluate(() => { window.__break = ''; });
    await selectPane(page, 'pane-tab-ops');
    await page.evaluate(() => {
      document.getElementById('pane-tab-artifacts').setAttribute('aria-controls', 'pane-artifacts');
      window.__break = 'selected';
    });
    assert.equal(await selectPane(page, 'pane-tab-artifacts'), false, 'aria-selected left true on the other tab is detected');
    await page.evaluate(() => { window.__break = ''; });
    await selectPane(page, 'pane-tab-ops');
    // 成果物のパネルが DOM から消えると、操作のタブを選んでいても、パネルの待ちが時間切れになる（成果物のタブが存在しないパネルを指す）。
    const removed = await page.evaluate(() => {
      const p = document.getElementById('pane-artifacts');
      const next = p.nextSibling;
      const parent = p.parentNode;
      p.remove();
      window.__restorePanel = () => parent.insertBefore(p, next);
      return true;
    });
    assert.ok(removed);
    await assert.rejects(waitPane(page, 'pane-tab-ops', 2000), { name: 'TimeoutError' }, 'a missing unselected panel is detected');
    await page.evaluate(() => window.__restorePanel());
    await waitPane(page, 'pane-tab-ops', T);
    // 押しても操作のパネルが見えたまま: クリックは成功し、パネルの待ちだけが時間切れになる。
    await page.evaluate(() => document.getElementById('pane-ops').style.setProperty('display', 'block', 'important'));
    await page.click('#pane-tab-artifacts', { timeout: T });
    await assert.rejects(waitPane(page, 'pane-tab-artifacts', 2000), { name: 'TimeoutError' }, 'the ops panel left visible is detected');
    await context.close();
  });
});
