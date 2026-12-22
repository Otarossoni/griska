//! Summaries by OpenAI, through its Responses API.

use std::cmp::Reverse;

use chrono::Local;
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

const API: &str = "https://api.openai.com/v1";

/// In the names of models that do not write text. The list of the API does not say what each one
/// does. This only hides: a model with a new name always shows up.
const OTHER_KINDS: [&str; 10] = [
    "image",
    "tts",
    "audio",
    "transcribe",
    "whisper",
    "realtime",
    "embedding",
    "moderation",
    "sora",
    "dall-e",
];

/// The ones that seem to write text, newest first.
pub fn list_models(key: &str) -> Result<Vec<ProviderModel>, SummaryError> {
    let answer = AGENT
        .get(format!("{API}/models"))
        .config()
        .timeout_global(Some(LIST_TIMEOUT))
        .build()
        .header("Authorization", format!("Bearer {key}"))
        .call();
    let (status, body) = read("OpenAI", answer)?;
    parse_models(status, &body, &Local::now().format("%Y-%m-%d").to_string())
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
    let (status, body) = read("OpenAI", answer)?;
    parse_answer(status, &body)
}

fn request_body(model: &str, title: &str, lines: &[Line]) -> Value {
    json!({
        "model": model,
        "store": false,
        "max_output_tokens": MAX_OUTPUT_TOKENS,
        "instructions": INSTRUCTIONS,
        "input": input(title, lines),
        "text": { "format": {
            "type": "json_schema",
            "name": "summary",
            "strict": true,
            "schema": schema(),
        } },
    })
}

fn parse_answer(status: u16, body: &[u8]) -> Result<Content, SummaryError> {
    check(status, body)?;
    let answer: Value = serde_json::from_slice(body).map_err(|_| SummaryError::BadAnswer)?;
    if answer["status"] != "completed" {
        return Err(SummaryError::BadAnswer);
    }
    let parts = || {
        let items = answer["output"].as_array().into_iter().flatten();
        items
            .filter(|item| item["type"] == "message")
            .filter_map(|item| item["content"].as_array())
            .flatten()
    };
    if parts().any(|part| part["type"] == "refusal") {
        return Err(SummaryError::Refused);
    }
    let text: String = parts()
        .filter(|part| part["type"] == "output_text")
        .filter_map(|part| part["text"].as_str())
        .collect();
    parse_content(&text)
}

/// `today` is `YYYY-MM-DD`.
fn parse_models(status: u16, body: &[u8], today: &str) -> Result<Vec<ProviderModel>, SummaryError> {
    #[derive(Deserialize)]
    struct Listed {
        id: String,
        #[serde(default)]
        created: i64,
        #[serde(default)]
        shutdown_date: Option<String>,
    }
    #[derive(Deserialize)]
    struct List {
        data: Vec<Listed>,
    }

    check(status, body)?;
    let mut list: List = serde_json::from_slice(body).map_err(|_| SummaryError::Other)?;
    list.data.retain(|model| {
        let name = model.id.to_lowercase();
        let is_text = !OTHER_KINDS.iter().any(|kind| name.contains(kind));
        is_text
            && model
                .shutdown_date
                .as_deref()
                .is_none_or(|date| date > today)
    });
    list.data
        .sort_by(|a, b| (Reverse(a.created), &a.id).cmp(&(Reverse(b.created), &b.id)));
    Ok(list
        .data
        .into_iter()
        .map(|model| ProviderModel {
            id: model.id,
            shutdown_date: model.shutdown_date,
        })
        .collect())
}

