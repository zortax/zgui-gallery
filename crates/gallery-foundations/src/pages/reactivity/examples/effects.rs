use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

const REPLIES: &[&str] = &[
    "Signals hold state.",
    "Holes re-run when what they read changes.",
    "Effects reach outside the view.",
    "Dropping an effect's handle stops it.",
];

#[component]
pub fn EffectAutoscroll() -> impl IntoView {
    install_stylesheet("example-reactivity-effects", include_str!("effects.css"));
    let messages = RwSignal::new(vec!["Write something, or press Ask.".to_owned()]);
    let draft = RwSignal::new_local(String::new());
    let end = NodeRef::new();

    // Scrolling is an imperative node operation, which no view attribute can describe: an effect.
    // It tracks the log's length and keeps the newest line in view.
    let following = RenderEffect::new(move |_| {
        messages.with(Vec::len);
        end.scroll_to(ScrollTarget::IntoViewEnd, ScrollBehavior::Smooth);
    });
    // An effect lives as long as its handle. Hand it to the component's cleanup.
    on_cleanup_local(move || drop(following));

    let send = move || {
        let text = draft.get_untracked();
        if !text.trim().is_empty() {
            messages.update(|log| log.push(text.trim().to_owned()));
            draft.set(String::new());
        }
    };
    let ask = move |_: &mut EventCx<'_, events::Click>| {
        messages.update(|log| {
            let reply = REPLIES[log.len() % REPLIES.len()];
            log.push(reply.to_owned());
        });
    };

    view! {
        column(class = "chat") {
            scroll(class = "chat__log") {
                column(class = "chat__lines") {
                    for line in move || messages.get().into_iter().enumerate().collect::<Vec<_>>(),
                        key = |line: &(usize, String)| line.0 {
                        text(class = "chat__line") {{line.1.clone()}}
                    }
                    box(class = "chat__end", node_ref = end)
                }
            }
            row(class = "chat__compose") {
                Input(
                    value = draft,
                    placeholder = "Message",
                    class = "chat__input",
                    on:key_down = move |ev| {
                        if ev.key == Key::Named(NamedKey::Enter) {
                            send();
                        }
                    }
                )
                Button(on:click = move |_| send()) {"Send"}
                Button(variant = ButtonVariant::Outline, on:click = ask) {
                    Lucide(icon = lucide::SPARKLES)
                    "Ask"
                }
            }
        }
    }
}
