use super::machine::{Machine, Slot};
use super::sources::FileId;
use super::value::Typed;
use super::world::Ex;

const MODULE: &str = "calc::eval";

/// The frames a division by zero passes through in the standard library, innermost first.
pub const LIBRARY: [(&str, &str, &str); 4] = [
    ("rust_panic", "std::panicking", "panicking.rs:862"),
    ("begin_panic_handler", "std::panicking", "panicking.rs:697"),
    ("panic_fmt", "core::panicking", "panicking.rs:75"),
    (
        "panic_const_div_by_zero",
        "core::panicking::panic_const",
        "panicking.rs:178",
    ),
];

/// What the panic says, without the location.
pub const PANIC_MESSAGE: &str = "attempt to divide by zero";

/// Where the division is: the line and the column of `a / b`, both from one.
pub fn panic_location() -> (usize, usize) {
    let source = FileId::Eval.source();
    source
        .lines()
        .enumerate()
        .find_map(|(n, text)| text.find("a / b").map(|col| (n + 1, col + 1)))
        .unwrap_or((1, 1))
}

pub fn env_new(m: &mut Machine) {
    m.call("Env::new", MODULE, FileId::Eval, "pub fn new()", Vec::new());
    m.line("Self::default()");
    m.ret();
}

pub fn env_set(m: &mut Machine, name: &str, value: i64) {
    m.call(
        "Env::set",
        MODULE,
        FileId::Eval,
        "pub fn set(",
        vec![
            ("self", Slot::Env("&mut Env")),
            ("name", Slot::Own(Typed::str("&str", name))),
            ("value", Slot::Own(Typed::int("i64", value))),
        ],
    );
    m.line("self.vars.insert");
    m.world.vars.push((name.to_owned(), value));
    m.ret();
}

fn env_get(m: &mut Machine, name: &str) -> i64 {
    m.call(
        "Env::get",
        MODULE,
        FileId::Eval,
        "fn get(",
        vec![
            ("self", Slot::Env("&mut Env")),
            ("name", Slot::Own(Typed::str("&str", name))),
        ],
    );
    m.line("self.lookups += 1;");
    m.world.lookups += 1;
    m.line("self.vars[name]");
    m.ret();
    m.world.lookup(name)
}

/// `eval::eval`, line by line. `None` when it panicked.
pub fn eval(m: &mut Machine, expr: &Ex) -> Option<i64> {
    m.call(
        "eval",
        MODULE,
        FileId::Eval,
        "pub fn eval(",
        vec![
            ("expr", Slot::Own(expr.typed("&Expr"))),
            ("env", Slot::Env("&mut Env")),
        ],
    );
    m.line("EVALS.fetch_add");
    m.world.evals += 1;
    m.line("match expr {");
    let value = match expr {
        Ex::Num(n) => {
            m.line("Expr::Num(n) => *n,");
            m.own("n", Typed::int("&i64", *n));
            *n
        }
        Ex::Var(name) => {
            m.line("Expr::Var(name) => env.get(name),");
            m.own("name", Typed::str("&String", name));
            env_get(m, name)
        }
        Ex::Binary { op, lhs, rhs } => {
            let arm = "Expr::Binary { op, lhs, rhs } => {";
            m.own_on(arm, "op", Typed::char(*op).as_ty("&char"));
            m.own_on(arm, "lhs", lhs.typed("&Box<Expr>"));
            m.own_on(arm, "rhs", rhs.typed("&Box<Expr>"));
            m.line("let a = eval(lhs, env);");
            let a = eval(m, lhs)?;
            m.own("a", Typed::int("i64", a));
            m.line("let b = eval(rhs, env);");
            let b = eval(m, rhs)?;
            m.own("b", Typed::int("i64", b));
            m.line("match op {");
            let (arm, value) = match op {
                '+' => ("'+' => a + b", a + b),
                '-' => ("'-' => a - b", a - b),
                '*' => ("'*' => a * b", a * b),
                _ => ("'/' => a / b", a.checked_div(b).unwrap_or(0)),
            };
            m.line(arm);
            if *op == '/' && b == 0 {
                let (line, col) = panic_location();
                m.print(
                    &format!(
                        "thread 'main' panicked at src/eval.rs:{line}:{col}:\n{PANIC_MESSAGE}\n\
                         note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n"
                    ),
                    true,
                );
                m.panic(&LIBRARY);
                return None;
            }
            value
        }
    };
    m.ret();
    Some(value)
}
