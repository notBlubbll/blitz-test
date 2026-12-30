//! PATCH (SVG CSS variables): evaluate modern CSS color functions (`light-dark()`, `color-mix()`,
//! `oklch()`) inside SVG presentation attributes. Bootstrap 6 defines most of its color custom
//! properties with `light-dark()` / `color-mix(in oklch, ...)` / `oklch()`; usvg only understands
//! classic SVG paints, so substituting `var()` alone would hand it unparsable colors.
//!
//! The DOM is rendered with the light color scheme by default here (`light-dark(a, b)` -> `a`).

/// Replace every `light-dark()`, `color-mix()` and `oklch()` call in `input` with an `rgb(...)`
/// string usvg can parse. Unrecognised functions/colors are left untouched.
pub(crate) fn resolve_css_colors(input: &str) -> String {
    let mut out = input.to_string();
    for _ in 0..64 {
        // Find the earliest colour function call.
        let cands = ["light-dark(", "color-mix(", "oklch("];
        let mut best: Option<(usize, &str)> = None;
        for name in cands {
            if let Some(pos) = out.find(name) {
                if best.is_none_or(|(p, _)| pos < p) {
                    best = Some((pos, name));
                }
            }
        }
        let Some((start, name)) = best else {
            break;
        };
        let open = start + name.len() - 1;
        let Some(close) = matching_paren(&out, open) else {
            break;
        };
        let inner = out[open + 1..close].to_string();
        let replacement = match name {
            "light-dark(" => eval_light_dark(&inner),
            "color-mix(" => eval_color_mix(&inner),
            "oklch(" => eval_oklch(&inner),
            _ => None,
        };
        match replacement {
            Some(rgb) => out.replace_range(start..=close, &rgb),
            None => {
                // leave this call untouched: blank it so we don't loop forever on it
                break;
            }
        }
    }
    out
}

fn matching_paren(s: &str, open: usize) -> Option<usize> {
    let bytes = s.as_bytes();
    let mut depth = 0usize;
    for (i, &b) in bytes.iter().enumerate().skip(open) {
        match b {
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

/// Split `s` at top-level commas (commas not nested inside parentheses).
fn split_args(s: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut depth = 0usize;
    let mut start = 0usize;
    for (i, c) in s.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                args.push(s[start..i].trim().to_string());
                start = i + 1;
            }
            _ => {}
        }
    }
    args.push(s[start..].trim().to_string());
    args
}

/// Split whitespace-separated top-level tokens (keeping parenthesised groups together).
fn split_ws(s: &str) -> Vec<String> {
    let mut toks = Vec::new();
    let mut depth = 0usize;
    let mut cur = String::new();
    for c in s.chars() {
        match c {
            '(' => {
                depth += 1;
                cur.push(c);
            }
            ')' => {
                depth = depth.saturating_sub(1);
                cur.push(c);
            }
            c if c.is_whitespace() && depth == 0 => {
                if !cur.is_empty() {
                    toks.push(std::mem::take(&mut cur));
                }
            }
            _ => cur.push(c),
        }
    }
    if !cur.is_empty() {
        toks.push(cur);
    }
    toks
}

fn eval_light_dark(inner: &str) -> Option<String> {
    let args = split_args(inner);
    if args.len() != 2 {
        return None;
    }
    // Blitz's headless renders use the light color scheme: pick the first argument.
    Some(resolve_css_colors(&args[0]))
}

fn eval_oklch(inner: &str) -> Option<String> {
    let (left, alpha_str) = match inner.split_once('/') {
        Some((l, a)) => (l, Some(a.trim())),
        None => (inner, None),
    };
    let toks = split_ws(left);
    if toks.len() < 3 {
        return None;
    }
    let l = parse_lch_number(&toks[0], 1.0)?;
    let c = parse_lch_number(&toks[1], 0.4)?;
    let h = parse_angle(&toks[2])?;
    let alpha = match alpha_str {
        Some(a) => parse_alpha(a)?,
        None => 1.0,
    };
    let (r, g, b) = oklch_to_srgb(l, c, h);
    Some(format_rgb(r, g, b, alpha))
}

