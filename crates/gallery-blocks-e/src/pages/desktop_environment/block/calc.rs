//! The calculator's arithmetic: a value being typed, a stored value and an operator, as on a
//! pocket calculator.

/// An operator waiting for its second operand.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Op {
    Add,
    Subtract,
    Multiply,
    Divide,
}

impl Op {
    pub fn symbol(self) -> &'static str {
        match self {
            Op::Add => "+",
            Op::Subtract => "−",
            Op::Multiply => "×",
            Op::Divide => "÷",
        }
    }

    fn apply(self, a: f64, b: f64) -> f64 {
        match self {
            Op::Add => a + b,
            Op::Subtract => a - b,
            Op::Multiply => a * b,
            Op::Divide => a / b,
        }
    }
}

/// A key on the keypad.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Press {
    Digit(u8),
    Point,
    Op(Op),
    Equals,
    Clear,
    Negate,
    Percent,
}

/// The calculator's whole state.
#[derive(Clone, Debug, PartialEq)]
pub struct Calc {
    /// What the display shows.
    pub entry: String,
    /// The line above it: the sum so far.
    pub tape: String,
    stored: Option<(f64, Op)>,
    /// Whether the next digit starts a new number.
    fresh: bool,
}

impl Default for Calc {
    fn default() -> Self {
        Self {
            entry: "0".to_owned(),
            tape: String::new(),
            stored: None,
            fresh: true,
        }
    }
}

impl Calc {
    pub fn press(&mut self, press: Press) {
        match press {
            Press::Digit(d) => {
                if self.fresh || self.entry == "0" {
                    self.entry = d.to_string();
                } else if self.entry.len() < 12 {
                    self.entry.push(char::from(b'0' + d));
                }
                self.fresh = false;
            }
            Press::Point => {
                if self.fresh {
                    self.entry = "0.".to_owned();
                } else if !self.entry.contains('.') {
                    self.entry.push('.');
                }
                self.fresh = false;
            }
            Press::Op(op) => {
                let value = self.settle();
                self.tape = format!("{} {}", show(value), op.symbol());
                self.stored = Some((value, op));
            }
            Press::Equals => {
                if let Some((a, op)) = self.stored {
                    let b = self.value();
                    self.tape = format!("{} {} {} =", show(a), op.symbol(), show(b));
                    self.entry = show(op.apply(a, b));
                    self.stored = None;
                    self.fresh = true;
                }
            }
            Press::Clear => *self = Self::default(),
            Press::Negate => self.entry = show(-self.value()),
            Press::Percent => {
                self.entry = show(self.value() / 100.0);
                self.fresh = true;
            }
        }
    }

    fn value(&self) -> f64 {
        self.entry.parse().unwrap_or(0.0)
    }

    /// Carries out a waiting operator, so `2 + 3 ×` shows 5 before the next number.
    fn settle(&mut self) -> f64 {
        let value = match self.stored {
            Some((a, op)) if !self.fresh => op.apply(a, self.value()),
            Some((a, _)) => a,
            None => self.value(),
        };
        self.entry = show(value);
        self.fresh = true;
        value
    }
}

/// A number as the display writes it: no trailing zeros, at most ten decimals.
fn show(value: f64) -> String {
    if !value.is_finite() {
        return "Error".to_owned();
    }
    let text = format!("{value:.10}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" {
        "0".to_owned()
    } else {
        text.to_owned()
    }
}
