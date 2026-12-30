//! One OpenRouter call: the request out, the chunk stream back.

use std::collections::HashMap;
use std::time::{Duration, SystemTime};

use crate::agent::Agent;
use diverge_sdk::provider::endpoints::containers::agents::run::server::response::{
    AgenticLoopChunk, NotificationChunk,
};
use eventsource_stream::Event as MessageEvent;
use rmcp::model::ContentBlock;
use futures_util::{Stream, StreamExt as _};
use reqwest::header::HeaderMap;
use reqwest_eventsource::{Event, RequestBuilderExt as _};

use crate::continuation::Continuation;
use super::{Error, ProviderError, seconds};
use crate::request::ChatCompletionCreateParams;
use crate::response::ChatCompletionChunk;

/// Where the requests go.
pub const ADDRESS: &str = "https://openrouter.ai/api/v1";

/// The least one wait is, so a wait of no length is not asked again
/// without end.
const LEAST: Duration = Duration::from_secs(1);

/// Call OpenRouter at `address` and stream the answer back as loop
/// chunks.
///
/// The request is built whole from the arguments — agent parameters,
/// the opened continuation, this turn's message — and the answer
/// arrives as SSE, each event decoded and folded into the protocol's
/// chunk vocabulary by [`ChatCompletionChunk::into_chunks`]. The rules:
///
/// 1. **An error ends the stream**, whenever it comes, and a stream
///    that said nothing ends in [`Error::EmptyStream`].
/// 2. **Where OpenRouter limits the account and says how long to wait**
///    ([`told`]), the stream says so in a notification, waits, and asks
///    again. That is before the answer has begun, so nothing is said
///    twice.
/// 3. **The waits are at most the agent's `max_wait_seconds`, in all.**
///    One that would go past it is not begun: the refusal is the error.
/// 4. **Anything else is an error at once**, a limit that does not say
///    how long among them.
pub fn fetch(
    address: &str,
    api_key: &str,
    agent: Agent,
    continuation: Option<Continuation>,
    content: Vec<ContentBlock>,
    tools: Option<Vec<crate::request::Tool>>,
) -> impl Stream<Item = Result<AgenticLoopChunk, Error>> + Send + Unpin + use<> {
    let most = Duration::from_secs(agent.max_wait_seconds);
    let body =
        ChatCompletionCreateParams::new(agent, continuation, content, tools);

    let request = reqwest::Client::new()
        .post(format!("{address}/chat/completions"))
        .header("authorization", format!("Bearer {api_key}"))
        .header(
            "user-agent",
            concat!(env!("CARGO_PKG_NAME"), "/", env!("CARGO_PKG_VERSION")),
        )
        .header("x-title", "Diverge")
        .header("referer", "https://diverge.network")
        .header("http-referer", "https://diverge.network")
        .json(&body);

    Box::pin(async_stream::stream! {
        let mut waited = Duration::ZERO;
        let mut spoke = false;
        'asked: loop {
            let event_source = request
                .try_clone()
                .and_then(|request| request.eventsource().ok())
                .expect("the request body is JSON, which clones");
            let mut answer = Box::pin(stream(event_source));
            while let Some(item) = answer.next().await {
                match item {
                    Ok(chunk) => {
                        spoke = true;
                        yield Ok(chunk);
                    }
                    // Rules 2 and 3.
                    Err(Error::BadStatus { code, body, wait: Some(wait) }) if waited.saturating_add(wait) <= most => {
                        yield Ok(waiting(code.as_u16(), body, wait));
                        tokio::time::sleep(wait).await;
                        waited += wait;
                        continue 'asked;
                    }
                    // Rule 1.
                    Err(error) => {
                        yield Err(error);
                        return;
                    }
                }
            }
            break;
        }
        if !spoke {
            yield Err(Error::EmptyStream);
        }
    })
}

/// The notification of one wait: what OpenRouter said, and for how
/// long.
fn waiting(status: u16, body: serde_json::Value, wait: Duration) -> AgenticLoopChunk {
    AgenticLoopChunk::Notification(NotificationChunk {
        r#type: Default::default(),
        is_fatal: false,
        message: serde_json::json!({
            "kind": "waiting",
            "status": status,
            "error": body,
            "seconds": seconds(wait),
        }),
        meta: None,
    })
}