fn eval_color_mix(inner: &str) -> Option<String> {
    let args = split_args(inner);
    if args.len() < 3 {
        return None;
    }
    // First argument: "in <colorspace> [<hue-interpolation>]"
    let first = split_ws(&args[0]);
    if first.first().map(String::as_str) != Some("in") || first.len() < 2 {
        return None;
    }
    let space = first[1].to_lowercase();

    let parse_part = |arg: &str| -> Option<([f64; 4], Option<f64>)> {
        let toks = split_ws(arg);
        if toks.is_empty() {
            return None;
        }
        let mut pct = None;
        let mut color_toks = toks.clone();
        if let Some(last) = toks.last() {
            if let Some(p) = last.strip_suffix('%').and_then(|s| s.trim().parse::<f64>().ok()) {
                pct = Some(p / 100.0);
                color_toks.pop();
            }
        }
        // Nested colour functions (e.g. `color-mix(..., oklch(...)...)`) are resolved first.
        let color_str = resolve_css_colors(&color_toks.join(" "));
        let color = parse_color(&color_str)?;
        Some((color, pct))
    };

    let (c1, p1) = parse_part(&args[1])?;
    let (c2, p2) = parse_part(&args[2])?;
    let (w1, w2) = match (p1, p2) {
        (None, None) => (0.5, 0.5),
        (Some(p), None) => (p, 1.0 - p),
        (None, Some(p)) => (1.0 - p, p),
        (Some(a), Some(b)) => {
            let sum = a + b;
            if sum == 0.0 {
                return None;
            }
            (a / sum, b / sum)
        }
    };
    if w1 < 0.0 || w2 < 0.0 {
        return None;
    }

    // Convert to the interpolation space, mix, convert back.
    if space == "oklch" || space == "oklab" {
        let to_oklab = |c: [f64; 4]| srgb_to_oklab(c[0], c[1], c[2]);
        let lab1 = to_oklab(c1);
        let lab2 = to_oklab(c2);
        let a1 = (lab1.1, lab1.2);
        let a2 = (lab2.1, lab2.2);
        let (l, a, b, alpha);
        if space == "oklch" {
            let (c1v, h1) = (a1.0.hypot(a1.1), a1.1.atan2(a1.0).to_degrees().rem_euclid(360.0));
            let (c2v, h2) = (a2.0.hypot(a2.1), a2.1.atan2(a2.0).to_degrees().rem_euclid(360.0));
            let mut h2a = h2;
            if (h2a - h1).abs() > 180.0 {
                if h2a > h1 {
                    h2a -= 360.0;
                } else {
                    h2a += 360.0;
                }
            }
            l = lab1.0 * w1 + lab2.0 * w2;
            let cm = c1v * w1 + c2v * w2;
            let hm = (h1 * w1 + h2a * w2).rem_euclid(360.0).to_radians();
            a = cm * hm.cos();
            b = cm * hm.sin();
            alpha = c1[3] * w1 + c2[3] * w2;
        } else {
            l = lab1.0 * w1 + lab2.0 * w2;
            a = lab1.1 * w1 + lab2.1 * w2;
            b = lab1.2 * w1 + lab2.2 * w2;
            alpha = c1[3] * w1 + c2[3] * w2;
        }
        let (r, g, bl) = oklab_to_srgb(l, a, b);
        Some(format_rgb(r, g, bl, alpha))
    } else if space == "srgb" || space == "srgb-linear" {
        // sRGB (gamma-encoded) channels 0..1; alpha premultiplied mixing.
        let lin1 = if space == "srgb-linear" { [c1[0], c1[1], c1[2]] } else { [to_linear(c1[0]), to_linear(c1[1]), to_linear(c1[2])] };
        let lin2 = if space == "srgb-linear" { [c2[0], c2[1], c2[2]] } else { [to_linear(c2[0]), to_linear(c2[1]), to_linear(c2[2])] };
        let alpha = c1[3] * w1 + c2[3] * w2;
        let mut rgb = [0.0f64; 3];
        for i in 0..3 {
            if alpha > 0.0 {
                let pre = lin1[i] * c1[3] * w1 + lin2[i] * c2[3] * w2;
                rgb[i] = pre / alpha;
            }
        }
        // Results in this space are specified in linear-light for `srgb-linear`; convert back
        // to gamma sRGB for usvg either way.
        Some(format_rgb(to_gamma(rgb[0]), to_gamma(rgb[1]), to_gamma(rgb[2]), alpha))
    } else {
        None
    }
}

