// 復習画面を配信する設定の画面で開いて戻る試験と、受講者の文字列の表示・通信の試験（#1096・#1097。docs/testing.md 5.579）。呼び出し元は make test-browser。
//
// 判定の範囲: CH-0〜CH-3 の 20 Step を画面の操作だけで通した後、幅 1280px・360px で上部の「復習」を押すと
//   1. Step ごとに 3 つの枠（入力・左の変化・確認結果）が並び、教材の画面は見えず、「教材に戻る」が見える
//   2. axe の違反が 0 件、ページの横スクロールが無く、ボタンが 24×24 CSS ピクセル以上
//   3. 「教材に戻る」と Esc のどちらでも、開く前の教材の画面に戻り、フォーカスはボタンに残る
//   4. 本文へ Tab で移ってから Esc で閉じると、フォーカスはボタンに戻る
// CH-1 の終わりでは、1280px・360px で「この章を振り返る」を押すと
//   5. 同じ復習画面が、CH-1 の最初の枠の頭が見える位置から始まる
//   6. 「教材に戻る」と Esc のどちらでも、押したボタンが画面内にあってフォーカスを持つ
// 受講者が入力欄から注入の文字列（testdata の E4 の 14 件）を送った後、上部の「復習」と「この章を振り返る」のどちらから開いても
// （CSP あり・なし。受講した画面と、書き出した履歴を別の context で読み込んだ画面）
//   7. 送った文字列が「入力」の枠に書いたとおりの文字で出て、実行・危険な要素が 0 件、幅 1280px・360px で axe の違反と横スクロールが無い
//   8. 「左の変化」の枠に、受講中の左のビューの行が「前」「後」の順に並び、前に無かった行は「後」だけに出る（#1099）。「前」の行に印の分の空きが無い
//   9. 開いて増える操作は「教材に戻る」だけで、履歴を提出する操作が無い。通しの間、配信元以外への通信の試みが全区分 0 件
// CH-1 の Step 4 から始めて入力を 1 つ送った受講では、手前の 3 Step が題と「省略」の 1 行で先に並び、幅 1280px・360px で axe の違反と
//   横スクロールが無い。再読み込みの後と、書き出した履歴を読み込んだ後も同じ（#1108）
// 復元の前後（CH-1 を Step 6 まで進め、途中の Step 4 で保存した受講）では
//   10. 再読み込みの前後（3 項目）と、書き出した履歴を別のオリジンで読み込んだ前後（5 項目）で、復習の中身が全部一致する（#1120・#1121）
//   11. チェックポイントへの復帰の後、「左の変化」が保存の時点と一致する。再読み込みを挟んだ復帰と挟まない復帰で、復習の中身が全部一致する
// 周の始まりを書いた教材（CH-0〜CH-3 を 1 周ずつに読み替える）では、幅 1280px・360px で
//   12. 表のマークをキーボードだけで押すと、その周の Step の中身が行の下に開き、別のマークを押すと入れ替わる（#1102）
//   13. 表の意味と読み上げの名前がアクセシビリティツリーに残り、axe の違反が無い。5 周に増やしても横にはみ出さず、マークが 24×24 CSS ピクセル以上
//   14. 強制の配色（forced-colors）でも、表・説明・Step の枠のマークの絵が消えない
// 2 周に読み替えた教材の履歴を別の context で読み込むと、幅 1280px・360px で
//   15. 学習目標 4 つそれぞれの 1 周目と 2 周目のマークから、別々の Step の題・入力・左の変化の前と後・確認結果が見える（#1103。docs/testing.md 5.591）
// 限界: Chromium だけ。5 周の列は、画面の中で表の列を写して増やす。復帰の後に残る入力・枠・確認のマークが保存の時点と違うことは、合否に使わない（#1120）。枠の中の文字は crates/web/tests/review_screen_host.rs が確かめる。
// 範囲外: 復習を開いたままの削除（delete-outcome.test.mjs の「復習中」）。
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import {
  launchBrowser, channelFromEnv, withServer, withCspMode, openPage, waitMounted, collectSafety, nonZero, openMenu, openReview, MENU, MENU_TOGGLE,
} from './harness.mjs';
import { IR_03, injectAxe, runAxe, withDeliveryPage } from './axe.mjs';
import { DRAFT, LOG, NEXT, journey, ledger, install, mouseDriver, waitCount } from './ch0-3-journey.mjs';
import { withDeliveryCopy } from './ch4-9-journey.mjs';
import { ORDER, domObserver03, variantOf } from './author-preview.mjs';
import { attachEgress, egressCounts, egressFailures } from './egress.mjs';
import { SAVE, RESTORE, exportByUi } from './shell-journey-trips.mjs';
import { e4Payloads } from './xss-cases.mjs';

