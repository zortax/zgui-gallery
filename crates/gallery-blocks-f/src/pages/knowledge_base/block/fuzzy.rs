//! Fuzzy matching for the quick switcher: the letters of the query in order, anywhere in the
//! title, scored so that word starts and runs of letters win.

/// How well `query` matches `text`, with the positions (in characters) of the letters that
/// matched; `None` when the letters do not all appear in order.
pub fn score(query: &str, text: &str) -> Option<(i32, Vec<usize>)> {
    let query: Vec<char> = query
        .chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect();
    let text: Vec<char> = text.chars().flat_map(char::to_lowercase).collect();
    if query.is_empty() {
        return Some((0, Vec::new()));
    }
    // Try every place the first letter appears and keep the best: "dov" should find the
    // word that starts with it, not the first stray "d".
    (0..text.len())
        .filter(|&start| text[start] == query[0])
        .filter_map(|start| from(&query, &text, start))
        .max_by_key(|(score, _)| *score)
}

/// The greedy match that starts at `start`.
fn from(query: &[char], text: &[char], start: usize) -> Option<(i32, Vec<usize>)> {
    let mut hits = vec![start];
    let mut at = start + 1;
    for &letter in &query[1..] {
        // A later word start is worth skipping to, if the letter is there.
        let next = (at..text.len()).find(|&i| text[i] == letter)?;
        let word = (next..text.len()).find(|&i| text[i] == letter && word_start(text, i));
        let pick = match word {
            Some(word) if hits.last() != Some(&(next - 1)) => word,
            _ => next,
        };
        hits.push(pick);
        at = pick + 1;
    }
    let mut score = 0;
    for (n, &hit) in hits.iter().enumerate() {
        score += 10;
        if word_start(text, hit) {
            score += 8;
        }
        if n > 0 && hits[n - 1] + 1 == hit {
            score += 6;
        }
    }
    if start == 0 {
        score += 12;
    }
    score -= (hits[hits.len() - 1] - start) as i32;
    score -= text.len() as i32 / 8;
    Some((score, hits))
}

fn word_start(text: &[char], i: usize) -> bool {
    i == 0 || matches!(text[i - 1], ' ' | '-' | '_' | '/' | '.')
}

#[cfg(test)]
mod tests {
    use super::score;

    #[test]
    fn letters_must_come_in_order() {
        assert!(score("wst", "Walnut side table").is_some());
        assert!(score("tsw", "Walnut side table").is_none());
    }

    #[test]
    fn word_starts_beat_stray_letters() {
        let (_, hits) = score("st", "Walnut side table").unwrap();
        assert_eq!(hits, vec![7, 12]);
        let tight = score("glue", "Glue-ups").unwrap().0;
        let loose = score("glue", "Gauge lumber use").unwrap().0;
        assert!(tight > loose);
    }
}
