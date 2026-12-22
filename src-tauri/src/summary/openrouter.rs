//! Summaries through OpenRouter, which passes each request to a company that runs the model.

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

const API: &str = "https://openrouter.ai/api/v1";

/// The ones that can follow a schema, newest first.
pub fn list_models(key: &str) -> Result<Vec<ProviderModel>, SummaryError> {
    let answer = AGENT
        // Without `/user`, it would take any key.
        .get(format!("{API}/models/user"))
        .config()
        .timeout_global(Some(LIST_TIMEOUT))
        .build()
        .header("Authorization", format!("Bearer {key}"))
        .call();
    let (status, body) = read("OpenRouter", answer)?;
    parse_models(status, &body, &Local::now().format("%Y-%m-%d").to_string())
}

pub fn summarize(
    key: &str,
    model: &str,
    title: &str,
    lines: &[Line],
) -> Result<Content, SummaryError> {
    let answer = AGENT
        .post(format!("{API}/chat/completions"))
        .config()
        .timeout_global(Some(ANSWER_TIMEOUT))
        .build()
        .header("Authorization", format!("Bearer {key}"))
        .header("Content-Type", "application/json")
        .send(request_body(model, title, lines).to_string());
    let (status, body) = read("OpenRouter", answer)?;
    parse_answer(status, &body)
}

fn request_body(model: &str, title: &str, lines: &[Line]) -> Value {
    json!({
        "model": model,
        "max_tokens": MAX_OUTPUT_TOKENS,
        "reasoning": { "effort": "low" },
        // Only companies that do not keep the conversation nor train with it.
        "provider": { "data_collection": "deny" },
        "messages": [
            { "role": "system", "content": INSTRUCTIONS },
            { "role": "user", "content": input(title, lines) },
        ],
        "response_format": {
            "type": "json_schema",
            "json_schema": { "name": "summary", "strict": true, "schema": schema() },
        },
    })
}

fn parse_answer(status: u16, body: &[u8]) -> Result<Content, SummaryError> {
    let answer: Value = serde_json::from_slice(body).unwrap_or_default();
    let choice = &answer["choices"][0];
    // One that happens while the model writes comes with status 200.
    for error in [&answer["error"], &choice["error"]] {
        if !error.is_null() {
            let code = error["code"].as_u64().and_then(|code| code.try_into().ok());
            return Err(explain(code.unwrap_or(status), error));
        }
    }
    if status != 200 {
        return Err(explain(status, &Value::Null));
    }
    let message = &choice["message"];
    let has_refusal = message["refusal"]
        .as_str()
        .is_some_and(|text| !text.is_empty());
    if has_refusal || choice["finish_reason"] == "content_filter" {
        return Err(SummaryError::Refused);
    }
    if choice["finish_reason"] != "stop" {
        return Err(SummaryError::BadAnswer);
    }
    parse_content(message["content"].as_str().unwrap_or_default())
}

/// `today` is `YYYY-MM-DD`.
fn parse_models(status: u16, body: &[u8], today: &str) -> Result<Vec<ProviderModel>, SummaryError> {
    #[derive(Deserialize)]
    struct Architecture {
        output_modalities: Vec<String>,
    }
    #[derive(Deserialize)]
    struct Listed {
        id: String,
        #[serde(default)]
        created: i64,
        architecture: Architecture,
        #[serde(default)]
        supported_parameters: Vec<String>,
        /// Without it, the model is taken as one that answers right away.
        #[serde(default)]
        endpoints: Option<Vec<String>>,
        #[serde(default)]
        expiration_date: Option<String>,
    }
    #[derive(Deserialize)]
    struct List {
        data: Vec<Listed>,
    }

    if status != 200 {
        let answer: Value = serde_json::from_slice(body).unwrap_or_default();
        return Err(match explain(status, &answer["error"]) {
            _ if status == 403 => SummaryError::InvalidKey,
            error => error,
        });
    }
    let mut list: List = serde_json::from_slice(body).map_err(|_| SummaryError::Other)?;
    list.data.retain(|model| {
        let has = |list: &[String], name: &str| list.iter().any(|item| item == name);
        // The others only work in batches, which take hours.
        let is_direct = model
            .endpoints
            .as_ref()
            .is_none_or(|paths| has(paths, "/api/v1/chat/completions"));
        is_direct
            && model.architecture.output_modalities == ["text"]
            && has(&model.supported_parameters, "structured_outputs")
    });
    list.data
        .sort_by(|a, b| (Reverse(a.created), &a.id).cmp(&(Reverse(b.created), &b.id)));
    Ok(list
        .data
        .into_iter()
        .map(|model| ProviderModel {
            id: model.id,
            shutdown_date: model.expiration_date.filter(|date| date.as_str() > today),
        })
        .collect())
}

