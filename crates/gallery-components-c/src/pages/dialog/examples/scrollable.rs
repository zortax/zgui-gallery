use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CHANGES: &[(&str, &str)] = &[
    (
        "Faster sync",
        "Workspaces with thousands of files now open in under a second.",
    ),
    (
        "Offline edits",
        "Changes made without a connection are queued and merged on reconnect.",
    ),
    (
        "Shared views",
        "Saved filters can be shared with the whole team or kept private.",
    ),
    (
        "Audit log",
        "Owners can see who changed a setting, and when, for the last 90 days.",
    ),
    (
        "Keyboard first",
        "Every action in the toolbar now has a shortcut, listed under Help.",
    ),
    (
        "Dark mode",
        "Follows the desktop by default and can be pinned per workspace.",
    ),
    (
        "Bulk actions",
        "Select a range with Shift and archive, label or move it at once.",
    ),
    (
        "Better search",
        "Search matches inside comments and attachments as well as titles.",
    ),
];

#[component]
pub fn DialogScrollable() -> impl IntoView {
    install_stylesheet("example-dialog-scrollable", include_str!("scrollable.css"));

    view! {
        Dialog {
            DialogTrigger(variant = ButtonVariant::Outline, class = "dialog-scroll-trigger") {
                "What's new"
            }
            DialogContent {
                DialogHeader {
                    DialogTitle {"What's new in 2.4"}
                    DialogDescription {
                        "Released on 14 October. The list scrolls; the header and footer stay."
                    }
                }
                ScrollArea(class = "dialog-changelog", label = "Changes") {
                    ChangeList()
                }
                DialogFooter(close_control = true) {
                    Button(variant = ButtonVariant::Ghost) {
                        text {"Full changelog"}
                        Lucide(icon = lucide::EXTERNAL_LINK)
                    }
                }
            }
        }
    }
}

/// Built inside the content, so it is rebuilt each time the dialog opens.
#[component]
fn ChangeList() -> impl IntoView {
    let rows = CHANGES
        .iter()
        .map(|(title, body)| {
            view! {
                column(class = "dialog-changelog__item") {
                    text(class = "dialog-changelog__title") {{*title}}
                    text(class = "dialog-changelog__body") {{*body}}
                }
            }
            .into_view()
        })
        .collect::<Vec<_>>();
    view! { column(class = "dialog-changelog__list") {{rows}} }
}
