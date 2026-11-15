//! The API Client block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::api_client::ApiClientProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/api_client.rs",
    "block/workspace.rs",
    "block/request.rs",
    "block/kv.rs",
    "block/auth.rs",
    "block/env.rs",
    "block/tree.rs",
    "block/sender.rs",
    "block/send.rs",
    "block/history.rs",
    "block/viewer.rs",
    "block/keys.rs",
    "block/sidebar.rs",
    "block/env_select.rs",
    "block/collection_tree.rs",
    "block/tree_row.rs",
    "block/env_vars.rs",
    "block/method_chip.rs",
    "block/request_tabs.rs",
    "block/request_tab.rs",
    "block/request_bar.rs",
    "block/request_line.rs",
    "block/method_select.rs",
    "block/url_field.rs",
    "block/url_editor.rs",
    "block/url_paint.rs",
    "block/var_card.rs",
    "block/send_button.rs",
    "block/request_panels.rs",
    "block/request_panel.rs",
    "block/kv_grid.rs",
    "block/kv_row.rs",
    "block/header_key.rs",
    "block/body_panel.rs",
    "block/auth_panel.rs",
    "block/auth_fields.rs",
    "block/response_pane.rs",
    "block/response_meta.rs",
    "block/response_body.rs",
    "block/pretty_view.rs",
    "block/pretty.rs",
    "block/raw_view.rs",
    "block/response_headers.rs",
    "block/response_cookies.rs",
    "block/timeline.rs",
    "block/history_popover.rs",
    "block/history_item.rs",
    "block/code_dialog.rs",
    "block/code_samples.rs",
    "block/codegen.rs",
    "block/js_paint.rs",
    "block/status_bar.rs",
    "block/compose.rs",
    "block/outgoing.rs",
    "block/server.rs",
    "block/endpoints.rs",
    "block/answer.rs",
    "block/handlers.rs",
    "block/validate.rs",
    "block/fixtures.rs",
    "block/response.rs",
    "block/json.rs",
    "block/json_read.rs",
    "block/method.rs",
    "block/data.rs",
    "block/block.css",
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "API Client",
            lead = "An HTTP client with a request collection, environments and variables, a \
                    key/value grid, a JSON body editor and a response viewer with a timing \
                    waterfall.",
            trail = vec!["Blocks", "Developer"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "760px") {
                ApiClient()
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "select") {"Select"}
                    PageLink(to = "combobox") {"Combobox"}
                    PageLink(to = "hover-card") {"Hover Card"}
                    PageLink(to = "tabs") {"Tabs"}
                    PageLink(to = "input") {"Input"}
                    PageLink(to = "checkbox") {"Checkbox"}
                    PageLink(to = "table") {"Table"}
                    PageLink(to = "toggle-group") {"Toggle Group"}
                    PageLink(to = "popover") {"Popover"}
                    PageLink(to = "dialog") {"Dialog"}
                    PageLink(to = "resizable") {"Resizable"}
                    PageLink(to = "empty") {"Empty"}
                    PageLink(to = "button") {"Button"}
                    PageLink(to = "tooltip") {"Tooltip"}
                    PageLink(to = "toast") {"Toast"}
                    PageLink(to = "spinner") {"Spinner"}
                    PageLink(to = "kbd") {"Kbd"}
                }
                Prose(text = "The URL field is a one-line zgui-editor that highlights `{{variables}}` \
                    with decorations. Requests are answered by a simulated server running in \
                    `blocking`.")
            }
        }
    }
}
