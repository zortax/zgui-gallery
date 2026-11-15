use zgui::prelude::*;

use super::data::WORDS;

const LOWER: &str = "abcdefghijklmnopqrstuvwxyz";
const UPPER: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const DIGITS: &str = "0123456789";
const SYMBOLS: &str = "!@#$%^&*-_+=?";

/// What the generator makes: random characters, or words a person can type and remember.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Mode {
    Random,
    Memorable,
}

impl Mode {
    pub fn key(self) -> &'static str {
        match self {
            Self::Random => "random",
            Self::Memorable => "memorable",
        }
    }
}

/// The settings a password is generated from.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Recipe {
    pub mode: Mode,
    pub length: usize,
    pub upper: bool,
    pub digits: bool,
    pub symbols: bool,
    pub words: usize,
    pub capitalise: bool,
    pub number: bool,
    pub hyphens: bool,
}

impl Recipe {
    /// The exact entropy of what this recipe makes, in bits: what an attacker who knows the
    /// recipe still has to guess.
    pub fn bits(&self) -> f64 {
        match self.mode {
            Mode::Random => self.length as f64 * (self.alphabet().len() as f64).log2(),
            Mode::Memorable => {
                let words = self.words as f64 * (word_list().count() as f64).log2();
                // A digit, and which word it follows.
                let number = if self.number {
                    10f64.log2() + (self.words as f64).log2()
                } else {
                    0.0
                };
                words + number
            }
        }
    }

    fn alphabet(&self) -> String {
        let mut set = LOWER.to_owned();
        for (on, class) in [
            (self.upper, UPPER),
            (self.digits, DIGITS),
            (self.symbols, SYMBOLS),
        ] {
            if on {
                set.push_str(class);
            }
        }
        set
    }

    /// Makes one password. A random one has at least one character of every class it asks for.
    pub fn make(&self, rng: &mut Rng) -> String {
        match self.mode {
            Mode::Random => {
                let alphabet: Vec<char> = self.alphabet().chars().collect();
                let wanted = [
                    (self.upper, UPPER),
                    (self.digits, DIGITS),
                    (self.symbols, SYMBOLS),
                ];
                loop {
                    let password: String = (0..self.length)
                        .map(|_| alphabet[rng.below(alphabet.len())])
                        .collect();
                    let complete = wanted
                        .iter()
                        .all(|(on, class)| !on || password.chars().any(|c| class.contains(c)));
                    if complete {
                        return password;
                    }
                }
            }
            Mode::Memorable => {
                let list: Vec<&str> = word_list().collect();
                let after = rng.below(self.words);
                let mut words: Vec<String> = (0..self.words)
                    .map(|_| {
                        let word = list[rng.below(list.len())];
                        if self.capitalise {
                            word[..1].to_ascii_uppercase() + &word[1..]
                        } else {
                            word.to_owned()
                        }
                    })
                    .collect();
                if self.number {
                    words[after].push_str(&rng.below(10).to_string());
                }
                words.join(if self.hyphens { "-" } else { " " })
            }
        }
    }
}

fn word_list() -> impl Iterator<Item = &'static str> {
    WORDS.split_whitespace()
}

/// A small xorshift generator, seeded once.
///
/// A real vault draws every password from the operating system's secure random source
/// (`getrandom`); this one keeps the demo free of dependencies and its first password stable.
#[derive(Copy, Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed | 1)
    }

    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    /// A number in `0..n`.
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

/// The generator's state. The preview has two layers that share one place: a new password is
/// written into the hidden one and the two swap, so regenerating cross-fades instead of
/// replacing the text in place.
#[derive(Copy, Clone)]
pub struct Generator {
    pub recipe: RwSignal<Recipe, LocalStorage>,
    pub layers: RwSignal<[String; 2], LocalStorage>,
    /// Which layer is showing.
    pub front: RwSignal<usize, LocalStorage>,
    rng: StoredValue<Rng>,
}

impl Generator {
    pub fn new() -> Self {
        let recipe = Recipe {
            mode: Mode::Random,
            length: 20,
            upper: true,
            digits: true,
            symbols: true,
            words: 6,
            capitalise: true,
            number: true,
            hyphens: true,
        };
        let mut rng = Rng::new(0x9e37_79b9_7f4a_7c15);
        let first = recipe.make(&mut rng);
        Self {
            recipe: RwSignal::new_local(recipe),
            layers: RwSignal::new_local([first, String::new()]),
            front: RwSignal::new_local(0),
            rng: StoredValue::new(rng),
        }
    }

    /// The password showing now.
    pub fn current(self) -> String {
        let front = self.front.get_untracked();
        self.layers.with_untracked(|layers| layers[front].clone())
    }

    /// Makes a new password in the hidden layer and brings it to the front.
    pub fn regenerate(self) {
        let recipe = self.recipe.get_untracked();
        let mut rng = self.rng.get_value();
        let password = recipe.make(&mut rng);
        self.rng.set_value(rng);
        let back = 1 - self.front.get_untracked();
        self.layers.update(|layers| layers[back] = password);
        self.front.set(back);
    }

    /// Changes the recipe, and makes a password from the new one.
    pub fn adjust(self, change: impl FnOnce(&mut Recipe)) {
        let before = self.recipe.get_untracked();
        let mut recipe = before;
        change(&mut recipe);
        if recipe != before {
            self.recipe.set(recipe);
            self.regenerate();
        }
    }
}
