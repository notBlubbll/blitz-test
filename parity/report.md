# HTML parity report — Blitz 0.3.0-beta.8 vs Chromium 153

Viewport: 1280×900 CSS px, device scale 1, full-page screenshots, scripts stripped, assets local.

- **Pixel diff** (`blitz-demo diff`): pixels whose largest RGB channel delta exceeds 16 (out of 255) / 40; MAE = mean absolute per-channel error over the common region.
- **Layout** (`rects`): every HTML element (SVG internals and table-internal boxes excluded) in document order with a non-empty box in Chromium; delta = max(|Δx|,|Δy|,|Δw|,|Δh|) in CSS px. `rects ≤2px` / `≤8px` = share of visible elements whose rect matches within 2 / 8 px.
- **shift-corrected**: the same matching after subtracting the most common constant page displacement (mode of Δx, Δy). A page that renders correctly but is uniformly pushed down by e.g. 12 px scores low strictly and high when corrected; it does not hide per-element differences. `shift (dx,dy)` is that mode offset.
- `px >16` / `>40`: share of pixels where the largest RGB channel delta exceeds 16 / 40 (out of 255). MAE = mean absolute per-channel error. Text anti-aliasing alone gives roughly 0.3–0.9 % >16 on identical layouts.

## bootswatch-6

| case | chrome px | blitz px | px >16 | px >40 | MAE | elems C/B | rects ≤2px | ≤8px | bad | shift-corrected ≤2px | ≤8px | shift (dx,dy) |
|---|---|---|---:|---:|---:|---|---:|---:|---:|---:|---:|---|
| bootswatch-zephyr | 1280×10901 | 1280×10883 | 9.79% | 7.77% | 9.12 | 1246/1248 | 39.50% | 44.20% | 371 | 39.50% | 44.20% | 0, 0 |

## bootstrap-6

| case | chrome px | blitz px | px >16 | px >40 | MAE | elems C/B | rects ≤2px | ≤8px | bad | shift-corrected ≤2px | ≤8px | shift (dx,dy) |
|---|---|---|---:|---:|---:|---|---:|---:|---:|---:|---:|---|
| bs6-album | 1280×1624 | 1280×1624 | 4.25% | 3.51% | 3.17 | 134/134 | 97.40% | 100.00% | 0 | 97.40% | 100.00% | 0, 0 |
| bs6-blog | 1280×3823 | 1280×3829 | 5.83% | 4.78% | 5.18 | 236/236 | 62.80% | 93.10% | 16 | 62.80% | 93.10% | 0, 0 |
| bs6-breadcrumbs | 1280×900 | 1280×900 | 0.29% | 0.18% | 0.50 | 58/58 | 100.00% | 100.00% | 0 | 100.00% | 100.00% | 0, 0 |
| bs6-buttons | 1280×900 | 1280×900 | 0.53% | 0.35% | 0.71 | 51/51 | 95.70% | 100.00% | 0 | 95.70% | 100.00% | 0, 0 |
| bs6-carousel | 1280×3186 | 1280×3186 | 1.39% | 0.93% | 1.24 | 113/113 | 92.20% | 95.10% | 5 | 92.20% | 95.10% | 0, 0 |
| bs6-checkout | 1280×1258 | 1280×1258 | 2.36% | 1.91% | 1.64 | 145/145 | 87.90% | 100.00% | 0 | 87.90% | 100.00% | 0, 0 |
| bs6-cover | 1280×900 | 1280×900 | 1.26% | 1.04% | 0.98 | 28/28 | 91.30% | 100.00% | 0 | 91.30% | 100.00% | 0, 0 |
| bs6-dashboard | 1280×1154 | 1280×1172 | 5.72% | 5.27% | 6.16 | 156/156 | 29.80% | 34.00% | 93 | 29.80% | 34.00% | 0, 0 |
| bs6-dialogs | 1280×1526 | 1280×1526 | 1.42% | 1.04% | 0.94 | 72/72 | 97.00% | 100.00% | 0 | 97.00% | 100.00% | 0, 0 |
| bs6-features | 1280×1943 | 1280×1955 | 17.53% | 11.02% | 15.64 | 152/152 | 12.20% | 12.20% | 129 | 82.30% | 82.30% | 0, 12 |
| bs6-footers | 1280×1067 | 1280×1179 | 2.56% | 2.08% | 2.31 | 156/156 | 85.40% | 86.80% | 20 | 85.40% | 86.80% | 0, 0 |
| bs6-headers | 1280×1276 | 1280×1276 | 1.60% | 1.09% | 1.67 | 206/206 | 84.50% | 84.50% | 28 | 84.50% | 84.50% | 0, 0 |
| bs6-heroes | 1280×2864 | 1280×2864 | 3.60% | 2.36% | 1.91 | 84/84 | 98.70% | 100.00% | 0 | 98.70% | 100.00% | 0, 0 |
| bs6-jumbotrons | 1280×1325 | 1280×1325 | 3.58% | 2.65% | 3.42 | 40/40 | 91.40% | 91.40% | 3 | 91.40% | 91.40% | 0, 0 |
| bs6-list-groups | 1280×1514 | 1280×1514 | 1.53% | 0.97% | 1.02 | 123/123 | 93.20% | 100.00% | 0 | 93.20% | 100.00% | 0, 0 |
| bs6-menus | 1280×1043 | 1280×1043 | 1.70% | 0.79% | 1.63 | 134/134 | 10.20% | 15.00% | 108 | 10.20% | 15.00% | 0.5, 0 |
| bs6-pricing | 1280×1259 | 1280×1267 | 4.08% | 3.48% | 2.96 | 138/138 | 42.10% | 67.70% | 43 | 42.10% | 67.70% | 0, 0 |
| bs6-product | 1280×2663 | 1280×2663 | 1.34% | 0.98% | 0.71 | 144/144 | 85.00% | 98.50% | 2 | 85.00% | 98.50% | 0, 0 |
| bs6-sidebars | 1280×900 | 1280×900 | 3.93% | 2.78% | 2.24 | 208/208 | 93.50% | 93.50% | 10 | 93.50% | 93.50% | 0, 0 |
| bs6-sign-in | 1280×900 | 1280×900 | 0.42% | 0.30% | 0.31 | 26/26 | 100.00% | 100.00% | 0 | 100.00% | 100.00% | 0, 0 |

