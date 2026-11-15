//! The form tiles: a sign-in card, settings with switches, a calendar and the choice controls.

use gallery_kit::icons::{LucideProps, lucide};
use gallery_kit::prelude::IconSize;
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// A card with a small sign-in form.
#[component]
pub(crate) fn SignInTile() -> impl IntoView {
    view! {
        Card(class = "sink__card") {
            CardHeader {
                CardTitle {"Create an account"}
                CardDescription {"Enter your email below to create your account."}
            }
            CardContent {
                column(class = "sink__form") {
                    row(class = "sink__row sink__row--fill") {
                        Button(variant = ButtonVariant::Outline, class = "sink__grow") {
                            Lucide(icon = lucide::GITHUB)
                            text {"GitHub"}
                        }
                        Button(variant = ButtonVariant::Outline, class = "sink__grow") {
                            Lucide(icon = lucide::MAIL)
                            text {"Google"}
                        }
                    }
                    row(class = "sink__divider") {
                        Separator(class = "sink__grow")
                        text(class = "sink__overline") {"or continue with"}
                        Separator(class = "sink__grow")
                    }
                    column(class = "sink__field") {
                        Label {"Email"}
                        Input(placeholder = "m@example.com", label = "Email")
                    }
                    column(class = "sink__field") {
                        Label {"Password"}
                        Input(default_value = "hunter2hunter2".to_owned(), label = "Password")
                    }
                    row(class = "sink__row") {
                        Checkbox(default_checked = Checked::Yes)
                        text(class = "sink__label") {"Remember me for 30 days"}
                    }
                }
            }
            CardFooter {
                Button(class = "sink__grow sink-primary") {"Create account"}
            }
        }
    }
}

/// Tabs over a few settings rows with switches.
#[component]
pub(crate) fn SettingsTile() -> impl IntoView {
    view! {
        Card(class = "sink__card") {
            CardHeader {
                CardTitle {"Notifications"}
                CardDescription {"Choose what you want to hear about."}
            }
            CardContent {
                Tabs(default_value = "account") {
                    TabsList {
                        TabsTrigger(value = "account") {"Email"}
                        TabsTrigger(value = "security") {"Push"}
                        TabsTrigger(value = "team") {"Team"}
                    }
                    TabsContent(value = "account") {
                        column(class = "sink__settings") {
                            SettingRow(title = "Product updates", hint = "News about features.", on = true)
                            SettingRow(title = "Weekly digest", hint = "A summary every Monday.", on = false)
                            SettingRow(title = "Mentions", hint = "When someone tags you.", on = true)
                        }
                    }
                    TabsContent(value = "security") {
                        column(class = "sink__settings") {
                            SettingRow(title = "Sign-in alerts", hint = "From a new device.", on = true)
                            SettingRow(title = "Two-factor", hint = "Required for admins.", on = true)
                        }
                    }
                    TabsContent(value = "team") {
                        column(class = "sink__settings") {
                            SettingRow(title = "Invitations", hint = "When someone joins.", on = false)
                        }
                    }
                }
            }
        }
    }
}

/// One row of the settings tile.
#[component]
fn SettingRow(title: &'static str, hint: &'static str, on: bool) -> impl IntoView {
    view! {
        row(class = "sink__setting") {
            column(class = "sink__setting-text") {
                text(class = "sink__label") {{title}}
                text(class = "sink__hint") {{hint}}
            }
            Switch(default_checked = on)
        }
    }
}

/// A calendar in a card.
#[component]
pub(crate) fn CalendarTile() -> impl IntoView {
    let today = Date::new(2026, 10, 15);
    view! {
        Card(class = "sink__card sink__card--calendar") {
            CardContent {
                column(class = "sink__center") {
                    Calendar(
                        mode = CalendarMode::Range,
                        default_range = DateRange::between(
                            Date::new(2026, 10, 8).unwrap_or(Date::clamped(2026, 10, 8)),
                            Date::new(2026, 10, 13).unwrap_or(Date::clamped(2026, 10, 13))
                        ),
                        default_month = today.unwrap_or(Date::clamped(2026, 10, 1)),
                        today = today.unwrap_or(Date::clamped(2026, 10, 15)),
                        label = "Booking"
                    )
                }
            }
        }
    }
}

/// Toggles, a radio group and a select.
#[component]
pub(crate) fn ChoicesTile() -> impl IntoView {
    view! {
        Card(class = "sink__card") {
            CardHeader {
                CardTitle {"Plan"}
                CardDescription {"Pick a plan and a billing cycle."}
            }
            CardContent {
                column(class = "sink__form") {
                    RadioGroup(default_value = "pro", label = "Plan") {
                        PlanRow(value = "starter", title = "Starter", price = "Free")
                        PlanRow(value = "pro", title = "Pro", price = "$12 / mo")
                        PlanRow(value = "team", title = "Team", price = "$40 / mo")
                    }
                    Separator()
                    row(class = "sink__row sink__row--between") {
                        ToggleGroup(
                            selection = ToggleSelection::Multiple,
                            variant = ToggleVariant::Outline,
                            default_value = vec!["bold".to_owned()],
                            label = "Text style"
                        ) {
                            ToggleGroupItem(value = "bold", label = "Bold") { Lucide(icon = lucide::BOLD) }
                            ToggleGroupItem(value = "italic", label = "Italic") { Lucide(icon = lucide::ITALIC) }
                            ToggleGroupItem(value = "underline", label = "Underline") { Lucide(icon = lucide::UNDERLINE) }
                        }
                        Toggle(default_pressed = true, label = "Starred") {
                            Lucide(icon = lucide::STAR, size = IconSize::Sm)
                        }
                    }
                    Select(default_value = "monthly") {
                        SelectTrigger(class = "sink__select", label = "Billing") {
                            SelectValue(placeholder = "Billing cycle")
                        }
                        SelectContent {
                            SelectItem(value = "monthly") {"Monthly"}
                            SelectItem(value = "yearly") {"Yearly (save 20%)"}
                            SelectItem(value = "lifetime") {"Lifetime"}
                        }
                    }
                }
            }
        }
    }
}

/// One plan of the radio group.
#[component]
fn PlanRow(value: &'static str, title: &'static str, price: &'static str) -> impl IntoView {
    view! {
        row(class = "sink__plan") {
            RadioGroupItem(value = value, label = title)
            text(class = "sink__label sink__grow") {{title}}
            text(class = "sink__hint") {{price}}
        }
    }
}