/// How long a refusal of status `code` says to wait before asking
/// again; `None` where it is no such refusal, or does not say. The
/// rules:
///
/// 1. **`x-should-retry: false`** is never asked again.
/// 2. **A `429`**, the account limited, says it in `retry-after`, in
///    seconds or as a date, or else in `x-ratelimit-reset`, when the
///    limit resets, in milliseconds since the Unix epoch.
/// 3. **A `402`** is an account out of credits, except the one with a
///    `retry-after`: credits held by the requests in flight.
/// 4. **A wait is at least [`LEAST`]**, a time already past included.
pub fn told(code: u16, headers: &HeaderMap) -> Option<Duration> {
    let said = |name: &str| headers.get(name).and_then(|value| value.to_str().ok()).map(str::trim);
    // Rule 1.
    if said("x-should-retry").is_some_and(|retry| retry.eq_ignore_ascii_case("false")) {
        return None;
    }
    let until = |time: SystemTime| time.duration_since(SystemTime::now()).unwrap_or_default();
    let after = said("retry-after").and_then(|said| match said.parse::<f64>() {
        Ok(seconds) => Duration::try_from_secs_f64(seconds).ok(),
        Err(_) => httpdate::parse_http_date(said).ok().map(until),
    });
    let wait = match code {
        // Rule 2.
        429 => after.or_else(|| {
            let milliseconds = said("x-ratelimit-reset")?.parse::<u64>().ok()?;
            // Before 1973 it is not in milliseconds, and says nothing.
            (milliseconds >= 100_000_000_000).then_some(())?;
            SystemTime::UNIX_EPOCH.checked_add(Duration::from_millis(milliseconds)).map(until)
        }),
        // Rule 3.
        402 => after,
        _ => None,
    };
    // Rule 4.
    wait.map(|wait| wait.max(LEAST))
}

