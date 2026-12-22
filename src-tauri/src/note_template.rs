//! Notes from a Markdown file of the user, written as a template of Obsidian. Only the variables
//! that are in it are filled.

use std::{fs, path::Path};

use chrono::{DateTime, Datelike, FixedOffset, Timelike};
use serde::Deserialize;

use crate::i18n::tr;

/// How a date is written when the variable does not say it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Formats {
    date_format: String,
    time_format: String,
}

impl Default for Formats {
    /// The ones of Obsidian.
    fn default() -> Self {
        Self {
            date_format: "YYYY-MM-DD".to_owned(),
            time_format: "HH:mm".to_owned(),
        }
    }
}

impl Formats {
    /// Those that the user chose in Obsidian, so that `{{time}}` gives the same as there.
    pub fn of_vault(vault: &Path) -> Self {
        let mut formats: Self = fs::read(vault.join(".obsidian").join("templates.json"))
            .ok()
            .and_then(|text| serde_json::from_slice(&text).ok())
            .unwrap_or_default();
        let usual = Self::default();
        if formats.date_format.is_empty() {
            formats.date_format = usual.date_format;
        }
        if formats.time_format.is_empty() {
            formats.time_format = usual.time_format;
        }
        formats
    }
}

/// What the variables become.
pub struct Values<'a> {
    pub title: &'a str,
    /// When the recording started.
    pub date: Option<DateTime<FixedOffset>>,
    /// The one that `content` takes the place of: `transcript` or `summary`.
    pub variable: &'a str,
    /// Markdown.
    pub content: &'a str,
    /// Of the section with the content, when the template does not say where it goes.
    pub heading: &'a str,
    /// The ones that the note always has, as `name: value`.
    pub properties: &'a [String],
    /// Names of properties that only the app writes, and that the template must not bring.
    pub reserved: &'a [&'a str],
}

pub fn render(template: &str, values: &Values, formats: &Formats) -> String {
    let template = template
        .trim_start_matches('\u{feff}')
        .replace("\r\n", "\n");
    let (properties, body) = split_properties(&template);

    let mut note = "---\n".to_owned();
    let mut is_ours = false;
    for line in properties.lines() {
        // The template may have come from a note that the app wrote. What is inside a property, as
        // the items of a list, goes with it.
        if !line.starts_with([' ', '\t', '-']) {
            is_ours = line
                .split_once(':')
                .is_some_and(|(name, _)| values.reserved.contains(&name));
        }
        if !is_ours {
            note.push_str(&fill_property(line, values, formats));
            note.push('\n');
        }
    }
    note.push_str(&format!("{}\n---\n", values.properties.join("\n")));

    let mut has_content = false;
    note.push_str(&replace(body, |variable, format| {
        has_content |= variable == values.variable;
        value(variable, format, values, formats)
    }));
    if !has_content {
        let end = note.trim_end().len();
        note.truncate(end);
        note.push_str(&format!("\n\n## {}\n\n{}", values.heading, values.content));
    }
    format!("{}\n", note.trim_end())
}

/// The properties, without the lines around them, and the rest. A line that is never closed is
/// part of the text.
fn split_properties(template: &str) -> (&str, &str) {
    let Some(rest) = template.strip_prefix("---\n") else {
        return ("", template);
    };
    let mut start = 0;
    for line in rest.split_inclusive('\n') {
        if line.trim_end() == "---" {
            return (&rest[..start], &rest[start + line.len()..]);
        }
        start += line.len();
    }
    ("", template)
}

/// Keeps the YAML valid whatever the title is.
fn fill_property(line: &str, values: &Values, formats: &Formats) -> String {
    let quoted = serde_json::Value::from(values.title).to_string();
    let is_whole_value = line
        .split_once(':')
        .is_some_and(|(_, value)| value.trim().eq_ignore_ascii_case("{{title}}"))
        || line.trim().eq_ignore_ascii_case("- {{title}}");
    replace(line, |variable, format| match variable {
        "title" if is_whole_value => Some(quoted.clone()),
        // Inside the quotes that the user wrote.
        "title" if line.contains('"') => Some(quoted[1..quoted.len() - 1].to_owned()),
        // Many lines do not fit in a property.
        name if name == values.variable => None,
        _ => value(variable, format, values, formats),
    })
}

fn value(
    variable: &str,
    format: Option<&str>,
    values: &Values,
    formats: &Formats,
) -> Option<String> {
    let date = |usual: &str| {
        values
            .date
            .map(|date| format_date(date, format.unwrap_or(usual)))
            .unwrap_or_default()
    };
    match variable {
        "date" => Some(date(&formats.date_format)),
        // The next two are not in the list on the screen, but the templates of Obsidian have them,
        // and Obsidian only fills what it inserts itself.
        "title" => Some(values.title.to_owned()),
        "time" => Some(date(&formats.time_format)),
        name if name == values.variable => Some(values.content.trim_end().to_owned()),
        _ => None,
    }
}

