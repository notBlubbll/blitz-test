// HTML parity runner: render every test page in Chromium (reference) and Blitz (test), then compare
// pixels (blitz-demo diff) and element layout rects (getBoundingClientRect vs Blitz client rects).
//
// Usage: node parity/run.mjs [name-filter]
// Output: parity/chrome/*.png, parity/blitz/*.png, parity/diff/*.png, parity/report.json, parity/report.md
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { execFileSync } from "node:child_process";
import { chromium } from "playwright-core";

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, "..");
const BLITZ = "C:\\blitz-demo-target\\release\\blitz-demo.exe";
const CHROME = path.join(process.env.LOCALAPPDATA, "ms-playwright", "chromium-1243", "chrome-win64", "chrome.exe");
const VIEW = { width: 1280, height: 900 };
const MAX_HEIGHT = 20000;

const filter = process.argv[2] || "";
const dirs = {
  chrome: path.join(here, "chrome"),
  blitz: path.join(here, "blitz"),
  diff: path.join(here, "diff"),
};
for (const d of Object.values(dirs)) fs.mkdirSync(d, { recursive: true });

// ---------- case discovery ----------
const cases = [];
const zephyr = path.join(here, "site", "bootswatch", "zephyr", "index.html");
if (fs.existsSync(zephyr)) {
  cases.push({ name: "bootswatch-zephyr", suite: "bootswatch-6", html: zephyr });
}
const exBase = path.join(here, "site", "bs6-examples");
for (const d of fs.readdirSync(exBase).sort()) {
  const html = path.join(exBase, d, "index.html");
  if (fs.existsSync(html)) cases.push({ name: `bs6-${d}`, suite: "bootstrap-6", html });
}
const pagesBase = path.join(here, "pages");
if (fs.existsSync(pagesBase)) {
  for (const f of fs.readdirSync(pagesBase).sort()) {
    if (f.endsWith(".html")) {
      cases.push({ name: `core-${f.replace(/\.html$/, "")}`, suite: "html-core", html: path.join(pagesBase, f) });
    }
  }
}
const selected = cases.filter((c) => c.name.includes(filter));
if (selected.length === 0) {
  console.error("no cases matched", filter);
  process.exit(1);
}

// ---------- helpers ----------
const r1 = (n) => Math.round(n * 10) / 10;
const SKIP_TAGS = new Set(["META", "TITLE", "LINK", "STYLE", "SCRIPT", "BASE", "NOSCRIPT", "CAPTION", "THEAD", "TBODY", "TFOOT", "TR", "COLGROUP", "COL"]);

function selOf(el) {
  let s = el.tag;
  if (el.id) s += `#${el.id}`;
  const cls = (el.class || "").split(/\s+/).filter(Boolean).slice(0, 3);
  if (cls.length) s += "." + cls.join(".");
  return s;
}

