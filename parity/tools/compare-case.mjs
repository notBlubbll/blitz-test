// Inspect layout mismatches for one case: node parity/tools/compare-case.mjs <case-name> [maxRows]
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const parity = path.resolve(here, "..");
const name = process.argv[2];
const maxRows = +(process.argv[3] || 25);
const chrome = JSON.parse(fs.readFileSync(path.join(parity, "chrome", `${name}.rects.json`), "utf8"));
const blitz = JSON.parse(fs.readFileSync(path.join(parity, "blitz", `${name}.rects.json`), "utf8")).elements;

const r1 = (n) => Math.round(n * 10) / 10;
const sel = (e) => {
  let s = e.tag;
  if (e.id) s += `#${e.id}`;
  const cls = (e.class || "").split(/\s+/).filter(Boolean).slice(0, 3);
  if (cls.length) s += "." + cls.join(".");
  return s;
};
console.log(`${name}: chrome elements=${chrome.length}, blitz elements=${blitz.length}`);
let tagMismatch = 0;
for (let i = 0; i < Math.min(chrome.length, blitz.length); i++) {
  if (chrome[i].tag !== blitz[i].tag) {
    tagMismatch++;
    if (tagMismatch <= 5) console.log(`  TAG MISMATCH @${i}: chrome=${sel(chrome[i])} blitz=${sel(blitz[i])}`);
  }
}
console.log(`tag mismatches: ${tagMismatch}`);

const rows = [];
for (let i = 0; i < Math.min(chrome.length, blitz.length); i++) {
  const c = chrome[i], b = blitz[i];
  if (c.tag !== b.tag) continue;
  const cVis = c.w > 0.01 || c.h > 0.01;
  if (!cVis) {
    if (b.w > 0.01 || b.h > 0.01) rows.push({ i, kind: "extra-in-blitz", sel: sel(b), c, b, d: Math.max(b.w, b.h) });
    continue;
  }
  const d = Math.max(Math.abs(c.x - b.x), Math.abs(c.y - b.y), Math.abs(c.w - b.w), Math.abs(c.h - b.h));
  if (d > 2) rows.push({ i, kind: "delta", sel: sel(c), c, b, d });
}
console.log(`visible-in-chrome elements with delta > 2px: ${rows.length}`);
console.log("\nFirst by document order:");
for (const r of rows.slice(0, maxRows)) {
  console.log(
    `  #${r.i} ${r.kind} d=${r1(r.d)} ${r.sel}\n      chrome [${r1(r.c.x)},${r1(r.c.y)},${r1(r.c.w)},${r1(r.c.h)}]  blitz [${r1(r.b.x)},${r1(r.b.y)},${r1(r.b.w)},${r1(r.b.h)}]`
  );
}
const worst = [...rows].sort((a, b) => b.d - a.d).slice(0, 10);
console.log("\nWorst 10:");
for (const r of worst) {
  console.log(
    `  #${r.i} ${r.kind} d=${r1(r.d)} ${r.sel}  chrome [${r1(r.c.x)},${r1(r.c.y)},${r1(r.c.w)},${r1(r.c.h)}]  blitz [${r1(r.b.x)},${r1(r.b.y)},${r1(r.b.w)},${r1(r.b.h)}]`
  );
}
