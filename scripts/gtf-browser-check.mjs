#!/usr/bin/env node
// 52in1's browser check of Grand Theft Freeway-BX's page (AI Hub Catalogue v1, *Checks* 3): at
// 1600 x 900, 2100 x 900 and 1200 x 900 the game fills the window; ?lang=en-XA, zh-XC and ar-XB
// show the three test languages (AI Hub Languages v1); nothing errors in the console. Headless
// Chromium with WebGPU on SwiftShader, outside a session, one run per size, each in one of the
// languages, waiting for the title screen (minutes on SwiftShader). Screenshots go to OUT_DIR:
// look at each.
//
//   node scripts/gtf-browser-check.mjs PAGE.html OUT_DIR
import { createRequire } from 'node:module';
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const require = createRequire(import.meta.url);
let playwright;
try {
  playwright = require('playwright');
} catch {
  playwright = createRequire('/opt/node22/lib/node_modules/')('playwright');
}

const RUNS = [
  { width: 1600, height: 900, lang: 'en-XA' },
  { width: 2100, height: 900, lang: 'zh-XC' },
  { width: 1200, height: 900, lang: 'ar-XB' },
];
const FLAGS = ['--enable-unsafe-webgpu', '--enable-features=Vulkan', '--use-vulkan=swiftshader', '--use-webgpu-adapter=swiftshader', '--use-angle=swiftshader'];

const [pagePath, out] = process.argv.slice(2);
if (!pagePath || !out) {
  console.error('usage: node scripts/gtf-browser-check.mjs PAGE.html OUT_DIR');
  process.exit(2);
}
fs.mkdirSync(out, { recursive: true });
const url = pathToFileURL(path.resolve(pagePath)).href;
const browser = await playwright.chromium.launch({ args: FLAGS, env: { ...process.env, CHROMIUM_KEEP_GL_SWITCHES: '1' } });
let failed = false;
for (const r of RUNS) {
  const ctx = await browser.newContext({ viewport: { width: r.width, height: r.height } });
  const p = await ctx.newPage();
  const log = [];
  const errors = [];
  p.on('console', (m) => (m.type() === 'error' ? errors : log).push(m.text()));
  p.on('pageerror', (e) => errors.push(String(e)));
  const t0 = Date.now();
  await p.goto(`${url}?lang=${r.lang}`);
  while (!log.some((l) => l.includes('frontend: title')) && !errors.length && Date.now() - t0 < 600_000) await p.waitForTimeout(1000);
  await p.waitForTimeout(5000);
  const name = `${r.width}x${r.height}-${r.lang}`;
  await p.screenshot({ path: path.join(out, `${name}.png`), timeout: 240_000 }).catch((e) => errors.push(`screenshot: ${e}`));
  // The canvas covers the window, drawn at its size (not a fixed box with bars).
  const fill = await p.evaluate(() => {
    const c = document.querySelector('canvas');
    if (!c) return null;
    const b = c.getBoundingClientRect();
    return { x: b.x, y: b.y, w: b.width, h: b.height, iw: innerWidth, ih: innerHeight, cw: c.width, ch: c.height, dpr: devicePixelRatio };
  });
  const fills = fill && Math.abs(fill.x) < 1 && Math.abs(fill.y) < 1 && Math.abs(fill.w - fill.iw) < 1 && Math.abs(fill.h - fill.ih) < 1;
  // (The page's log lines carry a time and a level first: "[ 0.072s] INFO  language: ar-XB (of en)".)
  const language = log.map((l) => l.match(/language: .*/)?.[0]).find(Boolean);
  const shows = Boolean(language?.startsWith(`language: ${r.lang} `));
  const title = log.some((l) => l.includes('frontend: title'));
  const ok = fills && shows && title && !errors.length;
  failed ||= !ok;
  console.log(
    `${ok ? 'PASS' : 'FAIL'}  ${name}: ${title ? `title at ${Math.round((Date.now() - t0) / 1000)} s` : 'no title'}; ` +
      `canvas ${fill ? `${fill.w}x${fill.h} at ${fill.x},${fill.y} (buffer ${fill.cw}x${fill.ch})` : 'missing'}${fills ? ' fills the window' : ' DOES NOT FILL'}; ` +
      `${language ?? 'no language line'}; ${errors.length ? `errors: ${errors.slice(0, 3).join(' | ')}` : 'no console errors'}`,
  );
  fs.writeFileSync(path.join(out, `${name}.log`), [...log, ...errors.map((e) => `ERROR ${e}`)].join('\n'));
  await ctx.close();
}
await browser.close();
process.exit(failed ? 1 : 0);
