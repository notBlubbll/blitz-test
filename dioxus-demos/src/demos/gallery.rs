//! Demo 3 — Dioxus Components gallery (from dioxuslabs.com/components, pulled with `dx components add`).

use dioxus::prelude::*;
use dioxus_primitives::ContentSide;
use dioxus_primitives::checkbox::CheckboxState;

use crate::components::accordion::{Accordion, AccordionContent, AccordionItem, AccordionTrigger};
use crate::components::avatar::{Avatar, AvatarFallback, AvatarImageSize, AvatarShape};
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::checkbox::Checkbox;
use crate::components::dialog::{Dialog, DialogDescription, DialogTitle};
use crate::components::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};
use crate::components::input::Input;
use crate::components::label::Label;
use crate::components::progress::Progress;
use crate::components::separator::Separator;
use crate::components::slider::Slider;
use crate::components::switch::Switch;
use crate::components::tabs::{TabContent, TabList, TabTrigger, Tabs};
use crate::components::toggle_group::{ToggleGroup, ToggleItem};
use crate::components::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

#[derive(Clone, Copy, PartialEq)]
enum Operation {
    Edit,
    Duplicate,
    Share,
    Delete,
}

impl Operation {
    fn label(self) -> &'static str {
        match self {
            Operation::Edit => "Edit",
            Operation::Duplicate => "Duplicate",
            Operation::Share => "Share",
            Operation::Delete => "Delete",
        }
    }
}

