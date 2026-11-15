use super::machine::{Machine, Slot};
use super::sources::FileId;
use super::value::Typed;
use super::world::{Ex, Tok, option_token, tokens_typed};

const MODULE: &str = "calc::parser";

fn enter(m: &mut Machine, func: &'static str, head: &str, this: &'static str) {
    m.call(
        func,
        MODULE,
        FileId::Parser,
        head,
        vec![("self", Slot::Parser(this))],
    );
}

/// `parser::parse`, line by line.
pub fn parse(m: &mut Machine, tokens: &[Tok]) -> Ex {
    let param = tokens_typed("&[Token]", tokens);
    m.call(
        "parse",
        MODULE,
        FileId::Parser,
        "pub fn parse(",
        vec![("tokens", Slot::Own(param))],
    );
    m.line("let mut parser = Parser");
    m.world.tokens = tokens.to_vec();
    m.world.pos = 0;
    m.set("parser", Slot::Parser("Parser"));
    m.line("parser.expr()");
    let tree = binary(m, Level::Expr);
    m.ret();
    tree
}

fn peek(m: &mut Machine) -> Option<Tok> {
    enter(m, "Parser::peek", "fn peek(", "&Parser");
    m.line("self.tokens.get(self.pos)");
    let token = m.world.tokens.get(m.world.pos).cloned();
    m.ret();
    token
}

fn advance(m: &mut Machine) -> Option<Tok> {
    enter(m, "Parser::advance", "fn advance(", "&mut Parser");
    m.line("let token = self.tokens.get(self.pos).cloned();");
    let token = m.world.tokens.get(m.world.pos).cloned();
    m.own("token", option_token(token.as_ref(), "Option<Token>"));
    m.line("self.pos += 1;");
    m.world.pos += 1;
    m.line_in("self.pos += 1;", "token");
    m.ret();
    token
}

/// `expr` and `term` have the same shape, one precedence level apart.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Level {
    Expr,
    Term,
}

fn binary(m: &mut Machine, level: Level) -> Ex {
    let (func, head, first, ops, rhs_line) = match level {
        Level::Expr => (
            "Parser::expr",
            "fn expr(",
            "let mut lhs = self.term();",
            ['+', '-'],
            "let rhs = self.term();",
        ),
        Level::Term => (
            "Parser::term",
            "fn term(",
            "let mut lhs = self.factor();",
            ['*', '/'],
            "let rhs = self.factor();",
        ),
    };
    let operand = |m: &mut Machine| match level {
        Level::Expr => binary(m, Level::Term),
        Level::Term => factor(m),
    };
    enter(m, func, head, "&mut Parser");
    m.line(first);
    let mut lhs = operand(m);
    m.own("lhs", lhs.typed("Expr"));
    loop {
        m.line_in(first, "while let Some");
        let op = match peek(m) {
            Some(Tok::Op(op)) if ops.contains(&op) => op,
            _ => break,
        };
        m.own("op", Typed::char(op));
        m.line_in("while let Some", "self.advance();");
        advance(m);
        m.line(rhs_line);
        let rhs = operand(m);
        m.own("rhs", rhs.typed("Expr"));
        m.line_in(rhs_line, "lhs = Expr::Binary {");
        lhs = Ex::Binary {
            op,
            lhs: Box::new(lhs),
            rhs: Box::new(rhs),
        };
        m.own("lhs", lhs.typed("Expr"));
        m.unset(&["op", "rhs"]);
    }
    m.line_in(rhs_line, "lhs");
    m.ret();
    lhs
}

fn factor(m: &mut Machine) -> Ex {
    enter(m, "Parser::factor", "fn factor(", "&mut Parser");
    m.line("match self.advance() {");
    let tree = match advance(m) {
        Some(Tok::Num(n)) => {
            m.line("Some(Token::Num(n))");
            m.own("n", Typed::int("i64", n));
            Ex::Num(n)
        }
        Some(Tok::Ident(name)) => {
            m.line("Some(Token::Ident(name))");
            m.own("name", Typed::str("String", &name));
            Ex::Var(name)
        }
        _ => {
            m.line("Some(Token::LParen) => {");
            m.line("let inner = self.expr();");
            let inner = binary(m, Level::Expr);
            m.own("inner", inner.typed("Expr"));
            m.line_in("let inner", "self.advance()");
            advance(m);
            m.line_in("let inner", "inner");
            inner
        }
    };
    m.ret();
    tree
}
