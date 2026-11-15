use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::{Align, Placement, Side};

const CSS: &str = include_str!("item.css");

#[component]
pub fn ItemFiles() -> impl IntoView {
    install_stylesheet("example-item", CSS);

    view! {
        ItemGroup(class = "item-panel", a11y:label = "Attachments") {
            File(icon = lucide::FILE_TEXT, name = "Q3-board-report.pdf", meta = "2.4 MB · PDF")
            ItemSeparator()
            File(icon = lucide::FILE_SPREADSHEET, name = "forecast.xlsx", meta = "860 KB · Sheet")
            ItemSeparator()
            File(icon = lucide::FILE_IMAGE, name = "launch-hero@2x.png", meta = "5.1 MB · Image")
        }
    }
}

/// One attachment: what it is, a download button and a menu of everything else.
#[component]
fn File(icon: &'static str, name: &'static str, meta: &'static str) -> impl IntoView {
    view! {
        Item(size = ItemSize::Sm) {
            ItemMedia(variant = ItemMediaVariant::Icon) {
                Lucide(icon = icon)
            }
            ItemContent {
                ItemTitle {{name}}
                ItemDescription {{meta}}
            }
            ItemActions {
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconSm,
                    a11y:label = format!("Download {name}")
                ) {
                    Lucide(icon = lucide::DOWNLOAD)
                }
                DropdownMenu {
                    DropdownMenuTrigger(variant = ButtonVariant::Ghost, size = ButtonSize::IconSm) {
                        Lucide(icon = lucide::ELLIPSIS, label = format!("More actions for {name}"))
                    }
                    DropdownMenuContent(placement = Placement::new(Side::Bottom, Align::End)) {
                        MenuItem {
                            Lucide(icon = lucide::PENCIL)
                            "Rename"
                        }
                        MenuItem {
                            Lucide(icon = lucide::SHARE_2)
                            "Share"
                        }
                        MenuSeparator()
                        MenuItem(destructive = true) {
                            Lucide(icon = lucide::TRASH_2)
                            "Delete"
                        }
                    }
                }
            }
        }
    }
}
