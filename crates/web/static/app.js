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
    // 左で変わった行を見える範囲へ寄せる（#2556）。合図は live-left（A11Y-8）で、左が変わった操作でだけ新しい文になる。
    // 印は章の中で残るため、寄せるのは前の通知から印か中身が変わった行（今回の操作で変わった行）のうち、描かれている最初の行。
    // 左は自前のスクロールを持たないのでページが動き、見えていれば動かない（nearest）。フォーカスと入力欄には触れない。
    // 幅 960px 未満で結果のタブが隠れている間は行が描かれず寄せない。動きの抑制では一度に寄せる（A11Y-11）。
    const app = document.getElementById("app");
    const liveLeft = app?.querySelector('[data-testid="live-left"]');
    if (liveLeft) {
      // 印の付いた行と、その文字（印の文字と中身）の組。行の要素は keyed list で保たれる（FEND-3）。
      // ponytail: 前後の組を線形に突き合わせる（印の数 × 印の数）。印の行が数千になって遅ければ要素の索引に替える。
      const SHELL_LEFT = '[data-testid="shell-left"]';
      const BEFORE_SHOWN = '[data-testid="left-phase-button"][data-payload="before"][data-selected="true"]';
      const marks = () => [...app.querySelectorAll(`${SHELL_LEFT} [data-mark]:not([data-mark=""])`)].map((e) => [e, e.textContent]);
      // 比べる元は「後」を見せている時点の組。通知の無い左の変化（送信前の表示・履歴の差し替えなど）は寄せず、元だけ取り直す。
      // 「前」を見せている間は元を残す。操作で「後」へ戻る更新と通知は同じ描画で来るので、今回変わった行だけが差に残る。
      let seen = marks();
      new MutationObserver((records) => {
        // 右のログなど左と通知の外だけの変化では数え直さない（処理中の進行のたびに行を読まない）。
        const left = app.querySelector(SHELL_LEFT);
        if (!records.some((r) => liveLeft.contains(r.target) || left?.contains(r.target))) return;
        const notice = records.some((r) => liveLeft.contains(r.target));
        if (!notice && app.querySelector(BEFORE_SHOWN)) return;
        const now = marks();
        if (notice && liveLeft.textContent) {
          const fresh = ([e, t]) => !seen.some(([s, u]) => s === e && u === t);
          const row = now.find((p) => fresh(p) && p[0].getClientRects().length > 0)?.[0];
          row?.scrollIntoView({ block: "nearest", behavior: reducedMotion ? "instant" : "smooth" });
        }
        seen = now;
      }).observe(app, { childList: true, characterData: true, subtree: true, attributes: true, attributeFilter: ["data-mark", "data-selected"] });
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
    // 書き出しのリンク: 上流の属性の検査は blob: の href を落とすため、URL は data-export-url に載る。自分のオリジンの blob: だけを href へ写す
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
