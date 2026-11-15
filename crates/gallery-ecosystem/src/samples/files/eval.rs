use crate::lexer::Token;

/// Evaluates a token stream with the usual precedence.
pub fn evaluate(tokens: &[Token]) -> Result<f64, String> {
    let mut parser = Parser { tokens, at: 0 };
    let value = parser.expr(0)?;
    match parser.tokens.get(parser.at) {
        None => Ok(value),
        Some(token) => Err(format!("unexpected `{token}`")),
    }
}

struct Parser<'a> {
    tokens: &'a [Token],
    at: usize,
}

impl Parser<'_> {
    fn expr(&mut self, min: u8) -> Result<f64, String> {
        let mut left = self.atom()?;
        while let Some(Token::Op(op)) = self.tokens.get(self.at) {
            let (prec, right_assoc) = match op {
                '+' | '-' => (1, false),
                '*' | '/' => (2, false),
                '^' => (3, true),
                _ => unreachable!(),
            };
            if prec < min {
                break;
            }
            let op = *op;
            self.at += 1;
            let right = self.expr(if right_assoc { prec } else { prec + 1 })?;
            left = match op {
                '+' => left + right,
                '-' => left - right,
                '*' => left * right,
                '/' => left / right,
                _ => left.powf(right),
            };
        }
        Ok(left)
    }

    fn atom(&mut self) -> Result<f64, String> {
        let token = self.tokens.get(self.at).ok_or("unexpected end")?;
        self.at += 1;
        match token {
            Token::Number(n) => Ok(*n),
            Token::Ident(name) if name == "pi" => Ok(std::f64::consts::PI),
            Token::LParen => {
                let value = self.expr(0)?;
                self.at += 1;
                Ok(value)
            }
            other => Err(format!("unexpected `{other}`")),
        }
    }
}
