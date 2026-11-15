use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
// The derive generates `reactive_stores::…` paths, so every module that derives `Store` needs it.
use zgui::reactive::store::reactive_stores;
use zgui::reactive::{Field, Patch, Store};
use zgui::{component, view};
use zgui_ui::prelude::*;

/// A mixer: three independent levels in one struct.
#[derive(Clone, Debug, PartialEq, Store, Patch)]
struct Mixer {
    music: u32,
    effects: u32,
    voice: u32,
}

impl Default for Mixer {
    fn default() -> Self {
        Self {
            music: 60,
            effects: 40,
            voice: 80,
        }
    }
}

#[component]
pub fn StoreMixer() -> impl IntoView {
    install_stylesheet("example-reactivity-store", include_str!("store.css"));
    let mixer = Store::new(Mixer::default());

    view! {
        column(class = "mixer") {
            // Each channel gets one field. Writing one wakes only that field's readers.
            Channel(name = "Music", level = mixer.music().into())
            Channel(name = "Effects", level = mixer.effects().into())
            Channel(name = "Voice", level = mixer.voice().into())
            row(class = "doc-row") {
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    // `patch` compares field by field and notifies only the fields that differ.
                    on:click = move |_| mixer.patch(Mixer::default())
                ) {"Defaults"}
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Sm,
                    on:click = move |_| mixer.patch(Mixer { music: 0, ..mixer.get_untracked() })
                ) {"Mute music"}
            }
        }
    }
}

/// One channel. It takes a `Field<u32>`, so it works with any store that has such a field.
#[component]
fn Channel(#[prop(into)] name: String, level: Field<u32>) -> impl IntoView {
    let renders = StoredValue::new(0_u32);

    view! {
        row(class = "mixer__channel") {
            text(class = "mixer__name") {{name}}
            box(class = "mixer__track") {
                box(
                    class = "mixer__fill",
                    style:width = move || Some(format!("{}%", level.get()))
                )
            }
            Button(
                variant = ButtonVariant::Outline,
                size = ButtonSize::IconSm,
                a11y:label = "Quieter",
                on:click = move |_| level.update(|l| *l = l.saturating_sub(10))
            ) {
                Lucide(icon = lucide::MINUS)
            }
            Button(
                variant = ButtonVariant::Outline,
                size = ButtonSize::IconSm,
                a11y:label = "Louder",
                on:click = move |_| level.update(|l| *l = (*l + 10).min(100))
            ) {
                Lucide(icon = lucide::PLUS)
            }
            text(class = "mixer__renders") {
                {move || {
                    level.track();
                    renders.update_value(|n| *n += 1);
                    format!("{} · woke {}×", level.get_untracked(), renders.get_value())
                }}
            }
        }
    }
}
