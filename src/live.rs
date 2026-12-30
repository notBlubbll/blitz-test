//! Interactive "host-driven DOM" demo.
//!
//! Blitz ships a native DOM with no JavaScript engine. The embedder (us) owns the app state.
//! `blitz-shell` delivers window input as `UiEvent`s to our `HostDocument`; we hand them to
//! `EventDriver` with a custom `EventHandler`, find the nearest `data-action="..."` element
//! on the click chain, update host state, and patch the DOM directly through `DocumentMutator`
//! (text nodes, class attribute, inline style width). Blitz then restyles, re-lays out and
//! repaints — the same loop a Blazor renderer would drive over FFI, minus Chromium.

use anyhow::Result;
use anyrender_vello::VelloWindowRenderer;
use blitz_dom::{
    DocGuard, DocGuardMut, Document, DocumentConfig, EventDriver, EventHandler, LocalName,
    NodeData, NodeId, UserAgentStylesheet, qual_name,
};
use blitz_html::HtmlDocument;
use blitz_shell::{BlitzApplication, BlitzShellProxy, WindowConfig, create_default_event_loop};
use blitz_traits::events::{DomEvent, DomEventData, EventState, UiEvent};
use winit::dpi::LogicalSize;
use winit::window::WindowAttributes;

/// The host's application state. Blitz knows nothing about this.
struct HostState {
    count: i64,
    dark: bool,
}

impl HostState {
    fn dispatch(&mut self, action: &str, doc: &mut dyn Document) {
        match action {
            "inc" => self.count += 1,
            "dec" => self.count -= 1,
            "reset" => self.count = 0,
            "theme" => self.dark = !self.dark,
            _ => return,
        }
        self.patch_dom(action, doc);
    }

    /// Push host state into the document as minimal DOM mutations.
    fn patch_dom(&mut self, action: &str, doc: &mut dyn Document) {
        let count_text_value = self.count.to_string();
        let pct = ((self.count as f64 / 10.0) * 100.0).clamp(0.0, 100.0);
        let width_value = format!("{pct:.1}%");
        let label_value = if self.count >= 10 {
            "Goal reached!".to_string()
        } else if self.count < 0 {
            format!("{:.0}% (below zero)", pct)
        } else {
            format!("{pct:.0}% of goal")
        };
        let status_value = format!(
            "host handled `{action}` -> count={} | patched: #count text, #progress-label text, #bar style.width, body class",
            self.count
        );
        let class_value = if self.dark { "theme-dark" } else { "theme-light" };

        let mut inner = doc.inner_mut();

        // Look up elements and their text-node children before taking the mutator.
        let count_el = inner.get_element_by_id("count");
        let label_el = inner.get_element_by_id("progress-label");
        let status_el = inner.get_element_by_id("status");
        let bar_el = inner.get_element_by_id("bar");
        let page_el = inner.get_element_by_id("page");

        let first_text = |el: Option<NodeId>| -> Option<NodeId> {
            let id = el?;
            inner
                .get_node(id)?
                .children
                .iter()
                .copied()
                .find(|child| matches!(inner.get_node(*child).map(|n| &n.data), Some(NodeData::Text(_))))
        };
        let count_text = first_text(count_el);
        let label_text = first_text(label_el);
        let status_text = first_text(status_el);

        let mut mutr = inner.mutate();
        let mut patched = 0u32;

        if let Some(id) = count_text {
            mutr.set_node_text(id, &count_text_value);
            patched += 1;
        }
        if let Some(id) = label_text {
            mutr.set_node_text(id, &label_value);
            patched += 1;
        }
        if let Some(id) = status_text {
            mutr.set_node_text(id, &status_value);
            patched += 1;
        }
        if let Some(id) = bar_el {
            mutr.set_style_property(id, "width", &width_value);
            patched += 1;
        }
        if let Some(id) = page_el {
            mutr.set_attribute(id, qual_name!("class"), class_value);
            patched += 1;
        }
        drop(mutr);

        println!("[host] action={action:<5} count={:<4} patched {patched} nodes", self.count);
    }
}

/// Wraps the HTML document and routes Blitz's input events into the host event handler.
struct HostDocument {
    inner: HtmlDocument,
    host: HostState,
}

