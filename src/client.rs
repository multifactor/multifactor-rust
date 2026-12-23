//! How every call reaches the API:
//! JSON over `https://api.multifactor.com/v1` (or `MULTIFACTOR_API_URL`), the
//! key's sent half as a bearer token and never the kept half, a retry key on
//! every call that makes something, long lists a page at a time, and one
//! error shape.

use std::sync::Arc;
use std::time::Duration;

use serde::de::DeserializeOwned;
use serde::Deserialize;

use crate::crypto::random_bytes;
use crate::generated::client::VERSION;
use crate::Error;

/// The API's address. Each call's path carries its version, `/v1/...`.
pub const DEFAULT_API_URL: &str = "https://api.multifactor.com/v1";

pub(crate) const ERRORS_PAGE: &str = "https://multifactor.com/docs/api/errors";

/// An API key as the SDK holds it. Every call sends
/// `mf_<id>.<sent half>` and nothing more: the kept half never leaves the
/// developer's server, and a whole key is never sent.
#[derive(Clone)]
pub struct ApiKey {
    /// The key's short id, safe to show.
    pub id: String,
    /// What every call sends: `mf_<id>.<sent half>`.
    pub sent: String,
    pub(crate) kept: Option<String>,
}

impl std::fmt::Debug for ApiKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ApiKey(mf_{}.…)", self.id)
    }
}

impl ApiKey {
    /// Reads a key as given.
    pub fn parse(value: &str) -> Result<ApiKey, Error> {
        let key = value.trim();
        let rest = key.strip_prefix("mf_").ok_or(Error::InvalidApiKey)?;
        let parts: Vec<&str> = rest.split('.').collect();
        let id_ok = |id: &str| {
            id.len() == 12
                && id
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || (b'2'..=b'7').contains(&b))
        };
        let half_ok = |half: &str| {
            half.len() == 43
                && half
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        };
        match parts.as_slice() {
            [id, sent, kept] if id_ok(id) && half_ok(sent) && half_ok(kept) => Ok(ApiKey {
                id: id.to_string(),
                sent: format!("mf_{id}.{sent}"),
                kept: Some(kept.to_string()),
            }),
            [id, sent] if id_ok(id) && half_ok(sent) => Ok(ApiKey {
                id: id.to_string(),
                sent: format!("mf_{id}.{sent}"),
                kept: None,
            }),
            _ => Err(Error::InvalidApiKey),
        }
    }

    /// Whether the SDK holds the whole key, which opens the app's secret.
    pub fn has_kept_half(&self) -> bool {
        self.kept.is_some()
    }
}

/// An answer from the API that is not a success: the API's code, its
/// sentence, and the code's entry on the errors page. 402 and 429 add which
/// limit, the count now, what is allowed, and when it starts again; 429 also
/// gives Retry-After.
#[derive(Debug, Clone)]
pub struct ApiError {
    pub status: u16,
    pub code: String,
    pub message: String,
    pub docs_url: String,
    pub limit: Option<String>,
    pub used: Option<i64>,
    pub allowed: Option<i64>,
    pub resets_at: Option<String>,
    pub retry_after: Option<Duration>,
    /// The whole `error` object the API answered.
    pub body: serde_json::Value,
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} ({}: {})", self.message, self.code, self.docs_url)
    }
}

impl ApiError {
    fn from_response(status: u16, text: &str, retry_after: Option<&str>) -> ApiError {
        let wait = retry_after
            .and_then(|value| value.trim().parse::<f64>().ok())
            .filter(|s| *s >= 0.0)
            .map(Duration::from_secs_f64);
        #[derive(Deserialize)]
        struct Envelope {
            error: serde_json::Value,
        }
        if let Ok(Envelope { error }) = serde_json::from_str::<Envelope>(text) {
            if let (Some(code), Some(message)) = (
                error.get("code").and_then(|v| v.as_str()),
                error.get("message").and_then(|v| v.as_str()),
            ) {
                let text =
                    |name: &str| error.get(name).and_then(|v| v.as_str()).map(str::to_string);
                return ApiError {
                    status,
                    code: code.to_string(),
                    message: message.to_string(),
                    docs_url: text("docs_url").unwrap_or_else(|| format!("{ERRORS_PAGE}#{code}")),
                    limit: text("limit"),
                    used: error.get("used").and_then(|v| v.as_i64()),
                    allowed: error.get("allowed").and_then(|v| v.as_i64()),
                    resets_at: text("resets_at"),
                    retry_after: wait,
                    body: error.clone(),
                };
            }
        }
        // One IP address that calls too often is refused before the API, which
        // can then add no code.
        let (code, docs_url) = if status == 429 {
            (
                "rate_limited".to_string(),
                format!("{ERRORS_PAGE}#rate_limited"),
            )
        } else {
            (format!("http_{status}"), ERRORS_PAGE.to_string())
        };
        ApiError {
            status,
            code,
            message: format!("The API answered {status} without an error of its own."),
            docs_url,
            limit: None,
            used: None,
            allowed: None,
            resets_at: None,
            retry_after: wait,
            body: serde_json::Value::Null,
        }
    }
}