/// Changes each `{{name}}` and `{{name:format}}`, once: what comes in their place is not read
/// again. Those without a value stay as they are.
fn replace(text: &str, mut value: impl FnMut(&str, Option<&str>) -> Option<String>) -> String {
    let mut filled = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("{{") {
        filled.push_str(&rest[..start]);
        rest = &rest[start..];
        let found = rest.find("}}").and_then(|end| {
            let inside = &rest[2..end];
            let (name, format) = match inside.split_once(':') {
                Some((name, format)) => (name, Some(format.trim())),
                None => (inside, None),
            };
            let format = format.filter(|format| !format.is_empty());
            Some((value(&name.trim().to_lowercase(), format)?, end + 2))
        });
        match found {
            Some((value, end)) => {
                filled.push_str(&value);
                rest = &rest[end..];
            }
            None => {
                filled.push_str("{{");
                rest = &rest[2..];
            }
        }
    }
    filled + rest
}

/// Longest first, so that `MMMM` is not read as two `MM`.
const TOKENS: [&str; 26] = [
    "YYYY", "GGGG", "MMMM", "dddd", "MMM", "ddd", "YY", "MM", "DD", "Do", "dd", "HH", "hh", "mm",
    "ss", "WW", "ZZ", "M", "D", "d", "H", "h", "m", "s", "A", "a",
];

/// In the formats of Moment.js, as in Obsidian. A text between `[]` stays as it is, and so does
/// what is not known.
fn format_date(date: DateTime<FixedOffset>, format: &str) -> String {
    let mut text = String::new();
    let mut rest = format;
    while let Some(first) = rest.chars().next() {
        if let Some((literal, after)) = rest.strip_prefix('[').and_then(|r| r.split_once(']')) {
            text.push_str(literal);
            rest = after;
        } else if let Some(token) = TOKENS.iter().find(|token| rest.starts_with(**token)) {
            text.push_str(&token_value(date, token));
            rest = &rest[token.len()..];
        } else {
            text.push(first);
            rest = &rest[first.len_utf8()..];
        }
    }
    text
}

