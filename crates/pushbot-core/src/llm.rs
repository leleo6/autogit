use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

use reqwest::{Client, StatusCode};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use tracing::{debug, warn};

use crate::error::{PushBotError, Result};

/// Boxed future alias keeping [`LlmProvider`] object-safe (`Arc<dyn LlmProvider>`).
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Single chat message in OpenAI-compatible chat completions format.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

impl ChatMessage {
    /// Builds a `system` message.
    pub fn system(content: impl Into<String>) -> Self {
        Self {
            role: "system".to_string(),
            content: content.into(),
        }
    }

    /// Builds a `user` message.
    pub fn user(content: impl Into<String>) -> Self {
        Self {
            role: "user".to_string(),
            content: content.into(),
        }
    }

    /// Builds an `assistant` message.
    pub fn assistant(content: impl Into<String>) -> Self {
        Self {
            role: "assistant".to_string(),
            content: content.into(),
        }
    }
}

/// Abstract LLM provider trait isolating HTTP/provider implementation details.
pub trait LlmProvider: Send + Sync {
    /// Sends chat messages and returns the assistant text content.
    fn chat_completion<'a>(
        &'a self,
        messages: &'a [ChatMessage],
        expect_json: bool,
    ) -> BoxFuture<'a, Result<String>>;

    /// Returns the configured model name.
    fn model_name(&self) -> &str;
}

/// Requests structured JSON from `provider`, validating and retrying on malformed JSON.
pub async fn generate_json<T: DeserializeOwned>(
    provider: &dyn LlmProvider,
    messages: &[ChatMessage],
    max_attempts: usize,
) -> Result<T> {
    let attempts = max_attempts.max(1);
    let mut conversation = messages.to_vec();
    let mut last_error = String::new();

    for attempt in 1..=attempts {
        let raw = provider.chat_completion(&conversation, true).await?;
        let cleaned = strip_json_code_fence(&raw);

        match serde_json::from_str::<T>(cleaned) {
            Ok(parsed) => return Ok(parsed),
            Err(err) => {
                last_error = format!("attempt {attempt}/{attempts}: {err}");
                warn!(
                    attempt,
                    attempts,
                    error = %err,
                    "LLM returned invalid JSON; preparing retry"
                );
                if attempt < attempts {
                    conversation.push(ChatMessage::assistant(raw));
                    conversation.push(ChatMessage::user(format!(
                        "Your previous response was not valid JSON ({err}). Return ONLY a single valid JSON object with no markdown fences or extra commentary."
                    )));
                }
            }
        }
    }

    Err(PushBotError::Llm(format!(
        "failed to obtain valid JSON from LLM after {attempts} attempts: {last_error}"
    )))
}

/// Removes optional ```` ```json ```` / ```` ``` ```` wrappers around JSON responses.
pub fn strip_json_code_fence(raw: &str) -> &str {
    let trimmed = raw.trim();
    if let Some(rest) = trimmed.strip_prefix("```") {
        let without_lang = rest
            .strip_prefix("json")
            .or_else(|| rest.strip_prefix("JSON"))
            .unwrap_or(rest);
        let body = without_lang.trim_start_matches(['\r', '\n']);
        if let Some(inner) = body.strip_suffix("```") {
            return inner.trim();
        }
    }
    trimmed
}

/// FreeLLMAPI client implementing OpenAI-compatible `/chat/completions`.
#[derive(Clone)]
pub struct FreeLlmApi {
    client: Client,
    base_url: String,
    model: String,
    api_key: String,
    max_retries: usize,
    base_backoff: Duration,
}

impl fmt::Debug for FreeLlmApi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FreeLlmApi")
            .field("base_url", &self.base_url)
            .field("model", &self.model)
            .field("api_key", &"[REDACTED]")
            .field("max_retries", &self.max_retries)
            .field("base_backoff", &self.base_backoff)
            .finish()
    }
}

#[derive(Serialize)]
struct ChatCompletionRequest<'a> {
    model: &'a str,
    messages: &'a [ChatMessage],
    temperature: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    response_format: Option<ResponseFormat<'a>>,
}

#[derive(Serialize)]
struct ResponseFormat<'a> {
    #[serde(rename = "type")]
    kind: &'a str,
}

#[derive(Deserialize)]
struct ChatCompletionResponse {
    choices: Vec<ChatChoice>,
}