impl Document for HostDocument {
    fn inner(&self) -> DocGuard<'_> {
        self.inner.inner()
    }

    fn inner_mut(&mut self) -> DocGuardMut<'_> {
        self.inner.inner_mut()
    }

    fn handle_ui_event(&mut self, event: UiEvent) {
        let handler = HostEventHandler {
            host: &mut self.host,
        };
        let mut driver = EventDriver::new(&mut self.inner, handler);
        driver.handle_ui_event(event);
    }

    fn poll(&mut self, _task_context: Option<std::task::Context<'_>>) -> bool {
        let mut inner = self.inner.inner_mut();
        if !inner.has_pending_events() {
            return false;
        }
        let handler = HostEventHandler {
            host: &mut self.host,
        };
        let mut driver = EventDriver::new(&mut *inner, handler);
        driver.flush_pending_events();
        true
    }
}

/// The embedder's listener: receives every DOM event Blitz dispatches.
struct HostEventHandler<'a> {
    host: &'a mut HostState,
}

impl EventHandler for HostEventHandler<'_> {
    fn handle_event(
        &mut self,
        chain: &[NodeId],
        event: &mut DomEvent,
        doc: &mut dyn Document,
        _event_state: &mut EventState,
    ) {
        // The page has no scripts; a click is the only thing the host cares about.
        if !matches!(&event.data, DomEventData::Click(_)) {
            return;
        }

        // `chain` is [target, ...element ancestors]. Find the nearest actionable element.
        let action = {
            let inner = doc.inner();
            chain.iter().find_map(|&node_id| {
                let node = inner.get_node(node_id)?;
                match &node.data {
                    NodeData::Element(el) => {
                        el.attr(LocalName::from("data-action")).map(str::to_owned)
                    }
                    _ => None,
                }
            })
        };

        if let Some(action) = action {
            self.host.dispatch(&action, doc);
        }
    }
}

pub fn run(html: &str, base_url: Option<String>) -> Result<()> {
    let event_loop = create_default_event_loop();
    let (proxy, receiver) = BlitzShellProxy::new(event_loop.create_proxy());
    let mut application: BlitzApplication<VelloWindowRenderer> =
        BlitzApplication::new(proxy, receiver);

    let doc = HtmlDocument::from_markup(
        html,
        DocumentConfig {
            base_url,
            net_provider: Some(std::sync::Arc::new(crate::net::LocalNetProvider)),
            ua_stylesheets: vec![UserAgentStylesheet::default_sheet()],
            ..Default::default()
        },
    );

    let host_doc = HostDocument {
        inner: doc,
        host: HostState {
            count: 0,
            dark: false,
        },
    };

    let attributes = WindowAttributes::default()
        .with_surface_size(LogicalSize::new(1080.0, 900.0))
        .with_title("Blitz live demo — Rust host patching the DOM (no Chromium, no JS)");

    let renderer = VelloWindowRenderer::new();
    let window = WindowConfig::with_attributes(Box::new(host_doc), renderer, attributes);
    application.add_window(window);

    event_loop.run_app(Box::new(application))?;
    Ok(())
}

/// Headless integration tests for the host loop: synthetic mouse clicks go through the same
/// `Document::handle_ui_event` → `EventDriver` → `HostEventHandler` → `DocumentMutator` path
/// the window uses, then we assert on the host state and the patched DOM.
#[cfg(test)]
mod tests {
    use super::*;
    use blitz_shell::ViewInputState;
    use blitz_traits::events::{
        BlitzPointerId, KeyState, MouseEventButton, PointerCoords, UiEventData,
    };
    use blitz_traits::shell::{ColorScheme, Viewport};

    const PAGE: &str = include_str!("../assets/counter.html");

    fn new_doc() -> HostDocument {
        let doc = HtmlDocument::from_markup(
            PAGE,
            DocumentConfig {
                ua_stylesheets: vec![UserAgentStylesheet::default_sheet()],
                ..Default::default()
            },
        );
        let mut host = HostDocument {
            inner: doc,
            host: HostState {
                count: 0,
                dark: false,
            },
        };
        host.inner_mut()
            .set_viewport(Viewport::new(1000, 820, 1.0, ColorScheme::Light));
        host.inner_mut().resolve_at_time_origin();
        host.inner_mut().resolve_at_time_origin();
        host
    }

    fn find_action(doc: &HostDocument, action: &str) -> NodeId {
        let inner = doc.inner();
        let mut found = None;
        inner.visit(|id, node| {
            if found.is_some() {
                return;
            }
            if let NodeData::Element(el) = &node.data
                && el.attr(LocalName::from("data-action")) == Some(action)
            {
                found = Some(id);
            }
        });
        found.unwrap_or_else(|| panic!("no element with data-action={action}"))
    }

