//! Formulas: `=SUM(B6:B8)*(1+Assumptions!$B$4)`, read into a tree.
//!
//! The tokenizer keeps where each token came from, so the fill handle can rewrite the references
//! in a formula and leave every other character as the person typed it.

use core::ops::Range;

use super::addr::{Addr, COLS, ROWS, col_index};
use super::value::Error;

/// A reference to one cell, maybe on another sheet. `$` pins a column or row when the formula is
/// filled or copied elsewhere.
#[derive(Clone, PartialEq, Debug)]
pub struct CellRef {
    pub sheet: Option<String>,
    /// Counted from zero, and possibly outside the sheet.
    pub col: i64,
    pub row: i64,
    pub fixed_col: bool,
    pub fixed_row: bool,
}

impl CellRef {
    /// The cell, when it is on the sheet.
    pub fn addr(&self) -> Option<Addr> {
        let on_sheet =
            (0..i64::from(COLS)).contains(&self.col) && (0..i64::from(ROWS)).contains(&self.row);
        on_sheet.then(|| Addr::new(self.col as u16, self.row as u32))
    }

    /// How the reference reads after moving the formula `dc` columns and `dr` rows.
    fn shifted(&self, dc: i32, dr: i32) -> String {
        let col = if self.fixed_col {
            self.col
        } else {
            self.col + i64::from(dc)
        };
        let row = if self.fixed_row {
            self.row
        } else {
            self.row + i64::from(dr)
        };
        let moved = CellRef {
            col,
            row,
            ..self.clone()
        };
        if moved.addr().is_none() {
            return Error::Ref.code().to_owned();
        }
        let sheet = self
            .sheet
            .as_ref()
            .map_or_else(String::new, |s| format!("{s}!"));
        format!(
            "{sheet}{}{}{}{}",
            if self.fixed_col { "$" } else { "" },
            char::from(b'A' + col as u8),
            if self.fixed_row { "$" } else { "" },
            row + 1
        )
    }
}

#[derive(Clone, PartialEq, Debug)]
enum Token {
    Number(f64),
    Text(String),
    Cell(CellRef),
    Name(String),
    Error(Error),
    Op(char),
    Open,
    Close,
    Comma,
    Colon,
}

/// A formula, read.
#[derive(Clone, PartialEq, Debug)]
pub enum Expr {
    Number(f64),
    Text(String),
    Cell(CellRef),
    Range(CellRef, CellRef),
    Negate(Box<Expr>),
    Binary(char, Box<Expr>, Box<Expr>),
    Call(String, Vec<Expr>),
    Error(Error),
}

/// Reads the text after the `=`.
pub fn parse(source: &str) -> Result<Expr, Error> {
    let tokens: Vec<Token> = tokenize(source)?.into_iter().map(|(t, _)| t).collect();
    let mut parser = Parser { tokens, at: 0 };
    let expr = parser.sum()?;
    if parser.at == parser.tokens.len() {
        Ok(expr)
    } else {
        Err(Error::Parse)
    }
}

/// The same formula moved `dc` columns and `dr` rows: relative references move with it, `$`
/// references stay, and a reference pushed off the sheet becomes `#REF!`.
pub fn shift(formula: &str, dc: i32, dr: i32) -> String {
    let Some(body) = formula.strip_prefix('=') else {
        return formula.to_owned();
    };
    let Ok(tokens) = tokenize(body) else {
        return formula.to_owned();
    };
    let mut out = String::from("=");
    let mut copied = 0;
    for (token, span) in tokens {
        if let Token::Cell(cell) = token {
            out.push_str(&body[copied..span.start]);
            out.push_str(&cell.shifted(dc, dr));
            copied = span.end;
        }
    }
    out.push_str(&body[copied..]);
    out
}

fn tokenize(source: &str) -> Result<Vec<(Token, Range<usize>)>, Error> {
    let bytes = source.as_bytes();
    let mut out = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        let start = at;
        let c = source[at..].chars().next().unwrap_or(' ');
        let token = match c {
            ' ' | '\t' => {
                at += 1;
                continue;
            }
            '0'..='9' | '.' => {
                while at < bytes.len() && (bytes[at].is_ascii_digit() || bytes[at] == b'.') {
                    at += 1;
                }
                let number = source[start..at].parse().map_err(|_| Error::Parse)?;
                Token::Number(number)
            }
            '"' => {
                let end = source[at + 1..].find('"').ok_or(Error::Parse)?;
                at += end + 2;
                Token::Text(source[start + 1..at - 1].to_owned())
            }
            '#' => {
                let code = ["#REF!", "#DIV/0!", "#VALUE!", "#NAME?", "#ERROR!"]
                    .into_iter()
                    .find(|code| source[at..].to_ascii_uppercase().starts_with(code))
                    .ok_or(Error::Parse)?;
                at += code.len();
                Token::Error(Error::from_code(code))
            }
            '+' | '-' | '*' | '/' | '^' | '%' | '×' | '÷' | '−' => {
                at += c.len_utf8();
                Token::Op(match c {
                    '×' => '*',
                    '÷' => '/',
                    '−' => '-',
                    other => other,
                })
            }
            '(' | ')' | ',' | ':' => {
                at += 1;
                match c {
                    '(' => Token::Open,
                    ')' => Token::Close,
                    ',' => Token::Comma,
                    _ => Token::Colon,
                }
            }
            '\'' => {
                // A quoted sheet name: 'Q3 plan'!B4.
                let end = source[at + 1..].find('\'').ok_or(Error::Parse)?;
                let sheet = source[at + 1..at + 1 + end].to_owned();
                at += end + 2;
                if bytes.get(at) != Some(&b'!') {
                    return Err(Error::Parse);
                }
                at += 1;
                let word = word_at(source, &mut at);
                Token::Cell(cell_ref(Some(sheet), word).ok_or(Error::Parse)?)
            }
            c if c.is_ascii_alphabetic() || c == '$' => {
                let word = word_at(source, &mut at);
                if bytes.get(at) == Some(&b'!') {
                    at += 1;
                    let cell = word_at(source, &mut at);
                    Token::Cell(cell_ref(Some(word.to_owned()), cell).ok_or(Error::Parse)?)
                } else if let Some(cell) = cell_ref(None, word) {
                    Token::Cell(cell)
                } else {
                    Token::Name(word.to_ascii_uppercase())
                }
            }
            _ => return Err(Error::Parse),
        };
        out.push((token, start..at));
    }
    Ok(out)
}

