//! Multifactor's SDK for Rust: `cargo add multifactor`.
//!
//! Every call of the API, by resource (generated from the API's document
//! into `generated`), and what the SDK does by itself with the API key's kept
//! half: a portal's two halves, and starting a session.

mod client;
pub mod crypto;
#[doc(hidden)]
#[rustfmt::skip]
pub mod generated;
mod multifactor;
mod session;

pub use client::{
    api_origin, ApiClient, ApiError, ApiKey, ClientOptions, Page, RequestOptions, DEFAULT_API_URL,
};
pub use generated::calls::{Call, CALLS};
pub use generated::client::{Resources, VERSION};
pub use generated::models::*;
pub use generated::resources::*;
pub use multifactor::{CreatedPortal, Multifactor, Portals, Sessions};
pub use session::{
    verify_webhook, verify_webhook_at, SessionClaimed, SessionCookie, StartedSession,
    SESSION_COOKIE, SESSION_HEADER,
};

/// What a call can fail with.
#[derive(Debug)]
pub enum Error {
    /// The API answered, and not with a success.
    Api(ApiError),
    /// The API could not be reached, or did not answer in time.
    Connection(String),
    /// No key was given, and `MULTIFACTOR_API_KEY` is not set.
    NoApiKey,
    /// What was given is not a Multifactor API key.
    InvalidApiKey,
    /// The call needs the whole key, with its kept half.
    NeedsKeptHalf,
    /// A step of the cryptography refused, or a webhook was not ours or not now.
    Crypto(crypto::CryptoError),
    /// Someone else opened the session first; the SDK ended it.
    SessionClaimed(SessionClaimed),
    /// `next_page` was asked of the last page.
    LastPage,
    /// An answer, or a body, was not the JSON it should be.
    Json(serde_json::Error),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Api(error) => error.fmt(f),
            Error::Connection(message) => f.write_str(message),
            Error::NoApiKey => f.write_str("No API key: pass api_key, or set MULTIFACTOR_API_KEY."),
            Error::InvalidApiKey => f.write_str("That is not a Multifactor API key. A key starts with mf_; copy it again from the console's API keys page."),
            Error::NeedsKeptHalf => f.write_str("This call needs the whole API key, with its kept half: the SDK uses that half to open the app's secret, and never sends it."),
            Error::Crypto(error) => error.fmt(f),
            Error::SessionClaimed(claimed) => claimed.fmt(f),
            Error::LastPage => f.write_str("This is the last page."),
            Error::Json(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for Error {}

impl From<serde_json::Error> for Error {
    fn from(error: serde_json::Error) -> Error {
        Error::Json(error)
    }
}

impl From<crypto::CryptoError> for Error {
    fn from(error: crypto::CryptoError) -> Error {
        Error::Crypto(error)
    }
}

impl Error {
    /// The API's code, when the API answered.
    pub fn code(&self) -> Option<&str> {
        match self {
            Error::Api(error) => Some(&error.code),
            Error::Crypto(error) => Some(error.code),
            _ => None,
        }
    }
}
