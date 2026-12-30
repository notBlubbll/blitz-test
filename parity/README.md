# HTML parity tests — Blitz 0.3.0-beta.8 (patched) vs Chromium 153

Everything here compares Blitz's rendering of real-world HTML/CSS against Chromium on the same
self-contained pages. Blitz renders through `blitz-demo` (headless Vello CPU, using the locally
patched crates in [`../vendor`](../vendor/README.md)); Chromium is the reference (Playwright
`chromium-1243`, headless, full-page screenshot).

## Test subjects

| suite | pages | what |
| --- | --- | --- |
| `bootswatch-6` | 1 | The full [Bootswatch Zephyr](https://bootswatch.com/zephyr/) demo site, saved offline (Bootswatch 6 / Bootstrap 6 CSS + Inter font + Bootstrap Icons font + Prism theme + site CSS). Scripts stripped; `zephyr/remote.html` is the untouched original download. |
| `bootstrap-6` | 20 | Official Bootstrap 6 examples (getbootstrap.com/docs/6.0/examples): album, blog, breadcrumbs, buttons, carousel, checkout, cover, dashboard, dialogs, features, footers, headers, heroes, jumbotrons, list-groups, menus, pricing, product, sidebars, sign-in. Localized offline (`bs6-docs/` holds the shared Bootstrap 6 docs CSS + example CSS + assets); scripts and favicons stripped. |
| `html-core` | 12 | Hand-written focused tests in `pages/`: `flex`, `grid`, `tables`, `text`, `box`, `position`, `forms`, `selectors`, `units`, `svg`, `container`, `colors`. |

Render conditions: viewport **1280×900** CSS px, device scale 1, full-page screenshot (clipped to
1280 wide and document scroll height, capped at 20000 px). Fonts: Segoe UI / Consolas (system) for
the BS6 + core pages; Inter (local WOFF2) for Zephyr. No JS runs.

## Running

```powershell
# prerequisites: release build of blitz-demo at C:\blitz-demo-target\release\blitz-demo.exe,
# Chromium 1243 in %LOCALAPPDATA%\ms-playwright, playwright-core installed here (npm install)
node parity/run.mjs                 # all cases (~75 s)
node parity/run.mjs core-           # only core pages
node parity/run.mjs bootswatch      # only Zephyr (merged into report.json)
node parity/tools/compare-case.mjs core-tables 20   # inspect one case's rect mismatches
node parity/tools/localize.mjs      # re-strip scripts/rewrite paths from remote.html copies
```

Outputs: `chrome/<case>.png` (+ `.rects.json` from `getBoundingClientRect`), `blitz/<case>.png`
(+ `.rects.json` from `blitz-demo rects`), `diff/<case>.png` heat-maps (dimmed Chromium + red
where pixels differ, blue where one image is taller), `report.md` (tables), `report.json` (full
per-case data incl. worst rect offenders).

## Metrics

- **Pixel diff** (`blitz-demo diff`): share of pixels whose largest RGB channel delta is >16
  (visibly different) or >40 (grossly different), and MAE over the common region. Identical
  layouts with only text anti-aliasing differences score ≈ 0.3–0.9 % >16.
- **Layout** (`rects`): all HTML elements in document order (SVG internals and table-internal
  boxes excluded), delta = max(|Δx|,|Δy|,|Δw|,|Δh|) in CSS px vs Chromium's
  `getBoundingClientRect`. Reported: share within 2 px / 8 px, and the count beyond 8 px ("bad").
  `shift-corrected` subtracts the most common (mode) constant page displacement (e.g. one 12 px
  taller line box early on) so a uniform shift doesn't mask an otherwise matching layout.

## Results after the local fixes (before → after)

Patches: `@container` support (`vendor/stylo` parser gate + `vendor/blitz-dom` container size /
restyle pass), `:has()` pref, `floats` feature, SVG `var()`/colour-function/sprite fixes. See
[`../vendor/README.md`](../vendor/README.md).

| case | px >16 before → after | MAE after | rects ≤2px before → after | note |
| --- | --- | ---: | --- | --- |
| core-flex | 0.67 → 0.67 % | 0.27 | 100 → 100 % | |
| core-grid | 0.58 → 0.58 % | 0.21 | 100 → 100 % | |
| core-container | 27.13 → **2.85 %** | 0.82 | 19.4 → **100 %** | `@container` fixed |
| core-position | 5.23 → **1.73 %** | 0.76 | 51.2 → **93.0 %** | `float:right` fixed by `floats` feature |
| core-svg | 3.60 → **2.46 %** | 0.99 | 100 → 100 % | var fill / text / doc-sprites fixed; data-URI SVG bg sizing left |
| bs6-breadcrumbs | 0.30 → 0.29 % | 0.50 | 100 → 100 % | |
| bs6-buttons | 0.53 → 0.53 % | 0.71 | 95.7 → 95.7 % | |
| bs6-dialogs | 1.39 → 1.42 % | 0.94 | 97.0 → 97.0 % | |
| bs6-sign-in | 1.83 → **0.42 %** | 0.31 | 28.6 → **100 %** | `:has()` fixed |
| bs6-list-groups | 1.53 → 1.53 % | 1.02 | 93.2 → 93.2 % | |
| bs6-carousel | 17.91 → **1.39 %** | 1.24 | 76.5 → **92.2 %** | SVG `light-dark/color-mix/oklch` fills fixed; same height 3186 |
| bs6-album | 4.40 → **4.25 %** | 3.18 | 91.2 → **97.4 %** | sprites, responsive grid |
| bs6-checkout | 4.72 → **2.36 %** | 1.64 | 50.8 → **87.9 %** | `md:/lg:` grid; same height 1258 |
| bs6-cover | 2.62 → **1.27 %** | 0.99 | 39.1 → **91.3 %** | `md:float-*`, grid |
| bs6-heroes | 4.15 → **3.60 %** | 1.91 | 82.3 → **98.7 %** | |
| bs6-product | 1.36 → 1.35 % | 0.71 | 70.7 → **85.0 %** | |
| bs6-features | 17.32 → 17.53 % | 15.64 | 12.2 → 12.2 % (**82.3 %** shift-corrected) | icons now render; residual uniform +12 px line-box shift |
| bs6-dashboard | 5.69 → 5.72 % | 6.16 | 29.8 → 29.8 % | table rows 1–2 px taller each (drift +18 px) |
| bs6-pricing | 4.09 → 4.09 % | 2.96 | 42.1 → 42.1 % | table drift + some text widths |
| bs6-blog | 5.82 → 5.83 % | 5.18 | 62.8 → 62.8 % (93.1 % ≤8px) | |
| bs6-menus | 1.70 → 1.70 % | 1.63 | 10.2 → 10.2 % | small flex/text-width diffs (≤23 px) |
| **bootswatch-zephyr** | **15.67 → 9.79 %** | **9.12** | **28.7 → 39.5 %** | height 11371 → 10883 vs 10901 in Chromium |
| core-tables | 8.11 → 8.11 % | 5.22 | 2.6 → 2.6 % | auto table column widths differ |
| core-forms | 6.11 → 6.11 % | 5.79 | 2.8 → 2.8 % | UA form control sizes/glyphs |
| core-selectors | 4.44 → 3.65 % | 3.27 | 31.8 → 31.8 % | inline padding + default input width |
| core-text | 4.71 → 4.71 % | 2.09 | 41.7 → 41.7 % | inline padding/border, line box heights |
| core-box / colors / units | 2.51 / 0.85 / 2.11 % | 1.6 / 0.6 / 1.26 | 88.2 / 76.2 / 83.7 % | inline padding (`colors`), `clamp(vw)` font |

Full tables per suite: [`report.md`](report.md).

## What was fixed locally (and why)

1. **`:has()`** — Stylo's selector parser gates `:has` behind
   `crate::pref!("layout.css.has-selector.enabled")`, false by default in the static prefs Blitz
   ships. Enabling the pref in `src/main.rs` is enough: `bs6-sign-in` goes 28.6 % → 100 % rects.
2. **Floats** — the `floats` cargo feature of `blitz-dom` (`taffy/float_layout` +
   `stylo_taffy/floats`) was not enabled; a `float:right` after a `float:left` previously moved to
   the next line on the left. Enabled → `core-position` 51.2 % → 93 %.
3. **`@container`** — three layers were missing:
   - Stylo's Servo build only recognises the `@container` at-rule under `cfg!(feature = "gecko")`
     (`stylesheets/rule_parser.rs`), so the rule was silently dropped; patched to always accept it.
   - `blitz-dom`'s `Element::query_container_size` was a FIXME stub; now returns the container's
     content-box size from the previous layout pass.
   - Nothing restyled when container sizes changed; `check_container_query_sizes()` now compares
     container sizes after every layout and marks the tree for restyle (+ requests redraw) so the
     next pass evaluates `@container` rules and `cq*` units with the real size.
   Result: `core-container` 27 % → 2.85 % pixels, 100 % rects; Bootstrap 6 `md:/lg:` responsive
   grid/float/navbar rules now apply (cover 39 % → 91 %, checkout 51 % → 88 %, heroes 82 % → 99 %,
   album 91 % → 97 %, product 71 % → 85 %).
4. **SVG `var()` fills** — usvg has no CSS engine; `fill="var(--brand)"` or Bootstrap 6's
   `fill="var(--bs-secondary-bg)"` (defined via `light-dark(color-mix(in oklch, …))`) stayed
   unresolved. The SVG serializer now substitutes computed custom properties from the element's
   computed style and evaluates `light-dark()` / `color-mix(srgb|srgb-linear|oklch|oklab)` /
   `oklch()` to `rgb()` (`vendor/blitz-dom/src/node/svg_colors.rs`). `bs6-carousel` placeholders
   go from solid black to the correct light gray: 17.9 % → 1.39 % pixels (MAE 38.6 → 1.24).
5. **SVG document sprites** — `<use href="#symbol">` referencing a `<symbol>` in another `<svg>`
   element (the Bootstrap-docs sprite pattern) rendered nothing because usvg only parsed the
   inline `<svg>` subtree. `inline_external_svg_refs()` now resolves referenced ids elsewhere in
   the document, serializes them and injects them into the `<svg>`'s `<defs>` (nested refs
   handled). The `features` page icons and the doc-example icons/badges render.
