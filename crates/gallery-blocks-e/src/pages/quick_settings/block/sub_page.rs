use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::shell::{Page, Shell};
use super::tiles::Tile;

/// The frame every sub-page shares: a header with Back, the title and, for a page that belongs
/// to a tile, that tile's switch; the page's own content; and a footer button.
///
/// The page is always mounted. It waits off to the right of the panel and slides in over the
/// main page; when it comes in, the focus moves to Back, so the keyboard follows it.
#[component]
pub fn SubPage(
    shell: Shell,
    page: Page,
    title: &'static str,
    /// The tile whose switch sits in the header.
    #[prop(optional)]
    tile: Option<Tile>,
    /// What the footer button opens.
    footer: &'static str,
    children: Children,
) -> impl IntoView {
    let back = NodeRef::new();
    let here = move || shell.page.get() == page;
    let follow = RenderEffect::new(move |_| {
        if here() {
            back.focus();
        }
    });
    on_cleanup_local(move || drop(follow));

    view! {
        column(
            class = "qs-page qs-sub",
            attr:data-page = format!("{page:?}").to_lowercase(),
            attr:data-place = move || Some(shell.place(page).to_owned())
        ) {
            row(class = "qs-sub__head") {
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconSm,
                    node_ref = back,
                    class = "qs-sub__back",
                    a11y:label = "Back",
                    on:click = move |_| shell.back()
                ) {
                    Lucide(icon = lucide::ARROW_LEFT)
                }
                text(class = "qs-sub__title", a11y:role = {Role::Heading}) {{title}}
                if move || tile.is_some() {
                    Switch(
                        checked = Binding::controlled(
                            Signal::derive_local(move || tile.is_some_and(|t| shell.tile_on(t))),
                            move |_: bool| {
                                if let Some(tile) = tile {
                                    shell.toggle_tile(tile);
                                }
                            }
                        ),
                        class = "qs-sub__switch",
                        a11y:label = title
                    )
                } else {}
            }
            column(class = "qs-sub__body") {
                {children.into_view_once()}
            }
            row(class = "qs-sub__foot") {
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Sm,
                    class = "qs-sub__settings",
                    on:click = move |_| shell.close()
                ) {
                    Lucide(icon = lucide::SETTINGS)
                    text {{footer}}
                }
            }
        }
    }
}
