use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::input_group::InputGroupButtonSize;
use zgui_ui::prelude::*;

const CSS: &str = include_str!("textarea.css");

#[component]
pub fn InputGroupComposer() -> impl IntoView {
    install_stylesheet("example-input-group-textarea", CSS);
    let message = RwSignal::new_local(String::new());
    let sent = RwSignal::new_local(Vec::<String>::new());
    let empty = Signal::derive_local(move || message.with(|text| text.trim().is_empty()));
    let send = move || {
        let text = message.get_untracked();
        if !text.trim().is_empty() {
            sent.update(|all| all.push(text));
            message.set(String::new());
        }
    };

    view! {
        column(class = "composer") {
            for line in move || sent.get().into_iter().enumerate().collect::<Vec<_>>(),
                key = |(index, _): &(usize, String)| *index
            {
                text(class = "composer__bubble") {{line.1.clone()}}
            }
            InputGroup {
                InputGroupTextarea(
                    value = message,
                    placeholder = "Ask, search or make anything…",
                    a11y:label = "Message",
                    class = "composer-input" // gallery:hide
                )
                InputGroupAddon(align = InputGroupAddonAlign::BlockEnd) {
                    InputGroupButton(
                        variant = ButtonVariant::Outline,
                        size = InputGroupButtonSize::IconXs,
                        a11y:label = "Attach a file"
                    ) {
                        Lucide(icon = lucide::PAPERCLIP)
                    }
                    InputGroupButton(size = InputGroupButtonSize::Xs) {
                        Lucide(icon = lucide::AT_SIGN)
                        "Mention"
                    }
                    InputGroupText(class = "composer__count") {
                        {move || format!("{} / 2000", message.with(|text| text.chars().count()))}
                    }
                    InputGroupButton(
                        variant = ButtonVariant::Default,
                        size = InputGroupButtonSize::IconXs,
                        disabled = empty,
                        a11y:label = "Send",
                        on:click = move |_| send()
                    ) {
                        Lucide(icon = lucide::ARROW_UP)
                    }
                }
            }
        }
    }
}
