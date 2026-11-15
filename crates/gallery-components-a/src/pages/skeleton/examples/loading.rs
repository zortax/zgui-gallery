use core::time::Duration;

use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("loading.css");

const SAM: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/avatars/sam.png");

#[component]
pub fn SkeletonLoading() -> impl IntoView {
    install_stylesheet("example-skeleton-loading", CSS);
    let loading = RwSignal::new_local(true);
    let timer = StoredValue::new_local(None::<zgui::view::time::TimeoutHandle>);
    // Taken in the body, because the press that reloads is handled outside this scope.
    let clock = StoredValue::new_local(Timers::current().expect("a body runs in a window"));
    // A real application starts a request here and clears `loading` when it answers.
    let load = move || {
        loading.set(true);
        let finish = move || loading.set(false);
        let done = clock.with_value(|clock| clock.set_timeout(Duration::from_millis(1600), finish));
        timer.set_value(Some(done));
    };
    load();

    view! {
        column(class = "sk-loading") {
            Card(class = "sk-loading__card") {
                CardContent(class = "sk-loading__body") {
                    if move || loading.get() {
                        row(class = "sk-loading__row") {
                            Skeleton(class = "sk-loading__avatar")
                            column(class = "sk-loading__lines") {
                                Skeleton(class = "sk-loading__line-md", style:width = "60%")
                                Skeleton(class = "sk-loading__line-sm", style:width = "40%")
                            }
                        }
                        column(class = "sk-loading__lines") {
                            Skeleton(class = "sk-loading__line-sm")
                            Skeleton(class = "sk-loading__line-sm")
                            Skeleton(class = "sk-loading__line-sm", style:width = "75%")
                        }
                    } else {
                        row(class = "sk-loading__row") {
                            Avatar(size = AvatarSize::Lg, src = SAM, label = "Sam Rivera") {"SR"}
                            column(class = "sk-loading__lines") {
                                text(class = "sk-loading__name") {"Sam Rivera"}
                                text(class = "sk-loading__muted") {"Design lead · Lisbon"}
                            }
                        }
                        text(class = "sk-loading__bio") {
                            "Sam leads the design system team and cares about type, motion and \
                             the small details that make an interface feel calm."
                        }
                    }
                }
            }
            Button(
                variant = ButtonVariant::Outline,
                size = ButtonSize::Sm,
                disabled = loading,
                on:click = move |_| load()
            ) {
                Lucide(icon = lucide::REFRESH_CW)
                "Reload"
            }
        }
    }
}
