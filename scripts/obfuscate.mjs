#!/usr/bin/env node
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import zlib from 'node:zlib';
import { fileURLToPath } from 'node:url';
import JavaScriptObfuscator from 'javascript-obfuscator';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const DEFAULT_SRC = path.join(os.homedir(), 'Documents', 'Projects', 'Cherry', 'src', 'cherry.js');
const DEFAULT_TEMPLATES = path.join(os.homedir(), 'Documents', 'Projects', 'Cherry', 'templates');

const AUTO_START =
  "const cherry = startCherry(typeof unsafeWindow !== 'undefined' ? unsafeWindow : window);\nif (typeof registerCleanup === 'function') registerCleanup(() => cherry.unload());\n})();\n";
const GPNEXT_RETURN_TAIL = `let startupContext = null;
return [
  function(ctx) { startupContext = ctx; },
  function(ctx) {
    const startup = startupContext;
    startupContext = null;
    const instance = startCherry(window, ctx, startup);
    if (typeof ctx?.runtime?.onDispose === 'function') {
      const off = ctx.runtime.onDispose(() => instance.unload());
      if (typeof off === 'function') instance.core.addCleanup(off);
    }
  },
];
})();
`;

const FALLBACK_USERSCRIPT_HEADER = `// ==UserScript==
// @name         Cherry
// @namespace    cherry
// @version      {{VERSION}}
// @description  Cherry, an in-game trainer for PvZ2 Gardendless (offline, single player)
// @author       Marcus Nguyen
// @match        https://play.pvzge.com/*
// @match        http://localhost:8080/*
// @match        http://127.0.0.1:8080/*
// @run-at       document-idle
// @grant        none
// ==/UserScript==
`;

const FALLBACK_GPNEXT_PACK = {
  uuid: 'c4a9f3d2-1b6e-4d87-a5f0-7e3b9c2d8a16',
  name: 'Cherry',
  version: '{{VERSION}}',
  author: 'Marcus Nguyen',
  packFormatVersion: 1,
  apiVersion: 2,
  gpNextVersion: '>=1.5.2',
  description: 'Trainer for content creators by Marcus Nguyen. Toggle with P or Insert.',
  js: {
    entry: 'scripts/main.js'
  }
};

function parseArgs(argv) {
  let src = DEFAULT_SRC;
  for (let i = 0; i < argv.length; i += 1) {
    if (argv[i] === '--src') src = path.resolve(argv[++i]);
    else throw new Error(`Unknown argument: ${argv[i]}`);
  }
  return { src };
}

function readVersion(source) {
  const match = /const CHERRY_VERSION = '(\d+\.\d+\.\d+)';/.exec(source);
  if (!match) throw new Error('CHERRY_VERSION not found in source');
  return match[1];
}

function shortName(version) {
  const [maj, min, patch] = version.split('.');
  return patch === '0' ? `${maj}.${min}` : version;
}

function readUserscriptHeader(version) {
  const file = path.join(DEFAULT_TEMPLATES, 'userscript-header.txt');
  const tpl = fs.existsSync(file) ? fs.readFileSync(file, 'utf8') : FALLBACK_USERSCRIPT_HEADER;
  return tpl.replaceAll('{{VERSION}}', version);
}

function readGpnextPack(version) {
  const file = path.join(DEFAULT_TEMPLATES, 'gpnext', 'pack.json');
  const pack = fs.existsSync(file)
    ? JSON.parse(fs.readFileSync(file, 'utf8'))
    : structuredClone(FALLBACK_GPNEXT_PACK);
  pack.version = version;
  return JSON.stringify(pack, null, 2) + '\n';
}

function hardenGlobals(source) {
  const unloadCheck =
    'if (win.__cherry === instance) { delete win.__cherry; delete win.__marcusTrainer; }';
  const assign = 'win.__cherry = instance;';
  if (source.split(unloadCheck).length !== 2 || source.split(assign).length !== 2) {
    throw new Error('Unexpected global exposure lines in startCherry');
  }
  return source
    .replace(unloadCheck, 'if (win.__cherry === __chHandle) { delete win.__cherry; delete win.__marcusTrainer; }')
    .replace(
      assign,
      'const __chHandle = Object.freeze({ unload: instance.unload });\n  try { Object.defineProperty(win, \'__cherry\', { value: __chHandle, configurable: true, enumerable: false, writable: false }); } catch (e) { /* locked */ }'
    );
}

const CRC_TABLE = (() => {
  const t = new Uint32Array(256);
  for (let n = 0; n < 256; n += 1) {
    let c = n;
    for (let k = 0; k < 8; k += 1) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    t[n] = c >>> 0;
  }
  return t;
})();

function crc32(buf) {
  let c = 0xffffffff;
  for (const b of buf) c = CRC_TABLE[(c ^ b) & 0xff] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}