/// A run of letters, digits, `$`, `_` and `.` starting at `at`, which it moves past.
fn word_at<'a>(source: &'a str, at: &mut usize) -> &'a str {
    let start = *at;
    let bytes = source.as_bytes();
    while *at < bytes.len() && (bytes[*at].is_ascii_alphanumeric() || b"$_.".contains(&bytes[*at]))
    {
        *at += 1;
    }
    &source[start..*at]
}

/// `B4`, `$B4`, `B$4` or `$B$4`. A reference past the sheet still reads, so that it can evaluate
/// to `#REF!` rather than to a name nobody defined.
fn cell_ref(sheet: Option<String>, word: &str) -> Option<CellRef> {
    let (fixed_col, rest) = word.strip_prefix('$').map_or((false, word), |r| (true, r));
    let letters = rest.bytes().take_while(u8::is_ascii_alphabetic).count();
    let (col, rest) = rest.split_at(letters);
    let (fixed_row, digits) = rest.strip_prefix('$').map_or((false, rest), |r| (true, r));
    if col.is_empty()
        || col.len() > 3
        || digits.is_empty()
        || !digits.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let col = col_index(col).map_or(i64::from(COLS), i64::from);
    let row = digits.parse::<i64>().ok()? - 1;
    Some(CellRef {
        sheet,
        col,
        row,
        fixed_col,
        fixed_row,
    })
}

/// A recursive-descent parser: sums of products of powers of unary terms.
struct Parser {
    tokens: Vec<Token>,
    at: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.at)
    }

    fn next(&mut self) -> Option<Token> {
        let token = self.tokens.get(self.at).cloned();
        self.at += 1;
        token
    }

    fn eat_op(&mut self, ops: &[char]) -> Option<char> {
        match self.peek() {
            Some(Token::Op(op)) if ops.contains(op) => {
                let op = *op;
                self.at += 1;
                Some(op)
            }
            _ => None,
        }
    }

    fn sum(&mut self) -> Result<Expr, Error> {
        let mut left = self.product()?;
        while let Some(op) = self.eat_op(&['+', '-']) {
            left = Expr::Binary(op, Box::new(left), Box::new(self.product()?));
        }
        Ok(left)
    }

    fn product(&mut self) -> Result<Expr, Error> {
        let mut left = self.power()?;
        while let Some(op) = self.eat_op(&['*', '/']) {
            left = Expr::Binary(op, Box::new(left), Box::new(self.power()?));
        }
        Ok(left)
    }

    fn power(&mut self) -> Result<Expr, Error> {
        let mut left = self.unary()?;
        while self.eat_op(&['^']).is_some() {
            left = Expr::Binary('^', Box::new(left), Box::new(self.unary()?));
        }
        Ok(left)
    }

    fn unary(&mut self) -> Result<Expr, Error> {
        match self.eat_op(&['-', '+']) {
            Some('-') => Ok(Expr::Negate(Box::new(self.unary()?))),
            Some(_) => self.unary(),
            None => self.percent(),
        }
    }

    /// `12%` is twelve hundredths.
    fn percent(&mut self) -> Result<Expr, Error> {
        let mut term = self.primary()?;
        while self.eat_op(&['%']).is_some() {
            term = Expr::Binary('/', Box::new(term), Box::new(Expr::Number(100.0)));
        }
        Ok(term)
    }

    fn primary(&mut self) -> Result<Expr, Error> {
        match self.next().ok_or(Error::Parse)? {
            Token::Number(n) => Ok(Expr::Number(n)),
            Token::Text(t) => Ok(Expr::Text(t)),
            Token::Error(e) => Ok(Expr::Error(e)),
            Token::Cell(from) => {
                if self.peek() == Some(&Token::Colon) {
                    self.at += 1;
                    match self.next() {
                        Some(Token::Cell(to)) => Ok(Expr::Range(from, to)),
                        _ => Err(Error::Parse),
                    }
                } else {
                    Ok(Expr::Cell(from))
                }
            }
            Token::Name(name) => {
                if self.next() != Some(Token::Open) {
                    return Err(Error::Name);
                }
                let mut args = Vec::new();
                if self.peek() != Some(&Token::Close) {
                    loop {
                        args.push(self.sum()?);
                        if self.peek() == Some(&Token::Comma) {
                            self.at += 1;
                        } else {
                            break;
                        }
                    }
                }
                match self.next() {
                    Some(Token::Close) => Ok(Expr::Call(name, args)),
                    _ => Err(Error::Parse),
                }
            }
            Token::Open => {
                let inner = self.sum()?;
                match self.next() {
                    Some(Token::Close) => Ok(inner),
                    _ => Err(Error::Parse),
                }
            }
            Token::Op(_) | Token::Close | Token::Comma | Token::Colon => Err(Error::Parse),
        }
    }
}
