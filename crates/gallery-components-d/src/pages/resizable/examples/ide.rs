use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;
use zgui_ui_primitives::Orientation;

const CODE: &str = "fn main() {\n    let app = zgui::app();\n    app.run(|| view! { App() })\n}";

#[component]
pub fn ResizableIde() -> impl IntoView {
    install_stylesheet("example-resizable-ide", include_str!("ide.css"));
    let sizes = RwSignal::new_local(vec![22.0, 78.0]);
    let show = move || {
        let sizes = sizes.get();
        let shares = sizes.iter().map(|s| format!("{s:.1}%")).collect::<Vec<_>>();
        format!("on_change: [{}]", shares.join(", "))
    };

    view! {
        column(class = "resizable-ide") {
            box(class = "resizable-ide__frame") {
                ResizablePanelGroup(
                    label = "Editor layout",
                    on_change = UnsyncCallback::new(move |next: Vec<f64>| sizes.set(next))
                ) {
                    // min_pixels keeps the file list readable however narrow the window gets.
                    ResizablePanel(default_size = 22.0, min_pixels = 140.0, label = "Explorer") {
                        text(class = "resizable-ide__title") {"Explorer"}
                        column(class = "resizable-ide__files") {
                            row(class = "resizable-ide__file") {
                                Lucide(icon = lucide::FILE_CODE)
                                "main.rs"
                            }
                            row(class = "resizable-ide__file") {
                                Lucide(icon = lucide::FILE_CODE)
                                "app.rs"
                            }
                            row(class = "resizable-ide__file") {
                                Lucide(icon = lucide::FILE)
                                "Cargo.toml"
                            }
                        }
                    }
                    ResizableHandle(label = "Resize explorer")
                    ResizablePanel(default_size = 78.0) {
                        ResizablePanelGroup(direction = Orientation::Vertical, label = "Editor") {
                            ResizablePanel(default_size = 70.0, min_size = 30.0, label = "Code") {
                                text(class = "resizable-ide__title") {"main.rs"}
                                text(class = "resizable-ide__code") {{CODE}}
                            }
                            ResizableHandle(with_handle = true, label = "Resize terminal")
                            ResizablePanel(default_size = 30.0, label = "Terminal") {
                                text(class = "resizable-ide__title") {"Terminal"}
                                text(class = "resizable-ide__terminal") {"$ cargo run --release"}
                            }
                        }
                    }
                }
            }
            text(class = "resizable-ide__sizes") {{show}}
        }
    }
}