function writeZip(entries) {
  const DOS_TIME = 0;
  const DOS_DATE = (0 << 9) | (1 << 5) | 1;
  const locals = [];
  const centrals = [];
  let offset = 0;
  for (const [name, data] of entries) {
    const nameBuf = Buffer.from(name, 'utf8');
    const packed = zlib.deflateRawSync(data, { level: 6 });
    const crc = crc32(data);
    const local = Buffer.alloc(30);
    local.writeUInt32LE(0x04034b50, 0);
    local.writeUInt16LE(20, 4);
    local.writeUInt16LE(0x0800, 6);
    local.writeUInt16LE(8, 8);
    local.writeUInt16LE(DOS_TIME, 10);
    local.writeUInt16LE(DOS_DATE, 12);
    local.writeUInt32LE(crc, 14);
    local.writeUInt32LE(packed.length, 18);
    local.writeUInt32LE(data.length, 22);
    local.writeUInt16LE(nameBuf.length, 26);
    local.writeUInt16LE(0, 28);
    locals.push(local, nameBuf, packed);

    const central = Buffer.alloc(46);
    central.writeUInt32LE(0x02014b50, 0);
    central.writeUInt16LE(20, 4);
    central.writeUInt16LE(20, 6);
    central.writeUInt16LE(0x0800, 8);
    central.writeUInt16LE(8, 10);
    central.writeUInt16LE(DOS_TIME, 12);
    central.writeUInt16LE(DOS_DATE, 14);
    central.writeUInt32LE(crc, 16);
    central.writeUInt32LE(packed.length, 20);
    central.writeUInt32LE(data.length, 24);
    central.writeUInt16LE(nameBuf.length, 28);
    central.writeUInt32LE(offset, 42);
    centrals.push(central, nameBuf);
    offset += local.length + nameBuf.length + packed.length;
  }
  const dir = Buffer.concat(centrals);
  const end = Buffer.alloc(22);
  end.writeUInt32LE(0x06054b50, 0);
  end.writeUInt16LE(entries.length, 8);
  end.writeUInt16LE(entries.length, 10);
  end.writeUInt32LE(dir.length, 12);
  end.writeUInt32LE(offset, 16);
  return Buffer.concat([...locals, dir, end]);
}

function makeFullOptions(cffThreshold, dciThreshold) {
  return {
    compact: true,
    controlFlowFlattening: true,
    controlFlowFlatteningThreshold: cffThreshold,
    deadCodeInjection: true,
    deadCodeInjectionThreshold: dciThreshold,
    debugProtection: false,
    disableConsoleOutput: false,
    identifierNamesGenerator: 'hexadecimal',
    log: false,
    numbersToExpressions: false,
    renameGlobals: false,
    renameProperties: false,
    selfDefending: true,
    simplify: true,
    splitStrings: false,
    stringArray: true,
    stringArrayCallsTransform: true,
    stringArrayCallsTransformThreshold: 0.6,
    stringArrayEncoding: ['rc4'],
    stringArrayIndexShift: true,
    stringArrayRotate: true,
    stringArrayShuffle: true,
    stringArrayWrappersCount: 1,
    stringArrayWrappersChainedCalls: false,
    stringArrayWrappersParametersMaxCount: 2,
    stringArrayWrappersType: 'variable',
    stringArrayThreshold: 0.8,
    transformObjectKeys: false,
    unicodeEscapeSequence: false,
    target: 'browser'
  };
}

function obfuscateCode(label, code) {
  const started = Date.now();
  const out = JavaScriptObfuscator.obfuscate(code, makeFullOptions(0.1, 0.05)).getObfuscatedCode();
  const elapsed = Date.now() - started;
  console.log(`  [${label}] ${(Buffer.byteLength(out) / 1024 / 1024).toFixed(2)} MB in ${(elapsed / 1000).toFixed(1)}s`);
  return out;
}

function obfuscateGpnext(hardenedSource) {
  if (!hardenedSource.endsWith(AUTO_START)) {
    throw new Error('Unexpected auto-start tail in source for GP-Next build');
  }
  const body = hardenedSource.slice(0, -AUTO_START.length) + GPNEXT_RETURN_TAIL;
  const wrapped = `const _g = ${body}`;
  const obf = obfuscateCode('gpnext', wrapped);
  return `${obf}\nexport default{startup(c){return _g[0](c)},setup(c){return _g[1](c)}};\n`;
}

function main() {
  const { src } = parseArgs(process.argv.slice(2));
  const raw = fs.readFileSync(src, 'utf8');
  const version = readVersion(raw);
  const short = shortName(version);
  console.log(`Obfuscating Cherry ${version} from ${src}`);

  const hardened = hardenGlobals(raw);
  const banner = `// Cherry ${version}\n`;

  const standaloneObf = obfuscateCode('standalone', hardened);
  const standaloneOut = banner + standaloneObf + '\n';
  fs.writeFileSync(path.join(ROOT, 'cherry.js'), standaloneOut);
  fs.writeFileSync(path.join(ROOT, 'src-tauri', 'resources', 'cherry.js'), standaloneOut);

  const userscriptOut = readUserscriptHeader(version) + standaloneObf + '\n';
  fs.mkdirSync(path.join(ROOT, 'site', 'static', 'downloads'), { recursive: true });
  fs.writeFileSync(path.join(ROOT, 'site', 'static', 'downloads', `Cherry-${short}.user.js`), userscriptOut);

  const gpnextMain = obfuscateGpnext(hardened);
  const gpnextPack = readGpnextPack(version);
  const gpnextZip = writeZip([
    ['pack.json', Buffer.from(gpnextPack)],
    ['scripts/main.js', Buffer.from(gpnextMain)]
  ]);
  fs.writeFileSync(path.join(ROOT, 'site', 'static', 'downloads', `Cherry-${short}-gpnext.zip`), gpnextZip);

  const demoObf = obfuscateCode('demo', raw);
  fs.mkdirSync(path.join(ROOT, 'site', 'static', 'play'), { recursive: true });
  fs.writeFileSync(path.join(ROOT, 'site', 'static', 'play', 'cherry.js'), banner + demoObf + '\n');

  console.log('Done.');
}

main();
