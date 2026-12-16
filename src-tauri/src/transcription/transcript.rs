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
