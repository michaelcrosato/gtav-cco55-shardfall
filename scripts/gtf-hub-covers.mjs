#!/usr/bin/env node
// 52in1's three frames of Grand Theft Freeway-BX (AI Hub Catalogue v1, *The screenshots*): the
// finished page in headless Chromium (WebGPU on SwiftShader), outside a session, in its own
// language, with nothing over it that isn't the game's. A 960 x 720 window at a device scale
// factor of 2, JPEG quality 90: the hub's big 1920 x 1440 frames.
//
//   node scripts/gtf-hub-covers.mjs PAGE.html OUT_DIR
//
// 0.jpg: the title screen over the city (the page as it opens). 1.jpg, 2.jpg: play, in two of the
// moments (COVERS below: the scene the page opens with ?scene=, and how long the game runs first). SwiftShader draws a frame every few seconds, so
// each shot waits for the game's own log line before it is taken. Look at every frame before
// handing it in (the catalogue: never a loading, blank or debug screen, no two alike).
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

const COVERS = [
  { file: '0.jpg', query: '', until: 'frontend: title', settle: 15000 },
  { file: '1.jpg', query: '?scene=freeway/moment/freeway-gap', until: 'round: playing', settle: 20000 },
  { file: '2.jpg', query: '?scene=freeway/moment/lose-the-cops', until: 'round: playing', settle: 25000 },
];

const FLAGS = [
  '--enable-unsafe-webgpu',
  '--enable-features=Vulkan',
  '--use-vulkan=swiftshader',
  '--use-webgpu-adapter=swiftshader',
  '--use-angle=swiftshader',
];

async function main() {
  const [page, out] = process.argv.slice(2);
  if (!page || !out) {
    console.error('usage: node scripts/gtf-hub-covers.mjs PAGE.html OUT_DIR');
    process.exit(2);
  }
  fs.mkdirSync(out, { recursive: true });
  const url = pathToFileURL(path.resolve(page)).href;
  const browser = await playwright.chromium.launch({ args: FLAGS, env: { ...process.env, CHROMIUM_KEEP_GL_SWITCHES: '1' } });
  let failed = false;
  for (const c of COVERS) {
    const ctx = await browser.newContext({ viewport: { width: 960, height: 720 }, deviceScaleFactor: 2 });
    const p = await ctx.newPage();
    const log = [];
    const errors = [];
    p.on('console', (m) => (m.type() === 'error' ? errors : log).push(m.text()));
    p.on('pageerror', (e) => errors.push(String(e)));
    await p.goto(url + c.query);
    const t0 = Date.now();
    while (!log.some((l) => l.includes(c.until)) && Date.now() - t0 < 600000) await p.waitForTimeout(1000);
    if (!log.some((l) => l.includes(c.until))) {
      console.error(`${c.file}: no "${c.until}" in the log after 600 s`);
      failed = true;
    }
    await p.waitForTimeout(c.settle);
    await p.screenshot({ path: path.join(out, c.file), type: 'jpeg', quality: 90, timeout: 240000 });
    const size = fs.statSync(path.join(out, c.file)).size;
    console.log(`${c.file} ${(size / 1048576).toFixed(2)} MiB after ${Math.round((Date.now() - t0) / 1000)} s${errors.length ? ` (console errors: ${errors.slice(0, 3).join('; ')})` : ''}`);
    if (size > 3 * 1048576) {
      console.error(`${c.file}: over 3 MiB (the hub drops bigger frames)`);
      failed = true;
    }
    await ctx.close();
  }
  await browser.close();
  process.exit(failed ? 1 : 0);
}

main();
