//! Offline `NetProvider` for Blitz: serves `file://` URLs from disk and decodes `data:` URIs.
//!
//! This replaces the optional `blitz-net` crate (which pulls in reqwest/tokio) so the whole demo
//! stays dependency-light and works without a network connection. `fetch` completes synchronously
//! by invoking the handler before returning, which Blitz supports (its own `DataUriNetProvider`
//! does the same).

use blitz_traits::net::{Bytes, NetHandler, NetProvider, Request};

#[derive(Debug, Default, Clone, Copy)]
pub struct LocalNetProvider;

impl NetProvider for LocalNetProvider {
    fn fetch(&self, _doc_id: usize, request: Request, handler: Box<dyn NetHandler>) {
        let url = request.url;
        match url.scheme() {
            "file" => match url.to_file_path() {
                Ok(path) => match std::fs::read(&path) {
                    Ok(bytes) => handler.bytes(url.to_string(), Bytes::from(bytes)),
                    Err(err) => handler.error(url.to_string(), format!("{}: {err}", path.display())),
                },
                Err(()) => handler.error(url.to_string(), "invalid file URL".to_string()),
            },
            "data" => match data_url::DataUrl::process(url.as_str()) {
                Ok(data_url) => match data_url.decode_to_vec() {
                    Ok(decoded) => handler.bytes(url.to_string(), Bytes::from(decoded.0)),
                    Err(err) => handler.error(url.to_string(), format!("invalid data URL payload: {err:?}")),
                },
                Err(err) => handler.error(url.to_string(), format!("invalid data URL: {err:?}")),
            },
            other => {
                // http(s) is intentionally unsupported: this demo is fully offline.
                handler.error(
                    url.to_string(),
                    format!("unsupported URL scheme `{other}` (offline LocalNetProvider)"),
                );
            }
        }
    }
}
