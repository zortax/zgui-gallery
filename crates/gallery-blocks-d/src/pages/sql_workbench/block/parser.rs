//! A recursive-descent parser for the statements the sandbox runs.

use super::ast::{Name, SqlError, Statement};
use super::canned;
use super::lexer::{Tok, Token, is_keyword, tokens};

const WRITES: &[&str] = &[
    "INSERT", "UPDATE", "DELETE", "CREATE", "DROP", "ALTER", "TRUNCATE",
];

pub fn parse(sql: &str) -> Result<Statement, SqlError> {
    if let Some(key) = canned::key(sql) {
        return Ok(Statement::Canned(key));
    }
    let toks = tokens(sql)
        .into_iter()
        .filter(|t| !matches!(t.kind, Tok::Space | Tok::Comment))
        .collect();
    let mut p = Parser { sql, toks, at: 0 };
    let statement = match p.keyword().as_deref() {
        Some("SELECT") => Statement::Select(p.select()?),
        Some("EXPLAIN") => {
            p.at += 1;
            p.eat("ANALYZE");
            p.expect("SELECT")?;
            p.at -= 1;
            Statement::Explain(p.select()?)
        }
        Some("SHOW") => {
            p.at += 1;
            let name = p.name()?;
            return Err(SqlError::new(
                format!("unrecognized configuration parameter \"{}\"", name.text),
                name.at,
            ));
        }
        Some(verb) if WRITES.contains(&verb) => return Ok(Statement::Write(verb.to_owned())),
        Some(verb @ ("BEGIN" | "COMMIT" | "ROLLBACK")) => {
            return Ok(Statement::Transaction(verb.to_owned()));
        }
        _ => return Err(p.unexpected()),
    };
    p.punct(";");
    match p.peek() {
        None => Ok(statement),
        Some(_) => Err(p.unexpected()),
    }
}

pub(super) struct Parser<'a> {
    pub(super) sql: &'a str,
    pub(super) toks: Vec<Token>,
    pub(super) at: usize,
}

impl Parser<'_> {
    pub(super) fn peek(&self) -> Option<&Token> {
        self.toks.get(self.at)
    }

    pub(super) fn text(&self) -> &str {
        self.peek().map_or("", |t| &self.sql[t.range.clone()])
    }

    /// The current token as an upper-case keyword, if it is a word.
    pub(super) fn keyword(&self) -> Option<String> {
        self.peek()
            .filter(|t| t.kind == Tok::Word)
            .map(|_| self.text().to_ascii_uppercase())
    }

    pub(super) fn eat(&mut self, keyword: &str) -> bool {
        let yes = self.keyword().as_deref() == Some(keyword);
        self.at += usize::from(yes);
        yes
    }

    pub(super) fn expect(&mut self, keyword: &str) -> Result<(), SqlError> {
        if self.eat(keyword) {
            Ok(())
        } else {
            Err(self.unexpected())
        }
    }

    pub(super) fn punct(&mut self, p: &str) -> bool {
        let yes = matches!(self.peek(), Some(t) if t.kind == Tok::Punct) && self.text() == p;
        self.at += usize::from(yes);
        yes
    }

    /// `syntax error at or near "…"`, or at the end of the input.
    pub(super) fn unexpected(&self) -> SqlError {
        match self.peek() {
            None => SqlError::new(
                "syntax error at end of input",
                self.sql.len()..self.sql.len(),
            ),
            Some(t) if t.kind == Tok::Unterminated => {
                let what = if self.text().starts_with('"') {
                    "identifier"
                } else {
                    "string"
                };
                SqlError::new(
                    format!("unterminated quoted {what} at or near \"{}\"", self.text()),
                    t.range.clone(),
                )
            }
            Some(t) => {
                let error = SqlError::new(
                    format!("syntax error at or near \"{}\"", self.text()),
                    t.range.clone(),
                );
                match self.keyword().as_deref() {
                    Some(
                        "JOIN" | "LEFT" | "INNER" | "RIGHT" | "FULL" | "UNION" | "HAVING" | "OR"
                        | "OFFSET" | "IN" | "BETWEEN",
                    ) => error.hint(
                        "This sandbox connection runs single-table SELECTs with AND-ed conditions.",
                    ),
                    _ => error,
                }
            }
        }
    }

    /// A name: an identifier that is not a keyword, or a quoted one.
    pub(super) fn name(&mut self) -> Result<Name, SqlError> {
        let Some(t) = self.peek().cloned() else {
            return Err(self.unexpected());
        };
        let raw = &self.sql[t.range.clone()];
        let text = match t.kind {
            Tok::Word if !is_keyword(raw) => raw.to_lowercase(),
            Tok::Quoted => raw[1..raw.len() - 1].replace("\"\"", "\""),
            _ => return Err(self.unexpected()),
        };
        self.at += 1;
        Ok(Name { text, at: t.range })
    }

    /// `name` or `qualifier.name`, keeping the last part.
    pub(super) fn column(&mut self) -> Result<Name, SqlError> {
        let mut name = self.name()?;
        while self.punct(".") {
            name = self.name()?;
        }
        Ok(name)
    }

    pub(super) fn alias(&mut self) -> Result<Option<String>, SqlError> {
        if self.eat("AS") {
            return self.name().map(|n| Some(n.text));
        }
        match self.peek() {
            Some(t) if t.kind == Tok::Word && !is_keyword(self.text()) => {
                self.name().map(|n| Some(n.text))
            }
            _ => Ok(None),
        }
    }
}
