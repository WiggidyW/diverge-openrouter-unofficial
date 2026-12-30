//! The `openrouter` agent, as a container.
//!
//! The program an agent container runs for an openrouter agent: an
//! HTTP server on the container's loopback, at the port the SDK's
//! [`diverge_sdk::container_proxy::inside::port()`] names, that the proxy beside it
//! forwards the provider's asks to. `POST /run` runs a loop — one at
//! a time, the lock held for exactly the stream's life, so a run
//! after the first resumes the conversation and a run beside it is
//! refused — and streams its chunks back as server-sent events;
//! `POST /enqueue` is the running loop's queue, answered at
//! once; `--schema`, the program's one argument, prints the JSON
//! Schema of the `arguments` this image accepts (see [`main`]); `POST
//! /register` is that value, told once for the container's life
//! before any loop — a run before it is refused. Its tool calls go
//! through the proxy's MCP
//! server; its key is its keyring's, asked for at the start of every
//! run; the history it
//! resumes from, and leaves behind, is one row in the compartment of
//! the scope `instance`, reached through the proxy's loopback pgwire.
//!
//! # Nothing of the proxy's before a request
//!
//! The proxy is not part of this image: the host injects it at
//! runtime, and it may not be up at all until a request comes. So
//! the server binds and waits, and the first thing to touch the
//! proxy — the database, the MCP session — is `POST /run` itself;
//! the key is not fetched from anywhere, it was registered. Making the
//! [`Client`] is no I/O.
//!
//! # What is an error, and what is not
//!
//! Anything that fails before the loop has said a single thing is a
//! real error — a non-`2xx`, with a JSON reason, and no stream:
//! arguments that are not an openrouter agent, a database
//! that will not answer, a history that will not open, an MCP
//! session that will not connect, and the first item of the loop
//! itself, which is pulled before the response is decided. That
//! first item is the run's messages' user parts, said before turn one
//! is fetched: `/run` answers once the messages are taken, never
//! after the model's first token. A failure AFTER output — the first
//! fetch among them — is a fatal `notification` chunk, the loop's
//! own last word, then the stream's end. The stream never carries an
//! error of its own: it is chunks, and only chunks.

mod agent;
mod claim;
mod continuation;
mod fetch;
mod history;
mod keyring;
mod r#loop;
mod queue;
mod registration;
// The wire modules carry OpenRouter's COMPLETE shapes, which is more
// than this container constructs or reads — a role never built, a
// field parsed and never consumed. The derives used to count as use;
// now that each module keeps only its own direction's derive, the
// completeness reads as dead code, and is not.
#[allow(dead_code)]
mod request;
#[allow(dead_code)]
mod response;
mod serde_util;

use std::convert::Infallible;
use std::io::Write as _;
use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::sse::{Event, Sse};
use diverge_sdk::container_proxy::inside::Client;
use diverge_sdk::container_proxy::inside::agent::enqueue;
use diverge_sdk::container_proxy::inside::register;
use diverge_sdk::container_proxy::inside::agent::run;
use diverge_sdk::provider::endpoints::containers::agents::run::server::response::{
    AgenticLoopChunk, NotificationChunk,
};
use futures_util::{Stream, StreamExt as _};
use serde_json::Value;

use crate::agent::Agent;
use crate::claim::Claim;
use crate::continuation::Continuation;
use crate::queue::{Closed, QUEUE};
use crate::r#loop::Item;

/// A refusal: the status, and a JSON reason.
type Refusal = (StatusCode, Json<Value>);

/// The program: the server, or — on `--schema` — the schema.
///
/// The program takes one argument, `--schema`, and no other: exactly
/// that prints the JSON Schema of [`Agent`] on stdout and exits 0
/// ([`schema`]); no argument is the server, for the container's
/// life; anything else — another argument, or more than one — is a
/// usage line on stderr and exit 2. The image's ENTRYPOINT never
/// passes the argument. It exists so the image's `/.diverge/DIVERGE.md`,
/// whose frontmatter's `schema` is this schema and which the proxy reads for
/// what the `arguments` may be, is generated from the type the run
/// reads — `cargo run -- --schema`, by the assembler — and never
/// written by hand, so the file and the type cannot disagree.
fn main() {
    let mut arguments = std::env::args_os().skip(1);
    match (arguments.next(), arguments.next()) {
        (None, None) => {}
        (Some(argument), None) if argument == "--schema" => return schema(),
        _ => {
            usage();
            std::process::exit(2);
        }
    }
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("the runtime could not be built");
    runtime.block_on(serve());
}

