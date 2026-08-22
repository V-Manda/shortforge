use reqwest::{header::RETRY_AFTER, Client, StatusCode};
use serde::{Deserialize, Serialize};
use std::time::Duration;

const GROQ_ENDPOINT: &str = "https://api.groq.com/openai/v1/chat/completions";
const MAX_RETRY_DELAY: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, Serialize)]
pub struct GroqError {
    pub code: &'static str,
    pub message: String,
    pub retryable: bool,
}

#[derive(Debug, Clone)]
pub struct GeneratedScript {
    pub prompt: String,
    pub content: String,
    pub summary: Option<String>,
    pub keywords: Vec<String>,
}

#[derive(Serialize)]
struct RequestBody<'a> {
    model: &'a str,
    messages: [Message<'a>; 1],
}
#[derive(Serialize)]
struct Message<'a> {
    role: &'static str,
    content: &'a str,
}
#[derive(Deserialize)]
struct ResponseBody {
    choices: Vec<Choice>,
}
#[derive(Deserialize)]
struct Choice {
    message: ResponseMessage,
}
#[derive(Deserialize)]
struct ResponseMessage {
    content: String,
}

pub async fn generate(
    topic: &str,
    target_duration: i64,
    model: &str,
    api_key: &str,
) -> Result<GeneratedScript, GroqError> {
    let client = Client::builder()
        .timeout(Duration::from_secs(60))
        .build()
        .map_err(|error| internal_error(error.to_string()))?;
    generate_with_client(
        &client,
        GROQ_ENDPOINT,
        topic,
        target_duration,
        model,
        api_key,
    )
    .await
}

async fn generate_with_client(
    client: &Client,
    endpoint: &str,
    topic: &str,
    target_duration: i64,
    model: &str,
    api_key: &str,
) -> Result<GeneratedScript, GroqError> {
    let prompt = format!(
        "Write a compelling {target_duration}-second short-form video narration about {topic}. Return narration only."
    );
    for attempt in 0..3 {
        let response = client
            .post(endpoint)
            .bearer_auth(api_key)
            .json(&RequestBody {
                model,
                messages: [Message {
                    role: "user",
                    content: &prompt,
                }],
            })
            .send()
            .await;
        match response {
            Ok(response) if response.status().is_success() => {
                let body: ResponseBody = response.json().await.map_err(|_| GroqError {
                    code: "invalid_provider_response",
                    message: "Groq returned malformed data.".into(),
                    retryable: false,
                })?;
                let content = body
                    .choices
                    .into_iter()
                    .next()
                    .map(|choice| choice.message.content.trim().to_owned())
                    .filter(|content| !content.is_empty())
                    .ok_or_else(|| GroqError {
                        code: "empty_provider_response",
                        message: "Groq returned an empty script.".into(),
                        retryable: false,
                    })?;
                let summary = Some(content.chars().take(180).collect());
                let keywords = keywords(&content);
                return Ok(GeneratedScript {
                    prompt,
                    content,
                    summary,
                    keywords,
                });
            }
            Ok(response) => {
                let status = response.status();
                let retryable = matches!(
                    status,
                    StatusCode::TOO_MANY_REQUESTS
                        | StatusCode::INTERNAL_SERVER_ERROR
                        | StatusCode::SERVICE_UNAVAILABLE
                );
                if retryable && attempt < 2 {
                    let delay = retry_delay(response.headers().get(RETRY_AFTER), attempt);
                    tokio::time::sleep(delay).await;
                    continue;
                }
                return Err(status_error(status, retryable));
            }
            Err(error) => {
                let retryable = error.is_timeout() || error.is_connect() || error.is_request();
                if retryable && attempt < 2 {
                    tokio::time::sleep(backoff(attempt)).await;
                    continue;
                }
                return Err(GroqError {
                    code: if error.is_timeout() {
                        "provider_timeout"
                    } else {
                        "provider_network_error"
                    },
                    message: "Could not reach Groq. Check your connection and try again.".into(),
                    retryable,
                });
            }
        }
    }
    Err(internal_error("Groq attempts exhausted".into()))
}

