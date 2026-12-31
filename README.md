# blitz-demo — HTML/CSS in pure Rust, no Chromium

A working demo of [Blitz](https://github.com/DioxusLabs/blitz) `0.3.0-beta.8`: real HTML + CSS
parsed, styled, laid out and painted in-process by Rust crates. No Chromium, no system WebView,
no JavaScript engine. It ships with an offline local-file resource loader, the **Bootswatch
Zephyr** (Bootstrap 6) site as a full-site demo, a **33-page HTML parity test suite** against
Chromium 153, and **local patches to Blitz/Stylo** (`vendor/`, enabled via `[patch.crates-io]`)
that add `@container` queries, `:has()`, float layout, and fix SVG `var()`/`light-dark()`/
`color-mix()`/`oklch()` fills, SVG text and document-level `<symbol>` sprites.

| Stage | Crate (version) | Role |
| --- | --- | --- |
| Parse | `html5ever 0.40` / `blitz-html` | HTML → Blitz DOM |
| Style | `Stylo 0.26` (Firefox's CSS engine) via `blitz-dom` | cascade, selectors, variables |
| Layout | `Taffy 0.17` | flexbox, grid, block/table layout |
| Text | `Parley 0.14` + system fonts / WOFF2 | shaping, line layout |
| Paint | `blitz-paint` + `AnyRender 0.16` + `Vello 0.12` / `Vello CPU 0.20` | scene → pixels |

## Run it

```powershell
# 1) Headless HTML -> PNG (CPU rasterizer, no window, no GPU)
C:\blitz-demo-target\release\blitz-demo.exe screenshot
#    -> output\demo.png   (2200x2461, ~0.4 s)

# 2) The same HTML in a native winit window, GPU-painted by Vello/wgpu
C:\blitz-demo-target\release\blitz-demo.exe window

# 3) Interactive: Rust host patches the DOM on click
C:\blitz-demo-target\release\blitz-demo.exe live

# 4) The full Bootswatch Zephyr site (offline copy, loads its own CSS/fonts/icons)
C:\blitz-demo-target\release\blitz-demo.exe screenshot parity\site\bootswatch\zephyr\index.html `
    --width 1280 --height 900 --scale 1 --max-height 14000 --out output\bootswatch-zephyr.png
C:\blitz-demo-target\release\blitz-demo.exe window parity\site\bootswatch\zephyr\index.html

# 5) Tooling for parity tests
blitz-demo.exe rects [html] [--width N] [--height N] [--out rects.json]   # element bounding rects
blitz-demo.exe diff <reference.png> <test.png> [--out heatmap.png] [--json]  # pixel diff metrics

# 6) HTML parity tests (Chromium reference vs Blitz): 33 pages, ~75 s
node parity\run.mjs            # all suites; output in parity\report.md / report.json / diff\
node parity\run.mjs core-      # only the 12 hand-written core HTML tests
```

or via cargo (target dir is redirected to `C:\blitz-demo-target` in `.cargo/config.toml`):

```powershell
cargo run --release -- screenshot [html] [--width N] [--height N] [--max-height N] [--scale S] [--out out.png]
cargo run --release -- window     [html]
cargo run --release -- live       [html]
cargo run --release -- rects      [html] [--width N] [--height N] [--out rects.json]
cargo run --release -- diff       <reference.png> <test.png> [--out heatmap.png] [--json]
cargo test --release               # 2 headless integration tests of the live host loop
```

Defaults: `screenshot` renders `assets/demo.html` → `output/demo.png` (1100 CSS px wide, min 800
tall, max 3000, scale 2.0); an explicit html-file without `--out` writes `.\output\<stem>.png`.
`window` uses `assets/demo.html`; `live` uses `assets/counter.html`.

## Offline sub-resources (`src/net.rs`)

`LocalNetProvider` implements `blitz_traits::net::NetProvider` without reqwest/tokio:
`file://` URLs are read from disk and `data:` URIs decoded with the `data-url` crate, completing
synchronously inside `fetch` (which Blitz supports). Wired into `screenshot`, `rects`, `window`
and `live`, it makes linked stylesheets, `@import` (Inter font in Zephyr), `@font-face` WOFF2
(Bootstrap Icons), `<img>` and CSS `background-image` data URIs work from local files — so
arbitrary saved web pages render offline.

## Full site demo: Bootswatch Zephyr (Bootswatch 6 / Bootstrap 6)

`parity/site/bootswatch/zephyr/index.html` is the complete [Bootswatch Zephyr](https://bootswatch.com/zephyr/)
preview page (94 KB HTML, 1700+ lines: fixed top navbar, drawer, 3 navbars, button gallery,
typography, tables, forms, comboboxes/datepickers/OTP/password strength, navs/tabs/pills/breadcrumbs/
pagination/stepper, alerts, badges, chips, avatars, progress, list groups, cards with inline SVG
placeholders, accordions, dialogs, drawers, popovers, tooltips, toasts, footer) with all assets
localized: `6/zephyr/bootstrap.css` (Bootswatch 6 build of Bootstrap 6 alpha), `inter.css` + 7
WOFF2 files, Bootstrap Icons CSS + WOFF/WOFF2, Prism theme, `custom.min.css`, `splash.svg`.
Scripts are stripped in the saved copy (Blitz has no JS engine); `remote.html` is the untouched
original download.

Blitz renders the whole page headlessly in ~0.9 s (1280×11371 px, PNG ~1.1 MB):

| File in `output/` | What |
| --- | --- |
| `bootswatch-zephyr.png` | Blitz full-page render (1280×11371) |
| `bootswatch-zephyr-chromium.png` | Chromium 153 reference of the same static page (1280×10901) |
| `bootswatch-zephyr-diff.png` | pixel heat-map (dimmed reference + red where Blitz differs) |
| `bootswatch-zephyr-hero.png` | 2× top crop (2560×1800) |
| `bootswatch-zephyr-window.png` | capture of the native `window` mode showing the page |

Parity vs Chromium on Zephyr with the local patches: **9.79 % pixels differ (delta > 16), MAE
9.1, 39.5 % of elements within 2 px** (was 15.67 % / 14.3 / 28.7 % before the patches); the page
is 1280×10883 vs 1280×10901 in Chromium (was +470 px). Navbars now expand, `md:`/`lg:` grids and
floats apply, `:has()`-driven form rows and `var()`-filled SVG placeholders render correctly.
Remaining differences are inline line-box metrics, text advance widths, table row heights and
data-URI SVG backgrounds. Details: [`parity/README.md`](parity/README.md),
[`vendor/README.md`](vendor/README.md).

## HTML parity tests (`parity/`)

`parity/run.mjs` renders every page in headless Chromium (Playwright `chromium-1243`, full-page
screenshot, 1280×900 viewport @1x) and in Blitz (`blitz-demo screenshot` + `blitz-demo rects`),
then compares pixels (`blitz-demo diff`) and per-element layout rects (`getBoundingClientRect` vs
Blitz client rects). 33 cases in three suites:

- **`bootswatch-6`** (1): the full Zephyr site above.
- **`bootstrap-6`** (20): official Bootstrap 6 examples from getbootstrap.com/docs/6.0/examples —
  album, blog, breadcrumbs, buttons, carousel, checkout, cover, dashboard, dialogs, features,
  footers, headers, heroes, jumbotrons, list-groups, menus, pricing, product, sidebars, sign-in
  (localized offline in `parity/site/bs6-examples/` + shared `bs6-docs/`).
- **`html-core`** (12): hand-written focused tests in `parity/pages/` — `flex`, `grid`, `tables`,
  `text`, `box`, `position`, `forms`, `selectors`, `units`, `svg`, `container`, `colors`.

Results are in [`parity/report.md`](parity/report.md) (tables) and `parity/report.json` (full
data incl. worst offenders); heat-maps in `parity/diff/<case>.png`, references in `parity/chrome/`,
Blitz renders in `parity/blitz/`.

| Highlights | result |
| --- | --- |
| Flexbox, CSS Grid, aspect-ratio, calc/min/max/clamp widths, vw/vh/vmin, transforms, gradients, shadows, borders, radius, opacity, `@layer`, `@supports`, `oklch()`, `color-mix()`, `light-dark()`, `:is()/:where()/:not()/:nth-child()`, attribute selectors, `::before/::after`, inline SVG shapes/paths/gradients/viewBox/`<use>` (same-SVG and document sprites), SVG `<text>`, SVG `var()` fills | match Chromium (flex, grid, container, sign-in, breadcrumbs 100 % of rects within 2 px; buttons 95.7 % within 2 px / 100 % within 8 px; colour swatches pixel-exact) |
| Bootstrap 6 pages after fixes | heroes 98.7 %, album 97.4 %, dialogs 97 %, buttons 95.7 %, list-groups 93.2 %, carousel 92.2 % (1.4 % px), cover 91.3 %, checkout 87.9 %, product 85.0 %, jumbotrons 91.4 % rects within 2 px |
| **Fixed by the local patches** | `@container` (was ignored → core-container 27 % → 2.85 % px, 100 % rects; BS6 responsive prefixes apply), `:has()` (sign-in 28.6 % → 100 %), `floats` feature (`float:right`; core-position 51 % → 93 %, 5.2 % → 1.7 % px), SVG `light-dark()/color-mix()/oklch()` fills + text + doc sprites (carousel 17.9 % → 1.39 % px, MAE 38.6 → 1.24) |
| Still open | inline line-box baseline for inline-flex (+12 px shift on bs6-features: 12.2 % strict / 82.3 % shift-corrected), inline padding/border width & inline relative offsets, typography metrics, table column widths & row heights (dashboard 29.8 % rects), UA form control sizes (core-forms 2.8 %), data-URI SVG background sizing (core-svg 2.46 % px), CSS `fill: currentColor` on SVG icons |
| Zephyr after fixes | 15.67 % → **9.79 %** pixels >16, MAE 14.3 → 9.12, rects 28.7 % → **39.5 %**, height 11371 → 10883 (Chromium 10901) |

## What is in `output/` (demo proofs)

| File | Proof |
| --- | --- |
| `demo.png` | 2200×2461 headless render of `assets/demo.html`: flex hero, 5-col grid, 2-col grid, gradients, box-shadow, border-radius, inline SVG, system fonts |
| `counter-light.png` / `counter-dark.png` | `assets/counter.html` in both themes (CSS variables swapped by `body.theme-light` / `.theme-dark`) |
| `window-mode.png` | the native `window` mode (Vello/wgpu) captured with `PrintWindow` |
| `bootswatch-zephyr*.png` | the full Bootswatch Zephyr site: Blitz render, Chromium reference, diff, 2× hero, native window capture |

## Mode 1 — headless screenshot (`src/headless.rs`)

```rust
let mut document = HtmlDocument::from_markup(html, DocumentConfig {
    base_url,
    net_provider: Some(Arc::new(LocalNetProvider)),   // file:// + data:
    viewport: Some(Viewport::new(phys_width, phys_height, scale as f32, ColorScheme::Light)),
    ..Default::default()
});
// resolve repeatedly until the document height is stable (≥5, ≤16 passes)
let computed_height = document.root_element().final_layout().size.height; // CSS px
let buffer = render_to_buffer::<VelloCpuImageRenderer, _>(
    |scene| {
        scene.fill(Fill::NonZero, Default::default(), Color::WHITE, /* ... */);
        paint_scene(scene, &mut document, 1.0, render_width, render_height, 0, 0);
    },
    render_width,
    render_height,
);
write_png(File::create(out)?, &buffer, render_width, render_height)?;
```

Measured (8 logical cores): `demo.html` (11 KB HTML) → parse 10 ms, style+layout 61 ms, Vello CPU
raster 44 ms, PNG encode 280 ms at 2200×2461. Zephyr (94 KB HTML + 545 KB CSS + 7 fonts) →
settle 250 ms, raster 100 ms, encode 550 ms at 1280×11371.

## Mode 2 — native window (`src/window.rs`)

Same `HtmlDocument` + `LocalNetProvider`, wrapped in
`blitz_shell::WindowConfig::with_attributes(doc, VelloWindowRenderer::new(), WindowAttributes…)`
and driven by `BlitzApplication` + `create_default_event_loop()`. `blitz-shell` handles scrolling,
hover, focus and resizing. GPU: Vello via wgpu.

## Mode 3 — interactive host loop (`src/live.rs`)

`assets/counter.html` loads into `HostDocument { inner: HtmlDocument, host: HostState }`.
`HostDocument` implements `blitz_dom::Document` and overrides `handle_ui_event` / `poll` to run
Blitz's `EventDriver` with our `HostEventHandler`:

```
click → EventDriver → HostEventHandler (finds nearest [data-action]) → HostState::dispatch
      → DocumentMutator: set_node_text / set_style_property / set_attribute
      → Blitz restyles + re-lays out + repaints (mutator Drop requests a redraw)
```

Buttons: `- 1`, `+ 1`, `Reset`, `Toggle theme` (`data-action="dec|inc|reset|theme"`).
Host state: `count: i64`, `dark: bool`. Each click patches 5 things:

- `#count` text node → the count
- `#progress-label` text node → `N% of goal` / `Goal reached!`
- `#status` text node → `host handled '<action>' -> count=N | patched: ...`
- `#bar` inline `width` style property → `pct%` (bar is 0–100% for counts 0–10)
- `body#page` class attribute → `theme-light` / `theme-dark` (swaps CSS variables, restyles all)

No script runs anywhere — the logic is Rust, calling the same DOM mutation API a Blazor renderer
would drive over FFI.

`cargo test --release` runs two headless tests that feed synthetic mouse clicks
(`ViewInputState::pointer_button` → `PointerDown`/`PointerUp` at `get_client_bounding_rect`
centres) through the real `handle_ui_event` path and assert on host state, text nodes, the bar's
computed layout width (30% of its track after 3 clicks), status text, and the body class toggle;
clicking empty margin is ignored.

## Dioxus demos (`dioxus-demos/`): dioxus-native + dioxus-web

A second, independent app built on Dioxus 0.7.10: one codebase rendering on **dioxus-native 0.7.10**
(the native Blitz 0.2 + Vello desktop renderer, winit window) and on **dioxus-web** (wasm32 in the
browser). UI uses 17 styled components pulled from the [dioxuslabs.com/components](https://dioxuslabs.com/components)
registry with `dx components add` (button, badge, card, checkbox, input, label, slider, switch,
progress, accordion, tabs, dialog, dropdown_menu, tooltip, separator, toggle_group, avatar —
built on `dioxus-primitives`).

- Three demos: **Counter** (signals/memos + slider/progress), **Todo list** (controlled input,
  keyed list, checkbox toggles, filters), **Components** (gallery of all 17 components with
  working dialog/tabs/switch/accordion/dropdown/tooltip).
- Build with `dx` (0.7.12): `dx build --platform desktop --renderer native` (~50 MB exe under the
  target dir's `dx/.../debug/windows/app/`) and `dx build --platform web` (static site with a
  4.7 MB wasm module). Verified with screenshots in `dioxus-demos/screenshots/` (native window
  captures + Playwright on the wasm build, including add/toggle/filter/dialog/tab/switch
  interactions). Details, commands and notes: [`dioxus-demos/README.md`](dioxus-demos/README.md).

## Layout

```
Cargo.toml            lean deps: blitz-{dom,html,paint,shell,traits}, anyrender{,_vello,_vello_cpu}, peniko, png, data-url, winit, url, anyhow
.cargo/config.toml    target-dir = C:\blitz-demo-target
src/main.rs           CLI (screenshot | window | live | rects | diff)
src/headless.rs       HTML -> PNG (Vello CPU) + shared load_document()
src/window.rs         static HTML in a winit/Vello window
src/live.rs           HostDocument + HostEventHandler + HostState + tests
src/net.rs            LocalNetProvider: offline file:// + data: URI loader for Blitz
src/rects.rs          element bounding-rect JSON dump (layout parity)
src/diff.rs           PNG pixel diff (MAE, >8/>16/>40, heat-map)
assets/               demo.html, counter.html
output/               generated PNG proofs (demo, counter, Zephyr)
parity/               HTML parity harness: run.mjs, pages/, site/, tools/, report.md, README.md
parity/vendor/        bootstrap-6.0.0-alpha.2 npm package (bootstrap.css/.min.css)
vendor/stylo/         patched stylo 0.26.0 (parse @container in the Servo build)
vendor/blitz-dom/     patched blitz-dom 0.3.0-beta.8 (container queries, SVG var()/colour functions/sprites)
vendor/README.md      what each patch changes and its limits
```

## Measured / build facts

- Release binary: **27.03 MB**, stripped, `opt-level = 2`, `debug = false`; **431 packages** in
  `Cargo.lock` (vendor patches are path dependencies, no new crates); first build **11m 07s** on
  8 logical cores, ~1.6 GB target dir. Rebuilding after patching vendored stylo takes ~6 min
  (Stylo + stylo_taffy + blitz-dom + blitz-paint/shell/html/demo); patching only blitz-dom ~1 min.
- `screenshot`/`rects` are CPU-only and work headless; `window` and `live` use the GTX 1080 through
  wgpu/Vello and need an interactive desktop session.
- No network is needed at runtime: the Blitz `net` feature (reqwest/tokio/openssl) is omitted;
  pages are loaded with the offline `LocalNetProvider`.
- Parity suite: 33 pages render in both engines in ~75 s (`node parity/run.mjs`); Chromium comes
  from `%LOCALAPPDATA%\ms-playwright\chromium-1243`, driven by `playwright-core@1.66.1`.

## Gotchas found while building this

- **`blitz` facade 0.3.0-beta.8 is broken without `net`**: `blitz-0.3.0-beta.8/src/lib.rs:153`
  references `event_loop` out of scope when the `net` feature is off, and its default features do
  **not** enable `blitz-dom`'s default features (`svg`, `system-fonts`, `woff`, `file-input`,
  `custom-widget`). This demo therefore depends on the `blitz-*` crates directly and enables
  `blitz-dom = { features = ["svg","woff","system-fonts","file-input","custom-widget","text-transform-icu"] }`.
- **Fractional scale**: `Viewport::new(physical_w, physical_h, scale, ..)` takes physical pixels;
  compute `round(logical * scale)` (the upstream example's `width * scale as u32` truncates 1.5
  to 1 and lays out against the wrong CSS viewport).
- **`local_name!` is atom-only**: `data-action` isn't a known atom; use
  `LocalName::from("data-action")`.
- **`set_style_property` updates the inline declaration block, not the raw `style` attribute
  string**; verify through computed layout (`node.final_layout().size`), not `attr("style")`.
- **`B:` on this machine is an rclone/WebDAV FUSE mount** — build scripts cannot execute from it
  (`Access is denied`, os error 5), so the target dir lives on `C:`.
- **Blitz 0.3.0-beta.8 parity gaps** (measured by `parity/`): `@container` at-rules are parsed
  only in Gecko builds, `query_container_size` is a stub, and nothing restyles on container size
  changes; `:has()` is gated by the `layout.css.has-selector.enabled` static pref; the `floats`
  cargo feature must be enabled explicitly; usvg has no CSS engine so SVG `var()` fills need
  evaluating (including `light-dark()/color-mix()/oklch()`) and document-level `<symbol>` sprites
  need inlining before parsing. All of these are patched in `vendor/`; see `vendor/README.md`.
  Still open: inline line-box baseline for inline-flex, inline horizontal padding/border width,
  inline relative offsets, typography metrics, table auto layout/row heights, native form-control
  sizes, data-URI SVG background sizing, CSS `fill: currentColor` on SVG icons. See
  [`parity/README.md`](parity/README.md).
