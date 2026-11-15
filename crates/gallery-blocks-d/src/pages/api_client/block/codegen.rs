//! The request as code: a curl command, a `fetch` call, and a reqwest builder chain.

use super::compose::USER_AGENT;
use super::json::{Json, parse, quoted};
use super::method::Method;
use super::outgoing::Outgoing;

/// The headers worth writing down: the ones the user set, not the client's own.
fn written(out: &Outgoing) -> impl Iterator<Item = &(String, String)> {
    out.headers.iter().filter(|(_, v)| v != USER_AGENT)
}

/// The body pretty-printed when it is JSON, as it was typed otherwise.
fn body(out: &Outgoing) -> Option<String> {
    if out.body.trim().is_empty() {
        return None;
    }
    Some(parse(&out.body).map_or_else(|_| out.body.clone(), |v| v.pretty()))
}

fn shell(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}

pub fn curl(out: &Outgoing) -> String {
    let mut lines = vec![match out.method {
        Method::Head => "curl --head \\".to_owned(),
        m => format!("curl --request {} \\", m.as_str()),
    }];
    lines.push(format!("  --url {} \\", shell(&out.url)));
    for (name, value) in written(out) {
        lines.push(format!(
            "  --header {} \\",
            shell(&format!("{name}: {value}"))
        ));
    }
    if let Some(body) = body(out) {
        lines.push(format!("  --data {} \\", shell(&body)));
    }
    let last = lines.len() - 1;
    lines[last] = lines[last].trim_end_matches(" \\").to_owned();
    lines.join("\n") + "\n"
}

pub fn fetch(out: &Outgoing) -> String {
    let mut code = format!("const response = await fetch({}, {{\n", quoted(&out.url));
    code.push_str(&format!("  method: {},\n", quoted(out.method.as_str())));
    let headers: Vec<_> = written(out).collect();
    if !headers.is_empty() {
        code.push_str("  headers: {\n");
        for (name, value) in headers {
            code.push_str(&format!("    {}: {},\n", quoted(name), quoted(value)));
        }
        code.push_str("  },\n");
    }
    if let Some(body) = body(out) {
        let indented = body.replace('\n', "\n  ");
        if parse(&out.body).is_ok() {
            code.push_str(&format!("  body: JSON.stringify({indented}),\n"));
        } else {
            code.push_str(&format!("  body: {},\n", quoted(&body)));
        }
    }
    code.push_str("});\n\n");
    code.push_str(
        "if (!response.ok) {\n  throw new Error(`Harbor API answered ${response.status}`);\n}\n",
    );
    code.push_str("const data = await response.json();\n");
    code
}

pub fn reqwest(out: &Outgoing) -> String {
    let verb = out.method.as_str().to_ascii_lowercase();
    let mut code = String::from("let client = reqwest::Client::new();\n");
    code.push_str("let response = client\n");
    match verb.as_str() {
        "get" | "post" | "put" | "patch" | "delete" | "head" => {
            code.push_str(&format!("    .{verb}({})\n", quoted(&out.url)));
        }
        _ => code.push_str(&format!(
            "    .request(reqwest::Method::{}, {})\n",
            out.method.as_str(),
            quoted(&out.url)
        )),
    }
    for (name, value) in written(out) {
        match value.strip_prefix("Bearer ") {
            Some(token) if name == "Authorization" => {
                code.push_str(&format!("    .bearer_auth({})\n", quoted(token)));
            }
            _ => code.push_str(&format!(
                "    .header({}, {})\n",
                quoted(name),
                quoted(value)
            )),
        }
    }
    if let Some(body) = body(out) {
        match parse(&out.body) {
            Ok(Json::Obj(_) | Json::Arr(_)) => {
                let indented = body.replace('\n', "\n    ");
                code.push_str(&format!("    .json(&serde_json::json!({indented}))\n"));
            }
            _ => code.push_str(&format!("    .body({})\n", quoted(&body))),
        }
    }
    code.push_str("    .send()\n    .await?\n    .error_for_status()?;\n");
    code.push_str("let data: serde_json::Value = response.json().await?;\n");
    code
}
