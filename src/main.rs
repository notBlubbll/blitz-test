//! blitz-demo — HTML/CSS rendered in pure Rust (no Chromium, no WebView, no JS engine).
//!
//! Subcommands:
//!   screenshot [html] [--width N] [--height N] [--scale S] [--out path]
//!       Headless render of an HTML file to a PNG (Stylo + Taffy + Parley + Vello CPU).
//!   window [html]
//!       Show an HTML file in a native winit window, GPU-painted by Vello.
//!   live [html]
//!       The Blazor-style demo: a Rust host receives DOM click events and patches the DOM.
//!   rects [html] [--width N] [--height N] [--out path]
//!       Dump element bounding rects (JSON) for layout parity tests.
//!   diff <reference.png> <test.png> [--out heatmap.png] [--json]
//!       Pixel-diff two PNGs (MAE, % pixels differing) and optionally write a heat-map.

mod diff;
mod headless;
mod live;
mod net;
mod rects;
mod window;

use anyhow::{Context, Result, bail};
use std::path::{Path, PathBuf};

const DEFAULT_DEMO_HTML: &str = "assets/demo.html";
const DEFAULT_LIVE_HTML: &str = "assets/counter.html";
const DEFAULT_SHOT_OUT: &str = "output/demo.png";

fn main() -> Result<()> {
    // Stylo static prefs that Blitz 0.3.0-beta.8 leaves disabled. Must run before any document
    // is created (blitz-dom's own init_stylo_prefs runs on first document creation).
    stylo_static_prefs::set_pref!("layout.css.has-selector.enabled", true);
    stylo_static_prefs::set_pref!("layout.css.container-queries.enabled", true);

    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first().map(String::as_str) else {
        print_usage();
        return Ok(());
    };

    match cmd {
        "screenshot" | "shot" => cmd_screenshot(&args[1..]),
        "window" => cmd_window(&args[1..]),
        "live" => cmd_live(&args[1..]),
        "rects" => cmd_rects(&args[1..]),
        "diff" => cmd_diff(&args[1..]),
        "help" | "-h" | "--help" => {
            print_usage();
            Ok(())
        }
        other => bail!("unknown subcommand `{other}` (try `--help`)"),
    }
}

fn print_usage() {
    println!(
        r#"blitz-demo — HTML/CSS in pure Rust (Blitz), no Chromium / WebView / JS engine

USAGE:
  blitz-demo screenshot [html-file] [--width N] [--height N] [--max-height N] [--scale S] [--out out.png]
  blitz-demo window     [html-file]
  blitz-demo live       [html-file]
  blitz-demo rects      [html-file] [--width N] [--height N] [--out rects.json]
  blitz-demo diff       <reference.png> <test.png> [--out heatmap.png] [--json]

DEFAULTS:
  screenshot : {DEFAULT_DEMO_HTML}  ->  {DEFAULT_SHOT_OUT}  (1100 CSS px wide, min 800 tall, scale 2.0)
               with an explicit html-file and no --out: ./output/<file-stem>.png
  window     : {DEFAULT_DEMO_HTML}  (native window, GPU Vello renderer)
  live       : {DEFAULT_LIVE_HTML}  (interactive host-patched DOM demo)
  rects      : {DEFAULT_DEMO_HTML}  at 1280x900 (scale 1.0) -> stdout
  diff       : A is the reference (e.g. Chromium), B is the test image (e.g. Blitz)

Sub-resources (linked CSS, @import, fonts, images, data: URIs) of a supplied html-file are
loaded offline from that file's directory via the built-in LocalNetProvider."#
    );
}

/// Resolve a user-supplied path against the cwd first, then against the crate root, so
/// `cargo run` works from anywhere.
fn resolve_input(arg: Option<&str>, default_rel: &str) -> Result<PathBuf> {
    let wanted = arg.unwrap_or(default_rel);
    let p = PathBuf::from(wanted);
    if p.exists() {
        return Ok(p.canonicalize().unwrap_or(p));
    }
    let from_manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join(wanted);
    if from_manifest.exists() {
        return Ok(from_manifest.canonicalize().unwrap_or(from_manifest));
    }
    bail!("HTML file not found: {wanted}");
}

fn file_url(path: &Path) -> Option<String> {
    url::Url::from_file_path(path).ok().map(|u| u.to_string())
}

fn cmd_screenshot(args: &[String]) -> Result<()> {
    let mut html_arg: Option<String> = None;
    let mut out_arg: Option<String> = None;
    let mut width: u32 = 1100;
    let mut min_height: u32 = 800;
    let mut max_height: u32 = 3000;
    let mut scale: f64 = 2.0;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--width" => width = next_val(args, &mut i, "--width")?.parse()?,
            "--height" => min_height = next_val(args, &mut i, "--height")?.parse()?,
            "--max-height" => max_height = next_val(args, &mut i, "--max-height")?.parse()?,
            "--scale" => scale = next_val(args, &mut i, "--scale")?.parse()?,
            "--out" | "-o" => out_arg = Some(next_val(args, &mut i, "--out")?.to_string()),
            other if other.starts_with("--") => bail!("unknown option `{other}`"),
            other => html_arg = Some(other.to_string()),
        }
        i += 1;
    }

    if width == 0 || min_height == 0 || max_height == 0 {
        bail!("--width, --height and --max-height must be greater than zero");
    }
    if !scale.is_finite() || scale <= 0.0 || scale > 8.0 {
        bail!("--scale must be a finite number in (0, 8]");
    }

    let html_path = resolve_input(html_arg.as_deref(), DEFAULT_DEMO_HTML)?;
    let html = std::fs::read_to_string(&html_path)
        .with_context(|| format!("reading {}", html_path.display()))?;

    let out_path = match out_arg {
        Some(p) => {
            let p = PathBuf::from(p);
            if p.is_absolute() {
                p
            } else {
                std::env::current_dir()?.join(p)
            }
        }
        None if html_arg.is_none() => {
            Path::new(env!("CARGO_MANIFEST_DIR")).join(DEFAULT_SHOT_OUT)
        }
        None => {
            let stem = html_path
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "page".to_string());
            std::env::current_dir()?.join("output").join(format!("{stem}.png"))
        }
    };

    headless::render_html_to_png(
        &html,
        file_url(&html_path),
        &out_path,
        headless::ShotOptions {
            width,
            min_height,
            max_height,
            scale,
        },
    )?;
    Ok(())
}

