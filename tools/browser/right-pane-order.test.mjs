// 右の区画の並び（#2295）と、処理中だけ出す停止・早送りのブラウザ試験。
//
// 判定の範囲:
//   - 右の区画が「入力と送信」→「結果（状態とログ）」の 2 群の DOM の順に並び、OS の選択は右の区画に無い（「…」のメニューの中。#2365）
//   - 幅 1024px・1280px では見た目の縦の順が「結果」→「入力と送信」になり（端末の枠。#2365）、群どうしが重ならない
//   - 停止と早送りは処理中だけ見え、終わると消える（SHELL-24）。処理中の Tab は送信 → 停止 → 早送りの順に届き、待機中は届かない
//   - 処理中の停止は、幅 1280px・360px で送信の下に重ならずに出て、送信の左右の場所を動かさない
//   - 処理中の停止は、幅 1280px でキーの案内が折り返して高くなっても行の上端に残る
//   - 送信は欄が 1 行でも複数行でも欄の下端にそろう（幅 1280px・360px・320px。#2522）
//   - 早送りの文言が出て上の行が高くなっても、幅 1280px・360px・320px で早送りがラベルの文字に重ならず、「›」が欄の 1 行目に残る
//   - 処理が終わって停止・早送りのボタンが消えるとき、そのボタンにフォーカスがあれば入力欄へ移り、別の所にあれば動かない（FEND-20）
//   - キーの説明が 1 つの一覧に 1 キー 1 項目で載り、「貼り付け」の語が右の区画に 1 か所だけ出る
//   - 待機中に見えているボタンのうち送信だけが塗りの背景（主の操作の見た目。#2296）を持ち、ほかの見えているボタンは背景が透明。
//     左のビューの選択の選んでいる丸いタブ（#2277）は選択の状態の印で主の操作ではないため除き、選択の塗り（--sel）であることを別に確かめる。
//     Tab で送信に届いたとき、焦点の輪は文字の色（--ink）の実線で、地の上で見える
//   - 強制の配色（forced-colors: active）でも、選んでいる丸いタブは太字と太い枠で、選んでいないタブと見た目が違う。
//     強制の配色では塗りと文字の色が系統色に置き換わり、色では区別できないため、形（太さ）で確かめる
//   - 早送りの切り替え（#2277）はボタンのまま、見た目だけスイッチになる。ボタン自身の背景は透明で（塗りは送信だけ）、
//     名前「早送りを切り替える」は残し、溝と取っ手（::before・::after）は切で左・入で右に取っ手が来て、入は溝が選択の塗り（--sel）になる。
//     強制の配色でも取っ手が描かれ（系統色の塗り）、入の溝の枠が 2px・切が 1px で、取っ手の位置とあわせて形で見分けられる
//   - 安全性の計数（通信・違反・ダイアログ等）が 0 件
//   - 選択肢の出る Step（CH-0 の先頭）では、幅 1280px・360px で選択肢が入力欄より DOM の順でも見た目でも上にあり、
//     最初の選択肢からの Tab が残りの選択肢を通ってから入力欄に届く。Step に入ったときのフォーカスが最初の選択肢にあることは
//     幅 1280px だけで見る（360px は開いた時点で操作のタブが隠れていて動かさないため、最初の選択肢へ手で置く。D-149）
// 限界: ウィンドウが前面に無いときのフォーカスは確かめない。
// 範囲外: 停止の動作そのもの（stop-redo.test.mjs）・説明の OS ごとの文言（op-guide.test.mjs）。
// 範囲外（主の操作の見た目）: 文字と背景の比（contrast.test.mjs の P2 が測る）・選択肢や承認のボタンが出る Step の塗り。
// 待ちは固定の sleep ではなく、上限つきのポーリング（waitForFunction）で書く。
//
// 入力: FANDHE_WEB_TEST_DIR（TEST_HOOKS=1）。未設定・不在は skip にせず失敗にする。
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import {
  launchBrowser, channelFromEnv, withServer, withCspMode, openPage, waitMounted, collectSafety, nonZero, appColors,
  longRunIrText, startRun,
} from './harness.mjs';

