use zgui::prelude::*;
use zgui::{component, view};

/// What `cargo build` printed before the session started.
const BUILD: [(&str, &str); 6] = [
    ("cmd", "> cargo build --bin calc"),
    ("ok", "   Compiling calc v0.3.1 (/home/maya/calc)"),
    (
        "ok",
        "    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.84s",
    ),
    ("cmd", "> lldb-dap --connection listen://127.0.0.1:0"),
    ("note", "Listening for: connection://127.0.0.1:46211"),
    ("note", "Attached to process 48213 (target/debug/calc)"),
];

/// The Output tab: the build that made the program being debugged.
#[component]
pub fn OutputView() -> impl IntoView {
    view! {
        box(class = "dbg-output", a11y:role = {Role::Log}, a11y:label = "Build output") {
            {BUILD.map(|(kind, text)| view! {
                box(class = "dbg-output__line", attr:data-kind = {Some(kind.to_owned())}) {
                    text {{text}}
                }
            }.into_view()).into_iter().collect::<Vec<_>>()}
        }
    }
}
