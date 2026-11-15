use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const USERS: [(&str, &str, &str, &str, bool); 4] = [
    ("Olivia Martin", "olivia@example.com", "OM", "Owner", true),
    ("Jackson Lee", "jackson@example.com", "JL", "Admin", true),
    (
        "Isabella Nguyen",
        "isabella@example.com",
        "IN",
        "Member",
        false,
    ),
    ("William Kim", "will@example.com", "WK", "Viewer", false),
];

#[component]
pub fn TableUsers() -> impl IntoView {
    install_stylesheet("example-table-users", include_str!("users.css"));

    view! {
        column(class = "table-users") {
            Table(columns = "minmax(220px, 2fr) 1fr 1fr 48px", label = "Members") {
                TableHeader {
                    TableRow {
                        TableHead(index = 0_usize) {"Member"}
                        TableHead(index = 1_usize) {"Role"}
                        TableHead(index = 2_usize) {"Status"}
                        TableHead(index = 3_usize) {""}
                    }
                }
                TableBody {
                    {USERS
                        .into_iter()
                        .enumerate()
                        .map(|(row, (name, email, initials, role, online))| view! {
                            TableRow(index = row) {
                                TableCell(index = 0_usize, header = true) {
                                    row(class = "table-users__person") {
                                        Avatar(size = AvatarSize::Sm, label = name) {{initials}}
                                        column {
                                            text(class = "table-users__name") {{name}}
                                            text(class = "table-users__email") {{email}}
                                        }
                                    }
                                }
                                TableCell(index = 1_usize) {
                                    Badge(variant = if role == "Owner" {
                                        BadgeVariant::Default
                                    } else {
                                        BadgeVariant::Secondary
                                    }) {{role}}
                                }
                                TableCell(index = 2_usize) {
                                    row(class = "table-users__status") {
                                        box(
                                            class = "table-users__dot",
                                            attr:data-online = move || online.then(|| "true".into())
                                        )
                                        text {{if online { "Online" } else { "Offline" }}}
                                    }
                                }
                                TableCell(index = 3_usize, align = CellAlign::End) {
                                    DropdownMenu {
                                        DropdownMenuTrigger(
                                            variant = ButtonVariant::Ghost,
                                            size = ButtonSize::IconSm,
                                            a11y:label = format!("Actions for {name}")
                                        ) {
                                            Lucide(icon = lucide::ELLIPSIS)
                                        }
                                        DropdownMenuContent {
                                            MenuItem {"Change role"}
                                            MenuItem {"Resend invite"}
                                            MenuSeparator()
                                            MenuItem(destructive = true) {"Remove"}
                                        }
                                    }
                                }
                            }
                        }.into_view())
                        .collect::<Vec<_>>()}
                }
            }
        }
    }
}
