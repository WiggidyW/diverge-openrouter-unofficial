//! What can go wrong between this container and OpenRouter.

use std::time::Duration;

use serde::{Deserialize, Serialize};

/// A fetch that failed, or a stream that did.
///
/// Ported from the api crate's OpenRouter error, trimmed to what
/// exists here: no MCP arm (tools ride the proxy, not this call) and
/// no response-format arm (the field is gone).
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Error returned by the OpenRouter provider, as an SSE data
    /// event.
    #[error("provider error: {0}")]
    Provider(#[from] ProviderError),

    /// Failed to deserialize a response from OpenRouter.
    #[error("deserialization error: {0}")]
    Deserialization(#[from] serde_path_to_error::Error<serde_json::Error>),

    /// The provider returned a non-success HTTP status code.
    #[error("received bad status code: {code}, body: {body}")]
    BadStatus {
        /// The HTTP status code received.
        code: reqwest::StatusCode,
        /// The response body, parsed as JSON if possible.
        body: serde_json::Value,
        /// How long OpenRouter says to wait before asking again, where
        /// it limits the account and says: see [`told`](super::told).
        wait: Option<Duration>,
    },

    /// Error occurred while fetching or processing the SSE stream.
    #[error("error fetching stream: {0}")]
    Stream(#[from] reqwest_eventsource::Error),

    /// The upstream produced no chunks.
    #[error("empty stream")]
    EmptyStream,
}

/// Error response from OpenRouter containing provider error details.
#[derive(Debug, Clone, Serialize, Deserialize, thiserror::Error)]
#[error("{}", &serde_json::to_string(self).unwrap_or_default())]
pub struct ProviderError {
    /// The inner error details from the provider.
    pub error: ProviderErrorInner,
    /// Optional user ID associated with the error.
    pub user_id: Option<String>,
}

/// Inner error details from the OpenRouter provider.
#[derive(Debug, Clone, Serialize, Deserialize, thiserror::Error)]
#[error("{}", &serde_json::to_string(self).unwrap_or_default())]
pub struct ProviderErrorInner {
    /// The provider's code, if available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<Code>,
    /// The error message from the provider.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<serde_json::Value>,
    /// Additional metadata about the error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<serde_json::Value>,
}

/// An error's code: an HTTP status code, or a word.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Code {
    /// The HTTP status code.
    Status(i64),
    /// A word of the provider's.
    Word(String),
}

/// A wait in whole seconds, rounded up, as a notification says it.
pub fn seconds(wait: Duration) -> u64 {
    wait.as_secs() + u64::from(wait.subsec_nanos() > 0)
}

impl Error {
    /// The failure as JSON, in the shape the api crate reported it.
    pub fn message(&self) -> serde_json::Value {
        serde_json::json!({
            "kind": "openrouter",
            "error": match self {
                Error::Provider(error) => serde_json::json!({
                    "kind": "provider_error",
                    "error": {
                        "kind": "provider",
                        "code": error.error.code,
                        "message": error.error.message,
                        "metadata": error.error.metadata,
                    },
                }),
                Error::Deserialization(error) => serde_json::json!({
                    "kind": "deserialization",
                    "error": error.to_string(),
                }),
                Error::BadStatus { code, body, wait: None } => serde_json::json!({
                    "kind": "bad_status",
                    "status": code.as_u16(),
                    "error": body,
                }),
                // Longer than the agent's `max_wait_seconds` left.
                Error::BadStatus { code, body, wait: Some(wait) } => serde_json::json!({
                    "kind": "bad_status",
                    "status": code.as_u16(),
                    "error": body,
                    "seconds": seconds(*wait),
                }),
                Error::Stream(error) => serde_json::json!({
                    "kind": "stream_error",
                    "error": error.to_string(),
                }),
                Error::EmptyStream => serde_json::json!({
                    "kind": "empty_stream",
                    "error": "received an empty stream",
                }),
            },
        })
    }
}
