use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::Placement;

use super::annotation_list::AnnotationListProps;
use super::outline::OutlineProps;
use super::reader::{Reader, Side, flag};
use super::thumbnails::ThumbnailsProps;

/// The sidebar: thumbnails of the pages, the outline and the annotations.
///
/// The three panels stay mounted in one cell and cross-fade, so switching keeps each one's
/// scroll position and moves nothing around them. The sidebar slides shut by animating its own
/// width; what is inside keeps its width and is clipped, so nothing in it re-wraps on the way.
#[component]
pub fn Sidebar(reader: Reader) -> impl IntoView {
    let tab = Binding::controlled(
        Signal::derive_local(move || reader.side.get().key().to_owned()),
        move |key: String| reader.side.set(Side::from_key(&key)),
    );
    let count = move || reader.annotations.with(Vec::len).to_string();
    view! {
        box(
            class = "reader-side",
            attr:data-open = move || flag(reader.sidebar.get())
        ) {
            Tabs(value = tab, label = "Sidebar", class = "reader-side__tabs") {
                TabsList(variant = TabsListVariant::Line, class = "reader-side__bar") {
                    SideTab(value = "thumbnails", icon = lucide::GALLERY_VERTICAL_END, label = "Thumbnails")
                    SideTab(value = "outline", icon = lucide::TABLE_OF_CONTENTS, label = "Outline")
                    Tooltip {
                        TooltipTrigger {
                            TabsTrigger(value = "annotations", class = "reader-side__tab", a11y:label = "Annotations") {
                                Lucide(icon = lucide::MESSAGE_SQUARE_TEXT, size = IconSize::Md)
                                // The count has a slot two digits wide.
                                text(class = "reader-side__count") {{count}}
                            }
                        }
                        // Below the tab, so it never covers the toolbar above.
                        TooltipContent(placement = Placement::BOTTOM) {"Annotations"}
                    }
                }
                TabsContent(value = "thumbnails", keep_mounted = true, class = "reader-side__panel") {
                    Thumbnails(reader = reader)
                }
                TabsContent(value = "outline", keep_mounted = true, class = "reader-side__panel") {
                    Outline(reader = reader)
                }
                TabsContent(value = "annotations", keep_mounted = true, class = "reader-side__panel") {
                    AnnotationList(reader = reader)
                }
            }
        }
    }
}

#[component]
fn SideTab(value: &'static str, icon: &'static str, label: &'static str) -> impl IntoView {
    view! {
        Tooltip {
            TooltipTrigger {
                TabsTrigger(value = value, class = "reader-side__tab", a11y:label = label) {
                    Lucide(icon = icon, size = IconSize::Md)
                }
            }
            TooltipContent(placement = Placement::BOTTOM) {{label}}
        }
    }
}
