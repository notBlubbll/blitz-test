//! Demo 2 — lists, inputs and filters: a small todo list.

use dioxus::prelude::*;
use dioxus_primitives::checkbox::CheckboxState;

use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::checkbox::Checkbox;
use crate::components::input::Input;

#[derive(Clone, PartialEq)]
struct Todo {
    id: usize,
    text: String,
    done: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Filter {
    All,
    Active,
    Done,
}

#[component]
pub fn TodoDemo() -> Element {
    let mut todos = use_signal(|| {
        vec![
            Todo { id: 1, text: "Open the dioxus-native window".into(), done: true },
            Todo { id: 2, text: "Render the same app on the web with dx".into(), done: false },
            Todo { id: 3, text: "Add components from dioxuslabs.com/components".into(), done: false },
            Todo { id: 4, text: "Click around — everything is Rust".into(), done: false },
        ]
    });
    let mut next_id = use_signal(|| 5usize);
    let mut draft = use_signal(String::new);
    let mut filter = use_signal(|| Filter::All);

    let remaining = use_memo(move || todos().iter().filter(|t| !t.done).count());
    let done_count = use_memo(move || todos().iter().filter(|t| t.done).count());
    let total = use_memo(move || todos().len());
    let visible: Vec<Todo> = todos()
        .into_iter()
        .filter(|t| match filter() {
            Filter::All => true,
            Filter::Active => !t.done,
            Filter::Done => t.done,
        })
        .collect();

    let filter_btn = move |f: Filter, label: &'static str| -> Element {
        rsx! {
            Button {
                variant: if filter() == f { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                size: ButtonSize::Sm,
                onclick: move |_| filter.set(f),
                "{label}"
            }
        }
    };

    let add_todo = move |_| {
        let text = draft().trim().to_string();
        if text.is_empty() {
            return;
        }
        let id = next_id();
        next_id.set(id + 1);
        todos.write().push(Todo { id, text, done: false });
        draft.set(String::new());
    };

    rsx! {
        header { class: "page-head",
            h1 { "Todo list" }
            p { "Controlled input, dynamic keyed list, checkboxes and filter state. Tick an item, add a new one, delete some — the VirtualDom diffs the list and dioxus-native (or dioxus-web) updates the DOM." }
        }

        section { class: "panel",
            div { class: "todo-add",
                Input {
                    placeholder: "What needs doing?",
                    value: draft,
                    oninput: move |e: FormEvent| draft.set(e.value()),
                }
                Button { onclick: add_todo, "Add" }
            }

            div { class: "todo-filters",
                {filter_btn(Filter::All, "All")}
                {filter_btn(Filter::Active, "Active")}
                {filter_btn(Filter::Done, "Done")}
                span { class: "todo-count",
                    Badge { variant: BadgeVariant::Secondary, "{remaining()} of {total()} left" }
                }
            }

            if visible.is_empty() {
                div { class: "empty", "Nothing to show here — try another filter or add a todo." }
            }

            ul { class: "todo-list",
                for todo in visible {
                    li { key: "{todo.id}", class: if todo.done { "todo done" } else { "todo" },
                        Checkbox {
                            default_checked: if todo.done { CheckboxState::Checked } else { CheckboxState::Unchecked },
                            aria_label: "{todo.text}",
                            on_checked_change: move |state: CheckboxState| {
                                let id = todo.id;
                                let checked = state == CheckboxState::Checked;
                                if let Some(t) = todos.write().iter_mut().find(|t| t.id == id) {
                                    t.done = checked;
                                }
                            },
                        }
                        span { class: "todo-text", "{todo.text}" }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            onclick: move |_| {
                                let id = todo.id;
                                todos.write().retain(|t| t.id != id);
                            },
                            "Delete"
                        }
                    }
                }
            }

            div { class: "todo-foot",
                span { class: "muted", "{done_count()} done · {remaining()} remaining · {total()} total" }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: move |_| {
                        let done: Vec<usize> = todos().iter().filter(|t| t.done).map(|t| t.id).collect();
                        todos.write().retain(|t| !done.contains(&t.id));
                    },
                    "Clear completed"
                }
            }
        }
    }
}
