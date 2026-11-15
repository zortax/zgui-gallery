use gallery_kit::icons::{LucideProps, lucide};
use zgui::geom::{DevicePx, Point};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::console_editor::ConsoleEditorProps;
use super::console_tab::ConsoleTabProps;
use super::queries::QueryTab;
use super::tool_button::ToolButtonProps;
use super::workbench::Workbench;

/// The query consoles: a strip of tabs over one editor per console.
///
/// Every console's editor stays mounted, stacked in one cell, and a tab only changes which one
/// is visible, so switching keeps each console's caret, selection, scroll and undo history.
#[component]
pub fn Consoles(bench: Workbench) -> impl IntoView {
    let queries = bench.queries;
    // The strip clips the tabs that do not fit, and scrolls to bring the active one into view
    // when it changes or a console opens. The scroll is carried out after the next layout, so a
    // tab added in the same flush is already in the extent.
    let strip = NodeRef::new();
    let follow = RenderEffect::new(move |_: Option<()>| {
        let active = queries.active.get();
        let (at, count) = queries
            .tabs
            .with(|tabs| (tabs.iter().position(|t| t.id == active), tabs.len()));
        if let Some(at) = at {
            reveal(strip, at, count);
        }
    });
    on_cleanup_local(move || drop(follow));

    view! {
        column(class = "sqlw-consoles") {
            row(class = "sqlw-tabs") {
                row(node_ref = strip, class = "sqlw-tabs__list", a11y:role = {Role::TabList}, a11y:label = "Consoles") {
                    for tab in move || queries.tabs.get(), key = |t: &QueryTab| t.id {
                        ConsoleTab(bench = bench, tab = tab)
                    }
                }
                ToolButton(
                    tip = "New console",
                    class = "sqlw-tabs__new",
                    size = ButtonSize::IconXs,
                    on_press = UnsyncCallback::new(move |()| queries.new_console())
                ) {
                    Lucide(icon = lucide::PLUS)
                }
            }
            stack(class = "sqlw-editors") {
                for tab in move || queries.tabs.get(), key = |t: &QueryTab| t.id {
                    ConsoleEditor(bench = bench, tab = tab)
                }
            }
        }
    }
}

/// Scrolls the strip so the tab at `at`, of `count` tabs of one width, is inside it.
fn reveal(strip: NodeRef, at: usize, count: usize) {
    let scale = strip.scale().max(0.01);
    let position = strip.scroll_position();
    let (now, width) = (
        position.offset.x.0 / scale,
        position.scrollport.width.0 / scale,
    );
    let tab = position.content_size.width.0 / scale / count.max(1) as f32;
    let left = at as f32 * tab;
    let to = if left < now {
        left
    } else if left + tab > now + width && width > 0.0 {
        left + tab - width
    } else {
        return;
    };
    let to = Point::new(DevicePx(to * scale), DevicePx(0.0));
    strip.scroll_to(ScrollTarget::Offset(to), ScrollBehavior::Instant);
}
