use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::input_group::InputGroupButtonSize;
use zgui_ui::prelude::*;

const LINK: &str = "https://zgui.app/invite/k7Qw2";

#[component]
pub fn InputGroupButtons() -> impl IntoView {
    let query = RwSignal::new_local(String::from("date picker"));
    let copied = RwSignal::new_local(false);
    // Taken once while the component is built; the listener uses this copy.
    let clipboard = try_use_clipboard();
    let copy_icon = Signal::derive_local(move || {
        if copied.get() {
            lucide::CHECK
        } else {
            lucide::COPY
        }
    });

    view! {
        column(class = "doc-stack") {
            InputGroup {
                InputGroupInput(default_value = LINK, a11y:label = "Invite link")
                InputGroupAddon(align = InputGroupAddonAlign::InlineEnd) {
                    InputGroupButton(
                        size = InputGroupButtonSize::IconXs,
                        a11y:label = "Copy link",
                        on:click = move |_| {
                            if let Some(clipboard) = clipboard.as_ref() {
                                clipboard.set_text(ClipboardKind::Standard, LINK);
                                copied.set(true);
                            }
                        }
                    ) {
                        Lucide(icon = copy_icon)
                    }
                }
            }
            InputGroup {
                InputGroupAddon {
                    Lucide(icon = lucide::SEARCH)
                }
                InputGroupInput(value = query, placeholder = "Search…", a11y:label = "Search")
                InputGroupAddon(align = InputGroupAddonAlign::InlineEnd) {
                    if move || !query.with(String::is_empty) {
                        InputGroupButton(
                            size = InputGroupButtonSize::IconXs,
                            a11y:label = "Clear search",
                            on:click = move |_| query.set(String::new())
                        ) {
                            Lucide(icon = lucide::X)
                        }
                    } else {}
                }
            }
            InputGroup {
                InputGroupInput(placeholder = "Ask a question…", a11y:label = "Question")
                InputGroupAddon(align = InputGroupAddonAlign::InlineEnd) {
                    InputGroupButton(
                        variant = ButtonVariant::Secondary,
                        size = InputGroupButtonSize::Sm
                    ) {"Search"}
                }
            }
        }
    }
}
