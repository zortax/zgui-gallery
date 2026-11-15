use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::channel::Channel;
use super::channel_group::ChannelGroupProps;
use super::gamut_hint::GamutHintProps;
use super::lab::Lab;
use super::paint::Format;

/// The colour models the channels can be shown in.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
enum Model {
    Hsv,
    Rgb,
    Oklch,
}

impl Model {
    fn key(self) -> &'static str {
        match self {
            Model::Hsv => "hsv",
            Model::Rgb => "rgb",
            Model::Oklch => "oklch",
        }
    }
}

/// The channels of one model at a time. All three groups are built once and stacked in one
/// grid cell; switching cross-fades between them, so the pane below never moves and a field
/// being edited keeps its state.
#[component]
pub fn ChannelModels(lab: Lab) -> impl IntoView {
    let model = RwSignal::new_local(Model::Oklch);
    let pick = Binding::controlled(
        Signal::derive_local(move || vec![model.get().key().to_owned()]),
        move |value: Vec<String>| {
            let picked = [Model::Hsv, Model::Rgb, Model::Oklch]
                .into_iter()
                .find(|m| value.first().is_some_and(|key| key == m.key()));
            if let Some(picked) = picked {
                model.set(picked);
            }
        },
    );
    let active = move |which: Model| move || (model.get() == which).then(|| "true".to_owned());

    view! {
        column(class = "lab-section") {
            row(class = "lab-section__head") {
                ToggleGroup(
                    value = pick,
                    size = ToggleSize::Sm,
                    label = "Channels of colour model",
                    class = "lab-models__switch"
                ) {
                    ToggleGroupItem(value = "hsv", label = "HSV") {"HSV"}
                    ToggleGroupItem(value = "rgb", label = "RGB") {"RGB"}
                    ToggleGroupItem(value = "oklch", label = "OKLCH") {"OKLCH"}
                }
            }
            stack(class = "lab-models") {
                box(class = "lab-model", attr:data-active = active(Model::Hsv)) {
                    ChannelGroup(lab = lab, channels = Channel::HSV)
                }
                box(class = "lab-model", attr:data-active = active(Model::Rgb)) {
                    ChannelGroup(lab = lab, channels = Channel::RGB, format = Format::Rgb)
                }
                box(class = "lab-model", attr:data-active = active(Model::Oklch)) {
                    ChannelGroup(lab = lab, channels = Channel::OKLCH, format = Format::Oklch)
                }
            }
            GamutHint(lab = lab)
        }
    }
}
