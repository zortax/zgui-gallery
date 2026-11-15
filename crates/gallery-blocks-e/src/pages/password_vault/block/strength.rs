//! How hard a password is to guess, in bits of entropy, and the five words that say it.

/// A strength band. The meter lights one segment per band.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Strength {
    Weak,
    Fair,
    Good,
    Strong,
    VeryStrong,
}

impl Strength {
    pub const ALL: [Self; 5] = [
        Self::Weak,
        Self::Fair,
        Self::Good,
        Self::Strong,
        Self::VeryStrong,
    ];

    pub fn of(bits: f64) -> Self {
        match bits {
            b if b < 40.0 => Self::Weak,
            b if b < 60.0 => Self::Fair,
            b if b < 80.0 => Self::Good,
            b if b < 100.0 => Self::Strong,
            _ => Self::VeryStrong,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Weak => "Weak",
            Self::Fair => "Fair",
            Self::Good => "Good",
            Self::Strong => "Strong",
            Self::VeryStrong => "Very strong",
        }
    }

    /// What CSS selects on.
    pub fn key(self) -> &'static str {
        match self {
            Self::Weak => "weak",
            Self::Fair => "fair",
            Self::Good => "good",
            Self::Strong => "strong",
            Self::VeryStrong => "very-strong",
        }
    }

    /// How many of the meter's five segments are lit.
    pub fn level(self) -> usize {
        self as usize + 1
    }
}

/// Bits a word is worth to a guesser who tries the thousand-odd most common words first.
const WORD_BITS: f64 = 10.0;

/// An estimate of a password's entropy, in bits.
///
/// Something built from words ("Sommer2019!", "ramen-otter-violet") is scored as the words a
/// guesser would try, plus its digits and symbols; anything else as random characters drawn
/// from the classes it uses. Real vaults use a fuller model (zxcvbn), but the shape is the same.
pub fn estimate(password: &str) -> f64 {
    if password.is_empty() {
        return 0.0;
    }
    words(password).unwrap_or_else(|| password.chars().count() as f64 * pool(password).log2())
}

fn pool(password: &str) -> f64 {
    let has = |test: fn(&char) -> bool| password.chars().any(|c| test(&c));
    let mut size = 0.0;
    if has(char::is_ascii_lowercase) {
        size += 26.0;
    }
    if has(char::is_ascii_uppercase) {
        size += 26.0;
    }
    if has(char::is_ascii_digit) {
        size += 10.0;
    }
    if has(|c| !c.is_ascii_alphanumeric()) {
        size += 13.0;
    }
    f64::max(size, 2.0)
}

/// The word-based score, when every run of letters reads as a word.
fn words(password: &str) -> Option<f64> {
    let runs: Vec<&str> = password
        .split(|c: char| !c.is_ascii_alphabetic())
        .filter(|run| !run.is_empty())
        .collect();
    let wordlike = |run: &&str| {
        let rest = &run[1..];
        run.len() >= 3
            && rest.chars().all(|c| c.is_ascii_lowercase())
            && run
                .chars()
                .any(|c| "aeiouy".contains(c.to_ascii_lowercase()))
    };
    if runs.is_empty() || !runs.iter().all(wordlike) {
        return None;
    }
    let capitals = runs
        .iter()
        .filter(|run| run.starts_with(|c: char| c.is_ascii_uppercase()))
        .count();
    let digits = password.chars().filter(char::is_ascii_digit).count();
    let symbols = password
        .chars()
        .filter(|c| !c.is_ascii_alphanumeric())
        .count();
    // Separators between words are nearly free to guess; anything beyond them costs more.
    let extra_symbols = symbols.saturating_sub(runs.len() - 1);
    Some(
        runs.len() as f64 * WORD_BITS
            + if capitals > 0 { 1.0 } else { 0.0 }
            + digits as f64 * 10f64.log2()
            + extra_symbols as f64 * 4.0
            + 1.0,
    )
}
