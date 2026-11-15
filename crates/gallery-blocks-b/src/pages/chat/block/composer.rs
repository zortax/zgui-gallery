use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// The field at the bottom of a thread. Enter or the send button hands the text to
/// `on_send` and clears the field.
#[component]
pub fn Composer(on_send: UnsyncCallback<String>) -> impl IntoView {
    let draft = RwSignal::new_local(String::new());
    let empty = Signal::derive_local(move || draft.with(|text| text.trim().is_empty()));
    let send = move || {
        let text = draft.get_untracked().trim().to_owned();
        if !text.is_empty() {
            on_send.run(text);
            draft.set(String::new());
        }
    };

    view! {
        row(class = "chat-composer") {
            InputGroup(class = "chat-composer__group") {
                InputGroupAddon {
                    InputGroupButton(
                        size = InputGroupButtonSize::IconXs,
                        a11y:label = "Attach a file"
                    ) {
                        Lucide(icon = lucide::PAPERCLIP)
                    }
                }
                InputGroupInput(
                    value = draft,
                    placeholder = "Write a message…",
                    a11y:label = "Message",
                    on:key_down = move |ev| {
                        if ev.key == Key::Named(NamedKey::Enter) && !ev.modifiers.shift() {
                            ev.prevent_default();
                            send();
                        }
                    }
                )
                InputGroupAddon(align = InputGroupAddonAlign::InlineEnd) {
                    InputGroupButton(
                        size = InputGroupButtonSize::IconXs,
                        a11y:label = "Add an emoji"
                    ) {
                        Lucide(icon = lucide::SMILE)
                    }
                    InputGroupButton(
                        variant = ButtonVariant::Default,
                        size = InputGroupButtonSize::IconSm,
                        disabled = empty,
                        a11y:label = "Send",
                        on:click = move |_| send()
                    ) {
                        Lucide(icon = lucide::SEND_HORIZONTAL)
                    }
                }
            }
        }
    }
}