function compareRects(chrome, blitz) {
  const n = Math.min(chrome.length, blitz.length);
  let tagMismatch = 0;
  const mismatches = [];
  let visible = 0, within1 = 0, within2 = 0, within8 = 0, bad = 0, extraInBlitz = 0;
  const badList = [];
  for (let i = 0; i < n; i++) {
    const c = chrome[i], b = blitz[i];
    if (c.tag !== b.tag) {
      tagMismatch++;
      if (mismatches.length < 6) mismatches.push({ i, chrome: c.tag, blitz: b.tag });
      continue;
    }
    const cVis = c.w > 0.01 || c.h > 0.01;
    const bVis = b.w > 0.01 || b.h > 0.01 || b.has_box === false;
    if (!cVis) {
      if (bVis && (b.w > 0.01 || b.h > 0.01)) extraInBlitz++;
      continue;
    }
    visible++;
    const d = Math.max(Math.abs(c.x - b.x), Math.abs(c.y - b.y), Math.abs(c.w - b.w), Math.abs(c.h - b.h));
    if (d <= 1) within1++;
    if (d <= 2) within2++;
    if (d <= 8) within8++;
    else {
      bad++;
      if (badList.length < 12) {
        badList.push({
          idx: i,
          sel: selOf(c),
          chrome: [r1(c.x), r1(c.y), r1(c.w), r1(c.h)],
          blitz: [r1(b.x), r1(b.y), r1(b.w), r1(b.h)],
          delta: r1(d),
        });
      }
    }
  }
  // biggest offenders regardless of threshold
  const worst = [];
  for (let i = 0; i < n; i++) {
    const c = chrome[i], b = blitz[i];
    if (c.tag !== b.tag) continue;
    if (!(c.w > 0.01 || c.h > 0.01)) continue;
    const d = Math.max(Math.abs(c.x - b.x), Math.abs(c.y - b.y), Math.abs(c.w - b.w), Math.abs(c.h - b.h));
    if (d > 2) worst.push({ idx: i, sel: selOf(c), delta: r1(d), chrome: [r1(c.x), r1(c.y), r1(c.w), r1(c.h)], blitz: [r1(b.x), r1(b.y), r1(b.w), r1(b.h)] });
  }
  worst.sort((a, b) => b.delta - a.delta);

  // Shift-tolerant view: if the whole page is displaced by a constant (dx, dy) — e.g. one element
  // earlier on the page is a few px taller — subtract the median displacement and re-measure.
  // This separates "one root cause + cascade" from genuinely different layouts.
  const dys = [], dxs = [];
  const pairs = [];
  for (let i = 0; i < n; i++) {
    const c = chrome[i], b = blitz[i];
    if (c.tag !== b.tag) continue;
    if (!(c.w > 0.01 || c.h > 0.01)) continue;
    pairs.push([c, b]);
    dxs.push(b.x - c.x);
    dys.push(b.y - c.y);
  }
  // Mode of the displacement (rounded to 0.5 px): the constant shift shared by the largest
  // group of elements. Ties prefer the smaller absolute displacement.
  const mode = (arr) => {
    const counts = new Map();
    for (const v of arr) {
      const k = Math.round(v * 2) / 2;
      counts.set(k, (counts.get(k) || 0) + 1);
    }
    let best = 0, bestN = -1;
    for (const [k, n] of counts) {
      if (n > bestN || (n === bestN && Math.abs(k) < Math.abs(best))) {
        best = k;
        bestN = n;
      }
    }
    return best;
  };
  const shiftX = r1(mode(dxs));
  const shiftY = r1(mode(dys));
  let a2 = 0, a8 = 0, aBad = 0;
  const aWorst = [];
  for (const [c, b] of pairs) {
    const d = Math.max(Math.abs((c.x + shiftX) - b.x), Math.abs((c.y + shiftY) - b.y), Math.abs(c.w - b.w), Math.abs(c.h - b.h));
    if (d <= 2) a2++;
    if (d <= 8) a8++;
    else {
      aBad++;
      if (aWorst.length < 400) aWorst.push({ sel: selOf(c), delta: r1(d), chrome: [r1(c.x), r1(c.y), r1(c.w), r1(c.h)], blitz: [r1(b.x), r1(b.y), r1(b.w), r1(b.h)] });
    }
  }
  aWorst.sort((a, b) => b.delta - a.delta);
  return {
    chrome_count: chrome.length,
    blitz_count: blitz.length,
    tag_mismatch: tagMismatch,
    mismatches,
    visible,
    within1,
    within2,
    within8,
    bad,
    extra_in_blitz: extraInBlitz,
    pct_within2: visible ? r1((100 * within2) / visible) : 100,
    pct_within8: visible ? r1((100 * within8) / visible) : 100,
    shift: [shiftX, shiftY],
    aligned_within2: visible ? r1((100 * a2) / visible) : 100,
    aligned_within8: visible ? r1((100 * a8) / visible) : 100,
    aligned_bad: aBad,
    bad_examples: badList,
    worst: worst.slice(0, 10),
    aligned_worst: aWorst.slice(0, 12),
  };
}

