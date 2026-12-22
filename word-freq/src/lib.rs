//! Counting the words in a text. The logic lives in a library so that it can be
//! tested separately from reading files and parsing arguments.

use std::collections::HashMap;

use unicode_segmentation::UnicodeSegmentation;

/// Counts how many times each word occurs.
///
/// Words are split by the Unicode rules (UAX #29), so punctuation and quotation
/// marks don't end up in them. Case is ignored: "Crab" and "crab" are the same
/// word.
pub fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for word in text.unicode_words() {
        *counts.entry(word.to_lowercase()).or_insert(0) += 1;
    }
    counts
}

/// Returns the `n` most frequent words, from the most common to the rarest.
///
/// Words with equal counts go in alphabetical order, so that the output doesn't
/// change from run to run.
pub fn top_words(counts: &HashMap<String, usize>, n: usize) -> Vec<(&str, usize)> {
    let mut top: Vec<(&str, usize)> =
        counts.iter().map(|(word, &count)| (word.as_str(), count)).collect();
    top.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    top.truncate(n);
    top
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_repeated_words() {
        let counts = count_words("crab crab gull");
        assert_eq!(counts.get("crab"), Some(&2));
        assert_eq!(counts.get("gull"), Some(&1));
    }

    #[test]
    fn ignores_case() {
        let counts = count_words("Crab CRAB crab");
        assert_eq!(counts.get("crab"), Some(&3));
    }

    #[test]
    fn punctuation_is_not_part_of_a_word() {
        let counts = count_words("\"Crab, go home!\" — a gull.");
        assert_eq!(counts.get("crab"), Some(&1));
        assert_eq!(counts.get("home"), Some(&1));
        assert_eq!(counts.get("—"), None);
        assert_eq!(counts.len(), 5);
    }

    #[test]
    fn empty_text_has_no_words() {
        assert!(count_words("").is_empty());
        assert!(count_words("  — … !  ").is_empty());
    }

    #[test]
    fn top_is_sorted_by_count_then_alphabetically() {
        let counts = count_words("sea sand crab crab sea crab");
        assert_eq!(top_words(&counts, 3), vec![("crab", 3), ("sea", 2), ("sand", 1)]);
    }

    #[test]
    fn ties_are_broken_alphabetically() {
        let counts = count_words("gull sea crab");
        assert_eq!(top_words(&counts, 2), vec![("crab", 1), ("gull", 1)]);
    }

    #[test]
    fn top_never_returns_more_than_there_is() {
        let counts = count_words("crab");
        assert_eq!(top_words(&counts, 10), vec![("crab", 1)]);
    }
}
