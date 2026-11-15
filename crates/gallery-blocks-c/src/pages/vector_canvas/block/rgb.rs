/// A colour as `0xRRGGBB`.
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub struct Rgb(pub u32);

impl Rgb {
    pub fn hex(self) -> String {
        format!("{:06X}", self.0 & 0xFF_FFFF)
    }

    pub fn css(self) -> String {
        format!("#{:06x}", self.0 & 0xFF_FFFF)
    }

    /// Reads `#rgb`, `rgb`, `#rrggbb` or `rrggbb`.
    pub fn parse(text: &str) -> Option<Self> {
        let digits = text.trim().trim_start_matches('#');
        let full = match digits.len() {
            3 => digits.chars().flat_map(|c| [c, c]).collect::<String>(),
            6 => digits.to_owned(),
            _ => return None,
        };
        u32::from_str_radix(&full, 16).ok().map(Rgb)
    }
}