async function chromeCapture(browser, htmlPath, pngPath) {
  const ctx = await browser.newContext({
    viewport: VIEW,
    deviceScaleFactor: 1,
    locale: "en-US",
    colorScheme: "light",
  });
  const page = await ctx.newPage();
  await page.goto(pathToFileURL(htmlPath).href, { waitUntil: "load", timeout: 60000 });
  await page.evaluate(async () => {
    try { await document.fonts.ready; } catch {}
    await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
  });
  const rects = await page.evaluate((skip) => {
    const skipSet = new Set(skip);
    const XHTML = "http://www.w3.org/1999/xhtml";
    return [...document.querySelectorAll("*")]
      .filter((el) => el.namespaceURI === XHTML && !skipSet.has(el.tagName))
      .map((el) => {
        const r = el.getBoundingClientRect();
        return {
          tag: el.tagName.toLowerCase(),
          id: el.id || "",
          class: el.getAttribute("class") || "",
          x: +(r.x + window.scrollX).toFixed(3),
          y: +(r.y + window.scrollY).toFixed(3),
          w: +r.width.toFixed(3),
          h: +r.height.toFixed(3),
        };
      });
  }, [...SKIP_TAGS]);
  // Clip to viewport width and the document's scroll height (Blitz always renders at VIEW.width).
  const metrics = await page.evaluate(() => ({
    w: document.documentElement.scrollWidth,
    h: Math.max(document.documentElement.scrollHeight, document.body ? document.body.scrollHeight : 0),
  }));
  const height = Math.min(Math.max(metrics.h, VIEW.height), MAX_HEIGHT);
  await page.screenshot({
    path: pngPath,
    type: "png",
    fullPage: true,
    clip: { x: 0, y: 0, width: VIEW.width, height },
  });
  await ctx.close();
  fs.writeFileSync(pngPath.replace(/\.png$/, ".rects.json"), JSON.stringify(rects));
  return { rects, docWidth: metrics.w, docHeight: metrics.h, shotHeight: height };
}

function blitzCapture(htmlPath, name) {
  const pngPath = path.join(dirs.blitz, `${name}.png`);
  const rectsPath = path.join(dirs.blitz, `${name}.rects.json`);
  const t0 = Date.now();
  execFileSync(BLITZ, [
    "screenshot", htmlPath,
    "--width", String(VIEW.width), "--height", String(VIEW.height),
    "--scale", "1", "--max-height", String(MAX_HEIGHT), "--out", pngPath,
  ], { encoding: "utf8" });
  const shotMs = Date.now() - t0;
  execFileSync(BLITZ, [
    "rects", htmlPath,
    "--width", String(VIEW.width), "--height", String(VIEW.height), "--out", rectsPath,
  ], { encoding: "utf8" });
  const rects = JSON.parse(fs.readFileSync(rectsPath, "utf8")).elements;
  return { pngPath, rects, shotMs };
}

// ---------- run ----------
const browser = await chromium.launch({
  executablePath: CHROME,
  headless: true,
  args: ["--allow-file-access-from-files", "--hide-scrollbars", "--force-color-profile=srgb"],
});

const results = [];
for (const c of selected) {
  process.stdout.write(`• ${c.name} ... `);
  const chromePng = path.join(dirs.chrome, `${c.name}.png`);
  const diffPng = path.join(dirs.diff, `${c.name}.png`);
  let chromeRes;
  try {
    chromeRes = await chromeCapture(browser, c.html, chromePng);
  } catch (e) {
    console.log(`CHROME ERROR: ${e.message.split("\n")[0]}`);
    results.push({ name: c.name, suite: c.suite, error: "chrome: " + e.message.split("\n")[0] });
    continue;
  }
  let blitzRes;
  try {
    blitzRes = blitzCapture(c.html, c.name);
  } catch (e) {
    console.log(`BLITZ ERROR: ${String(e.message || e).split("\n")[0]}`);
    results.push({ name: c.name, suite: c.suite, error: "blitz: " + String(e.message || e).split("\n")[0] });
    continue;
  }
  let pix;
  try {
    const out = execFileSync(BLITZ, ["diff", chromePng, blitzRes.pngPath, "--out", diffPng, "--json"], { encoding: "utf8" });
    pix = JSON.parse(out.trim().split("\n").pop());
  } catch (e) {
    results.push({ name: c.name, suite: c.suite, error: "diff: " + String(e.message || e).split("\n")[0] });
    continue;
  }
  const layout = compareRects(chromeRes.rects, blitzRes.rects);
  results.push({
    name: c.name,
    suite: c.suite,
    html: path.relative(root, c.html).replace(/\\/g, "/"),
    pixel: pix,
    layout,
    timing: { blitz_ms: blitzRes.shotMs },
    chrome_doc: { w: chromeRes.docWidth, h: chromeRes.docHeight, shot_h: chromeRes.shotHeight },
  });
  console.log(
    `px_gt16=${pix.pct_gt16}% mae=${pix.mae} | rects within2px=${layout.pct_within2}% within8px=${layout.pct_within8}% bad=${layout.bad} | ` +
    `chrome ${pix.a[0]}x${pix.a[1]} blitz ${pix.b[0]}x${pix.b[1]}`
  );
}
await browser.close();