/// `--schema`: the JSON Schema of [`Agent`], pretty-printed on stdout
/// with a trailing newline.
///
/// This is the one thing the program ever writes to stdout, and
/// deliberately: stdout IS the answer, read whole by the assembler
/// that writes `/.diverge/DIVERGE.md`. Either failure is said on stderr and
/// the exit is 1 — never a partial or empty schema passed off as
/// the answer: serialising, which cannot fail (a [`schemars::Schema`]
/// is a JSON value already), and the write, which can, when the
/// reader closes the pipe early.
fn schema() {
    let text = match serde_json::to_string_pretty(&schemars::schema_for!(Agent)) {
        Ok(text) => text,
        Err(error) => {
            let _ = writeln!(std::io::stderr(), "{error}");
            std::process::exit(1);
        }
    };
    if let Err(error) = writeln!(std::io::stdout(), "{text}") {
        let _ = writeln!(std::io::stderr(), "{error}");
        std::process::exit(1);
    }
}

/// The usage line, on stderr, for arguments that are not the one.
fn usage() {
    let _ = writeln!(std::io::stderr(), "usage: openrouter-unofficial-agent [--schema]");
}

/// The server, for the container's life.
///
/// Bound on the loopback: the proxy is the only thing that dials it,
/// and the proxy is beside it.
async fn serve() {
    let app = axum::Router::new()
        .route("/register", axum::routing::post(register))
        .route("/run", axum::routing::post(run))
        .route("/enqueue", axum::routing::post(enqueue))
        // No limit here: the civilization's own, 64 MiB for each message, is
        // the only one, and the proxy joins those that wait into one request.
        .layer(axum::extract::DefaultBodyLimit::disable())
        .with_state(Arc::new(Client::new()));

    let listener = tokio::net::TcpListener::bind(("127.0.0.1", diverge_sdk::container_proxy::inside::port()))
        .await
        .expect("the port could not be bound");
    axum::serve(listener, app)
        .await
        .expect("the server stopped unexpectedly");
}

