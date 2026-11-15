use zgui::prelude::*;
use zgui::{component, view};

use super::client::Client;
use super::data::State;
use super::fact::FactProps;
use super::format;
use super::pieces_map::PiecesMapProps;
use super::transfer::Transfer;

/// The selected transfer at a glance: its pieces map, then what it has moved, where it comes
/// from and where it goes. With nothing selected every value reads "—" and nothing changes
/// size.
#[component]
pub fn GeneralTab(client: Client) -> impl IntoView {
    let fact = move |read: fn(&Transfer) -> String| {
        Signal::derive_local(move || client.with_selected(read).unwrap_or_else(|| "—".to_owned()))
    };
    let pieces = move || {
        client
            .with_selected(|t| {
                let (n, unit) = format::size(t.spec.piece as f64);
                format!(
                    "{} of {} · {n} {unit} each",
                    format::count(t.pieces.have()),
                    format::count(t.pieces.state.len())
                )
            })
            .unwrap_or_default()
    };
    let web =
        Signal::derive_local(move || client.with_selected(|t| t.spec.http()).unwrap_or(false));
    let error_tone = Signal::derive_local(move || {
        client
            .with_selected(|t| t.state == State::Error)
            .unwrap_or(false)
            .then(|| "error".to_owned())
    });

    view! {
        column(class = "xfer-general") {
            row(class = "xfer-pieces-head") {
                text(class = "xfer-pieces-head__title") {"Pieces"}
                text(class = "xfer-pieces-head__count") {{pieces}}
                spacer()
                row(class = "xfer-legend") {
                    box(class = "xfer-legend__swatch", attr:data-tone = "have")
                    text {"Downloaded"}
                    box(class = "xfer-legend__swatch", attr:data-tone = "partial")
                    text {"In progress"}
                    box(class = "xfer-legend__swatch", attr:data-tone = "missing")
                    text {"Missing"}
                    box(class = "xfer-legend__swatch", attr:data-tone = "skipped")
                    text {"Skipped"}
                }
            }
            PiecesMap(client = client)
            box(class = "xfer-facts") {
                Fact(label = "Downloaded", value = fact(|t| {
                    format!("{} of {}", format::size_text(t.done_bytes()), format::size_text(t.wanted_bytes()))
                }))
                Fact(label = "Info hash", web_label = "URL", web = web, value = fact(|t| t.spec.source.clone()), mono = true)
                Fact(label = "Uploaded", value = fact(|t| {
                    if t.spec.http() {
                        "— (not shared)".to_owned()
                    } else {
                        format!("{} · ratio {}", format::size_text(t.uploaded), format::ratio(t.ratio()))
                    }
                }))
                Fact(label = "Save path", value = fact(|t| t.spec.save_path.clone()))
                Fact(label = "Availability", web_label = "Connections", web = web, value = fact(|t| {
                    if t.spec.http() {
                        format!("{} to the server", if t.state == State::Downloading { 8 } else { 0 })
                    } else {
                        format!("{:.3} copies among {} peers", t.availability(), t.peers.len())
                    }
                }))
                Fact(label = "Tracker", web_label = "Server", web = web, value = fact(|t| t.spec.origin().to_owned()))
                Fact(label = "Status", value = fact(status), tone = error_tone)
                Fact(label = "Created", value = fact(|t| t.spec.created.clone()))
                Fact(label = "Added", value = fact(|t| t.spec.added.clone()))
                Fact(label = "Comment", value = fact(|t| {
                    if t.spec.comment.is_empty() { "—".to_owned() } else { t.spec.comment.clone() }
                }))
            }
        }
    }
}

/// What the transfer is doing, in words.
fn status(t: &Transfer) -> String {
    match t.state {
        State::Error => t.error.clone().unwrap_or_else(|| "Failed".to_owned()),
        State::Checking => format!("Checking pieces, {}", format::percent(t.check)),
        State::Downloading if t.spec.http() => format!("Downloading from {}", t.spec.origin()),
        State::Downloading => format!("Downloading from {} peers", t.peers.len()),
        State::Seeding => format!("Seeding to {} peers", t.peers.len()),
        State::Queued => "Waiting for a free download slot".to_owned(),
        State::Paused => "Paused".to_owned(),
        State::Completed => "Finished".to_owned(),
    }
}
