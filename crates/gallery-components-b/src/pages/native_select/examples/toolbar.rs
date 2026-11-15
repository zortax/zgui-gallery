use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

const CSS: &str = include_str!("toolbar.css");
const TOTAL: usize = 248;

#[component]
pub fn NativeSelectToolbar() -> impl IntoView {
    install_stylesheet("example-native-select-toolbar", CSS);
    let per_page = RwSignal::new_local(String::from("25"));
    let page = RwSignal::new_local(1_usize);
    let size = move || per_page.with(|p| p.parse::<usize>().unwrap_or(25));
    let pages = move || TOTAL.div_ceil(size());
    let on_change = UnsyncCallback::new(move |_: String| page.set(1));

    view! {
        row(class = "pager") {
            text(class = "pager__text") {"Rows per page"}
            NativeSelect(
                value = per_page,
                size = NativeSelectSize::Sm,
                on_change = on_change,
                a11y:label = "Rows per page"
            ) {
                NativeSelectOption(value = "10") {"10"}
                NativeSelectOption(value = "25") {"25"}
                NativeSelectOption(value = "50") {"50"}
                NativeSelectOption(value = "100") {"100"}
            }
            text(class = "pager__text pager__range") {
                {move || {
                    let start = (page.get() - 1) * size() + 1;
                    let end = (page.get() * size()).min(TOTAL);
                    format!("{start}–{end} of {TOTAL}")
                }}
            }
            Button(
                variant = ButtonVariant::Outline,
                size = ButtonSize::IconSm,
                a11y:label = "Previous page",
                disabled = Signal::derive_local(move || page.get() == 1),
                on:click = move |_| page.update(|p| *p -= 1)
            ) {
                Lucide(icon = lucide::CHEVRON_LEFT)
            }
            Button(
                variant = ButtonVariant::Outline,
                size = ButtonSize::IconSm,
                a11y:label = "Next page",
                disabled = Signal::derive_local(move || page.get() >= pages()),
                on:click = move |_| page.update(|p| *p += 1)
            ) {
                Lucide(icon = lucide::CHEVRON_RIGHT)
            }
        }
    }
}
