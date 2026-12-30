# vendor/ — local patches to Blitz 0.3.0-beta.8

These are verbatim copies of the published crates with targeted patches, wired in through
`[patch.crates-io]` in the root `Cargo.toml`. Delete the `[patch.crates-io]` section (and this
folder) to go back to pristine crates.io deps.

| crate | patch |
| --- | --- |
| `vendor/stylo` (0.26.0) | `stylesheets/rule_parser.rs`: `"container" => Self::Container` — the published crate only recognises `@container` when built with `feature = "gecko"`; the Servo build (used by Blitz) silently dropped the at-rule. Every other piece of Stylo's container-query machinery (parsing conditions, `ContainerCondition`, invalidation flags, `@container` cascade ids) was already present. |
| `vendor/blitz-dom` (0.3.0-beta.8) | see below |

## blitz-dom patches

### Container queries (`@container`, `cq*` units)

- `stylo/dom.rs` — `Element::query_container_size` (was a FIXME returning `Default`): returns the
  node's **content-box** size from the layout box computed by the previous resolve pass
  (`None` until the container has been laid out).
- `resolve.rs` — `BaseDocument::check_container_query_sizes()` runs after every layout: it scans
  size containers (`container-type: size | inline-size`, read from the primary computed style),
  caches their content-box sizes in `document.container_query_sizes`, and when any size changed
  (or a container appears/disappears) sets `RestyleHint::restyle_subtree()` on the root element
  and requests a redraw. The next resolve pass re-evaluates `@container` conditions and `cq*`
  units against the fresh sizes. Converges in ≤2 restyles for static pages; the app's settle loop
  (`headless.rs`) and `blitz-shell`'s redraw loop both pick it up.
- `document.rs` — new `container_query_sizes: HashMap<NodeId, (f32, f32)>` field (initialised in
  `BaseDocument::new`).

### SVG (usvg path)

- `node/serialize.rs` — `svg_source()` / `write_outer_html_in_style` now, for SVG mode
  (`resolve_current_color`), resolves CSS `var(--name[, fallback])` in attribute values against the
  element's computed custom properties (inherited ones included; names stored without `--`).
  Substituted values are then run through the colour-function evaluator.
- `node/svg_colors.rs` — new: evaluates `light-dark(a, b)` (light scheme → `a`), `color-mix(in
  srgb|srgb-linear|oklch|oklab, c1 p1, c2 p2)` (premultiplied alpha, shorter hue arc) and
  `oklch(L C H [/ A])` to `rgb()`/`rgba()` strings; parses `#hex`, `rgb()/rgba()`, and common named
  colours as inputs. Needed because Bootstrap 6 defines almost all of its colour custom properties
  as `light-dark(color-mix(in oklch, …), …)`, which usvg cannot parse.
- `node/serialize.rs` — `inline_external_svg_refs()` + call in `layout/construct.rs` (before
  `parse_svg`): scans the serialized `<svg>` source for `href="#id"` references whose `id` is
  defined elsewhere in the document (the Bootstrap-docs style hidden `<svg>` sprite of
  `<symbol>`s), serializes those nodes and injects them into a `<defs>` block inside the SVG
  source (iterated for nested references).
- `node/mod.rs` — exposes `serialize` / `svg_colors` as `pub(crate)`.

### App-side changes (not in vendor/)

- `Cargo.toml`: `blitz-dom` feature `floats` enabled (`taffy/float_layout` + `stylo_taffy/floats`)
  — fixes `float: right` after `float: left`.
- `src/main.rs`: Stylo static prefs `layout.css.has-selector.enabled = true` (enables `:has()`
  parsing) and `layout.css.container-queries.enabled = true` (enables `container-type` /
  `container-name` properties + `cq*` units) via `stylo_static_prefs::set_pref!` before any document
  is created.

## Known limits of these patches

- `light-dark()` always picks the light branch (the demo renders with `ColorScheme::Light`); a
  dark-scheme document would need the scheme threaded into the serializer.
- Container sizes come from the previous layout pass; pages whose container size depends on
  `@container` styles need another restyle pass (the loop handles it, but it is full-subtree
  restyle, not incremental).
- SVG `var()` resolution applies to inline `<svg>` serialization (where per-element computed
  custom properties are available); `<img src="*.svg">` / CSS-background SVGs are parsed from raw
  bytes and keep raw `var()` references.
- The colour evaluator handles the functions Bootstrap 6 uses (`light-dark`, `color-mix` in
  srgb/srgb-linear/oklch/oklab, `oklch`, hex, `rgb[a]()`, basic named colours). `oklch(from …)`
  relative colour syntax, `lab()/lch()/color()`, `hsl()` in `color-mix` inputs are not evaluated.
