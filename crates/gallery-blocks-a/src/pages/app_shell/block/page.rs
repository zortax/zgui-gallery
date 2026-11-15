use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{DEPLOYMENTS, Deployment, project_name, section_label};
use super::shell::Location;

/// The inset beside the sidebar: a breadcrumb bar, the page heading and the section's content.
#[component]
pub fn PageBody() -> impl IntoView {
    let location = Location::current();
    let project = move || project_name(&location.project.get());
    let section = move || section_label(&location.section.get());
    let title = move || format!("{} · {}", project(), section());

    view! {
        row(class = "appshell-page__bar") {
            SidebarTrigger()
            Separator(orientation = SeparatorOrientation::Vertical, class = "appshell-page__rule")
            Breadcrumb {
                BreadcrumbList {
                    BreadcrumbItem { BreadcrumbLink {"Acme"} }
                    BreadcrumbSeparator()
                    BreadcrumbItem {
                        BreadcrumbLink {"Projects"}
                    }
                    BreadcrumbSeparator()
                    BreadcrumbItem {
                        BreadcrumbLink(on:click = move |_| {
                            location.section.set("overview".to_owned());
                        }) {{move || project()}}
                    }
                    BreadcrumbSeparator()
                    BreadcrumbItem { BreadcrumbPage {{move || section()}} }
                }
            }
        }
        scroll(class = "appshell-page") {
            column(class = "appshell-page__content") {
                row(class = "appshell-page__heading") {
                    column(class = "appshell-page__titles") {
                        text(class = "appshell-page__title") {{title}}
                        text(class = "appshell-page__lead") {
                            "Production · Frankfurt · Last deployed 4 minutes ago by Jonas Klein"
                        }
                    }
                    row(class = "appshell-page__actions") {
                        Button(variant = ButtonVariant::Outline, size = ButtonSize::Sm) {
                            Lucide(icon = lucide::SHARE_2, size = IconSize::Sm)
                            text {"Share"}
                        }
                        Button(size = ButtonSize::Sm) {
                            Lucide(icon = lucide::ROCKET, size = IconSize::Sm)
                            text {"Deploy"}
                        }
                    }
                }
                {move || match location.section.get().as_str() {
                    "overview" => AnyView::new(view! { Overview() }),
                    "deployments" => AnyView::new(view! { DeploymentList() }),
                    _ => AnyView::new(view! { Collecting(section = section()) }),
                }}
            }
        }
    }
}

/// What a section without data yet shows.
#[component]
fn Collecting(section: &'static str) -> impl IntoView {
    view! {
        Empty(class = "appshell-page__empty") {
            EmptyHeader {
                EmptyMedia(variant = EmptyMediaVariant::Icon) {
                    Lucide(icon = lucide::GAUGE)
                }
                EmptyTitle {{format!("{section} is collecting data")}}
                EmptyDescription {
                    "The first numbers arrive a few minutes after the next deploy."
                }
            }
        }
    }
}

/// Four stat tiles and the latest deployments.
#[component]
fn Overview() -> impl IntoView {
    view! {
        box(class = "appshell-stats") {
            Stat(label = "Requests", value = "1.28M", delta = "+12.4%", icon = lucide::ACTIVITY)
            Stat(label = "P95 latency", value = "182 ms", delta = "−8.1%", icon = lucide::GAUGE)
            Stat(label = "Error rate", value = "0.04%", delta = "−0.01", icon = lucide::CIRCLE_X)
            Stat(label = "Bandwidth", value = "412 GB", delta = "+3.2%", icon = lucide::GLOBE)
        }
        DeploymentList()
    }
}

#[component]
fn Stat(
    label: &'static str,
    value: &'static str,
    delta: &'static str,
    icon: &'static str,
) -> impl IntoView {
    view! {
        column(class = "appshell-stat") {
            row(class = "appshell-stat__top") {
                text(class = "appshell-stat__label") {{label}}
                Lucide(icon = icon, size = IconSize::Sm, class = "appshell-stat__icon")
            }
            text(class = "appshell-stat__value") {{value}}
            text(class = "appshell-stat__delta") {{format!("{delta} from last week")}}
        }
    }
}

/// The project's recent deployments, newest first.
#[component]
fn DeploymentList() -> impl IntoView {
    view! {
        column(class = "appshell-deploys") {
            row(class = "appshell-deploys__header") {
                text(class = "appshell-deploys__title") {"Recent deployments"}
                Button(variant = ButtonVariant::Ghost, size = ButtonSize::Xs) {"View all"}
            }
            {DEPLOYMENTS
                .iter()
                .map(|deployment| view! { DeploymentRow(deployment = deployment) }.into_view())
                .collect::<Vec<_>>()}
        }
    }
}

#[component]
fn DeploymentRow(deployment: &'static Deployment) -> impl IntoView {
    let icon = match deployment.status {
        "Ready" => lucide::CIRCLE_CHECK,
        "Building" => lucide::LOADER_CIRCLE,
        _ => lucide::CIRCLE_X,
    };

    view! {
        row(class = "appshell-deploy", attr:data-status = deployment.status) {
            column(class = "appshell-deploy__main") {
                text(class = "appshell-deploy__message") {{deployment.message}}
                row(class = "appshell-deploy__meta") {
                    Lucide(icon = lucide::GIT_BRANCH, size = IconSize::Sm)
                    text {{deployment.branch}}
                    text(class = "appshell-deploy__id") {{deployment.id}}
                }
            }
            Badge(variant = BadgeVariant::Outline, class = "appshell-deploy__status") {
                Lucide(icon = icon, size = IconSize::Sm)
                text {{deployment.status}}
            }
            text(class = "appshell-deploy__when") {{deployment.when}}
            Avatar(size = AvatarSize::Sm, label = deployment.author) {
                AvatarFallback {{deployment.author}}
            }
        }
    }
}
