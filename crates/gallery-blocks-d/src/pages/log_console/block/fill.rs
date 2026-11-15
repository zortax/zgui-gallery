use super::data::{BOOT_EPOCH_US, CONTAINERS, FOLDERS, INTRUDERS, PEERS, UNITS, USERS};
use super::rng::Rng;

/// A template with every `{word}` replaced. `intruder` is the outside address, kept by the
/// caller so a burst of failed logins all come from one place.
pub fn fill(rng: &mut Rng, intruder: &str, text: &str, us: u64) -> String {
    let mut out = String::with_capacity(text.len() + 32);
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let close = open + rest[open..].find('}').unwrap_or(0);
        out.push_str(&word(rng, intruder, &rest[open + 1..close], us));
        rest = &rest[close + 1..];
    }
    out.push_str(rest);
    out
}

fn word(r: &mut Rng, intruder: &str, key: &str, us: u64) -> String {
    match key {
        "ip" => format!("10.0.4.{}", 10 + r.below(240)),
        "ext" => intruder.to_owned(),
        "port" => (32_768 + r.below(28_000)).to_string(),
        "user" => r.pick(USERS).to_owned(),
        "bad" => r.pick(INTRUDERS).to_owned(),
        "n" => (2 + r.below(400)).to_string(),
        "ms" => (3 + r.below(900)).to_string(),
        "id" => format!("{:012x}", r.next() >> 16),
        "fp" => format!("{:016x}{:011x}", r.next(), r.next() >> 20),
        "nm" => {
            let real = BOOT_EPOCH_US + us;
            format!("{}.{:04}", real / 1_000_000, real / 100 % 10_000)
        }
        "unit" => r.pick(UNITS).to_owned(),
        "ctr" => r.pick(CONTAINERS).to_owned(),
        "folder" => r.pick(FOLDERS).to_owned(),
        "peer" => r.pick(PEERS).to_owned(),
        _ => String::new(),
    }
}

/// An address somewhere on the internet.
pub fn external(r: &mut Rng) -> String {
    let first = [45, 61, 103, 141, 159, 185, 193, 218][r.below(8) as usize];
    format!(
        "{first}.{}.{}.{}",
        r.below(256),
        r.below(256),
        1 + r.below(254)
    )
}