// ---------- report ----------
const reportPath = path.join(here, "report.json");
let merged = results;
if (filter && fs.existsSync(reportPath)) {
  // merge partial run into the existing report
  const old = JSON.parse(fs.readFileSync(reportPath, "utf8"));
  const byName = new Map(old.map((r) => [r.name, r]));
  for (const r of results) byName.set(r.name, r);
  merged = [...byName.values()].sort((a, b) => (a.suite + a.name).localeCompare(b.suite + b.name));
}
fs.writeFileSync(reportPath, JSON.stringify(merged, null, 2));

const fmt = (n, d = 2) => (typeof n === "number" ? n.toFixed(d) : String(n));
let md = "# HTML parity report — Blitz 0.3.0-beta.8 vs Chromium 153\n\n";
md += `Viewport: ${VIEW.width}×${VIEW.height} CSS px, device scale 1, full-page screenshots, scripts stripped, assets local.\n\n`;
md += "- **Pixel diff** (`blitz-demo diff`): pixels whose largest RGB channel delta exceeds 16 (out of 255) / 40; MAE = mean absolute per-channel error over the common region.\n";
md += "- **Layout** (`rects`): every HTML element (SVG internals and table-internal boxes excluded) in document order with a non-empty box in Chromium; delta = max(|Δx|,|Δy|,|Δw|,|Δh|) in CSS px. `rects ≤2px` / `≤8px` = share of visible elements whose rect matches within 2 / 8 px.\n";
md += "- **shift-corrected**: the same matching after subtracting the most common constant page displacement (mode of Δx, Δy). A page that renders correctly but is uniformly pushed down by e.g. 12 px scores low strictly and high when corrected; it does not hide per-element differences. `shift (dx,dy)` is that mode offset.\n";
md += "- `px >16` / `>40`: share of pixels where the largest RGB channel delta exceeds 16 / 40 (out of 255). MAE = mean absolute per-channel error. Text anti-aliasing alone gives roughly 0.3–0.9 % >16 on identical layouts.\n\n";
const suites = [...new Set(merged.map((r) => r.suite))];
for (const suite of suites) {
  const rows = merged.filter((r) => r.suite === suite);
  md += `## ${suite}\n\n`;
  md += "| case | chrome px | blitz px | px >16 | px >40 | MAE | elems C/B | rects ≤2px | ≤8px | bad | shift-corrected ≤2px | ≤8px | shift (dx,dy) |\n";
  md += "|---|---|---|---:|---:|---:|---|---:|---:|---:|---:|---:|---|\n";
  for (const r of rows) {
    if (r.error) {
      md += `| ${r.name} | — | — | — | — | — | — | — | — | — | — | — | ERROR: ${r.error} |\n`;
      continue;
    }
    const l = r.layout;
    const shift = l.shift ? `${l.shift[0]}, ${l.shift[1]}` : "—";
    const al2 = l.aligned_within2 !== undefined ? `${fmt(l.aligned_within2)}%` : "—";
    const al8 = l.aligned_within8 !== undefined ? `${fmt(l.aligned_within8)}%` : "—";
    md += `| ${r.name} | ${r.pixel.a[0]}×${r.pixel.a[1]} | ${r.pixel.b[0]}×${r.pixel.b[1]} | ${fmt(r.pixel.pct_gt16)}% | ${fmt(r.pixel.pct_gt40)}% | ${fmt(r.pixel.mae)} | ${l.chrome_count}/${l.blitz_count} | ${fmt(l.pct_within2)}% | ${fmt(l.pct_within8)}% | ${l.bad} | ${al2} | ${al8} | ${shift} |\n`;
  }
  md += "\n";
}
md += "Per-case heat-maps are in `parity/diff/`, Chromium references in `parity/chrome/`, Blitz renders in `parity/blitz/`, full details (worst rect offenders) in `parity/report.json`.\n";
fs.writeFileSync(path.join(here, "report.md"), md);
console.log(`\nreport: ${path.join(here, "report.md")}`);
