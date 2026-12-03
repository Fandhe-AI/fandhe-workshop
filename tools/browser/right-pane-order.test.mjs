// 右の区画の並び（#2295）と停止の見た目（#2297）のブラウザ試験。
//
// 判定の範囲:
//   - 右の区画が「入力と送信」→「結果（状態とログ）」→「設定（OS・早送り）」の 3 群の DOM の順に並び、設定の 2 つが
//     1 つの入れ物（.sh-settings）に入る
//   - 幅 1024px・1280px で見た目の縦の順も 3 群の順で、群どうしが重ならない
//   - Tab の順が DOM の順に従い、送信 → 停止 → … → OS の選択 → 早送りの切り替えの順で届く
//   - キーの説明が 1 つの一覧に 1 キー 1 項目で載り、「貼り付け」の語が右の区画に 1 か所だけ出る
//   - 処理中でないとき、停止は焦点を受けたまま（disabled にしない）押せない見た目（破線・not-allowed）で、理由の文が見える。
//     処理中は実線・pointer になり、理由の文が見えない。進行が最後まで届くと元に戻る
//   - 見えているボタンのうち送信だけが塗りの背景（主の操作の見た目。#2296）を持ち、ほかの見えているボタンは背景が透明。
//     左のビューの選択の選んでいる丸いタブ（#2277）は選択の状態の印で主の操作ではないため除き、選択の塗り（--sel）であることを別に確かめる。
//     Tab で送信に届いたとき、焦点の輪は文字の色（--ink）の実線で、地の上で見える
//   - 強制の配色（forced-colors: active）でも、選んでいる丸いタブは太字と太い枠で、選んでいないタブと見た目が違う。
//     強制の配色では塗りと文字の色が系統色に置き換わり、色では区別できないため、形（太さ）で確かめる
//   - 早送りの切り替え（#2277）はボタンのまま、見た目だけスイッチになる。ボタン自身の背景は透明で（塗りは送信だけ）、
//     名前「早送りを切り替える」は残し、溝と取っ手（::before・::after）は切で左・入で右に取っ手が来て、入は溝が選択の塗り（--sel）になる。
//     強制の配色でも取っ手が描かれ（系統色の塗り）、入の溝の枠が 2px・切が 1px で、取っ手の位置とあわせて形で見分けられる
//   - 安全性の計数（通信・違反・ダイアログ等）が 0 件
// 限界: 見た目は計算した style の値で確かめ、人の目で「押せない」と読めるかは確かめない。
// 範囲外: 停止の動作そのもの（stop-redo.test.mjs）・説明の OS ごとの文言（op-guide.test.mjs）。
// 範囲外（主の操作の見た目）: 文字と背景の比（contrast.test.mjs の P2 が測る）・選択肢や承認のボタンが出る Step の画面。
// 待ちは固定の sleep ではなく、上限つきのポーリング（waitForFunction）で書く。
//
// 入力: FANDHE_WEB_TEST_DIR（TEST_HOOKS=1）。未設定・不在は skip にせず失敗にする。
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import {
  launchBrowser, channelFromEnv, withServer, withCspMode, openPage, waitMounted, collectSafety, nonZero, appColors,
} from './harness.mjs';

const BASE = '/fandhe-right-pane-order/';
const STOP = '[data-testid="stop-btn"]';
const REASON = '[data-testid="stop-reason"]';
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

const stopLook = (page) => page.evaluate(([s, r]) => {
  const b = document.querySelector(s);
  const reason = document.querySelector(r);
  const st = getComputedStyle(b);
  return {
    state: b.getAttribute('data-state'),
    disabled: b.disabled,
    border: st.borderTopStyle,
    cursor: st.cursor,
    reason: reason.textContent,
    reasonShown: reason.getClientRects().length > 0,
  };
}, [STOP, REASON]);

const IDLE_LOOK = {
  state: 'idle', disabled: false, border: 'dashed', cursor: 'not-allowed', reason: '処理中ではないため、停止は使えません', reasonShown: true,
};

