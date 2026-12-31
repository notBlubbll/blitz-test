//! Dioxus 0.7 demos — one codebase, two renderers:
//!   native : dioxus-native 0.7 (Blitz HTML/CSS engine, Vello, winit window)
//!   web    : dioxus-web (wasm32) served by `dx serve`
//!
//! Components come from the dioxuslabs.com/components registry (`dx components add ...`).

mod components;
mod demos;

use dioxus::prelude::*;

use components::button::{Button, ButtonVariant};

const THEME_CSS: Asset = asset!("/assets/dx-components-theme.css");
const MAIN_CSS: Asset = asset!("/assets/main.css");

fn main() {
    #[cfg(all(feature = "native", not(target_arch = "wasm32")))]
    {
        use dioxus_native::{Config, LogicalSize, WindowAttributes};
        let attrs = WindowAttributes::default()
            .with_title("Dioxus demos — dioxus-native (Blitz)")
            .with_inner_size(LogicalSize::new(1160.0, 860.0));
        let configs: Vec<Box<dyn std::any::Any>> =
            vec![Box::new(Config::new().with_window_attributes(attrs))];
        dioxus_native::launch_cfg(App, vec![], configs);
    }

    #[cfg(not(all(feature = "native", not(target_arch = "wasm32"))))]
    {
        dioxus::launch(App);
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Page {
    Counter,
    Todo,
    Gallery,
}

#[component]
fn App() -> Element {
    let mut page = use_signal(|| Page::Counter);

    let nav_class = move |p: Page| {
        if page() == p {
            "nav-btn active"
        } else {
            "nav-btn"
        }
    };

    rsx! {
        document::Link { rel: "stylesheet", href: THEME_CSS }
        document::Link { rel: "stylesheet", href: MAIN_CSS }

        div { class: "shell",
            aside { class: "sidebar",
                div { class: "brand",
                    div { class: "brand-mark", "Dx" }
                    div {
                        div { class: "brand-name", "Dioxus demos" }
                        div { class: "brand-sub", "one app · native + web" }
                    }
                }
                nav { class: "nav",
                    Button {
                        class: nav_class(Page::Counter),
                        variant: if page() == Page::Counter { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                        onclick: move |_| page.set(Page::Counter),
                        "Counter"
                    }
                    Button {
                        class: nav_class(Page::Todo),
                        variant: if page() == Page::Todo { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                        onclick: move |_| page.set(Page::Todo),
                        "Todo list"
                    }
                    Button {
                        class: nav_class(Page::Gallery),
                        variant: if page() == Page::Gallery { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                        onclick: move |_| page.set(Page::Gallery),
                        "Components"
                    }
                }
                div { class: "side-note",
                    p { class: "side-note-title", "Same source, two renderers" }
                    p { "Desktop: dioxus-native 0.7.10 (Blitz DOM + Stylo + Taffy + Parley + Vello, winit window)." }
                    p { "Web: dioxus-web (wasm32) in the browser." }
                    p { "UI components pulled with dx components add from dioxuslabs.com/components." }
                }
            }
            main { class: "content",
                {match page() {
                    Page::Counter => rsx! { demos::counter::CounterDemo {} },
                    Page::Todo => rsx! { demos::todo::TodoDemo {} },
                    Page::Gallery => rsx! { demos::gallery::GalleryDemo {} },
                }}
            }
        }
    }
}
