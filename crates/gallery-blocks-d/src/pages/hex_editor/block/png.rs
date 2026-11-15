//! A real 32 × 32 RGBA PNG, built byte by byte: every chunk with a valid CRC-32, the pixels in
//! a zlib stream of one stored deflate block.

/// CRC-32 (ISO 3309), the checksum every PNG chunk ends with.
pub fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFF_u32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

fn adler32(bytes: &[u8]) -> u32 {
    let (mut a, mut b) = (1_u32, 0_u32);
    for &byte in bytes {
        a = (a + u32::from(byte)) % 65_521;
        b = (b + a) % 65_521;
    }
    (b << 16) | a
}

const SIZE: usize = 32;
const SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

/// The icon's pixels, one filter byte (0, none) before each scanline: a rounded square with a
/// violet gradient and a white ring.
fn scanlines() -> Vec<u8> {
    let mut raw = Vec::with_capacity(SIZE * (SIZE * 4 + 1));
    for y in 0..SIZE {
        raw.push(0);
        for x in 0..SIZE {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let corner = |v: f32| (v - v.clamp(8.0, 24.0)).abs();
            let inside = corner(fx).hypot(corner(fy)) <= 7.0;
            let ring = (fx - 16.0).hypot(fy - 16.0);
            let pixel = if !inside {
                [0, 0, 0, 0]
            } else if (6.0..=9.0).contains(&ring) {
                [0xFF, 0xFF, 0xFF, 0xFF]
            } else {
                let t = y as f32 / (SIZE - 1) as f32;
                let mix = |a: f32, b: f32| (a + (b - a) * t).round() as u8;
                [mix(79.0, 155.0), mix(70.0, 93.0), 0xE5, 0xFF]
            };
            raw.extend_from_slice(&pixel);
        }
    }
    raw
}

/// A zlib stream holding `raw` in one stored (uncompressed) deflate block.
fn zlib_stored(raw: &[u8]) -> Vec<u8> {
    let len = u16::try_from(raw.len()).unwrap_or(u16::MAX);
    let mut out = vec![0x78, 0x01, 0x01];
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(&(!len).to_le_bytes());
    out.extend_from_slice(raw);
    out.extend_from_slice(&adler32(raw).to_be_bytes());
    out
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], body: &[u8]) {
    let len = u32::try_from(body.len()).unwrap_or(u32::MAX);
    out.extend_from_slice(&len.to_be_bytes());
    let typed = out.len();
    out.extend_from_slice(kind);
    out.extend_from_slice(body);
    let crc = crc32(&out[typed..]);
    out.extend_from_slice(&crc.to_be_bytes());
}

pub fn build_png() -> Vec<u8> {
    let mut out = SIGNATURE.to_vec();
    let side = (SIZE as u32).to_be_bytes();
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&side);
    ihdr.extend_from_slice(&side);
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"sRGB", &[0]);
    chunk(&mut out, b"gAMA", &45_455_u32.to_be_bytes());
    let mut phys = Vec::new();
    phys.extend_from_slice(&2_835_u32.to_be_bytes());
    phys.extend_from_slice(&2_835_u32.to_be_bytes());
    phys.push(1);
    chunk(&mut out, b"pHYs", &phys);
    chunk(&mut out, b"tEXt", b"Comment\0Orbit launcher icon, 32x32");
    chunk(&mut out, b"tIME", &[0x07, 0xEA, 9, 14, 10, 42, 7]);
    // Encoders split the image data into several IDAT chunks; this one cuts at 2 KiB.
    let stream = zlib_stored(&scanlines());
    let (first, rest) = stream.split_at(2_048);
    chunk(&mut out, b"IDAT", first);
    chunk(&mut out, b"IDAT", rest);
    chunk(&mut out, b"IEND", &[]);
    out
}
