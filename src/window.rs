//! Static HTML in a native winit window, GPU-painted through Vello (wgpu).
//!
//! This is the same setup as `blitz::launch_static_html_cfg` (the high-level facade function),
//! written out against the individual Blitz crates so the demo does not need the facade's
//! `net` feature (reqwest / tokio).

use std::sync::Arc;

use anyrender_vello::VelloWindowRenderer;
use blitz_dom::{DocumentConfig, UserAgentStylesheet};
use blitz_html::HtmlDocument;
use blitz_shell::{
    BlitzApplication, BlitzShellProxy, WindowConfig, create_default_event_loop,
};
use winit::dpi::LogicalSize;
use winit::window::WindowAttributes;

pub fn launch_static_html(html: &str, base_url: Option<String>) -> anyhow::Result<()> {
    let event_loop = create_default_event_loop();
    let (proxy, receiver) = BlitzShellProxy::new(event_loop.create_proxy());
    let mut application: BlitzApplication<VelloWindowRenderer> =
        BlitzApplication::new(proxy, receiver);

    let doc = HtmlDocument::from_markup(
        html,
        DocumentConfig {
            base_url,
            net_provider: Some(Arc::new(crate::net::LocalNetProvider)),
            ua_stylesheets: vec![UserAgentStylesheet::default_sheet()],
            ..Default::default()
        },
    );

    let attributes = WindowAttributes::default()
        .with_surface_size(LogicalSize::new(1100.0, 860.0))
        .with_title("Blitz demo — pure-Rust HTML/CSS (Vello / wgpu)");

    let renderer = VelloWindowRenderer::new();
    let window = WindowConfig::with_attributes(Box::new(doc), renderer, attributes);
    application.add_window(window);

    event_loop.run_app(Box::new(application))?;
    Ok(())
}