const TOGGLE = '[data-testid="review-toggle"]';
const STEP = '[data-testid="review-step"]';
const PANES = '.sh-panes';
const CHAPTER = '[data-testid="review-chapter"]';
let browser;

before(async () => { browser = await launchBrowser({ channel: channelFromEnv() }); });
after(async () => { await browser?.close(); });

// CH-1 の終わりで「この章を振り返る」を押して戻る。journey の章の境目（「次の章へ進む」を押す前）で呼ぶ。
async function reviewChapter(page) {
  for (const width of [1280, 360]) {
    await page.setViewportSize({ width, height: 800 });
    if (width === 360) await page.getByRole('tab', { name: '入力' }).click();
    assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth), `${width}px で横スクロールが無い`);
    const box = await page.locator(CHAPTER).boundingBox();
    assert.ok(box.width >= 24 && box.height >= 24, JSON.stringify(box));
    assert.deepEqual((await runAxe(page)).violations, [], `${width}px`);
    for (const close of [() => page.click(TOGGLE), () => page.keyboard.press('Escape')]) {
      await page.click(CHAPTER);
      await page.locator(STEP).first().waitFor();
      const seen = await page.evaluate(([step, n]) => {
        const s = document.querySelectorAll(step)[n];
        const top = s.parentElement.getBoundingClientRect().top;
        return { from: s.getBoundingClientRect().top - top, height: s.parentElement.clientHeight, scrolled: s.parentElement.scrollTop };
      }, [STEP, ORDER.indexOf('main/st-1-1')]);
      assert.ok(seen.scrolled > 0 && seen.from > -1 && seen.from < seen.height / 2, `${width}px で章の最初の枠から始まる: ${JSON.stringify(seen)}`);
      await close();
      await page.locator(PANES).waitFor();
      await page.waitForFunction((sel) => {
        const el = document.querySelector(sel);
        const b = el.getBoundingClientRect();
        return el === document.activeElement && b.top >= 0 && b.bottom <= window.innerHeight;
      }, CHAPTER, { timeout: 5000 }).catch(() => assert.fail(`${width}px で閉じた後、押したボタンの位置に戻らない`));
    }
  }
  await page.setViewportSize({ width: 1280, height: 800 });
}

test('復習を開くと Step ごとに 3 つの枠が並び、教材に戻れる（#1096）', { timeout: 300000 }, async () => {
  await withDeliveryPage(browser, { width: 1280, height: 800 }, async (page) => {
    await install(page);
    await journey(page, mouseDriver(page), 'review-screen', ledger(), null, {
      chaptered: true,
      observe: domObserver03(),
      beforeNext: async (last) => {
        await page.locator(NEXT).waitFor();
        if (last === 'main/st-1-6') await reviewChapter(page);
      },
    });
    for (const width of [1280, 360]) {
      await page.setViewportSize({ width, height: 800 });
      const lesson = await page.locator(PANES).innerText();
      await openReview(page);
      await page.locator(STEP).first().waitFor();
      assert.deepEqual(
        await page.$$eval(STEP, (els) => els.map((el) => [...el.querySelectorAll('dt')].map((t) => t.textContent))),
        ORDER.map(() => ['入力', '左の変化', '確認結果']),
      );
      assert.equal(await page.locator(PANES).isVisible(), false, '教材の画面は見えない');
      assert.equal(await page.innerText(TOGGLE), '教材に戻る');
      assert.deepEqual((await runAxe(page)).violations, [], `${width}px`);
      assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth), `${width}px で横スクロールが無い`);
      const box = await page.locator(TOGGLE).boundingBox();
      assert.ok(box.width >= 24 && box.height >= 24, JSON.stringify(box));

      // 閉じた後はメニューのボタンにフォーカスが戻り、Enter で開くと先頭の「復習」にフォーカスが入る。
      const focused = (sel, message) => page.waitForFunction((q) => document.activeElement === document.querySelector(q), sel, { timeout: 5000 })
        .catch(() => assert.fail(message));
      const reopen = async () => {
        await page.keyboard.press('Enter');
        await page.locator(MENU).waitFor();
        await page.keyboard.press('Enter');
      };
      for (const key of ['Enter', 'Escape']) {
        if (key === 'Escape') await reopen();
        await page.locator(STEP).first().waitFor();
        await focused(TOGGLE, `${width}px で復習を開いた後、フォーカスが戻るボタンに移らない`);
        await page.keyboard.press(key);
        await page.locator(PANES).waitFor();
        assert.equal(await page.locator(STEP).count(), 0);
        assert.equal(await page.locator(PANES).innerText(), lesson, `${key} で開く前の画面に戻る`);
        await focused(MENU_TOGGLE, `${width}px の ${key} の後、フォーカスがメニューのボタンに戻らない`);
      }

      await reopen();
      const body = page.locator('[data-testid="review-screen"] > [tabindex="0"]');
      await body.waitFor();
      // 開いた後のフォーカスの移動より先に Tab を打つと、途中でボタンへ戻される。
      await focused(TOGGLE, `${width}px で復習を開き直した後、フォーカスが戻るボタンに移らない`);
      // ボタンと本文の間にある上部の操作の数は場面で変わるため、本文に着くまで Tab を押す。
      const inBody = () => body.evaluate((el) => el === document.activeElement);
      for (let i = 0; i < 30 && !(await inBody()); i += 1) await page.keyboard.press('Tab');
      assert.ok(await inBody(), 'Tab で本文に着く');
      await page.keyboard.press('Escape');
      await page.locator(PANES).waitFor();
      await focused(MENU_TOGGLE, `${width}px で本文から Esc で閉じた後、フォーカスがメニューのボタンに戻らない`);
    }
  });
});