#[derive(Deserialize)]
struct ChatChoice {
    message: ChatChoiceMessage,
}

#[derive(Deserialize)]
struct ChatChoiceMessage {
    content: Option<String>,
}

impl FreeLlmApi {
    /// Creates a new `FreeLlmApi` client with configurable endpoint, model, key, and timeout.
    pub fn new(
        base_url: impl Into<String>,
        model: impl Into<String>,
        api_key: impl Into<String>,
        timeout: Duration,
    ) -> Result<Self> {
        let client = Client::builder()
            .timeout(timeout)
            .build()
            .map_err(|err| PushBotError::Llm(format!("failed to build HTTP client: {err}")))?;

        Ok(Self {
            client,
            base_url: base_url.into().trim_end_matches('/').to_string(),
            model: model.into(),
            api_key: api_key.into(),
            max_retries: 3,
            base_backoff: Duration::from_millis(400),
        })
    }

    /// Overrides retry count and base backoff duration (useful in tests).
    pub fn with_retry_policy(mut self, max_retries: usize, base_backoff: Duration) -> Self {
        self.max_retries = max_retries;
        self.base_backoff = base_backoff;
        self
    }

    fn endpoint(&self) -> String {
        format!("{}/chat/completions", self.base_url)
    }

    fn compute_backoff(&self, retry_index: usize, retry_after_header: Option<&str>) -> Duration {
        if let Some(secs) = retry_after_header.and_then(|v| v.trim().parse::<u64>().ok()) {
            return Duration::from_secs(secs.min(60));
        }
        let factor = 1u32.checked_shl(retry_index as u32).unwrap_or(16).min(16);
        self.base_backoff.saturating_mul(factor)
    }
}

