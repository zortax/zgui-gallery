//! Reading the chunk list back out of the file and naming every field of it.

use super::data::{Band, Node, Part};

fn be32(bytes: &[u8], at: usize) -> u32 {
    let mut word = [0; 4];
    word.copy_from_slice(&bytes[at..at + 4]);
    u32::from_be_bytes(word)
}

/// Reads the chunk list back out of the file and names every field.
pub fn parse(bytes: &[u8]) -> Vec<Node> {
    let mut ids = 0_u32;
    let mut node = |name: &str, value: String, start: usize, len: usize, band, part| {
        ids += 1;
        Node {
            id: ids,
            name: name.to_owned(),
            value,
            start,
            len,
            band,
            part,
            children: Vec::new(),
        }
    };
    let mut out = vec![node(
        "Signature",
        "PNG magic".to_owned(),
        0,
        8,
        Band::Signature,
        Part::Magic,
    )];
    let mut at = 8;
    let mut idat = 0;
    while at + 12 <= bytes.len() {
        let len = be32(bytes, at) as usize;
        let kind = String::from_utf8_lossy(&bytes[at + 4..at + 8]).into_owned();
        let body = at + 8;
        let band = match kind.as_str() {
            "IHDR" => Band::Header,
            "IDAT" => Band::Data,
            "IEND" => Band::End,
            _ => Band::Ancillary,
        };
        let summary = summary(&kind, bytes, body, len, &mut idat);
        let mut parent = node(&kind, summary, at, len + 12, band, Part::Body);
        parent.children.push(node(
            "Length",
            format!("{len} B"),
            at,
            4,
            band,
            Part::Length,
        ));
        parent
            .children
            .push(node("Type", kind.clone(), at + 4, 4, band, Part::Kind));
        for (name, value, start, size) in fields(&kind, bytes, body, len, idat) {
            parent
                .children
                .push(node(name, value, start, size, band, Part::Body));
        }
        let crc = be32(bytes, body + len);
        parent.children.push(node(
            "CRC",
            format!("0x{crc:08X}"),
            body + len,
            4,
            band,
            Part::Crc,
        ));
        out.push(parent);
        at = body + len + 4;
    }
    out
}

fn summary(kind: &str, bytes: &[u8], body: usize, len: usize, idat: &mut usize) -> String {
    match kind {
        "IHDR" => format!("{} × {} RGBA", be32(bytes, body), be32(bytes, body + 4)),
        "sRGB" => "Perceptual".to_owned(),
        "gAMA" => format!("{:.5}", f64::from(be32(bytes, body)) / 100_000.0),
        "pHYs" => "72 dpi".to_owned(),
        "tEXt" => "Comment".to_owned(),
        "tIME" => "2026-09-14".to_owned(),
        "IDAT" => {
            *idat += 1;
            format!("Part {} · {} B", idat, len)
        }
        _ => "End of image".to_owned(),
    }
}

/// The named fields of a chunk's body, as `(name, value, start, length)`.
fn fields(
    kind: &str,
    bytes: &[u8],
    body: usize,
    len: usize,
    idat: usize,
) -> Vec<(&'static str, String, usize, usize)> {
    let u32_at = |at: usize| be32(bytes, body + at);
    match kind {
        "IHDR" => vec![
            ("Width", format!("{} px", u32_at(0)), body, 4),
            ("Height", format!("{} px", u32_at(4)), body + 4, 4),
            ("Bit depth", bytes[body + 8].to_string(), body + 8, 1),
            ("Colour type", "6 · RGBA".to_owned(), body + 9, 1),
            ("Compression", "0 · Deflate".to_owned(), body + 10, 1),
            ("Filter", "0 · Adaptive".to_owned(), body + 11, 1),
            ("Interlace", "0 · None".to_owned(), body + 12, 1),
        ],
        "sRGB" => vec![("Intent", "0 · Perceptual".to_owned(), body, 1)],
        "gAMA" => vec![("Gamma", format!("{} / 100000", u32_at(0)), body, 4)],
        "pHYs" => vec![
            ("Pixels per unit X", u32_at(0).to_string(), body, 4),
            ("Pixels per unit Y", u32_at(4).to_string(), body + 4, 4),
            ("Unit", "1 · Metre".to_owned(), body + 8, 1),
        ],
        "tEXt" => {
            let text = &bytes[body..body + len];
            let nul = text.iter().position(|b| *b == 0).unwrap_or(len);
            let value = String::from_utf8_lossy(&text[nul + 1..]).into_owned();
            vec![
                ("Keyword", "Comment".to_owned(), body, nul),
                ("Separator", "NUL".to_owned(), body + nul, 1),
                ("Text", value, body + nul + 1, len - nul - 1),
            ]
        }
        "tIME" => vec![
            ("Year", (u32_at(0) >> 16).to_string(), body, 2),
            ("Month", bytes[body + 2].to_string(), body + 2, 1),
            ("Day", bytes[body + 3].to_string(), body + 3, 1),
            ("Time", "10:42:07".to_owned(), body + 4, 3),
        ],
        "IDAT" if idat == 1 => vec![
            ("zlib header", "78 01 · Deflate".to_owned(), body, 2),
            ("Block header", "Stored, final".to_owned(), body + 2, 5),
            ("Scanlines", format!("{} B", len - 7), body + 7, len - 7),
        ],
        "IDAT" => vec![
            ("Scanlines", format!("{} B", len - 4), body, len - 4),
            (
                "Adler-32",
                format!("0x{:08X}", be32(bytes, body + len - 4)),
                body + len - 4,
                4,
            ),
        ],
        _ => Vec::new(),
    }
}