// 見えている操作の一覧（名前つき）。
const controls = (page) => page.evaluate(() => [...document.querySelectorAll('a, button, input, select, textarea, summary, form, [data-action]')]
  .filter((el) => el.checkVisibility()).map((el) => `${el.localName} ${el.getAttribute('aria-label') ?? el.textContent}`));

// `n` 番目の Step の「左の変化」の一覧。見出しと、行ごとの「経路 状態」。
const leftChanges = (page, n) => page.locator(STEP).nth(n).locator('dd:has(> div > ul)').evaluateAll((els) => els.map((el) => [
  el.querySelector('small').textContent,
  ...[...el.querySelectorAll('li[data-path]')].map((li) => `${li.dataset.path} ${li.querySelector('[data-scope="marker"]').textContent.replace(/^[^\p{L}\p{N}]+/u, '')}`),
]));

// 上部と章の終わりの両方の入口から復習を開き、`sent` が書いたとおりの文字で出ることと、増える操作・実行・通信が無いことを確かめる。
async function assertReview(page, rec, eg, sent, label) {
  for (const [entry, open] of [['メニュー', () => openReview(page)], [CHAPTER, () => page.click(CHAPTER)]]) {
    const at = `${label} ${entry}`;
    const before = await controls(page);
    await open();
    await page.locator(STEP).first().waitFor();
    const lines = await page.$$eval(`${STEP} dd`, (els) => els.map((el) => (el.childElementCount === 0 ? el.textContent : null)));
    assert.deepEqual(sent.map((c) => c.id).filter((_, i) => !lines.includes(sent[i].text)), [], `${at}: 文字のまま出ない件`);
    assert.deepEqual(await leftChanges(page, 1), [['前', 'cards/help-1 オープン'], ['後', 'cards/help-1 done', 'cards/help-2 オープン']], `${at}: 前と後`);
    const marks = page.locator(STEP).nth(2).locator('li[data-path="cards/help-1"] > [data-testid="mark-text"]');
    assert.deepEqual(await marks.evaluateAll((els) => els.map((el) => [el.textContent, el.checkVisibility()])), [['', false], ['【変更】', true]], `${at}: 前の行に印の分の空きが無い`);
    assert.deepEqual((await controls(page)).filter((c) => !before.includes(c)), ['button 教材に戻る'], `${at}: 増えた操作`);
    for (const width of [360, 1280]) {
      await page.setViewportSize({ width, height: 800 });
      assert.deepEqual((await runAxe(page)).violations, [], `${at} ${width}px`);
      assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth), `${at}: ${width}px で横スクロールが無い`);
    }
    assert.deepEqual(nonZero(await collectSafety(page, rec)), [], `${at}: 安全性の計数`);
    assert.deepEqual(egressFailures(egressCounts(eg, rec)), [], `${at}: 通信の試み`);
    await page.click(TOGGLE);
    await page.locator(PANES).waitFor();
  }
}

