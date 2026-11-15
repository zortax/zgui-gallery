//! Reading the bytes at an offset as the inspector's types.

/// One row of the data inspector.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Reading {
    Binary,
    U8,
    I8,
    U16,
    I16,
    U32,
    I32,
    U64,
    I64,
    F32,
    F64,
    Utf8,
}

impl Reading {
    /// In the order the inspector's columns read, top to bottom: bytes, then words, then wide.
    pub const ALL: [Reading; 12] = [
        Reading::Binary,
        Reading::U8,
        Reading::I8,
        Reading::Utf8,
        Reading::U16,
        Reading::I16,
        Reading::U32,
        Reading::I32,
        Reading::U64,
        Reading::I64,
        Reading::F32,
        Reading::F64,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Reading::Binary => "Binary",
            Reading::U8 => "uint8",
            Reading::I8 => "int8",
            Reading::U16 => "uint16",
            Reading::I16 => "int16",
            Reading::U32 => "uint32",
            Reading::I32 => "int32",
            Reading::U64 => "uint64",
            Reading::I64 => "int64",
            Reading::F32 => "float32",
            Reading::F64 => "float64",
            Reading::Utf8 => "UTF-8",
        }
    }

    /// How many bytes the reading takes; UTF-8 takes what its lead byte says.
    pub fn width(self) -> usize {
        match self {
            Reading::Binary | Reading::U8 | Reading::I8 | Reading::Utf8 => 1,
            Reading::U16 | Reading::I16 => 2,
            Reading::U32 | Reading::I32 | Reading::F32 => 4,
            Reading::U64 | Reading::I64 | Reading::F64 => 8,
        }
    }

    /// The value at the start of `bytes`, or `None` when the file ends first.
    pub fn read(self, bytes: &[u8], little: bool) -> Option<String> {
        if self == Reading::Utf8 {
            return Some(utf8(bytes));
        }
        let raw = bytes.get(..self.width())?;
        let mut word = [0_u8; 8];
        if little {
            word[..raw.len()].copy_from_slice(raw);
        } else {
            for (slot, byte) in word.iter_mut().zip(raw.iter().rev()) {
                *slot = *byte;
            }
        }
        let n = u64::from_le_bytes(word);
        Some(match self {
            Reading::Binary => format!("{:04b} {:04b}", raw[0] >> 4, raw[0] & 0x0F),
            Reading::U8 => n.to_string(),
            Reading::I8 => (n as u8 as i8).to_string(),
            Reading::U16 => n.to_string(),
            Reading::I16 => (n as u16 as i16).to_string(),
            Reading::U32 => n.to_string(),
            Reading::I32 => (n as u32 as i32).to_string(),
            Reading::U64 => n.to_string(),
            Reading::I64 => (n as i64).to_string(),
            Reading::F32 => float(f64::from(f32::from_bits(n as u32))),
            Reading::F64 => float(f64::from_bits(n)),
            Reading::Utf8 => unreachable!(),
        })
    }
}

/// A float in a fixed shape: six significant decimals, or scientific notation outside the range
/// a person reads comfortably.
fn float(x: f64) -> String {
    if x.is_nan() {
        "NaN".to_owned()
    } else if x.is_infinite() {
        if x > 0.0 { "+∞" } else { "−∞" }.to_owned()
    } else if x == 0.0 {
        "0".to_owned()
    } else if (1e-4..1e9).contains(&x.abs()) {
        format!("{x:.6}")
    } else {
        format!("{x:.4e}")
    }
}

/// The character a UTF-8 sequence starting here encodes, or why there is none.
fn utf8(bytes: &[u8]) -> String {
    let Some(&lead) = bytes.first() else {
        return "—".to_owned();
    };
    let width = match lead {
        0x00..=0x7F => 1,
        0xC2..=0xDF => 2,
        0xE0..=0xEF => 3,
        0xF0..=0xF4 => 4,
        0x80..=0xBF => return "Continuation".to_owned(),
        _ => return "Invalid".to_owned(),
    };
    let Some(seq) = bytes.get(..width) else {
        return "Truncated".to_owned();
    };
    match std::str::from_utf8(seq).ok().and_then(|s| s.chars().next()) {
        Some(c) if c.is_control() => format!("U+{:04X} control", u32::from(c)),
        Some(c) => format!("“{c}” U+{:04X}", u32::from(c)),
        None => "Invalid".to_owned(),
    }
}

/// How a byte shows in the text column: itself when it is printable ASCII, a dot otherwise.
pub fn glyph(byte: u8) -> char {
    if (0x20..0x7F).contains(&byte) {
        char::from(byte)
    } else {
        '·'
    }
}

/// An offset as eight hex digits.
pub fn hex_offset(offset: usize) -> String {
    format!("{offset:08X}")
}

/// A count with thousands separators: `4,323`.
pub fn grouped(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// What the find field holds: hex pairs (`49 44 41 54`) or, failing that, text.
pub fn pattern(query: &str) -> Option<(Vec<u8>, bool)> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return None;
    }
    let digits: String = trimmed.chars().filter(|c| !c.is_whitespace()).collect();
    let hex = digits.len().is_multiple_of(2) && digits.chars().all(|c| c.is_ascii_hexdigit());
    if hex {
        let bytes = (0..digits.len())
            .step_by(2)
            .filter_map(|i| u8::from_str_radix(&digits[i..i + 2], 16).ok())
            .collect();
        Some((bytes, true))
    } else {
        Some((trimmed.as_bytes().to_vec(), false))
    }
}

/// Where the go-to field points: `0x1F0`, `1F0h`, `496`, or `+16` / `-0x10` from `from`.
pub fn target(text: &str, from: usize) -> Result<usize, &'static str> {
    let text = text.trim().replace('_', "");
    if text.is_empty() {
        return Err("Type an offset");
    }
    let (sign, rest) = match text.as_bytes()[0] {
        b'+' => (1, &text[1..]),
        b'-' => (-1, &text[1..]),
        _ => (0, text.as_str()),
    };
    let lower = rest.to_ascii_lowercase();
    let value = if let Some(hex) = lower.strip_prefix("0x") {
        usize::from_str_radix(hex, 16)
    } else if let Some(hex) = lower.strip_suffix('h') {
        usize::from_str_radix(hex, 16)
    } else {
        lower.parse::<usize>()
    }
    .map_err(|_| "Not a number")?;
    match sign {
        1 => from.checked_add(value).ok_or("Too far"),
        -1 => from
            .checked_sub(value)
            .ok_or("Before the start of the file"),
        _ => Ok(value),
    }
}