/// Options of one call.
#[derive(Debug, Clone, Default)]
pub struct RequestOptions {
    /// The retry key of a call that makes something. One is made when it is
    /// left out.
    pub idempotency_key: Option<String>,
}

impl RequestOptions {
    pub fn idempotency_key(key: impl Into<String>) -> RequestOptions {
        RequestOptions {
            idempotency_key: Some(key.into()),
        }
    }
}

/// How a client is made.
#[derive(Debug, Clone, Default)]
pub struct ClientOptions {
    /// The app's API key. Without it, `MULTIFACTOR_API_KEY`.
    pub api_key: Option<String>,
    /// The API's address, with or without its `/v1`. Without it,
    /// `MULTIFACTOR_API_URL`, else `https://api.multifactor.com/v1`.
    pub base_url: Option<String>,
    /// How often a call that failed on the way, or was asked to wait, is
    /// sent again: 2 by default.
    pub max_retries: Option<u32>,
    /// How long one try may take: 60 seconds by default.
    pub timeout: Option<Duration>,
    /// The reqwest client the calls go through.
    pub http_client: Option<reqwest::Client>,
}

pub(crate) struct RequestSpec {
    pub method: &'static str,
    pub path: String,
    pub query: Vec<(String, String)>,
    pub body: Option<serde_json::Value>,
    pub idempotent: bool,
}

/// The address calls are made under: the given one without a trailing `/`
/// or `/v1`, since each call's path starts with its version.
pub fn api_origin(address: &str) -> String {
    let trimmed = address.trim_end_matches('/');
    trimmed.strip_suffix("/v1").unwrap_or(trimmed).to_string()
}

pub(crate) fn segment(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

pub(crate) fn add_query<T: ToString>(
    query: &mut Vec<(String, String)>,
    name: &str,
    value: &Option<T>,
) {
    if let Some(value) = value {
        query.push((name.to_string(), value.to_string()));
    }
}

fn env(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|value| !value.is_empty())
}

fn backoff(attempt: u32) -> Duration {
    let base = (500u64 << attempt.min(4)).min(8_000);
    let jitter = u64::from(random_bytes(2)[0]) * (base / 2) / 255;
    Duration::from_millis(base / 2 + jitter)
}

/// Sends the calls. `Multifactor` makes one; it is cheap to clone.
#[derive(Clone)]
pub struct ApiClient {
    inner: Arc<Inner>,
}

struct Inner {
    key: ApiKey,
    base_url: String,
    http: reqwest::Client,
    max_retries: u32,
}

impl std::fmt::Debug for ApiClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ApiClient")
            .field("key", &self.inner.key)
            .field("base_url", &self.inner.base_url)
            .finish()
    }
}

impl ApiClient {
    pub fn new(options: ClientOptions) -> Result<ApiClient, Error> {
        let key = options
            .api_key
            .or_else(|| env("MULTIFACTOR_API_KEY"))
            .ok_or(Error::NoApiKey)?;
        let key = ApiKey::parse(&key)?;
        let base_url = api_origin(
            &options
                .base_url
                .or_else(|| env("MULTIFACTOR_API_URL"))
                .unwrap_or_else(|| DEFAULT_API_URL.to_string()),
        );
        let http = match options.http_client {
            Some(client) => client,
            None => reqwest::Client::builder()
                .timeout(options.timeout.unwrap_or(Duration::from_secs(60)))
                .build()
                .map_err(|error| Error::Connection(error.to_string()))?,
        };
        Ok(ApiClient {
            inner: Arc::new(Inner {
                key,
                base_url,
                http,
                max_retries: options.max_retries.unwrap_or(2),
            }),
        })
    }

    /// The key as this client holds it.
    pub fn api_key(&self) -> &ApiKey {
        &self.inner.key
    }

    pub fn base_url(&self) -> &str {
        &self.inner.base_url
    }

    pub(crate) async fn request<T: DeserializeOwned>(
        &self,
        spec: RequestSpec,
        options: Option<&RequestOptions>,
    ) -> Result<T, Error> {
        let text = self.send(spec, options).await?;
        Ok(serde_json::from_str(if text.is_empty() {
            "null"
        } else {
            &text
        })?)
    }