for (const csp of [true, false]) {
  test(`受講者の文字列が復習に文字のまま出て、通信と提出する操作が 0 件（#1097。CSP ${csp ? 'あり' : 'なし'}）`, { timeout: 300000 }, async () => {
    const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'fandhe-review-'));
    const base = '/fandhe-review/';
    try {
      await withDeliveryCopy((copy) => withCspMode({ dir: copy, csp }, async (dir) => {
        // 前の値がある変化を作る: CH-1 の Step 2 で、Step 1 で足したカードの状態も変える。
        const ir = variantOf(JSON.parse(fs.readFileSync(IR_03, 'utf8')));
        ir.nodes.find((n) => n.uid === 'main/st-1-2').step.rules[0].outcome.effects
          .push({ set_attr: { path: 'cards/help-1', attr: 'state', value: 'done' } });
        // Step 3 では同じカードをタスクツリーで見せる。カードのビューは受講中も印の無い行の印を出さないため。
        ir.views['v-tasks'] = { kind: 'task_tree' };
        const third = ir.nodes.find((n) => n.uid === 'main/st-1-3').step;
        third.views = ['v-tasks'];
        third.rules[0].outcome.effects.push({ set_attr: { path: 'cards/help-1', attr: 'state', value: 'shown' } });
        fs.writeFileSync(path.join(dir, 'ir', 'main.json'), JSON.stringify(ir));
        await withServer({ dir, base }, async (srv) => {
          const open = async (fn) => {
            const { page, context, rec } = await openPage(browser, { origin: srv.origin, viewport: { width: 1280, height: 800 } });
            try {
              const eg = await attachEgress(context, { origin: srv.origin, base });
              await page.goto(`${srv.url}?start=s-1-1`);
              await waitMounted(page);
              await injectAxe(page);
              await fn(page, rec, eg);
            } finally {
              await context.close();
            }
          };
          const sent = [];
          let file;
          await open(async (page, rec, eg) => {
            await install(page);
            const L = ledger();
            await journey(page, mouseDriver(page), 'review-text', L, 'main/st-2-1', {
              chaptered: true,
              from: 'main/st-1-1',
              observe: domObserver03(),
              onStep: async (uid, status) => {
                if (uid !== 'main/st-1-6' || status !== 'entered') return;
                const received = `${LOG} > li[data-kind="received"]`;
                const n = await page.locator(received).count();
                for (const { id, payload } of e4Payloads()) {
                  await page.fill(DRAFT, payload);
                  sent.push({ id, text: await page.inputValue(DRAFT) });
                  await page.press(DRAFT, 'Enter');
                  await waitCount(page, received, n + sent.length);
                }
              },
              beforeNext: async () => {
                await page.locator(NEXT).waitFor();
                await assertReview(page, rec, eg, sent, '受講した画面');
                file = await exportByUi(page, tmp);
              },
            });
            assert.deepEqual(L.failed(), []);
          });
          assert.equal(sent.length, 14);
          await open(async (page, rec, eg) => {
            await page.locator('[data-testid="shell-import"] input[type="file"]').setInputFiles(file);
            await page.locator(CHAPTER).waitFor();
            await assertReview(page, rec, eg, sent, '読み込んだ画面');
          });
        });
      }));
    } finally {
      fs.rmSync(tmp, { recursive: true, force: true });
    }
  });
}

// 復習を開いて、描かれた中身の全部と、行のある「左の変化」（Step の見出しつき）と、並ぶ Step の数を読み、教材の画面に戻る。
async function readReview(page) {
  await openReview(page);
  await page.locator(STEP).first().waitFor();
  const read = await page.locator('[data-testid="review-screen"]').evaluate((root, step) => {
    const steps = [...root.querySelectorAll(step)];
    return {
      count: steps.length,
      html: root.innerHTML,
      left: steps.flatMap((el) => [...el.querySelectorAll('dd:has(li[data-path])')].map((dd) => [el.firstElementChild.textContent, dd.innerHTML])),
    };
  }, STEP);
  await page.click(TOGGLE);
  await page.locator(PANES).waitFor();
  return read;
}

