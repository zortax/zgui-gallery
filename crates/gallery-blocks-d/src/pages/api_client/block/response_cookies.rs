use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::response::Cookie;
use super::viewer::Viewer;

/// The cookies the response set. An answer that set none says so, in the same pane.
#[component]
pub fn ResponseCookies(viewer: Viewer) -> impl IntoView {
    let cookies = move || {
        viewer
            .response
            .with(|r| r.as_ref().map(|r| r.cookies.clone()).unwrap_or_default())
    };
    let none = move || cookies().is_empty().then(|| "true".to_owned());
    let flag = |yes: bool| if yes { "✓" } else { "" };

    view! {
        stack(class = "apic-cookies", attr:data-none = none) {
            box(class = "apic-table__port") {
                Table(columns = "max-content minmax(0, 1fr) max-content max-content max-content max-content max-content", label = "Cookies", class = "apic-table") {
                    TableHeader {
                        TableRow {
                            TableHead {"Name"}
                            TableHead {"Value"}
                            TableHead {"Domain"}
                            TableHead {"Path"}
                            TableHead {"Expires"}
                            TableHead {"HttpOnly"}
                            TableHead {"Secure"}
                        }
                    }
                    TableBody {
                        for c in move || cookies(), key = |c: &Cookie| c.name.clone() {
                            TableRow {
                                TableCell(class = "apic-table__name") {{c.name.clone()}}
                                TableCell(class = "apic-table__value") {{if c.value.is_empty() { "(cleared)".to_owned() } else { c.value.clone() }}}
                                TableCell {{c.domain.clone()}}
                                TableCell {{c.path.clone()}}
                                TableCell {{c.expires.clone()}}
                                TableCell(class = "apic-table__flag") {{flag(c.http_only)}}
                                TableCell(class = "apic-table__flag") {{flag(c.secure)}}
                            }
                        }
                    }
                }
            }
            row(class = "apic-cookies__none") {
                Lucide(icon = lucide::COOKIE)
                text {"This response set no cookies."}
            }
        }
    }
}
