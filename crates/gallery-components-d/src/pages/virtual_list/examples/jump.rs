use zgui::geom::{DevicePx, Point};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const ROWS: usize = 50_000;
const ROW: f32 = 36.0;

#[component]
pub fn VirtualListJump() -> impl IntoView {
    install_stylesheet("example-virtual-list-jump", include_str!("jump.css"));
    // node_ref names the scroll container, so the list can be scrolled from outside.
    let port = NodeRef::new();
    let wanted = RwSignal::new_local(String::from("25000"));
    let target = RwSignal::new_local(None::<usize>);
    let jump = move || {
        let Ok(number) = wanted.get_untracked().trim().parse::<usize>() else {
            return;
        };
        let index = number.clamp(1, ROWS) - 1;
        target.set(Some(index));
        // Offsets are in device pixels: scale the CSS row height by the window's scale.
        let y = index as f32 * ROW * port.scale();
        let to = ScrollTarget::Offset(Point::new(DevicePx(0.0), DevicePx(y)));
        port.scroll_to(to, ScrollBehavior::Instant);
    };

    view! {
        column(class = "virtual-jump") {
            row(class = "virtual-jump__bar") {
                Input(value = wanted, label = "Row number", class = "virtual-jump__input")
                Button(size = ButtonSize::Sm, on:click = move |_| jump()) {"Jump to row"}
            }
            VirtualList(
                count = ROWS,
                row_size = ROW,
                label = "Transactions",
                node_ref = port,
                class = "virtual-jump__list",
                row = move |index: usize| view! {
                    row(
                        class = "virtual-jump__row",
                        attr:data-target = move || {
                            (target.get() == Some(index)).then(|| "true".to_owned())
                        }
                    ) {
                        text {{format!("Transaction #{}", index + 1)}}
                        text(class = "virtual-jump__balance") {{
                            format!("${}.{:02}", index * 37 % 9_000, index * 13 % 100)
                        }}
                    }
                }
            )
        }
    }
}