fn explain(status: u16, error: &Value) -> SummaryError {
    let kind = &error["metadata"]["error_type"];
    let limit = &error["metadata"]["limit_source"];
    eprintln!(
        "OpenRouter answered with status {status}, type {}, limit {}",
        name_of(kind),
        name_of(limit),
    );
    match status {
        401 => SummaryError::InvalidKey,
        // There is credit, but it is held by other requests.
        402 if limit == "openrouter_in_flight_budget" => SummaryError::TooManyRequests,
        402 => SummaryError::NoCredit,
        429 => SummaryError::TooManyRequests,
        503 if kind == "provider_overloaded" => SummaryError::TooManyRequests,
        404 | 503 => SummaryError::NoHost,
        400 | 403 => SummaryError::ModelUnfit,
        _ => SummaryError::Other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::TrackKind;

    fn answer(choice: Value) -> Vec<u8> {
        json!({ "choices": [choice] }).to_string().into_bytes()
    }

    fn said(text: &str) -> Vec<u8> {
        answer(json!({ "finish_reason": "stop", "message": { "content": text, "refusal": null } }))
    }

    #[test]
    fn sends_only_what_is_needed_and_only_to_who_does_not_collect_it() {
        let lines = [Line {
            kind: TrackKind::Microphone,
            start: 4321.0,
            end: 4322.0,
            text: "Bom dia.".into(),
        }];

        assert_eq!(
            request_body("a/m-1", "Pauta", &lines),
            json!({
                "model": "a/m-1",
                "max_tokens": MAX_OUTPUT_TOKENS,
                "reasoning": { "effort": "low" },
                "provider": { "data_collection": "deny" },
                "messages": [
                    { "role": "system", "content": INSTRUCTIONS },
                    { "role": "user", "content": input("Pauta", &lines) },
                ],
                "response_format": {
                    "type": "json_schema",
                    "json_schema": { "name": "summary", "strict": true, "schema": schema() },
                },
            })
        );
    }

    #[test]
    fn reads_the_answer() {
        let body = said(
            r#"{"overview":"Texto.","sections":[{"title":"Decisões","paragraphs":[],"bullets":["Lançar"]}]}"#,
        );

        let content = parse_answer(200, &body).unwrap();

        assert_eq!(content.overview, "Texto.");
        assert_eq!(content.sections[0].bullets, ["Lançar"]);
    }

    #[test]
    fn says_what_went_wrong() {
        let error = |code: u16, metadata: Value| json!({ "code": code, "message": "sk-secret", "metadata": metadata });
        let whole = |code: u16, metadata: Value| {
            json!({ "error": error(code, metadata) })
                .to_string()
                .into_bytes()
        };
        let plain = |code: u16| (code, whole(code, Value::Null));
        for ((status, body), expected) in [
            (plain(400), SummaryError::ModelUnfit),
            (plain(401), SummaryError::InvalidKey),
            (plain(402), SummaryError::NoCredit),
            (
                (
                    402,
                    whole(
                        402,
                        json!({ "limit_source": "openrouter_in_flight_budget" }),
                    ),
                ),
                SummaryError::TooManyRequests,
            ),
            (plain(403), SummaryError::ModelUnfit),
            (plain(404), SummaryError::NoHost),
            (plain(429), SummaryError::TooManyRequests),
            (plain(503), SummaryError::NoHost),
            (
                (
                    503,
                    whole(503, json!({ "error_type": "provider_overloaded" })),
                ),
                SummaryError::TooManyRequests,
            ),
            (plain(502), SummaryError::Other),
            ((502, b"<html>".to_vec()), SummaryError::Other),
            // Errors that come after the model started.
            (
                (200, whole(429, Value::Null)),
                SummaryError::TooManyRequests,
            ),
            (
                (
                    200,
                    answer(json!({ "finish_reason": "error", "error": error(402, Value::Null) })),
                ),
                SummaryError::NoCredit,
            ),
            (
                (
                    200,
                    br#"{"error":{"code":"x","message":"sk-secret"}}"#.to_vec(),
                ),
                SummaryError::Other,
            ),
            (
                (200, answer(json!({ "finish_reason": "content_filter" }))),
                SummaryError::Refused,
            ),
            (
                (
                    200,
                    answer(json!({ "finish_reason": "stop", "message": { "refusal": "no" } })),
                ),
                SummaryError::Refused,
            ),
            (
                (
                    200,
                    answer(json!({ "finish_reason": "length", "message": { "content": "" } })),
                ),
                SummaryError::BadAnswer,
            ),
            ((200, said("Not JSON")), SummaryError::BadAnswer),
            ((200, b"<html>".to_vec()), SummaryError::BadAnswer),
        ] {
            let got = parse_answer(status, &body).unwrap_err();
            assert_eq!(got, expected, "{status} {}", String::from_utf8_lossy(&body));
            assert!(!format!("{got:?} {}", got.message("a/m-1")).contains("sk-secret"));
        }
    }

    #[test]
    fn lists_the_ones_that_can_make_a_summary() {
        let model = |id: &str, created: i64, changes: Value| {
            let mut model = json!({
                "id": id,
                "created": created,
                "architecture": { "output_modalities": ["text"] },
                "supported_parameters": ["structured_outputs"],
                "endpoints": ["/api/v1/chat/completions", "/api/v1/responses"],
                "expiration_date": null,
            });
            for (name, value) in changes.as_object().unwrap() {
                model[name] = value.clone();
            }
            model
        };
        let body = json!({ "data": [
            model("a/old", 1, json!({ "expiration_date": "2026-12-22" })),
            model("a/new", 3, json!({ "expiration_date": "2027-01-28" })),
            model("a/unsaid", 2, json!({ "endpoints": null })),
            model("a/new:batch", 4, json!({ "endpoints": ["/api/v1/batches"] })),
            model("a/image", 4, json!({ "architecture": { "output_modalities": ["image", "text"] } })),
            model("a/loose", 4, json!({ "supported_parameters": ["response_format"] })),
        ] })
        .to_string();

        let models = parse_models(200, body.as_bytes(), "2026-12-22").unwrap();

        let seen: Vec<_> = models
            .iter()
            .map(|model| (model.id.as_str(), model.shutdown_date.as_deref()))
            .collect();
        assert_eq!(
            seen,
            [
                ("a/new", Some("2027-01-28")),
                ("a/unsaid", None),
                ("a/old", None)
            ]
        );
    }

    #[test]
    fn a_key_that_cannot_list_is_refused() {
        for status in [401, 403] {
            assert_eq!(
                parse_models(status, b"", "2026-12-22").unwrap_err(),
                SummaryError::InvalidKey
            );
        }
    }
}