fn cmd_window(args: &[String]) -> Result<()> {
    let html_path = resolve_input(args.first().map(String::as_str), DEFAULT_DEMO_HTML)?;
    let html = std::fs::read_to_string(&html_path)
        .with_context(|| format!("reading {}", html_path.display()))?;

    println!("Opening `{}` in a native Blitz window (Vello / wgpu)…", html_path.display());
    window::launch_static_html(&html, file_url(&html_path))?;
    Ok(())
}

fn cmd_live(args: &[String]) -> Result<()> {
    let html_path = resolve_input(args.first().map(String::as_str), DEFAULT_LIVE_HTML)?;
    let html = std::fs::read_to_string(&html_path)
        .with_context(|| format!("reading {}", html_path.display()))?;
    println!(
        "Opening `{}` — click the buttons: Rust host patches the DOM, Blitz restyles/repaints.",
        html_path.display()
    );
    live::run(&html, file_url(&html_path))
}

fn cmd_rects(args: &[String]) -> Result<()> {
    let mut html_arg: Option<String> = None;
    let mut out_arg: Option<String> = None;
    let mut width: u32 = 1280;
    let mut height: u32 = 900;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--width" => width = next_val(args, &mut i, "--width")?.parse()?,
            "--height" => height = next_val(args, &mut i, "--height")?.parse()?,
            "--out" | "-o" => out_arg = Some(next_val(args, &mut i, "--out")?.to_string()),
            other if other.starts_with("--") => bail!("unknown option `{other}`"),
            other => html_arg = Some(other.to_string()),
        }
        i += 1;
    }
    if width == 0 || height == 0 {
        bail!("--width and --height must be greater than zero");
    }

    let html_path = resolve_input(html_arg.as_deref(), DEFAULT_DEMO_HTML)?;
    let html = std::fs::read_to_string(&html_path)
        .with_context(|| format!("reading {}", html_path.display()))?;

    let (document, passes) =
        headless::load_document(&html, file_url(&html_path), width, height, 1.0);
    let count = rects::collect_rects(&document).len();
    let json = rects::rects_json(&document);

    match out_arg {
        Some(p) => {
            let p = PathBuf::from(p);
            let p = if p.is_absolute() { p } else { std::env::current_dir()?.join(p) };
            if let Some(parent) = p.parent() {
                std::fs::create_dir_all(parent).ok();
            }
            std::fs::write(&p, &json)?;
            println!("rects: {count} elements, {passes} passes -> {}", p.display());
        }
        None => println!("{json}"),
    }
    Ok(())
}

fn cmd_diff(args: &[String]) -> Result<()> {
    let mut files: Vec<String> = Vec::new();
    let mut out: Option<PathBuf> = None;
    let mut json = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--out" | "-o" => out = Some(PathBuf::from(next_val(args, &mut i, "--out")?)),
            "--json" => json = true,
            other if other.starts_with("--") => bail!("unknown option `{other}`"),
            other => files.push(other.to_string()),
        }
        i += 1;
    }
    if files.len() != 2 {
        bail!("diff needs exactly two PNG paths: <reference.png> <test.png>");
    }

    let a = diff::load_png(Path::new(&files[0]))?;
    let b = diff::load_png(Path::new(&files[1]))?;
    let stats = diff::diff_images(&a, &b, out.as_deref())?;

    if json {
        println!("{}", stats.to_json());
    } else {
        println!(
            "A {:?}  vs  B {:?}   (common {}x{})",
            (stats.a_w, stats.a_h),
            (stats.b_w, stats.b_h),
            stats.cmp_w,
            stats.cmp_h
        );
        println!("  MAE (per channel, 0-255) : {:.3}", stats.mae);
        println!("  pixels delta > 8         : {} ({:.2}%)", stats.gt8, stats.pct_gt8);
        println!("  pixels delta > 16        : {} ({:.2}%)", stats.gt16, stats.pct_gt16);
        println!("  pixels delta > 40        : {} ({:.2}%)", stats.gt40, stats.pct_gt40);
        println!("  unmatched (size) pixels  : {}", stats.unmatched);
        if let Some((x0, y0, x1, y1)) = stats.bbox {
            println!("  diff>16 bbox             : x {x0}..{x1}, y {y0}..{y1}");
        }
        if let Some(p) = &out {
            println!("  heat-map                 : {}", p.display());
        }
    }
    Ok(())
}

fn next_val<'a>(args: &'a [String], i: &mut usize, flag: &str) -> Result<&'a str> {
    *i += 1;
    args.get(*i)
        .map(String::as_str)
        .with_context(|| format!("missing value for {flag}"))
}
