use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::auth_fields::{ApiKeyFieldsProps, BasicFieldsProps, BearerFieldsProps};
use super::request::Request;
use super::workspace::Workspace;

/// How the request authenticates. The kinds' fields are stacked in one cell and cross-fade, so
/// choosing another kind changes nothing around them, and each keeps what was typed into it.
#[component]
pub fn AuthPanel(ws: Workspace, request: Request) -> impl IntoView {
    let auth = request.auth;
    let face =
        move |kind: &'static str| move || (auth.kind.get() == kind).then(|| "true".to_owned());
    let summary = move || match auth.kind.get().as_str() {
        "bearer" => "Sent as Authorization: Bearer <token>",
        "basic" => "Sent as Authorization: Basic <base64 of user:password>",
        "apikey" => "Sent as a header or a query parameter of your choosing",
        _ => "No credentials are sent",
    };

    view! {
        column(class = "apic-auth") {
            row(class = "apic-auth__type") {
                text(class = "apic-field__label") {"Type"}
                Select(value = auth.kind) {
                    SelectTrigger(size = SelectTriggerSize::Sm, label = "Auth type", class = "apic-auth__kind") {
                        SelectValue()
                    }
                    SelectContent {
                        SelectItem(value = "none") {"No auth"}
                        SelectItem(value = "bearer") {"Bearer token"}
                        SelectItem(value = "basic") {"Basic auth"}
                        SelectItem(value = "apikey") {"API key"}
                    }
                }
                text(class = "apic-auth__summary") {{summary}}
            }
            stack(class = "apic-auth__faces") {
                box(class = "apic-auth__face apic-face", attr:data-on = face("none")) {
                    text(class = "apic-auth__none") {"This request sends no credentials. Endpoints that need them answer 401 Unauthorized."}
                }
                box(class = "apic-auth__face apic-face", attr:data-on = face("bearer")) {
                    BearerFields(ws = ws, request = request)
                }
                box(class = "apic-auth__face apic-face", attr:data-on = face("basic")) {
                    BasicFields(ws = ws, request = request)
                }
                box(class = "apic-auth__face apic-face", attr:data-on = face("apikey")) {
                    ApiKeyFields(ws = ws, request = request)
                }
            }
        }
    }
}
