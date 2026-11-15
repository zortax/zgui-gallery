use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("table.css");

#[derive(Copy, Clone)]
enum Status {
    Ready,
    Building,
    Queued,
    Failed,
}

struct Deployment {
    project: &'static str,
    branch: &'static str,
    status: Status,
    age: &'static str,
}

const DEPLOYMENTS: &[Deployment] = &[
    Deployment {
        project: "storefront",
        branch: "main",
        status: Status::Ready,
        age: "2m ago",
    },
    Deployment {
        project: "docs",
        branch: "feat/search",
        status: Status::Building,
        age: "4m ago",
    },
    Deployment {
        project: "api-gateway",
        branch: "main",
        status: Status::Failed,
        age: "18m ago",
    },
    Deployment {
        project: "dashboard",
        branch: "fix/chart",
        status: Status::Queued,
        age: "1h ago",
    },
];

/// The badge a status is shown as: the variant carries the tone, the word carries the meaning.
fn status_badge(status: Status) -> impl IntoView {
    match status {
        Status::Ready => AnyView::new(view! {
            Badge(variant = BadgeVariant::Success) { Lucide(icon = lucide::CIRCLE_CHECK) "Ready" }
        }),
        Status::Building => AnyView::new(view! {
            Badge(variant = BadgeVariant::Warning) { Lucide(icon = lucide::LOADER) "Building" }
        }),
        Status::Queued => AnyView::new(view! {
            Badge(variant = BadgeVariant::Secondary) { Lucide(icon = lucide::CLOCK) "Queued" }
        }),
        Status::Failed => AnyView::new(view! {
            Badge(variant = BadgeVariant::Destructive) { Lucide(icon = lucide::CIRCLE_X) "Error" }
        }),
    }
}

#[component]
pub fn BadgeInTable() -> impl IntoView {
    install_stylesheet("example-badge-table", CSS);

    view! {
        box(class = "deployments") {
            Table(columns = "1.3fr 1fr 1.2fr auto", label = "Recent deployments") {
                TableHeader {
                    TableRow {
                        TableHead(index = 0_usize) {"Project"}
                        TableHead(index = 1_usize) {"Status"}
                        TableHead(index = 2_usize) {"Branch"}
                        TableHead(index = 3_usize, align = CellAlign::End) {"Updated"}
                    }
                }
                TableBody {
                    {DEPLOYMENTS
                        .iter()
                        .enumerate()
                        .map(|(row, deployment)| {
                            view! {
                                TableRow(index = row) {
                                    TableCell(index = 0_usize, header = true) {
                                        {deployment.project}
                                    }
                                    TableCell(index = 1_usize) { {status_badge(deployment.status)} }
                                    TableCell(index = 2_usize) {
                                        Badge(variant = BadgeVariant::Outline, class = "branch") {
                                            Lucide(icon = lucide::GIT_BRANCH)
                                            text {{deployment.branch}}
                                        }
                                    }
                                    TableCell(index = 3_usize, align = CellAlign::End) {
                                        text(class = "deployments__age") {{deployment.age}}
                                    }
                                }
                            }
                            .into_view()
                        })
                        .collect::<Vec<_>>()}
                }
            }
        }
    }
}
