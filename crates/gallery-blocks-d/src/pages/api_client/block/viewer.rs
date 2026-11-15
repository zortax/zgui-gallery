use std::collections::BTreeSet;
use std::rc::Rc;

use zgui::prelude::*;
use zgui::reactive::RenderEffect;

use super::json::{Json, parse};
use super::response::Response;
use super::workspace::Workspace;

/// How the response pane shows what it shows: which tab, Pretty or Raw, and which objects and
/// arrays of the body are folded. A new response unfolds everything.
#[derive(Clone, Copy)]
pub struct Viewer {
    pub panel: RwSignal<String, LocalStorage>,
    pub mode: RwSignal<Vec<String>, LocalStorage>,
    pub folded: RwSignal<BTreeSet<usize>, LocalStorage>,
    /// The response of the tab showing, and its body read as JSON once per response.
    pub response: Signal<Option<Rc<Response>>, LocalStorage>,
    pub json: RwSignal<Option<Rc<Json>>, LocalStorage>,
}

impl Viewer {
    pub fn new(ws: Workspace) -> Self {
        let response = Signal::derive_local(move || ws.current().response.get());
        let json = RwSignal::new_local(None);
        let read = RenderEffect::new(move |_| {
            json.set(response.with(|r| r.as_ref().and_then(|r| parse(&r.body).ok().map(Rc::new))));
        });
        // Held for as long as the pane that built the viewer: an effect runs only while held.
        StoredValue::new_local(read);
        Self {
            panel: RwSignal::new_local("body".to_owned()),
            mode: RwSignal::new_local(vec!["pretty".to_owned()]),
            folded: RwSignal::new_local(BTreeSet::new()),
            response,
            json,
        }
    }

    pub fn pretty(self) -> bool {
        self.mode.with(|m| m.first().is_none_or(|m| m == "pretty"))
    }

    pub fn toggle_fold(self, node: usize) {
        self.folded.update(|f| {
            if !f.remove(&node) {
                f.insert(node);
            }
        });
    }
}
