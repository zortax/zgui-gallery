/// `14:32`, from seconds since midnight.
pub fn time_of_day(seconds: u32) -> String {
    format!("{:02}:{:02}", seconds / 3_600, seconds / 60 % 60)
}

/// `3 h 12 min`, from seconds.
pub fn uptime(seconds: u32) -> String {
    format!("{} h {:02} min", seconds / 3_600, seconds / 60 % 60)
}

/// `128 words · 742 characters`, with a fixed form for the singular.
pub fn word_count(text: &str) -> (String, String) {
    let words = text.split_whitespace().count();
    let chars = text.chars().count();
    let plural = |n: usize, one: &str, many: &str| {
        if n == 1 {
            format!("{n} {one}")
        } else {
            format!("{n} {many}")
        }
    };
    (
        plural(words, "word", "words"),
        plural(chars, "character", "characters"),
    )
}
