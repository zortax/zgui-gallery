use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{Step, TEAM_SIZES, slugify};
use super::field_problem::FieldProblemProps;
use super::wizard::{Wizard, one_of};

/// The workspace's name, the address it gets from it, and how big the team is.
#[component]
pub fn WorkspaceStep(wizard: Wizard) -> impl IntoView {
    let problem = Signal::derive_local(move || {
        if wizard.showing(Step::Workspace) {
            wizard.workspace_error()
        } else {
            None
        }
    });
    let wrong = Signal::derive_local(move || problem.get().is_some());
    let slug = move || {
        let slug = wizard.workspace.with(|name| slugify(name));
        if slug.is_empty() {
            "your-team".to_owned()
        } else {
            slug
        }
    };
    let sizes = TEAM_SIZES
        .iter()
        .map(|&(value, label)| {
            view! { ToggleGroupItem(value = value, class = "onboarding-size") {{label}} }
                .into_view()
        })
        .collect::<Vec<_>>();

    view! {
        FieldGroup(class = "onboarding-fields") {
            Field(invalid = wrong) {
                FieldLabel {"Workspace name"}
                Input(
                    value = wizard.workspace,
                    placeholder = "Acme Studio",
                    label = "Workspace name",
                    invalid = wrong,
                    class = "onboarding-workspace"
                )
                FieldProblem(message = problem)
            }
            Field {
                FieldLabel {"Workspace address"}
                InputGroup(class = "onboarding-address") {
                    InputGroupAddon { InputGroupText {"zgui.app/"} }
                    text(class = "onboarding-address__slug") {{move || slug()}}
                }
                FieldDescription {"Made from the name. Teammates use it to find you."}
            }
            Field {
                FieldLabel {"How many people will use it?"}
                ToggleGroup(
                    value = one_of(wizard.team_size),
                    variant = ToggleVariant::Outline,
                    spacing = 2.0,
                    label = "Team size",
                    class = "onboarding-sizes"
                ) {
                    {sizes}
                }
            }
        }
    }
}
