//! The agent: OpenRouter's parameters, as the caller states them.
//!
//! This is what the `arguments` on the container's request must
//! be, and every type here derives its JSON Schema so `--schema`
//! can print it — [`schemars::schema_for!`] over [`Agent`] is the
//! whole document, carried by the image's `/.diverge/DIVERGE.md`, the one
//! place the proxy reads it from. The one tool a member names is the
//! keyring it signs in from; the tools the model is served are the
//! ones the agent has on the civilization.

mod agent;
mod context_compression;
mod provider;
mod reasoning;
mod stop;
mod verbosity;

pub use agent::*;
pub use context_compression::*;
pub use provider::*;
pub use reasoning::*;
pub use stop::*;
pub use verbosity::*;
