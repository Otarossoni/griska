//! Summaries by Claude, through the Messages API of Anthropic.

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

const API: &str = "https://api.anthropic.com/v1";
const VERSION: &str = "2026-10-21";

/// In the messages of a request refused for lack of money. It has the same status and type as one
/// that the model cannot answer, so only the message tells them apart.
const UNPAID: [&str; 2] = ["credit balance", "usage limits"];

/// The ones that can follow a schema, newest first.
pub fn list_models(key: &str) -> Result<Vec<ProviderModel>, SummaryError> {
    let answer = AGENT
        // The most that fits in a page.
        .get(format!("{API}/models?limit=1000"))
        .config()
        .timeout_global(Some(LIST_TIMEOUT))
        .build()
        .header("x-api-key", key)
        .header("anthropic-version", VERSION)
        .call();
    let (status, body) = read("Anthropic", answer)?;
    parse_models(status, &body, &Local::now().format("%Y-%m-%d").to_string())
}

pub fn summarize(
    key: &str,
    model: &str,
    title: &str,
    lines: &[Line],
) -> Result<Content, SummaryError> {
    let answer = AGENT
        .post(format!("{API}/messages"))
        .config()
        .timeout_global(Some(ANSWER_TIMEOUT))
        .build()
        .header("x-api-key", key)
        .header("anthropic-version", VERSION)
        .header("Content-Type", "application/json")
        .send(request_body(model, title, lines).to_string());
    let (status, body) = read("Anthropic", answer)?;
    parse_answer(status, &body)
}

fn request_body(model: &str, title: &str, lines: &[Line]) -> Value {
    json!({
        "model": model,
        "max_tokens": MAX_OUTPUT_TOKENS,
        "system": INSTRUCTIONS,
        "messages": [{ "role": "user", "content": input(title, lines) }],
        "output_config": { "format": { "type": "json_schema", "schema": schema() } },
    })
}

fn parse_answer(status: u16, body: &[u8]) -> Result<Content, SummaryError> {
    check(status, body)?;
    let answer: Value = serde_json::from_slice(body).map_err(|_| SummaryError::BadAnswer)?;
    match answer["stop_reason"].as_str() {
        Some("end_turn") => {}
        Some("refusal") => return Err(SummaryError::Refused),
        _ => return Err(SummaryError::BadAnswer),
    }
    // What the model thinks comes in blocks of another type.
    let blocks = answer["content"].as_array().into_iter().flatten();
    let text = blocks
        .filter(|block| block["type"] == "text")
        .filter_map(|block| block["text"].as_str())
        .next_back();
    parse_content(text.unwrap_or_default())
}

/// `today` is `YYYY-MM-DD`.
fn parse_models(status: u16, body: &[u8], today: &str) -> Result<Vec<ProviderModel>, SummaryError> {
    #[derive(Deserialize)]
    struct Listed {
        id: String,
        #[serde(default)]
        capabilities: Value,
        /// RFC 3339. The model may still be there after it.
        #[serde(default)]
        retires_at: Option<String>,
    }
    #[derive(Deserialize)]
    struct List {
        data: Vec<Listed>,
    }

    check(status, body).map_err(|error| match error {
        // No model was asked, so what is wrong is the account or the key.
        SummaryError::ModelUnfit => SummaryError::InvalidKey,
        SummaryError::ModelGone => SummaryError::Other,
        error => error,
    })?;
    let list: List = serde_json::from_slice(body).map_err(|_| SummaryError::Other)?;
    Ok(list
        .data
        .into_iter()
        // One that says nothing stays: it is tested when chosen.
        .filter(|model| model.capabilities["structured_outputs"]["supported"] != false)
        .map(|model| ProviderModel {
            id: model.id,
            shutdown_date: model
                .retires_at
                .and_then(|date| date.get(..10).map(str::to_owned))
                .filter(|date| date.as_str() > today),
        })
        .collect())
}

