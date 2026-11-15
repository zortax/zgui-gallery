use super::machine::{Machine, Slot};
use super::play_eval::{env_new, env_set, eval};
use super::play_lexer::tokenize;
use super::play_parser::parse;
use super::sources::FileId;
use super::trace::Trace;
use super::value::Typed;
use super::world::tokens_typed;

/// The lines `calc` evaluates; the second divides by an amount that is zero.
pub const LINES: [&str; 2] = ["price * qty + 250", "(price * qty) / split"];

/// Plays `calc` from its first line to its panic and records every stop: the debugger then
/// moves through the recording as if through the running program.
pub fn record() -> Trace {
    let mut m = Machine::new();
    main(&mut m);
    m.finish()
}

/// `main`, line by line.
fn main(m: &mut Machine) {
    m.call("main", "calc", FileId::Main, "fn main()", Vec::new());
    m.entry();
    m.line("println!(\"calc");
    m.print("calc 0.3.1\n", false);
    m.line("let mut env = Env::new();");
    env_new(m);
    m.set("env", Slot::Env("Env"));
    for (name, value) in [("price", 1250), ("qty", 3), ("split", 0)] {
        m.line(&format!("env.set(\"{name}\""));
        env_set(m, name, value);
    }
    m.line("let lines = [");
    let lines = LINES.map(|line| Typed::str("&str", line)).to_vec();
    m.own("lines", Typed::seq("[&str; 2]", lines));
    for (n, line) in LINES.iter().enumerate() {
        m.line("for (n, line) in");
        m.own("n", Typed::int("usize", n as i64));
        m.own("line", Typed::str("&&str", line));
        m.line("let tokens = lexer::tokenize(line);");
        let tokens = tokenize(m, line);
        m.own("tokens", tokens_typed("Vec<Token>", &tokens));
        m.line("let expr = parser::parse(&tokens);");
        let expr = parse(m, &tokens);
        m.own("expr", expr.typed("Expr"));
        m.line("let value = eval::eval(&expr, &mut env);");
        let Some(value) = eval(m, &expr) else {
            return;
        };
        m.own("value", Typed::int("i64", value));
        m.line("println!(\"[{n}]");
        m.print(&format!("[{n}] {line} = {value}\n"), false);
        m.unset(&["tokens", "expr", "value"]);
    }
}
