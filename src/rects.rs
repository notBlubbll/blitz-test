//! Element bounding-rect dump for layout parity comparisons against a real browser.
//!
//! Walks the Blitz DOM in document order (pre-order, elements only) and records each element's
//! client bounding rect in CSS pixels — the same data `getBoundingClientRect()` gives in a browser.

use blitz_dom::{BaseDocument, NodeData};

/// Tags excluded on both sides (Blitz + Chromium) so the element sequences line up:
/// - no rendered box: meta, title, link, style, script, base, noscript
/// - table-internal boxes (caption, thead, tbody, tfoot, tr, colgroup, col): Blitz's
///   `get_client_bounding_rect` returns no rect for them (cells `td`/`th` and `table` are kept)
const SKIP_TAGS: &[&str] = &[
    "meta", "title", "link", "style", "script", "base", "noscript",
    "caption", "thead", "tbody", "tfoot", "tr", "colgroup", "col",
];

#[derive(Debug, Clone)]
pub struct RectEntry {
    pub tag: String,
    pub id: String,
    pub class: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub has_box: bool,
}

pub fn collect_rects(doc: &BaseDocument) -> Vec<RectEntry> {
    let mut out = Vec::new();
    doc.visit(|node_id, node| {
        let NodeData::Element(el) = &node.data else {
            return;
        };
        // Layout parity is measured on HTML elements only. Inline SVG internals (<path>, <use>,
        // <symbol>, ...) have no HTML layout box semantics and are covered by the pixel diff.
        if el.name.ns != blitz_dom::ns!(html) {
            return;
        }
        let tag = el.name.local.to_string().to_ascii_lowercase();
        if SKIP_TAGS.contains(&tag.as_str()) {
            return;
        }
        let id = el.attr(blitz_dom::LocalName::from("id")).unwrap_or("").to_string();
        let class = el.attr(blitz_dom::LocalName::from("class")).unwrap_or("").to_string();
        let rect = doc.get_client_bounding_rect(node_id);
        let (x, y, w, h, has_box) = match rect {
            Some(r) => (r.x, r.y, r.width, r.height, true),
            None => (0.0, 0.0, 0.0, 0.0, false),
        };
        out.push(RectEntry {
            tag,
            id,
            class,
            x,
            y,
            w,
            h,
            has_box,
        });
    });
    out
}

fn json_escape(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

/// Serialize rects as JSON: `{"count":N,"elements":[{"tag":"div","id":"","class":"","x":0,...}]}`
pub fn rects_json(doc: &BaseDocument) -> String {
    let rects = collect_rects(doc);
    let mut s = String::with_capacity(rects.len() * 110 + 64);
    s.push_str("{\"count\":");
    s.push_str(&rects.len().to_string());
    s.push_str(",\"elements\":[");
    for (i, r) in rects.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str("{\"tag\":");
        s.push_str(&json_escape(&r.tag));
        s.push_str(",\"id\":");
        s.push_str(&json_escape(&r.id));
        s.push_str(",\"class\":");
        s.push_str(&json_escape(&r.class));
        s.push_str(&format!(
            ",\"x\":{:.3},\"y\":{:.3},\"w\":{:.3},\"h\":{:.3},\"has_box\":{}}}",
            r.x, r.y, r.w, r.h, r.has_box
        ));
    }
    s.push_str("]}");
    s
}
