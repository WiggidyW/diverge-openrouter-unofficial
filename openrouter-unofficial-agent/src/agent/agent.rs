//! The OpenRouter agent.

use indexmap::IndexMap;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{ContextCompression, Provider, Reasoning, Stop, Verbosity};

/// What the agent runs: the model, and what OpenRouter is told about
/// sampling, reasoning and routing. No credential is an argument.
//
// The widest parameter set of any upstream, because OpenRouter fronts
// many providers and exposes what each of them accepts.
//
// The OpenRouter API key is in the agent's keyring, a tool the
// agent names: see [`keyring`](crate::keyring).
// A run asks the keyring for it, and it goes out as the bearer token
// of every fetch.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub struct Agent {
    /// The model to route to, in OpenRouter's `vendor/name` form.
    pub model: String,
    /// The keyring the agent signs in from, by its tool template's
    /// id.
    #[schemars(length(equal = 64), pattern(r"^[0-9a-f]{64}$"))]
    pub keyring: String,
    /// The most seconds one call to the model may spend waiting, in
    /// all, where OpenRouter limits the account and says how long to
    /// wait. A wait that would go past it fails the run at once; `0`
    /// never waits.
    pub max_wait_seconds: u64,
    /// The system prompt's text, sent as the conversation's leading
    /// message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub system_prompt: Option<String>,
    /// How many alternatives to report per token. Absent means report
    /// no log probabilities at all.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top_logprobs: Option<u64>,
    /// Penalise tokens by how often they have appeared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frequency_penalty: Option<f64>,
    /// Per-token additive bias on the logits, keyed by token id.
    //
    // An `IndexMap` rather than a `HashMap`: insertion order is
    // preserved, so the same bias set serializes identically every
    // time instead of shuffling between runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logit_bias: Option<IndexMap<String, i64>>,
    /// Cap on generated tokens, counting reasoning tokens.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_completion_tokens: Option<u64>,
    /// Penalise tokens for having appeared at all, regardless of count.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub presence_penalty: Option<f64>,
    /// Sequences that end generation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop: Option<Stop>,
    /// Sampling temperature.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    /// Nucleus sampling threshold.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f64>,
    /// Cap on generated tokens, excluding reasoning tokens.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u64>,
    /// Minimum probability, relative to the most likely token, for a
    /// token to be considered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_p: Option<f64>,
    /// Which backing providers to route to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<Provider>,
    /// Reasoning configuration.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning: Option<Reasoning>,
    /// Multiplicative penalty on tokens already produced.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repetition_penalty: Option<f64>,
    /// Sample only from tokens above a threshold scaled by the most
    /// likely token's probability.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top_a: Option<f64>,
    /// Sample only from the k most likely tokens.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top_k: Option<u64>,
    /// How detailed responses should be.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verbosity: Option<Verbosity>,
    /// What to do when the request exceeds the context window.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_compression: Option<ContextCompression>,
}

impl Agent {
    /// What is wrong with the agent as it is written, or `None` where
    /// nothing is.
    pub fn refused(&self) -> Option<String> {
        let id = &self.keyring;
        let written = id.len() == 64 && id.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
        (!written).then(|| format!("`keyring` is a tool template's id, 64 lowercase hexadecimal characters, and {id:?} is not"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_keyring_is_required_and_named_by_its_template_id() {
        let of = |keyring: &str| Agent { model: "vendor/name".to_owned(), keyring: keyring.to_owned(), ..Agent::default() };
        assert_eq!(of(&"a1".repeat(32)).refused(), None);
        for id in ["", "my-keyring", &"a".repeat(63), &"a".repeat(65), &"A1".repeat(32), &"g".repeat(64), &format!("sha256:{}", "a".repeat(57))] {
            assert!(of(id).refused().is_some(), "{id}");
        }
    }

    #[test]
    fn what_is_missing_or_unknown_is_refused() {
        let whole = serde_json::json!({ "model": "vendor/name", "keyring": "a1".repeat(32), "max_wait_seconds": 600 });
        let read = |value: &serde_json::Value| serde_json::from_value::<Agent>(value.clone());
        assert!(read(&whole).is_ok());
        for member in ["model", "keyring", "max_wait_seconds"] {
            let mut without = whole.clone();
            without.as_object_mut().expect("an object").remove(member);
            assert!(read(&without).is_err(), "{member}");
        }
        for (member, value) in [
            ("keyring_manager", serde_json::json!(true)),
            ("temprature", serde_json::json!(1)),
            ("max_wait_seconds", serde_json::json!(-1)),
            ("reasoning", serde_json::json!({ "efort": "low" })),
            ("provider", serde_json::json!({ "onyl": ["a"] })),
        ] {
            let mut with = whole.clone();
            with[member] = value;
            assert!(read(&with).is_err(), "{member}");
        }
    }
}
