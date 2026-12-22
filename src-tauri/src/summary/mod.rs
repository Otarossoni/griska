//! What was important in a recording, written by an AI from its transcript.

use serde::{Deserialize, Serialize};

use crate::i18n::{fill, tr};

pub mod openai;

pub const VERSION: u32 = 1;

/// Who writes the summaries, with the account of the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    OpenAi,
}

/// Mirrors `Summary` in src/lib/use-summary.ts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub version: u32,
    pub provider: Provider,
    pub model: String,
    /// RFC 3339, with the local offset.
    pub created_at: String,
    #[serde(flatten)]
    pub content: Content,
}

/// Plain text, in the language of the conversation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Content {
    pub overview: String,
    /// The ones that fit the conversation. A casual one may have none.
    pub sections: Vec<Section>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Section {
    pub title: String,
    pub paragraphs: Vec<String>,
    pub bullets: Vec<String>,
}

/// A model that the account of the user can use. Mirrors `ProviderModel` in src/lib/use-summary.ts.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderModel {
    pub id: String,
    /// `YYYY-MM-DD`, once it is announced.
    pub shutdown_date: Option<String>,
}

/// Never has the answer of the provider, which may show a part of the key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SummaryError {
    InvalidKey,
    Country,
    NoCredit,
    TooManyRequests,
    Offline,
    ModelGone,
    /// It exists, but does something else or cannot take the whole transcript.
    ModelUnfit,
    Refused,
    BadAnswer,
    NotConnected,
    /// The system did not give or keep the key.
    Vault,
    NoSpeech,
    Other,
}

impl SummaryError {
    /// For the user. `model` is the one that was asked.
    pub fn message(self, model: &str) -> String {
        let catalog = tr();
        let text = match self {
            Self::InvalidKey => catalog.summary_invalid_key,
            Self::Country => catalog.summary_country,
            Self::NoCredit => catalog.summary_no_credit,
            Self::TooManyRequests => catalog.summary_too_many_requests,
            Self::Offline => catalog.summary_offline,
            Self::ModelGone => catalog.summary_model_gone,
            Self::ModelUnfit => catalog.summary_model_unfit,
            Self::Refused => catalog.summary_refused,
            Self::BadAnswer => catalog.summary_bad_answer,
            Self::NotConnected => catalog.summary_not_connected,
            Self::Vault => catalog.summary_vault,
            Self::NoSpeech => catalog.summary_no_speech,
            Self::Other => catalog.summary_failed,
        };
        fill(text, &[("model", &model)])
    }
}