test('途中から始めて飛ばした Step が「省略」の 1 行で並ぶ（#1108）', { timeout: 120000 }, async () => {
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'fandhe-review-'));
  try {
    await withDeliveryCopy(async (dir) => {
      const ir = variantOf(JSON.parse(fs.readFileSync(IR_03, 'utf8')));
      ir.starts.push({ id: 's-1-4', node: 'main/st-1-4', effects: [] });
      fs.writeFileSync(path.join(dir, 'ir', 'main.json'), JSON.stringify(ir));
      const title = (uid) => ir.nodes.find((n) => n.uid === uid).step.title;
      const want = [...['main/st-1-1', 'main/st-1-2', 'main/st-1-3'].map((uid) => `${title(uid)}省略`), `${title('main/st-1-4')}Step 4 / 6`];
      const open = (query, fn) => withServer({ dir, base: '/fandhe-review/' }, async (srv) => {
        const { page, context } = await openPage(browser, { origin: srv.origin, viewport: { width: 1280, height: 800 } });
        try {
          await page.goto(`${srv.url}${query}`);
          await waitMounted(page);
          await fn(page);
        } finally {
          await context.close();
        }
      });
      const assertRows = async (page, at) => {
        await openReview(page);
        await page.locator(STEP).waitFor();
        assert.deepEqual(await page.locator('[data-testid="review-screen"] section > h3').allTextContents(), want, at);
        await injectAxe(page);
        for (const width of [360, 1280]) {
          await page.setViewportSize({ width, height: 800 });
          assert.deepEqual((await runAxe(page)).violations, [], `${at} ${width}px`);
          assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth), `${at}: ${width}px で横スクロールが無い`);
        }
        await page.click(TOGGLE);
        await page.locator(PANES).waitFor();
      };
      let file;
      await open('?start=s-1-4', async (page) => {
        await page.fill(DRAFT, '/help');
        await page.press(DRAFT, 'Enter');
        await waitCount(page, `${LOG} > li[data-kind="received"]`, 1);
        await assertRows(page, '受講した画面');
        file = await exportByUi(page, tmp);
        await page.reload();
        await waitMounted(page);
        await assertRows(page, '再読み込みの後');
      });
      await open('?start=s-1-4', async (page) => {
        await page.locator('[data-testid="shell-import"] input[type="file"]').setInputFiles(file);
        await waitCount(page, `${LOG} > li[data-kind="received"]`, 1);
        await assertRows(page, '読み込んだ画面');
      });
    });
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
});

