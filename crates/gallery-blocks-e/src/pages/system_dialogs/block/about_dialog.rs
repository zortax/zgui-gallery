use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::about_panels::{CreditsPanelProps, LicensePanelProps};
use super::dialogs::Dialogs;
use super::header_bar::{CloseButtonProps, WindowTitleProps};
use super::kind::{Kind, Place};

/// The app's About box: its icon, name, maker and version, and three tabs, About, Credits and
/// Legal.
///
/// The dialog has one size. The tab panels are all mounted in one grid cell, as large as the
/// largest, and cross-fade; the license scrolls inside its panel. Switching tabs never
/// resizes the dialog or moves its tab strip.
#[component]
pub fn AboutDialog(dialogs: Dialogs, place: Place) -> impl IntoView {
    view! {
        column(class = "sd-about") {
            box(class = "sd-head sd-head--plain") {
                row(class = "sd-head__start") {}
                WindowTitle(place = place, title = "About")
                row(class = "sd-head__end") { CloseButton(dialogs = dialogs, kind = Kind::About) }
            }
            column(class = "sd-about__hero") {
                box(class = "sd-about__icon") {
                    box(class = "sd-about__icon-sheet") {}
                    box(class = "sd-about__icon-mark") { Lucide(icon = lucide::FEATHER) }
                }
                text(class = "sd-about__name") {"Inkwell"}
                text(class = "sd-about__maker") {"Northwind Studio"}
                text(class = "sd-about__version") {"3.2.1"}
            }
            Tabs(value = dialogs.about_tab, label = "About Inkwell", class = "sd-about__tabs") {
                TabsList(class = "sd-about__list") {
                    TabsTrigger(value = "about") {"About"}
                    TabsTrigger(value = "credits") {"Credits"}
                    TabsTrigger(value = "legal") {"Legal"}
                }
                box(class = "sd-about__panels sd-stack") {
                    TabsContent(value = "about", keep_mounted = true, class = "sd-about__panel") {
                        AboutPanel()
                    }
                    TabsContent(value = "credits", keep_mounted = true, class = "sd-about__panel") {
                        CreditsPanel()
                    }
                    TabsContent(value = "legal", keep_mounted = true, class = "sd-about__panel") {
                        LicensePanel()
                    }
                }
            }
        }
    }
}

/// What the app is, and where to go for more.
#[component]
fn AboutPanel() -> impl IntoView {
    view! {
        column(class = "sd-about__intro") {
            text(class = "sd-about__blurb") {
                "A calm editor for long-form writing: Markdown, focus mode, and print layouts \
                 that match what you see on screen."
            }
            column(class = "sd-about__links") {
                row(class = "sd-about__link") {
                    Lucide(icon = lucide::GLOBE)
                    text {"Website"}
                    text(class = "sd-about__url") {"inkwell.app"}
                }
                row(class = "sd-about__link") {
                    Lucide(icon = lucide::BUG)
                    text {"Report an Issue"}
                    text(class = "sd-about__url") {"github.com/northwind/inkwell"}
                }
                row(class = "sd-about__link") {
                    Lucide(icon = lucide::SPARKLES)
                    text {"What’s New in 3.2"}
                    text(class = "sd-about__url") {"Focus mode, print layouts"}
                }
            }
            text(class = "sd-about__copyright") {"© 2021–2026 Northwind Studio"}
        }
    }
}
