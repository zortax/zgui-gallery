use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::response_body::ResponseBodyProps;
use super::response_cookies::ResponseCookiesProps;
use super::response_headers::ResponseHeadersProps;
use super::response_meta::ResponseMetaProps;
use super::timeline::TimelineProps;
use super::viewer::Viewer;
use super::workspace::Workspace;

/// The response of the tab showing: Body, Headers, Cookies and Timeline over one pane, the
/// status, time and size, and the progress track.
///
/// The four panels are kept mounted and stacked in the same grid cell; a tab cross-fades them.
/// The track under the tabs is always there: while the request is out it animates, and the
/// panels under it dim but keep the last response until the next one replaces it.
#[component]
pub fn ResponsePane(ws: Workspace) -> impl IntoView {
    let viewer = Viewer::new(ws);
    let on = |yes: bool| yes.then(|| "true".to_owned());
    let sending = move || on(ws.sender.is_sending(ws.active.get()));
    let empty = move || on(viewer.response.with(Option::is_none));
    let count = |n: usize| if n == 0 { String::new() } else { n.to_string() };
    let headers = move || {
        count(
            viewer
                .response
                .with(|r| r.as_ref().map_or(0, |r| r.headers.len())),
        )
    };
    let cookies = move || {
        count(
            viewer
                .response
                .with(|r| r.as_ref().map_or(0, |r| r.cookies.len())),
        )
    };

    view! {
        Tabs(
            value = viewer.panel,
            label = "Response",
            class = "apic-resp",
            attr:data-sending = sending,
            attr:data-empty = empty
        ) {
            TabsList(variant = TabsListVariant::Line, class = "apic-resp__tabs") {
                TabsTrigger(value = "body", class = "apic-resp__tab") {"Body"}
                TabsTrigger(value = "headers", class = "apic-resp__tab") {
                    "Headers"
                    text(class = "apic-count") {{headers}}
                }
                TabsTrigger(value = "cookies", class = "apic-resp__tab") {
                    "Cookies"
                    text(class = "apic-count") {{cookies}}
                }
                TabsTrigger(value = "timeline", class = "apic-resp__tab") {"Timeline"}
            }
            ResponseMeta(ws = ws, viewer = viewer)
            box(class = "apic-track", a11y:hidden = true) {
                box(class = "apic-track__bar")
            }
            TabsContent(value = "body", keep_mounted = true, class = "apic-panel apic-dim") {
                ResponseBody(ws = ws, viewer = viewer)
            }
            TabsContent(value = "headers", keep_mounted = true, class = "apic-panel apic-dim") {
                ResponseHeaders(viewer = viewer)
            }
            TabsContent(value = "cookies", keep_mounted = true, class = "apic-panel apic-dim") {
                ResponseCookies(viewer = viewer)
            }
            TabsContent(value = "timeline", keep_mounted = true, class = "apic-panel apic-dim") {
                Timeline(viewer = viewer)
            }
            Empty(class = "apic-resp__empty") {
                EmptyHeader {
                    EmptyMedia(variant = EmptyMediaVariant::Icon) { Lucide(icon = lucide::SEND_HORIZONTAL) }
                    EmptyTitle {"No response yet"}
                    EmptyDescription {"Send the request to see what the server answers."}
                }
                EmptyContent {
                    row(class = "apic-tip") {
                        Kbd {"Ctrl"}
                        Kbd {"Enter"}
                    }
                }
            }
        }
    }
}
