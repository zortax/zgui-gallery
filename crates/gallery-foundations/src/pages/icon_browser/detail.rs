//! The panel that shows the selected icon.

use gallery_kit::code::use_copy;
use gallery_kit::icons::{LucideEntry, LucideProps, lucide};
use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::state::{Browser, category_label};

/// The panel. Keyed by the selection, so each icon gets a fresh panel and code block.
#[component]
pub(crate) fn IconDetail(browser: Browser) -> impl IntoView {
    view! {
        column(class = "ib-detail") {
            for index in move || browser.selected.get().into_iter().collect::<Vec<_>>(),
                key = |index: &u16| *index {
                DetailBody(browser = browser, entry = &lucide::ALL[usize::from(index)])
            }
            if move || browser.selected.get().is_none() {
                text(class = "ib-detail__none") {"Select an icon to see how to use it."}
            } else {}
        }
    }
}

/// Everything about one icon.
#[component]
fn DetailBody(browser: Browser, entry: &'static LucideEntry) -> impl IntoView {
    let path = format!("lucide::{}", entry.const_name);
    let usage = [
        "use gallery_kit::icons::LucideProps;",
        "use gallery_kit::icons::lucide;",
        "",
        &format!("Lucide(icon = {path})"),
    ]
    .join("\n");
    let copy_path = Signal::stored_local(path.clone());
    let copied = RwSignal::new_local(None::<&'static str>);
    // The clipboard is found through context, so take it here: a listener runs outside the
    // component's scope.
    let clipboard = use_copy();
    let copy = move |what: &'static str, text: &'static str| {
        let clipboard = clipboard.clone();
        move |_: &mut EventCx<'_, events::Click>| {
            clipboard(text.to_owned());
            copied.set(Some(what));
        }
    };

    view! {
        column(class = "ib-detail__body") {
            box(class = "ib-detail__stage") {
                Lucide(icon = entry.svg, class = "ib-detail__hero", label = entry.name)
            }
            row(class = "ib-detail__sizes") {
                {[16, 20, 24, 32]
                    .into_iter()
                    .map(|px| view! {
                        column(class = "ib-detail__size") {
                            Lucide(icon = entry.svg, var:--zui-icon-size = Some(format!("{px}px")))
                            text {{format!("{px}")}}
                        }
                    }.into_view())
                    .collect::<Vec<_>>()}
            }
            column(class = "ib-detail__head") {
                row(class = "ib-detail__title-row") {
                    text(class = "ib-detail__title") {{entry.name}}
                    {entry.deprecated.then(|| view! {
                        Badge(variant = BadgeVariant::Warning) {"deprecated"}
                    }.into_view())}
                }
                row(class = "ib-detail__const") {
                    text(class = "ib-detail__path") {{path}}
                    CopyButton(text = copy_path, label = "Copy the constant's path")
                }
            }
            CodeBlock(code = usage, lang = Lang::Rust)
            row(class = "ib-detail__actions") {
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    on:click = copy("name", entry.name)
                ) {
                    Lucide(icon = lucide::TYPE)
                    "Name"
                }
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    on:click = copy("const", entry.const_name)
                ) {
                    Lucide(icon = lucide::BRACES)
                    "Const"
                }
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    on:click = copy("SVG", entry.svg)
                ) {
                    Lucide(icon = lucide::FILE_CODE)
                    "SVG"
                }
            }
            text(class = "ib-detail__copied") {
                {move || copied.get().map(|what| format!("Copied the {what}.")).unwrap_or_default()}
            }
            column(class = "ib-detail__meta") {
                text(class = "ib-detail__label") {"Categories"}
                row(class = "ib-detail__chips") {
                    {entry
                        .categories
                        .iter()
                        .map(|category| view! {
                            Button(
                                variant = ButtonVariant::Secondary,
                                size = ButtonSize::Xs,
                                on:click = move |_| browser.category.set((*category).to_owned())
                            ) {{category_label(category)}}
                        }.into_view())
                        .collect::<Vec<_>>()}
                }
                text(class = "ib-detail__label") {"Tags"}
                text(class = "ib-detail__tags") {
                    {if entry.tags.is_empty() { "none".to_owned() } else { entry.tags.join(", ") }}
                }
            }
        }
    }
}
