//! The display tiles: buttons, badges, alerts, progress and sliders.

use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// Every button variant and a few sizes.
#[component]
pub(crate) fn ButtonsTile() -> impl IntoView {
    view! {
        Card(class = "sink__card") {
            CardHeader {
                CardTitle {"Buttons"}
                CardDescription {"Six variants, four sizes, icons and a busy state."}
            }
            CardContent {
                column(class = "sink__form") {
                    row(class = "sink__wrap") {
                        Button {"Primary"}
                        Button(variant = ButtonVariant::Secondary) {"Secondary"}
                    }
                    row(class = "sink__wrap") {
                        Button(variant = ButtonVariant::Outline) {"Outline"}
                        Button(variant = ButtonVariant::Ghost) {"Ghost"}
                        Button(variant = ButtonVariant::Link) {"Link"}
                    }
                    row(class = "sink__wrap") {
                        Button(variant = ButtonVariant::Destructive) {
                            Lucide(icon = lucide::TRASH_2)
                            text {"Delete"}
                        }
                        Button(variant = ButtonVariant::Secondary, disabled = true) {
                            Spinner()
                            text {"Saving"}
                        }
                    }
                    row(class = "sink__wrap") {
                        Button(size = ButtonSize::Xs, variant = ButtonVariant::Outline) {"Xs"}
                        Button(size = ButtonSize::Sm, variant = ButtonVariant::Outline) {"Small"}
                        Button(size = ButtonSize::Lg) {
                            Lucide(icon = lucide::ROCKET)
                            text {"Deploy"}
                        }
                        Button(size = ButtonSize::Icon, variant = ButtonVariant::Outline, a11y:label = "Settings") {
                            Lucide(icon = lucide::SETTINGS)
                        }
                    }
                    row(class = "sink__wrap") {
                        ButtonGroup {
                            Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm) {"Day"}
                            Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm) {"Week"}
                            Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm) {"Month"}
                        }
                    }
                }
            }
        }
    }
}

/// Every badge variant, keyboard keys and a skeleton.
#[component]
pub(crate) fn BadgesTile() -> impl IntoView {
    view! {
        Card(class = "sink__card") {
            CardHeader {
                CardTitle {"Badges & keys"}
            }
            CardContent {
                column(class = "sink__form") {
                    row(class = "sink__wrap") {
                        Badge {"Default"}
                        Badge(variant = BadgeVariant::Secondary) {"Secondary"}
                        Badge(variant = BadgeVariant::Outline) {"Outline"}
                        Badge(variant = BadgeVariant::Success) {
                            Lucide(icon = lucide::CIRCLE_CHECK)
                            text {"Passing"}
                        }
                        Badge(variant = BadgeVariant::Warning) {"Pending"}
                        Badge(variant = BadgeVariant::Destructive) {"Failed"}
                    }
                    row(class = "sink__wrap") {
                        text(class = "sink__hint") {"Search"}
                        KbdGroup {
                            Kbd {"Ctrl"}
                            Kbd {"K"}
                        }
                        text(class = "sink__hint") {"Save"}
                        KbdGroup {
                            Kbd {"Ctrl"}
                            Kbd {"S"}
                        }
                    }
                    row(class = "sink__row") {
                        Skeleton(class = "sink__skeleton-avatar")
                        column(class = "sink__grow sink__skeleton-lines") {
                            Skeleton(class = "sink__skeleton-line")
                            Skeleton(class = "sink__skeleton-line sink__skeleton-line--short")
                        }
                    }
                }
            }
        }
    }
}

/// A plain alert and a destructive one.
#[component]
pub(crate) fn AlertsTile() -> impl IntoView {
    view! {
        column(class = "sink__stack") {
            Alert(live = false) {
                AlertTitle {"Heads up!"}
                AlertDescription {"You can add components to your app using the prelude."}
            }
            Alert(variant = AlertVariant::Destructive, live = false) {
                AlertTitle {"Payment failed"}
                AlertDescription {"Your card was declined. Update your billing details."}
            }
        }
    }
}

/// Progress bars and sliders.
#[component]
pub(crate) fn ProgressTile() -> impl IntoView {
    view! {
        Card(class = "sink__card") {
            CardHeader {
                CardTitle {"Storage"}
                CardDescription {"68.4 GB of 100 GB used."}
            }
            CardContent {
                column(class = "sink__form") {
                    Progress(value = Some(68.0), label = "Storage")
                    row(class = "sink__row sink__row--between") {
                        text(class = "sink__hint") {"Volume"}
                        text(class = "sink__hint sink__mono") {"72%"}
                    }
                    Slider(default_value = 72.0, label = "Volume")
                    row(class = "sink__row sink__row--between") {
                        text(class = "sink__hint") {"Quality"}
                        text(class = "sink__hint sink__mono") {"30%"}
                    }
                    Slider(default_value = 30.0, label = "Quality")
                    Progress(label = "Syncing")
                }
            }
        }
    }
}