#[component]
pub fn GalleryDemo() -> Element {
    let mut switch_on = use_signal(|| true);
    let mut name = use_signal(String::new);
    let mut volume = use_signal(|| Some(40.0f64));
    let mut dialog_open = use_signal(|| false);
    let mut operation = use_signal(|| None::<Operation>);

    let volume_value = volume().unwrap_or(0.0);
    let volume_text = format!("{:.0}%", volume_value);
    let switch_text = if switch_on() {
        "Notifications are on."
    } else {
        "Notifications are off."
    };
    let greeting = if name().trim().is_empty() {
        "Type a name to see the controlled input update a memo.".to_string()
    } else {
        format!("Hello, {}!", name().trim())
    };
    let ops = [
        Operation::Edit,
        Operation::Duplicate,
        Operation::Share,
        Operation::Delete,
    ];

    rsx! {
        header { class: "page-head",
            h1 { "Components" }
            p { "Seventeen styled components added from the dioxuslabs.com/components registry with dx components add — buttons, badges, avatar, switch, checkbox, input, label, slider, progress, toggle group, separator, accordion, tabs, dropdown menu, dialog, tooltip and card. They are accessible, unstyled primitives underneath and the same code runs in the native window and on the web." }
        }

        div { class: "gallery-grid",
            // ---------- Buttons / badges ----------
            section { class: "panel",
                h2 { class: "panel-title", "Button & Badge" }
                div { class: "row",
                    Button { "Primary" }
                    Button { variant: ButtonVariant::Secondary, "Secondary" }
                    Button { variant: ButtonVariant::Destructive, "Destructive" }
                    Button { variant: ButtonVariant::Outline, "Outline" }
                    Button { variant: ButtonVariant::Ghost, "Ghost" }
                    Button { variant: ButtonVariant::Link, "Link" }
                }
                div { class: "row",
                    Button { size: ButtonSize::Sm, "Small" }
                    Button { size: ButtonSize::Lg, "Large" }
                    Button { variant: ButtonVariant::Outline, disabled: true, "Disabled" }
                }
                div { class: "row",
                    Badge { "Primary" }
                    Badge { variant: BadgeVariant::Secondary, "Secondary" }
                    Badge { variant: BadgeVariant::Destructive, "Destructive" }
                    Badge { variant: BadgeVariant::Outline, "Outline" }
                }
            }

            // ---------- Avatar / separator / card ----------
            section { class: "panel",
                h2 { class: "panel-title", "Avatar, Separator & Card" }
                div { class: "row",
                    Avatar { size: AvatarImageSize::Small, shape: AvatarShape::Circle,
                        AvatarFallback { "AL" }
                    }
                    Avatar { size: AvatarImageSize::Medium, shape: AvatarShape::Circle,
                        AvatarFallback { "SC" }
                    }
                    Avatar { size: AvatarImageSize::Large, shape: AvatarShape::Rounded,
                        AvatarFallback { "MW" }
                    }
                }
                Separator {}
                div { class: "mini-card",
                    div { class: "mini-card-title", "Components from the registry" }
                    p { class: "muted", "Each component lives in src/components/<name>/ with its own CSS and pulls its behaviour from dioxus-primitives." }
                }
            }

            // ---------- Switch / Checkbox / Input ----------
            section { class: "panel",
                h2 { class: "panel-title", "Switch, Checkbox & Input" }
                div { class: "row-between",
                    label { class: "field-label", "Notifications" }
                    Switch {
                        checked: switch_on(),
                        on_checked_change: move |v: bool| switch_on.set(v),
                        aria_label: "Notifications",
                    }
                }
                div { class: "row",
                    Checkbox {
                        id: "gallery-tos",
                        name: "gallery-tos",
                        default_checked: CheckboxState::Checked,
                        aria_label: "Accept terms",
                    }
                    Label { html_for: "gallery-tos", "Accept terms" }
                }
                div { class: "field",
                    Label { html_for: "gallery-name", "Your name" }
                    Input {
                        id: "gallery-name",
                        placeholder: "Ada Lovelace",
                        value: name,
                        oninput: move |e: FormEvent| name.set(e.value()),
                    }
                }
                p { class: "muted", "{greeting}" }
                p { class: "muted", "{switch_text}" }
            }

            // ---------- Slider / Progress / ToggleGroup ----------
            section { class: "panel",
                h2 { class: "panel-title", "Slider, Progress & ToggleGroup" }
                div { class: "slider-row",
                    div { class: "row-between",
                        span { class: "field-label", "Volume" }
                        span { class: "muted", "{volume_text}" }
                    }
                    Slider {
                        min: 0.0,
                        max: 100.0,
                        step: 5.0,
                        value: volume,
                        on_value_change: move |v: f64| volume.set(Some(v)),
                        label: "Volume",
                    }
                }
                Progress { value: volume_value, aria_label: "Volume progress" }
                div { class: "row",
                    ToggleGroup { horizontal: true, allow_multiple_pressed: true, aria_label: "Text formatting",
                        ToggleItem { index: 0usize, b { "B" } }
                        ToggleItem { index: 1usize, i { "I" } }
                        ToggleItem { index: 2usize, u { "U" } }
                    }
                }
            }

            // ---------- Accordion ----------
            section { class: "panel",
                h2 { class: "panel-title", "Accordion" }
                Accordion { allow_multiple_open: false, horizontal: false,
                    AccordionItem { index: 0usize, default_open: true,
                        AccordionTrigger { "What is dioxus-native?" }
                        AccordionContent {
                            p { class: "muted", "A native renderer for Dioxus built on Blitz: HTML/CSS layout with Stylo, Taffy, Parley and Vello." }
                        }
                    }
                    AccordionItem { index: 1usize,
                        AccordionTrigger { "Does the same app run on the web?" }
                        AccordionContent {
                            p { class: "muted", "Yes. Build it with dioxus-web (wasm32) — the components and state code are shared." }
                        }
                    }
                    AccordionItem { index: 2usize,
                        AccordionTrigger { "Where do the components come from?" }
                        AccordionContent {
                            p { class: "muted", "dx components add copies them from the dioxuslabs.com/components registry into src/components/." }
                        }
                    }
                }
            }

            // ---------- Tabs ----------
            section { class: "panel",
                h2 { class: "panel-title", "Tabs" }
                Tabs { default_value: "native".to_string(), horizontal: true, style: "width: 100%;",
                    TabList {
                        TabTrigger { value: "native".to_string(), index: 0usize, "Native" }
                        TabTrigger { value: "web".to_string(), index: 1usize, "Web" }
                        TabTrigger { value: "shared".to_string(), index: 2usize, "Shared" }
                    }
                    TabContent { index: 0usize, value: "native".to_string(),
                        p { class: "muted tab-text", "dioxus-native 0.7.10 runs on Blitz 0.2 — the same engine family as the Blitz demos in this repo." }
                    }
                    TabContent { index: 1usize, value: "web".to_string(),
                        p { class: "muted tab-text", "dioxus-web renders to the DOM in a wasm32 module; dx serve opens it in a browser." }
                    }
                    TabContent { index: 2usize, value: "shared".to_string(),
                        p { class: "muted tab-text", "This file, the components and dioxus-primitives are compiled for both targets." }
                    }
                }
            }

            // ---------- Dropdown menu / Dialog / Tooltip ----------
            section { class: "panel",
                h2 { class: "panel-title", "Dropdown menu, Dialog & Tooltip" }
                div { class: "row",
                    DropdownMenu { default_open: false,
                        DropdownMenuTrigger { "Open menu" }
                        DropdownMenuContent {
                            for (i, op) in ops.into_iter().enumerate() {
                                DropdownMenuItem::<Operation> {
                                    value: op,
                                    index: i,
                                    on_select: move |v: Operation| operation.set(Some(v)),
                                    "{op.label()}"
                                }
                            }
                        }
                    }
                    Button {
                        variant: ButtonVariant::Outline,
                        onclick: move |_| dialog_open.set(true),
                        "Show dialog"
                    }
                    Tooltip {
                        TooltipTrigger { "Hover me" }
                        TooltipContent { side: ContentSide::Top,
                            div { class: "tooltip-title", "Rich tooltip" }
                            div { "Rendered by dioxus-primitives in Blitz / the browser." }
                        }
                    }
                }
                p { class: "muted",
                    {match operation() {
                        Some(op) => format!("Selected operation: {}", op.label()),
                        None => "No menu item selected yet.".to_string(),
                    }}
                }

                Dialog { open: dialog_open(), on_open_change: move |v: bool| dialog_open.set(v),
                    DialogTitle { "About this demo" }
                    DialogDescription { "A modal dialog from dioxuslabs.com/components, opened by a Rust signal and rendered by the same renderer as the rest of the page." }
                    div { class: "row dialog-actions",
                        Button { variant: ButtonVariant::Secondary, onclick: move |_| dialog_open.set(false), "Close" }
                    }
                }
            }
        }
    }
}
