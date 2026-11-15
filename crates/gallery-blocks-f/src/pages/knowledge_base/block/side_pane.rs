use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::backlinks::BacklinksProps;
use super::kb::{Kb, Side};
use super::outline::OutlineProps;
use super::tag_list::TagListProps;

/// The right sidebar: the open note's outline, the notes linking to it, and the vault's tags.
///
/// The three panels stay mounted in one cell of a grid and cross-fade, so switching keeps each
/// one's scroll position and moves nothing around them. The tabs are icons named in tooltips, so
/// the bar fits however narrow the sidebar is dragged and however large the type.
#[component]
pub fn SidePane(kb: Kb) -> impl IntoView {
    let tab = Binding::controlled(
        Signal::derive_local(move || kb.side.get().key().to_owned()),
        move |key: String| {
            let side = match key.as_str() {
                "backlinks" => Side::Backlinks,
                "tags" => Side::Tags,
                _ => Side::Outline,
            };
            kb.side.set(side);
        },
    );
    view! {
        Tabs(value = tab, label = "Note details", class = "kb-side") {
            TabsList(variant = TabsListVariant::Line, class = "kb-side__tabs") {
                SideTab(value = "outline", icon = lucide::TABLE_OF_CONTENTS, label = "Outline")
                SideTab(value = "backlinks", icon = lucide::LINK_2, label = "Backlinks")
                SideTab(value = "tags", icon = lucide::TAGS, label = "Tags")
            }
            TabsContent(value = "outline", keep_mounted = true, class = "kb-side__panel") {
                Outline(kb = kb)
            }
            TabsContent(value = "backlinks", keep_mounted = true, class = "kb-side__panel") {
                Backlinks(kb = kb)
            }
            TabsContent(value = "tags", keep_mounted = true, class = "kb-side__panel") {
                TagList(kb = kb)
            }
        }
    }
}

#[component]
fn SideTab(value: &'static str, icon: &'static str, label: &'static str) -> impl IntoView {
    view! {
        Tooltip {
            TooltipTrigger {
                TabsTrigger(value = value, class = "kb-side__tab", a11y:label = label) {
                    Lucide(icon = icon, size = IconSize::Md)
                }
            }
            TooltipContent {{label}}
        }
    }
}
