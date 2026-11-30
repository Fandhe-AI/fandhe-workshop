#!/usr/bin/env node
// L2 の配布物（zip）の作成スクリプト（TASK-112 1/2。D-58・D-71・DLV-13・DLV-18。`make build-l2` から呼ばれる）。
//
// 目的: 受講者が Rust なしに教材を開くための zip を作る。形は miniserve（上流のビルド済み実行ファイル）と静的ファイル:
//   fandhe-workshop-l2/{start.sh, miniserve, site/, README.txt, LICENSE-miniserve.txt, THIRD-PARTY-NOTICES.txt}。site/ は配信する設定の配信物（tools/build-web.sh の出力）そのもの。
//   受講者の操作は「展開・./start.sh・URL を開く」の 3 つ。Windows（windows-x64）だけ start.cmd・miniserve.exe になる（TASK-198。DLV-22）。
//   LICENSE-miniserve.txt（miniserve の MIT のライセンス文。上流の逐語の写しで固定値と照合する）と THIRD-PARTY-NOTICES.txt
//   （同梱物と取り下げ済みの crate の記録）は、再配布の条件と LIC-10 のため全 platform の最上位に入れる（TASK-137。D-58・D-71）。
//   README.txt（受講者向けの案内文。quarantine の解除・Chrome で開き直す・localhost と 127.0.0.1 を混ぜない）も全 platform の
//   最上位に入れる（TASK-117。DLV-17・D-71）。
// 入力（環境変数。位置引数は誤用）:
//   L2_SERVER   必須。miniserve の実行ファイル。sha256 を tools/l2/miniserve.sha256 の固定値と照合する（A08）
//   L2_SITE     既定 <repo>/dist/web。tools/check-delivery.sh を通ること（試験用の口・.d.ts・シンボリックリンクが無い）
//   L2_OUT      既定 <repo>/dist/l2。書くのは fandhe-workshop-l2-<platform>.zip の 1 ファイルだけ
//   L2_PLATFORM macos-arm64（既定）・linux-x64（模擬環境の試験 #532 用）・windows-x64（Windows 向け。TASK-198）
// 固定値を上書きする口は作らない。どの段階で失敗しても zip を作らない（fail-closed）。出力は決定的（同じ入力から同じバイト列）。
// 終了コード: 0 = 作成 / 1 = 検査の失敗 / 2 = 誤用・入力の不備。
// 回帰テストは tools/build-l2.test.mjs（`make test-build-l2`）。
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import zlib from 'node:zlib';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(HERE, '..');
export const TOP = 'fandhe-workshop-l2';
export const PLATFORMS = {
  'macos-arm64': 'miniserve-0.35.0-aarch64-apple-darwin',
  'linux-x64': 'miniserve-0.35.0-x86_64-unknown-linux-musl',
  'windows-x64': 'miniserve-0.35.0-x86_64-pc-windows-msvc.exe',
};
// platform ごとの配置。起動スクリプトの名前・repo 内の元・実行ファイルの名前・zip へ入れるときに CRLF にするか。
// start.cmd は repo では LF（.editorconfig 準拠）で持ち、cmd が確実に読める CRLF への変換をここ 1 か所で行う。
export const LAYOUTS = {
  'macos-arm64': { launcher: 'start.sh', launcherSrc: 'start.sh', server: 'miniserve', crlf: false },
  'linux-x64': { launcher: 'start.sh', launcherSrc: 'start.sh', server: 'miniserve', crlf: false },
  'windows-x64': { launcher: 'start.cmd', launcherSrc: 'start.cmd', server: 'miniserve.exe', crlf: true },
};
// 上流 svenstaro/miniserve v0.35.0 の LICENSE の sha256。tools/l2/LICENSE-miniserve.txt が逐語であることの保証（A08）。
export const MINISERVE_LICENSE_SHA256 = 'bedb87f0760796c7be677651eb10ad949410e90c55bc7f607d848e8e9d65375a';
const WINDOWS_RESERVED = /^(con|prn|aux|nul|com[1-9]|lpt[1-9]|conin\$|conout\$)(\.|$)/i;
const MAX = 0xffffffff;
// DOS 時刻 1980-01-01 00:00:00。決定性のため固定する。
const DOS_TIME = 0;
const DOS_DATE = (0 << 9) | (1 << 5) | 1;

/** 誤用・入力の不備（終了コード 2）と検査の失敗（1）を区別する例外。 */
export class L2Error extends Error {
  constructor(message, code = 1) {
    super(message);
    this.code = code;
  }
}

