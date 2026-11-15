use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_tokens::prelude::*;

const MOCHA: &str = "--zui-color-background: #1e1e2e;
--zui-color-foreground: #cdd6f4;
--zui-color-card: #181825;
--zui-color-card-foreground: #cdd6f4;
--zui-color-primary: #cba6f7;
--zui-color-primary-foreground: #1e1e2e;
--zui-color-muted-foreground: #a6adc8;
--zui-color-border: #313244;
--zui-color-input: #45475a;
--zui-color-ring: #f5c2e7;
--zui-radius-base: 14px;";

#[component]
pub fn ThemeFromCss() -> impl IntoView {
    install_stylesheet("example-theming-with-css", include_str!("with_css.css"));
    let declarations = RwSignal::new_local(MOCHA.to_owned());
    // A theme is a set of CSS values, so it is easiest to write in CSS: `with_css` lays the
    // declarations over a base theme. Unknown names are ignored, as in a sheet.
    let theme = Signal::derive_local(move || declarations.with(|css| Theme::dark().with_css(css)));
    let applied = move || declarations.with(|css| Theme::dark().apply_css(css));

    view! {
        row(class = "with-css") {
            column(class = "with-css__editor") {
                Textarea(
                    value = declarations,
                    label = "Theme declarations",
                    class = "with-css__text"
                )
                text(class = "with-css__count") {{move || format!("{} tokens applied", applied())}}
            }
            ThemeProvider(dark = theme, scheme = ColorScheme::Dark) {
                column(class = "with-css__preview") {
                    Card {
                        CardHeader {
                            CardTitle {"Mocha"}
                            CardDescription {"Edit the declarations on the left."}
                        }
                        CardFooter(class = "with-css__actions") {
                            Button(variant = ButtonVariant::Outline) {"Cancel"}
                            Button {"Save"}
                        }
                    }
                    row(class = "with-css__badges") {
                        Badge {"primary"}
                        Badge(variant = BadgeVariant::Secondary) {"secondary"}
                        Badge(variant = BadgeVariant::Outline) {"outline"}
                    }
                }
            }
        }
    }
}