test('復元の前後で復習が一致する（#1120・#1121）', { timeout: 300000 }, async () => {
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'fandhe-review-'));
  try {
    await withDeliveryCopy(async (dir) => {
      fs.writeFileSync(path.join(dir, 'ir', 'main.json'), JSON.stringify(variantOf(JSON.parse(fs.readFileSync(IR_03, 'utf8')))));
      const open = (base, fn) => withServer({ dir, base }, async (srv) => {
        const { page, context } = await openPage(browser, { origin: srv.origin, viewport: { width: 1280, height: 800 } });
        try {
          await page.goto(`${srv.url}?start=s-1-1`);
          await waitMounted(page);
          await fn(page, srv.origin);
        } finally {
          await context.close();
        }
      });
      const atStep = (page, m) => page.locator('[data-testid="shell-position"]', { hasText: `Step ${m} / 6` }).waitFor();
      const restore = async (page) => {
        await openMenu(page);
        await page.click(RESTORE);
        await atStep(page, 4);
      };
      const reload = async (page, m) => {
        await page.reload();
        await waitMounted(page);
        await atStep(page, m);
      };
      await open('/fandhe-review/', async (page, origin) => {
        let saved;
        const L = ledger();
        await journey(page, mouseDriver(page), 'review-restore', L, 'main/st-1-6', {
          from: 'main/st-1-1',
          observe: domObserver03(),
          onStep: async (uid, status) => {
            if (uid !== 'main/st-1-4' || status !== 'entered') return;
            saved = await readReview(page);
            await reload(page, 4);
            assert.deepEqual(await readReview(page), saved, '3 項目の再読み込みの後');
            // 再読み込みは保存の前だけ。保存から復帰までを、再読み込みを挟まない側にする。
            await page.click(SAVE);
            await page.locator(RESTORE).waitFor({ state: 'attached' });
          },
        });
        assert.deepEqual(L.failed(), []);
        assert.match(saved.html, /<h2>復習<\/h2><p>これより前の記録はありません<\/p>/, 'CH-1 から始めた記録（#1109）');
        const ahead = await readReview(page);
        assert.deepEqual([saved.count, ahead.count], [3, 5], '復習の項目の数');
        assert.ok(saved.left.length > 0, '保存の時点に左の変化がある');
        assert.notDeepEqual(ahead.left, saved.left, '保存の後に左の変化が増えている');
        const file = await exportByUi(page, tmp);
        await restore(page);
        const back = await readReview(page);
        assert.deepEqual(back.left, saved.left, '復帰の後の左の変化');

        await open('/another-name/', async (other, otherOrigin) => {
          assert.notEqual(otherOrigin, origin);
          await other.locator('[data-testid="shell-import"] input[type="file"]').setInputFiles(file);
          await atStep(other, 6);
          assert.deepEqual(await readReview(other), ahead, '別のオリジンで読み込んだ後');
          await reload(other, 6);
          assert.deepEqual(await readReview(other), ahead, '読み込んだ側の再読み込みの後');
          await restore(other);
          assert.deepEqual(await readReview(other), back, '再読み込みを挟まない復帰との一致');
        });

        // 教材の主版だけが違う記録は見るだけになり、知らせの下に同じ中身がすぐ出る（#1111）。
        const old = JSON.parse(fs.readFileSync(file, 'utf8'));
        old.versions.content = `${Number(old.versions.content.split('.')[0]) + 1}.0.0`;
        fs.writeFileSync(file, JSON.stringify(old));
        await open('/old-record/', async (other) => {
          await other.locator('[data-testid="shell-import"] input[type="file"]').setInputFiles(file);
          await other.getByText('前の版の教材で作った記録です。見るだけで、続きはできません。').first().waitFor();
          const html = await other.locator('[data-testid="review-screen"]').innerHTML();
          assert.equal(html.slice(html.indexOf('</p>') + 4), ahead.html, '見るだけの記録の中身');
          await injectAxe(other);
          for (const width of [360, 1280]) {
            await other.setViewportSize({ width, height: 800 });
            assert.deepEqual((await runAxe(other)).violations, [], `見るだけの記録 ${width}px`);
            assert.ok(await other.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth), `${width}px で横スクロールが無い`);
          }
        });
      });
    });
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
});

// 章を 1 周ずつに読み替え、学習目標を 2 つに分けた教材。
function roundsIr() {
  const ir = variantOf(JSON.parse(fs.readFileSync(IR_03, 'utf8')));
  ir.pack.round_starts = ['ch-1', 'ch-2', 'ch-3'];
  ir.pack.lo_titles = { 'LO-1': '変化を見つける', 'LO-2': '結果を確かめる' };
  for (const n of ir.nodes) if (n.step.confirm?.kind === 'answer') n.step.lo = ['LO-2'];
  return ir;
}

