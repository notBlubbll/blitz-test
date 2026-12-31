//! Demo 1 — signals and memos: a counter with a step slider and derived values.

use dioxus::prelude::*;

use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::progress::Progress;
use crate::components::slider::Slider;

#[component]
pub fn CounterDemo() -> Element {
    let mut count = use_signal(|| 0i64);
    // Controlled slider value: Some(f64) in 1..=10.
    let mut step = use_signal(|| Some(1.0f64));

    let step_int = move || step().unwrap_or(1.0).round() as i64;
    let doubled = use_memo(move || count() * 2);
    let squared = use_memo(move || count() * count());
    let parity = use_memo(move || if count() % 2 == 0 { "even" } else { "odd" });
    let goal_pct = use_memo(move || (count().clamp(0, 20) as f64 / 20.0) * 100.0);
    let goal_text = format!("{:.0}%", goal_pct());
    let step_now = step_int();

    rsx! {
        header { class: "page-head",
            h1 { "Counter" }
            p { "Reactive signals, derived memos and a few Dioxus Components controls. On the desktop build each click is routed by dioxus-native's EventHandler into the Dioxus VirtualDom, which diffs the tree and asks Blitz to restyle and repaint." }
        }

        div { class: "grid-2",
            section { class: "panel counter-panel",
                div { class: "counter-value", "{count}" }
                div { class: "counter-meta",
                    Badge { variant: BadgeVariant::Secondary, "{parity()}" }
                    Badge { variant: BadgeVariant::Outline, "doubled: {doubled()}" }
                    Badge { variant: BadgeVariant::Outline, "step: {step_now}" }
                }
                div { class: "counter-actions",
                    Button {
                        variant: ButtonVariant::Outline,
                        onclick: move |_| count.set(count() - step_int()),
                        "− {step_now}"
                    }
                    Button {
                        onclick: move |_| count.set(count() + step_int()),
                        "+ {step_now}"
                    }
                    Button {
                        variant: ButtonVariant::Secondary,
                        onclick: move |_| count.set(0),
                        "Reset"
                    }
                    Button {
                        variant: ButtonVariant::Destructive,
                        size: ButtonSize::Sm,
                        onclick: move |_| count.set(-100),
                        "−100"
                    }
                }
                div { class: "slider-row",
                    div { class: "row-between",
                        span { class: "field-label", "Step size" }
                        span { class: "muted", "{step_now}" }
                    }
                    Slider {
                        min: 1.0,
                        max: 10.0,
                        step: 1.0,
                        value: step,
                        on_value_change: move |v: f64| step.set(Some(v)),
                        label: "Step size",
                    }
                }
            }

            section { class: "panel",
                h2 { class: "panel-title", "Derived state (memos)" }
                div { class: "stat-list",
                    div { class: "stat-row", span { "count" } b { "{count}" } }
                    div { class: "stat-row", span { "doubled = count × 2" } b { "{doubled()}" } }
                    div { class: "stat-row", span { "squared = count × count" } b { "{squared()}" } }
                    div { class: "stat-row", span { "parity" } b { "{parity()}" } }
                    div { class: "stat-row", span { "step" } b { "{step_now}" } }
                }
                div { class: "progress-block",
                    div { class: "row-between",
                        span { class: "field-label", "Progress to goal (20)" }
                        span { class: "muted", "{goal_text}" }
                    }
                    Progress { value: goal_pct(), aria_label: "Progress to goal" }
                }
                p { class: "muted",
                    "The progress bar, badges and slider are Dioxus Components; their values update whenever a signal changes."
                }
            }
        }
    }
}