/** sha256sum 互換の固定表を読む。{ 資産名: 64 桁の 16 進 } を返す。 */
export function readPins(file) {
  const pins = {};
  for (const line of fs.readFileSync(file, 'utf8').split('\n')) {
    if (line === '') continue;
    const m = /^([0-9a-f]{64}) {2}(miniserve-[0-9.]+-[a-z0-9_-]+(?:\.exe)?)$/.exec(line);
    if (!m) throw new L2Error(`malformed pin line in ${file}`, 2);
    pins[m[2]] = m[1];
  }
  return pins;
}

/** 配信物を再帰で辿り、通常のファイルとディレクトリだけを集める。リンク・特殊ファイル・非 ASCII 名は拒否（A01）。 */
export function collectSite(siteDir) {
  const out = [];
  const walk = (abs, rel) => {
    for (const ent of fs.readdirSync(abs, { withFileTypes: true })) {
      const name = ent.name;
      if (name === '..' || name === '.' || !/^[\x21-\x7e]+$/.test(name)) {
        throw new L2Error(`unsupported file name under site: ${rel}${name}`);
      }
      const a = path.join(abs, name);
      const r = `${rel}${name}`;
      if (ent.isSymbolicLink()) throw new L2Error(`symlink is not allowed: ${r}`);
      if (ent.isDirectory()) {
        out.push({ name: `${r}/`, dir: true });
        walk(a, `${r}/`);
      } else if (ent.isFile()) {
        out.push({ name: r, file: a, mode: 0o644 });
      } else {
        throw new L2Error(`special file is not allowed: ${r}`);
      }
    }
  };
  walk(siteDir, '');
  return out;
}

