use zgui::prelude::*;
use zgui::reactive::Memo;
use zgui::{component, view};

use super::client::Client;
use super::format;
use super::number_cell::NumberCellProps;

/// One peer: its flag and address, its client, how much it has, and the rates both ways.
#[component]
pub fn PeerRow(client: Client, transfer: u32, address: String) -> impl IntoView {
    let key = StoredValue::new(address.clone());
    let found = Memo::new(move |_| {
        key.with_value(|key| {
            client
                .with(transfer, |t| {
                    t.peers.iter().find(|p| p.address == *key).cloned()
                })
                .flatten()
        })
    });
    let (country, name, link) = found
        .get_untracked()
        .map_or(("", "", ""), |p| (p.country, p.client, p.link));
    let rate = move |up: bool| {
        Signal::derive_local(move || {
            found.with(|p| {
                p.as_ref()
                    .map(|p| if up { p.up } else { p.down })
                    .filter(|r| *r >= 512.0)
                    .map(format::rate)
            })
        })
    };
    let progress = move || found.with(|p| p.as_ref().map_or(0.0, |p| p.progress));

    view! {
        row(class = "xfer-table__row", a11y:role = {Role::Row}) {
            row(class = "xfer-cell", attr:data-column = "peer") {
                box(class = "xfer-flag", attr:data-cc = country, a11y:label = country.to_uppercase())
                text(class = "xfer-cell__text xfer-mono") {{address}}
            }
            text(class = "xfer-cell xfer-cell__text", attr:data-column = "client") {{name}}
            row(class = "xfer-cell", attr:data-column = "have") {
                box(class = "xfer-bar xfer-bar--peer") {
                    box(class = "xfer-bar__fill", style:transform = move || Some(format!("scaleX({:.3})", progress())))
                }
                text(class = "xfer-cell__percent") {{move || format::percent(progress())}}
            }
            NumberCell(column = "pdown", value = rate(false))
            NumberCell(column = "pup", value = rate(true))
            text(class = "xfer-cell xfer-cell__text", attr:data-column = "link") {{link}}
        }
    }
}
