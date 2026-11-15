use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// A release panel: a few signals, a derived value and a handful of components.
#[component]
pub fn ReleaseShowcase() -> impl IntoView {
    install_stylesheet(
        "example-introduction-showcase",
        include_str!("showcase.css"),
    );
    let rollout = RwSignal::new_local(35.0_f64);
    let notify = RwSignal::new_local(true);
    let channel = RwSignal::new_local(String::from("beta"));
    // Derived state is a closure: it runs again whenever a signal it reads changes.
    let summary = move || {
        let people = (rollout.get() * 1_284.0).round() as u32;
        let (thousands, rest) = (people / 1_000, people % 1_000);
        let people = if thousands > 0 {
            format!("{thousands},{rest:03}")
        } else {
            rest.to_string()
        };
        format!("{people} of 128,400 people on {}", channel.get())
    };

    view! {
        Card(class = "showcase") {
            CardHeader {
                CardTitle {"Release 0.1.4"}
                CardDescription {{summary}}
                CardAction {
                    Badge(variant = BadgeVariant::Success) {
                        Lucide(icon = lucide::CIRCLE_CHECK)
                        "Healthy"
                    }
                }
            }
            CardContent(class = "showcase__body") {
                Tabs(value = channel, label = "Channel") {
                    TabsList {
                        TabsTrigger(value = "beta") {"Beta"}
                        TabsTrigger(value = "stable") {"Stable"}
                        TabsTrigger(value = "nightly") {"Nightly"}
                    }
                }
                column(class = "showcase__field") {
                    row(class = "showcase__label") {
                        text {"Rollout"}
                        spacer()
                        text(class = "showcase__value") {{move || format!("{:.0}%", rollout.get())}}
                    }
                    Slider(value = rollout, label = "Rollout")
                    Progress(
                        value = Signal::derive_local(move || Some(rollout.get())),
                        label = "Rollout progress"
                    )
                }
                row(class = "showcase__label") {
                    Switch(checked = notify, a11y:label = "Notify subscribers")
                    text {"Notify subscribers"}
                }
            }
            CardFooter(class = "showcase__footer") {
                Button(variant = ButtonVariant::Outline, on:click = move |_| rollout.set(0.0)) {
                    Lucide(icon = lucide::ROTATE_CCW)
                    "Roll back"
                }
                Button(on:click = move |_| rollout.set(100.0)) {
                    Lucide(icon = lucide::ROCKET)
                    "Ship to everyone"
                }
            }
        }
    }
}