test('周ごとの表のマークをキーボードで押すと、その周の中身が開く（#1102）', { timeout: 300000 }, async () => {
  await withDeliveryCopy(async (dir) => {
    fs.writeFileSync(path.join(dir, 'ir', 'main.json'), JSON.stringify(roundsIr()));
    await withServer({ dir, base: '/fandhe-rounds/' }, async (srv) => {
      const { page, context, rec } = await openPage(browser, { origin: srv.origin, viewport: { width: 1280, height: 800 } });
      try {
        await page.goto(srv.url);
        await waitMounted(page);
        await injectAxe(page);
        await install(page);
        const L = ledger();
        await journey(page, mouseDriver(page), 'review-rounds', L, null, { chaptered: true, observe: domObserver03() });
        assert.deepEqual(L.failed(), []);
        await openReview(page);
        const table = page.getByRole('table');
        await table.waitFor();
        assert.deepEqual(await table.getByRole('columnheader').allTextContents(), ['1 周目', '2 周目', '3 周目', '4 周目']);
        assert.deepEqual(await table.getByRole('rowheader').allTextContents(), ['変化を見つける', '結果を確かめる']);
        const cdp = await context.newCDPSession(page);
        const { nodes } = await cdp.send('Accessibility.getFullAXTree');
        const names = nodes.filter((n) => !n.ignored && n.role.value.startsWith('DisclosureTriangle')).map((n) => n.name.value);
        assert.deepEqual(names.filter((n) => n.includes('周目')), [
          '変化を見つける、1 周目、1 回で正解', '変化を見つける、2 周目、1 回で正解', '変化を見つける、3 周目、1 回で正解', '変化を見つける、4 周目、1 回で正解',
          '結果を確かめる、1 周目、選び直して正解', '結果を確かめる、2 周目、1 回で正解', '結果を確かめる、3 周目、選び直して正解',
        ]);
        const fits = () => page.evaluate(() => {
          const body = document.querySelector('[data-testid="review-screen"] > *');
          const marks = [...document.querySelectorAll('[data-testid="review-rounds"] summary')].map((el) => el.getBoundingClientRect());
          return body.scrollWidth <= body.clientWidth && marks.every((b) => b.width >= 24 && b.height >= 24);
        });
        await page.emulateMedia({ forcedColors: 'active' });
        for (const area of ['table', '.sh-review-legend', STEP]) {
          const marks = page.locator(`.sh-review ${area} [class^="sh-mark-"]`);
          const art = await marks.evaluateAll((els) => els.map((el) => getComputedStyle(el).backgroundImage));
          assert.ok(art.length > 0 && !art.includes('none'), `強制の配色で ${area} のマークの絵が残る: ${art}`);
        }
        await page.emulateMedia({ forcedColors: 'none' });
        const opened = table.locator('details[open]');
        for (const width of [1280, 360]) {
          await page.setViewportSize({ width, height: 800 });
          await table.locator('summary').first().focus();
          await page.keyboard.press('Enter');
          assert.deepEqual(await opened.locator('h3').evaluateAll((els) => els.map((el) => el.firstChild.textContent)), ['画面の右側を選ぶ']);
          const place = await opened.evaluate((el) => {
            const box = (x) => x.getBoundingClientRect();
            return { under: box(el.querySelector('h3')).top >= box(el.querySelector('summary')).bottom, wide: box(el.querySelector('dl')).width / box(el.closest('tr')).width };
          });
          assert.ok(place.under && place.wide > 0.95, `${width}px で行の下に全幅で開く: ${JSON.stringify(place)}`);
          assert.deepEqual((await runAxe(page)).violations, [], `${width}px`);
          assert.ok(await fits(), `${width}px で横にはみ出さない`);
          await page.keyboard.press('Tab');
          await page.keyboard.press('Space');
          assert.deepEqual(await opened.locator('h3').evaluateAll((els) => els.map((el) => el.firstChild.textContent)), ['/help を送る', '処理中に待つ'], '開くのは 1 つだけ');
          await page.keyboard.press('Space');
          assert.equal(await opened.count(), 0);
        }
        await table.evaluate((el) => {
          for (const tr of el.querySelectorAll('tr')) tr.append(tr.lastElementChild.cloneNode(true));
          el.dataset.rounds = '5';
        });
        assert.ok(await fits(), '360px・5 周で横にはみ出さない');
        assert.equal(new Set(await table.locator('tr').nth(1).locator('summary').evaluateAll((els) => els.map((el) => el.getBoundingClientRect().top))).size, 1, '5 周のマークが 1 行に並ぶ');
        assert.deepEqual(nonZero(await collectSafety(page, rec)), []);
      } finally {
        await context.close();
      }
    });
  });
});

// 学習目標 4 つの確認を、1 周目（CH-0・CH-1）と 2 周目（CH-2・CH-3）に 1 つずつ置く。並びは教材の節点の順。
// 値は、journey が画面から送る答えと、マークの種類（circle は選び直して正解、flower は 1 回で正解）。左では、学習目標ごとに 1 件のタスクの状態を両方の周で変える。
const PAIRS = [
  [['main/st-0-2a', '1 つ目の確認', ['読みました', 'カードは 5 枚', 'カードは 2 枚'], 'circle'],
    ['main/st-2-2', '表示名で選ぶ', ['確認しました', 'readme が増えた'], 'flower']],
  [['main/st-0-2b', '2 つ目の確認', ['読みました', 'どちらも同じ場所'], 'flower'],
    ['main/st-2-3', '計画を承認する', ['はい', 'docs/plan'], 'flower']],
  [['main/st-1-1', '/help を送る', ['/hepl', '/help', 'コマンドの一覧'], 'flower'],
    ['main/st-2-1', '名前つきのコマンド', ['/new-idea ideas', 'docs/readme'], 'flower']],
  [['main/st-1-6', '選択肢を選ぶ', ['正しい選択肢', '選んだ内容が左に出た'], 'flower'],
    ['main/st-2-7', '左の行を指す', ['tasks/t-2', 'tasks/t-1', 't-2 が対象', 't-1 が対象'], 'circle']],
];

