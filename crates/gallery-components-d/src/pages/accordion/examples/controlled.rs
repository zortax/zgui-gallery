use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const SECTIONS: [&str; 3] = ["account", "team", "danger"];

#[component]
pub fn AccordionControlled() -> impl IntoView {
    install_stylesheet(
        "example-accordion-controlled",
        include_str!("controlled.css"),
    );
    // The accordion reads and writes this signal, and so can anything else.
    let open = RwSignal::new_local(vec!["account".to_owned()]);
    let changes = RwSignal::new_local(0_usize);

    view! {
        column(class = "accordion-controlled") {
            row(class = "accordion-controlled__toolbar") {
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    on:click = move |_| open.set(SECTIONS.map(str::to_owned).to_vec())
                ) {"Expand all"}
                Button(
                    variant = ButtonVariant::Outline,
                    size = ButtonSize::Sm,
                    on:click = move |_| open.set(Vec::new())
                ) {"Collapse all"}
                text(class = "accordion-controlled__status") {{move || {
                    format!("{} open · {} toggled here", open.get().len(), changes.get())
                }}}
            }
            Accordion(
                value = open,
                selection = AccordionSelection::Multiple,
                on_change = UnsyncCallback::new(move |_: Vec<String>| {
                    changes.update(|n| *n += 1);
                })
            ) {
                AccordionItem(value = "account") {
                    AccordionTrigger {"Account"}
                    AccordionContent {
                        text(class = "accordion-controlled__body") {
                            "Your name, email address and the avatar people see."
                        }
                    }
                }
                AccordionItem(value = "team") {
                    AccordionTrigger {"Team"}
                    AccordionContent {
                        text(class = "accordion-controlled__body") {
                            "Invite members, assign roles and manage pending invitations."
                        }
                    }
                }
                AccordionItem(value = "danger") {
                    AccordionTrigger {"Danger zone"}
                    AccordionContent {
                        text(class = "accordion-controlled__body") {
                            "Transfer ownership of the workspace or delete it permanently."
                        }
                    }
                }
            }
        }
    }
}
