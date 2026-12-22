//! A started session, and the ways in that it offers: the
//! cookie a browser tool sets before it opens the address, the one header a
//! tool that keeps no cookies sends with every request, and the key a tool
//! that can only open an address and type types on the session's own key
//! page. The address alone opens nothing: each way needs the key.
//! Rust has no official Playwright, so there is no `attach` here.
//!
//! And checking a webhook in one call.

use std::ops::Deref;

use serde::Serialize;

use crate::crypto;
use crate::generated::models::{Session, WebhookEvent};
use crate::generated::resources::SessionsResource;
use crate::Error;

/// Parallax's key cookie: `__Host-`, so `Secure`, `Path=/`, and no
/// `Domain`; `HttpOnly`; `SameSite=Lax`.
pub const SESSION_COOKIE: &str = "__Host-plx-session-sync-key";

/// The header a tool that keeps no cookies sends.
pub const SESSION_HEADER: &str = "x-multifactor-session-key";

/// The cookie a browser tool sets before it opens the session's address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionCookie {
    pub name: &'static str,
    pub value: String,
    /// The session's own host: the cookie's only host, as `__Host-` needs.
    pub host: String,
    pub path: &'static str,
    pub secure: bool,
    pub http_only: bool,
    pub same_site: &'static str,
}

/// Someone else opened the session first: the SDK ended it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionClaimed {
    pub session_id: String,
    pub ip: String,
    pub browser: String,
}

impl std::fmt::Display for SessionClaimed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Session {} was already claimed by {} at {}, so the SDK ended it. Start a new session.",
            self.session_id, self.browser, self.ip
        )
    }
}

/// A started session: the session as the API answered it, and its key,
/// which is not in its JSON, so a log of the session holds no key.
#[derive(Debug, Clone, Serialize)]
pub struct StartedSession {
    #[serde(flatten)]
    session: Session,
    #[serde(skip)]
    key: String,
    #[serde(skip)]
    sessions: SessionsResource,
}

impl Deref for StartedSession {
    type Target = Session;
    fn deref(&self) -> &Session {
        &self.session
    }
}

impl StartedSession {
    pub(crate) fn new(session: Session, key: String, sessions: SessionsResource) -> StartedSession {
        StartedSession {
            session,
            key,
            sessions,
        }
    }

    /// The session's key, 64 hex: the cookie's value, the header's, and what
    /// a tool types on the session's key page. Our API never saw it.
    pub fn key(&self) -> &str {
        &self.key
    }

    /// The session's own host, from the address our API answered: never a
    /// fixed domain, since each stage has its own.
    pub fn host(&self) -> String {
        reqwest::Url::parse(&self.session.address)
            .ok()
            .and_then(|url| {
                url.host_str().map(|host| {
                    url.port()
                        .map_or(host.to_string(), |port| format!("{host}:{port}"))
                })
            })
            .unwrap_or_default()
    }

    pub fn cookie(&self) -> SessionCookie {
        SessionCookie {
            name: SESSION_COOKIE,
            value: self.key.clone(),
            host: self.host(),
            path: "/",
            secure: true,
            http_only: true,
            same_site: "Lax",
        }
    }

    /// The one header a tool that keeps no cookies sends with every request.
    /// It opens only a session started with mode `header`.
    pub fn header(&self) -> (&'static str, &str) {
        (SESSION_HEADER, &self.key)
    }

    /// End the session now (`ended_by_app`).
    pub async fn end(&self) -> Result<Session, Error> {
        self.sessions
            .end(&self.session.id, &Default::default())
            .await
    }

    /// Ends the session and gives `Error::SessionClaimed` when the API says
    /// someone claimed it: a browser tool calls it when the session's address
    /// refuses its key.
    pub async fn end_if_claimed(&self) -> Result<(), Error> {
        let now = self.sessions.get(&self.session.id).await?;
        let Some(claimed) = now.claimed_by else {
            return Ok(());
        };
        if now.status != "ended" {
            self.end().await?;
        }
        Err(Error::SessionClaimed(SessionClaimed {
            session_id: self.session.id.clone(),
            ip: claimed.ip,
            browser: claimed.browser,
        }))
    }

    /// The session as the API answered it.
    pub fn session(&self) -> &Session {
        &self.session
    }
}

/// Check a delivery in one call, Standard Webhooks 1.0.0: its body exactly
/// as it arrived, the `webhook-id`, `webhook-timestamp` and
/// `webhook-signature` headers (by any case), and the endpoint's `whsec_`
/// secret (or both, while a roll's old one still signs). Refuses one more
/// than five minutes old; gives its event.
pub fn verify_webhook<'a>(
    body: &str,
    headers: impl IntoIterator<Item = (&'a str, &'a str)>,
    secrets: &[&str],
) -> Result<WebhookEvent, Error> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);
    verify_webhook_at(body, headers, secrets, now)
}

/// `verify_webhook` at a given time, in seconds since 1970.
pub fn verify_webhook_at<'a>(
    body: &str,
    headers: impl IntoIterator<Item = (&'a str, &'a str)>,
    secrets: &[&str],
    now: i64,
) -> Result<WebhookEvent, Error> {
    let (mut id, mut timestamp, mut signature) = (None, None, None);
    for (name, value) in headers {
        match name.to_ascii_lowercase().as_str() {
            "webhook-id" => id = Some(value),
            "webhook-timestamp" => timestamp = Some(value),
            "webhook-signature" => signature = Some(value),
            _ => {}
        }
    }
    let missing = |name: &str| {
        Error::Crypto(crypto::CryptoError {
            code: "malformed",
            message: format!("The delivery has no {name} header."),
        })
    };
    let id = id.ok_or_else(|| missing("webhook-id"))?;
    let timestamp = timestamp.ok_or_else(|| missing("webhook-timestamp"))?;
    let signature = signature.ok_or_else(|| missing("webhook-signature"))?;
    crypto::verify_webhook_parts(secrets, id, timestamp, signature, body, now)?;
    Ok(serde_json::from_str(body)?)
}
