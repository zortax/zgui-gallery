//! The overlay strip and the accordion tile.

use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// A strip of triggers for every floating surface, with a breadcrumb and a pagination beside it.
#[component]
pub(crate) fn OverlaysTile() -> impl IntoView {
    let toasts = use_toaster();
    let toast = move |_: &mut EventCx<'_, events::Click>| {
        if let Some(toasts) = toasts.as_ref() {
            toasts.push(
                Toast::new("Event created")
                    .description("Sunday, December 03 at 9:00 AM")
                    .kind(ToastKind::Success),
            );
        }
    };
    view! {
        row(class = "sink__toolbar") {
            row(class = "sink__wrap") {
                Dialog {
                    DialogTrigger(class = "sink-open-dialog") {"Dialog"}
                    DialogContent {
                        DialogHeader {
                            DialogTitle {"Edit profile"}
                            DialogDescription {"Make changes to your profile here. Click save when you are done."}
                        }
                        column(class = "sink__form") {
                            column(class = "sink__field") {
                                Label {"Name"}
                                Input(default_value = "Pedro Duarte".to_owned(), label = "Name")
                            }
                            column(class = "sink__field") {
                                Label {"Username"}
                                Input(default_value = "@peduarte".to_owned(), label = "Username")
                            }
                        }
                        DialogFooter {
                            DialogClose(variant = ButtonVariant::Outline) {"Cancel"}
                            DialogClose(variant = ButtonVariant::Default) {"Save changes"}
                        }
                    }
                }
                Popover {
                    PopoverTrigger(variant = ButtonVariant::Outline, class = "sink-open-popover") {"Popover"}
                    PopoverContent {
                        PopoverHeader {
                            PopoverTitle {"Dimensions"}
                            PopoverDescription {"Set the dimensions for the layer."}
                        }
                        column(class = "sink__form sink__popover-form") {
                            row(class = "sink__row") {
                                text(class = "sink__label sink__popover-label") {"Width"}
                                Input(default_value = "100%".to_owned(), label = "Width")
                            }
                            row(class = "sink__row") {
                                text(class = "sink__label sink__popover-label") {"Height"}
                                Input(default_value = "25px".to_owned(), label = "Height")
                            }
                        }
                    }
                }
                DropdownMenu {
                    DropdownMenuTrigger(variant = ButtonVariant::Outline, class = "sink-open-menu") {
                        text {"Menu"}
                        Lucide(icon = lucide::CHEVRON_DOWN)
                    }
                    DropdownMenuContent {
                        MenuLabel {"My account"}
                        MenuSeparator()
                        MenuGroup {
                            MenuItem(shortcut = "Ctrl+P") {
                                Lucide(icon = lucide::USER)
                                text {"Profile"}
                            }
                            MenuItem(shortcut = "Ctrl+B") {
                                Lucide(icon = lucide::CREDIT_CARD)
                                text {"Billing"}
                            }
                            MenuItem(shortcut = "Ctrl+,") {
                                Lucide(icon = lucide::SETTINGS)
                                text {"Settings"}
                            }
                        }
                        MenuSeparator()
                        MenuCheckboxItem(default_checked = true) {"Show status bar"}
                        MenuSeparator()
                        MenuItem(destructive = true) {
                            Lucide(icon = lucide::LOG_OUT)
                            text {"Log out"}
                        }
                    }
                }
                Sheet {
                    SheetTrigger(variant = ButtonVariant::Outline, class = "sink-open-sheet") {"Sheet"}
                    SheetContent {
                        SheetHeader {
                            SheetTitle {"Edit profile"}
                            SheetDescription {"Make changes to your profile here."}
                        }
                        column(class = "sink__form sink__sheet-body") {
                            column(class = "sink__field") {
                                Label {"Name"}
                                Input(default_value = "Pedro Duarte".to_owned(), label = "Name")
                            }
                            row(class = "sink__row") {
                                Switch(default_checked = true)
                                text(class = "sink__label") {"Public profile"}
                            }
                        }
                    }
                }
                Tooltip {
                    TooltipTrigger(class = "sink-open-tooltip") {
                        Button(variant = ButtonVariant::Outline, size = ButtonSize::Icon, a11y:label = "Add") {
                            Lucide(icon = lucide::PLUS)
                        }
                    }
                    TooltipContent {"Add to library"}
                }
                HoverCard {
                    HoverCardTrigger(class = "sink-open-hovercard") {
                        Button(variant = ButtonVariant::Link) {"@zgui"}
                    }
                    HoverCardContent {
                        row(class = "sink__row sink__hovercard") {
                            Avatar { AvatarFallback {"ZG"} }
                            column(class = "sink__stack-tight") {
                                text(class = "sink__label") {"@zgui"}
                                text(class = "sink__hint") {"The retained Rust UI framework. Created October 2025."}
                            }
                        }
                    }
                }
                Button(variant = ButtonVariant::Secondary, class = "sink-open-toast", on:click = toast) {
                    Lucide(icon = lucide::BELL)
                    text {"Toast"}
                }
            }
            Pagination {
                PaginationContent {
                    PaginationItem { PaginationPrevious() }
                    PaginationItem { PaginationLink(page = 1_usize) {"1"} }
                    PaginationItem { PaginationLink(page = 2_usize, current = true) {"2"} }
                    PaginationItem { PaginationLink(page = 3_usize) {"3"} }
                    PaginationItem { PaginationNext() }
                }
            }
        }
    }
}

/// Three questions in an accordion.
#[component]
pub(crate) fn AccordionTile() -> impl IntoView {
    view! {
        Card(class = "sink__card") {
            CardContent {
                Accordion(default_value = vec!["item-1".to_owned()]) {
                    AccordionItem(value = "item-1") {
                        AccordionTrigger {"Is it accessible?"}
                        AccordionContent {"Yes. It follows the WAI-ARIA design pattern."}
                    }
                    AccordionItem(value = "item-2") {
                        AccordionTrigger {"Is it styled?"}
                        AccordionContent {"Yes. It comes with default styles that match the other components."}
                    }
                    AccordionItem(value = "item-3") {
                        AccordionTrigger {"Is it animated?"}
                        AccordionContent {"Yes. It is animated by default, and the theme decides how."}
                    }
                }
            }
        }
    }
}
