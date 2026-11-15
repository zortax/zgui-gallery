use super::format::{number, plain, scientific, words};
use super::units::convert;

/// A worked-out answer to what was typed: the question and the answer, each with a caption,
/// and a few other ways of writing the answer for the preview.
#[derive(Clone, Debug, PartialEq)]
pub struct Answer {
    pub input: String,
    pub input_caption: String,
    pub output: String,
    pub output_caption: String,
    /// What Copy puts on the clipboard.
    pub value: String,
    pub also: Vec<(&'static str, String)>,
}

/// What the calculator makes of a search: an answer, or why there is none for something that
/// is plainly a calculation, such as `1/0` or `5 km in mils`.
pub type Worked = Result<Answer, String>;

/// Works out `12*7+3` or `5 km in miles`. Anything else, including a lone number or a sum
/// that is still being typed, is not a calculation.
pub fn evaluate(query: &str) -> Option<Worked> {
    let query = query.trim();
    if !query.chars().any(|c| c.is_ascii_digit()) {
        return None;
    }
    convert(query).or_else(|| arithmetic(query))
}

fn arithmetic(query: &str) -> Option<Worked> {
    let tokens = tokenize(query)?;
    // A sign alone does not make a sum: `-5` is a number.
    let binary = tokens
        .windows(2)
        .any(|w| matches!(w, [Token::Num(_) | Token::Close, Token::Op(_)]));
    if !binary {
        return None;
    }
    let mut parser = Parser {
        tokens: &tokens,
        at: 0,
        problem: None,
    };
    let value = parser.sum()?;
    if parser.at != tokens.len() {
        return None;
    }
    if let Some(problem) = parser.problem {
        return Some(Err(problem.to_owned()));
    }
    if value.is_nan() {
        return Some(Err("The answer is not a real number".to_owned()));
    }
    if !value.is_finite() {
        return Some(Err("The answer is too large to work out".to_owned()));
    }
    let mut also = Vec::new();
    if value.fract() == 0.0 && value.abs() < 1e12 {
        let (sign, whole) = (if value < 0.0 { "−" } else { "" }, value.abs() as u64);
        also.push(("Hexadecimal", format!("{sign}0x{whole:X}")));
        also.push(("Binary", format!("{sign}0b{whole:b}")));
    } else if value.abs() >= 1.0 && value.abs() < 1e15 {
        also.push(("Rounded", number(value.round())));
    }
    also.push(("Scientific", scientific(value)));
    Some(Ok(Answer {
        input: display(&tokens),
        input_caption: "Expression".to_owned(),
        output: number(value),
        output_caption: words(value).unwrap_or_else(|| "Answer".to_owned()),
        value: plain(value),
        also,
    }))
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Token {
    Num(f64),
    Op(char),
    Open,
    Close,
}

fn tokenize(text: &str) -> Option<Vec<Token>> {
    let mut out = Vec::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        match c {
            ' ' => {}
            '0'..='9' | '.' => {
                let start = i;
                while i + 1 < chars.len() && (chars[i + 1].is_ascii_digit() || chars[i + 1] == '.')
                {
                    i += 1;
                }
                let digits: String = chars[start..=i].iter().collect();
                out.push(Token::Num(digits.parse().ok()?));
            }
            '+' | '-' | '*' | '/' | '^' | '%' => out.push(Token::Op(c)),
            '×' | 'x' => out.push(Token::Op('*')),
            '÷' => out.push(Token::Op('/')),
            '(' => out.push(Token::Open),
            ')' => out.push(Token::Close),
            _ => return None,
        }
        i += 1;
    }
    Some(out)
}

/// The expression as the answer row shows it, with real operators and spaces.
fn display(tokens: &[Token]) -> String {
    let mut out = String::new();
    for (i, token) in tokens.iter().enumerate() {
        match token {
            Token::Num(n) => out.push_str(&number(*n)),
            Token::Op(op) => {
                let unary = i == 0 || matches!(tokens[i - 1], Token::Op(_) | Token::Open);
                let shown = match op {
                    '*' => '×',
                    '/' => '÷',
                    '-' => '−',
                    other => *other,
                };
                if unary {
                    out.push(shown);
                } else {
                    out.push(' ');
                    out.push(shown);
                    out.push(' ');
                }
            }
            Token::Open => out.push('('),
            Token::Close => out.push(')'),
        }
    }
    out
}

/// Recursive descent: sums of products of powers of signed atoms. A division by zero is
/// noted and parsing goes on, so a sum that is still being typed says nothing yet.
struct Parser<'a> {
    tokens: &'a [Token],
    at: usize,
    problem: Option<&'static str>,
}

impl Parser<'_> {
    fn peek(&self) -> Option<Token> {
        self.tokens.get(self.at).copied()
    }

    fn sum(&mut self) -> Option<f64> {
        let mut value = self.product()?;
        while let Some(Token::Op(op @ ('+' | '-'))) = self.peek() {
            self.at += 1;
            let rhs = self.product()?;
            value = if op == '+' { value + rhs } else { value - rhs };
        }
        Some(value)
    }

    fn product(&mut self) -> Option<f64> {
        let mut value = self.power()?;
        while let Some(Token::Op(op @ ('*' | '/' | '%'))) = self.peek() {
            self.at += 1;
            let rhs = self.power()?;
            if op != '*' && rhs == 0.0 {
                self.problem = Some("Can’t divide by zero");
            }
            value = match op {
                '*' => value * rhs,
                '/' => value / rhs,
                _ => value % rhs,
            };
        }
        Some(value)
    }

    fn power(&mut self) -> Option<f64> {
        let base = self.atom()?;
        if let Some(Token::Op('^')) = self.peek() {
            self.at += 1;
            return Some(base.powf(self.power()?));
        }
        Some(base)
    }

    fn atom(&mut self) -> Option<f64> {
        let token = self.peek()?;
        self.at += 1;
        match token {
            Token::Num(n) => Some(n),
            Token::Op('-') => Some(-self.power()?),
            Token::Op('+') => self.power(),
            Token::Open => {
                let value = self.sum()?;
                (self.peek() == Some(Token::Close)).then(|| self.at += 1)?;
                Some(value)
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn output(query: &str) -> String {
        evaluate(query).unwrap().unwrap().output
    }

    fn problem(query: &str) -> String {
        evaluate(query).unwrap().unwrap_err()
    }

    #[test]
    fn arithmetic_with_precedence() {
        assert_eq!(output("12*7+3"), "87");
        assert_eq!(evaluate("12*7+3").unwrap().unwrap().input, "12 × 7 + 3");
        assert_eq!(output("2^10"), "1,024");
        assert_eq!(output("(1+2)*-3"), "−9");
    }

    #[test]
    fn extremes() {
        assert_eq!(output("10^20*3"), "3e20");
        assert_eq!(output("1/300000"), "3.3333e−6");
        assert_eq!(problem("1/0"), "Can’t divide by zero");
        assert_eq!(problem("5%0+1"), "Can’t divide by zero");
        assert_eq!(problem("9^9^9"), "The answer is too large to work out");
        assert_eq!(problem("(0-8)^0.5"), "The answer is not a real number");
    }

    #[test]
    fn not_calculations() {
        assert!(evaluate("firefox").is_none());
        assert!(evaluate("42").is_none());
        assert!(evaluate("-5").is_none());
        assert!(evaluate("12*").is_none());
        assert!(evaluate("1/").is_none());
    }
}
