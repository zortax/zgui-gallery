/// How well a query matched a family name, and which of its characters it used.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Match {
    pub score: i32,
    /// Character indices into the name, in order.
    pub hits: Vec<usize>,
}

/// Matches `query`, ignoring case and spaces, as a subsequence of `name`.
///
/// Every place the first character occurs is tried as a start, and from there each following
/// character is taken as early as it comes. A start of a word scores, and so does each
/// character that follows the previous one directly, so `jbm` finds the capitals of
/// "JetBrains Mono" and `grot` the run in "Space Grotesk". The best start wins. Answers
/// `None` when the characters are not all there in order.
pub fn fuzzy(query: &str, name: &str) -> Option<Match> {
    let wanted: Vec<char> = query
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(fold)
        .collect();
    let chars: Vec<char> = name.chars().map(fold).collect();
    let starts = word_starts(name);
    let first = *wanted.first()?;
    (0..chars.len())
        .filter(|at| chars[*at] == first)
        .filter_map(|at| walk(&wanted, &chars, &starts, at))
        .max_by_key(|m| m.score)
}

/// Takes the rest of `wanted` greedily from `at` on, preferring a word start to a plain match
/// when the next character is found at both.
fn walk(wanted: &[char], chars: &[char], starts: &[bool], at: usize) -> Option<Match> {
    let mut hits = vec![at];
    let mut from = at + 1;
    for want in &wanted[1..] {
        let plain = (from..chars.len()).find(|j| chars[*j] == *want)?;
        // Right after the last hit is a run; otherwise a word start further on beats a match
        // in the middle of a word.
        let next = if plain == from {
            plain
        } else {
            (plain..chars.len())
                .find(|j| chars[*j] == *want && starts[*j])
                .unwrap_or(plain)
        };
        hits.push(next);
        from = next + 1;
    }
    let score = hits
        .iter()
        .enumerate()
        .map(|(i, j)| {
            let run = i > 0 && hits[i - 1] + 1 == *j;
            1 + if starts[*j] { 8 } else { 0 } + if run { 5 } else { 0 }
        })
        .sum::<i32>()
        - i32::try_from(at).unwrap_or(0);
    Some(Match { score, hits })
}

fn fold(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

/// Whether each character begins a word: the first, one after a space, or a capital or digit
/// after a lowercase letter.
fn word_starts(name: &str) -> Vec<bool> {
    let chars: Vec<char> = name.chars().collect();
    (0..chars.len())
        .map(|i| {
            i == 0 || {
                let before = chars[i - 1];
                !before.is_alphanumeric()
                    || (before.is_lowercase() && (chars[i].is_uppercase() || chars[i].is_numeric()))
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_initials() {
        assert_eq!(fuzzy("jbm", "JetBrains Mono").unwrap().hits, vec![0, 3, 10]);
    }

    #[test]
    fn finds_runs() {
        assert_eq!(
            fuzzy("grot", "Space Grotesk").unwrap().hits,
            vec![6, 7, 8, 9]
        );
    }

    #[test]
    fn needs_every_character_in_order() {
        assert!(fuzzy("mono", "Geist Mono").is_some());
        assert!(fuzzy("onom", "Geist Mono").is_none());
        assert!(fuzzy("", "Inter").is_none());
    }

    #[test]
    fn prefers_the_better_start() {
        let mono = fuzzy("mo", "Geist Mono").unwrap();
        assert_eq!(mono.hits, vec![6, 7]);
    }
}
