use zgui::prelude::*;
use zgui::reactive::UnsyncCallback;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::format;

/// A size in MiB, set with a slider or typed. The slider writes the field's text; text that
/// reads as a size in range moves the slider, and anything else is left for the dialog's
/// message line to explain.
#[component]
pub fn SizeField(
    #[prop(into)] label: String,
    value: RwSignal<f64, LocalStorage>,
    text: RwSignal<String, LocalStorage>,
    /// The range, which is fixed while the dialog is open: its content is built again each time.
    min: f64,
    max: f64,
    invalid: Signal<bool, LocalStorage>,
) -> impl IntoView {
    let (lo, hi) = (min, max.max(min));
    let name = label.clone();
    let caption = NodeRef::new();
    let field = NodeRef::new();
    let slid = UnsyncCallback::new(move |v: f64| text.set(format::group(v.round() as u64)));
    let typed = UnsyncCallback::new(move |t: String| {
        if let Some(n) = format::parse_mib(&t)
            && (lo..=hi).contains(&(n as f64))
        {
            value.set(n as f64);
        }
    });

    view! {
        column(class = "dpart-size") {
            Label(node_ref = caption, control = field, class = "dpart-field__label") {{label}}
            row(class = "dpart-size__row") {
                Slider(
                    value = value,
                    min = lo,
                    max = hi,
                    step = 1.0,
                    on_change = slid,
                    labelled_by = caption,
                    class = "dpart-size__slider"
                )
                InputGroup(class = "dpart-size__input", invalid = invalid) {
                    InputGroupInput(
                        node_ref = field,
                        value = text,
                        on_change = typed,
                        invalid = invalid,
                        a11y:label = {name}
                    )
                    InputGroupAddon(align = InputGroupAddonAlign::InlineEnd) {
                        InputGroupText {"MiB"}
                    }
                }
            }
        }
    }
}
