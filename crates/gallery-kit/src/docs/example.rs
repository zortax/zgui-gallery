//! A live example with the code it is built from.

use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use crate::code::{CodeBlockProps, CopyButtonProps, SourceFile};
use crate::docs::prose::ProseProps;
use crate::icons::{LucideProps, lucide};

/// A preview of a live example above a code panel with every file it is built from.
///
/// The code panel opens from the bar under the preview and mounts only while it is open, so a
/// page with many examples pays for its editors only when somebody reads one. The copy button
/// copies the file on screen, with gallery-only lines removed.
#[component]
pub fn Example(
    /// A heading above the example.
    #[prop(into, optional)]
    title: Option<String>,
    /// A sentence under the heading.
    #[prop(into, optional)]
    description: Option<String>,
    /// The files the example is built from, usually made with [`source!`](crate::source).
    #[prop(optional)]
    files: &'static [SourceFile],
    /// Whether the code panel starts open.
    #[prop(default = false)]
    open: bool,
    /// Whether the preview centres its content.
    #[prop(default = true)]
    center: bool,
    /// Whether the preview pads its content. Blocks that fill the frame turn this off.
    #[prop(default = true)]
    padded: bool,
    /// The minimum preview height, as a CSS length.
    #[prop(into, optional)]
    min_height: Option<String>,
    /// The fixed preview height, as a CSS length, for content that fills its frame.
    #[prop(into, optional)]
    height: Option<String>,
    /// The live example.
    children: Children,
) -> impl IntoView {
    let open = RwSignal::new_local(open || std::env::var_os("GALLERY_OPEN_CODE").is_some());
    let slug = title.as_deref().map(slug).unwrap_or_default();
    let selected = RwSignal::new_local(
        files
            .first()
            .map(|file| file.name.to_owned())
            .unwrap_or_default(),
    );
    let copy_text = Signal::derive_local(move || {
        let name = selected.get();
        files
            .iter()
            .find(|file| file.name == name)
            .or(files.first())
            .map(SourceFile::display_source)
            .unwrap_or_default()
    });
    let has_files = !files.is_empty();
    let slug_class = slug.clone();
    let heading = (title.is_some() || description.is_some()).then(|| {
        let title =
            title.map(|title| view! { text(class = "example__title") {{title}} }.into_view());
        let description = description
            .map(|text| view! { Prose(text = text, class = "example__description") }.into_view());
        view! { column(class = "example__heading") { {title} {description} } }
    });
    let bar = has_files.then(|| {
        view! {
            row(class = "example__bar") {
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Sm,
                    class = "example__toggle",
                    class = format!("example__toggle-{slug}"),
                    attr:data-open = move || open.get().then(|| "true".to_owned()),
                    on:click = move |_| open.update(|open| *open = !*open)
                ) {
                    Lucide(icon = lucide::CODE_XML, size = zgui_ui_icons::IconSize::Sm)
                    text {{move || if open.get() { "Hide code" } else { "Show code" }}}
                }
                text(class = "example__files") {{files.iter().map(|file| file.name).collect::<Vec<_>>().join(" · ")}}
                spacer()
                CopyButton(text = copy_text, label = "Copy example code")
            }
        }
        .into_view()
    });

    view! {
        column(class = "example", class = format!("example-{}", slug_class)) {
            {heading}
            column(class = "example__frame") {
                box(
                    class = "example__preview",
                    attr:data-center = move || center.then(|| "true".to_owned()),
                    attr:data-padded = move || padded.then(|| "true".to_owned()),
                    style:min-height = move || min_height.clone(),
                    style:height = move || height.clone()
                ) {
                    {children.into_view_once()}
                }
                {bar}
                if move || open.get() && has_files {
                    ExampleCode(files = files, selected = selected)
                } else {}
            }
        }
    }
}

/// The open code panel: one tab per file when there are several.
#[component]
fn ExampleCode(
    files: &'static [SourceFile],
    selected: RwSignal<String, zgui::reactive::LocalStorage>,
) -> impl IntoView {
    if files.len() == 1 {
        let file = files[0];
        return AnyView::new(view! {
            box(class = "example__code") {
                CodeBlock(code = file.display_source(), lang = file.lang, line_numbers = true, max_lines = 36_usize, copy = false, framed = false)
            }
        });
    }
    AnyView::new(view! {
        Tabs(value = selected, label = "Example files", class = "example__code example__code--tabs") {
            // `gallery-isolate` keeps the themes' tab restyling off this strip: it is panel
            // chrome, styled in docs.css.
            TabsList(variant = TabsListVariant::Line, class = "example__tabs gallery-isolate") {
                {files
                    .iter()
                    .map(|file| view! { TabsTrigger(value = file.name) {{file.name}} }.into_view())
                    .collect::<Vec<_>>()}
            }
            {files
                .iter()
                .map(|file| {
                    let file = *file;
                    view! {
                        TabsContent(value = file.name) {
                            CodeBlock(code = file.display_source(), lang = file.lang, line_numbers = true, max_lines = 36_usize, copy = false, framed = false)
                        }
                    }
                    .into_view()
                })
                .collect::<Vec<_>>()}
        }
    })
}

/// `Custom styles` becomes `custom-styles`, for classes a script can find an example by.
fn slug(title: &str) -> String {
    let mut out = String::new();
    for c in title.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_owned()
}
