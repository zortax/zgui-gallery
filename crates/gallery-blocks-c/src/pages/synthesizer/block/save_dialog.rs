use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::CATEGORIES;
use super::pointer::flag;
use super::save_form::SaveFormProps;
use super::synth::Synth;

/// Save as: a dialog that names the sound and files it under a category, opened by its button
/// or Ctrl+S. It opens with the current preset's name and a number after it, which is free, so
/// Save works at once.
#[component]
pub fn SaveDialog(synth: Synth) -> impl IntoView {
    let open = synth.library.saving;
    let name = RwSignal::new_local(String::new());
    let category = RwSignal::new_local(CATEGORIES[0].to_owned());
    let prefill = move || {
        let library = synth.library;
        let Some(entry) = library.entry(library.current.get_untracked()) else {
            return;
        };
        let free = (2..)
            .map(|n| format!("{} {n}", entry.name))
            .find(|candidate| library.problem(candidate, entry.category).is_none())
            .unwrap_or_default();
        name.set(free);
        category.set(entry.category.to_owned());
    };
    // Each time the dialog opens, from the button or the keys, it starts from the current preset.
    let fill = RenderEffect::new(move |was: Option<bool>| {
        let now = open.get();
        if now && was != Some(true) {
            prefill();
        }
        now
    });
    on_cleanup_local(move || drop(fill));

    view! {
        Dialog(open = open) {
            Tooltip {
                TooltipTrigger {
                    DialogTrigger(
                        variant = ButtonVariant::Ghost,
                        size = ButtonSize::IconSm,
                        class = "syn-presets__save",
                        attr:data-pending = move || flag(synth.modified()),
                        a11y:label = "Save preset as…"
                    ) {
                        Lucide(icon = lucide::SAVE, size = IconSize::Sm)
                    }
                }
                TooltipContent {"Save preset as… (Ctrl+S)"}
            }
            DialogContent(class = "syn-save") {
                DialogHeader {
                    DialogTitle {"Save preset"}
                    DialogDescription {
                        "Files the current sound in the browser under a name and a category."
                    }
                }
                SaveForm(synth = synth, name = name, category = category, open = open)
            }
        }
    }
}
