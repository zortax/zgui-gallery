//! The Avatar page.

mod examples;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use examples::badge::AvatarWithBadgeProps;
use examples::demo::AvatarDemoProps;
use examples::dynamic::AvatarDynamicProps;
use examples::fallback::AvatarFallbacksProps;
use examples::group::AvatarGroupsProps;
use examples::sizes::AvatarSizesProps;
use examples::team::AvatarTeamProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const AVATAR: &[PropDoc] = &[
    prop!(
        "src",
        "Signal<Option<String>>",
        "None",
        "The image: a file path or a zgui-bytes: URL."
    ),
    prop!(
        "size",
        "AvatarSize",
        "Md",
        "Sm (24px), Md (32px) or Lg (40px)."
    ),
    prop!(
        "label",
        "Option<String>",
        "None",
        "The accessible name. Without one, the avatar is hidden from screen readers."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after the avatar's own."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes and listeners."),
    prop!(
        "children",
        "Children",
        "—",
        "The fallback (initials or an icon), or the parts below."
    ),
];

const IMAGE: &[PropDoc] = &[
    prop!(
        "src",
        "Signal<Option<String>>",
        "None",
        "The image, cropped to fill the avatar. Hidden if it fails to load."
    ),
    prop!("class", "Classes", "—", "Classes merged after its own."),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
];

const FALLBACK: &[PropDoc] = &[
    prop!("class", "Classes", "—", "Classes merged after its own."),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "Children",
        "—",
        "Initials or an icon. Place it before AvatarImage."
    ),
];

const BADGE: &[PropDoc] = &[
    prop!(
        "label",
        "Option<String>",
        "None",
        "The accessible name, e.g. \"Online\"."
    ),
    prop!(
        "class",
        "Classes",
        "—",
        "Classes merged after its own. Set the colour here."
    ),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "Option<Children>",
        "None",
        "An icon. Hidden on Sm avatars."
    ),
];

const GROUP: &[PropDoc] = &[
    prop!(
        "size",
        "AvatarSize",
        "Md",
        "The size of the avatars and the count."
    ),
    prop!("class", "Classes", "—", "Classes merged after its own."),
    prop!(
        "attrs",
        "Attrs",
        "—",
        "Forwarded attributes, for example a11y:label for the group."
    ),
    prop!(
        "children",
        "Children",
        "—",
        "The avatars, then an AvatarGroupCount."
    ),
];

const COUNT: &[PropDoc] = &[
    prop!("class", "Classes", "—", "Classes merged after its own."),
    prop!("attrs", "Attrs", "—", "Forwarded attributes."),
    prop!(
        "children",
        "Children",
        "—",
        "The count, such as \"+3\", or an icon."
    ),
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Avatar",
            lead = "An image or initials that represent a person.",
            trail = vec!["Components", "Display"],
            crates = vec!["zgui-ui::avatar"]
        ) {
            Example(files = sources!["examples/demo.rs", "examples/demo.css"]) { AvatarDemo() }
            Section(title = "Usage") {
                CodeBlock(code = USAGE, lang = Lang::Rust)
                Prose(text = "Use `src` for the common case, or compose `AvatarFallback`, `AvatarImage` and `AvatarBadge` as children. `src` is a path relative to the working directory, or a `zgui-bytes:` URL for images in memory.")
            }
            Section(title = "Examples") {
                Example(title = "Fallback", description = "The initials show while the image loads, or if it is missing or broken.", files = sources!["examples/fallback.rs", "examples/fallback.css"]) {
                    AvatarFallbacks()
                }
                Example(title = "Sizes", description = "Three sizes, with a picture and with initials.", files = sources!["examples/sizes.rs"]) {
                    AvatarSizes()
                }
                Example(title = "Badge", description = "A status mark in the corner. Give it a `label` so the status is not conveyed by colour alone.", files = sources!["examples/badge.rs", "examples/badge.css"]) {
                    AvatarWithBadge()
                }
                Example(title = "Group", description = "Overlapping avatars with a count.", files = sources!["examples/group.rs"]) {
                    AvatarGroups()
                }
                Example(title = "Changing picture", description = "`src` is a signal. Setting it to None shows the initials.", files = sources!["examples/dynamic.rs", "examples/dynamic.css"]) {
                    AvatarDynamic()
                }
                Example(title = "Team members", description = "A member list with role menus.", files = sources!["examples/team.rs", "examples/team.css"]) {
                    AvatarTeam()
                }
            }
            Section(title = "API reference") {
                PropsTable(props = AVATAR, caption = "Avatar")
                PropsTable(props = IMAGE, caption = "AvatarImage")
                PropsTable(props = FALLBACK, caption = "AvatarFallback")
                PropsTable(props = BADGE, caption = "AvatarBadge")
                PropsTable(props = GROUP, caption = "AvatarGroup")
                PropsTable(props = COUNT, caption = "AvatarGroupCount")
            }
            Section(title = "Accessibility") {
                Prose(text = "An avatar is announced as one image named by `label`; the image and initials inside are hidden. Give `AvatarBadge` a `label` such as \"Online\", or include the status in the avatar's label.")
            }
        }
    }
}

const USAGE: &str = r#"use zgui::prelude::*;
use zgui_ui::prelude::*;

view! {
    Avatar(src = "avatars/amara.png", label = "Amara Okafor") {"AO"}

    Avatar(size = AvatarSize::Lg, label = "Amara Okafor") {
        AvatarFallback {"AO"}
        AvatarImage(src = "avatars/amara.png")
        AvatarBadge(label = "Online")
    }
}"#;