/** Windows で展開できない名前（禁止文字・予約名・末尾の .・大文字小文字だけ違う重複）を拒否する（A01）。 */
export function checkWindowsNames(siteEntries) {
  const seen = new Map();
  for (const e of siteEntries) {
    const rel = e.name.replace(/\/$/, '');
    for (const part of rel.split('/')) {
      if (/[<>:"\\|?*]/.test(part) || WINDOWS_RESERVED.test(part) || part.endsWith('.')) {
        throw new L2Error(`file name cannot be extracted on Windows: ${rel}`);
      }
    }
    const key = rel.toLowerCase();
    if (seen.has(key)) throw new L2Error(`file names differ only in case (Windows): ${seen.get(key)} and ${rel}`);
    seen.set(key, rel);
  }
}

/** 元のファイルが LF・ASCII だけであることを確かめて CRLF にする。決定的で、変換前の CR は拒否する。 */
export function toCrlf(buf, label) {
  if (buf.includes(0x0d) || !buf.every((b) => b === 0x0a || (b >= 0x20 && b <= 0x7e))) {
    throw new L2Error(`${label} must be LF-only ASCII text`);
  }
  return Buffer.from(buf.toString('latin1').replace(/\n/g, '\r\n'), 'latin1');
}

/** エントリ [{ name, dir?, data?, mode }] から決定的な zip（zip64 なし）を作る。名前の順に並べる。 */
export function writeZip(entries) {
  const sorted = [...entries].sort((a, b) => (a.name < b.name ? -1 : a.name > b.name ? 1 : 0));
  const parts = [];
  const central = [];
  let offset = 0;
  for (const e of sorted) {
    const name = Buffer.from(e.name, 'ascii');
    const data = e.dir ? Buffer.alloc(0) : e.data;
    const comp = e.dir ? Buffer.alloc(0) : zlib.deflateRawSync(data, { level: 9 });
    const method = e.dir ? 0 : 8;
    const crc = e.dir ? 0 : zlib.crc32(data);
    if (data.length > MAX || comp.length > MAX || offset > MAX) throw new L2Error('zip64 is not supported');
    const attr = ((e.dir ? 0o040755 : 0o100000 | e.mode) << 16) >>> 0;
    const lh = Buffer.alloc(30);
    lh.writeUInt32LE(0x04034b50, 0);
    lh.writeUInt16LE(20, 4);
    lh.writeUInt16LE(0, 6);
    lh.writeUInt16LE(method, 8);
    lh.writeUInt16LE(DOS_TIME, 10);
    lh.writeUInt16LE(DOS_DATE, 12);
    lh.writeUInt32LE(crc, 14);
    lh.writeUInt32LE(comp.length, 18);
    lh.writeUInt32LE(data.length, 22);
    lh.writeUInt16LE(name.length, 26);
    lh.writeUInt16LE(0, 28);
    const ch = Buffer.alloc(46);
    ch.writeUInt32LE(0x02014b50, 0);
    ch.writeUInt16LE((3 << 8) | 20, 4);
    ch.writeUInt16LE(20, 6);
    ch.writeUInt16LE(0, 8);
    ch.writeUInt16LE(method, 10);
    ch.writeUInt16LE(DOS_TIME, 12);
    ch.writeUInt16LE(DOS_DATE, 14);
    ch.writeUInt32LE(crc, 16);
    ch.writeUInt32LE(comp.length, 20);
    ch.writeUInt32LE(data.length, 24);
    ch.writeUInt16LE(name.length, 28);
    ch.writeUInt32LE(attr, 38);
    ch.writeUInt32LE(offset, 42);
    central.push(Buffer.concat([ch, name]));
    parts.push(lh, name, comp);
    offset += 30 + name.length + comp.length;
  }
  const cd = Buffer.concat(central);
  if (offset + cd.length > MAX || sorted.length > 0xffff) throw new L2Error('zip64 is not supported');
  const eocd = Buffer.alloc(22);
  eocd.writeUInt32LE(0x06054b50, 0);
  eocd.writeUInt16LE(sorted.length, 8);
  eocd.writeUInt16LE(sorted.length, 10);
  eocd.writeUInt32LE(cd.length, 12);
  eocd.writeUInt32LE(offset, 16);
  return Buffer.concat([...parts, cd, eocd]);
}

function sha256(buf) {
  return createHash('sha256').update(buf).digest('hex');
}

/** 配信物がディレクトリであることを確かめる。 */
function checkSiteDir(site) {
  if (!fs.existsSync(site) || !fs.statSync(site).isDirectory()) {
    throw new L2Error(`L2_SITE is not a directory: ${site}`, 2);
  }
}

/**
 * 配信物の検査（build-l2.mjs と update-l2.mjs が共有する。D-58）。check-delivery.sh と ir/main.json の JSON を確かめる。
 * checkDelivery: false は関数の試験だけが使う（CLI からは指定できない）。
 */
export function checkSite(site, { checkDelivery = true } = {}) {
  checkSiteDir(site);
  if (checkDelivery) {
    const r = spawnSync('bash', [path.join(HERE, 'check-delivery.sh'), site], { encoding: 'utf8' });
    if (r.error) {
      throw new L2Error(`check-delivery could not run for ${site}: ${r.error.message}`);
    }
    if (r.status !== 0) {
      const detail = `${r.stdout ?? ''}${r.stderr ?? ''}`.trim().slice(0, 4000);
      throw new L2Error(`check-delivery failed (exit ${r.status ?? r.signal}) for ${site}${detail ? `:\n${detail}` : ''}`);
    }
  }
  const ir = path.join(site, 'ir', 'main.json');
  try {
    if (!fs.lstatSync(ir).isFile()) throw new Error('not a file');
    JSON.parse(fs.readFileSync(ir, 'utf8'));
  } catch {
    throw new L2Error('site/ir/main.json must be a regular file holding JSON');
  }
}

/** 配信物から zip の site/ 以下のエントリを作る。 */
export function siteEntries(site) {
  return collectSite(site).map((e) =>
    e.dir ? { name: `${TOP}/site/${e.name}`, dir: true } : { name: `${TOP}/site/${e.name}`, data: fs.readFileSync(e.file), mode: e.mode },
  );
}

/** miniserve の sha256 が固定表のどの資産に一致するかで platform を返す。一致しなければ null（update 用）。candidates で照合する platform を絞れる（既定は全て）。 */
export function platformOfServer(bin, pins, candidates = Object.keys(PLATFORMS)) {
  const h = sha256(bin);
  for (const platform of candidates) {
    const asset = PLATFORMS[platform];
    if (pins[asset] !== undefined && pins[asset] === h) return platform;
  }
  return null;
}

/** zip を出力先へ書く（tmp に書いてから rename）。L2_OUT の規則は build-l2 と update-l2 で共通。 */
export function writeOutput(out, platform, zip) {
  const outDir = path.resolve(out);
  if (!fs.existsSync(outDir)) {
    const distDir = path.join(ROOT, 'dist');
    if (outDir !== distDir && !outDir.startsWith(distDir + path.sep)) {
      throw new L2Error(`L2_OUT does not exist and is not under dist/: ${outDir}`, 2);
    }
    fs.mkdirSync(outDir, { recursive: true });
  } else if (!fs.statSync(outDir).isDirectory()) {
    throw new L2Error(`L2_OUT is not a directory: ${outDir}`, 2);
  }
  const target = path.join(outDir, `${TOP}-${platform}.zip`);
  try {
    if (!fs.lstatSync(target).isFile()) throw new L2Error(`output target is not a regular file: ${target}`);
  } catch (e) {
    if (e instanceof L2Error) throw e;
    // 対象が無いのは正常（新規作成）
  }
  const tmp = `${target}.tmp-${process.pid}`;
  try {
    fs.writeFileSync(tmp, zip, { flag: 'wx' });
    fs.renameSync(tmp, target);
  } catch (e) {
    fs.rmSync(tmp, { force: true });
    throw e;
  }
  return { zip: target, bytes: zip.length, sha256: sha256(zip) };
}

/**
 * 配布物を作って出力先へ書く。pins は { 資産名: sha256 }（試験は注入し、CLI は固定表を読む）。
 * 戻り値は { zip, bytes, sha256 }。
 */
export function buildL2({ server, site, out, platform, pins, checkDelivery = true, layouts = LAYOUTS, l2Dir = path.join(HERE, 'l2') }) {
  const asset = PLATFORMS[platform];
  if (!asset) throw new L2Error(`unknown L2_PLATFORM: ${platform}`, 2);
  if (!server) throw new L2Error('L2_SERVER is required', 2);
  let st;
  try {
    st = fs.statSync(server);
  } catch {
    throw new L2Error(`L2_SERVER not found: ${server}`, 2);
  }
  if (!st.isFile()) throw new L2Error(`L2_SERVER is not a regular file: ${server}`, 2);
  checkSiteDir(site);
  const bin = fs.readFileSync(server);
  if (pins[asset] === undefined || sha256(bin) !== pins[asset]) {
    throw new L2Error(`sha256 of L2_SERVER does not match the pinned value for ${asset}`);
  }
  checkSite(site, { checkDelivery });
  // 固定値の sha256 は引数で差し替えられない。差し替えられるのは読む元の置き場だけ（試験用。CLI は渡さない）。
  const readRegular = (name) => {
    const f = path.join(l2Dir, name);
    let ls;
    try {
      ls = fs.lstatSync(f);
    } catch {
      throw new L2Error(`${name} not found under ${l2Dir}`);
    }
    if (!ls.isFile()) throw new L2Error(`${name} must be a regular file`);
    return fs.readFileSync(f);
  };
  const license = readRegular('LICENSE-miniserve.txt');
  if (sha256(license) !== MINISERVE_LICENSE_SHA256) {
    throw new L2Error('sha256 of LICENSE-miniserve.txt does not match the pinned value');
  }
  const notices = readRegular('THIRD-PARTY-NOTICES.txt');
  const readme = readRegular('README.txt');
  const layout = layouts[platform];
  let launcher = fs.readFileSync(path.join(HERE, 'l2', layout.launcherSrc));
  if (layout.crlf) launcher = toCrlf(launcher, layout.launcherSrc);
  if (platform === 'windows-x64') checkWindowsNames(collectSite(site));
  const entries = [
    { name: `${TOP}/`, dir: true },
    { name: `${TOP}/${layout.launcher}`, data: launcher, mode: 0o755 },
    { name: `${TOP}/${layout.server}`, data: bin, mode: 0o755 },
    { name: `${TOP}/LICENSE-miniserve.txt`, data: license, mode: 0o644 },
    { name: `${TOP}/THIRD-PARTY-NOTICES.txt`, data: notices, mode: 0o644 },
    { name: `${TOP}/README.txt`, data: readme, mode: 0o644 },
    { name: `${TOP}/site/`, dir: true },
    ...siteEntries(site),
  ];
  return writeOutput(out, platform, writeZip(entries));
}

function main() {
  if (process.argv.length > 2) {
    console.error('usage: build-l2.mjs (no arguments; configure with L2_SERVER, L2_SITE, L2_OUT, L2_PLATFORM)');
    return 2;
  }
  const env = process.env;
  try {
    const platform = env.L2_PLATFORM || 'macos-arm64';
    const r = buildL2({
      server: env.L2_SERVER,
      site: env.L2_SITE || path.join(ROOT, 'dist', 'web'),
      out: env.L2_OUT || path.join(ROOT, 'dist', 'l2'),
      platform,
      pins: readPins(path.join(HERE, 'l2', 'miniserve.sha256')),
    });
    console.error(`built: ${r.zip}\nbytes: ${r.bytes}\nsha256: ${r.sha256}\nplatform: ${platform}`);
    return 0;
  } catch (e) {
    if (e instanceof L2Error) {
      console.error(`error: ${e.message}`);
      return e.code;
    }
    console.error(`error: ${e && e.message ? e.message : e}`);
    return 1;
  }
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  process.exitCode = main();
}
