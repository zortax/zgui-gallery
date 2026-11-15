use zgui::prelude::*;
use zgui::{component, view};

use super::client::Client;
use super::peer_row::PeerRowProps;

/// The peers of the selected transfer, with how much of it each has and how fast it trades
/// with us. A transfer with no peers says why in place of the rows, in a frame of the same
/// size.
#[component]
pub fn PeersTab(client: Client) -> impl IntoView {
    // A peer is known by its address, so a transfer that connects to new peers gets new rows.
    let keys = move || {
        client
            .with_selected(|t| {
                t.peers
                    .iter()
                    .map(|p| (t.spec.id, p.address.clone()))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    };
    let why = move || {
        client
            .with_selected(|t| {
                if t.spec.http() {
                    Some(format!(
                        "A web download has no peers: it comes straight from {}.",
                        t.spec.origin()
                    ))
                } else if t.peers.is_empty() {
                    Some(format!(
                        "Not connected to any peers while {}.",
                        t.state.label().to_lowercase()
                    ))
                } else {
                    None
                }
            })
            .unwrap_or_else(|| Some("Select a transfer to see its peers.".to_owned()))
    };

    view! {
        column(class = "xfer-table xfer-peers", a11y:role = {Role::Table}, a11y:label = "Peers") {
            row(class = "xfer-table__head", a11y:role = {Role::Row}) {
                text(class = "xfer-cell", attr:data-column = "peer") {"Peer"}
                text(class = "xfer-cell", attr:data-column = "client") {"Client"}
                text(class = "xfer-cell", attr:data-column = "have") {"Has"}
                text(class = "xfer-cell xfer-cell--end", attr:data-column = "pdown") {"Down"}
                text(class = "xfer-cell xfer-cell--end", attr:data-column = "pup") {"Up"}
                text(class = "xfer-cell", attr:data-column = "link") {"Connection"}
            }
            box(class = "xfer-table__scroll") {
                for key in move || keys(), key = |k: &(u32, String)| k.clone() {
                    PeerRow(client = client, transfer = key.0, address = key.1)
                }
            }
            box(class = "xfer-table__empty", attr:data-shown = move || why().map(|_| "true".to_owned())) {
                {move || why().unwrap_or_default()}
            }
        }
    }
}
