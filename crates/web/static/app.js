// ページの入口。wasm を読み込んで画面をマウントし、結果を html の data-mounted に残す。最上位のウィンドウでなければ何も読み込まず framed を残す。
// ブラウザ試験はこの属性を待つ。試験用の meta がある設定でだけ test-hooks.js を読む。
import init, { mount_app, import_history, history_read_limit, ir_read_limit, set_wide } from "./wasm/fandhe_workshop_web.js";

const root = document.documentElement;

// reader を limit バイトまで読み、1 つの Uint8Array にまとめる。limit に達したら残りを読まず reader.cancel() で中止する。
async function readBounded(reader, limit) {
  const chunks = [];
  let total = 0;
  try {
    while (total < limit) {
      const { done, value } = await reader.read();
      if (done) break;
      const take = Math.min(value.length, limit - total);
      chunks.push(take === value.length ? value : value.subarray(0, take));
      total += take;
    }
  } finally {
    if (total >= limit) await reader.cancel().catch(() => {});
  }
  const out = new Uint8Array(total);
  let at = 0;
  for (const c of chunks) {
    out.set(c, at);
    at += c.length;
  }
  return out;
}

// 埋め込みの拒否（SAFE-32・DLV-12・D-44・TASK-167 1/2）。meta の CSP では frame-ancestors が効かないため、
// 最上位のウィンドウでなければ wasm・IR・保存先に触れず、操作要素も出さない。判定に失敗したときは埋め込まれている側に倒す。
// 受け入れた限界: JS が無効だと効かず、HTTP ヘッダほど強くない。同じ起源の親でも隠す（1 つのドメインの下に複数のサイトを並べる配信先で、隣のサイトからの埋め込みを塞ぐため）。
// window.self は置き換え可能（同じ起源の親が contentWindow.self に top を代入できる）なので、置き換えられない window と比べる。
function isTopWindow() {
  try {
    return window === window.top;
  } catch {
    return false;
  }
}