fn parse_lch_number(tok: &str, pct_full: f64) -> Option<f64> {
    let tok = tok.trim();
    if let Some(p) = tok.strip_suffix('%') {
        return p.trim().parse::<f64>().ok().map(|v| v / 100.0 * pct_full);
    }
    tok.parse::<f64>().ok()
}

fn parse_angle(tok: &str) -> Option<f64> {
    let tok = tok.trim();
    if let Some(v) = tok.strip_suffix("deg").and_then(|s| s.trim().parse::<f64>().ok()) {
        return Some(v);
    }
    if let Some(v) = tok.strip_suffix("rad").and_then(|s| s.trim().parse::<f64>().ok()) {
        return Some(v.to_degrees());
    }
    if let Some(v) = tok.strip_suffix("grad").and_then(|s| s.trim().parse::<f64>().ok()) {
        return Some(v * 0.9);
    }
    if let Some(v) = tok.strip_suffix("turn").and_then(|s| s.trim().parse::<f64>().ok()) {
        return Some(v * 360.0);
    }
    if tok == "none" {
        return Some(0.0);
    }
    tok.parse::<f64>().ok()
}

fn parse_alpha(tok: &str) -> Option<f64> {
    let tok = tok.trim();
    if let Some(p) = tok.strip_suffix('%') {
        return p.trim().parse::<f64>().ok().map(|v| (v / 100.0).clamp(0.0, 1.0));
    }
    tok.parse::<f64>().ok().map(|v| v.clamp(0.0, 1.0))
}

fn parse_channel(tok: &str) -> Option<f64> {
    let tok = tok.trim();
    if let Some(p) = tok.strip_suffix('%') {
        return p.trim().parse::<f64>().ok().map(|v| (v / 100.0).clamp(0.0, 1.0));
    }
    tok.parse::<f64>().ok().map(|v| (v / 255.0).clamp(0.0, 1.0))
}