/// `POST /run`: the loop.
///
/// Prepares everything the loop needs, starts it, and pulls its FIRST
/// item before answering — the messages' user parts, said before turn
/// one is fetched, so the answer comes once the messages are taken:
/// an error there is a real error, the status and the reason, with no
/// stream begun. Then the stream — the first
/// chunk, then every chunk as it comes, each history at rest saved as
/// it is reached, and a failure after the first chunk a fatal
/// notification.
///
/// The agent is the registered one, and a run before registration is
/// refused (`409`) before anything else. One run at a time: the [`Claim`] is taken next and refused with
/// `409` while another holds it, and it lives exactly as long as the
/// stream — released on every refusal below, and otherwise captured
/// into the stream, so it drops with it, finished or abandoned. The
/// queue is opened for this run right behind the claim; every
/// refusal before the loop exists closes it again, so an `/enqueue`
/// meant for a loop that will never look is refused `409` `closed`,
/// and the proxy keeps the batch for the next `/run`. Once
/// the loop exists its own guard closes the queue however the run
/// ends. The history comes from the cache when this container has
/// loaded or saved one, and from the row only the first time.
async fn run(
    State(client): State<Arc<Client>>,
    Json(request): Json<run::request::Request>,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, Refusal> {
    // The run is a chat run, or it is refused: this agent's image
    // declares no structured decisions, so a decision is never taken,
    // and the agent never asks for a run of its own, so none is taken
    // either. Refused before anything is claimed, so nothing is to
    // undo.
    let messages = match request {
        run::request::Request::Chat { messages } => messages,
        run::request::Request::StructuredDecisions(_) => {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "kind": "content",
                    "error": "structured decisions are not supported by this agent",
                })),
            ));
        }
        run::request::Request::Autonomous => {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "kind": "autonomous",
                    "error": "this agent never asks for a run of its own",
                })),
            ));
        }
    };
    let Some(agent) = registration::registered() else {
        return Err((
            StatusCode::CONFLICT,
            Json(serde_json::json!({
                "kind": "unregistered",
                "error": "no agent has been registered",
            })),
        ));
    };
    // Not a refusal of the kind below: the running loop owns the
    // queue, and this ask changes nothing.
    let Some(claim) = Claim::take() else {
        return Err((
            StatusCode::CONFLICT,
            Json(serde_json::json!({
                "kind": "busy",
                "error": "a run is in progress",
            })),
        ));
    };
    let generation = QUEUE.open().await;

    if messages.is_empty() || messages.iter().any(|message| message.content.is_empty()) {
        return Err(refuse(
            generation,
            StatusCode::BAD_REQUEST,
            serde_json::json!({
                "kind": "content",
                "error": "a message needs content",
            }),
        )
        .await);
    }

    // The key: the keyring's to hand over, asked now, and again at
    // the start of every run.
    let credential = match keyring::credentials(&agent.keyring, &agent.model).await {
        Ok(credentials) => credentials.into_iter().next(),
        Err(error) => {
            return Err(refuse(
                generation,
                StatusCode::INTERNAL_SERVER_ERROR,
                serde_json::json!({
                    "kind": "keyring",
                    "error": error,
                }),
            )
            .await);
        }
    };
    let Some(credential) = credential else {
        return Err(refuse(
            generation,
            StatusCode::INTERNAL_SERVER_ERROR,
            serde_json::json!({
                "kind": "credentials",
                "error": "the keyring holds no OpenRouter API key: set one in it",
            }),
        )
        .await);
    };
    let api_key = credential.credential.clone();
    // What the keyring is told of the run, when it is over: see
    // [`reported`].
    let told = Told { keyring: agent.keyring.clone(), model: agent.model.clone(), credential };

    let pool = match sqlx::postgres::PgPoolOptions::new()
        .max_connections(1)
        .connect(&client.postgres_url(diverge_sdk::container_proxy::inside::Scope::Instance))
        .await
    {
        Ok(pool) => pool,
        Err(error) => {
            return Err(refuse(
                generation,
                StatusCode::INTERNAL_SERVER_ERROR,
                serde_json::json!({
                    "kind": "continuation",
                    "error": error.to_string(),
                }),
            )
            .await);
        }
    };
    let continuation = match history::cached().await {
        Some(continuation) => continuation,
        None => match Continuation::load(&pool).await {
            Ok(continuation) => {
                history::remember(continuation.clone()).await;
                continuation
            }
            Err(error) => {
                return Err(refuse(generation, StatusCode::INTERNAL_SERVER_ERROR, error.message()).await);
            }
        },
    };

    let mut items = match r#loop::r#loop(
        &client,
        &api_key,
        agent,
        continuation,
        messages,
        generation,
    )
    .await
    {
        Ok(items) => items,
        Err(error) => {
            reported(&told, Some(&error), false).await;
            return Err(refuse(generation, StatusCode::INTERNAL_SERVER_ERROR, error.message()).await);
        }
    };

    // The first item decides. Pulled here, before the status is
    // chosen: an error is the status; a chunk is the stream's first
    // event; a rest is saved like any other; nothing at all is an
    // empty stream, the loop over before it spoke. The loop's own
    // guard has the queue from here on, whichever it is.
    let first = match items.next().await {
        None => None,
        Some(Ok(Item::Chunk(chunk))) => Some(chunk),
        Some(Ok(Item::Rest(history))) => {
            if let Err(error) = history.save(&pool).await {
                return Err((StatusCode::INTERNAL_SERVER_ERROR, Json(error.message())));
            }
            history::remember(Some(history)).await;
            None
        }
        Some(Err(error)) => {
            reported(&told, Some(&error), false).await;
            return Err((StatusCode::INTERNAL_SERVER_ERROR, Json(error.message())));
        }
    };

    Ok(Sse::new(async_stream::stream! {
        // The lock lives here now: it drops when the stream does.
        let _claim = claim;
        let mut items = items;
        // Whether the model has spoken in this run: what a failure
        // is told to the keyring as, partial or up front.
        let mut spoke = false;
        if let Some(chunk) = first {
            spoke |= assistant_chunk(&chunk);
            yield Ok(event(&chunk));
        }
        while let Some(item) = items.next().await {
            match item {
                Ok(Item::Chunk(chunk)) => {
                    spoke |= assistant_chunk(&chunk);
                    yield Ok(event(&chunk));
                }
                Ok(Item::Rest(history)) => {
                    if let Err(error) = history.save(&pool).await {
                        yield Ok(event(&notification(error.message(), true)));
                        return;
                    }
                    history::remember(Some(history)).await;
                }
                Err(error) => {
                    yield Ok(event(&notification(error.message(), true)));
                    reported(&told, Some(&error), spoke).await;
                    return;
                }
            }
        }
        reported(&told, None, spoke).await;
    }))
}

