//! The clauses of a `SELECT`: the select list, `FROM`, `WHERE`, `GROUP BY`, `ORDER BY`, `LIMIT`.

use std::ops::Range;

use super::ast::{Cond, Item, Literal, Op, Order, Select, SqlError};
use super::lexer::Tok;
use super::parser::Parser;

impl Parser<'_> {
    pub(super) fn select(&mut self) -> Result<Select, SqlError> {
        self.expect("SELECT")?;
        let mut items = Vec::new();
        loop {
            let start = self.peek().map_or(0, |t| t.range.start);
            if self.punct("*") {
                items.push(Item::Star);
            } else if self.text().eq_ignore_ascii_case("count") {
                self.at += 1;
                let ok = self.punct("(") && self.punct("*") && self.punct(")");
                if !ok {
                    return Err(self.unexpected());
                }
                let end = self.toks[self.at - 1].range.end;
                items.push(Item::Count(start..end, self.alias()?));
            } else {
                let column = self.column()?;
                items.push(Item::Column(column, self.alias()?));
            }
            if !self.punct(",") {
                break;
            }
        }
        self.expect("FROM")?;
        let mut schema = None;
        let mut table = self.name()?;
        if self.punct(".") {
            schema = Some(table);
            table = self.name()?;
        }
        self.alias()?;
        let filter = if self.eat("WHERE") {
            self.conditions()?
        } else {
            Vec::new()
        };
        let mut group = Vec::new();
        if self.eat("GROUP") {
            self.expect("BY")?;
            loop {
                group.push(self.column()?);
                if !self.punct(",") {
                    break;
                }
            }
        }
        let mut order = Vec::new();
        if self.eat("ORDER") {
            self.expect("BY")?;
            loop {
                let key = self.column()?;
                let desc = self.eat("DESC");
                if !desc {
                    self.eat("ASC");
                }
                if self.eat("NULLS") && !(self.eat("FIRST") || self.eat("LAST")) {
                    return Err(self.unexpected());
                }
                order.push(Order { key, desc });
                if !self.punct(",") {
                    break;
                }
            }
        }
        let limit = if self.eat("LIMIT") {
            self.limit()?
        } else {
            None
        };
        Ok(Select {
            items,
            schema,
            table,
            filter,
            group,
            order,
            limit,
        })
    }

    fn limit(&mut self) -> Result<Option<usize>, SqlError> {
        if self.eat("ALL") {
            return Ok(None);
        }
        match self.peek() {
            Some(t) if t.kind == Tok::Number => {
                let n = self
                    .text()
                    .parse::<usize>()
                    .map_err(|_| self.unexpected())?;
                self.at += 1;
                Ok(Some(n))
            }
            _ => Err(self.unexpected()),
        }
    }

    fn conditions(&mut self) -> Result<Vec<Cond>, SqlError> {
        let mut out = vec![self.condition()?];
        while self.eat("AND") {
            out.push(self.condition()?);
        }
        Ok(out)
    }

    fn condition(&mut self) -> Result<Cond, SqlError> {
        let negated = self.eat("NOT");
        let column = self.column()?;
        let here = self
            .peek()
            .map_or(self.sql.len()..self.sql.len(), |t| t.range.clone());
        let bare = |value: bool| Cond {
            column: column.clone(),
            op: Op::Eq,
            value: Literal::Bool(value),
            value_at: column.at.clone(),
        };
        if negated {
            return Ok(bare(false));
        }
        let op = match (self.peek().map(|t| t.kind), self.keyword().as_deref()) {
            (Some(Tok::Op), _) => match self.text() {
                "=" => Op::Eq,
                "<>" | "!=" => Op::Ne,
                "<" => Op::Lt,
                "<=" => Op::Le,
                ">" => Op::Gt,
                ">=" => Op::Ge,
                _ => return Err(self.unexpected()),
            },
            (_, Some("LIKE")) => Op::Like,
            (_, Some("ILIKE")) => Op::ILike,
            (_, Some("IS")) => {
                self.at += 1;
                let not = self.eat("NOT");
                if self.eat("NULL") {
                    let op = if not { Op::IsNotNull } else { Op::IsNull };
                    return Ok(Cond {
                        column,
                        op,
                        value: Literal::None,
                        value_at: here,
                    });
                }
                let truth = if self.eat("TRUE") {
                    true
                } else if self.eat("FALSE") {
                    false
                } else {
                    return Err(self.unexpected());
                };
                return Ok(bare(truth != not));
            }
            _ => return Ok(bare(true)),
        };
        self.at += 1;
        let (value, value_at) = self.literal()?;
        Ok(Cond {
            column,
            op,
            value,
            value_at,
        })
    }

    fn literal(&mut self) -> Result<(Literal, Range<usize>), SqlError> {
        let Some(t) = self.peek().cloned() else {
            return Err(self.unexpected());
        };
        let negative = t.kind == Tok::Op && self.text() == "-";
        if negative {
            self.at += 1;
        }
        let Some(t2) = self.peek().cloned() else {
            return Err(self.unexpected());
        };
        let raw = &self.sql[t2.range.clone()];
        let value = match (t2.kind, raw.to_ascii_uppercase().as_str()) {
            (Tok::Number, _) => raw
                .parse::<f64>()
                .map(|n| Literal::Number(if negative { -n } else { n })),
            (Tok::String, _) if !negative => {
                Ok(Literal::Text(raw[1..raw.len() - 1].replace("''", "'")))
            }
            (Tok::Word, "TRUE") if !negative => Ok(Literal::Bool(true)),
            (Tok::Word, "FALSE") if !negative => Ok(Literal::Bool(false)),
            _ => return Err(self.unexpected()),
        };
        let value = value.map_err(|_| self.unexpected())?;
        self.at += 1;
        Ok((value, t.range.start..t2.range.end))
    }
}
