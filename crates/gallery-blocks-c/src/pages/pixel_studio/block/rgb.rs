use zgui::canvas::zgui_color::Color;

/// A palette colour as `0xRRGGBB`.
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub struct Rgb(pub u32);

impl Rgb {
    pub fn channels(self) -> [u8; 3] {
        [(self.0 >> 16) as u8, (self.0 >> 8) as u8, self.0 as u8]
    }

    pub fn from_channels([r, g, b]: [u8; 3]) -> Self {
        Rgb(u32::from(r) << 16 | u32::from(g) << 8 | u32::from(b))
    }

    /// `#E43B44`.
    pub fn hex(self) -> String {
        format!("#{:06X}", self.0 & 0xFF_FFFF)
    }

    pub fn css(self) -> String {
        format!("#{:06x}", self.0 & 0xFF_FFFF)
    }

    /// The colour as a canvas paints it, at `alpha`.
    pub fn color(self, alpha: f32) -> Color {
        let [r, g, b] = self.channels().map(|c| f32::from(c) / 255.0);
        Color::srgb(r, g, b, alpha)
    }

    /// Reads `#rgb`, `rgb`, `#rrggbb` or `rrggbb`.
    pub fn parse(text: &str) -> Option<Self> {
        let digits = text.trim().trim_start_matches('#');
        if !digits.chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        let full = match digits.len() {
            3 => digits.chars().flat_map(|c| [c, c]).collect::<String>(),
            6 => digits.to_owned(),
            _ => return None,
        };
        u32::from_str_radix(&full, 16).ok().map(Rgb)
    }
}