/// Whom a run's end is told to, and what of.
struct Told {
    /// The keyring, by its tool template's id.
    keyring: String,
    /// The agent's model.
    model: String,
    /// The credential the run was on.
    credential: keyring::Credential,
}

/// Tell the keyring what became of the run on its credential, and wait
/// for it: the last thing a run does, when everything else of it is
/// done. The rules:
///
/// 1. **A run that ended with no error is a `success`.**
/// 2. **A run that failed for the key is told as that**: see
///    [`status`]. With it, whether the model had spoken first,
///    `spoke`: a failure that is partial, or one up front.
/// 3. **A run that failed for anything else is not told**: the key
///    was not at fault, and the keyring has no status for it.
/// 4. **The report is tried once**, and whether it got through
///    changes nothing: see [`keyring::report`].
async fn reported(told: &Told, error: Option<&r#loop::Error>, spoke: bool) {
    let (status, partial) = match error {
        // Rule 1.
        None => (keyring::Status::Success, None),
        Some(error) => match status(error) {
            // Rule 2.
            Some(status) => (status, Some(spoke)),
            // Rule 3.
            None => return,
        },
    };
    let report = keyring::Report { kind: told.credential.kind, id: told.credential.id, model: told.model.clone(), status, partial };
    keyring::report(&told.keyring, report).await;
}

/// What a loop's failure is, as far as the key goes: the key refused,
/// the account out of credits, or neither.
///
/// Read from the status OpenRouter gives, never from an error's
/// wording: `401` is the key refused, and `402` is the account out of
/// credits. A request refused outright carries it as its HTTP status;
/// one that fails once the answer has begun carries it as the `code`
/// of the error OpenRouter sends in the stream.
fn status(error: &r#loop::Error) -> Option<keyring::Status> {
    let code = match error {
        r#loop::Error::Fetch(fetch::Error::BadStatus { code, .. }) => Some(i64::from(code.as_u16())),
        r#loop::Error::Fetch(fetch::Error::Provider(provider)) => match &provider.error.code {
            Some(fetch::Code::Status(code)) => Some(*code),
            _ => None,
        },
        _ => None,
    };
    match code {
        Some(401) => Some(keyring::Status::AuthorizationFailure),
        Some(402) => Some(keyring::Status::UsageLimited),
        _ => None,
    }
}

/// Whether a chunk is the model speaking.
fn assistant_chunk(chunk: &AgenticLoopChunk) -> bool {
    matches!(
        chunk,
        AgenticLoopChunk::AssistantReasoning(_)
            | AgenticLoopChunk::AssistantTextContent(_)
            | AgenticLoopChunk::AssistantImageContent(_)
            | AgenticLoopChunk::AssistantAudioContent(_)
            | AgenticLoopChunk::AssistantToolCall(_)
            | AgenticLoopChunk::AssistantRefusal(_)
    )
}

