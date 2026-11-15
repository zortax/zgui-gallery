use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const PLANS: &[(&str, &str, &str)] = &[
    ("Hobby", "$0", "For side projects"),
    ("Pro", "$12", "For one professional"),
    ("Team", "$40", "For a whole team"),
];

#[component]
pub fn ResponsiveCards() -> impl IntoView {
    install_stylesheet("example-layout-responsive", include_str!("responsive.css"));
    let width = RwSignal::new_local(720.0);
    let frame = NodeRef::new();
    // Measure the frame, and turn its width into a class. A media query answers for the
    // window; a measurement answers for any box.
    let size = frame.observe_content_size();
    let columns = move || {
        let css_width = size.get().width.0 / frame.scale();
        if css_width >= 640.0 {
            "wide"
        } else if css_width >= 420.0 {
            "medium"
        } else {
            "narrow"
        }
    };

    view! {
        column(class = "responsive") {
            row(class = "responsive__control") {
                Slider(value = width, min = 280.0, max = 760.0, label = "Frame width")
                Badge(variant = BadgeVariant::Secondary) {{move || columns().to_owned()}}
            }
            box(
                class = "responsive__frame",
                node_ref = frame,
                style:width = move || Some(format!("{}px", width.get())),
                attr:data-columns = move || Some(columns().to_owned())
            ) {
                {PLANS
                    .iter()
                    .map(|(name, price, note)| view! {
                        column(class = "plan") {
                            row(class = "plan__head") {
                                Lucide(icon = lucide::SPARKLES)
                                text(class = "plan__name") {{*name}}
                            }
                            text(class = "plan__price") {{*price}}
                            text(class = "plan__note") {{*note}}
                        }
                    }.into_view())
                    .collect::<Vec<_>>()}
            }
        }
    }
}
