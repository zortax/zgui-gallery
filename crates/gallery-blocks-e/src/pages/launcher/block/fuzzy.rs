/// How well a query matched a piece of text, and which of its characters it used.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Match {
    pub score: i32,
    /// Character indices into the text, in order.
    pub hits: Vec<usize>,
}

const HIT: i32 = 1;
const WORD_START: i32 = 8;
const FIRST: i32 = 4;
const RUN: i32 = 6;
/// How long a run has to be to match inside a word.
const INSIDE: usize = 3;

/// Matches every word of `query`, case-insensitively, as a subsequence of `text`.
///
/// Each word is aligned where it scores best: on word starts and in runs of consecutive
/// characters, so `vsc` finds the capitals of "Visual Studio Code" rather than the first `s`
/// and `c` it meets. A word begins at a word start, or inside a word with a run of at least
/// three letters (`map` in "Roadmap"), and every run after a gap begins a word, so a single
/// `s` does not find every title with an `s` in it. Answers `None` when some word cannot be
/// found.
pub fn fuzzy(query: &str, text: &str) -> Option<Match> {
    // One lowercase character per character, so the indices stay those of `text`.
    let chars: Vec<char> = text.chars().map(fold).collect();
    let starts = word_starts(text);
    let mut total = Match::default();
    for word in query.split_whitespace() {
        let word: Vec<char> = word.chars().map(fold).collect();
        let inside = (word.len() >= INSIDE).then(|| align(&word, &chars, &starts, false));
        let found = [align(&word, &chars, &starts, true), inside.flatten()]
            .into_iter()
            .flatten()
            .max_by_key(|m| m.score)?;
        total.score += found.score;
        total.hits.extend(found.hits);
    }
    total.hits.sort_unstable();
    total.hits.dedup();
    Some(total)
}

fn fold(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

/// Whether each character begins a word: the first one, one after a separator, or a capital
/// after a lowercase letter.
fn word_starts(text: &str) -> Vec<bool> {
    let chars: Vec<char> = text.chars().collect();
    (0..chars.len())
        .map(|i| {
            i == 0 || {
                let before = chars[i - 1];
                !before.is_alphanumeric() || (before.is_lowercase() && chars[i].is_uppercase())
            }
        })
        .collect()
}

/// The best placement of `word` in `chars`, by dynamic programming over where each of its
/// characters lands: from a word start when `anchored`, and otherwise from anywhere, with
/// its first `INSIDE` characters in one run.
fn align(word: &[char], chars: &[char], starts: &[bool], anchored: bool) -> Option<Match> {
    let (m, n) = (word.len(), chars.len());
    if m == 0 || m > n {
        return None;
    }
    let bonus =
        |j: usize| HIT + if starts[j] { WORD_START } else { 0 } + if j == 0 { FIRST } else { 0 };
    // best[i][j]: the best score with word[i] landing on chars[j]; from[i][j]: where word[i-1] was.
    let mut best = vec![vec![i32::MIN; n]; m];
    let mut from = vec![vec![usize::MAX; n]; m];
    for j in 0..n {
        if chars[j] == word[0] && (starts[j] || !anchored) {
            best[0][j] = bonus(j);
        }
    }
    for i in 1..m {
        for j in i..n {
            if chars[j] != word[i] {
                continue;
            }
            for k in (i - 1)..j {
                if best[i - 1][k] == i32::MIN {
                    continue;
                }
                let gap = (j - k - 1) as i32;
                // After a gap, the next run has to begin a word: `lock` is not in "Color
                // Picker", though its letters are.
                if gap > 0 && (!starts[j] || (!anchored && i < INSIDE)) {
                    continue;
                }
                let step = if gap == 0 { RUN } else { -gap.min(4) };
                let score = best[i - 1][k] + step + bonus(j);
                if score > best[i][j] {
                    best[i][j] = score;
                    from[i][j] = k;
                }
            }
        }
    }
    let (mut j, score) = (0..n)
        .map(|j| (j, best[m - 1][j]))
        .filter(|(_, s)| *s != i32::MIN)
        .max_by_key(|(j, s)| (*s, usize::MAX - j))?;
    let mut hits = vec![0; m];
    for i in (0..m).rev() {
        hits[i] = j;
        j = from[i][j];
    }
    Some(Match { score, hits })
}

/// Splits `text` into runs that are and are not among `hits`, for highlighting.
pub fn runs(text: &str, hits: &[usize]) -> Vec<(String, bool)> {
    let mut out: Vec<(String, bool)> = Vec::new();
    for (i, c) in text.chars().enumerate() {
        let hit = hits.binary_search(&i).is_ok();
        match out.last_mut() {
            Some((run, was)) if *was == hit => run.push(c),
            _ => out.push((c.to_string(), hit)),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefers_word_starts() {
        assert_eq!(
            fuzzy("vsc", "Visual Studio Code").unwrap().hits,
            vec![0, 7, 14]
        );
    }

    #[test]
    fn prefers_runs() {
        assert_eq!(fuzzy("fire", "Firefox").unwrap().hits, vec![0, 1, 2, 3]);
    }

    #[test]
    fn runs_after_a_gap_start_words() {
        assert!(fuzzy("lock", "Color Picker").is_none());
        assert!(fuzzy("map", "Q4 Roadmap.pdf").is_some());
        assert!(fuzzy("cl", "Calendar").is_none());
        assert!(fuzzy("s", "Files").is_none());
        assert!(fuzzy("fi", "LibreOffice Calc").is_none());
    }

    #[test]
    fn every_word_must_match() {
        assert!(fuzzy("lock scr", "Lock Screen").is_some());
        assert!(fuzzy("lock zz", "Lock Screen").is_none());
    }

    #[test]
    fn runs_split_on_hits() {
        assert_eq!(
            runs("Files", &[0, 1]),
            vec![("Fi".to_owned(), true), ("les".to_owned(), false)]
        );
    }
}