/// `POST /register`: the `arguments`, the agent, once, for the container's life.
///
/// A value this image will not take is `400`; an agent already
/// registered is `409`, whatever the second carries — the agent
/// never changes. `204` is the agent held.
async fn register(Json(request): Json<register::request::Request>) -> Result<StatusCode, Refusal> {
    let agent = serde_json::from_value::<Agent>(request.arguments).map_err(|error| error.to_string());
    let agent = match agent.and_then(|agent| agent.refused().map_or(Ok(agent), Err)) {
        Ok(agent) => agent,
        Err(error) => {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "kind": "agent",
                    "error": error,
                })),
            ));
        }
    };
    match registration::register(agent) {
        Ok(()) => Ok(StatusCode::NO_CONTENT),
        Err(_) => Err((
            StatusCode::CONFLICT,
            Json(serde_json::json!({
                "kind": "registered",
                "error": "the agent is registered, and it never changes",
            })),
        )),
    }
}

/// `POST /enqueue`: the proxy's batch, onto the running loop's
/// queue, answered at once.
///
/// Content the program will not take is `400`, checked before
/// anything is accepted. Otherwise the batch joins whatever already
/// waits, and the answer is `204`: the messages are the loop's,
/// taken at its next seam as ONE user turn — with anything else
/// waiting — each message's user parts under its own key, and the
/// `204` is their delivery. Nothing waits on the loop, and nothing
/// withdraws a message once accepted. A run whose last look has
/// closed the queue — or no run at all — is `409`
/// `{"kind":"closed"}`, nothing accepted: the proxy keeps the batch
/// and starts the next run on it.
async fn enqueue(Json(request): Json<enqueue::request::Request>) -> Result<StatusCode, Refusal> {
    let messages = match request {
        enqueue::request::Request::Chat { messages } => messages,
        enqueue::request::Request::StructuredDecisions(_) => {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "kind": "content",
                    "error": "this agent takes no structured decisions",
                })),
            ));
        }
    };
    if messages.is_empty() || messages.iter().any(|message| message.content.is_empty()) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "kind": "content",
                "error": "a message needs content",
            })),
        ));
    }
    match QUEUE.enqueue(messages).await {
        Ok(()) => Ok(StatusCode::NO_CONTENT),
        Err(Closed) => Err((
            StatusCode::CONFLICT,
            Json(serde_json::json!({
                "kind": "closed",
                "error": "the run has closed",
            })),
        )),
    }
}

/// A refusal before the loop exists: this run's queue closed, then
/// the status and the reason. The claim is the caller's local, and
/// drops on its return.
async fn refuse(generation: u64, status: StatusCode, message: Value) -> Refusal {
    QUEUE.close(generation).await;
    (status, Json(message))
}

/// One chunk, as the event that carries it: its JSON as the data.
///
/// Plain data never fails to serialize, so a chunk that does names a
/// bug rather than a circumstance; it goes out as a fatal
/// notification saying so, since the stream has no other way to
/// speak.
fn event(chunk: &AgenticLoopChunk) -> Event {
    match serde_json::to_string(chunk) {
        Ok(data) => Event::default().data(data),
        Err(error) => {
            let fatal = notification(
                serde_json::json!({
                    "kind": "chunk",
                    "error": format!("a chunk would not serialize: {error}"),
                }),
                true,
            );
            Event::default().data(serde_json::to_string(&fatal).unwrap_or_default())
        }
    }
}

/// A notification chunk, its fatality the caller's verdict.
fn notification(message: Value, is_fatal: bool) -> AgenticLoopChunk {
    AgenticLoopChunk::Notification(NotificationChunk {
        r#type: Default::default(),
        is_fatal,
        message,
        meta: None,
    })
}

#[cfg(test)]
mod tests {
    use diverge_sdk::shared::containers::info::Document;

    use super::*;

    /// The image's `.diverge/DIVERGE.md` is one Diverge accepts, and
    /// its `schema` is what `--schema` prints.
    #[test]
    fn the_document_agrees_with_the_program() {
        let document = Document::parse(include_str!("../.diverge/DIVERGE.md"), false).expect("the document is valid");
        let document = serde_json::to_value(&document).expect("the document is JSON");
        assert_eq!(document["type"], "agent");
        assert_eq!(document["name"], "openrouter-unofficial-agent");
        assert_eq!(document["schema"], serde_json::to_value(schemars::schema_for!(Agent)).expect("the schema is JSON"));
    }
}
