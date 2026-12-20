//! Replaces words that the model gets wrong, as the user listed them.

use serde::{Deserialize, Serialize};

/// `from` is what the model writes, and `to` what it should be. A missing side is empty, so that
/// one bad pair does not make the whole settings file invalid.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Correction {
    pub from: String,
    pub to: String,
}

/// Reads the list at the moment, so that a change counts from the next text on.
pub type LoadCorrections = dyn Fn() -> Vec<Correction> + Send + Sync;

/// Replaces whole words, whatever their case, in any alphabet. Accents count. The longest `from`
/// wins, and of two equal ones, the first. Pairs with an empty side are left out.
pub fn apply(text: &str, corrections: &[Correction]) -> String {
    let corrections = prepare(corrections);
    if corrections.is_empty() {
        return text.to_owned();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut result = String::with_capacity(text.len());
    let mut at = 0;
    while at < chars.len() {
        let starts_word = at == 0 || !chars[at - 1].is_alphanumeric();
        let found = starts_word
            .then(|| {
                corrections
                    .iter()
                    .find_map(|(from, to)| matches(&chars, at, from).map(|end| (end, *to)))
            })
            .flatten();
        match found {
            Some((end, to)) => {
                result.push_str(to);
                at = end;
            }
            None => {
                result.push(chars[at]);
                at += 1;
            }
        }
    }
    result
}

/// `from` in lowercase, with one space between its words, the longest first.
fn prepare(corrections: &[Correction]) -> Vec<(Vec<char>, &str)> {
    let mut prepared: Vec<(Vec<char>, &str)> = Vec::new();
    for correction in corrections {
        let from = correction
            .from
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let to = correction.to.as_str();
        if from.is_empty() || to.trim().is_empty() {
            continue;
        }
        let from: Vec<char> = from.to_lowercase().chars().collect();
        if prepared.iter().all(|(other, _)| *other != from) {
            prepared.push((from, to));
        }
    }
    // Stable, so that the first of two of the same length stays first.
    prepared.sort_by_key(|(from, _)| std::cmp::Reverse(from.len()));
    prepared
}

/// Where the word ends, if `from` starts at `at` and ends a word. Compares in lowercase, which may
/// have more letters than the text, as `İ`.
fn matches(chars: &[char], at: usize, from: &[char]) -> Option<usize> {
    let mut lower = Vec::with_capacity(from.len());
    let mut end = at;
    while lower.len() < from.len() {
        lower.extend(chars.get(end)?.to_lowercase());
        end += 1;
    }
    let ends_word = end == chars.len() || !chars[end].is_alphanumeric();
    (lower == from && ends_word).then_some(end)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairs(list: &[(&str, &str)]) -> Vec<Correction> {
        list.iter()
            .map(|(from, to)| Correction {
                from: (*from).to_owned(),
                to: (*to).to_owned(),
            })
            .collect()
    }

    fn griska() -> Vec<Correction> {
        pairs(&[("Grisca", "Griska")])
    }

    #[test]
    fn replaces_whole_words() {
        assert_eq!(apply("Grisca e Griscada", &griska()), "Griska e Griscada");
    }

    #[test]
    fn ignores_case() {
        assert_eq!(apply("grisca GRISCA", &griska()), "Griska Griska");
    }

    #[test]
    fn keeps_accents_apart() {
        assert_eq!(apply("Gríska", &pairs(&[("Griska", "X")])), "Gríska");
    }

    #[test]
    fn keeps_punctuation() {
        assert_eq!(apply("Grisca, (Grisca).", &griska()), "Griska, (Griska).");
    }

    #[test]
    fn works_in_cyrillic() {
        let list = pairs(&[("Гриска", "Griska")]);
        assert_eq!(apply("гриска гриски", &list), "Griska гриски");
    }

    #[test]
    fn replaces_several_words() {
        let text = "abre o pull request";
        assert_eq!(apply(text, &pairs(&[("pull request", "PR")])), "abre o PR");
        assert_eq!(
            apply(text, &pairs(&[("  pull   request ", "PR")])),
            "abre o PR"
        );
    }

    #[test]
    fn longest_wins() {
        let list = pairs(&[("pull", "X"), ("pull request", "PR")]);
        assert_eq!(apply("pull request", &list), "PR");
    }

    #[test]
    fn first_repeated_wins() {
        let list = pairs(&[("Grisca", "Griska"), ("grisca", "Outro")]);
        assert_eq!(apply("Grisca", &list), "Griska");
    }

    #[test]
    fn ignores_empty_sides() {
        let list = pairs(&[("", "X"), ("  ", "X"), ("Grisca", "  ")]);
        assert_eq!(apply("Grisca", &list), "Grisca");
    }

    #[test]
    fn does_not_replace_its_own_result() {
        assert_eq!(apply("app", &pairs(&[("app", "app Griska")])), "app Griska");
    }

    #[test]
    fn changes_letters_of_other_lengths() {
        let list = pairs(&[("i\u{307}stanbul", "Istambul")]);
        assert_eq!(apply("İstanbul", &list), "Istambul");
    }

    #[test]
    fn empty_list_keeps_the_text() {
        assert_eq!(apply("Grisca", &[]), "Grisca");
    }
}
