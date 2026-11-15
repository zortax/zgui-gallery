use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::Step;
use super::field_problem::FieldProblemProps;
use super::password_meter::PasswordMeterProps;
use super::wizard::Wizard;

/// Name, email and password. Errors appear once Continue has been pressed, and update as
/// the guest types.
#[component]
pub fn AccountStep(wizard: Wizard) -> impl IntoView {
    let shown = move || wizard.showing(Step::Account);
    let problem = move |check: fn(Wizard) -> Option<&'static str>| {
        Signal::derive_local(move || if shown() { check(wizard) } else { None })
    };
    let name = problem(Wizard::name_error);
    let email = problem(Wizard::email_error);
    let password = problem(Wizard::password_error);
    let wrong = |p: Signal<Option<&'static str>, LocalStorage>| {
        Signal::derive_local(move || p.get().is_some())
    };

    view! {
        FieldGroup(class = "onboarding-fields") {
            Field(invalid = wrong(name)) {
                FieldLabel {"Full name"}
                Input(value = wizard.name, label = "Full name", invalid = wrong(name))
                FieldProblem(message = name)
            }
            Field(invalid = wrong(email)) {
                FieldLabel {"Work email"}
                InputGroup(invalid = wrong(email), class = "onboarding-email") {
                    InputGroupAddon { Lucide(icon = lucide::MAIL) }
                    InputGroupInput(
                        value = wizard.email,
                        placeholder = "you@company.com",
                        invalid = wrong(email),
                        a11y:label = "Work email"
                    )
                }
                FieldProblem(message = email)
            }
            Field(invalid = wrong(password)) {
                FieldLabel {"Password"}
                InputGroup(invalid = wrong(password), class = "onboarding-password") {
                    InputGroupAddon { Lucide(icon = lucide::LOCK) }
                    InputGroupInput(
                        value = wizard.password,
                        placeholder = "At least 8 characters",
                        invalid = wrong(password),
                        a11y:label = "Password",
                    )
                }
                PasswordMeter(password = wizard.password)
                FieldProblem(message = password)
            }
        }
    }
}