6. **SVG `<text>`** — already implemented (Parley-backed `SvgFontResolver`) and now works in the
   tests once the placeholder fills resolve (`500x500` labels, `SVG text 123`).

## Gaps that remain

1. **Inline line-box baseline for inline-flex** — a block whose last child is an inline-flex
   anchor with an SVG gets +6/+12 px extra height in Blitz (`core` probe: `<div><a
   style="display:inline-flex">text<svg/></a></div>` is 24 px in Chromium, 30–36 px in Blitz
   depending on context). This is the single uniform +12 px shift on `bs6-features` (12.2 % rects
   strict, 82.3 % shift-corrected; pixel diff 17.5 % is dominated by that shift) and contributes
   to Zephyr's remaining drift.
2. **Inline box model** — horizontal padding/border on inline (non-replaced) elements is not
   counted in the inline box width (`<kbd>Ctrl</kbd>` 26.4 vs 38.4 px, `core-text`/`core-selectors`
   /`core-colors`); `position: relative` offsets on inline spans are not applied to their box;
   `vertical-align: super/sub` heights differ. This produces most of the remaining `core-text`
   (4.7 % px / 41.7 % rects) and `core-colors` / `core-selectors` diffs.
3. **Typography metrics** — inline rect height reports line-height (24 px) vs Chromium's font box
   (21 px); `font-size: clamp(12px, 2vw, 22px)` resolves differently (`core-units` 2.1 % px);
   text advance widths differ by a few px in some fonts/weights (menus, pricing, blog).