const BASE = '/fandhe-right-pane-order/';
const STOP = '[data-testid="stop-btn"]';
const TOGGLE = '[data-testid="fast-forward-toggle"]';
const UA_MAC = 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Safari/537.36';

// app.css の色を getComputedStyle の形（rgb(r, g, b)）で返す。
const rgb = (name) => `rgb(${appColors(process.env.FANDHE_WEB_TEST_DIR)[name].match(/[0-9a-f]{2}/g).map((h) => parseInt(h, 16)).join(', ')})`;

let browser;

before(async () => {
  const dir = process.env.FANDHE_WEB_TEST_DIR;
  assert.ok(dir && fs.statSync(dir, { throwIfNoEntry: false })?.isDirectory(), 'FANDHE_WEB_TEST_DIR must point to a web directory built with TEST_HOOKS=1');
  browser = await launchBrowser({ channel: channelFromEnv() });
});

after(async () => {
  if (browser) await browser.close();
});

// ビューの切り替えのボタンを測る試験が開く教材（ビューの種類が 2 つ以上）。既定の教材は 1 種類なのでボタンが出ない。
const MULTI_VIEW = '?fixture=ch0-3-chapters&start=s-1-1';

async function run(csp, body, viewport = undefined, query = '') {
  await withCspMode({ dir: process.env.FANDHE_WEB_TEST_DIR, csp }, (dir) => withServer({ dir, base: BASE }, async (srv) => {
    const { page, context, rec } = await openPage(browser, { origin: srv.origin, userAgent: UA_MAC, ...(viewport ? { viewport } : {}) });
    await page.goto(`${srv.url}${query}`);
    await waitMounted(page);
    await body(page);
    const counts = await collectSafety(page, rec);
    assert.deepEqual(nonZero(counts), [], JSON.stringify({ counts, rec }));
    await context.close();
  }));
}

// 進行の多い教材で処理を始める。`reduce` なので、早送りを入にしても処理中のままになる。
async function startLong(page) {
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.reload();
  await waitMounted(page);
  assert.equal(await page.evaluate((t) => window.__fandheTest.loadIr(t), longRunIrText()), true, 'load-ir sent');
  await waitMounted(page);
  await startRun(page);
}

// 停止と早送りの切り替えが見えているか。
const busyShown = (page) => page.evaluate((sels) => sels.map((s) => document.querySelector(s).getClientRects().length > 0), [STOP, TOGGLE]);

const activeId = (page) => page.evaluate(() => document.activeElement?.getAttribute('data-testid') ?? document.activeElement?.tagName);

// 停止が送信と同じ場所に出ると、送信の 2 度押しで止まる。
for (const width of [1280, 360]) {
  test(`処理中の停止は送信の下に出て、送信の場所を動かさない（${width}px）`, async () => {
    await run(true, async (page) => {
      const box = (sel) => page.locator(sel).boundingBox();
      const tab = async () => { if (width < 960) await page.locator('#pane-tab-ops').click(); };
      await tab();
      const before = await box('[data-testid="submit-input"]');
      await startLong(page);
      await tab();
      const submit = await box('[data-testid="submit-input"]');
      const stop = await box(STOP);
      const frame = await box('[data-testid="hello-root"]');
      const detail = JSON.stringify({ before, submit, stop, frame });
      assert.deepEqual([submit.x, submit.width], [before.x, before.width], detail);
      assert.ok(stop.y >= submit.y + submit.height, detail);
      assert.ok(stop.x >= frame.x && stop.x + stop.width <= frame.x + frame.width, detail);
    }, { width, height: 800 });
  });
}