impl LlmProvider for FreeLlmApi {
    fn chat_completion<'a>(
        &'a self,
        messages: &'a [ChatMessage],
        expect_json: bool,
    ) -> BoxFuture<'a, Result<String>> {
        Box::pin(async move {
            let url = self.endpoint();
            let payload = ChatCompletionRequest {
                model: &self.model,
                messages,
                temperature: 0.2,
                response_format: if expect_json {
                    Some(ResponseFormat {
                        kind: "json_object",
                    })
                } else {
                    None
                },
            };

            let total_attempts = self.max_retries.saturating_add(1);
            let mut last_err = String::new();

            for attempt in 0..total_attempts {
                debug!(
                    attempt = attempt + 1,
                    total_attempts,
                    model = %self.model,
                    "Sending chat completion request"
                );

                let response = self
                    .client
                    .post(&url)
                    .bearer_auth(&self.api_key)
                    .json(&payload)
                    .send()
                    .await;

                match response {
                    Ok(resp) => {
                        let status = resp.status();
                        let retry_after = resp
                            .headers()
                            .get(reqwest::header::RETRY_AFTER)
                            .and_then(|v| v.to_str().ok())
                            .map(str::to_string);

                        if status.is_success() {
                            let body: ChatCompletionResponse =
                                resp.json().await.map_err(|err| {
                                    PushBotError::Llm(format!(
                                        "failed to decode chat completions response: {err}"
                                    ))
                                })?;
                            let content = body
                                .choices
                                .into_iter()
                                .next()
                                .and_then(|c| c.message.content)
                                .filter(|c| !c.trim().is_empty())
                                .ok_or_else(|| {
                                    PushBotError::Llm(
                                        "LLM response contained no assistant content".to_string(),
                                    )
                                })?;
                            return Ok(content);
                        }

                        let err_body = resp.text().await.unwrap_or_default();
                        let retryable =
                            status == StatusCode::TOO_MANY_REQUESTS || status.is_server_error();
                        last_err = format!("HTTP {status}: {err_body}");

                        if retryable && attempt + 1 < total_attempts {
                            let delay = self.compute_backoff(attempt, retry_after.as_deref());
                            warn!(
                                status = %status,
                                delay_ms = delay.as_millis(),
                                "Retryable LLM HTTP error; backing off"
                            );
                            tokio::time::sleep(delay).await;
                            continue;
                        }
                        return Err(PushBotError::Llm(last_err));
                    }
                    Err(err) => {
                        last_err = format!("network/timeout error: {err}");
                        if attempt + 1 < total_attempts {
                            let delay = self.compute_backoff(attempt, None);
                            warn!(
                                error = %err,
                                delay_ms = delay.as_millis(),
                                "LLM transport failure; backing off"
                            );
                            tokio::time::sleep(delay).await;
                            continue;
                        }
                    }
                }
            }

            Err(PushBotError::Llm(format!(
                "exhausted {total_attempts} LLM request attempts: {last_err}"
            )))
        })
    }

    fn model_name(&self) -> &str {
        &self.model
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    #[derive(Deserialize, Debug, PartialEq)]
    struct SampleOutput {
        ok: bool,
        count: u32,
    }

    async fn spawn_mock_server<F>(handler: F) -> String
    where
        F: Fn(usize, String) -> (u16, String) + Send + Sync + 'static,
    {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind mock server");
        let addr = listener.local_addr().expect("local addr");
        let counter = Arc::new(AtomicUsize::new(0));
        let handler = Arc::new(handler);

        tokio::spawn(async move {
            loop {
                let Ok((mut stream, _)) = listener.accept().await else {
                    break;
                };
                let counter = Arc::clone(&counter);
                let handler = Arc::clone(&handler);
                tokio::spawn(async move {
                    let mut buf = vec![0u8; 16 * 1024];
                    let n = stream.read(&mut buf).await.unwrap_or(0);
                    let req = String::from_utf8_lossy(&buf[..n]).to_string();
                    let call_idx = counter.fetch_add(1, Ordering::SeqCst);
                    let (status, body) = handler(call_idx, req);
                    let reason = match status {
                        200 => "OK",
                        429 => "Too Many Requests",
                        500 => "Internal Server Error",
                        _ => "Error",
                    };
                    let resp = format!(
                        "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    );
                    let _ = stream.write_all(resp.as_bytes()).await;
                    let _ = stream.shutdown().await;
                });
            }
        });

        format!("http://{addr}/v1")
    }

    #[tokio::test]
    async fn retries_on_429_and_parses_json_response() {
        let base_url = spawn_mock_server(|idx, _req| {
            if idx == 0 {
                (429, r#"{"error":"rate limited"}"#.to_string())
            } else {
                (
                    200,
                    r#"{"choices":[{"message":{"content":"```json\n{\"ok\":true,\"count\":7}\n```"}}]}"#
                        .to_string(),
                )
            }
        })
        .await;

        let client = FreeLlmApi::new(base_url, "test-model", "secret-key", Duration::from_secs(5))
            .expect("client")
            .with_retry_policy(2, Duration::from_millis(10));

        let messages = [ChatMessage::user("hello")];
        let parsed: SampleOutput = generate_json(&client, &messages, 2)
            .await
            .expect("should recover from 429 and strip markdown fence");
        assert_eq!(parsed, SampleOutput { ok: true, count: 7 });
    }

    #[tokio::test]
    async fn generate_json_retries_when_llm_outputs_invalid_json() {
        let base_url = spawn_mock_server(|idx, _req| {
            if idx == 0 {
                (
                    200,
                    r#"{"choices":[{"message":{"content":"not valid json at all"}}]}"#.to_string(),
                )
            } else {
                (
                    200,
                    r#"{"choices":[{"message":{"content":"{\"ok\":false,\"count\":3}"}}]}"#
                        .to_string(),
                )
            }
        })
        .await;

        let client = FreeLlmApi::new(base_url, "test-model", "secret-key", Duration::from_secs(5))
            .expect("client")
            .with_retry_policy(1, Duration::from_millis(10));

        let messages = [ChatMessage::user("give json")];
        let parsed: SampleOutput = generate_json(&client, &messages, 3)
            .await
            .expect("second attempt should parse valid JSON");
        assert_eq!(
            parsed,
            SampleOutput {
                ok: false,
                count: 3
            }
        );
    }

    #[tokio::test]
    async fn fails_after_exhausting_retries_on_500() {
        let base_url = spawn_mock_server(|_idx, _req| (500, "boom".to_string())).await;

        let client = FreeLlmApi::new(base_url, "test-model", "secret-key", Duration::from_secs(2))
            .expect("client")
            .with_retry_policy(1, Duration::from_millis(10));

        let messages = [ChatMessage::user("hi")];
        let err = client
            .chat_completion(&messages, false)
            .await
            .expect_err("500 should fail after retries");
        assert!(matches!(err, PushBotError::Llm(_)));
    }
}
