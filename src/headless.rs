//! Headless HTML -> PNG using Blitz + the Vello CPU renderer.
//! No window, no GPU, no browser: html5ever -> Stylo -> Taffy -> Parley -> blitz-paint -> Vello CPU.
//! Sub-resources (linked stylesheets, @import, fonts, images, data: URIs) are served offline by
//! [`crate::net::LocalNetProvider`] from the HTML file's own directory.

use anyhow::{Context, Result};
use anyrender::{AntiAliasing, PaintScene as _, render_to_buffer};
use anyrender_vello_cpu::VelloCpuImageRenderer;
use blitz_dom::util::Color;
use blitz_dom::DocumentConfig;
use blitz_html::HtmlDocument;
use blitz_paint::paint_scene;
use blitz_traits::shell::{ColorScheme, Viewport};
use peniko::Fill;
use peniko::kurbo::Rect;
use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use crate::net::LocalNetProvider;

pub struct ShotOptions {
    /// Logical (CSS px) viewport width.
    pub width: u32,
    /// Minimum logical height.
    pub min_height: u32,
    /// Cap on the auto-grown logical height.
    pub max_height: u32,
    /// Device pixel ratio (output = logical * scale).
    pub scale: f64,
}

/// Parse the HTML, load its resources through the offline provider, and resolve until the
/// document height has been stable for two passes (min 5 passes, max 16).
pub fn load_document(
    html: &str,
    base_url: Option<String>,
    width: u32,
    min_height: u32,
    scale: f64,
) -> (HtmlDocument, usize) {
    let phys_width = (width as f64 * scale).round() as u32;
    let phys_height = (min_height as f64 * scale).round() as u32;

    let mut document = HtmlDocument::from_markup(
        html,
        DocumentConfig {
            base_url,
            net_provider: Some(Arc::new(LocalNetProvider)),
            viewport: Some(Viewport::new(
                phys_width,
                phys_height,
                scale as f32,
                ColorScheme::Light,
            )),
            ..Default::default()
        },
    );

    let mut last_height = f32::NAN;
    let mut stable = 0usize;
    let mut passes = 0usize;
    for i in 0..16 {
        document.resolve_at_time_origin();
        passes += 1;
        let h = document.root_element().final_layout().size.height;
        if i >= 2 && (h - last_height).abs() < 0.01 {
            stable += 1;
        } else {
            stable = 0;
        }
        last_height = h;
        if stable >= 2 {
            break;
        }
    }
    (document, passes)
}

pub fn render_html_to_png(
    html: &str,
    base_url: Option<String>,
    out_path: &Path,
    opts: ShotOptions,
) -> Result<(u32, u32)> {
    let mut timer = Timer::new();

    let scale = opts.scale;
    let render_width = (opts.width as f64 * scale).round() as u32;
    let (mut document, passes) = load_document(html, base_url, opts.width, opts.min_height, scale);
    timer.time("parsed + styled + settled");

    // Grow the canvas to fit the document.
    let computed_height = document.root_element().final_layout().size.height;
    let render_height =
        ((computed_height.max(opts.min_height as f32) as f64).min(opts.max_height as f64) * scale)
            .round() as u32;

    // Final layout at the final height.
    document.resolve_at_time_origin();

    let buffer = render_to_buffer::<VelloCpuImageRenderer, _>(
        |scene| {
            // White page background.
            scene.fill(
                Fill::NonZero,
                Default::default(),
                Color::WHITE,
                Default::default(),
                &Rect::new(0.0, 0.0, render_width as f64, render_height as f64),
                AntiAliasing::Enabled,
            );

            // Paint the document into the scene.
            paint_scene(
                scene,
                &mut document,
                1.0,
                render_width,
                render_height,
                0,
                0,
            );
        },
        render_width,
        render_height,
    );
    timer.time("rasterized (Vello CPU)");

    if let Some(parent) = out_path.parent() {
        std::fs::create_dir_all(parent).ok();
    }
    let file = File::create(out_path)
        .with_context(|| format!("creating {}", out_path.display()))?;
    write_png(file, &buffer, render_width, render_height)?;
    timer.time("encoded PNG");

    println!(
        "screenshot: {}x{} px ({:.1} MB raw RGBA) -> {}",
        render_width,
        render_height,
        buffer.len() as f64 / (1024.0 * 1024.0),
        out_path.display()
    );
    println!(
        "  input: {} bytes of HTML, {} resolve pass(es), total {:?}",
        html.len(),
        passes,
        timer.start.elapsed()
    );
    Ok((render_width, render_height))
}

fn write_png<W: Write>(writer: W, buffer: &[u8], width: u32, height: u32) -> Result<()> {
    // Pixels per meter at 144 DPI.
    const PPM: u32 = (144.0 * 39.3701) as u32;

    let mut encoder = png::Encoder::new(writer, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_pixel_dims(Some(png::PixelDimensions {
        xppu: PPM,
        yppu: PPM,
        unit: png::Unit::Meter,
    }));

    let mut png_writer = encoder.write_header()?;
    png_writer.write_image_data(buffer)?;
    png_writer.finish()?;
    Ok(())
}

struct Timer {
    start: Instant,
    last: Instant,
}

impl Timer {
    fn new() -> Self {
        let now = Instant::now();
        Self { start: now, last: now }
    }

    fn time(&mut self, label: &str) {
        let now = Instant::now();
        println!("  {:<26} {:>6} ms", label, (now - self.last).as_millis());
        self.last = now;
    }
}
