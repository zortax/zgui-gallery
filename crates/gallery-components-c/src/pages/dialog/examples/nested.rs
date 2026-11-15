use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn DialogNested() -> impl IntoView {
    let region = RwSignal::new_local("eu-central".to_owned());
    let visibility = RwSignal::new_local("team".to_owned());

    view! {
        Dialog {
            DialogTrigger(class = "dialog-nested-trigger") {
                Lucide(icon = lucide::PLUS)
                "New project"
            }
            DialogContent {
                DialogHeader {
                    DialogTitle {"Create project"}
                    DialogDescription {"Deploy a new project to the region closest to your users."}
                }
                FieldGroup {
                    Field {
                        FieldLabel {"Name"}
                        Input(placeholder = "acme-web", label = "Name")
                    }
                    Field {
                        FieldLabel {"Region"}
                        Select(value = region) {
                            SelectTrigger(a11y:label = "Region", class = "dialog-nested-select") {
                                SelectValue(placeholder = "Choose a region")
                            }
                            SelectContent {
                                SelectGroup {
                                    SelectLabel {"Europe"}
                                    SelectItem(value = "eu-central") {"Frankfurt (eu-central)"}
                                    SelectItem(value = "eu-west") {"Dublin (eu-west)"}
                                }
                                SelectSeparator()
                                SelectGroup {
                                    SelectLabel {"Americas"}
                                    SelectItem(value = "us-east") {"Virginia (us-east)"}
                                    SelectItem(value = "us-west") {"Oregon (us-west)"}
                                }
                            }
                        }
                    }
                }
                DialogFooter {
                    DropdownMenu {
                        DropdownMenuTrigger(variant = ButtonVariant::Ghost) {
                            Lucide(icon = lucide::LOCK)
                            "Visibility"
                        }
                        DropdownMenuContent {
                            MenuRadioGroup(value = visibility, label = "Visibility") {
                                MenuRadioItem(value = "private") {"Only me"}
                                MenuRadioItem(value = "team") {"My team"}
                                MenuRadioItem(value = "public") {"Anyone with the link"}
                            }
                        }
                    }
                    spacer()
                    DialogClose(variant = ButtonVariant::Outline) {"Cancel"}
                    DialogClose(variant = ButtonVariant::Default) {"Create"}
                }
            }
        }
    }
}
