use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};
use zgui_ui::prelude::*;

type Path = RwSignal<Vec<&'static str>, LocalStorage>;

/// The folders below each path, as a tiny file system.
fn folders(path: &[&str]) -> &'static [&'static str] {
    match path {
        [] => &["Documents", "Pictures", "Music"],
        ["Documents"] => &["Invoices", "Contracts"],
        ["Documents", "Invoices"] => &["2024", "2025"],
        ["Pictures"] => &["Holidays", "Screenshots"],
        _ => &[],
    }
}

#[component]
pub fn BreadcrumbInteractive() -> impl IntoView {
    install_stylesheet(
        "example-breadcrumb-interactive",
        include_str!("interactive.css"),
    );
    let path: Path = RwSignal::new_local(vec!["Documents", "Invoices"]);

    view! {
        column(class = "breadcrumb-files") {
            Breadcrumb(label = "Folder") {
                BreadcrumbList {
                    BreadcrumbItem {
                        BreadcrumbLink(
                            class = "breadcrumb-files__home",
                            on:click = move |_| path.set(Vec::new())
                        ) {
                            Lucide(icon = lucide::HARD_DRIVE)
                            "Home"
                        }
                    }
                    {move || crumbs(path)}
                }
            }
            column(class = "breadcrumb-files__list") {
                {move || entries(path)}
            }
        }
    }
}

/// One crumb per folder: links up to the last, which is the current page.
fn crumbs(path: Path) -> Vec<AnyView> {
    let names = path.get();
    let last = names.len().saturating_sub(1);
    names
        .into_iter()
        .enumerate()
        .map(|(depth, name)| {
            let crumb = if depth == last {
                AnyView::new(view! { BreadcrumbPage {{name}} })
            } else {
                let up = move |_: &mut EventCx<'_, events::Click>| {
                    path.update(|path| path.truncate(depth + 1));
                };
                AnyView::new(view! { BreadcrumbLink(on:click = up) {{name}} })
            };
            AnyView::new(view! {
                BreadcrumbSeparator()
                BreadcrumbItem {{crumb}}
            })
        })
        .collect()
}

/// The folders inside the current one; pressing one goes into it.
fn entries(path: Path) -> AnyView {
    let inside = folders(&path.get());
    if inside.is_empty() {
        return AnyView::new(view! { text(class = "breadcrumb-files__empty") {"No folders."} });
    }
    AnyView::new(
        inside
            .iter()
            .map(|&name| {
                view! {
                    control(
                        class = "breadcrumb-files__entry",
                        tabindex = Focus::Sequential,
                        on:click = move |_| path.update(|path| path.push(name))
                    ) {
                        Lucide(icon = lucide::FOLDER)
                        text {{name}}
                    }
                }
                .into_view()
            })
            .collect::<Vec<_>>(),
    )
}
