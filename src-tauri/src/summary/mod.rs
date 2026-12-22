//! What was important in a recording, written by an AI from its transcript.

use serde::{Deserialize, Serialize};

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