4. **Table layout** — auto table layout picks different column widths (`core-tables` 2.6 % rects)
   and BS6 table cells are ~1–2 px taller per row, accumulating +18 px on `bs6-dashboard` (rects
   29.8 %, pixels 5.7 %) and part of Zephyr's −18 px height difference.
5. **Native form control UA** — default input 306 vs 177 px wide, checkbox 14 vs 13 px, button
   box 119.5×33 vs 112.4×29 (`core-forms` 6.1 % px / 2.8 % rects).
6. **CSS background SVG images** — `data:` URI SVG `background-image` sizing/tiling is still off
   (`core-svg` remaining 2.46 %): `background-repeat` tiling shows a single tile and
   `background-size: contain` viewBox scaling differs.
7. **SVG icon colour via CSS** — `fill: currentColor` from CSS on the outer `<svg class="bi">`
   isn't serialized into the SVG source, so sprite icons use their default fill (black) instead
   of the CSS colour (white in `.theme-contrast` icons); a serializer pass to emit computed
   `fill`/`stroke` would close this.
8. **Zephyr full page (9.79 % px, 39.5 % rects)** — the remaining diff is a mix of the above
   (inline line boxes, text metrics, table drift, data-URI SVG backgrounds, CSS-filled icons,
   flex size hints), no longer the responsive system: navbars now expand, grids and floats apply.

## Zephyr demo artifacts

- `../output/bootswatch-zephyr.png` — Blitz full-page render (1280×10883)
- `../output/bootswatch-zephyr-chromium.png` — Chromium reference (1280×10901)
- `../output/bootswatch-zephyr-diff.png` — heat-map (red = pixel differs)
- `../output/bootswatch-zephyr-hero.png` — Blitz 2× top crop (2560×1800)
- `../output/bootswatch-zephyr-window.png` — native window (`blitz-demo window …/zephyr/index.html`)