fn check(status: u16, body: &[u8]) -> Result<(), SummaryError> {
    if status == 200 {
        return Ok(());
    }
    let answer: Value = serde_json::from_slice(body).unwrap_or_default();
    let code = answer["error"]["code"].as_str().unwrap_or_default();
    eprintln!(
        "OpenAI answered with status {status}, code {}, type {}",
        name_of(&answer["error"]["code"]),
        name_of(&answer["error"]["type"]),
    );
    let is_unpaid = answer["error"]["type"] == "insufficient_quota"
        || code == "insufficient_quota"
        || code == "credit_balance_exhausted"
        || (code.ends_with("_limit_exceeded") && code != "rate_limit_exceeded");
    Err(match status {
        // Also for a model that the project of the key cannot use.
        _ if code == "model_not_found" => SummaryError::ModelGone,
        400 => SummaryError::ModelUnfit,
        401 => SummaryError::InvalidKey,
        403 => SummaryError::Country,
        429 if is_unpaid => SummaryError::NoCredit,
        429 => SummaryError::TooManyRequests,
        _ => SummaryError::Other,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::TrackKind;

    fn lines() -> Vec<Line> {
        let line = |kind, text: &str| Line {
            kind,
            start: 4321.0,
            end: 4322.0,
            text: text.into(),
        };
        vec![
            line(TrackKind::Microphone, "Bom dia."),
            line(TrackKind::System, "Vamos lançar."),
        ]
    }

    /// An answer with `content` in its message.
    fn answer(content: Value) -> Vec<u8> {
        json!({
            "status": "completed",
            "output": [
                { "type": "reasoning", "summary": [] },
                { "type": "message", "content": content },
            ],
        })
        .to_string()
        .into_bytes()
    }

    fn text(text: &str) -> Value {
        json!({ "type": "output_text", "text": text })
    }

    #[test]
    fn sends_only_what_is_needed() {
        let body = request_body("m-1", "Pauta", &lines());

        assert_eq!(body["model"], "m-1");
        assert_eq!(body["store"], false);
        assert_eq!(body["text"]["format"]["type"], "json_schema");
        assert_eq!(body["text"]["format"]["strict"], true);
        let input = body["input"].as_str().unwrap();
        for sent in ["Pauta", "Recorder: Bom dia.", "Others: Vamos lançar."] {
            assert!(input.contains(sent), "{input}");
        }
        assert!(!body.to_string().contains("4321"));
        let mut keys: Vec<_> = body.as_object().unwrap().keys().cloned().collect();
        keys.sort();
        assert_eq!(
            keys,
            [
                "input",
                "instructions",
                "max_output_tokens",
                "model",
                "store",
                "text"
            ]
        );
    }

    #[test]
    fn says_who_is_who() {
        let body = request_body("m-1", "Pauta", &lines());
        let instructions = body["instructions"].as_str().unwrap();

        assert!(instructions.contains("\"Recorder\" is the person who recorded"));
        assert!(instructions.contains("\"Others\" may be several people"));
        // Whoever reads an exported summary would take a "you" for themselves.
        assert!(instructions.contains("Never address the reader"));
        assert!(!body.to_string().contains("Você"));
    }

    #[test]
    fn every_object_of_the_schema_is_closed() {
        fn check(schema: &Value) -> usize {
            let mut objects = 0;
            if schema["type"] == "object" {
                objects += 1;
                assert_eq!(schema["additionalProperties"], false);
                let properties = schema["properties"].as_object().unwrap();
                let required = schema["required"].as_array().unwrap();
                assert_eq!(required.len(), properties.len());
                for name in properties.keys() {
                    assert!(required.contains(&json!(name)), "{name}");
                }
                objects += properties.values().map(check).sum::<usize>();
            }
            if schema["type"] == "array" {
                objects += check(&schema["items"]);
            }
            objects
        }

        let body = request_body("m-1", "Pauta", &lines());

        assert_eq!(check(&body["text"]["format"]["schema"]), 2);
    }

    #[test]
    fn reads_the_answer() {
        let body = answer(json!([
            text(r#"{"overview":"Texto.","sections":[{"title":"Decisões","#),
            text(
                r#""paragraphs":[],"bullets":["Lançar"]},{"title":"Vazia","paragraphs":[],"bullets":[" "]}]}"#
            ),
        ]));

        let content = parse_answer(200, &body).unwrap();

        assert_eq!(content.overview, "Texto.");
        assert_eq!(content.sections.len(), 1);
        assert_eq!(content.sections[0].bullets, ["Lançar"]);
    }

    #[test]
    fn says_what_went_wrong() {
        let error = |code: &str, kind: &str| {
            json!({ "error": { "code": code, "type": kind, "message": "sk-secret" } })
                .to_string()
                .into_bytes()
        };
        let any = error("", "");
        for (status, body, expected) in [
            (401, any.clone(), SummaryError::InvalidKey),
            (403, any.clone(), SummaryError::Country),
            (404, error("model_not_found", ""), SummaryError::ModelGone),
            (404, any.clone(), SummaryError::Other),
            (403, error("model_not_found", ""), SummaryError::ModelGone),
            (400, error("model_not_found", ""), SummaryError::ModelGone),
            (400, any.clone(), SummaryError::ModelUnfit),
            (
                429,
                error("x", "insufficient_quota"),
                SummaryError::NoCredit,
            ),
            (
                429,
                error("credit_balance_exhausted", ""),
                SummaryError::NoCredit,
            ),
            (
                429,
                error("project_spend_limit_exceeded", ""),
                SummaryError::NoCredit,
            ),
            (
                429,
                error("rate_limit_exceeded", ""),
                SummaryError::TooManyRequests,
            ),
            (429, b"<html>".to_vec(), SummaryError::TooManyRequests),
            (500, any, SummaryError::Other),
            (
                200,
                answer(json!([{ "type": "refusal", "refusal": "no" }])),
                SummaryError::Refused,
            ),
            (200, answer(json!([text("{")])), SummaryError::BadAnswer),
            (
                200,
                answer(json!([text(r#"{"overview":" ","sections":[]}"#)])),
                SummaryError::BadAnswer,
            ),
            (
                200,
                br#"{"status":"incomplete","output":[]}"#.to_vec(),
                SummaryError::BadAnswer,
            ),
            (200, b"<html>".to_vec(), SummaryError::BadAnswer),
        ] {
            let got = parse_answer(status, &body).unwrap_err();
            assert_eq!(got, expected, "{status} {}", String::from_utf8_lossy(&body));
            assert!(!format!("{got:?} {}", got.message("m-1")).contains("sk-secret"));
        }
    }

    fn listed(models: Value) -> Vec<String> {
        let body = json!({ "object": "list", "data": models }).to_string();
        parse_models(200, body.as_bytes(), "2026-12-22")
            .unwrap()
            .into_iter()
            .map(|model| model.id)
            .collect()
    }

    #[test]
    fn lists_the_newest_first() {
        assert_eq!(
            listed(json!([
                { "id": "old", "created": 1 },
                { "id": "new", "created": 3, "shutdown_date": null },
                { "id": "gone", "created": 4, "shutdown_date": "2026-12-22" },
                { "id": "leaving", "created": 2, "shutdown_date": "2027-01-14" },
            ])),
            ["new", "leaving", "old"]
        );
        assert_eq!(
            parse_models(401, b"", "2026-12-22").unwrap_err(),
            SummaryError::InvalidKey
        );
    }

    #[test]
    fn hides_the_models_that_are_not_of_text() {
        let ids = [
            "gpt-image-2",
            "gpt-4o-mini-tts",
            "gpt-audio",
            "gpt-4o-transcribe",
            "whisper-1",
            "gpt-realtime",
            "text-embedding-3-small",
            "omni-moderation-latest",
            "sora-2",
            "dall-e-3",
            "a-new-name",
            "gpt-6-luna",
        ];
        let models: Vec<_> = ids
            .iter()
            .map(|id| json!({ "id": id, "created": 1 }))
            .collect();

        assert_eq!(listed(json!(models)), ["a-new-name", "gpt-6-luna"]);
    }
}
