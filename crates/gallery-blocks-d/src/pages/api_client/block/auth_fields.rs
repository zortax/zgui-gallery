use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::env::{Lookup, variables};
use super::request::Request;
use super::workspace::Workspace;

/// What `text` resolves to in the active environment, for the line under a field: the value
/// shortened, or masked when it is a secret, or which variable the environment leaves unset.
/// Tracked.
fn resolves(ws: Workspace, text: &str, secret: bool) -> (bool, String) {
    let env = ws.env;
    let def = env.def();
    for (_, name) in variables(text) {
        match env.lookup(name) {
            Lookup::Value(_) => {}
            Lookup::Unset => return (false, format!("{{{{{name}}}}} is not set in {}", def.name)),
            Lookup::Unknown => {
                return (
                    false,
                    format!("{{{{{name}}}}} is not defined in any environment"),
                );
            }
        }
    }
    let value = super::env::resolve(def, text);
    let shown = if secret {
        "•".repeat(value.chars().count().min(12))
    } else if value.chars().count() > 28 {
        let head: String = value.chars().take(14).collect();
        let tail: String = value
            .chars()
            .rev()
            .take(6)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        format!("{head}…{tail}")
    } else {
        value
    };
    (true, format!("Resolves to {shown} in {}", def.name))
}

/// The line under a field that says what it resolves to. Always there, at one height.
#[component]
fn Resolved(
    ws: Workspace,
    text: Signal<String, LocalStorage>,
    #[prop(default = false)] secret: bool,
) -> impl IntoView {
    let state = move || resolves(ws, &text.get(), secret);
    view! {
        row(class = "apic-resolved", attr:data-ok = move || Some(state().0.to_string())) {
            Lucide(icon = lucide::CORNER_DOWN_RIGHT)
            text {{move || state().1}}
        }
    }
}

#[component]
fn LabelledInput(
    label: &'static str,
    value: RwSignal<String, LocalStorage>,
    #[prop(default = false)] secret: bool,
) -> impl IntoView {
    view! {
        column(class = "apic-field") {
            text(class = "apic-field__label") {{label}}
            Input(value = value, label = label, class = "apic-field__input", secure = Signal::stored_local(secret))
        }
    }
}

#[component]
pub fn BearerFields(ws: Workspace, request: Request) -> impl IntoView {
    let token = request.auth.token;
    view! {
        column(class = "apic-auth__fields") {
            LabelledInput(label = "Token", value = token)
            Resolved(ws = ws, text = Signal::derive_local(move || token.get()))
        }
    }
}

#[component]
pub fn BasicFields(ws: Workspace, request: Request) -> impl IntoView {
    let auth = request.auth;
    view! {
        column(class = "apic-auth__fields") {
            row(class = "apic-auth__pair") {
                LabelledInput(label = "Username", value = auth.username)
                LabelledInput(label = "Password", value = auth.password, secret = true)
            }
            Resolved(ws = ws, text = Signal::derive_local(move || auth.password.get()), secret = true)
        }
    }
}

#[component]
pub fn ApiKeyFields(ws: Workspace, request: Request) -> impl IntoView {
    let auth = request.auth;
    view! {
        column(class = "apic-auth__fields") {
            row(class = "apic-auth__pair") {
                LabelledInput(label = "Key", value = auth.key_name)
                LabelledInput(label = "Value", value = auth.key_value)
                column(class = "apic-field apic-field--narrow") {
                    text(class = "apic-field__label") {"Add to"}
                    Select(value = auth.key_in) {
                        SelectTrigger(label = "Add to", class = "apic-field__select") { SelectValue() }
                        SelectContent {
                            SelectItem(value = "header") {"Header"}
                            SelectItem(value = "query") {"Query"}
                        }
                    }
                }
            }
            Resolved(ws = ws, text = Signal::derive_local(move || auth.key_value.get()))
        }
    }
}