## html-core

| case | chrome px | blitz px | px >16 | px >40 | MAE | elems C/B | rects ≤2px | ≤8px | bad | shift-corrected ≤2px | ≤8px | shift (dx,dy) |
|---|---|---|---:|---:|---:|---|---:|---:|---:|---:|---:|---|
| core-box | 1280×1143 | 1280×1143 | 2.51% | 1.97% | 1.60 | 52/52 | 88.20% | 88.20% | 6 | 88.20% | 88.20% | 0, 0 |
| core-colors | 1280×900 | 1280×900 | 0.84% | 0.65% | 0.62 | 22/22 | 76.20% | 76.20% | 5 | 76.20% | 76.20% | 0, 0 |
| core-container | 1280×900 | 1280×900 | 2.85% | 1.25% | 0.82 | 38/38 | 100.00% | 100.00% | 0 | 100.00% | 100.00% | 0, 0 |
| core-flex | 1280×1030 | 1280×1030 | 0.67% | 0.51% | 0.27 | 76/76 | 100.00% | 100.00% | 0 | 100.00% | 100.00% | 0, 0 |
| core-forms | 1280×1322 | 1280×1311 | 6.11% | 5.59% | 5.79 | 113/115 | 2.80% | 23.10% | 83 | 55.60% | 75.90% | 0, -11.5 |
| core-grid | 1280×1927 | 1280×1927 | 0.58% | 0.41% | 0.21 | 81/81 | 100.00% | 100.00% | 0 | 100.00% | 100.00% | 0, 0 |
| core-position | 1280×1197 | 1280×1197 | 1.73% | 1.35% | 0.76 | 44/44 | 93.00% | 97.70% | 1 | 93.00% | 97.70% | 0, 0 |
| core-selectors | 1280×1426 | 1280×1435 | 3.65% | 2.88% | 3.27 | 89/89 | 31.80% | 80.70% | 17 | 40.90% | 80.70% | 0, 5 |
| core-svg | 1280×980 | 1280×980 | 2.46% | 1.13% | 0.99 | 37/37 | 100.00% | 100.00% | 0 | 100.00% | 100.00% | 0, 0 |
| core-tables | 1280×1252 | 1280×1274 | 8.11% | 5.35% | 5.22 | 79/79 | 2.60% | 6.40% | 73 | 28.20% | 28.20% | 0, 22 |
| core-text | 1280×2521 | 1280×2496 | 4.71% | 2.48% | 2.09 | 85/85 | 41.70% | 59.50% | 34 | 41.70% | 59.50% | 0, 0 |
| core-units | 1280×1054 | 1280×1054 | 2.11% | 1.73% | 1.26 | 50/50 | 83.70% | 85.70% | 7 | 83.70% | 85.70% | 0, 0 |

Per-case heat-maps are in `parity/diff/`, Chromium references in `parity/chrome/`, Blitz renders in `parity/blitz/`, full details (worst rect offenders) in `parity/report.json`.
