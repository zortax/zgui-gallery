use zgui::prelude::*;
use zgui::{component, variants, view};

// One enum per axis (`TagTone`, `TagSize`), a stable class list and one `data-*` attribute per
// axis for the sheet to select on.
variants! {
    pub TagVariants {
        base: "tag",
        tone: { Neutral => "", Info => "", Success => "", Danger => "" } = Neutral,
        size: { Sm => "tag--sm", Md => "", Lg => "tag--lg" } = Md,
    }
}

#[component]
fn Tag(#[prop(optional)] variants: TagVariants, children: Children) -> impl IntoView {
    install_stylesheet("example-styling-variants", include_str!("variants.css"));
    let [(_, tone), (_, size)] = variants.data_attributes();

    view! {
        box(class = variants.classes(), attr:data-tone = tone, attr:data-size = size) {
            {children.into_view_once()}
        }
    }
}

#[component]
pub fn TagMatrix() -> impl IntoView {
    let tones = [
        TagTone::Neutral,
        TagTone::Info,
        TagTone::Success,
        TagTone::Danger,
    ];
    let sizes = [TagSize::Sm, TagSize::Md, TagSize::Lg];

    view! {
        column(class = "doc-stack") {
            {sizes
                .into_iter()
                .map(|size| view! {
                    row(class = "doc-row") {
                        {tones
                            .into_iter()
                            .map(|tone| view! {
                                Tag(variants = {TagVariants { tone, size }}) {{tone.name()}}
                            }.into_view())
                            .collect::<Vec<_>>()}
                    }
                }.into_view())
                .collect::<Vec<_>>()}
        }
    }
}
