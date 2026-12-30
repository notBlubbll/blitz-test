//! PNG comparison for HTML parity tests: pixel-diff metrics plus an optional heat-map image.

use anyhow::{Context, Result, bail};
use std::fs::File;
use std::io::{BufReader, BufWriter};
use std::path::Path;

pub struct Image {
    pub w: u32,
    pub h: u32,
    /// RGBA8, row-major
    pub px: Vec<u8>,
}

pub fn load_png(path: &Path) -> Result<Image> {
    let file = File::open(path).with_context(|| format!("opening {}", path.display()))?;
    let mut decoder = png::Decoder::new(BufReader::new(file));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info()?;
    let size = reader
        .output_buffer_size()
        .context("PNG output buffer size overflow")?;
    let mut buf = vec![0u8; size];
    let info = reader.next_frame(&mut buf)?;
    let bytes = &buf[..info.buffer_size()];
    let (w, h) = (info.width, info.height);
    let mut px = Vec::with_capacity((w as usize) * (h as usize) * 4);
    match info.color_type {
        png::ColorType::Rgba => px.extend_from_slice(bytes),
        png::ColorType::Rgb => {
            for c in bytes.chunks_exact(3) {
                px.extend_from_slice(&[c[0], c[1], c[2], 255]);
            }
        }
        png::ColorType::Grayscale => {
            for &g in bytes {
                px.extend_from_slice(&[g, g, g, 255]);
            }
        }
        png::ColorType::GrayscaleAlpha => {
            for c in bytes.chunks_exact(2) {
                px.extend_from_slice(&[c[0], c[0], c[0], c[1]]);
            }
        }
        other => bail!("unsupported decoded PNG color type: {other:?}"),
    }
    Ok(Image { w, h, px })
}

pub fn save_png(path: &Path, img: &Image) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).ok();
    }
    let file = File::create(path).with_context(|| format!("creating {}", path.display()))?;
    let mut enc = png::Encoder::new(BufWriter::new(file), img.w, img.h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut w = enc.write_header()?;
    w.write_image_data(&img.px)?;
    w.finish()?;
    Ok(())
}

#[derive(Debug, Default)]
pub struct DiffStats {
    pub a_w: u32,
    pub a_h: u32,
    pub b_w: u32,
    pub b_h: u32,
    pub cmp_w: u32,
    pub cmp_h: u32,
    pub pixels: u64,
    /// Mean absolute per-channel difference over the common region (0..255).
    pub mae: f64,
    /// Pixels where the largest channel delta exceeds 8 / 16 / 40.
    pub gt8: u64,
    pub gt16: u64,
    pub gt40: u64,
    pub pct_gt8: f64,
    pub pct_gt16: f64,
    pub pct_gt40: f64,
    /// Pixels in the larger canvas that have no counterpart (size mismatch area).
    pub unmatched: u64,
    /// Bounding box (x0, y0, x1, y1) of pixels with delta > 16, in common-region pixels.
    pub bbox: Option<(u32, u32, u32, u32)>,
}

#[inline]
fn max_delta(a: &[u8], b: &[u8]) -> u8 {
    let mut m = 0u8;
    for i in 0..4 {
        let d = a[i].abs_diff(b[i]);
        if d > m {
            m = d;
        }
    }
    m
}

