//! What was said in a recording, and by which side.

use serde::{Deserialize, Serialize};

use crate::library::TrackKind;

/// Something said without interruption. Times are in seconds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Line {
    pub kind: TrackKind,
    pub start: f64,
    pub end: f64,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Transcript {
    pub version: u32,
    pub model: String,
    pub lines: Vec<Line>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Word {
    pub start: f64,
    pub end: f64,
    pub text: String,
}

/// Silence that ends a sentence even without punctuation, counted between word starts.
const SENTENCE_PAUSE: f64 = 2.0;
/// Letters before a digit that show a missing space. Fewer may be a name, such as "mp3".
const LETTERS_BEFORE_NUMBER: usize = 4;
/// Shorter words that are never part of a name, in every language that the app has. The language
/// spoken is not known. Longer words are already split by `LETTERS_BEFORE_NUMBER`. "a", "o", "i",
/// "e" and "y" are left out: "a4", "o3", "i7", "e3", "y2k". So are "am", "ab", "es" and "sin":
/// "am5", "ab12", "es6", "sin2".
const SHORT_WORDS: &[&str] = &[
    // Portuguese.
    "ao", "aos", "as", "às", "até", "com", "da", "das", "de", "do", "dos", "em", "na", "nas", "no",
    "nos", "os", "ou", "por", "que", "são", "sem", "só", "tem", // English.
    "and", "are", "at", "by", "for", "had", "has", "in", "is", "its", "of", "on", "or", "per",
    "the", "to", "via", "was", // Spanish.
    "al", "con", "del", "el", "en", "hay", "la", "las", "los", "son", "un", "una", // French.
    "à", "au", "aux", "des", "du", "est", "et", "le", "les", "par", "sur", "une", // Italian.
    "dal", "di", "è", "fra", "il", "nel", "su", "sul", "tra", // German.
    "an", "auf", "aus", "bei", "bis", "das", "dem", "den", "der", "die", "ein", "für", "im", "ist",
    "mit", "um", "und", "von", "vor", "zu", "zum", "zur", // Russian.
    "в", "во", "для", "до", "за", "и", "из", "к", "на", "от", "по", "с", "со", "у",
];

const ECHO_MIN_WORDS: usize = 3;
const ECHO_SIMILARITY: f64 = 0.7;
/// How far apart the same word may be heard in both tracks, in seconds. A person repeating
/// what was said takes longer than that.
const ECHO_DELAY: f64 = 0.6;

const GROUP_PAUSE: f64 = 2.0;
const GROUP_SECONDS: f64 = 60.0;

pub fn sentences(kind: TrackKind, words: &[Word]) -> Vec<Line> {
    split(words).map(|words| to_line(kind, words)).collect()
}

/// The words of each sentence.
fn split(words: &[Word]) -> impl Iterator<Item = &[Word]> {
    words.chunk_by(|word, next| {
        !word.text.ends_with(['.', '?', '!', '…']) && next.start - word.start <= SENTENCE_PAUSE
    })
}

pub fn plain_text(words: &[Word]) -> String {
    let texts: Vec<_> = words
        .iter()
        .map(|word| separate_number(&word.text))
        .collect();
    texts.join(" ")
}

/// `words` must not be empty.
fn to_line(kind: TrackKind, words: &[Word]) -> Line {
    Line {
        kind,
        start: words[0].start,
        end: words[words.len() - 1].end,
        text: plain_text(words),
    }
}

/// Accepts a capital only at the start, because "DE" may be a name.
fn is_short_word(word: &str) -> bool {
    let mut rest = word.chars();
    rest.next();
    rest.all(char::is_lowercase) && SHORT_WORDS.contains(&word.to_lowercase().as_str())
}

/// The model sometimes glues a number to the word before it.
fn separate_number(word: &str) -> String {
    let mut text = String::with_capacity(word.len() + 1);
    let word_before = word
        .split(|character: char| character.is_ascii_digit())
        .next();
    let is_after_short_word = word_before.is_some_and(is_short_word);
    let mut letters = 0;
    for character in word.chars() {
        let is_first_digit = character.is_ascii_digit() && word_before == Some(text.as_str());
        if character.is_ascii_digit() && letters >= LETTERS_BEFORE_NUMBER
            || is_first_digit && is_after_short_word
        {
            text.push(' ');
        }
        letters = if character.is_lowercase() {
            letters + 1
        } else {
            0
        };
        text.push(character);
    }
    text
}

/// Both sides in order. What the microphone picked up from the speakers is left out.
pub fn merge(microphone: &[Word], system: &[Word]) -> Vec<Line> {
    let played = plain_words(system);
    let mut lines: Vec<_> = split(microphone)
        .filter(|words| !is_echo(words, &played))
        .map(|words| to_line(TrackKind::Microphone, words))
        .collect();
    lines.extend(sentences(TrackKind::System, system));
    lines.sort_by(|a, b| a.start.total_cmp(&b.start));
    lines
}

/// When in doubt it is not: repeating a sentence is better than losing one.
fn is_echo(sentence: &[Word], played: &[PlainWord]) -> bool {
    let spoken = plain_words(sentence);
    if spoken.len() < ECHO_MIN_WORDS {
        return false;
    }
    let from = played.partition_point(|word| word.start < spoken[0].start - ECHO_DELAY);
    let to =
        played.partition_point(|word| word.start <= spoken[spoken.len() - 1].start + ECHO_DELAY);
    let matched = common_subsequence(&spoken, &played[from..to.max(from)]);
    matched as f64 >= spoken.len() as f64 * ECHO_SIMILARITY
}

/// A word without capital letters and punctuation, to be compared.
struct PlainWord {
    start: f64,
    text: String,
}

impl PlainWord {
    fn is_heard_with(&self, other: &Self) -> bool {
        self.text == other.text && (self.start - other.start).abs() <= ECHO_DELAY
    }
}

fn plain_words(words: &[Word]) -> Vec<PlainWord> {
    let mut plain = Vec::with_capacity(words.len());
    for word in words {
        for text in separate_number(&word.text).split(' ') {
            let text: String = text
                .chars()
                .filter(|character| character.is_alphanumeric())
                .flat_map(char::to_lowercase)
                .collect();
            if !text.is_empty() {
                plain.push(PlainWord {
                    start: word.start,
                    text,
                });
            }
        }
    }
    plain
}

/// Length of the longest sequence of words heard in both, in the same order.
fn common_subsequence(a: &[PlainWord], b: &[PlainWord]) -> usize {
    let mut row = vec![0; b.len() + 1];
    for word in a {
        let mut diagonal = 0;
        for (index, other) in b.iter().enumerate() {
            let above = row[index + 1];
            row[index + 1] = if word.is_heard_with(other) {
                diagonal + 1
            } else {
                above.max(row[index])
            };
            diagonal = above;
        }
    }
    row[b.len()]
}

/// Joins sentences of the same side into blocks that are comfortable to read.
pub fn group(lines: Vec<Line>) -> Vec<Line> {
    let mut groups: Vec<Line> = Vec::new();
    for line in lines {
        match groups.last_mut() {
            Some(last)
                if last.kind == line.kind
                    && line.start - last.end < GROUP_PAUSE
                    && line.end - last.start <= GROUP_SECONDS =>
            {
                last.text.push(' ');
                last.text.push_str(&line.text);
                last.end = line.end;
            }
            _ => groups.push(line),
        }
    }
    groups
}

#[cfg(test)]
mod tests {
    use super::*;

    use TrackKind::{Microphone, System};

    /// One word every half second, with `|` standing for a pause of 3 seconds.
    fn words(text: &str) -> Vec<Word> {
        let mut start = 0.0;
        let mut words = Vec::new();
        for text in text.split(' ') {
            if text == "|" {
                start += 3.0;
                continue;
            }
            words.push(Word {
                start,
                end: start + 0.4,
                text: text.to_owned(),
            });
            start += 0.5;
        }
        words
    }

    #[test]
    fn separates_numbers_from_short_words() {
        for (heard, expected) in [
            ("que5", "que 5"),
            ("de6", "de 6"),
            ("De10", "De 10"),
            ("até2026.", "até 2026."),
            ("in2026,", "in 2026,"),
            ("The5", "The 5"),
            ("at10", "at 10"),
            ("en2026", "en 2026"),
            ("à10", "à 10"),
            ("um10", "um 10"),
            ("в2026", "в 2026"),
            ("Для5", "Для 5"),
            // Names.
            ("mp3", "mp3"),
            ("S3", "S3"),
            ("a4", "a4"),
            ("o3", "o3"),
            ("DE6", "DE6"),
            ("x86", "x86"),
            ("e3", "e3"),
            ("am5", "am5"),
            ("es6", "es6"),
        ] {
            assert_eq!(separate_number(heard), expected);
        }
    }

    #[test]
    fn plain_text_separates_numbers() {
        assert_eq!(plain_text(&words("acabar22 vezes.")), "acabar 22 vezes.");
        assert_eq!(plain_text(&[]), "");
    }

    fn line(kind: TrackKind, start: f64, end: f64, text: &str) -> Line {
        Line {
            kind,
            start,
            end,
            text: text.to_owned(),
        }
    }

    fn texts(lines: &[Line]) -> Vec<&str> {
        lines.iter().map(|line| line.text.as_str()).collect()
    }

    #[test]
    fn splits_on_punctuation_and_pauses() {
        let lines = sentences(System, &words("Custa 3.5 reais. Certo | então"));

        assert_eq!(texts(&lines), ["Custa 3.5 reais.", "Certo", "então"]);
        assert_eq!((lines[0].start, lines[0].end), (0.0, 1.4));
        assert_eq!(lines[1].start, 1.5);
        assert_eq!(lines[0].kind, System);
        assert!(sentences(System, &[]).is_empty());
    }

    #[test]
    fn adds_the_space_before_numbers() {
        let lines = sentences(System, &words("mundo acabar22 vezes mp3 H264 até10"));

        assert_eq!(texts(&lines), ["mundo acabar 22 vezes mp3 H264 até 10"]);
    }

    /// The words of `text`, spread evenly from `start` to `end`.
    fn said(start: f64, end: f64, text: &str) -> Vec<Word> {
        let texts: Vec<_> = text.split(' ').collect();
        let step = (end - start) / texts.len() as f64;
        texts
            .iter()
            .enumerate()
            .map(|(index, text)| Word {
                start: start + index as f64 * step,
                end: start + (index + 1) as f64 * step,
                text: (*text).to_owned(),
            })
            .collect()
    }

    #[test]
    fn drops_the_echo() {
        let microphone = [
            said(1.2, 8.0, "Testando a gravação, agora vamos!"),
            said(8.9, 12.1, "Esse ano eu vi o mundo acabar22 vezes."),
            said(18.9, 20.5, "Show de bola!"),
        ]
        .concat();
        let system = said(8.7, 12.1, "esse ano eu vi o mundo acabar 22 vezes");

        let lines = merge(&microphone, &system);

        let kinds: Vec<_> = lines.iter().map(|line| line.kind).collect();
        assert_eq!(kinds, [Microphone, System, Microphone]);
        assert_eq!(lines[2].text, "Show de bola!");
    }

    #[test]
    fn keeps_what_is_not_an_echo() {
        let cases = [
            (
                "Vamos fechar o contrato hoje.",
                10.0,
                12.0,
                22.0,
                24.0,
                "Vamos fechar o contrato hoje.",
            ),
            ("Sim.", 13.0, 13.4, 13.0, 13.4, "Sim."),
            (
                "Vamos fechar o contrato hoje.",
                10.0,
                12.0,
                10.0,
                12.0,
                "Não sei se dá tempo.",
            ),
            // A reply that uses the words of the question.
            (
                "Eu queria saber se você acha que o prazo não dá.",
                10.0,
                16.0,
                17.0,
                18.5,
                "Eu acho que não.",
            ),
            // An answer that repeats the question right after it.
            (
                "Vamos fechar o contrato hoje?",
                10.0,
                13.0,
                14.0,
                16.0,
                "Vamos fechar o contrato hoje.",
            ),
            // Common words said over a long sentence.
            (
                "Eu falei com o cliente ontem e ele disse que não vai dar para entregar.",
                10.0,
                20.0,
                14.0,
                15.0,
                "Eu não vou entregar.",
            ),
        ];
        for (played, from, to, start, end, spoken) in cases {
            let lines = merge(&said(start, end, spoken), &said(from, to, played));
            assert_eq!(lines.len(), 2, "{spoken}");
        }
    }

    #[test]
    fn merges_in_order_and_groups() {
        let microphone = [
            said(0.0, 2.0, "Oi."),
            said(3.0, 4.0, "Tudo bem?"),
            said(9.0, 10.0, "Alô?"),
        ]
        .concat();
        let lines = merge(&microphone, &said(5.0, 6.0, "Opa."));
        assert_eq!(texts(&lines), ["Oi.", "Tudo bem?", "Opa.", "Alô?"]);

        let grouped = group(lines);

        assert_eq!(texts(&grouped), ["Oi. Tudo bem?", "Opa.", "Alô?"]);
        assert_eq!((grouped[0].start, grouped[0].end), (0.0, 4.0));
    }

    #[test]
    fn does_not_group_across_a_pause() {
        let lines = vec![line(System, 0.0, 1.0, "a"), line(System, 6.0, 7.0, "b")];
        assert_eq!(group(lines).len(), 2);
    }

    #[test]
    fn groups_up_to_a_minute() {
        let lines = (0..30)
            .map(|at| line(System, f64::from(at) * 5.0, f64::from(at) * 5.0 + 4.5, "a"))
            .collect();

        let grouped = group(lines);

        assert!(grouped.len() > 1);
        assert!(grouped.iter().all(|line| line.end - line.start <= 60.0));
    }
}