fn check(status: u16, body: &[u8]) -> Result<(), SummaryError> {
    if status == 200 {
        return Ok(());
    }
    let answer: Value = serde_json::from_slice(body).unwrap_or_default();
    let error = &answer["error"];
    let code = &error["details"]["error_code"];
    eprintln!(
        "Anthropic answered with status {status}, code {}, type {}",
        name_of(code),
        name_of(&error["type"]),
    );
    let message = error["message"].as_str().unwrap_or_default();
    let is_unpaid = UNPAID.iter().any(|text| message.contains(text));
    Err(match status {
        400 if is_unpaid => SummaryError::NoCredit,
        400 => SummaryError::ModelUnfit,
        401 => SummaryError::InvalidKey,
        402 => SummaryError::NoCredit,
        403 if error["type"] == "permission_error" => SummaryError::InvalidKey,
        403 => SummaryError::Country,
        // Also for a model that the account cannot use.
        404 => SummaryError::ModelGone,
        429 if code == "enforced_spend_limit_reached" => SummaryError::NoCredit,
        // 529 is for too many requests of everyone.
        429 | 529 => SummaryError::TooManyRequests,
        _ => SummaryError::Other,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::TrackKind;

    fn answer(stop_reason: &str, content: Value) -> Vec<u8> {
        json!({ "type": "message", "stop_reason": stop_reason, "content": content })
            .to_string()
            .into_bytes()
    }

    fn text(text: &str) -> Value {
        json!({ "type": "text", "text": text })
    }

    #[test]
    fn sends_only_what_is_needed() {
        let line = Line {
            kind: TrackKind::Microphone,
            start: 4321.0,
            end: 4322.0,
            text: "Bom dia.".into(),
        };
        let body = request_body("m-1", "Pauta", &[line]);

        assert_eq!(body["model"], "m-1");
        assert_eq!(body["system"], INSTRUCTIONS);
        assert_eq!(body["output_config"]["format"]["type"], "json_schema");
        assert_eq!(body["output_config"]["format"]["schema"], schema());
        assert_eq!(
            body["messages"],
            json!([{
                "role": "user",
                "content": "Title: Pauta\n\nTranscript:\nRecorder: Bom dia.",
            }])
        );
        let mut keys: Vec<_> = body.as_object().unwrap().keys().cloned().collect();
        keys.sort();
        assert_eq!(
            keys,
            ["max_tokens", "messages", "model", "output_config", "system"]
        );
    }

    #[test]
    fn reads_the_answer() {
        let body = answer(
            "end_turn",
            json!([
                { "type": "thinking", "thinking": "", "signature": "x" },
                text(r#"{"overview":"Texto.","sections":[{"title":"Decisões","paragraphs":[],"bullets":["Lançar"]}]}"#),
            ]),
        );

        let content = parse_answer(200, &body).unwrap();

        assert_eq!(content.overview, "Texto.");
        assert_eq!(content.sections[0].bullets, ["Lançar"]);
    }

    #[test]
    fn says_what_went_wrong() {
        let error = |kind: &str, message: &str, code: Option<&str>| {
            json!({ "type": "error", "error": {
                "type": kind,
                "message": format!("{message} sk-secret"),
                "details": code.map(|code| json!({ "error_code": code })),
            } })
            .to_string()
            .into_bytes()
        };
        let invalid = |message| error("invalid_request_error", message, None);
        let limited = |code| error("rate_limit_error", "", code);
        let good = r#"{"overview":"Texto.","sections":[]}"#;
        for (status, body, expected) in [
            (400, invalid("prompt is too long"), SummaryError::ModelUnfit),
            (
                400,
                invalid("Your credit balance is too low to access the Anthropic API."),
                SummaryError::NoCredit,
            ),
            (
                400,
                invalid("You have reached your specified API usage limits."),
                SummaryError::NoCredit,
            ),
            (
                400,
                invalid("You have reached your specified workspace API usage limits."),
                SummaryError::NoCredit,
            ),
            (
                401,
                error("authentication_error", "", None),
                SummaryError::InvalidKey,
            ),
            (
                402,
                error("billing_error", "", None),
                SummaryError::NoCredit,
            ),
            (
                403,
                error("permission_error", "", None),
                SummaryError::InvalidKey,
            ),
            (403, b"<html>".to_vec(), SummaryError::Country),
            (
                404,
                error("not_found_error", "", None),
                SummaryError::ModelGone,
            ),
            (429, limited(None), SummaryError::TooManyRequests),
            (
                429,
                limited(Some("ramp_limit_exceeded")),
                SummaryError::TooManyRequests,
            ),
            (
                429,
                limited(Some("enforced_spend_limit_reached")),
                SummaryError::NoCredit,
            ),
            (500, error("api_error", "", None), SummaryError::Other),
            (
                529,
                error("overloaded_error", "", None),
                SummaryError::TooManyRequests,
            ),
            (200, answer("refusal", json!([])), SummaryError::Refused),
            (
                200,
                answer("max_tokens", json!([text(good)])),
                SummaryError::BadAnswer,
            ),
            (
                200,
                answer("schema_enforcement_failed", json!([])),
                SummaryError::BadAnswer,
            ),
            (200, answer("end_turn", json!([])), SummaryError::BadAnswer),
            (200, b"<html>".to_vec(), SummaryError::BadAnswer),
        ] {
            let got = parse_answer(status, &body).unwrap_err();
            assert_eq!(got, expected, "{status} {}", String::from_utf8_lossy(&body));
            assert!(!format!("{got:?} {}", got.message("m-1")).contains("sk-secret"));
        }
    }

    #[test]
    fn lists_the_models_that_can_follow_a_schema() {
        let can = |supported: bool| json!({ "structured_outputs": { "supported": supported } });
        let body = json!({ "data": [
            { "id": "new", "capabilities": can(true), "retires_at": null },
            { "id": "leaving", "capabilities": can(true), "retires_at": "2027-01-14T00:00:00Z" },
            { "id": "overdue", "capabilities": can(true), "retires_at": "2026-12-01T00:00:00Z" },
            { "id": "old", "capabilities": can(false) },
            { "id": "unknown", "capabilities": null },
        ] });

        let models = parse_models(200, body.to_string().as_bytes(), "2026-12-22").unwrap();

        let shown: Vec<_> = models
            .iter()
            .map(|model| (model.id.as_str(), model.shutdown_date.as_deref()))
            .collect();
        assert_eq!(
            shown,
            [
                ("new", None),
                ("leaving", Some("2027-01-14")),
                ("overdue", None),
                ("unknown", None),
            ]
        );
    }

    #[test]
    fn a_list_that_fails_never_blames_a_model() {
        for (status, expected) in [
            (400, SummaryError::InvalidKey),
            (401, SummaryError::InvalidKey),
            (404, SummaryError::Other),
        ] {
            assert_eq!(
                parse_models(status, b"", "2026-12-22").unwrap_err(),
                expected
            );
        }
    }
}
