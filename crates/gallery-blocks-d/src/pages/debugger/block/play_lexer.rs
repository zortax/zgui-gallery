use super::machine::{Machine, Slot};
use super::sources::FileId;
use super::value::Typed;
use super::world::{Tok, tokens_typed};

fn index(i: usize) -> Typed {
    Typed::int("usize", i as i64)
}

/// `lexer::tokenize`, line by line.
pub fn tokenize(m: &mut Machine, src: &str) -> Vec<Tok> {
    let param = Typed::str("&str", src);
    m.call(
        "tokenize",
        "calc::lexer",
        FileId::Lexer,
        "pub fn tokenize(",
        vec![("src", Slot::Own(param))],
    );
    m.line("let chars: Vec<char>");
    let chars: Vec<char> = src.chars().collect();
    m.own(
        "chars",
        Typed::seq("Vec<char>", chars.iter().map(|c| Typed::char(*c)).collect()),
    );
    m.line("let mut tokens = Vec::new();");
    let mut tokens = Vec::new();
    m.own("tokens", tokens_typed("Vec<Token>", &tokens));
    m.line("let mut i = 0;");
    let mut i = 0;
    m.own("i", index(i));
    loop {
        m.line("while i < chars.len() {");
        if i >= chars.len() {
            break;
        }
        m.line("let c = chars[i];");
        let c = chars[i];
        m.own("c", Typed::char(c));
        m.line("if c.is_ascii_digit()");
        if c.is_ascii_digit() {
            m.line_in("if c.is_ascii_digit()", "let start = i;");
            let start = i;
            m.own("start", index(start));
            loop {
                m.line("chars[i].is_ascii_digit()");
                if i >= chars.len() || !chars[i].is_ascii_digit() {
                    break;
                }
                m.line_in("chars[i].is_ascii_digit()", "i += 1;");
                i += 1;
                m.own("i", index(i));
            }
            m.line("let text: String");
            let text: String = chars[start..i].iter().collect();
            m.own("text", Typed::str("String", &text));
            m.line("tokens.push(Token::Num");
            tokens.push(Tok::Num(text.parse().unwrap_or(0)));
            m.own("tokens", tokens_typed("Vec<Token>", &tokens));
            m.line_in("tokens.push(Token::Num", "continue;");
            m.unset(&["c", "start", "text"]);
            continue;
        }
        m.line("if c.is_alphabetic()");
        if c.is_alphabetic() {
            m.line_in("if c.is_alphabetic()", "let start = i;");
            let start = i;
            m.own("start", index(start));
            loop {
                m.line("chars[i].is_alphanumeric()");
                if i >= chars.len() || !chars[i].is_alphanumeric() {
                    break;
                }
                m.line_in("chars[i].is_alphanumeric()", "i += 1;");
                i += 1;
                m.own("i", index(i));
            }
            m.line("tokens.push(Token::Ident");
            tokens.push(Tok::Ident(chars[start..i].iter().collect()));
            m.own("tokens", tokens_typed("Vec<Token>", &tokens));
            m.line_in("tokens.push(Token::Ident", "continue;");
            m.unset(&["c", "start"]);
            continue;
        }
        m.line("match c {");
        match c {
            '+' | '-' | '*' | '/' => {
                m.line("'+' | '-' | '*' | '/'");
                tokens.push(Tok::Op(c));
            }
            '(' => {
                m.line("'(' =>");
                tokens.push(Tok::LParen);
            }
            ')' => {
                m.line("')' =>");
                tokens.push(Tok::RParen);
            }
            _ => m.line("_ => {}"),
        }
        m.own("tokens", tokens_typed("Vec<Token>", &tokens));
        m.line_in("_ => {}", "i += 1;");
        i += 1;
        m.own("i", index(i));
        m.unset(&["c"]);
    }
    m.line("tokens");
    m.ret();
    tokens
}
