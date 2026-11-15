use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::pointer::flag;
use super::preset_options::PresetOptionsProps;
use super::save_dialog::SaveDialogProps;
use super::synth::Synth;

/// The preset browser: the previous and next arrows around a select that lists every preset by
/// category, and the save-as button. The select shows the preset's category and name, and a dot
/// once the sound has been changed since it was loaded; the dot is always there and only fades,
/// so the name never moves.
#[component]
pub fn PresetBrowser(synth: Synth) -> impl IntoView {
    let library = synth.library;
    let chosen = Binding::controlled(
        Signal::derive_local(move || library.current.get().to_string()),
        move |id: String| {
            if let Ok(id) = id.parse() {
                synth.choose(id);
            }
        },
    );
    let entry = move || library.entry(library.current.get());
    let name = move || entry().map(|e| e.name).unwrap_or_default();
    let category = move || entry().map_or("", |e| e.category);

    view! {
        row(class = "syn-presets") {
            Tooltip {
                TooltipTrigger {
                    Button(
                        variant = ButtonVariant::Ghost,
                        size = ButtonSize::IconSm,
                        class = "syn-presets__prev",
                        a11y:label = "Previous preset",
                        on:click = move |_| synth.step_preset(-1)
                    ) {
                        Lucide(icon = lucide::CHEVRON_LEFT, size = IconSize::Sm)
                    }
                }
                TooltipContent {"Previous preset"}
            }
            Select(value = chosen) {
                SelectTrigger(
                    size = SelectTriggerSize::Sm,
                    label = "Preset",
                    class = "syn-presets__trigger"
                ) {
                    row(class = "syn-presets__shown") {
                        text(class = "syn-presets__category") {{move || category()}}
                        text(class = "syn-presets__name") {{move || name()}}
                        box(
                            class = "syn-presets__modified",
                            attr:data-shown = move || flag(synth.modified()),
                            a11y:label = "Changed since loaded"
                        )
                    }
                }
                SelectContent(class = "syn-presets__list") {
                    PresetOptions(synth = synth)
                }
            }
            Tooltip {
                TooltipTrigger {
                    Button(
                        variant = ButtonVariant::Ghost,
                        size = ButtonSize::IconSm,
                        class = "syn-presets__next",
                        a11y:label = "Next preset",
                        on:click = move |_| synth.step_preset(1)
                    ) {
                        Lucide(icon = lucide::CHEVRON_RIGHT, size = IconSize::Sm)
                    }
                }
                TooltipContent {"Next preset"}
            }
            SaveDialog(synth = synth)
        }
    }
}
