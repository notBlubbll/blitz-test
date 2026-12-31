# dioxus-demos — Dioxus 0.7 on dioxus-native (desktop) and dioxus-web (browser)

One Dioxus 0.7.10 app that runs on two renderers:

- **native** — [dioxus-native 0.7.10](https://docs.rs/dioxus-native/0.7.10/dioxus_native/): Dioxus VirtualDom rendered by
  Blitz 0.2 (Stylo CSS + Taffy layout + Parley text + Vello paint) in a winit window, window configured with
  `dioxus_native::Config::new().with_window_attributes(...)` via `dioxus_native::launch_cfg`.
- **web** — `dioxus-web` (wasm32) in the browser, same `src/` and components.

The UI uses 17 styled components pulled from the [dioxuslabs.com/components](https://dioxuslabs.com/components)
registry with `dx components add`:

```
dx components add button badge card checkbox input label slider switch progress accordion \
    tabs dialog dropdown_menu tooltip separator toggle_group avatar
```

which created `src/components/<name>/{component.rs,style.css,mod.rs}`, copied the theme
(`assets/dx-components-theme.css`) and added `dioxus-primitives` (git `v0.7` branch), `dioxus-icons` and
friends to `Cargo.toml`.

## Demos (`src/demos/`)

| page | what it shows |
| --- | --- |
| **Counter** (`counter.rs`) | `use_signal` + `use_memo`, Button variants/sizes, controlled Slider (`Signal<Option<f64>>`), Progress, Badge |
| **Todo list** (`todo.rs`) | controlled Input, keyed dynamic list, Checkbox (`CheckboxState` + `on_checked_change`), filters with Button active states, derived memos |
| **Components** (`gallery.rs`) | Button (6 variants, sizes, disabled), Badge (4), Avatar (initials fallback, sizes/shapes), Separator, Card-like panel, Switch (controlled), Checkbox + Label, Input + Label, Slider + Progress, ToggleGroup, Accordion, Tabs, DropdownMenu (`DropdownMenuItem<T>`), Dialog (controlled `open` + `on_open_change`), Tooltip (rich content, `ContentSide`) |

`src/main.rs` is the shell: sidebar navigation (page signal), `asset!` stylesheets (theme CSS + `assets/main.css`),
and the platform launch:

```rust
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
{
    let attrs = dioxus_native::WindowAttributes::default()
        .with_title("Dioxus demos — dioxus-native (Blitz)")
        .with_inner_size(dioxus_native::LogicalSize::new(1160.0, 860.0));
    let cfg: Vec<Box<dyn std::any::Any>> =
        vec![Box::new(dioxus_native::Config::new().with_window_attributes(attrs))];
    dioxus_native::launch_cfg(App, vec![], cfg);
}

#[cfg(not(all(feature = "native", not(target_arch = "wasm32"))))]
dioxus::launch(App);
```

Cargo features: `web = ["dioxus/web"]` (default), `native = ["dioxus/native"]`, `desktop = ["dioxus/desktop"]`
(webview fallback). `dx` picks the feature from `--platform` / `--renderer`.

## Build & run

Prereqs: `dx` 0.7.12 (prebuilt `dx-x86_64-pc-windows-msvc.zip` from DioxusLabs/dioxus releases), rustup target
`wasm32-unknown-unknown`. `dx build` must be used (it handles assets, `#[css_module]` scoped CSS and the
`dioxus-primitives` git dependency).

```powershell
cd dioxus-demos

# native desktop app (dioxus-native / Blitz / Vello)
dx build --platform desktop --renderer native
# -> <target-dir>\dx\dioxus-demos-*\dioxus-demos\debug\windows\app\dioxus-demos.exe (+ assets\)
#    run the exe from that folder

# web app (wasm) — static site
dx build --platform web
# -> <target-dir>\dx\dioxus-demos-*\dioxus-demos\debug\web\public\  (index.html, wasm\dioxus-demos_bg.wasm, assets\)
python -m http.server 8123 --directory <that public dir>    # or: dx serve --platform web
```

`dioxus-demos/.cargo/config.toml` points `target-dir` to `C:\blitz-demo-target\dioxus-demos` (same disk-space
workaround as the parent repo). `Cargo.toml` sets `debug = false` for the `desktop-dev` / `wasm-dev` profiles
that `dx` uses — otherwise the native build's debug artifacts are several GB.

## Verified (screenshots in `screenshots/`)

- **Native** (`dioxus-demos.exe`, ~50 MB + assets, dioxus-native 0.7.10 on Blitz 0.2, Vello GPU):
  `native-counter.png`, `native-todo.png`, `native-components.png` — captured from the running window with
  `PrintWindow`. The native window resolves `prefers-color-scheme: dark`, so the dx-components theme renders in
  its dark palette. Clicks routed through dioxus-native's EventHandler switched pages (Counter → Todo →
  Components).
- **Web** (wasm 4.7 MB, served statically, Playwright Chromium 153, light theme):
  `web-counter.png` → `web-counter-3.png` (+1 × 3 → count 3), `web-todo.png` → `web-todo-added.png` → `web-todo-toggled.png`
  (add "Ship it on the web" → 5 items; toggle its checkbox → `aria-checked=true`, row gets `done` class),
  `web-todo-active.png` (Active filter hides the 2 done items), `web-components.png` / `web-components-fold.png`
  (all 17 components rendered), `web-dialog.png` (modal opened from Rust signal), `web-tabs-web.png`
  (tab switch updates content to the Web panel), `web-components-after.png` (Switch clicked: `aria-checked`
  true → false).

## Notes

- `dx components add` resolved the `v0.7` branch of DioxusLabs/components (commit `8db95e8d`) for Dioxus 0.7.
- The `dx` CLI generates a `Dioxus.toml` requirement: `[web.resource.dev]` section must exist (the template
  includes it; we hit a TOML parse error without it).
- Running the static web build under a plain HTTP server logs harmless 404s for the dev hot-reload websocket
  (`/_dioxus`); use `dx serve` to get the hot-reload connection.
- `dx new` refuses to run without a TTY ("IO error: not a terminal"); the project was created by hand from the
  Dioxus 0.7 template layout (`Cargo.toml` + `Dioxus.toml` + `assets/` + `src/main.rs`).
- One relaunch of the native exe hung at startup (window up, not responding, blank) — killing and relaunching
  worked; looks like a startup race in dioxus-native 0.7.10/wgpu rather than the app.
- The Checkbox primitive renders a `<button role="checkbox">` plus a hidden `<input type=checkbox aria-hidden>`;
  automation must click the button, not the hidden input.
- Native DOM/Blitz parity notes from the parent repo apply to dioxus-native 0.7 only partially (it bundles Blitz
  0.2, older than the 0.3.0-beta.8 patched in `../vendor`).
