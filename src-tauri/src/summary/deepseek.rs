//! Summaries by DeepSeek, through its Responses API.

use serde::Deserialize;
use serde_json::{json, Value};

use super::{
    common::{
        input, name_of, parse_content, read, schema, AGENT, ANSWER_TIMEOUT, INSTRUCTIONS,
        LIST_TIMEOUT, MAX_OUTPUT_TOKENS,
    },
    Content, ProviderModel, SummaryError,
};
use crate::transcription::transcript::Line;

const API: &str = "https://api.deepseek.com";

/// The ones that write text, in the order of the API, which does not say how old they are.
pub fn list_models(key: &str) -> Result<Vec<ProviderModel>, SummaryError> {
    let answer = AGENT
        .get(format!("{API}/models"))
        .config()
        .timeout_global(Some(LIST_TIMEOUT))
        .build()
        .header("Authorization", format!("Bearer {key}"))
        .call();
    let (status, body) = read("DeepSeek", answer)?;
    parse_models(status, &body)
}

pub fn summarize(
    key: &str,
    model: &str,
    title: &str,
    lines: &[Line],
) -> Result<Content, SummaryError> {
    let answer = AGENT
        .post(format!("{API}/responses"))
        .config()
        .timeout_global(Some(ANSWER_TIMEOUT))
        .build()
        .header("Authorization", format!("Bearer {key}"))
        .header("Content-Type", "application/json")
        .send(request_body(model, title, lines).to_string());
    let (status, body) = read("DeepSeek", answer)?;
    parse_answer(status, &body)
}

fn request_body(model: &str, title: &str, lines: &[Line]) -> Value {
    json!({
        "model": model,
        "max_output_tokens": MAX_OUTPUT_TOKENS,
        // By default it thinks more, which costs more and may leave no room for the answer.
        "reasoning": { "effort": "low" },
        "instructions": INSTRUCTIONS,
        "input": input(title, lines),
        "text": { "format": {
            "type": "json_schema",
            "name": "summary",
            "schema": schema(),
        } },
    })
}

fn parse_answer(status: u16, body: &[u8]) -> Result<Content, SummaryError> {
    check(status, body)?;
    let answer: Value = serde_json::from_slice(body).map_err(|_| SummaryError::BadAnswer)?;
    if answer["incomplete_details"]["reason"] == "content_filter" {
        return Err(SummaryError::Refused);
    }
    if answer["status"] != "completed" {
        return Err(SummaryError::BadAnswer);
    }
    let items = answer["output"].as_array().into_iter().flatten();
    let text: String = items
        .filter(|item| item["type"] == "message")
        .filter_map(|item| item["content"].as_array())
        .flatten()
        .filter(|part| part["type"] == "output_text")
        .filter_map(|part| part["text"].as_str())
        .collect();
    parse_content(&text)
}

fn parse_models(status: u16, body: &[u8]) -> Result<Vec<ProviderModel>, SummaryError> {
    #[derive(Deserialize)]
    struct Listed {
        id: String,
        #[serde(default)]
        output_modalities: Option<Vec<String>>,
    }
    #[derive(Deserialize)]
    struct List {
        data: Vec<Listed>,
    }

    check(status, body)?;
    let list: List = serde_json::from_slice(body).map_err(|_| SummaryError::Other)?;
    Ok(list
        .data
        .into_iter()
        .filter(|model| {
            let kinds = model.output_modalities.as_ref();
            kinds.is_none_or(|kinds| kinds.iter().any(|kind| kind == "text"))
        })
        .map(|model| ProviderModel {
            id: model.id,
            shutdown_date: None,
        })
        .collect())
}

