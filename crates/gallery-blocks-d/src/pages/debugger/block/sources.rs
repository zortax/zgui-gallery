//! The program being debugged: `calc`, a calculator for named amounts in four files.

/// One source file of the program.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FileId {
    Main,
    Lexer,
    Parser,
    Eval,
}

impl FileId {
    pub const ALL: [FileId; 4] = [FileId::Main, FileId::Lexer, FileId::Parser, FileId::Eval];

    pub fn index(self) -> usize {
        self as usize
    }

    /// The file name, as a tab and a frame show it.
    pub fn name(self) -> &'static str {
        match self {
            FileId::Main => "main.rs",
            FileId::Lexer => "lexer.rs",
            FileId::Parser => "parser.rs",
            FileId::Eval => "eval.rs",
        }
    }

    pub fn path(self) -> &'static str {
        match self {
            FileId::Main => "src/main.rs",
            FileId::Lexer => "src/lexer.rs",
            FileId::Parser => "src/parser.rs",
            FileId::Eval => "src/eval.rs",
        }
    }

    pub fn source(self) -> &'static str {
        match self {
            FileId::Main => MAIN_RS,
            FileId::Lexer => LEXER_RS,
            FileId::Parser => PARSER_RS,
            FileId::Eval => EVAL_RS,
        }
    }

    /// The text of line `line`, counting from zero.
    pub fn line_text(self, line: usize) -> &'static str {
        self.source().lines().nth(line).unwrap_or("")
    }

    /// Whether a breakpoint on `line` can be hit: a line inside a function body that is not
    /// blank, a comment, a lone brace or a `fn` header.
    pub fn is_code(self, line: usize) -> bool {
        let text = self.line_text(line).trim();
        let empty = matches!(text, "" | "{" | "}" | "};" | "},") || text.starts_with("//");
        !empty && !text.contains("fn ") && self.in_function_body(line)
    }

    /// Whether `line` is inside a function's braces, found by counting braces from the top.
    fn in_function_body(self, line: usize) -> bool {
        let mut depth = 0usize;
        // The depth just outside the function the walk is in, while it is in one.
        let mut outside = None;
        for text in self.source().lines().take(line) {
            let text = text.trim();
            if outside.is_none() && text.contains("fn ") && text.ends_with('{') {
                outside = Some(depth);
            }
            depth = (depth + text.matches('{').count()).saturating_sub(text.matches('}').count());
            if outside.is_some_and(|d| depth <= d) {
                outside = None;
            }
        }
        outside.is_some_and(|d| depth > d)
    }
}

pub const MAIN_RS: &str = r##"//! A calculator for named amounts, one line at a time.

mod eval;
mod lexer;
mod parser;

use eval::Env;

static VERSION: &str = "0.3.1";

fn main() {
    println!("calc {VERSION}");
    let mut env = Env::new();
    env.set("price", 1250);
    env.set("qty", 3);
    env.set("split", 0);

    let lines = ["price * qty + 250", "(price * qty) / split"];
    for (n, line) in lines.iter().enumerate() {
        let tokens = lexer::tokenize(line);
        let expr = parser::parse(&tokens);
        let value = eval::eval(&expr, &mut env);
        println!("[{n}] {line} = {value}");
    }
}
"##;

pub const LEXER_RS: &str = r##"//! Splits a line of arithmetic into tokens.

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Num(i64),
    Ident(String),
    Op(char),
    LParen,
    RParen,
}

pub fn tokenize(src: &str) -> Vec<Token> {
    let chars: Vec<char> = src.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_ascii_digit() {
            let start = i;
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
            let text: String = chars[start..i].iter().collect();
            tokens.push(Token::Num(text.parse().unwrap()));
            continue;
        }
        if c.is_alphabetic() {
            let start = i;
            while i < chars.len() && chars[i].is_alphanumeric() {
                i += 1;
            }
            tokens.push(Token::Ident(chars[start..i].iter().collect()));
            continue;
        }
        match c {
            '+' | '-' | '*' | '/' => tokens.push(Token::Op(c)),
            '(' => tokens.push(Token::LParen),
            ')' => tokens.push(Token::RParen),
            _ => {}
        }
        i += 1;
    }
    tokens
}
"##;

pub const PARSER_RS: &str = r##"//! Builds an expression tree from tokens, by precedence.

use crate::lexer::Token;

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Num(i64),
    Var(String),
    Binary {
        op: char,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
    },
}

struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
}

pub fn parse(tokens: &[Token]) -> Expr {
    let mut parser = Parser { tokens, pos: 0 };
    parser.expr()
}

impl Parser<'_> {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn advance(&mut self) -> Option<Token> {
        let token = self.tokens.get(self.pos).cloned();
        self.pos += 1;
        token
    }

    /// `term (('+' | '-') term)*`
    fn expr(&mut self) -> Expr {
        let mut lhs = self.term();
        while let Some(&Token::Op(op @ ('+' | '-'))) = self.peek() {
            self.advance();
            let rhs = self.term();
            lhs = Expr::Binary {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
        }
        lhs
    }

    /// `factor (('*' | '/') factor)*`
    fn term(&mut self) -> Expr {
        let mut lhs = self.factor();
        while let Some(&Token::Op(op @ ('*' | '/'))) = self.peek() {
            self.advance();
            let rhs = self.factor();
            lhs = Expr::Binary {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
        }
        lhs
    }

    /// A number, a name, or an expression in parentheses.
    fn factor(&mut self) -> Expr {
        match self.advance() {
            Some(Token::Num(n)) => Expr::Num(n),
            Some(Token::Ident(name)) => Expr::Var(name),
            Some(Token::LParen) => {
                let inner = self.expr();
                self.advance(); // the closing parenthesis
                inner
            }
            other => panic!("expected a value, found {other:?}"),
        }
    }
}
"##;

pub const EVAL_RS: &str = r##"//! Evaluates an expression tree against named amounts.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};

use crate::parser::Expr;

/// How many nodes have been evaluated, for the summary line.
pub static EVALS: AtomicU32 = AtomicU32::new(0);

#[derive(Debug, Default)]
pub struct Env {
    vars: HashMap<String, i64>,
    lookups: u32,
}

impl Env {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(&mut self, name: &str, value: i64) {
        self.vars.insert(name.to_owned(), value);
    }

    fn get(&mut self, name: &str) -> i64 {
        self.lookups += 1;
        self.vars[name]
    }
}

pub fn eval(expr: &Expr, env: &mut Env) -> i64 {
    EVALS.fetch_add(1, Ordering::Relaxed);
    match expr {
        Expr::Num(n) => *n,
        Expr::Var(name) => env.get(name),
        Expr::Binary { op, lhs, rhs } => {
            let a = eval(lhs, env);
            let b = eval(rhs, env);
            match op {
                '+' => a + b,
                '-' => a - b,
                '*' => a * b,
                '/' => a / b,
                _ => unreachable!("unknown operator {op}"),
            }
        }
    }
}
"##;
