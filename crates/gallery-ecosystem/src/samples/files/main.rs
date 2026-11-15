mod eval;
mod lexer;

use std::io::{self, BufRead, Write};

fn main() -> io::Result<()> {
    let stdin = io::stdin();
    let mut out = io::stdout().lock();
    writeln!(out, "calc 0.3 — type an expression, or `quit`")?;

    for line in stdin.lock().lines() {
        let line = line?;
        if line.trim() == "quit" {
            break;
        }
        match lexer::lex(&line).and_then(|tokens| eval::evaluate(&tokens)) {
            Ok(value) => writeln!(out, "= {value}")?,
            Err(error) => writeln!(out, "error: {error}")?,
        }
        out.flush()?;
    }
    Ok(())
}
