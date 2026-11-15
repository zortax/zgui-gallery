use zgui::prelude::*;
use zgui::{component, view};

use super::channel_models::ChannelModelsProps;
use super::color_preview::ColorPreviewProps;
use super::contrast_panel::ContrastPanelProps;
use super::hex_field::HexFieldProps;
use super::lab::Lab;

/// The right-hand pane: the colour as code, its channels in three models, and its contrast.
#[component]
pub fn InspectorPane(lab: Lab) -> impl IntoView {
    view! {
        column(class = "lab-inspector") {
            column(class = "lab-section") {
                text(class = "lab-section__title") {"Colour"}
                row(class = "lab-current") {
                    ColorPreview(lab = lab)
                    HexField(lab = lab)
                }
            }
            ChannelModels(lab = lab)
            ContrastPanel(lab = lab)
        }
    }
}