/// Compare image `a` (reference/oracle, e.g. Chromium) with `b` (Blitz). If `heatmap` is given,
/// also render an overlay: dimmed `a` with differing pixels tinted red (strength by delta).
pub fn diff_images(a: &Image, b: &Image, heatmap: Option<&Path>) -> Result<DiffStats> {
    let mut s = DiffStats {
        a_w: a.w,
        a_h: a.h,
        b_w: b.w,
        b_h: b.h,
        cmp_w: a.w.min(b.w),
        cmp_h: a.h.min(b.h),
        ..Default::default()
    };
    let cw = s.cmp_w as usize;
    let ch = s.cmp_h as usize;
    let mut sum: u64 = 0;
    let mut bbox: Option<(u32, u32, u32, u32)> = None;

    for y in 0..ch {
        for x in 0..cw {
            let ia = ((y * a.w as usize) + x) * 4;
            let ib = ((y * b.w as usize) + x) * 4;
            let pa = &a.px[ia..ia + 4];
            let pb = &b.px[ib..ib + 4];
            let mut dmax = 0u8;
            for c in 0..3 {
                let d = pa[c].abs_diff(pb[c]);
                sum += d as u64;
                if d > dmax {
                    dmax = d;
                }
            }
            s.pixels += 1;
            if dmax > 8 {
                s.gt8 += 1;
            }
            if dmax > 16 {
                s.gt16 += 1;
                let (x32, y32) = (x as u32, y as u32);
                bbox = Some(match bbox {
                    None => (x32, y32, x32 + 1, y32 + 1),
                    Some((x0, y0, x1, y1)) => {
                        (x0.min(x32), y0.min(y32), x1.max(x32 + 1), y1.max(y32 + 1))
                    }
                });
            }
            if dmax > 40 {
                s.gt40 += 1;
            }
        }
    }
    if s.pixels > 0 {
        s.mae = sum as f64 / (s.pixels as f64 * 3.0);
        s.pct_gt8 = 100.0 * s.gt8 as f64 / s.pixels as f64;
        s.pct_gt16 = 100.0 * s.gt16 as f64 / s.pixels as f64;
        s.pct_gt40 = 100.0 * s.gt40 as f64 / s.pixels as f64;
    }
    s.bbox = bbox;
    let max_pixels = (a.w.max(b.w) as u64) * (a.h.max(b.h) as u64);
    s.unmatched = max_pixels.saturating_sub(s.pixels);

    if let Some(path) = heatmap {
        let ow = a.w.max(b.w);
        let oh = a.h.max(b.h);
        let mut out = vec![0u8; (ow as usize) * (oh as usize) * 4];
        for y in 0..oh {
            for x in 0..ow {
                let o = ((y as usize) * (ow as usize) + x as usize) * 4;
                let in_common = x < s.cmp_w && y < s.cmp_h;
                let in_both = x < a.w && y < a.h && x < b.w && y < b.h;
                let (mut r, mut g, mut bl) = if x < a.w && y < a.h {
                    let ia = ((y as usize) * (a.w as usize) + x as usize) * 4;
                    let p = &a.px[ia..ia + 4];
                    // desaturated, lightened copy of the reference
                    let luma = 0.299 * p[0] as f64 + 0.587 * p[1] as f64 + 0.114 * p[2] as f64;
                    let v = (luma * 0.35 + 255.0 * 0.58).min(255.0);
                    (v, v, v)
                } else {
                    (255.0, 255.0, 255.0)
                };
                if in_both {
                    if in_common {
                        let ia = ((y as usize) * (a.w as usize) + x as usize) * 4;
                        let ib = ((y as usize) * (b.w as usize) + x as usize) * 4;
                        let d = max_delta(&a.px[ia..ia + 4], &b.px[ib..ib + 4]);
                        let t = ((d as f64 - 6.0) / 56.0).clamp(0.0, 1.0);
                        if t > 0.0 {
                            // tint towards red
                            r = r * (1.0 - t) + 225.0 * t;
                            g = g * (1.0 - t) + 30.0 * t;
                            bl = bl * (1.0 - t) + 45.0 * t;
                        }
                    }
                } else if !(x < a.w && y < a.h) {
                    // area only present in one of the images (size mismatch): tint blue
                    r = r * 0.45 + 30.0 * 0.55;
                    g = g * 0.45 + 110.0 * 0.55;
                    bl = bl * 0.45 + 220.0 * 0.55;
                }
                out[o] = r.clamp(0.0, 255.0) as u8;
                out[o + 1] = g.clamp(0.0, 255.0) as u8;
                out[o + 2] = bl.clamp(0.0, 255.0) as u8;
                out[o + 3] = 255;
            }
        }
        save_png(path, &Image { w: ow, h: oh, px: out })?;
    }
    Ok(s)
}

impl DiffStats {
    pub fn to_json(&self) -> String {
        let bbox = match self.bbox {
            Some((x0, y0, x1, y1)) => format!("[{x0},{y0},{x1},{y1}]"),
            None => "null".to_string(),
        };
        format!(
            concat!(
                "{{\"a\":[{},{}],\"b\":[{},{}],\"cmp\":[{},{}],\"pixels\":{},",
                "\"mae\":{:.3},\"gt8\":{},\"gt16\":{},\"gt40\":{},",
                "\"pct_gt8\":{:.3},\"pct_gt16\":{:.3},\"pct_gt40\":{:.3},",
                "\"unmatched\":{},\"bbox16\":{}}}"
            ),
            self.a_w, self.a_h, self.b_w, self.b_h, self.cmp_w, self.cmp_h, self.pixels,
            self.mae, self.gt8, self.gt16, self.gt40,
            self.pct_gt8, self.pct_gt16, self.pct_gt40,
            self.unmatched, bbox
        )
    }
}
