//! The token set the gallery is showing right now, for value readouts.

use gallery_kit::prelude::*;
use gallery_kit::theme::use_theme_state;
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui_tokens::Theme;

/// The active theme's tokens, in the scheme on screen, shared by every row of the page.
#[derive(Copy, Clone)]
pub(crate) struct ActiveTokens(Memo<Theme>);

impl ActiveTokens {
    /// Provides the active tokens to everything below. Follows the theme, the scheme and the
    /// theme builder's overrides.
    pub(crate) fn provide() {
        let state = use_theme_state();
        let theme = Memo::new(move |_| {
            if state.scheme.get().wants_light() {
                state.light()
            } else {
                state.dark()
            }
        });
        provide_context(Self(theme));
    }

    /// The value `property` is declared with in the active theme. Tracks.
    pub(crate) fn value(self, property: &str) -> String {
        self.0
            .with(|theme| declared(theme, property))
            .unwrap_or_default()
    }
}

/// The declared value of one token.
fn declared(theme: &Theme, property: &str) -> Option<String> {
    let groups = [
        theme.scale.pairs(),
        theme.color.pairs(),
        theme.control.pairs(),
        theme.space.pairs(),
        theme.radius.pairs(),
        theme.typography.pairs(),
        theme.shadow.pairs(),
        theme.motion.pairs(),
    ];
    groups
        .into_iter()
        .flatten()
        .find(|(name, _)| *name == property)
        .map(|(_, value)| value.to_owned())
}

/// The declared value of `name` as quiet code, and a button that copies `var(name)`.
#[component]
pub(crate) fn TokenMeta(
    /// The custom property.
    name: &'static str,
) -> impl IntoView {
    let tokens = expect_context::<ActiveTokens>();
    let copy = Signal::stored_local(format!("var({name})"));

    view! {
        row(class = "tok-meta") {
            column(class = "tok-meta__text") {
                text(class = "tok-meta__name") {{name}}
                text(class = "tok-meta__value") {{move || tokens.value(name)}}
            }
            CopyButton(text = copy, label = format!("Copy var({name})"), class = "tok-meta__copy")
        }
    }
}
