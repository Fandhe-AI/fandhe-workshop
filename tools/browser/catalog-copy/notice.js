// 一覧の「一度だけ」のブラウザの案内（INDEX-9・D-160）。判定と「一度だけ」は教材の画面（SHELL-30）と同じ定義で、
// 正は crates/web/src/browser_notice.rs。旧版は Chrome の主版が 152 未満、閉じた記録は同じオリジンの同じ鍵と値を共有する。
// 締め出さない: 判定できなければ案内を出す側に倒し、一覧はどのブラウザでも表示する。UA は判定にだけ使い、保存しない。
'use strict';
(() => {
  const MIN_CHROME_MAJOR = 152;
  const KEY = 'fandhe-workshop/meta/browser-notice';
  const DISMISSED = 'dismissed';
  const ALLOWED = ['Mozilla', 'AppleWebKit', 'Chrome', 'HeadlessChrome', 'Safari', 'Mobile'];

  // 確かめた Chrome か（括弧の中を除いた製品トークンがすべて許可リストにあり、Chrome の主版がすべて基準以上）。
  const verified = (ua) => {
    let depth = 0;
    let stripped = '';
    for (const c of ua) {
      if (c === '(') depth += 1;
      else if (c === ')') depth = Math.max(0, depth - 1);
      else if (depth === 0) stripped += c;
    }
    let chrome = false;
    for (const token of stripped.split(/\s+/).filter(Boolean)) {
      const [name, version] = token.split('/', 2);
      if (!ALLOWED.includes(name)) return false;
      if (name === 'Chrome' || name === 'HeadlessChrome') {
        const major = /^\d+$/.test(String(version).split('.')[0]) ? Number(String(version).split('.')[0]) : NaN;
        if (!(major >= MIN_CHROME_MAJOR)) return false;
        chrome = true;
      }
    }
    return chrome;
  };

  const store = (() => {
    try {
      return window.localStorage;
    } catch {
      return null;
    }
  })();
  const dismissed = () => {
    try {
      return store?.getItem(KEY) === DISMISSED;
    } catch {
      return false;
    }
  };

  const box = document.querySelector('.browser-notice');
  if (!box || verified(navigator.userAgent) || dismissed()) return;
  box.hidden = false;
  box.querySelector('button').addEventListener('click', () => {
    box.hidden = true;
    try {
      store?.setItem(KEY, DISMISSED);
    } catch {
      // 書けなければ記録せず、このページの中だけ閉じる（次の読み込みで再び出る）
    }
  });
})();
