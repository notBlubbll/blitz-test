// Localize the downloaded Bootstrap 6 examples + Bootswatch Zephyr page for offline parity tests.
// - strips every <script> (Blitz has no JS engine; the browser reference must see the same static DOM)
// - drops favicon/manifest links and external analytics
// - rewrites root-relative /docs/6.0/... asset URLs to the local parity/site/bs6-docs copy
// Usage: node parity/tools/localize.mjs
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const site = path.resolve(here, "..", "site");

function stripScripts(html) {
  return html
    .replace(/<script\b[^>]*>[\s\S]*?<\/script>\s*/gi, "")
    .replace(/<link\b[^>]*rel="(?:icon|shortcut icon|apple-touch-icon|manifest|mask-icon)"[^>]*>\s*/gi, "");
}

function localizeHtml(html) {
  return stripScripts(html)
    .replace(/="\/docs\/6\.0\//g, '="../../bs6-docs/')
    .replace(/href="\/"/g, 'href="#"')
    .replace(/src="bootstrap-docs\.png"/g, 'src="../../bs6-docs/examples/heroes/bootstrap-docs.png"');
}

// --- Bootstrap 6 examples ---
const exBase = path.join(site, "bs6-examples");
let exCount = 0;
for (const name of fs.readdirSync(exBase)) {
  const dir = path.join(exBase, name);
  if (!fs.statSync(dir).isDirectory()) continue;
  const index = path.join(dir, "index.html");
  const remote = path.join(dir, "remote.html");
  if (!fs.existsSync(index)) continue;
  // keep an untouched copy of the downloaded page
  if (!fs.existsSync(remote)) fs.copyFileSync(index, remote);
  const before = fs.readFileSync(remote, "utf8");
  const after = localizeHtml(before);
  fs.writeFileSync(index, after);
  exCount++;
}
console.log(`localized ${exCount} Bootstrap 6 example pages`);

// --- Bootswatch Zephyr ---
const zephyr = path.join(site, "bootswatch", "zephyr", "index.html");
if (fs.existsSync(zephyr)) {
  const remote = path.join(site, "bootswatch", "zephyr", "remote.html");
  if (!fs.existsSync(remote)) fs.copyFileSync(zephyr, remote);
  const before = fs.readFileSync(remote, "utf8");
  const after = localizeHtml(before);
  fs.writeFileSync(zephyr, after);
  console.log("localized Bootswatch Zephyr page");
}
