use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const TARGETS: &[(&str, &str)] = &[
    ("Copy link", lucide::LINK),
    ("Email", lucide::MAIL),
    ("Message", lucide::MESSAGE_SQUARE),
    ("Download", lucide::DOWNLOAD),
];

#[component]
pub fn DrawerControlled() -> impl IntoView {
    install_stylesheet("example-drawer-share", include_str!("controlled.css"));
    let open = RwSignal::new_local(false);
    let shared_via = RwSignal::new_local(None::<&'static str>);

    view! {
        column(class = "doc-stack drawer-share__host") {
            Button(class = "drawer-share-open", on:click = move |_| open.set(true)) {
                Lucide(icon = lucide::SHARE)
                "Share photo"
            }
            text(class = "drawer-share__note") {
                {move || match shared_via.get() {
                    Some(target) => format!("Last shared with: {target}"),
                    None => "Not shared yet.".to_owned(),
                }}
            }
            Drawer(open = open) {
                DrawerContent {
                    DrawerHeader {
                        DrawerTitle {"Share “Sunset over Lisbon”"}
                        DrawerDescription {"Pick where to send it."}
                    }
                    ShareTargets(open = open, shared_via = shared_via)
                }
            }
        }
    }
}

#[component]
fn ShareTargets(
    open: RwSignal<bool, LocalStorage>,
    shared_via: RwSignal<Option<&'static str>, LocalStorage>,
) -> impl IntoView {
    let targets = TARGETS
        .iter()
        .map(|(label, icon)| {
            let label = *label;
            view! {
                Button(
                    variant = ButtonVariant::Ghost,
                    class = "drawer-share__target",
                    on:click = move |_| {
                        shared_via.set(Some(label));
                        open.set(false);
                    }
                ) {
                    Lucide(icon = *icon, size = IconSize::Lg)
                    text {{label}}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();

    view! { row(class = "drawer-share") {{targets}} }
}
