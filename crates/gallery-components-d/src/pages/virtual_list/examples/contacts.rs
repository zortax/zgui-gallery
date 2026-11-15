use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const FIRST: [&str; 12] = [
    "Olivia", "Liam", "Emma", "Noah", "Ava", "Elijah", "Sophia", "Mateo", "Mia", "Lucas", "Isla",
    "Hana",
];
const LAST: [&str; 9] = [
    "Martin", "Garcia", "Kim", "Okafor", "Novak", "Rossi", "Silva", "Tanaka", "Weber",
];

#[component]
pub fn VirtualListContacts() -> impl IntoView {
    install_stylesheet(
        "example-virtual-list-contacts",
        include_str!("contacts.css"),
    );

    view! {
        VirtualList(
            count = 10_000_usize,
            row_size = 60.0,
            overscan = 6_usize,
            label = "Contacts",
            class = "virtual-contacts",
            row = move |index: usize| {
                let first = FIRST[index % FIRST.len()];
                let last = LAST[index * 7 % LAST.len()];
                let initials = format!("{}{}", &first[..1], &last[..1]);
                let email = format!(
                    "{}.{}{index}@example.com",
                    first.to_lowercase(),
                    last.to_lowercase()
                );
                view! {
                    row(class = "virtual-contacts__row") {
                        Avatar(label = format!("{first} {last}")) {{initials}}
                        column(class = "virtual-contacts__who") {
                            text(class = "virtual-contacts__name") {{format!("{first} {last}")}}
                            text(class = "virtual-contacts__email") {{email}}
                        }
                        Button(
                            variant = ButtonVariant::Ghost,
                            size = ButtonSize::IconSm,
                            a11y:label = format!("Message {first}")
                        ) { Lucide(icon = lucide::MESSAGE_SQUARE) }
                    }
                }
            }
        )
    }
}
