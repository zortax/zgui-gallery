use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn SidebarRight() -> impl IntoView {
    install_stylesheet("example-sidebar-right", include_str!("right.css"));

    view! {
        box(class = "sidebar-right") {
            // With side = Right the frame lays its children out in reverse: the panel still
            // comes first.
            SidebarProvider(
                side = SidebarSide::Right,
                collapse = SidebarCollapse::Offcanvas,
                shortcut = false
            ) {
                Sidebar(label = "Properties") {
                    SidebarHeader { text(class = "sidebar-right__heading") {"Rectangle"} }
                    SidebarSeparator()
                    SidebarContent {
                        SidebarGroup {
                            SidebarGroupLabel {"Layout"}
                            SidebarGroupContent {
                                column(class = "sidebar-right__field") {
                                    Label {"Size"}
                                    box(class = "sidebar-right__pair") {
                                        Input(label = "Width", default_value = "160")
                                        Input(label = "Height", default_value = "110")
                                    }
                                }
                            }
                        }
                        SidebarGroup {
                            SidebarGroupLabel {"Appearance"}
                            SidebarGroupContent {
                                column(class = "sidebar-right__field") {
                                    Label {"Corner radius"}
                                    Slider(
                                        default_value = 12.0,
                                        max = 48.0,
                                        label = "Corner radius"
                                    )
                                }
                            }
                        }
                    }
                    SidebarRail()
                }
                SidebarInset {
                    row(class = "sidebar-right__toolbar") {
                        text {"Untitled design"}
                        SidebarTrigger(label = "Toggle properties")
                    }
                    column(class = "sidebar-right__canvas") {
                        box(class = "sidebar-right__shape")
                    }
                }
            }
        }
    }
}