    /// One call; its answer's text.
    pub(crate) async fn send(
        &self,
        spec: RequestSpec,
        options: Option<&RequestOptions>,
    ) -> Result<String, Error> {
        let retry_key = if spec.idempotent {
            Some(
                options
                    .and_then(|o| o.idempotency_key.clone())
                    .unwrap_or_else(|| crate::crypto::to_hex(&random_bytes(16))),
            )
        } else {
            None
        };
        // Safe to send again: a read, a removal, or a call with a retry key.
        let safe = spec.method == "GET" || spec.method == "DELETE" || retry_key.is_some();
        let url = format!("{}{}", self.inner.base_url, spec.path);
        let method = reqwest::Method::from_bytes(spec.method.as_bytes()).expect("an HTTP method");
        let mut attempt = 0u32;
        loop {
            let mut request = self
                .inner
                .http
                .request(method.clone(), &url)
                .query(&spec.query)
                .header("accept", "application/json")
                .header("authorization", format!("Bearer {}", self.inner.key.sent))
                .header("user-agent", format!("multifactor-rust/{VERSION}"));
            if let Some(body) = &spec.body {
                request = request.json(body);
            }
            if let Some(key) = &retry_key {
                request = request.header("idempotency-key", key);
            }
            let response = match request.send().await {
                Ok(response) => response,
                Err(error) => {
                    if safe && attempt < self.inner.max_retries {
                        tokio::time::sleep(backoff(attempt)).await;
                        attempt += 1;
                        continue;
                    }
                    return Err(Error::Connection(format!(
                        "Could not reach the Multifactor API at {}: {error}",
                        self.inner.base_url
                    )));
                }
            };
            let status = response.status().as_u16();
            let retry_after = response
                .headers()
                .get("retry-after")
                .and_then(|v| v.to_str().ok())
                .map(str::to_string);
            let text = response
                .text()
                .await
                .map_err(|error| Error::Connection(error.to_string()))?;
            if (200..300).contains(&status) {
                return Ok(text);
            }
            let error = ApiError::from_response(status, &text, retry_after.as_deref());
            match self.retry_wait(&error, safe, attempt) {
                Some(wait) => {
                    tokio::time::sleep(wait).await;
                    attempt += 1;
                }
                None => return Err(Error::Api(error)),
            }
        }
    }

    fn retry_wait(&self, error: &ApiError, safe: bool, attempt: u32) -> Option<Duration> {
        if attempt >= self.inner.max_retries {
            return None;
        }
        if error.status == 429 {
            // A refused call changed nothing, so it is always safe to send
            // again, when the wait is short enough to be worth it.
            let wait = error.retry_after.unwrap_or_else(|| backoff(attempt));
            return (wait <= Duration::from_secs(60)).then_some(wait);
        }
        if safe && matches!(error.status, 502..=504) {
            return Some(backoff(attempt));
        }
        None
    }

    pub(crate) async fn list<T: DeserializeOwned>(
        &self,
        spec: RequestSpec,
        options: Option<&RequestOptions>,
    ) -> Result<Page<T>, Error> {
        let query = spec.query.clone();
        let path = spec.path.clone();
        let method = spec.method;
        let body: PageBody<T> = self.request(spec, options).await?;
        Ok(Page {
            data: body.data,
            next_cursor: body.next_cursor,
            api: self.clone(),
            method,
            path,
            query,
        })
    }
}

#[derive(Deserialize)]
struct PageBody<T> {
    data: Vec<T>,
    next_cursor: Option<String>,
}

/// One page of a list call.
#[derive(Debug, Clone)]
pub struct Page<T> {
    pub data: Vec<T>,
    pub next_cursor: Option<String>,
    api: ApiClient,
    method: &'static str,
    path: String,
    query: Vec<(String, String)>,
}

impl<T: DeserializeOwned> Page<T> {
    pub fn has_next_page(&self) -> bool {
        self.next_cursor
            .as_deref()
            .is_some_and(|cursor| !cursor.is_empty())
    }

    /// The next page; `Error::LastPage` when there is none.
    pub async fn next_page(&self) -> Result<Page<T>, Error> {
        let cursor = self
            .next_cursor
            .clone()
            .filter(|c| !c.is_empty())
            .ok_or(Error::LastPage)?;
        let mut query: Vec<(String, String)> = self
            .query
            .iter()
            .filter(|(name, _)| name != "cursor")
            .cloned()
            .collect();
        query.push(("cursor".to_string(), cursor));
        self.api
            .list(
                RequestSpec {
                    method: self.method,
                    path: self.path.clone(),
                    query,
                    body: None,
                    idempotent: false,
                },
                None,
            )
            .await
    }

    /// Every item of the list: this page's and every one after it.
    pub async fn all(self) -> Result<Vec<T>, Error> {
        let mut page = self;
        let mut items = Vec::new();
        loop {
            let next = if page.has_next_page() {
                Some(page.next_page().await?)
            } else {
                None
            };
            items.append(&mut page.data);
            match next {
                Some(next) => page = next,
                None => return Ok(items),
            }
        }
    }
}