fn check(status: u16, body: &[u8]) -> Result<(), SummaryError> {
    if status == 200 {
        return Ok(());
    }
    let answer: Value = serde_json::from_slice(body).unwrap_or_default();
    eprintln!(
        "DeepSeek answered with status {status}, code {}, type {}",
        name_of(&answer["error"]["code"]),
        name_of(&answer["error"]["type"]),
    );
    Err(match status {
        400 | 422 => SummaryError::ModelUnfit,
        401 => SummaryError::InvalidKey,
        402 => SummaryError::NoCredit,
        404 => SummaryError::ModelGone,
        429 | 503 => SummaryError::TooManyRequests,
        _ => SummaryError::Other,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::TrackKind;

    fn answer(text: &str) -> Vec<u8> {
        json!({
            "status": "completed",
            "output": [
                { "type": "reasoning", "content": [{ "type": "reasoning_text", "text": "Hmm" }] },
                { "type": "message", "content": [{ "type": "output_text", "text": text }] },
            ],
        })
        .to_string()
        .into_bytes()
    }

    #[test]
    fn sends_only_what_is_needed() {
        let lines = [Line {
            kind: TrackKind::Microphone,
            start: 4321.0,
            end: 4322.0,
            text: "Bom dia.".into(),
        }];

        assert_eq!(
            request_body("m-1", "Pauta", &lines),
            json!({
                "model": "m-1",
                "max_output_tokens": MAX_OUTPUT_TOKENS,
                "reasoning": { "effort": "low" },
                "instructions": INSTRUCTIONS,
                "input": input("Pauta", &lines),
                "text": { "format": {
                    "type": "json_schema",
                    "name": "summary",
                    "schema": schema(),
                } },
            })
        );
    }

    #[test]
    fn reads_the_answer_without_what_was_thought() {
        let body = answer(
            r#"{"overview":"Texto.","sections":[{"title":"Decisões","paragraphs":[],"bullets":["Lançar"]}]}"#,
        );

        let content = parse_answer(200, &body).unwrap();

        assert_eq!(content.overview, "Texto.");
        assert_eq!(content.sections[0].bullets, ["Lançar"]);
    }

    #[test]
    fn says_what_went_wrong() {
        let error = br#"{"error":{"code":"sk-secret","type":"x","message":"sk-secret"}}"#.to_vec();
        let incomplete = |reason: &str| {
            json!({ "status": "incomplete", "incomplete_details": { "reason": reason }, "output": [] })
                .to_string()
                .into_bytes()
        };
        for (status, body, expected) in [
            (400, error.clone(), SummaryError::ModelUnfit),
            (401, error.clone(), SummaryError::InvalidKey),
            (402, error.clone(), SummaryError::NoCredit),
            (404, error.clone(), SummaryError::ModelGone),
            (422, error.clone(), SummaryError::ModelUnfit),
            (429, b"<html>".to_vec(), SummaryError::TooManyRequests),
            (503, error.clone(), SummaryError::TooManyRequests),
            (500, error, SummaryError::Other),
            (200, incomplete("content_filter"), SummaryError::Refused),
            (
                200,
                incomplete("max_output_tokens"),
                SummaryError::BadAnswer,
            ),
            (200, answer(""), SummaryError::BadAnswer),
            // The API does not promise to follow the schema.
            (
                200,
                answer(r#"{"summary":"Texto."}"#),
                SummaryError::BadAnswer,
            ),
            (200, b"<html>".to_vec(), SummaryError::BadAnswer),
        ] {
            let got = parse_answer(status, &body).unwrap_err();
            assert_eq!(got, expected, "{status} {}", String::from_utf8_lossy(&body));
            assert!(!format!("{got:?} {}", got.message("m-1")).contains("sk-secret"));
        }
    }

    #[test]
    fn lists_the_models_that_write_text() {
        let body = json!({ "object": "list", "data": [
            { "id": "b", "output_modalities": ["text"] },
            { "id": "speech", "output_modalities": ["audio"] },
            { "id": "a" },
            { "id": "c", "output_modalities": null },
        ] })
        .to_string();

        let models = parse_models(200, body.as_bytes()).unwrap();

        let ids: Vec<_> = models.iter().map(|model| model.id.as_str()).collect();
        assert_eq!(ids, ["b", "a", "c"]);
        assert_eq!(
            parse_models(401, b"").unwrap_err(),
            SummaryError::InvalidKey
        );
    }
}
