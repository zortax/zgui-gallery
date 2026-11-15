//! The Icon page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::color::IconColorProps;
use examples::components::IconInComponentsProps;
use examples::custom::IconCustomProps;
use examples::demo::IconDemoProps;
use examples::reactive::IconReactiveProps;
use examples::set::IconSetProps;
use examples::sizes::IconSizesProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const ICON: &[PropDoc] = &[
    prop!(
        "icon",
        "Signal<IconData>",
        "—",
        "A constant from zgui_ui_icons::set or your own IconData."
    ),
    prop!(
        "size",
        "IconSize",
        "Md",
        "Sm (12px), Md (16px), Lg (20px) or Xl (24px), set by the --zui-icon-* tokens."
    ),
    prop!(
        "label",
        "Option<String>",
        "None",
        "The accessible name. Without one, the icon is hidden from screen readers."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the icon's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
];

const DATA: &[PropDoc] = &[
    prop!(
        "IconData::new(name, view_box, path)",
        "const fn",
        "—",
        "Declares an icon from a kebab-case name, the size of its square view box and an SVG path (non-zero fill)."
    ),
    prop!("name()", "&'static str", "—", "The icon's name."),
    prop!(
        "view_box()",
        "f64",
        "—",
        "The size of the square view box (24 for the built-in set)."
    ),
    prop!(
        "path_data()",
        "&'static str",
        "—",
        "The SVG path string."
    ),
    prop!(
        "path()",
        "BezPath",
        "—",
        "The path as geometry."
    ),
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Icon",
            lead = "The zgui-ui icon component and the icons the component library uses.",
            trail = vec!["Components", "Display"],
            crates = vec!["zgui-ui-icons"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/demo.css"]) { IconDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
                Prose(text = "Icons are constants, so only the ones you use are linked. An icon takes the current text colour.")
                Callout(kind = CalloutKind::Note, title = "Looking for more icons?") {
                    Prose(text = "zgui-ui-icons only ships the icons the components need. The gallery also includes the full Lucide set.")
                    row(class = "doc-row") {
                        PageLink(to = "icons") {"Icons and Lucide"}
                        PageLink(to = "tools/icons") {"Icon browser"}
                    }
                }
            }
            Section(title = "Examples") {
                Example(title = "The set", description = "All 23 icons, by module.", files = sources!["examples/set.rs", "examples/set.css"]) {
                    IconSet()
                }
                Example(title = "Sizes", description = "Four sizes. Set `--zui-icon-md` to resize every Md icon below it.", files = sources!["examples/sizes.rs", "examples/sizes.css"]) {
                    IconSizes()
                }
                Example(title = "Colour", description = "Icons use the text colour. Set `--zgui-fill` to override it.", files = sources!["examples/color.rs", "examples/color.css"]) {
                    IconColor()
                }
                Example(title = "Changing the glyph", description = "`icon` is a signal, so the glyph can change with state.", files = sources!["examples/reactive.rs", "examples/reactive.css"], min_height = "240px") {
                    IconReactive()
                }
                Example(title = "Your own icons", description = "Custom icons declared with `IconData`.", files = sources!["examples/custom.rs", "examples/custom.css"]) {
                    IconCustom()
                }
                Example(title = "In components", description = "Icons in buttons and badges. Icon-only controls need an `a11y:label`.", files = sources!["examples/components.rs"]) {
                    IconInComponents()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = ICON, caption = "Icon")
                PropsTable(props = DATA, caption = "IconData")
            }
            Section(title = "Accessibility") {
                Prose(text = "Icons are hidden from screen readers by default. Give an icon a `label` when it carries meaning on its own. For an icon-only control, label the control with `a11y:label` instead.")
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui_icons::prelude::*;
use zgui_ui_icons::set::mark::CHECK;

view! {
    row {
        Icon(icon = CHECK, size = IconSize::Sm)
        text {"Saved"}
    }
}"#;
