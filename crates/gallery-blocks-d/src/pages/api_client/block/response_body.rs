use std::collections::BTreeSet;

use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::pretty::containers;
use super::pretty_view::PrettyViewProps;
use super::raw_view::RawViewProps;
use super::response::bytes;
use super::viewer::Viewer;
use super::workspace::Workspace;

/// The body: Pretty or Raw, both kept mounted in one cell, with folding and copying.
#[component]
pub fn ResponseBody(ws: Workspace, viewer: Viewer) -> impl IntoView {
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let unfoldable =
        Signal::derive_local(move || !viewer.pretty() || viewer.json.with(Option::is_none));
    let all = move || {
        viewer
            .json
            .with(|j| j.as_ref().map_or(0, |j| containers(j)))
    };
    let clipboard = try_use_clipboard();
    let copy = move |_: &mut EventCx<'_, events::Click>| {
        let (Some(response), Some(clipboard)) = (viewer.response.get_untracked(), &clipboard)
        else {
            return;
        };
        let text = viewer
            .json
            .get_untracked()
            .filter(|_| viewer.pretty())
            .map_or_else(|| response.body.clone(), |j| j.pretty());
        let size = bytes(text.len());
        clipboard.set_text(ClipboardKind::Standard, text);
        if let Some(toasts) = ws.toasts {
            toasts.push(
                Toast::new("Copied the response body")
                    .description(format!("{} · {size}", response.status_text()))
                    .kind(ToastKind::Success),
            );
        }
    };
    let content_type = move || {
        viewer.response.with(|r| {
            r.as_ref()
                .and_then(|r| {
                    r.header("Content-Type")
                        .map(|t| t.split(';').next().unwrap_or(t).to_owned())
                })
                .unwrap_or_else(|| "no content".into())
        })
    };

    view! {
        column(class = "apic-rbody") {
            row(class = "apic-rbody__bar") {
                ToggleGroup(value = viewer.mode, size = ToggleSize::Sm, variant = ToggleVariant::Outline, label = "Body view", class = "apic-rbody__mode") {
                    ToggleGroupItem(value = "pretty", class = "apic-rbody__pretty") {"Pretty"}
                    ToggleGroupItem(value = "raw", class = "apic-rbody__raw") {"Raw"}
                }
                text(class = "apic-rbody__type") {{content_type}}
                spacer()
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Sm,
                    class = "apic-rbody__fold",
                    disabled = unfoldable,
                    a11y:label = "Collapse all",
                    on:click = move |_| viewer.folded.set((1..all()).collect::<BTreeSet<_>>())
                ) {
                    Lucide(icon = lucide::FOLD_VERTICAL)
                    "Collapse"
                }
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Sm,
                    class = "apic-rbody__unfold",
                    disabled = unfoldable,
                    a11y:label = "Expand all",
                    on:click = move |_| viewer.folded.set(BTreeSet::new())
                ) {
                    Lucide(icon = lucide::UNFOLD_VERTICAL)
                    "Expand"
                }
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::IconSm,
                    class = "apic-rbody__copy",
                    disabled = Signal::derive_local(move || viewer.response.with(Option::is_none)),
                    a11y:label = "Copy the body",
                    on:click = copy
                ) {
                    Lucide(icon = lucide::COPY)
                }
            }
            stack(class = "apic-rbody__views") {
                box(class = "apic-rbody__view apic-face", attr:data-on = move || on(viewer.pretty())) {
                    PrettyView(viewer = viewer)
                }
                box(class = "apic-rbody__view apic-face", attr:data-on = move || on(!viewer.pretty())) {
                    RawView(viewer = viewer)
                }
            }
        }
    }
}
