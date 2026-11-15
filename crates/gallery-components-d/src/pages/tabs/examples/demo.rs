use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

#[component]
pub fn TabsDemo() -> impl IntoView {
    install_stylesheet("example-tabs-demo", include_str!("demo.css"));

    view! {
        Tabs(default_value = "account", label = "Account settings", class = "tabs-demo") {
            TabsList {
                TabsTrigger(value = "account") {"Account"}
                TabsTrigger(value = "password") {"Password"}
            }
            TabsContent(value = "account") {
                Card {
                    CardHeader {
                        CardTitle {"Account"}
                        CardDescription {
                            "Make changes to your account here. Click save when you're done."
                        }
                    }
                    CardContent {
                        column(class = "tabs-demo__fields") {
                            column(class = "tabs-demo__field") {
                                Label {"Name"}
                                Input(label = "Name", default_value = "Pedro Duarte")
                            }
                            column(class = "tabs-demo__field") {
                                Label {"Username"}
                                Input(label = "Username", default_value = "@peduarte")
                            }
                        }
                    }
                    CardFooter { Button {"Save changes"} }
                }
            }
            TabsContent(value = "password") {
                Card {
                    CardHeader {
                        CardTitle {"Password"}
                        CardDescription {
                            "Change your password here. After saving, you'll be logged out."
                        }
                    }
                    CardContent {
                        column(class = "tabs-demo__fields") {
                            column(class = "tabs-demo__field") {
                                Label {"Current password"}
                                Input(label = "Current password")
                            }
                            column(class = "tabs-demo__field") {
                                Label {"New password"}
                                Input(label = "New password")
                            }
                        }
                    }
                    CardFooter { Button {"Save password"} }
                }
            }
        }
    }
}
