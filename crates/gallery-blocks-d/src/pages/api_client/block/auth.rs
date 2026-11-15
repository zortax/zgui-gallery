use zgui::prelude::*;

use super::data::AuthDef;
use super::outgoing::base64;

/// The auth of one request, as plain data.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct AuthSnap {
    pub kind: String,
    pub token: String,
    pub username: String,
    pub password: String,
    pub key_name: String,
    pub key_value: String,
    pub key_in: String,
}

/// How a request authenticates: `none`, `bearer`, `basic` or `apikey`, and the fields of each.
/// Every kind keeps its fields while another is chosen, so switching back loses nothing.
#[derive(Clone, Copy)]
pub struct Auth {
    pub kind: RwSignal<String, LocalStorage>,
    pub token: RwSignal<String, LocalStorage>,
    pub username: RwSignal<String, LocalStorage>,
    pub password: RwSignal<String, LocalStorage>,
    pub key_name: RwSignal<String, LocalStorage>,
    pub key_value: RwSignal<String, LocalStorage>,
    /// `header` or `query`.
    pub key_in: RwSignal<String, LocalStorage>,
}

impl Auth {
    pub fn new(def: AuthDef) -> Self {
        let (kind, user, pass, name, value) = match def {
            AuthDef::None => ("none", "", "", "X-Harbor-Key", ""),
            AuthDef::Bearer => ("bearer", "", "", "X-Harbor-Key", ""),
            AuthDef::Basic(user, pass) => ("basic", user, pass, "X-Harbor-Key", ""),
            AuthDef::ApiKey(name, value) => ("apikey", "", "", name, value),
        };
        let text = |s: &str| RwSignal::new_local(s.to_owned());
        Self {
            kind: text(kind),
            token: text("{{token}}"),
            username: text(user),
            password: text(pass),
            key_name: text(name),
            key_value: text(value),
            key_in: text("header"),
        }
    }

    /// Tracked.
    pub fn snapshot(self) -> AuthSnap {
        AuthSnap {
            kind: self.kind.get(),
            token: self.token.get(),
            username: self.username.get(),
            password: self.password.get(),
            key_name: self.key_name.get(),
            key_value: self.key_value.get(),
            key_in: self.key_in.get(),
        }
    }

    pub fn snapshot_untracked(self) -> AuthSnap {
        AuthSnap {
            kind: self.kind.get_untracked(),
            token: self.token.get_untracked(),
            username: self.username.get_untracked(),
            password: self.password.get_untracked(),
            key_name: self.key_name.get_untracked(),
            key_value: self.key_value.get_untracked(),
            key_in: self.key_in.get_untracked(),
        }
    }

    pub fn apply(self, snap: &AuthSnap) {
        self.kind.set(snap.kind.clone());
        self.token.set(snap.token.clone());
        self.username.set(snap.username.clone());
        self.password.set(snap.password.clone());
        self.key_name.set(snap.key_name.clone());
        self.key_value.set(snap.key_value.clone());
        self.key_in.set(snap.key_in.clone());
    }
}

impl AuthSnap {
    /// The header or query parameter it adds, with variables put in by `resolve`.
    pub fn credential(&self, resolve: impl Fn(&str) -> String) -> Option<(bool, String, String)> {
        match self.kind.as_str() {
            "bearer" => Some((
                true,
                "Authorization".into(),
                format!("Bearer {}", resolve(&self.token)),
            )),
            "basic" => {
                let pair = format!("{}:{}", resolve(&self.username), resolve(&self.password));
                Some((
                    true,
                    "Authorization".into(),
                    format!("Basic {}", base64(&pair)),
                ))
            }
            "apikey" => Some((
                self.key_in != "query",
                self.key_name.clone(),
                resolve(&self.key_value),
            )),
            _ => None,
        }
    }
}