fn retry_delay(value: Option<&reqwest::header::HeaderValue>, attempt: usize) -> Duration {
    value
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<u64>().ok())
        .map(Duration::from_secs)
        .map(|d| d.min(MAX_RETRY_DELAY))
        .unwrap_or_else(|| backoff(attempt))
}
fn backoff(attempt: usize) -> Duration {
    Duration::from_secs(1 << attempt)
}
fn status_error(status: StatusCode, retryable: bool) -> GroqError {
    let (code, message) = match status {
        StatusCode::UNAUTHORIZED => ("authentication_failed", "The Groq API key is invalid."),
        StatusCode::FORBIDDEN => (
            "permission_denied",
            "The Groq account cannot use this model.",
        ),
        StatusCode::BAD_REQUEST => ("invalid_request", "Groq rejected the script request."),
        StatusCode::TOO_MANY_REQUESTS => (
            "rate_limited",
            "Groq is rate limiting requests. Try again shortly.",
        ),
        _ => ("provider_error", "Groq could not generate the script."),
    };
    GroqError {
        code,
        message: message.into(),
        retryable,
    }
}
fn internal_error(message: String) -> GroqError {
    GroqError {
        code: "internal_error",
        message,
        retryable: false,
    }
}
fn keywords(content: &str) -> Vec<String> {
    let mut result = Vec::new();
    for word in content
        .split_whitespace()
        .map(|w| {
            w.trim_matches(|c: char| !c.is_alphanumeric())
                .to_lowercase()
        })
        .filter(|w| w.len() > 5)
    {
        if !result.contains(&word) {
            result.push(word);
        }
        if result.len() == 8 {
            break;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{Read, Write},
        net::TcpListener,
        sync::{
            atomic::{AtomicUsize, Ordering},
            Arc,
        },
        thread,
    };

    fn server(responses: Vec<(&'static str, &'static str)>) -> (String, Arc<AtomicUsize>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let attempts = Arc::new(AtomicUsize::new(0));
        let counter = attempts.clone();
        thread::spawn(move || {
            for (status, body) in responses {
                let (mut stream, _) = listener.accept().unwrap();
                counter.fetch_add(1, Ordering::SeqCst);
                let mut request = [0; 4096];
                let _ = stream.read(&mut request);
                let reply=format!("HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len());
                stream.write_all(reply.as_bytes()).unwrap();
            }
        });
        (format!("http://{address}"), attempts)
    }

    fn client(timeout: Duration) -> Client {
        Client::builder().timeout(timeout).build().unwrap()
    }

    #[test]
    fn retry_after_is_capped() {
        assert_eq!(
            retry_delay(Some(&reqwest::header::HeaderValue::from_static("999")), 0),
            MAX_RETRY_DELAY
        );
    }
    #[test]
    fn extracts_unique_keywords() {
        assert_eq!(
            keywords("Amazing amazing purple videos quickly"),
            vec!["amazing", "purple", "videos", "quickly"]
        );
    }

    #[tokio::test]
    async fn parses_successful_response() {
        let (url, attempts) = server(vec![(
            "200 OK",
            r#"{"choices":[{"message":{"content":"A real script"}}]}"#,
        )]);
        let result = generate_with_client(
            &client(Duration::from_secs(2)),
            &url,
            "topic",
            60,
            "model",
            "secret",
        )
        .await
        .unwrap();
        assert_eq!(result.content, "A real script");
        assert_eq!(attempts.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn rejects_empty_response() {
        let (url, _) = server(vec![(
            "200 OK",
            r#"{"choices":[{"message":{"content":"  "}}]}"#,
        )]);
        assert_eq!(
            generate_with_client(
                &client(Duration::from_secs(2)),
                &url,
                "topic",
                60,
                "model",
                "secret"
            )
            .await
            .unwrap_err()
            .code,
            "empty_provider_response"
        );
    }

    #[tokio::test]
    async fn unauthorized_is_not_retried() {
        let (url, attempts) = server(vec![("401 Unauthorized", "{}")]);
        assert_eq!(
            generate_with_client(
                &client(Duration::from_secs(2)),
                &url,
                "topic",
                60,
                "model",
                "secret"
            )
            .await
            .unwrap_err()
            .code,
            "authentication_failed"
        );
        assert_eq!(attempts.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn rate_limit_retries_then_succeeds() {
        let (url, attempts) = server(vec![
            ("429 Too Many Requests", "{}"),
            ("200 OK", r#"{"choices":[{"message":{"content":"done"}}]}"#),
        ]);
        assert!(generate_with_client(
            &client(Duration::from_secs(2)),
            &url,
            "topic",
            60,
            "model",
            "secret"
        )
        .await
        .is_ok());
        assert_eq!(attempts.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn provider_errors_stop_after_three_total_attempts() {
        for status in ["500 Internal Server Error", "503 Service Unavailable"] {
            let (url, attempts) = server(vec![(status, "{}"), (status, "{}"), (status, "{}")]);
            let error = generate_with_client(
                &client(Duration::from_secs(2)),
                &url,
                "topic",
                60,
                "model",
                "secret",
            )
            .await
            .unwrap_err();
            assert!(error.retryable);
            assert_eq!(attempts.load(Ordering::SeqCst), 3);
        }
    }

    #[tokio::test]
    async fn timeouts_stop_after_three_total_attempts() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let attempts = Arc::new(AtomicUsize::new(0));
        let counter = attempts.clone();
        thread::spawn(move || {
            for _ in 0..3 {
                let (_stream, _) = listener.accept().unwrap();
                counter.fetch_add(1, Ordering::SeqCst);
                thread::sleep(Duration::from_millis(80));
            }
        });
        let error = generate_with_client(
            &client(Duration::from_millis(20)),
            &url,
            "topic",
            60,
            "model",
            "secret",
        )
        .await
        .unwrap_err();
        assert_eq!(error.code, "provider_timeout");
        assert_eq!(attempts.load(Ordering::SeqCst), 3);
    }
}