if (!isTopWindow()) {
  root.dataset.mounted = "framed";
} else {
  try {
    await init();
    // 直接リンク ?start=<開始点 ID>（D-68・TASK-109）。読むのは start だけで、値は Rust 側が IR の starts と完全一致で照合する。
    // 2 件以上の指定は、どの開始点とも一致し得ない値（空でない NUL 入りの文字列）に倒して断らせる（fail-closed）。値は出力しない。
    const starts = new URLSearchParams(location.search).getAll("start");
    const start = starts.length === 0 ? undefined : starts.length === 1 ? starts[0] : "\u0000";
    // OS の推定（修飾キーの表示。D-48）のため、ブラウザの User-Agent も渡す。Rust 側はブラウザの値を読まない。
    // 同梱の IR（TASK-112 2/2）。印の meta がある配信物でだけ、固定の ./ir/main.json を取得して渡す（URL の値から場所は作らない。SAFE-33）。
    // 取得に失敗したら空のバイト列を渡し、Rust 側が断りの画面に倒す（fail-closed）。印が無ければ取得せず、IR を持たないまま起動する。
    // 応答が 404 のときは本文を読む前に判定し、その旗を渡す（理由「教材が見つかりません」。不正な JSON の not_json と分ける。SHELL-32・D-74）。
    let ir;
    let irNotFound = false;
    if (document.querySelector('meta[name="fandhe-ir"]')) {
      try {
        // 受信量は上限 + 1 バイトまでに制限する（Content-Length は信用せず、実際に受けた量で数える）。超えたら読み取りを中止し、
        // 上限 + 1 バイトを渡して Rust 側（load_ir）に大きさで断らせる。全体を一度に確保しない。
        const r = await fetch("./ir/main.json");
        if (r.status === 404) {
          irNotFound = true;
          ir = new Uint8Array(0);
        } else {
          ir = r.ok && r.body ? await readBounded(r.body.getReader(), ir_read_limit()) : new Uint8Array(0);
        }
      } catch {
        ir = new Uint8Array(0);
      }
    }
    // 動きの抑制（A11Y-11）。読み込み時に 1 回だけ読み、変化には追従しない。読めない・例外のときは段階を出す既定（false）に倒す。
    let reducedMotion = false;
    try {
      reducedMotion = window.matchMedia?.("(prefers-reduced-motion: reduce)")?.matches === true;
    } catch {
      reducedMotion = false;
    }
    await mount_app("app", navigator.userAgent ?? "", start, ir, irNotFound, reducedMotion);
    // 幅 960px 以上か（左右の 2 列が両方見え、tablist が隠れる。app.css の境目と同じ式。#2214）。変化の購読が済んでから開いた時点の値を届け、
    // その後は変化のたびに届ける。読めない・購読できない・例外のときは届けず、Rust 側は狭い側の既定のまま（届いた値が古いまま残らない）。
    try {
      const wide = window.matchMedia("(min-width: 960px)");
      wide.addEventListener("change", (ev) => set_wide(ev.matches));
      set_wide(wide.matches);
    } catch {
      // 届けない。
    }
    // 左で今回の操作で変わった行へ寄せる（docs/testing.md 5.608）。寄せ先は host が live-left と同じ描画で付ける data-left-focus の行で、
    // ここは比べる元を持たない（通し番号で文は毎回変わる）。フォーカスは触らず、左が隠れている間は描かれないので寄せない。
    // 動きの抑制では一度に寄せる（A11Y-11）。
    const liveLeft = document.querySelector('#app [data-testid="live-left"]');
    if (liveLeft) {
      new MutationObserver(() => {
        if (!liveLeft.textContent) return;
        const rows = document.querySelectorAll('[data-testid="shell-left"] [data-left-focus]');
        const row = [...rows].find((e) => e.getClientRects().length > 0);
        row?.scrollIntoView({ block: "nearest", behavior: reducedMotion ? "instant" : "smooth" });
      }).observe(liveLeft, { childList: true, characterData: true, subtree: true });
    }
    if (document.querySelector('meta[name="fandhe-test-hooks"]')) {
      const hooks = await import("./test-hooks.js");
      window.__fandheTest = hooks;
    }
    // 履歴の読み込み: 枠の shell-import の中の input[type=file] で選んだファイルを読み、バイト列のまま Rust へ渡す（文字列にすると不正な UTF-8 が置換されるため）（SHELL-15）。
    // 読むのは上限 + 1 バイトまで（大きさの断りは Rust 側）。同じファイルを選び直せるよう値は戻す。本文・ファイル名・例外の message は出力しない。
    // 読み取りの完了順で古い選択が適用されないよう、選択のたびに要求番号を進め、完了時に最新の要求だけを配送する（古い要求は捨てる）。
    // 読み取りが失敗したときは、状態を変えずに固定の「途切れた履歴」（1 バイトの `{`）を配送し、開かない通知を 1 件出させる。
    let importSeq = 0;
    document.addEventListener("change", async (ev) => {
      const input = ev.target;
      if (!(input instanceof HTMLInputElement) || input.type !== "file") return;
      if (!input.closest('[data-testid="shell-import"]')) return;
      const file = input.files && input.files[0];
      input.value = "";
      if (!file) return;
      const seq = ++importSeq;
      let bytes;
      try {
        bytes = new Uint8Array(await file.slice(0, history_read_limit()).arrayBuffer());
      } catch (_) {
        bytes = new Uint8Array([0x7b]);
      }
      if (seq !== importSeq) return;
      import_history(bytes);
    });
    // 本文のコードブロックの「コピー」（#2661。ボタンの正は crates/web/src/step_body.rs の COPY_TESTID）。ボタンの直前の pre の文字を写す。
    // クリップボードに書けないときは、コードを選択して受講者のキーに任せる。結果はボタンの文字で 2 秒だけ示す（文字の節点は差し替えない）。
    let copyReset = null; // 文字を戻している最中のボタンを先に戻す（2 つのボタンの文字が混ざらない）
    document.addEventListener("click", async (ev) => {
      const btn = ev.target instanceof Element ? ev.target.closest('#app [data-testid="code-copy"]') : null;
      const pre = btn?.previousElementSibling;
      const label = btn?.firstChild;
      if (!pre || pre.tagName !== "PRE" || !(label instanceof Text)) return;
      let msg = "コピーしました";
      try {
        await navigator.clipboard.writeText((pre.textContent ?? "").replace(/\n+$/, ""));
      } catch {
        const range = document.createRange();
        range.selectNodeContents(pre);
        window.getSelection()?.removeAllRanges();
        window.getSelection()?.addRange(range);
        msg = "選択しました。キーでコピーします";
      }
      copyReset?.();
      const orig = label.nodeValue;
      label.nodeValue = msg;
      const timer = setTimeout(() => copyReset?.(), 2000);
      copyReset = () => { clearTimeout(timer); label.nodeValue = orig; copyReset = null; };
    });
    // 本文の「解説」（#2659。正は crates/web/src/step_body.rs の STEP_MORE_TESTID）: 受講者が開いたら、次の Step の「解説」も開いて出す。
    // 閉じたら step_body.rs の既定に戻す。summary の押下（キーの Enter・Space も click になる）だけを数え、host の既定で開いたものは数えない。
    // 覚えるのはこのページの間だけで、保存しない（再読み込みで既定に戻る）。差し込んだ直後の描画の前に開くので、閉じた姿は見えない。
    const MORE = '#app [data-testid="step-more"]';
    let moreOpen = false;
    document.addEventListener("click", (ev) => {
      const summary = ev.target instanceof Element ? ev.target.closest(`${MORE} > summary`) : null;
      if (summary) moreOpen = !summary.parentElement.open;
    });
    // body を見る: #app の要素が差し替わっても監視が外れない（今のホストは #app を置き換えない。FEND-3）。
    new MutationObserver(() => {
      if (!moreOpen) return;
      for (const d of document.querySelectorAll(`${MORE}:not([open])`)) d.open = true;
    }).observe(document.body, { childList: true, subtree: true });
    // 書き出しのリンク:上流の属性の検査は blob: の href を落とすため、URL は data-export-url に載る。自分のオリジンの blob: だけを href へ写す
    // （setAttribute は使わない）。リンクは履歴が変わるたびに作り直され、写し損ねたものだけを探す。
    const blobPrefix = `blob:${window.origin}/`;
    const resultBox = document.querySelector(".sh-history-result");
    const wireExportLink = () => {
      for (const a of (resultBox ?? document).querySelectorAll('[data-testid="export-download"]:not([href])')) {
        const url = a.getAttribute("data-export-url") ?? "";
        if (url.startsWith(blobPrefix)) a.href = url;
      }
    };
    new MutationObserver(wireExportLink).observe(resultBox ?? document.body, { childList: true, subtree: true });
    root.dataset.mounted = "true";
  } catch (e) {
    console.error(e);
    root.dataset.mounted = "error";
  }
}
