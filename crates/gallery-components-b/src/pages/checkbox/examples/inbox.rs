use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("inbox.css");

const MAIL: [(&str, &str, &str); 5] = [
    ("Ada Lovelace", "Notes on the Analytical Engine", "09:41"),
    ("GitHub", "[zgui] Pull request #412 merged", "08:15"),
    (
        "Grace Hopper",
        "Re: compiler meeting on Thursday",
        "Yesterday",
    ),
    ("Billing", "Your October invoice is ready", "Yesterday"),
    ("Alan Turing", "Draft: on computable numbers", "Mon"),
];

#[component]
pub fn CheckboxInbox() -> impl IntoView {
    install_stylesheet("example-checkbox-inbox", CSS);
    let selected = RwSignal::new_local([false, true, false, true, false]);
    let count = move || selected.with(|s| s.iter().filter(|x| **x).count());
    let all = Binding::controlled(
        Signal::derive_local(move || match count() {
            0 => Checked::No,
            n if n == MAIL.len() => Checked::Yes,
            _ => Checked::Mixed,
        }),
        move |next: Checked| selected.set([next.is_checked(); 5]),
    );

    view! {
        column(class = "inbox") {
            row(class = "inbox__bar") {
                Checkbox(checked = all, a11y:label = "Select all messages")
                text(class = "inbox__count") {
                    {move || match count() {
                        0 => "Inbox".to_owned(),
                        n => format!("{n} selected"),
                    }}
                }
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconSm,
                    a11y:label = "Archive selected",
                    disabled = Signal::derive_local(move || count() == 0)
                ) {
                    Lucide(icon = lucide::ARCHIVE)
                }
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconSm,
                    a11y:label = "Delete selected",
                    disabled = Signal::derive_local(move || count() == 0)
                ) {
                    Lucide(icon = lucide::TRASH_2)
                }
            }
            {MAIL
                .iter()
                .enumerate()
                .map(|(index, (from, subject, when))| {
                    let one = Binding::controlled(
                        Signal::derive_local(move || Checked::from(selected.with(|s| s[index]))),
                        move |next: Checked| selected.update(|s| s[index] = next.is_checked()),
                    );
                    view! {
                        row(
                            class = "inbox__row",
                            attr:data-selected = move || {
                                selected.with(|s| s[index]).then(|| "true".to_owned())
                            }
                        ) {
                            Checkbox(checked = one, a11y:label = format!("Select {subject}"))
                            text(class = "inbox__from") {{*from}}
                            text(class = "inbox__subject") {{*subject}}
                            text(class = "inbox__when") {{*when}}
                        }
                    }
                    .into_view()
                })
                .collect::<Vec<_>>()}
        }
    }
}
