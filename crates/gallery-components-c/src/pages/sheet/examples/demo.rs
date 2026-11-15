use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn SheetDemo() -> impl IntoView {
    install_stylesheet("example-sheet", include_str!("sheet.css"));
    let name = RwSignal::new_local("Pedro Duarte".to_owned());
    let username = RwSignal::new_local("@peduarte".to_owned());

    view! {
        Sheet {
            SheetTrigger(variant = ButtonVariant::Outline, class = "sheet-demo-trigger") {"Open"}
            SheetContent {
                SheetHeader {
                    SheetTitle {"Edit profile"}
                    SheetDescription {
                        "Make changes to your profile here. Click save when you're done."
                    }
                }
                column(class = "sheet-body") {
                    Field {
                        FieldLabel {"Name"}
                        Input(value = name, label = "Name")
                    }
                    Field {
                        FieldLabel {"Username"}
                        Input(value = username, label = "Username")
                    }
                }
                SheetFooter {
                    SheetClose(variant = ButtonVariant::Default) {"Save changes"}
                    SheetClose(variant = ButtonVariant::Outline) {"Close"}
                }
            }
        }
    }
}
