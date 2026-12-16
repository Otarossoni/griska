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

const ECHO_MIN_WORDS: usize = 3;
const ECHO_SIMILARITY: f64 = 0.7;
/// How far the microphone may be from the sound it picked up.
const ECHO_TOLERANCE: f64 = 1.5;

const GROUP_PAUSE: f64 = 2.0;
const GROUP_SECONDS: f64 = 60.0;

pub fn sentences(kind: TrackKind, words: &[Word]) -> Vec<Line> {
    let mut lines: Vec<Line> = Vec::new();
    let mut previous: Option<&Word> = None;

    for word in words {
        let text = separate_number(&word.text);
        let continues = previous.is_some_and(|previous| {
            !previous.text.ends_with(['.', '?', '!', '…'])
                && word.start - previous.start <= SENTENCE_PAUSE
        });
        match lines.last_mut() {
            Some(line) if continues => {
                line.text.push(' ');
                line.text.push_str(&text);
                line.end = word.end;
            }
            _ => lines.push(Line {
                kind,
                start: word.start,
                end: word.end,
                text,
            }),
        }
        previous = Some(word);
    }
    lines
}

/// The model sometimes glues a number to the word before it.
fn separate_number(word: &str) -> String {
    let mut text = String::with_capacity(word.len() + 1);
    let mut letters = 0;
    for character in word.chars() {
        if character.is_ascii_digit() && letters >= LETTERS_BEFORE_NUMBER {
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
pub fn merge(microphone: Vec<Line>, system: Vec<Line>) -> Vec<Line> {
    let mut lines: Vec<_> = microphone
        .into_iter()
        .filter(|line| !is_echo(line, &system))
        .collect();
    lines.extend(system);
    lines.sort_by(|a, b| a.start.total_cmp(&b.start));
    lines
}

/// When in doubt it is not: repeating a sentence is better than losing one.
fn is_echo(line: &Line, system: &[Line]) -> bool {
    let spoken = plain_words(&line.text);
    if spoken.len() < ECHO_MIN_WORDS {
        return false;
    }
    let played: Vec<_> = system
        .iter()
        .filter(|other| {
            other.start <= line.end + ECHO_TOLERANCE && other.end >= line.start - ECHO_TOLERANCE
        })
        .flat_map(|other| plain_words(&other.text))
        .collect();
    let matched = common_subsequence(&spoken, &played);
    matched as f64 >= spoken.len() as f64 * ECHO_SIMILARITY
}

fn plain_words(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(|word| {
            word.chars()
                .filter(|character| character.is_alphanumeric())
                .flat_map(char::to_lowercase)
                .collect::<String>()
        })
        .filter(|word| !word.is_empty())
        .collect()
}

/// Length of the longest sequence of words that appears in both, in the same order.
fn common_subsequence(a: &[String], b: &[String]) -> usize {
    let mut row = vec![0; b.len() + 1];
    for word in a {
        let mut diagonal = 0;
        for (index, other) in b.iter().enumerate() {
            let above = row[index + 1];
            row[index + 1] = if word == other {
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

        assert_eq!(texts(&lines), ["mundo acabar 22 vezes mp3 H264 até10"]);
    }

    #[test]
    fn drops_the_echo() {
        let microphone = vec![
            line(Microphone, 1.2, 8.9, "Testando a gravação, agora vamos!"),
            line(
                Microphone,
                8.9,
                12.1,
                "Esse ano eu vi o mundo acabar 22 vezes.",
            ),
            line(Microphone, 18.9, 20.5, "Show de bola!"),
        ];
        let system = vec![line(
            System,
            8.7,
            12.1,
            "esse ano eu vi o mundo acabar vinte e duas vezes",
        )];

        let lines = merge(microphone, system);

        let kinds: Vec<_> = lines.iter().map(|line| line.kind).collect();
        assert_eq!(kinds, [Microphone, System, Microphone]);
        assert_eq!(lines[2].text, "Show de bola!");
    }

    #[test]
    fn keeps_what_is_not_an_echo() {
        let system = || {
            vec![
                line(System, 10.0, 12.0, "Vamos fechar o contrato hoje."),
                line(System, 13.0, 13.4, "Sim."),
            ]
        };
        for (start, text) in [
            (22.0, "Vamos fechar o contrato hoje."),
            (13.0, "Sim."),
            (10.0, "Não sei se dá tempo."),
        ] {
            let lines = merge(vec![line(Microphone, start, start + 2.0, text)], system());
            assert_eq!(lines.len(), 3, "{text}");
        }
    }

    #[test]
    fn merges_in_order_and_groups() {
        let lines = merge(
            vec![
                line(Microphone, 0.0, 2.0, "Oi."),
                line(Microphone, 3.0, 4.0, "Tudo bem?"),
                line(Microphone, 9.0, 10.0, "Alô?"),
            ],
            vec![line(System, 11.0, 12.0, "Opa.")],
        );

        let grouped = group(lines);

        assert_eq!(texts(&grouped), ["Oi. Tudo bem?", "Alô?", "Opa."]);
        assert_eq!((grouped[0].start, grouped[0].end), (0.0, 4.0));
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
