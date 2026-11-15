use super::json::{Json, parse, quoted};
use super::outgoing::Target;
use super::response::Cookie;

/// An endpoint's answer before the gateway adds its headers and the network its timing.
pub struct Answer {
    pub status: u16,
    pub body: Option<Json>,
    pub problem: bool,
    pub headers: Vec<(String, String)>,
    pub cookies: Vec<Cookie>,
    /// How long the server works on it, in milliseconds.
    pub work_ms: f32,
}

impl Answer {
    pub fn ok(status: u16, work_ms: f32, body: &str) -> Self {
        Self {
            status,
            body: Some(read(body)),
            problem: false,
            headers: Vec::new(),
            cookies: Vec::new(),
            work_ms,
        }
    }

    pub fn empty(work_ms: f32) -> Self {
        Self {
            status: 204,
            body: None,
            problem: false,
            headers: Vec::new(),
            cookies: Vec::new(),
            work_ms,
        }
    }

    /// An RFC 9457 problem document.
    pub fn problem(
        status: u16,
        kind: &str,
        title: &str,
        detail: &str,
        headers: Vec<(String, String)>,
    ) -> Self {
        let body = format!(
            r#"{{"type": "https://docs.harbor.dev/problems/{kind}", "title": {}, "status": {status}, "detail": {}}}"#,
            quoted(title),
            quoted(detail)
        );
        Self {
            status,
            body: Some(read(&body)),
            problem: true,
            headers,
            cookies: Vec::new(),
            work_ms: 6.0,
        }
    }

    pub fn with_field(mut self, key: &str, value: Json) -> Self {
        if let Some(Json::Obj(fields)) = &mut self.body {
            fields.push((key.to_owned(), value));
        }
        self
    }

    pub fn content_type(&self) -> &'static str {
        if self.problem {
            "application/problem+json"
        } else {
            "application/json; charset=utf-8"
        }
    }
}

fn read(text: &str) -> Json {
    parse(text).unwrap_or_else(|e| Json::Str(format!("fixture error: {}", e.message)))
}

pub fn query<'a>(target: &'a Target, key: &str) -> Option<&'a str> {
    target
        .query
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
}