for (const csp of [true, false]) {
  const label = csp ? 'あり' : 'なし';

  test(`右の区画は入力と送信・結果・設定の 3 群の順に並ぶ（CSP ${label}）`, async () => {
    await run(csp, async (page) => {
      const r = await page.evaluate(() => {
        const right = document.querySelector('[data-testid="shell-right"]');
        const ids = [...right.querySelectorAll('[data-testid]')].map((e) => e.dataset.testid);
        const settings = right.querySelectorAll('.sh-settings');
        const inSettings = (id) => settings[0]?.querySelector(`[data-testid="${id}"]`) !== null;
        return {
          ids,
          settings: settings.length,
          os: inSettings('os-select'),
          ff: inSettings('shell-fast-forward'),
          log: inSettings('log-list') || inSettings('run-status'),
          paste: (right.textContent.match(/貼り付け/g) ?? []).length,
          guideItems: [...right.querySelectorAll('[data-testid="op-guide"] > li')].map((li) => li.textContent),
        };
      });
      const order = ['draft-input', 'submit-input', 'stop-btn', 'stop-reason', 'op-guide', 'run-status', 'log-list', 'os-select', 'shell-fast-forward'];
      const at = order.map((id) => r.ids.indexOf(id));
      assert.ok(at.every((i) => i >= 0), JSON.stringify({ order, at, ids: r.ids }));
      assert.deepEqual([...at].sort((a, b) => a - b), at, JSON.stringify({ order, at, ids: r.ids }));
      assert.deepEqual({ settings: r.settings, os: r.os, ff: r.ff, log: r.log }, { settings: 1, os: true, ff: true, log: false });
      assert.equal(r.paste, 1, JSON.stringify(r.guideItems));
      assert.deepEqual(r.guideItems, [
        'Enter: 送信', 'Shift+Enter: 改行', 'Tab: 補完', 'Esc: 処理中は停止、候補が開いていれば閉じる、それ以外は取り消し',
        'コピー: Cmd+C', '貼り付け: Cmd+V',
      ]);
    });
  });

  // 幅 1200px 以上は右の区画を 2 列の grid にし、行を app.css で指定する。DOM の順だけでなく見た目の縦の順も 3 群の順で、
  // 群どうしが重ならないことを確かめる（1024px は grid の外、1280px は grid の中）。
  for (const width of [1024, 1280]) {
    test(`幅 ${width}px で見た目の縦の順も 3 群の順で重ならない（CSP ${label}）`, async () => {
      await run(csp, async (page) => {
        const box = await page.evaluate(() => {
          const r = (sel) => {
            const b = document.querySelector(sel).getBoundingClientRect();
            return { top: b.top, bottom: b.bottom };
          };
          return {
            input: r('[data-testid="hello-root"]'),
            result: r('[data-testid="part-log"]'),
            log: r('[data-testid="log-list"]'),
            settings: r('.sh-settings'),
          };
        });
        const seq = ['input', 'result', 'log', 'settings'];
        for (let i = 1; i < seq.length; i += 1) {
          assert.ok(box[seq[i - 1]].bottom <= box[seq[i]].top + 0.5, JSON.stringify({ width, box }));
        }
      }, { width, height: 900 });
    });
  }

  test(`Tab は送信・停止・OS の選択・早送りの順に届く（CSP ${label}）`, async () => {
    await run(csp, async (page) => {
      await page.locator('[data-testid="draft-input"]').focus();
      const seen = [];
      for (let i = 0; i < 40 && seen.at(-1) !== 'fast-forward-toggle'; i += 1) {
        await page.keyboard.press('Tab');
        seen.push(await page.evaluate(() => document.activeElement?.getAttribute('data-testid') ?? document.activeElement?.tagName));
      }
      const at = ['submit-input', 'stop-btn', 'os-select', 'fast-forward-toggle'].map((id) => seen.indexOf(id));
      assert.equal(at[0], 0, JSON.stringify(seen));
      assert.equal(at[1], 1, JSON.stringify(seen));
      assert.ok(at[1] < at[2] && at[2] < at[3], JSON.stringify(seen));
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

  test(`停止は処理中だけ押せる見た目になり、処理中でなければ理由を出す（CSP ${label}）`, async () => {
    await run(csp, async (page) => {
      assert.deepEqual(await stopLook(page), IDLE_LOOK);
      // 処理中でないときも焦点は受ける（Tab の順を変えない）。
      await page.locator(STOP).focus();
      assert.equal(await page.evaluate(() => document.activeElement?.getAttribute('data-testid')), 'stop-btn');

      await page.fill('[data-testid="draft-input"]', '/make-note first-note');
      await page.click('[data-testid="submit-input"]');
      // 処理中になった時点の見た目を、同じ評価の中で読む（読み取りの間に進行が終わる競合を避ける）。
      const handle = await page.waitForFunction(([s, r]) => {
        const b = document.querySelector(s);
        if (b?.getAttribute('data-state') !== 'busy') return null;
        const st = getComputedStyle(b);
        const reason = document.querySelector(r);
        return { border: st.borderTopStyle, cursor: st.cursor, reason: reason.textContent, reasonShown: reason.getClientRects().length > 0 };
      }, [STOP, REASON], { timeout: 8000, polling: 'raf' });
      assert.deepEqual(await handle.jsonValue(), { border: 'solid', cursor: 'pointer', reason: '', reasonShown: false });
      await page.waitForFunction((s) => document.querySelector(s)?.getAttribute('data-state') === 'idle', STOP, { timeout: 15000 });
      assert.deepEqual(await stopLook(page), IDLE_LOOK);
    });
  });
}
