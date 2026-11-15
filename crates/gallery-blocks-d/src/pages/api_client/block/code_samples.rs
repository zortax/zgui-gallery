use gallery_kit::code::languages;
use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_editor::{EditorHandle, EditorProps};
use zgui_ui::prelude::*;

use super::codegen::{curl, fetch, reqwest};
use super::compose::outgoing;
use super::js_paint::paint_js;
use super::raw_view::read_only;
use super::response::bytes;
use super::workspace::Workspace;

/// The three samples, written when the dialog opens from the request as it stands, with the
/// active environment's variables put in. Each is a read-only editor, kept mounted under its
/// tab: curl and Rust with their bundled grammars, `fetch` coloured by a small lexer.
#[component]
pub fn CodeSamples(ws: Workspace, lang: RwSignal<String, LocalStorage>) -> impl IntoView {
    let request = ws.current_untracked();
    let snap = request.snapshot();
    let out = outgoing(&snap, ws.env.active.get_untracked(), ws.now());
    let samples = [curl(&out), fetch(&out), reqwest(&out)];
    let path = out.target().map_or_else(|| out.url.clone(), |t| t.path);
    let what = format!("{} {path}", out.method.as_str());
    let texts = StoredValue::new_local(samples.clone());

    let clipboard = try_use_clipboard();
    let copy = {
        let what = what.clone();
        move |_: &mut EventCx<'_, events::Click>| {
            let Some(clipboard) = &clipboard else {
                return;
            };
            let index = match lang.get_untracked().as_str() {
                "fetch" => 1,
                "reqwest" => 2,
                _ => 0,
            };
            let text = texts.with_value(|t| t[index].clone());
            let size = bytes(text.len());
            clipboard.set_text(ClipboardKind::Standard, text);
            if let Some(toasts) = ws.toasts {
                let title = [
                    "Copied the curl command",
                    "Copied the fetch call",
                    "Copied the reqwest code",
                ][index];
                toasts.push(
                    Toast::new(title)
                        .description(format!("{what} · {size}"))
                        .kind(ToastKind::Success),
                );
            }
        }
    };
    let [curl_text, fetch_text, rust_text] = samples;

    view! {
        DialogHeader {
            DialogTitle {"Generate code"}
            DialogDescription {{format!("{what} in {}, with its variables put in.", ws.env.def_untracked().name)}}
        }
        Tabs(value = lang, label = "Language", class = "apic-codegen__tabs") {
            TabsList(variant = TabsListVariant::Line) {
                TabsTrigger(value = "curl") {"curl"}
                TabsTrigger(value = "fetch") {"JavaScript fetch"}
                TabsTrigger(value = "reqwest") {"Rust reqwest"}
            }
            TabsContent(value = "curl", keep_mounted = true, class = "apic-codegen__panel") {
                Editor(class = "apic-code apic-codegen__code", text = curl_text.clone(), config = read_only(), language = "bash", registry = languages(), autofocus = false)
            }
            TabsContent(value = "fetch", keep_mounted = true, class = "apic-codegen__panel") {
                Editor(
                    class = "apic-code apic-codegen__code",
                    text = fetch_text.clone(),
                    config = read_only(),
                    autofocus = false,
                    on_ready = Box::new(|editor: EditorHandle| paint_js(&editor)) as Box<dyn Fn(EditorHandle)>
                )
            }
            TabsContent(value = "reqwest", keep_mounted = true, class = "apic-codegen__panel") {
                Editor(class = "apic-code apic-codegen__code", text = rust_text.clone(), config = read_only(), language = "rust", registry = languages(), autofocus = false)
            }
        }
        DialogFooter {
            DialogClose(variant = ButtonVariant::Outline) {"Close"}
            Button(class = "apic-codegen__copy", on:click = copy) {
                Lucide(icon = lucide::COPY)
                "Copy"
            }
        }
    }
}