// 停止はキーの案内と同じ行に並ぶ。案内が折り返して高くなっても、停止は行の上端に残り下へ沈まない。
// 案内の高さは、項目を足して作る（文言の長さに頼らない）。
test('処理中の停止は、キーの案内が高くなっても行の上端に残る（1280px）', async () => {
  await run(true, async (page) => {
    await startLong(page);
    const measure = () => page.evaluate((sel) => {
      const guide = document.querySelector('[data-testid="op-guide"]').getBoundingClientRect();
      const stop = document.querySelector(sel).getBoundingClientRect();
      return { guideTop: guide.top, guideHeight: guide.height, stopTop: stop.top, stopHeight: stop.height };
    }, STOP);
    const low = await measure();
    await page.evaluate(() => {
      const guide = document.querySelector('[data-testid="op-guide"]');
      for (let i = 0; i < 4; i += 1) guide.append(Object.assign(document.createElement('li'), { textContent: `追加の案内 ${i}` }));
    });
    const high = await measure();
    const detail = JSON.stringify({ low, high });
    assert.ok(high.guideHeight > high.stopHeight + 20, detail);
    assert.ok(Math.abs(high.stopTop - low.stopTop) < 1, detail);
    assert.ok(Math.abs(high.stopTop - high.guideTop) < 1, detail);
  }, { width: 1280, height: 800 });
});

// 書き終わった位置（欄の下）の近くで押せるよう、送信は欄の下端にそろえる（#2522）。
for (const width of [1280, 360, 320]) {
  test(`送信は 1 行でも複数行でも欄の下端にそろう（${width}px）`, async () => {
    await run(true, async (page) => {
      if (width < 960) await page.locator('#pane-tab-ops').click();
      const measure = async (text) => {
        await page.locator('[data-testid="draft-input"]').fill(text);
        return page.evaluate(() => {
          const rect = (id) => document.querySelector(`[data-testid="${id}"]`).getBoundingClientRect();
          const input = rect('draft-input');
          const submit = rect('submit-input');
          return { inputHeight: input.height, submitHeight: submit.height, gap: input.bottom - submit.bottom };
        });
      };
      const one = await measure('a');
      const many = await measure('a\nb\nc\nd');
      const detail = JSON.stringify({ one, many });
      assert.ok(many.inputHeight > one.inputHeight + 20, detail);
      assert.ok(one.gap >= 0 && Math.abs(many.gap - one.gap) < 1, detail);
    }, { width, height: 800 });
  });
}

// 早送りの文言が次の行に出て枠の上の行が高くなった画面で確かめる。「›」はラベルの下端を基準に置いている（app.css）。
for (const width of [1280, 360, 320]) {
  test(`処理中の早送りはラベルに重ならず、「›」は欄の 1 行目に残る（${width}px）`, async () => {
    await run(true, async (page) => {
      const tab = async () => { if (width < 960) await page.locator('#pane-tab-ops').click(); };
      await startLong(page);
      await tab();
      await page.click(TOGGLE);
      await page.waitForSelector('[data-testid="fast-forward-reduced"]', { state: 'visible' });
      const r = await page.evaluate(() => {
        const el = (id) => document.querySelector(`[data-testid="${id}"]`);
        const text = document.createRange();
        text.selectNodeContents(el('draft-label'));
        return {
          textRight: text.getBoundingClientRect().right,
          statusLeft: el('fast-forward-status').getBoundingClientRect().left,
          labelBottom: el('draft-label').getBoundingClientRect().bottom,
          inputTop: el('draft-input').getBoundingClientRect().top,
        };
      });
      assert.ok(r.textRight <= r.statusLeft, JSON.stringify(r));
      assert.ok(Math.abs(r.labelBottom - r.inputTop) < 1, JSON.stringify(r));
    }, { width, height: 800 });
  });
}

