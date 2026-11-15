use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::client::Client;
use super::files_tab::FilesTabProps;
use super::general_tab::GeneralTabProps;
use super::peers_tab::PeersTabProps;
use super::speed_tab::SpeedTabProps;

/// The selected transfer in detail, in four tabs. The panels stay mounted in one grid cell
/// and cross-fade, so switching tabs moves nothing; each keeps its scroll position and its
/// canvases.
#[component]
pub fn DetailPane(client: Client) -> impl IntoView {
    let name = move || {
        client
            .with_selected(|t| t.spec.name.clone())
            .unwrap_or_else(|| "No transfer selected".to_owned())
    };
    let peers = move || {
        client
            .with_selected(|t| t.peers.len().to_string())
            .unwrap_or_else(|| "0".to_owned())
    };
    let files = move || {
        client
            .with_selected(|t| t.spec.files.len().to_string())
            .unwrap_or_else(|| "0".to_owned())
    };

    view! {
        Tabs(value = client.tab, class = "xfer-detail", label = "Transfer details") {
            row(class = "xfer-detail__head") {
                TabsList(variant = TabsListVariant::Line, class = "xfer-detail__tabs") {
                    TabsTrigger(value = "general", class = "xfer-tab--general") {
                        Lucide(icon = lucide::INFO, size = IconSize::Sm)
                        "General"
                    }
                    TabsTrigger(value = "peers", class = "xfer-tab--peers") {
                        Lucide(icon = lucide::USERS, size = IconSize::Sm)
                        "Peers"
                        box(class = "xfer-tab__count") {{peers}}
                    }
                    TabsTrigger(value = "files", class = "xfer-tab--files") {
                        Lucide(icon = lucide::FOLDER_TREE, size = IconSize::Sm)
                        "Files"
                        box(class = "xfer-tab__count") {{files}}
                    }
                    TabsTrigger(value = "speed", class = "xfer-tab--speed") {
                        Lucide(icon = lucide::CHART_AREA, size = IconSize::Sm)
                        "Speed"
                    }
                }
                text(class = "xfer-detail__name") {{name}}
            }
            box(class = "xfer-detail__panes") {
                TabsContent(value = "general", keep_mounted = true, class = "xfer-pane") {
                    GeneralTab(client = client)
                }
                TabsContent(value = "peers", keep_mounted = true, class = "xfer-pane") {
                    PeersTab(client = client)
                }
                TabsContent(value = "files", keep_mounted = true, class = "xfer-pane") {
                    FilesTab(client = client)
                }
                TabsContent(value = "speed", keep_mounted = true, class = "xfer-pane") {
                    SpeedTab(client = client)
                }
            }
        }
    }
}