/// The SSE loop: every event decoded, every hard-won branch kept.
///
/// The branches below were learned at runtime in the api crate and are
/// preserved exactly: the `[DONE]` sentinel ends the stream; comment
/// and empty data lines are skipped; a data event that does not parse
/// as a chunk is tried as a PROVIDER error before being reported as a
/// deserialization failure, because OpenRouter delivers provider
/// errors as ordinary data events; a chunk that carries an error, as
/// one does that ends an answer already begun, is the text beside it
/// and then that error; a bad status becomes the body,
/// JSON if possible; and any error ends the stream.
fn stream(
    mut event_source: reqwest_eventsource::EventSource,
) -> impl Stream<Item = Result<AgenticLoopChunk, Error>> + Send {
    async_stream::stream! {
        let mut tool_calls: HashMap<u64, (String, String)> = HashMap::new();
        let mut buffer: Vec<AgenticLoopChunk> = Vec::new();

        while let Some(event) = event_source.next().await {
            match event {
                Ok(Event::Open) => continue,
                Ok(Event::Message(MessageEvent { data, .. })) => {
                    if data == "[DONE]" {
                        break;
                    } else if data.starts_with(":") {
                        continue;
                    } else if data.is_empty() {
                        continue;
                    }
                    let mut deserializer =
                        serde_json::Deserializer::from_str(&data);
                    match serde_path_to_error::deserialize::<
                        _,
                        ChatCompletionChunk,
                    >(&mut deserializer)
                    {
                        Ok(mut chunk) => {
                            let error = chunk.take_error();
                            chunk.into_chunks(&mut tool_calls, &mut buffer);
                            for chunk in buffer.drain(..) {
                                yield Ok(chunk);
                            }
                            if let Some(error) = error {
                                yield Err(Error::Provider(ProviderError { error, user_id: None }));
                                break;
                            }
                        }
                        Err(error) => {
                            let mut retry =
                                serde_json::Deserializer::from_str(&data);
                            match serde_path_to_error::deserialize::<
                                _,
                                ProviderError,
                            >(&mut retry)
                            {
                                Ok(provider) => {
                                    yield Err(Error::Provider(provider));
                                }
                                Err(_) => {
                                    yield Err(Error::Deserialization(error));
                                }
                            }
                            break;
                        }
                    }
                }
                Err(reqwest_eventsource::Error::InvalidStatusCode(
                    code,
                    response,
                )) => {
                    let wait = told(code.as_u16(), response.headers());
                    let body = match response.text().await {
                        Ok(body) => {
                            match serde_json::from_str::<serde_json::Value>(
                                &body,
                            ) {
                                Ok(value) => value,
                                Err(_) => serde_json::Value::String(body),
                            }
                        }
                        Err(_) => serde_json::Value::Null,
                    };
                    yield Err(Error::BadStatus { code, body, wait });
                    break;
                }
                Err(error) => {
                    yield Err(Error::Stream(error));
                    break;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use axum::http::StatusCode;
    use reqwest::header::HeaderName;
    use serde_json::{Value, json};

    use super::*;

    /// What a stand-in answers one request with: a status, headers, and
    /// a body.
    type Answer = (u16, HeaderMap, String);

    /// A refusal, with `headers`.
    fn refusal(code: u16, headers: &[(&'static str, &str)]) -> Answer {
        (code, headers.iter().map(|(name, value)| (HeaderName::from_static(name), value.parse().expect("a value"))).collect(), json!({ "error": { "code": code, "message": "slow down" } }).to_string())
    }

    /// An answer streamed, of these events.
    fn events(events: &[Value]) -> Answer {
        let body: String = events.iter().map(|event| format!("data: {event}\n\n")).chain(["data: [DONE]\n\n".to_owned()]).collect();
        (200, HeaderMap::from_iter([(reqwest::header::CONTENT_TYPE, "text/event-stream".parse().expect("a value"))]), body)
    }

    /// One piece of an answer.
    fn piece(text: &str, finish: Value) -> Value {
        json!({ "id": "gen-1", "object": "chat.completion.chunk", "created": 1, "model": "vendor/name", "provider": "p",
            "choices": [{ "index": 0, "delta": { "role": "assistant", "content": text }, "finish_reason": finish }] })
    }

    /// Everything a fetch says of an OpenRouter that gives each request
    /// the next of `answers`, as JSON, an error in `Err`; and how many
    /// times it was asked.
    async fn said(max_wait_seconds: u64, answers: Vec<Answer>) -> (Vec<Result<Value, Value>>, usize) {
        let count = Arc::new(AtomicUsize::new(0));
        let (counted, answers) = (Arc::clone(&count), Arc::new(answers));
        let app = axum::Router::new().route(
            "/chat/completions",
            axum::routing::post(move || {
                let (code, headers, body) = answers[counted.fetch_add(1, Ordering::SeqCst).min(answers.len() - 1)].clone();
                async move { (StatusCode::from_u16(code).expect("a status"), headers, body) }
            }),
        );
        let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0)).await.expect("a port");
        let address = format!("http://{}", listener.local_addr().expect("an address"));
        tokio::spawn(async move { axum::serve(listener, app).await });
        let agent = Agent { model: "vendor/name".to_owned(), max_wait_seconds, ..Agent::default() };
        let items = fetch(&address, "k", agent, None, vec![ContentBlock::text("hello")], None).map(|item| item.map(|chunk| serde_json::to_value(chunk).expect("JSON")).map_err(|error| error.message()));
        (items.collect().await, count.load(Ordering::SeqCst))
    }

    #[tokio::test]
    async fn a_limit_that_says_how_long_is_waited_on_up_to_the_maximum() {
        let whole = events(&[piece("hi", json!("stop"))]);
        let (items, asked) = said(2, vec![refusal(429, &[("retry-after", "1")]), refusal(402, &[("retry-after", "0")]), whole.clone()]).await;
        assert_eq!((items.len(), asked), (3, 3), "{items:?}");
        for (item, status) in [(&items[0], 429), (&items[1], 402)] {
            let item = item.as_ref().expect("a notification");
            assert_eq!(item["is_fatal"], json!(false));
            assert_eq!(item["message"], json!({ "kind": "waiting", "status": status, "error": { "error": { "code": status, "message": "slow down" } }, "seconds": 1 }));
        }
        assert_eq!(items[2].as_ref().expect("text")["text"], json!("hi"));
        // The waits are counted together, and one too many is not begun.
        let (items, asked) = said(1, vec![refusal(429, &[("retry-after", "1")]), refusal(429, &[("retry-after", "30")]), whole.clone()]).await;
        assert_eq!((items.len(), asked), (2, 2));
        let error = items[1].as_ref().expect_err("too long");
        assert_eq!((&error["error"]["status"], &error["error"]["seconds"]), (&json!(429), &json!(30)));
        // With no wait allowed, and with none said, it fails at once.
        for (most, first) in [(0, refusal(429, &[("retry-after", "1")])), (600, refusal(429, &[])), (600, refusal(503, &[("retry-after", "1")])), (600, refusal(402, &[]))] {
            let (items, asked) = said(most, vec![first, whole.clone()]).await;
            assert!(items.len() == 1 && items[0].is_err() && asked == 1, "{items:?}");
        }
    }

    #[test]
    fn how_long_is_read_from_what_openrouter_says() {
        let headers = |all: &[(&'static str, String)]| all.iter().map(|(name, value)| (HeaderName::from_static(name), value.parse().expect("a value"))).collect::<HeaderMap>();
        let of = |code: u16, name: &'static str, value: String| told(code, &headers(&[(name, value)]));
        assert_eq!(of(429, "retry-after", "60".to_owned()), Some(Duration::from_secs(60)));
        for nothing in ["soon", "-1", "inf", "1e300"] {
            assert_eq!(of(429, "retry-after", nothing.to_owned()), None, "{nothing}");
        }
        let hour = SystemTime::now() + Duration::from_secs(3600);
        let near = |wait: Option<Duration>| wait.is_some_and(|wait| wait > Duration::from_secs(3590) && wait <= Duration::from_secs(3600));
        assert!(near(of(429, "retry-after", httpdate::fmt_http_date(hour))));
        let milliseconds = |time: SystemTime| time.duration_since(SystemTime::UNIX_EPOCH).expect("a time").as_millis().to_string();
        assert!(near(of(429, "x-ratelimit-reset", milliseconds(hour))));
        assert_eq!(of(429, "x-ratelimit-reset", milliseconds(SystemTime::now() - Duration::from_secs(5))), Some(LEAST));
        // Not in milliseconds, or not a limit.
        assert_eq!(of(429, "x-ratelimit-reset", "1741305600".to_owned()), None);
        assert_eq!(of(429, "x-ratelimit-reset", "58s".to_owned()), None);
        assert_eq!(of(402, "x-ratelimit-reset", milliseconds(hour)), None);
        assert_eq!(told(429, &headers(&[("retry-after", "60".to_owned()), ("x-should-retry", "false".to_owned())])), None);
    }

    #[tokio::test]
    async fn an_error_inside_an_answer_is_a_failure() {
        // As OpenRouter ends an answer already begun.
        let mut ended = piece("", json!("error"));
        ended["error"] = json!({ "code": 502, "message": "Provider disconnected" });
        let (items, _) = said(0, vec![events(&[piece("half", Value::Null), ended.clone()])]).await;
        assert_eq!(items.len(), 2, "{items:?}");
        assert_eq!(items[0].as_ref().expect("text")["text"], json!("half"));
        let error = &items[1].as_ref().expect_err("an error")["error"]["error"];
        assert_eq!((&error["code"], &error["message"]), (&json!(502), &json!("Provider disconnected")));
        // The text beside it is kept, and a code may be a word.
        ended["error"]["code"] = json!("server_error");
        ended["choices"][0]["delta"]["content"] = json!("more");
        let (items, _) = said(0, vec![events(&[ended])]).await;
        assert_eq!(items[0].as_ref().expect("text")["text"], json!("more"));
        assert_eq!(items[1].as_ref().expect_err("an error")["error"]["error"]["code"], json!("server_error"));
        // A finish of `error` that states none is one still.
        let (items, _) = said(0, vec![events(&[piece("half", Value::Null), piece("", json!("error"))])]).await;
        assert!(items.len() == 2 && items[1].is_err(), "{items:?}");
        // An error that is no piece of an answer, and an answer of nothing.
        let (items, _) = said(0, vec![events(&[json!({ "error": { "code": "bad", "message": "no" } })])]).await;
        assert_eq!(items[0].as_ref().expect_err("an error")["error"]["kind"], json!("provider_error"));
        let (items, _) = said(0, vec![events(&[])]).await;
        assert_eq!(items[0].as_ref().expect_err("empty")["error"]["kind"], json!("empty_stream"));
    }
}
