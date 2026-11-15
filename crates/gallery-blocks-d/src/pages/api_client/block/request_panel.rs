use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::auth_panel::AuthPanelProps;
use super::body_panel::BodyPanelProps;
use super::kv_grid::{GridKind, KvGridProps};
use super::workspace::Workspace;

/// One request's Params, Headers, Body and Auth.
///
/// The four panels are kept mounted and stacked in the same grid cell; a tab cross-fades them.
/// The counts beside Params and Headers sit in slots of fixed width in tabular figures, so a
/// tenth header never pushes Body along.
#[component]
pub fn RequestPanel(ws: Workspace, id: u32) -> impl IntoView {
    let request = ws.request(id);
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let count = |n: usize| if n == 0 { String::new() } else { n.to_string() };
    let params = move || count(request.params.sent().len());
    let headers = move || count(request.headers.sent().len());
    let auth = move || match request.auth.kind.get().as_str() {
        "none" => String::new(),
        _ => "•".to_owned(),
    };
    let params_edited = UnsyncCallback::new(move |()| request.params_edited());

    view! {
        Tabs(
            value = request.panel,
            label = "Request",
            class = "apic-req apic-face",
            attr:data-on = move || on(ws.active.get() == id)
        ) {
            TabsList(variant = TabsListVariant::Line, class = "apic-req__tabs") {
                TabsTrigger(value = "params", class = "apic-req__tab") {
                    "Params"
                    text(class = "apic-count") {{params}}
                }
                TabsTrigger(value = "headers", class = "apic-req__tab") {
                    "Headers"
                    text(class = "apic-count") {{headers}}
                }
                TabsTrigger(value = "body", class = "apic-req__tab") {
                    "Body"
                }
                TabsTrigger(value = "auth", class = "apic-req__tab") {
                    "Auth"
                    text(class = "apic-count apic-count--dot") {{auth}}
                }
            }
            row(class = "apic-req__info") {
                Lucide(icon = lucide::FOLDER)
                text {{format!("{} / {}", super::data::FOLDERS[request.def().folder], request.name())}}
            }
            TabsContent(value = "params", keep_mounted = true, class = "apic-panel") {
                KvGrid(list = request.params, kind = GridKind::Params, on_edit = params_edited)
            }
            TabsContent(value = "headers", keep_mounted = true, class = "apic-panel") {
                KvGrid(list = request.headers, kind = GridKind::Headers, on_edit = UnsyncCallback::new(|()| {}))
            }
            TabsContent(value = "body", keep_mounted = true, class = "apic-panel") {
                BodyPanel(ws = ws, request = request)
            }
            TabsContent(value = "auth", keep_mounted = true, class = "apic-panel") {
                AuthPanel(ws = ws, request = request)
            }
        }
    }
}