function twoRoundsIr() {
  const ir = variantOf(JSON.parse(fs.readFileSync(IR_03, 'utf8')));
  ir.pack.round_starts = ['ch-2'];
  ir.pack.lo_titles = Object.fromEntries(PAIRS.map((_, i) => [`LO-${i + 1}`, `目標 ${i + 1}`]));
  // 状態の前と後が行に出るビューにする（ファイルのビューは状態を描かない）。
  for (const v of Object.values(ir.views)) v.kind = 'task_tree';
  const step = (uid) => ir.nodes.find((n) => n.uid === uid).step;
  const effect = (uid, e) => { (step(uid).rules[0].outcome.effects ??= []).push(e); };
  for (const n of ir.nodes) n.step.lo = [];
  PAIRS.forEach((pair, i) => {
    const path = `tasks/lo-${i + 1}`;
    effect('main/st-0-1', { put: { path, attrs: { state: 'shown' } } });
    pair.forEach(([uid], round) => {
      step(uid).lo = [`LO-${i + 1}`];
      effect(uid, { set_attr: { path, attr: 'state', value: ['created', 'done'][round] } });
    });
  });
  return ir;
}

test('2 周分の履歴で、学習目標 4 つの 1 周目と 2 周目の違いが見える（#1103）', { timeout: 300000 }, async () => {
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'fandhe-review-'));
  try {
    await withDeliveryCopy(async (dir) => {
      fs.writeFileSync(path.join(dir, 'ir', 'main.json'), JSON.stringify(twoRoundsIr()));
      await withServer({ dir, base: '/fandhe-two-rounds/' }, async (srv) => {
        const open = async (fn) => {
          const { page, context } = await openPage(browser, { origin: srv.origin, viewport: { width: 1280, height: 800 } });
          try {
            await page.goto(srv.url);
            await waitMounted(page);
            await fn(page);
          } finally {
            await context.close();
          }
        };
        let file;
        await open(async (page) => {
          const L = ledger();
          await journey(page, mouseDriver(page), 'review-two-rounds', L, null, { chaptered: true, observe: domObserver03() });
          assert.deepEqual(L.failed(), []);
          file = await exportByUi(page, tmp);
        });
        await open(async (page) => {
          await page.locator('[data-testid="shell-import"] input[type="file"]').setInputFiles(file);
          await page.locator(`${LOG} > li[data-kind="received"]`).first().waitFor();
          await openReview(page);
          const table = page.getByRole('table');
          await table.waitFor();
          assert.deepEqual(await table.getByRole('rowheader').allTextContents(), ['目標 1', '目標 2', '目標 3', '目標 4']);
          assert.equal(await table.getByRole('columnheader').count(), 2, '2 周');
          for (const width of [1280, 360]) {
            await page.setViewportSize({ width, height: 800 });
            const seen = [];
            for (const mark of await table.locator('summary').all()) {
              await mark.click();
              seen.push(await mark.evaluate((el) => {
                const cell = el.parentElement;
                const [input, left, check] = cell.querySelectorAll('dl > div');
                const kind = (at) => at.querySelector('[class^="sh-mark-"]').className.replace('sh-mark-', '');
                return {
                  step: cell.querySelector('h3').firstChild.textContent,
                  input: [...input.querySelectorAll('dd')].map((dd) => dd.textContent.split(': ').pop()),
                  left: [...left.querySelectorAll('li[data-path^="tasks/lo-"]')].map((li) => [li.dataset.path, li.querySelector('[data-testid="state-text"]').textContent].join(' ')),
                  marks: [kind(el), kind(check)],
                  visible: cell.querySelector('dl').checkVisibility(),
                };
              }));
              assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth), `${width}px で横スクロールが無い`);
            }
            // 1 周目は shown → created、2 周目は created → 完了（done の表示名）。
            const states = [['shown', 'created'], ['created', '完了']];
            assert.deepEqual(seen, PAIRS.flatMap((pair, i) => pair.map(([, step, input, mark], round) => ({
              step, input, left: states[round].map((state) => `tasks/lo-${i + 1} ${state}`), marks: [mark, mark], visible: true,
            }))), `${width}px`);
          }
        });
      });
    });
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
});
