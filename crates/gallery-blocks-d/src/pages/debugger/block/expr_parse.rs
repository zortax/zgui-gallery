//! The expressions a watch, a breakpoint condition and the debug console understand: names,
//! paths, fields, indexing, `len()`, integer arithmetic, comparisons and `&&`/`||`.

#[derive(Clone, PartialEq, Debug)]
pub enum Node {
    Int(i64),
    Char(char),
    Str(String),
    Bool(bool),
    Name(String),
    Field(Box<Node>, String),
    Method(Box<Node>, String),
    Index(Box<Node>, Box<Node>),
    Neg(Box<Node>),
    Not(Box<Node>),
    Binary(Box<Node>, &'static str, Box<Node>),
}

#[derive(Clone, PartialEq, Debug)]
enum Tk {
    Int(i64),
    Char(char),
    Str(String),
    Ident(String),
    Punct(&'static str),
}

const PUNCT: [&str; 20] = [
    "==", "!=", "<=", ">=", "&&", "||", "<", ">", "+", "-", "*", "/", "%", "!", ".", "(", ")", "[",
    "]", "&",
];

fn lex(src: &str) -> Result<Vec<Tk>, String> {
    let chars: Vec<char> = src.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
        } else if c.is_ascii_digit() {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '_') {
                i += 1;
            }
            let text: String = chars[start..i].iter().filter(|c| **c != '_').collect();
            let n = text
                .parse()
                .map_err(|_| format!("integer literal is too large: `{text}`"))?;
            out.push(Tk::Int(n));
        } else if c.is_alphabetic() || c == '_' {
            // A name, or a path such as `calc::eval::EVALS`.
            let start = i;
            let word = |c: char| c.is_alphanumeric() || c == '_';
            loop {
                while i < chars.len() && word(chars[i]) {
                    i += 1;
                }
                match chars.get(i..i + 3) {
                    Some([':', ':', next]) if word(*next) => i += 2,
                    _ => break,
                }
            }
            out.push(Tk::Ident(chars[start..i].iter().collect()));
        } else if c == '\'' {
            match (chars.get(i + 1), chars.get(i + 2)) {
                (Some(ch), Some('\'')) => out.push(Tk::Char(*ch)),
                _ => return Err("unterminated character literal".into()),
            }
            i += 3;
        } else if c == '"' {
            let end = chars[i + 1..]
                .iter()
                .position(|c| *c == '"')
                .ok_or("unterminated double quote string")?;
            out.push(Tk::Str(chars[i + 1..i + 1 + end].iter().collect()));
            i += end + 2;
        } else {
            let rest: String = chars[i..chars.len().min(i + 2)].iter().collect();
            let punct = PUNCT
                .iter()
                .find(|p| rest.starts_with(**p))
                .ok_or_else(|| format!("unknown start of token: `{c}`"))?;
            out.push(Tk::Punct(punct));
            i += punct.len();
        }
    }
    Ok(out)
}

/// The most tokens an expression may have. Parsing and evaluating recurse, so this also bounds
/// how deep they go.
const MAX_TOKENS: usize = 256;

/// Parses `src`, or says what is wrong with it the way rustc would.
pub fn parse(src: &str) -> Result<Node, String> {
    let tokens = lex(src)?;
    if tokens.is_empty() {
        return Err("expected an expression".into());
    }
    if tokens.len() > MAX_TOKENS {
        return Err(format!(
            "expression is too long to evaluate: at most {MAX_TOKENS} tokens"
        ));
    }
    let mut p = P { tokens, pos: 0 };
    let node = p.binary(0)?;
    match p.tokens.get(p.pos) {
        None => Ok(node),
        Some(t) => Err(format!("expected end of expression, found {}", show(t))),
    }
}

fn show(t: &Tk) -> String {
    match t {
        Tk::Int(n) => format!("`{n}`"),
        Tk::Char(c) => format!("`{c:?}`"),
        Tk::Str(s) => format!("`{s:?}`"),
        Tk::Ident(s) => format!("`{s}`"),
        Tk::Punct(p) => format!("`{p}`"),
    }
}

/// Binary operators by precedence, loosest first.
const LEVELS: [&[&str]; 5] = [
    &["||"],
    &["&&"],
    &["==", "!=", "<", "<=", ">", ">="],
    &["+", "-"],
    &["*", "/", "%"],
];

struct P {
    tokens: Vec<Tk>,
    pos: usize,
}

impl P {
    fn eat(&mut self, punct: &str) -> bool {
        if matches!(self.tokens.get(self.pos), Some(Tk::Punct(p)) if *p == punct) {
            self.pos += 1;
            return true;
        }
        false
    }

    fn binary(&mut self, level: usize) -> Result<Node, String> {
        if level == LEVELS.len() {
            return self.unary();
        }
        let mut lhs = self.binary(level + 1)?;
        while let Some(Tk::Punct(op)) = self.tokens.get(self.pos).cloned() {
            if !LEVELS[level].contains(&op) {
                break;
            }
            self.pos += 1;
            let rhs = self.binary(level + 1)?;
            lhs = Node::Binary(Box::new(lhs), op, Box::new(rhs));
        }
        Ok(lhs)
    }

    fn unary(&mut self) -> Result<Node, String> {
        if self.eat("-") {
            return Ok(Node::Neg(Box::new(self.unary()?)));
        }
        if self.eat("!") {
            return Ok(Node::Not(Box::new(self.unary()?)));
        }
        // A reference or a dereference reads the same value.
        if self.eat("&") || self.eat("*") {
            return self.unary();
        }
        self.postfix()
    }

    fn postfix(&mut self) -> Result<Node, String> {
        let mut node = self.primary()?;
        loop {
            if self.eat(".") {
                let name = match self.tokens.get(self.pos).cloned() {
                    Some(Tk::Ident(name)) => name,
                    Some(Tk::Int(n)) => n.to_string(),
                    other => {
                        let found = other.map_or("end of expression".into(), |t| show(&t));
                        return Err(format!("expected a field name, found {found}"));
                    }
                };
                self.pos += 1;
                node = if self.eat("(") {
                    if !self.eat(")") {
                        return Err("methods with arguments cannot be evaluated".into());
                    }
                    Node::Method(Box::new(node), name)
                } else {
                    Node::Field(Box::new(node), name)
                };
            } else if self.eat("[") {
                let at = self.binary(0)?;
                if !self.eat("]") {
                    return Err("expected `]`".into());
                }
                node = Node::Index(Box::new(node), Box::new(at));
            } else {
                return Ok(node);
            }
        }
    }

    fn primary(&mut self) -> Result<Node, String> {
        let token = self.tokens.get(self.pos).cloned();
        self.pos += 1;
        match token {
            Some(Tk::Int(n)) => Ok(Node::Int(n)),
            Some(Tk::Char(c)) => Ok(Node::Char(c)),
            Some(Tk::Str(s)) => Ok(Node::Str(s)),
            Some(Tk::Ident(name)) if name == "true" || name == "false" => {
                Ok(Node::Bool(name == "true"))
            }
            Some(Tk::Ident(name)) => Ok(Node::Name(name)),
            Some(Tk::Punct("(")) => {
                let inner = self.binary(0)?;
                if !self.eat(")") {
                    return Err("expected `)`".into());
                }
                Ok(inner)
            }
            Some(t) => Err(format!("expected an expression, found {}", show(&t))),
            None => Err("expected an expression, found end of expression".into()),
        }
    }
}