for (const csp of [true, false]) {
  const label = csp ? 'あり' : 'なし';

  test(`右の区画は入力と送信・結果の 2 群の順に並ぶ（CSP ${label}）`, async () => {
    await run(csp, async (page) => {
      const r = await page.evaluate(() => {
        const right = document.querySelector('[data-testid="shell-right"]');
        const ids = [...right.querySelectorAll('[data-testid]')].map((e) => e.dataset.testid);
        return {
          ids,
          paste: (right.textContent.match(/貼り付け/g) ?? []).length,
          guideItems: [...right.querySelectorAll('[data-testid="op-guide"] > li')].map((li) => li.textContent),
        };
      });
      const order = ['draft-input', 'submit-input', 'stop-btn', 'shell-fast-forward', 'op-guide', 'run-status', 'log-list'];
      const at = order.map((id) => r.ids.indexOf(id));
      assert.ok(at.every((i) => i >= 0), JSON.stringify({ order, at, ids: r.ids }));
      assert.deepEqual([...at].sort((a, b) => a - b), at, JSON.stringify({ order, at, ids: r.ids }));
      assert.ok(!r.ids.includes('os-select'), JSON.stringify(r.ids));
      assert.equal(r.paste, 1, JSON.stringify(r.guideItems));
      assert.deepEqual(r.guideItems, [
        'Enter: 送信', 'Shift+Enter: 改行', 'Tab: 補完', 'Esc: 停止・取り消し',
        'コピー: Cmd+C', '貼り付け: Cmd+V',
      ]);
    });
  });

  // 選択肢の出る Step では、答えのボタンが入力欄より前に来る（D-119。#2517）。
  for (const width of [1280, 360]) {
    test(`幅 ${width}px で選択肢は入力欄より上に並び、フォーカスと Tab も選択肢から入力欄へ進む（CSP ${label}）`, async () => {
      await run(csp, async (page) => {
        if (width < 960) await page.locator('#pane-tab-ops').click();
        const CHOICE = '[data-testid="choice-btn"]';
        await page.waitForFunction((s) => document.querySelector(s)?.getClientRects().length > 0, CHOICE, { timeout: 5000 });
        const r = await page.evaluate((s) => {
          const choices = [...document.querySelectorAll(s)];
          const input = document.querySelector('[data-testid="draft-input"]');
          return {
            n: choices.length,
            domBefore: choices.every((c) => c.compareDocumentPosition(input) & Node.DOCUMENT_POSITION_FOLLOWING),
            lastBottom: choices.at(-1).getBoundingClientRect().bottom,
            inputTop: input.getBoundingClientRect().top,
          };
        }, CHOICE);
        assert.ok(r.n >= 2, `選択肢が 2 個以上（空振りの防止）: ${JSON.stringify(r)}`);
        assert.ok(r.domBefore && r.lastBottom <= r.inputTop, JSON.stringify(r));
        // Step に入ったときのフォーカスは最初の選択肢へ移る。幅 960px 未満は、開いた時点で操作のタブが隠れているので見ない。
        if (width >= 960) {
          await page.waitForFunction((s) => document.activeElement === document.querySelector(s), CHOICE, { timeout: 5000 });
        } else {
          await page.locator(CHOICE).first().focus();
        }
        // 試験の設定だけにある口（keydown-probe。配信物には無い）は数えない。
        const seen = [];
        for (let i = 0; i < r.n + 5 && seen.at(-1) !== 'draft-input'; i += 1) {
          await page.keyboard.press('Tab');
          const id = await activeId(page);
          if (id !== 'keydown-probe') seen.push(id);
        }
        assert.deepEqual(seen, [...Array(r.n - 1).fill('choice-btn'), 'draft-input']);
      }, { width, height: 800 }, '?fixture=ch0-3-chapters');
    });
  }

  // 幅 960px 以上は端末の枠に見せるため、入力の上にログを置く（app.css の order）。DOM の順（入力 → 結果）は変えない。
  for (const width of [1024, 1280]) {
    test(`幅 ${width}px で見た目は結果の下に入力が並び重ならない（CSP ${label}）`, async () => {
      await run(csp, async (page) => {
        const box = await page.evaluate(() => {
          const r = (sel) => {
            const b = document.querySelector(sel).getBoundingClientRect();
            return { top: b.top, bottom: b.bottom };
          };
          return {
            input: r('[data-testid="hello-root"]'),
            result: r('[data-testid="part-log"]'),
          };
        });
        assert.ok(box.result.bottom > box.result.top && box.result.bottom <= box.input.top + 0.5, JSON.stringify({ width, box }));
      }, { width, height: 900 });
    });
  }

  test(`処理中の Tab は送信・停止・早送りの順に届き、待機中は停止と早送りに届かない（CSP ${label}）`, async () => {
    await run(csp, async (page) => {
      const walk = async (n) => {
        await page.locator('[data-testid="draft-input"]').focus();
        const seen = [];
        for (let i = 0; i < n; i += 1) {
          await page.keyboard.press('Tab');
          seen.push(await activeId(page));
        }
        return seen;
      };
      const idle = await walk(20);
      assert.equal(idle[0], 'submit-input', JSON.stringify(idle));
      assert.ok(!idle.includes('stop-btn') && !idle.includes('fast-forward-toggle'), JSON.stringify(idle));
      await startLong(page);
      assert.deepEqual(await walk(3), ['submit-input', 'stop-btn', 'fast-forward-toggle']);
    });
  });

  test(`見えているボタンのうち送信だけが主の操作の見た目（塗り）になる（CSP ${label}）`, async () => {
    await run(csp, async (page) => {
      const r = await page.evaluate(() => {
        const TAB = '[data-testid="view-select"] [data-selected="true"]';
        const shown = [...document.querySelectorAll('button')].filter((b) => b.getClientRects().length > 0);
        const bg = (b) => getComputedStyle(b).backgroundColor;
        const submit = document.querySelector('[data-testid="submit-input"]');
        const tabs = shown.filter((b) => b.matches(TAB));
        return {
          total: shown.length,
          filled: shown.filter((b) => !b.matches(TAB) && bg(b) !== 'rgba(0, 0, 0, 0)').map((b) => b.dataset.testid ?? b.textContent),
          submit: { bg: bg(submit), color: getComputedStyle(submit).color },
          tabs: tabs.map((b) => ({ bg: bg(b), color: getComputedStyle(b).color })),
        };
      });
      assert.ok(r.total >= 5, `見えているボタンが 5 個以上（空振りの防止）: ${r.total}`);
      assert.deepEqual(r.filled, ['submit-input']);
      assert.deepEqual(r.submit, { bg: rgb('accent'), color: rgb('on-accent') });
      assert.deepEqual(r.tabs, [{ bg: rgb('sel'), color: rgb('on-sel') }]);
      await page.locator('[data-testid="draft-input"]').focus();
      await page.keyboard.press('Tab');
      const ring = await page.evaluate(() => {
        const a = document.activeElement;
        const st = getComputedStyle(a);
        return { id: a.dataset.testid, style: st.outlineStyle, color: st.outlineColor, visible: a.matches(':focus-visible') };
      });
      assert.deepEqual(ring, { id: 'submit-input', style: 'solid', color: rgb('head'), visible: true });
    }, undefined, MULTI_VIEW);
  });

  test(`強制の配色でも、選んでいるビューの丸いタブは選んでいないものと形で見分けられる（CSP ${label}）`, async () => {
    await run(csp, async (page) => {
      await page.emulateMedia({ forcedColors: 'active' });
      const r = await page.evaluate(() => {
        const look = (b) => {
          const st = getComputedStyle(b);
          return { weight: st.fontWeight, border: st.borderTopWidth };
        };
        const tabs = [...document.querySelectorAll('[data-testid="view-select"] button')].filter((b) => b.getClientRects().length > 0);
        return {
          forced: matchMedia('(forced-colors: active)').matches,
          selected: tabs.filter((b) => b.dataset.selected === 'true').map(look),
          others: tabs.filter((b) => b.dataset.selected !== 'true').map(look),
        };
      });
      assert.equal(r.forced, true, '強制の配色が効いている（空振りの防止）');
      assert.ok(r.others.length >= 1, `選んでいないタブが 1 個以上（空振りの防止）: ${JSON.stringify(r)}`);
      assert.deepEqual(r.selected, [{ weight: '700', border: '2px' }]);
      assert.deepEqual(r.others, r.others.map(() => ({ weight: '400', border: '1px' })));
    }, undefined, MULTI_VIEW);
  });

  for (const forced of [false, true]) {
    test(`早送りの切り替えは入・切で取っ手の位置と溝が変わるスイッチの見た目になる（${forced ? '強制の配色・' : ''}CSP ${label}）`, async () => {
      await run(csp, async (page) => {
        if (forced) await page.emulateMedia({ forcedColors: 'active' });
        await startLong(page);
        const look = () => page.evaluate(() => {
          const b = document.querySelector('[data-testid="fast-forward-toggle"]');
          const box = b.getBoundingClientRect();
          const track = getComputedStyle(b, '::before');
          const knob = getComputedStyle(b, '::after');
          const k = { left: parseFloat(knob.left), width: parseFloat(knob.width) };
          return {
            forced: matchMedia('(forced-colors: active)').matches,
            state: document.querySelector('[data-testid="fast-forward-status"]')?.getAttribute('data-fast-forward'),
            name: b.textContent,
            bg: getComputedStyle(b).backgroundColor,
            track: { bg: track.backgroundColor, border: track.borderTopWidth },
            knobBg: knob.backgroundColor,
            // 取っ手の中心がボタンの左半分にあるか右半分にあるか。
            knobSide: k.left + k.width / 2 < box.width / 2 ? 'left' : 'right',
          };
        });
        const off = await look();
        await page.click('[data-testid="fast-forward-toggle"]');
        await page.waitForFunction(() => document.querySelector('[data-fast-forward="on"]'), null, { timeout: 5000 });
        const on = await look();
        assert.equal(off.forced, forced, '強制の配色の有無が意図どおり（空振りの防止）');
        assert.deepEqual([off.state, on.state], ['off', 'on']);
        for (const x of [off, on]) {
          assert.equal(x.name, '早送りを切り替える');
          assert.equal(x.bg, forced ? x.bg : 'rgba(0, 0, 0, 0)', 'ボタン自身は塗らない（塗りの主の操作は送信だけ）');
          assert.notEqual(x.knobBg, 'rgba(0, 0, 0, 0)', '取っ手が描かれる');
          assert.notEqual(x.knobBg, x.track.bg, '取っ手と溝の色が違う');
        }
        assert.deepEqual([off.knobSide, on.knobSide], ['left', 'right']);
        if (forced) {
          assert.deepEqual([off.track.border, on.track.border], ['1px', '2px']);
        } else {
          assert.equal(on.track.bg, rgb('sel'), '入の溝は選択の塗り');
          assert.notEqual(off.track.bg, on.track.bg);
        }
      });
    });
  }

  // 消えるボタンにフォーカスがあるときだけ、フォーカスが入力欄へ移る。
  for (const [from, to] of [['stop-btn', 'draft-input'], ['fast-forward-toggle', 'draft-input'], ['submit-input', 'submit-input']]) {
    test(`停止と早送りは処理中だけ見え、終わると ${from} のフォーカスは ${to} にある（CSP ${label}）`, async () => {
      await run(csp, async (page) => {
        assert.deepEqual(await busyShown(page), [false, false], '待機中');
        await startRun(page);
        assert.deepEqual(await busyShown(page), [true, true], '処理中');
        await page.focus(`[data-testid="${from}"]`);
        assert.equal(await activeId(page), from);
        await page.waitForFunction((s) => document.querySelector(s)?.getAttribute('data-state') === 'idle', STOP, { timeout: 15000 });
        // glue のフォーカスの予約（setTimeout(0)。入れ子の下限で最大 4ms）より後に、同じ長さ以上のタイマーを積む。
        // タイマーは期限の順に呼ばれるため、戻った時点で予約は済んでいる（時間の長さには頼らない）。
        await page.evaluate(() => new Promise((r) => { setTimeout(r, 4); }));
        assert.deepEqual(await busyShown(page), [false, false], '終わった後');
        assert.equal(await activeId(page), to);
      });
    });
  }
}
