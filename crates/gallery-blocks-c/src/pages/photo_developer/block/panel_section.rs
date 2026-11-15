use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::darkroom::Darkroom;
use super::param::Param;
use super::tool_button::ToolButtonProps;

/// The develop panels. Each is a group of settings that can be reset together.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Panel {
    Basic,
    ToneCurve,
    Color,
    Detail,
}

impl Panel {
    pub fn title(self) -> &'static str {
        match self {
            Panel::Basic => "Basic",
            Panel::ToneCurve => "Tone curve",
            Panel::Color => "Color",
            Panel::Detail => "Detail",
        }
    }

    pub fn params(self) -> &'static [Param] {
        match self {
            Panel::Basic => &Param::BASIC,
            Panel::ToneCurve => &[],
            Panel::Color => &Param::COLOR,
            Panel::Detail => &Param::DETAIL,
        }
    }
}

impl Darkroom {
    pub fn panel_is_default(self, panel: Panel) -> bool {
        let edit = self.edit();
        match panel {
            Panel::ToneCurve => edit.curve.is_linear(),
            _ => panel
                .params()
                .iter()
                .all(|&p| (edit.get(p) - self.default_value(p)).abs() < 1e-9),
        }
    }

    pub fn reset_panel(self, panel: Panel) {
        match panel {
            Panel::ToneCurve => {
                self.commit();
                self.update(|edit| edit.curve = super::curve::Curve::LINEAR);
                self.commit_as("Reset tone curve", "");
            }
            _ => self.reset_many(panel.params(), &format!("Reset {}", panel.title())),
        }
    }
}

/// A panel that folds away. `Collapsible` measures its content and animates to that height,
/// so opening one slides the panels below it down rather than jumping. The reset button sits
/// beside the trigger, not inside it, and is disabled while the panel is untouched.
#[component]
pub fn PanelSection(
    room: Darkroom,
    panel: Panel,
    #[prop(default = true)] default_open: bool,
    children: Children,
) -> impl IntoView {
    let auto = (panel == Panel::Basic).then(|| {
        view! {
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::Sm,
                class = "pd-section__auto",
                on:click = move |_| room.auto_tone()
            ) {"Auto"}
        }
        .into_view()
    });
    view! {
        Collapsible(default_open = default_open, class = "pd-section") {
            row(class = "pd-section__head") {
                CollapsibleTrigger(class = "pd-section__trigger") {
                    Lucide(icon = lucide::CHEVRON_DOWN, size = IconSize::Sm, class = "pd-section__chevron")
                    text(class = "pd-section__title") {{panel.title()}}
                }
                {auto}
                ToolButton(
                    icon = lucide::ROTATE_CCW,
                    label = "Reset panel",
                    disabled = Signal::derive_local(move || room.panel_is_default(panel)),
                    on:click = move |_| room.reset_panel(panel)
                )
            }
            CollapsibleContent(class = "pd-section__content") {
                column(class = "pd-section__body") {
                    {children.into_view_once()}
                }
            }
        }
    }
}