/// Parse a classic color (hex / rgb() / rgba()` / common named colors) into sRGB+alpha (0..1).
fn parse_color(s: &str) -> Option<[f64; 4]> {
    let s = s.trim().to_ascii_lowercase();
    if s.starts_with('#') {
        let h = &s[1..];
        let hex = |i: usize| -> Option<u8> { u8::from_str_radix(&h[i..i + 1], 16).ok() };
        let byte = |i: usize| -> Option<u8> { u8::from_str_radix(&h[i..i + 2], 16).ok() };
        return match h.len() {
            3 | 4 => {
                let r = hex(0)? as f64 / 15.0;
                let g = hex(1)? as f64 / 15.0;
                let b = hex(2)? as f64 / 15.0;
                let a = if h.len() == 4 { hex(3)? as f64 / 15.0 } else { 1.0 };
                Some([r, g, b, a])
            }
            6 | 8 => {
                let r = byte(0)? as f64 / 255.0;
                let g = byte(2)? as f64 / 255.0;
                let b = byte(4)? as f64 / 255.0;
                let a = if h.len() == 8 { byte(6)? as f64 / 255.0 } else { 1.0 };
                Some([r, g, b, a])
            }
            _ => None,
        };
    }
    if s.starts_with("rgb(") || s.starts_with("rgba(") {
        let open = s.find('(')?;
        let close = matching_paren(&s, open)?;
        let inner = &s[open + 1..close];
        let (rgb_part, alpha_part) = match inner.split_once('/') {
            Some((l, a)) => (l, Some(a.trim())),
            None => (inner, None),
        };
        let toks: Vec<String> = if rgb_part.contains(',') {
            rgb_part.split(',').map(|t| t.trim().to_string()).collect()
        } else {
            split_ws(rgb_part)
        };
        if toks.len() < 3 {
            return None;
        }
        let r = parse_channel(&toks[0])?;
        let g = parse_channel(&toks[1])?;
        let b = parse_channel(&toks[2])?;
        let alpha = if let Some(a) = alpha_part {
            parse_alpha(a)?
        } else if toks.len() >= 4 {
            parse_alpha(&toks[3])?
        } else {
            1.0
        };
        return Some([r, g, b, alpha]);
    }
    let named = match s.as_str() {
        "white" => [1.0, 1.0, 1.0, 1.0],
        "black" => [0.0, 0.0, 0.0, 1.0],
        "red" => [1.0, 0.0, 0.0, 1.0],
        "green" => [0.0, 128.0 / 255.0, 0.0, 1.0],
        "lime" => [0.0, 1.0, 0.0, 1.0],
        "blue" => [0.0, 0.0, 1.0, 1.0],
        "yellow" => [1.0, 1.0, 0.0, 1.0],
        "cyan" | "aqua" => [0.0, 1.0, 1.0, 1.0],
        "magenta" | "fuchsia" => [1.0, 0.0, 1.0, 1.0],
        "gray" | "grey" => [128.0 / 255.0, 128.0 / 255.0, 128.0 / 255.0, 1.0],
        "silver" => [192.0 / 255.0, 192.0 / 255.0, 192.0 / 255.0, 1.0],
        "transparent" => [0.0, 0.0, 0.0, 0.0],
        "orange" => [1.0, 165.0 / 255.0, 0.0, 1.0],
        "purple" => [128.0 / 255.0, 0.0, 128.0 / 255.0, 1.0],
        "rebeccapurple" => [102.0 / 255.0, 51.0 / 255.0, 153.0 / 255.0, 1.0],
        _ => return None,
    };
    Some(named)
}

fn to_linear(c: f64) -> f64 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn to_gamma(c: f64) -> f64 {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.0031308 {
        12.92 * c
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

fn srgb_to_oklab(r: f64, g: f64, b: f64) -> (f64, f64, f64) {
    let r = to_linear(r);
    let g = to_linear(g);
    let b = to_linear(b);
    let l = 0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b;
    let m = 0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b;
    let s = 0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b;
    let l_ = l.cbrt();
    let m_ = m.cbrt();
    let s_ = s.cbrt();
    (
        0.2104542553 * l_ + 0.7936177850 * m_ - 0.0040720468 * s_,
        1.9779984951 * l_ - 2.4285922050 * m_ + 0.4505937099 * s_,
        0.0259040371 * l_ + 0.7827717662 * m_ - 0.8086757660 * s_,
    )
}

fn oklab_to_srgb(l: f64, a: f64, b: f64) -> (f64, f64, f64) {
    let l_ = l + 0.3963377774 * a + 0.2158037573 * b;
    let m_ = l - 0.1055613458 * a - 0.0638541728 * b;
    let s_ = l - 0.0894841775 * a - 1.2914855480 * b;
    let l = l_ * l_ * l_;
    let m = m_ * m_ * m_;
    let s = s_ * s_ * s_;
    let r = 4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s;
    let g = -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s;
    let b = -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s;
    (to_gamma(r), to_gamma(g), to_gamma(b))
}

fn oklch_to_srgb(l: f64, c: f64, h: f64) -> (f64, f64, f64) {
    let h = h.to_radians();
    oklab_to_srgb(l, c * h.cos(), c * h.sin())
}

fn format_rgb(r: f64, g: f64, b: f64, a: f64) -> String {
    let r = (r.clamp(0.0, 1.0) * 255.0).round() as u32;
    let g = (g.clamp(0.0, 1.0) * 255.0).round() as u32;
    let b = (b.clamp(0.0, 1.0) * 255.0).round() as u32;
    if a >= 0.999 {
        format!("rgb({r},{g},{b})")
    } else {
        format!("rgba({r},{g},{b},{:.3})", a.clamp(0.0, 1.0))
    }
}