    fn button_center(doc: &HostDocument, action: &str) -> (f32, f32) {
        let id = find_action(doc, action);
        let r = doc
            .inner()
            .get_client_bounding_rect(id)
            .expect("button has a layout box");
        (
            (r.x + r.width / 2.0) as f32,
            (r.y + r.height / 2.0) as f32,
        )
    }

    fn click(host: &mut HostDocument, input: &mut ViewInputState, x: f32, y: f32) {
        let coords = PointerCoords {
            page_x: x,
            page_y: y,
            screen_x: x,
            screen_y: y,
            client_x: x,
            client_y: y,
        };
        let pos = (x as f64, y as f64);
        for state in [KeyState::Pressed, KeyState::Released] {
            let mut events: Vec<UiEventData> = Vec::new();
            input.pointer_button(
                BlitzPointerId::MOUSE,
                true,
                (pos, coords),
                MouseEventButton::Main,
                state,
                |ev| events.push(ev),
            );
            for ev in events {
                host.handle_ui_event(UiEvent::untimed(ev));
            }
        }
    }

    fn text_of(doc: &HostDocument, id: &str) -> String {
        let inner = doc.inner();
        let node = inner
            .get_element_by_id(id)
            .unwrap_or_else(|| panic!("missing #{id}"));
        inner.get_node(node).unwrap().text_content()
    }

    fn attr_of(doc: &HostDocument, id: &str, attr: &str) -> Option<String> {
        let inner = doc.inner();
        let node = inner.get_element_by_id(id)?;
        inner
            .get_node(node)?
            .attr(LocalName::from(attr))
            .map(str::to_owned)
    }

    #[test]
    fn clicks_drive_host_state_and_dom_patches() {
        let mut host = new_doc();
        let mut input = ViewInputState::default();

        assert_eq!(host.host.count, 0);
        assert_eq!(text_of(&host, "count"), "0");
        assert_eq!(text_of(&host, "progress-label"), "0% of goal");

        for expected in 1..=3 {
            let (x, y) = button_center(&host, "inc");
            click(&mut host, &mut input, x, y);
            assert_eq!(host.host.count, expected);
        }
        assert_eq!(text_of(&host, "count"), "3");
        assert_eq!(text_of(&host, "progress-label"), "30% of goal");
        assert!(
            text_of(&host, "status").contains("`inc` -> count=3"),
            "status was: {}",
            text_of(&host, "status")
        );
        // `set_style_property` updates the element's inline declaration block (not the raw
        // `style` attribute string), so verify the result where it matters: the computed layout.
        host.inner_mut().resolve_at_time_origin();
        {
            let inner = host.inner();
            let bar_id = inner.get_element_by_id("bar").unwrap();
            let bar = inner.get_node(bar_id).unwrap();
            let track_id = bar.parent.unwrap();
            let track = inner.get_node(track_id).unwrap();
            let expected = track.final_layout().size.width * 0.30;
            let actual = bar.final_layout().size.width;
            assert!(
                (actual - expected).abs() < 2.0,
                "bar width {actual} is not 30% of track ({expected})"
            );
        }

        let (x, y) = button_center(&host, "dec");
        click(&mut host, &mut input, x, y);
        assert_eq!(host.host.count, 2);
        assert_eq!(text_of(&host, "count"), "2");
        assert_eq!(text_of(&host, "progress-label"), "20% of goal");

        let (x, y) = button_center(&host, "reset");
        click(&mut host, &mut input, x, y);
        assert_eq!(host.host.count, 0);
        assert_eq!(text_of(&host, "count"), "0");
        assert_eq!(text_of(&host, "progress-label"), "0% of goal");
    }

    #[test]
    fn theme_button_swaps_body_class_and_outside_clicks_are_ignored() {
        let mut host = new_doc();
        let mut input = ViewInputState::default();

        assert_eq!(
            attr_of(&host, "page", "class").as_deref(),
            Some("theme-light")
        );

        let (x, y) = button_center(&host, "theme");
        click(&mut host, &mut input, x, y);
        assert!(host.host.dark);
        assert_eq!(
            attr_of(&host, "page", "class").as_deref(),
            Some("theme-dark")
        );

        let (x, y) = button_center(&host, "theme");
        click(&mut host, &mut input, x, y);
        assert!(!host.host.dark);
        assert_eq!(
            attr_of(&host, "page", "class").as_deref(),
            Some("theme-light")
        );

        // A click on empty page margin has no actionable ancestor: the host must not react.
        let status_before = text_of(&host, "status");
        click(&mut host, &mut input, 4.0, 4.0);
        assert_eq!(host.host.count, 0);
        assert_eq!(text_of(&host, "status"), status_before);
    }
}
