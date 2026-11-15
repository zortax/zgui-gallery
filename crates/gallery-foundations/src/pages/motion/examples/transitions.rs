use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// The easing tokens, by the name the toggle group uses.
const EASINGS: &[(&str, &str)] = &[
    ("standard", "var(--zui-motion-ease-standard)"),
    ("out", "var(--zui-motion-ease-out)"),
    ("in", "var(--zui-motion-ease-in)"),
    ("linear", "var(--zui-motion-ease-linear)"),
];

#[component]
pub fn TransitionTrack() -> impl IntoView {
    install_stylesheet(
        "example-motion-transitions",
        include_str!("transitions.css"),
    );
    let at_end = RwSignal::new(false);
    let easing = RwSignal::new_local(vec!["standard".to_owned()]);
    let ease = move || {
        let name = easing.get().first().cloned().unwrap_or_default();
        EASINGS
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| value.to_string())
    };
    let side = move || Some(if at_end.get() { "end" } else { "start" }.to_owned());

    view! {
        column(class = "track-demo") {
            row(class = "track-demo__controls") {
                ToggleGroup(
                    value = easing,
                    variant = ToggleVariant::Outline,
                    size = ToggleSize::Sm,
                    label = "Easing"
                ) {
                    ToggleGroupItem(value = "standard") {"standard"}
                    ToggleGroupItem(value = "out") {"ease-out"}
                    ToggleGroupItem(value = "in") {"ease-in"}
                    ToggleGroupItem(value = "linear") {"linear"}
                }
                Button(size = ButtonSize::Sm, on:click = move |_| at_end.update(|e| *e = !*e)) {
                    Lucide(icon = lucide::MOVE_HORIZONTAL)
                    "Move"
                }
            }
            // The view only flips an attribute. The sheet declares the transition, and the
            // engine runs it: no frame callback, no timer, no signal per frame.
            box(class = "track", var:--ease = ease) {
                box(
                    class = "track__puck",
                    attr:data-side = side
                )
            }
        }
    }
}
