use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::sign_in::SignInFormProps;
use super::sign_up::SignUpFormProps;
use super::verify::VerifyProps;

const CSS: &str = include_str!("block.css");

/// Where the reader is in signing in.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Step {
    Credentials,
    Verify,
    Done,
}

/// The sign-in flow: which step is showing and the address the code went to.
#[derive(Copy, Clone)]
pub struct Flow {
    pub step: RwSignal<Step, LocalStorage>,
    pub email: RwSignal<String, LocalStorage>,
    pub tab: RwSignal<String, LocalStorage>,
}

impl Flow {
    pub fn current() -> Self {
        use_local_context::<Self>().expect("the authentication block provides a Flow")
    }

    /// Moves on to the code step for `email`.
    pub fn verify(self, email: String) {
        self.email.set(email);
        self.step.set(Step::Verify);
    }
}

/// A split sign-in screen: a brand panel, then sign in or sign up, a one-time code, and done.
#[component]
pub fn AuthBlock() -> impl IntoView {
    install_stylesheet("block-authentication", CSS);
    let flow = Flow {
        step: RwSignal::new_local(Step::Credentials),
        email: RwSignal::new_local(String::new()),
        tab: RwSignal::new_local("sign-in".to_owned()),
    };
    provide_local_context(flow);

    view! {
        row(class = "auth") {
            BrandPanel()
            column(class = "auth__main") {
                // The steps share one cell, which is as tall as the tallest of them, so moving
                // from one to the next never resizes or re-centres the panel. The forms stay
                // built underneath; the code and done steps are built when they are reached.
                stack(class = "auth__steps") {
                    Credentials()
                    box(class = "auth__later") {
                        {move || match flow.step.get() {
                            Step::Credentials => AnyView::new(()),
                            Step::Verify => AnyView::new(view! { Verify() }),
                            Step::Done => AnyView::new(view! { Done() }),
                        }}
                    }
                }
            }
        }
    }
}

/// Sign in and sign up, as two tabs over one card.
#[component]
fn Credentials() -> impl IntoView {
    let flow = Flow::current();

    let tab_is =
        move |name: &'static str| move || (flow.tab.get() == name).then(|| "true".to_owned());

    let shown = move || (flow.step.get() == Step::Credentials).then(|| "true".to_owned());

    view! {
        column(class = "auth__panel", attr:data-shown = shown) {
            // Both tabs' words share one cell each, so the heading keeps its height.
            column(class = "auth__heading") {
                stack(class = "auth__swap") {
                    text(class = "auth__title", attr:data-on = tab_is("sign-in")) {
                        "Welcome back"
                    }
                    text(class = "auth__title", attr:data-on = tab_is("sign-up")) {
                        "Create an account"
                    }
                }
                stack(class = "auth__swap") {
                    text(class = "auth__lead", attr:data-on = tab_is("sign-in")) {
                        "Sign in to pick up where you left off."
                    }
                    text(class = "auth__lead", attr:data-on = tab_is("sign-up")) {
                        "Start a 14-day trial. No card needed."
                    }
                }
            }
            Tabs(value = flow.tab, label = "Account", class = "auth__tabs") {
                TabsList(class = "auth__tab-list") {
                    TabsTrigger(value = "sign-in") {"Sign in"}
                    TabsTrigger(value = "sign-up") {"Sign up"}
                }
                // Both panels stay built and share one cell, as tall as the sign-up form, so
                // switching tabs cross-fades them and keeps what was typed in each.
                stack(class = "auth__panes") {
                    TabsContent(value = "sign-in", keep_mounted = true) { SignInForm() }
                    TabsContent(value = "sign-up", keep_mounted = true) { SignUpForm() }
                }
            }
            text(class = "auth__legal") {
                "By continuing you agree to the Terms of Service and the Privacy Policy."
            }
        }
    }
}

/// The left half: the brand and a customer's words.
#[component]
fn BrandPanel() -> impl IntoView {
    view! {
        column(class = "auth-brand") {
            row(class = "auth-brand__logo") {
                box(class = "auth-brand__mark") {
                    Lucide(icon = lucide::COMMAND, size = IconSize::Sm)
                }
                text {"Acme Inc"}
            }
            spacer()
            column(class = "auth-brand__quote") {
                text(class = "auth-brand__words") {
                    "“This library has saved me countless hours of work and helped me deliver \
                     stunning designs to my clients faster than ever before.”"
                }
                row(class = "auth-brand__author") {
                    Avatar(size = AvatarSize::Sm, label = "Sofia Davis") {
                        AvatarFallback {"SD"}
                    }
                    column {
                        text(class = "auth-brand__name") {"Sofia Davis"}
                        text(class = "auth-brand__role") {"Design lead, Northwind"}
                    }
                }
            }
        }
    }
}

/// The end of the flow.
#[component]
fn Done() -> impl IntoView {
    let flow = Flow::current();

    view! {
        column(class = "auth-done") {
            box(class = "auth-done__icon") {
                Lucide(icon = lucide::CIRCLE_CHECK_BIG, size = IconSize::Lg)
            }
            column(class = "auth__heading") {
                text(class = "auth__title") {"You’re all set"}
                text(class = "auth__lead") {{move || {
                    format!("Signed in as {}.", flow.email.get())
                }}}
            }
            Button(class = "auth-form__submit") {
                text {"Continue to dashboard"}
                Lucide(icon = lucide::ARROW_RIGHT, size = IconSize::Sm)
            }
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::Sm,
                class = "auth-done__restart",
                on:click = move |_| flow.step.set(Step::Credentials)
            ) {"Start over"}
        }
    }
}
