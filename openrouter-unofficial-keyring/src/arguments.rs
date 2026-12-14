//! What the tool takes as its arguments.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Which OpenRouter agents the keyring is for.
//
// The tool holds the credential the OpenRouter agent signs in with:
// one OpenRouter API key. It is one for every agent that has it with
// the same arguments, and it serves its tools to whoever has it;
// except that an agent of the OpenRouter agent's own image is served
// them only where its template says it may be. See
// [`caller`](crate::caller).
//
// An OpenRouter agent declares the tool itself, and gives its own
// image's digest, which it is told at its registration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Arguments {
    /// The digest of the OpenRouter agent image whose agents sign in
    /// from this keyring, as `sha256:…`. A different digest is a
    /// different keyring, with a key of its own.
    pub openrouter_agent_digest: String,
}
