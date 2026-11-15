use std::rc::Rc;

use zgui::prelude::*;
use zgui_editor::{Document, EditorHandle};

use super::auth::Auth;
use super::data::{REQUESTS, RequestDef};
use super::env::Env;
use super::kv::{KvList, Pair};
use super::method::Method;
use super::outgoing::{query_pair, query_pairs, split_query};
use super::response::Response;
use super::url_paint::paint_url;

/// Everything a request is, as plain data: what is saved, what the history keeps, and what
/// tells whether a tab has unsaved changes.
#[derive(Clone, PartialEq, Debug)]
pub struct Snapshot {
    pub method: Method,
    pub url: String,
    pub params: Vec<Pair>,
    pub headers: Vec<Pair>,
    pub body: String,
    pub auth: super::auth::AuthSnap,
}

/// One request of the collection, as it is being edited.
///
/// The URL's query and the Params grid are one thing seen twice: typing a query into the URL
/// rewrites the enabled params, and editing the grid rewrites the query. Every request exists
/// from the start, whether a tab is open on it or not, so closing a tab loses nothing.
#[derive(Clone, Copy)]
pub struct Request {
    pub id: u32,
    pub env: Env,
    pub method: RwSignal<Method, LocalStorage>,
    pub url: RwSignal<String, LocalStorage>,
    pub params: KvList,
    pub headers: KvList,
    pub body: StoredValue<Document, LocalStorage>,
    /// Bumped by every edit of the body, which a `Document` does not report reactively.
    pub body_edits: RwSignal<u64, LocalStorage>,
    pub auth: Auth,
    pub saved: RwSignal<Rc<Snapshot>, LocalStorage>,
    pub response: RwSignal<Option<Rc<Response>>, LocalStorage>,
    /// Which of Params, Headers, Body and Auth shows.
    pub panel: RwSignal<String, LocalStorage>,
    pub url_editor: StoredValue<Option<EditorHandle>, LocalStorage>,
    pub body_editor: StoredValue<Option<EditorHandle>, LocalStorage>,
}

impl Request {
    pub fn new(def: &RequestDef, env: Env) -> Self {
        let pairs = |list: &[super::data::PairDef]| {
            list.iter()
                .map(|(on, k, v, note)| Pair::new(*on, k, v, note))
                .collect::<Vec<_>>()
        };
        let params = pairs(def.params);
        let url = with_query(def.path, &params);
        let auth = Auth::new(def.auth);
        let saved = Snapshot {
            method: def.method,
            url: url.clone(),
            params: params.clone(),
            headers: pairs(def.headers),
            body: def.body.to_owned(),
            auth: auth.snapshot_untracked(),
        };
        let panel = if def.method.has_body() {
            "body"
        } else {
            "params"
        };
        Self {
            id: def.id,
            env,
            method: RwSignal::new_local(def.method),
            url: RwSignal::new_local(url),
            params: KvList::new(params),
            headers: KvList::new(pairs(def.headers)),
            body: StoredValue::new_local(Document::new(def.body)),
            body_edits: RwSignal::new_local(0),
            auth,
            saved: RwSignal::new_local(Rc::new(saved)),
            response: RwSignal::new_local(None),
            panel: RwSignal::new_local(panel.to_owned()),
            url_editor: StoredValue::new_local(None),
            body_editor: StoredValue::new_local(None),
        }
    }

    pub fn def(self) -> &'static RequestDef {
        REQUESTS
            .iter()
            .find(|d| d.id == self.id)
            .unwrap_or(&REQUESTS[0])
    }

    pub fn name(self) -> &'static str {
        self.def().name
    }

    pub fn body_text(self) -> String {
        self.body.with_value(Document::text)
    }

    /// The request as it stands. Tracked, also through the body's edits.
    pub fn snapshot(self) -> Snapshot {
        self.body_edits.get();
        Snapshot {
            method: self.method.get(),
            url: self.url.get(),
            params: self.params.pairs(),
            headers: self.headers.pairs(),
            body: self.body_text(),
            auth: self.auth.snapshot(),
        }
    }

    /// Whether it differs from what is saved. Tracked.
    pub fn is_dirty(self) -> bool {
        let now = self.snapshot();
        self.saved.with(|saved| **saved != now)
    }

    pub fn save(self) {
        let now = self.snapshot();
        self.saved.set(Rc::new(now));
    }

    /// The URL editor's text changed: the enabled params follow its query.
    pub fn url_typed(self, text: String) {
        let (_, query) = split_query(&text);
        let pairs: Vec<(String, String)> = query_pairs(query)
            .into_iter()
            .filter(|(k, _)| !k.is_empty())
            .collect();
        self.url.set(text);
        self.params.sync_enabled(&pairs);
    }

    /// The Params grid changed: the URL's query follows the enabled params.
    pub fn params_edited(self) {
        let url = self.url.get_untracked();
        let (base, _) = split_query(&url);
        let next = with_query(base, &self.params.pairs());
        if next != url {
            self.set_url(&next);
        }
    }

    /// Puts `url` into the URL editor, or only into the state while no editor is mounted.
    pub fn set_url(self, url: &str) {
        self.url.set(url.to_owned());
        if let Some(editor) = self.url_editor.get_value() {
            editor.set_text(url);
            paint_url(&editor, self.env.def_untracked());
        }
    }

    pub fn set_body(self, text: &str) {
        let len = self.body.with_value(Document::len_bytes);
        self.body
            .with_value(|doc| doc.apply(vec![(0..len, text.to_owned())]));
        self.body_edits.update(|n| *n += 1);
    }

    /// Makes the request what `snap` says, as a restore from the history does.
    pub fn apply(self, snap: &Snapshot) {
        self.method.set(snap.method);
        self.params.set_pairs(snap.params.clone());
        self.headers.set_pairs(snap.headers.clone());
        self.auth.apply(&snap.auth);
        self.set_url(&snap.url);
        if self.body_text() != snap.body {
            self.set_body(&snap.body);
        }
    }
}

/// `base` followed by the enabled params with a name, as an escaped query.
pub fn with_query(base: &str, params: &[Pair]) -> String {
    let query: Vec<String> = params
        .iter()
        .filter(|p| p.enabled && !p.key.is_empty())
        .map(|p| query_pair(&p.key, &p.value))
        .collect();
    if query.is_empty() {
        base.to_owned()
    } else {
        format!("{base}?{}", query.join("&"))
    }
}
