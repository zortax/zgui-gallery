use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::client::Client;
use super::data::CATEGORIES;
use super::hint_line::HintLineProps;

/// Add: paste a magnet link, a web address or the path of a .torrent file. What was pasted is
/// read as it is typed, and the message line under it says what will be added or why it
/// cannot be. Add, or Enter in the field, does nothing until there is something to add.
#[component]
pub fn AddDialog(client: Client) -> impl IntoView {
    let a = client.adding;
    let toasts = StoredValue::new_local(use_toaster());
    let problem = Signal::derive_local(move || client.draft().err());
    let ready = Signal::derive_local(move || client.draft().ok().flatten().map(|d| d.summary()));
    let blocked = Signal::derive_local(move || ready.with(Option::is_none));
    let invalid = Signal::derive_local(move || problem.with(Option::is_some));
    let add = move || {
        let started = a.start.get_untracked();
        if let Some(name) = client.add() {
            let detail = if started {
                "It joins the end of the queue."
            } else {
                "It is paused until you start it."
            };
            toasts.with_value(|t| {
                if let Some(t) = t {
                    t.push(Toast::new(format!("Added “{name}”")).description(detail));
                }
            });
        }
    };
    let (field, start, start_label, category) = (
        NodeRef::new(),
        NodeRef::new(),
        NodeRef::new(),
        NodeRef::new(),
    );

    view! {
        Dialog(open = a.open) {
            DialogContent(class = "xfer-add") {
                DialogHeader {
                    DialogTitle {"Add torrent or URL"}
                    DialogDescription {"Torrents join the swarm; web addresses download over eight connections."}
                }
                column(class = "xfer-add__form") {
                    column(class = "xfer-field") {
                        Label(control = field, class = "xfer-field__label") {"Magnet link, URL or .torrent file"}
                        InputGroup(invalid = invalid, class = "xfer-add__source") {
                            InputGroupAddon { Lucide(icon = lucide::MAGNET) }
                            InputGroupInput(
                                node_ref = field,
                                value = a.text,
                                placeholder = "magnet:?xt=urn:btih:…",
                                class = "xfer-add__input",
                                on:key_down = move |ev| {
                                    if matches!(&ev.key, Key::Named(NamedKey::Enter)) {
                                        add();
                                        ev.prevent_default();
                                    }
                                }
                            )
                        }
                        HintLine(
                            hint = "Paste a magnet link, an http(s) address or the path of a .torrent file.",
                            ready = ready,
                            problem = problem
                        )
                    }
                    row(class = "xfer-add__options") {
                        column(class = "xfer-field xfer-add__category") {
                            Label(node_ref = category, class = "xfer-field__label") {"Category"}
                            Select(value = a.category) {
                                SelectTrigger(labelled_by = category, size = SelectTriggerSize::Sm, class = "xfer-add__category-trigger") {
                                    SelectValue()
                                }
                                SelectContent(class = "xfer-select") {
                                    SelectItem(value = "auto") {
                                        Lucide(icon = lucide::SPARKLES, size = IconSize::Sm)
                                        "From the file name"
                                    }
                                    SelectSeparator()
                                    CategoryItems()
                                }
                            }
                        }
                        row(class = "xfer-add__start") {
                            Switch(node_ref = start, checked = a.start, size = SwitchSize::Sm, labelled_by = start_label)
                            Label(node_ref = start_label, control = start) {"Start at once"}
                        }
                    }
                }
                DialogFooter {
                    DialogClose(variant = ButtonVariant::Outline) {"Cancel"}
                    Button(class = "xfer-add__confirm", disabled = blocked, on:click = move |_| add()) {
                        Lucide(icon = lucide::PLUS, size = IconSize::Sm)
                        "Add"
                    }
                }
            }
        }
    }
}

/// One item per category, for the category select.
#[component]
fn CategoryItems() -> impl IntoView {
    CATEGORIES
        .iter()
        .enumerate()
        .map(|(i, (kind, name))| {
            view! {
                SelectItem(value = i.to_string()) {
                    Lucide(icon = kind.icon(), size = IconSize::Sm)
                    text {{*name}}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>()
}
