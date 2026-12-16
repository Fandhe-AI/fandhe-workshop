// 教材一覧の試験用の写し（tools/browser/catalog-copy/）を手元のサブパスで配る部品（INDEX-14・INDEX-15。D-156）。
// 呼び出し元: catalog-a11y.test.mjs・catalog-csp.test.mjs・catalog-notices.test.mjs。
// 欠陥の写しは、写しを一時ディレクトリへ写して文字列を置き換えて作る。置き換えの対象が見つからなければ例外にする
// （置き換えが空振りすると、欠陥の無い写しで「欠陥を検出しない」ことになり、対照の意味が無くなるため）。
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { withServer, stripCspMeta } from './harness.mjs';

export const CATALOG_DIR = fileURLToPath(new URL('./catalog-copy/', import.meta.url));
export const CATALOG_BASE = '/fandhe-catalog/';

// edits: { [写しの中の相対パス]: [[置き換える文字列, 置き換え後], ...] }。空なら写しをそのまま配る。
// csp: false なら、一覧の index.html の CSP の meta をちょうど 1 つ除く（1 つでなければ例外。CSP の有無を区別できないため）。
// fn には withServer の srv（url・origin を持つ）を渡す。一時ディレクトリは成否にかかわらず消す。
export async function withCatalog(edits, fn, { csp = true } = {}) {
  if (Object.keys(edits).length === 0 && csp) return withServer({ dir: CATALOG_DIR, base: CATALOG_BASE }, fn);
  const copy = fs.mkdtempSync(path.join(os.tmpdir(), 'fandhe-catalog-'));
  try {
    fs.cpSync(CATALOG_DIR, copy, { recursive: true });
    for (const [rel, pairs] of Object.entries(edits)) {
      const file = path.join(copy, rel);
      let text = fs.readFileSync(file, 'utf8');
      for (const [from, to] of pairs) {
        if (!text.includes(from)) throw new Error(`edit target not found in ${rel}: ${JSON.stringify(from)}`);
        text = text.replace(from, to);
      }
      fs.writeFileSync(file, text);
    }
    if (!csp) {
      const index = path.join(copy, 'index.html');
      const { html, removed } = stripCspMeta(fs.readFileSync(index, 'utf8'));
      if (removed !== 1) throw new Error(`expected exactly 1 CSP meta in index.html, found ${removed}`);
      fs.writeFileSync(index, html);
    }
    return await withServer({ dir: copy, base: CATALOG_BASE }, fn);
  } finally {
    fs.rmSync(copy, { recursive: true, force: true });
  }
}