fn token_value(date: DateTime<FixedOffset>, token: &str) -> String {
    let texts = tr();
    let month = date.month0() as usize;
    let weekday = date.weekday().num_days_from_sunday() as usize;
    let short = |length: usize| texts.weekdays[weekday].chars().take(length).collect();
    let (is_afternoon, hour) = date.hour12();
    match token {
        "YYYY" => date.year().to_string(),
        "YY" => format!("{:02}", date.year() % 100),
        "GGGG" => date.iso_week().year().to_string(),
        "MMMM" => texts.full_months[month].to_owned(),
        "MMM" => texts.months[month].to_owned(),
        "MM" => format!("{:02}", date.month()),
        "M" => date.month().to_string(),
        "DD" => format!("{:02}", date.day()),
        "D" => date.day().to_string(),
        "Do" => texts.ordinal_day(date.day()),
        "dddd" => texts.weekdays[weekday].to_owned(),
        "ddd" => short(3),
        "dd" => short(2),
        "d" => weekday.to_string(),
        "HH" => format!("{:02}", date.hour()),
        "H" => date.hour().to_string(),
        "hh" => format!("{hour:02}"),
        "h" => hour.to_string(),
        "mm" => format!("{:02}", date.minute()),
        "m" => date.minute().to_string(),
        "ss" => format!("{:02}", date.second()),
        "s" => date.second().to_string(),
        "WW" => format!("{:02}", date.iso_week().week()),
        "ZZ" => date.format("%z").to_string(),
        "A" => if is_afternoon { "PM" } else { "AM" }.to_owned(),
        "a" => if is_afternoon { "pm" } else { "am" }.to_owned(),
        other => other.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TRANSCRIPT: &str = "**[0:03] Você:** Use {{date}} aqui.\n";

    fn render_with(template: &str, title: &str) -> String {
        let values = Values {
            title,
            date: DateTime::parse_from_rfc3339("2026-12-22T14:05:09-03:00").ok(),
            variable: "transcript",
            content: TRANSCRIPT,
            heading: "Transcrição",
            properties: &["griska_id: \"a\"".to_owned()],
            reserved: &["griska_id"],
        };
        render(template, &values, &Formats::default())
    }

    fn render_summary(template: &str) -> String {
        let values = Values {
            title: "Pauta",
            date: None,
            variable: "summary",
            content: "Texto.\n",
            heading: "Resumo",
            properties: &["griska_summary_id: \"a\"".to_owned()],
            reserved: &["griska_id", "griska_summary_id", "transcript"],
        };
        render(template, &values, &Formats::default())
    }

    #[test]
    fn fills_the_summary() {
        assert_eq!(
            render_summary("# {{title}}\n\n{{summary}}\n\nFim"),
            "---\ngriska_summary_id: \"a\"\n---\n# Pauta\n\nTexto.\n\nFim\n"
        );
        assert!(render_summary("Olá").ends_with("Olá\n\n## Resumo\n\nTexto.\n"));
    }

    #[test]
    fn the_other_variable_stays_as_it_is() {
        let note = render_summary("---\na: {{summary}}\n---\n{{summary}} {{transcript}}");

        assert!(note.contains("a: {{summary}}\n"), "{note}");
        assert!(note.ends_with("Texto. {{transcript}}\n"), "{note}");
    }

    #[test]
    fn a_reserved_property_goes_with_its_list() {
        let template =
            "---\ntags:\n  - a\ntranscript:\n  - \"[[x]]\"\n- y\nmood: ok\n---\n{{summary}}";

        assert_eq!(
            render_summary(template),
            "---\ntags:\n  - a\nmood: ok\ngriska_summary_id: \"a\"\n---\nTexto.\n"
        );
    }

    #[test]
    fn a_template_never_brings_an_id_of_the_app() {
        let template = "---\ngriska_id: \"b\"\ntranscript: \"[[x]]\"\nmood: ok\n---\n{{summary}}";

        assert_eq!(
            render_summary(template),
            "---\nmood: ok\ngriska_summary_id: \"a\"\n---\nTexto.\n"
        );
    }

    #[test]
    fn fills_a_template_of_obsidian() {
        let template = "**Data**: {{date}} {{time}} - {{date:dddd}}\n**Assunto**: [[]]\n\n---\n";

        assert_eq!(
            render_with(template, "Pauta"),
            "---\ngriska_id: \"a\"\n---\n\
             **Data**: 2026-12-22 14:05 - terça-feira\n**Assunto**: [[]]\n\n---\n\n\
             ## Transcrição\n\n**[0:03] Você:** Use {{date}} aqui.\n"
        );
    }

    #[test]
    fn puts_the_transcript_where_the_template_says() {
        let template = "# {{ Title }}\n\n{{transcript}}\n\n## Decisões\n\n{{other}}\n";

        assert_eq!(
            render_with(template, "Pauta"),
            "---\ngriska_id: \"a\"\n---\n# Pauta\n\n\
             **[0:03] Você:** Use {{date}} aqui.\n\n## Decisões\n\n{{other}}\n"
        );
    }

    #[test]
    fn keeps_the_properties_of_the_template() {
        let template =
            "\u{feff}---\r\ntags:\r\n  - reunião\r\ngriska_id: \"old\"\r\nnome: {{title}}\r\n\
                        outro: \"R: {{title}}\"\r\ndia: {{date}}\r\n---\r\n{{transcript}}";

        assert_eq!(
            render_with(template, "A: \"b\""),
            "---\ntags:\n  - reunião\nnome: \"A: \\\"b\\\"\"\noutro: \"R: A: \\\"b\\\"\"\n\
             dia: 2026-12-22\ngriska_id: \"a\"\n---\n**[0:03] Você:** Use {{date}} aqui.\n"
        );
    }

    #[test]
    fn a_rule_on_top_is_not_a_property() {
        let note = render_with("---\nTexto\n{{transcript}}", "Pauta");

        assert!(
            note.starts_with("---\ngriska_id: \"a\"\n---\n---\nTexto\n"),
            "{note}"
        );
    }

    #[test]
    fn an_empty_template_still_has_the_transcript() {
        assert_eq!(
            render_with("", "Pauta"),
            "---\ngriska_id: \"a\"\n---\n\n## Transcrição\n\n**[0:03] Você:** Use {{date}} aqui.\n"
        );
    }

    #[test]
    fn writes_dates_as_moment_does() {
        let date = DateTime::parse_from_rfc3339("2026-12-02T14:05:09-03:00").unwrap();
        for (format, expected) in [
            ("DD/MM/YYYY", "02/12/2026"),
            ("D [de] MMMM [de] YYYY", "2 de dezembro de 2026"),
            ("ddd, D MMM YY", "qua, 2 dez 26"),
            ("h:mm A", "2:05 PM"),
            ("HH:mm:ss", "14:05:09"),
            ("GGGG-[W]WW", "2026-W49"),
        ] {
            assert_eq!(format_date(date, format), expected, "{format}");
        }
    }

    #[test]
    fn follows_the_formats_of_the_vault() {
        let vault = tempfile::tempdir().unwrap();
        assert_eq!(Formats::of_vault(vault.path()), Formats::default());

        fs::create_dir(vault.path().join(".obsidian")).unwrap();
        let file = vault.path().join(".obsidian").join("templates.json");
        fs::write(
            file,
            r#"{"folder":"T","dateFormat":"","timeFormat":"HH:mm:ss"}"#,
        )
        .unwrap();

        let formats = Formats::of_vault(vault.path());
        assert_eq!(formats.date_format, "YYYY-MM-DD");
        assert_eq!(formats.time_format, "HH:mm:ss");
    }
}
