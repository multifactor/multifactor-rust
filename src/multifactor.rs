//! The SDK's one type. It has every call of the API (`Resources`, made from
//! the document), and makes by itself what only the API key's kept half can:
//! a portal's two halves, and a session's link, keyed code, and start token.
//! An app never needs the command to do any of it.

use std::collections::HashMap;
use std::ops::Deref;
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};

use crate::client::{ApiClient, ClientOptions, RequestOptions};
use crate::crypto::{self, Envelope, StartLink};
use crate::generated::client::Resources;
use crate::generated::models::{
    Account, CreatePortal, KeyedCode, Locked, Portal, SecretLocks, StartSession, StartSessionLink,
};
use crate::generated::resources::{AccountsResource, PortalsResource, SessionsResource};
use crate::session::StartedSession;
use crate::Error;

/// Every call of the API, by resource, and what the SDK does by itself.
///
/// `Multifactor::new()` reads `MULTIFACTOR_API_KEY`, and calls
/// `https://api.multifactor.com/v1` or `MULTIFACTOR_API_URL`.
#[derive(Debug, Clone)]
pub struct Multifactor {
    resources: Resources,
    /// Portals, made with their halves by the SDK.
    pub portals: Portals,
    /// Sessions, started by the SDK alone.
    pub sessions: Sessions,
    api: ApiClient,
}

impl Deref for Multifactor {
    type Target = Resources;
    fn deref(&self) -> &Resources {
        &self.resources
    }
}

impl Multifactor {
    pub fn new() -> Result<Multifactor, Error> {
        Multifactor::with_options(ClientOptions::default())
    }

    pub fn with_options(options: ClientOptions) -> Result<Multifactor, Error> {
        let api = ApiClient::new(options)?;
        let resources = Resources::new(api.clone());
        let secrets = AppSecrets {
            api: api.clone(),
            accounts: resources.accounts.clone(),
            state: Arc::default(),
        };
        Ok(Multifactor {
            portals: Portals {
                resource: resources.portals.clone(),
                secrets: secrets.clone(),
            },
            sessions: Sessions {
                resource: resources.sessions.clone(),
                secrets,
                accounts: resources.accounts.clone(),
            },
            resources,
            api,
        })
    }

    /// The client the calls go through.
    pub fn client(&self) -> &ApiClient {
        &self.api
    }
}

fn envelope_of(locked: &Locked) -> Envelope {
    Envelope {
        m: locked.m.clone(),
        iv: locked.iv.clone(),
        ct: locked.ct.clone(),
    }
}

#[derive(Default)]
struct SecretsState {
    locks: Option<SecretLocks>,
    opened: HashMap<i64, Vec<u8>>,
}

/// The app's secret: our API hands each key its locked copy
/// of every version, and the SDK opens one with the key's kept half, which
/// never leaves this process. It is kept in memory only.
#[derive(Clone)]
struct AppSecrets {
    api: ApiClient,
    accounts: AccountsResource,
    state: Arc<Mutex<SecretsState>>,
}

impl std::fmt::Debug for AppSecrets {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("AppSecrets")
    }
}

impl AppSecrets {
    fn forget(&self) {
        let mut state = self.state.lock().expect("the secrets' lock");
        state.locks = None;
        state.opened.clear();
    }

    async fn read(&self, again: bool) -> Result<SecretLocks, Error> {
        if !again {
            if let Some(locks) = self.state.lock().expect("the secrets' lock").locks.clone() {
                return Ok(locks);
            }
        }
        let locks = self.accounts.secret_locks().await?;
        self.state.lock().expect("the secrets' lock").locks = Some(locks.clone());
        Ok(locks)
    }

    async fn current(&self) -> Result<(String, i64, Vec<u8>), Error> {
        let locks = self.read(false).await?;
        let secret = self.version(locks.secret_version).await?;
        Ok((locks.app, locks.secret_version, secret))
    }

    async fn version(&self, version: i64) -> Result<Vec<u8>, Error> {
        if let Some(secret) = self
            .state
            .lock()
            .expect("the secrets' lock")
            .opened
            .get(&version)
        {
            return Ok(secret.clone());
        }
        let kept = self
            .api
            .api_key()
            .kept
            .clone()
            .ok_or(Error::NeedsKeptHalf)?;
        let mut locks = self.read(false).await?;
        if !locks.locks.iter().any(|lock| lock.version == version) {
            // A version made since the locks were read: read them once more.
            locks = self.read(true).await?;
        }
        let entry = locks
            .locks
            .iter()
            .find(|lock| lock.version == version)
            .ok_or_else(|| {
                Error::Crypto(crypto::CryptoError {
                    code: "malformed",
                    message: format!(
                        "This key holds no lock for version {version} of the app's secret."
                    ),
                })
            })?;
        let secret =
            crypto::open_app_secret(&locks.app, &locks.key, &kept, &envelope_of(&entry.lock))?;
        self.state
            .lock()
            .expect("the secrets' lock")
            .opened
            .insert(version, secret.clone());
        Ok(secret)
    }
}

fn secret_replaced(error: &Error) -> bool {
    matches!(error, Error::Api(api) if api.code == "secret_replaced")
}

/// The portal calls; `create` makes a portal with its halves.
#[derive(Debug, Clone)]
pub struct Portals {
    resource: PortalsResource,
    secrets: AppSecrets,
}

impl Deref for Portals {
    type Target = PortalsResource;
    fn deref(&self) -> &PortalsResource {
        &self.resource
    }
}

/// A portal, and the page's half for the developer's page to hand the
/// window. A phone portal's halves both went to our API, so it has none.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreatedPortal {
    #[serde(flatten)]
    pub portal: Portal,
    pub page_half: Option<String>,
}

impl Portals {
    /// Make a portal: the SDK picks its `n`, derives its two halves from the
    /// app's current secret, and sends our API its half (both, for a
    /// `phone` portal). It fills `n`, `api_half`, `page_half` and
    /// `secret_version` itself; any given are replaced.
    pub async fn create(
        &self,
        body: &CreatePortal,
        options: &RequestOptions,
    ) -> Result<CreatedPortal, Error> {
        let phone = body.form.as_deref() == Some("phone");
        for attempt in 0..2 {
            let (_, version, secret) = self.secrets.current().await?;
            let n = crypto::new_portal_salt();
            let halves = crypto::portal_halves(&secret, &n)?;
            let sent = CreatePortal {
                n,
                api_half: halves.api_half.clone(),
                page_half: phone.then(|| halves.page_half.clone()),
                secret_version: version,
                ..body.clone()
            };
            // A new body is a new call: it carries a retry key of its own.
            let options = if attempt == 0 {
                options.clone()
            } else {
                RequestOptions::default()
            };
            match self.resource.create(&sent, &options).await {
                Ok(portal) => {
                    return Ok(CreatedPortal {
                        portal,
                        page_half: (!phone).then_some(halves.page_half),
                    })
                }
                Err(error) if attempt == 0 && secret_replaced(&error) => self.secrets.forget(),
                Err(error) => return Err(error),
            }
        }
        unreachable!("the second try returns")
    }
}

/// The session calls; `start` starts a session by itself.
#[derive(Debug, Clone)]
pub struct Sessions {
    resource: SessionsResource,
    secrets: AppSecrets,
    accounts: AccountsResource,
}

impl Deref for Sessions {
    type Target = SessionsResource;
    fn deref(&self) -> &SessionsResource {
        &self.resource
    }
}

impl Sessions {
    /// Start a session on a connected account: one visit, by one browser.
    /// The SDK opens the share with the halves of its own
    /// version of the app's secret, makes the session's link and key itself
    /// (our API never sees the key), proves the start with the
    /// share's keyed code, and sends the start token of the app's current
    /// secret. It fills `link`, `code`, `secret_version` and `start_token`.
    pub async fn start(
        &self,
        body: &StartSession,
        options: &RequestOptions,
    ) -> Result<StartedSession, Error> {
        let account: Account = self.accounts.get(&body.account).await?;
        let share_secret = self.secrets.version(account.secret_version).await?;
        let halves = crypto::portal_halves(&share_secret, &account.n)?;
        let share_key = crypto::open_share_key(&halves, &envelope_of(&account.share_key))?;
        let code_key = crypto::session_code_key(&halves)?;
        let mode = body.mode.clone().unwrap_or_else(|| "browser".to_string());
        for attempt in 0..2 {
            let link = crypto::new_session_link(&share_key, None)?;
            let start = StartLink {
                id: link.id.clone(),
                verifier: link.verifier.clone(),
                wrapped: link.wrapped.clone(),
            };
            let code = crypto::session_code(&code_key, &account.id, &start, &mode, None, None)?;
            let (app_id, version, secret) = self.secrets.current().await?;
            let sent = StartSession {
                mode: Some(mode.clone()),
                link: StartSessionLink {
                    id: start.id,
                    verifier: start.verifier,
                    wrapped: Locked {
                        m: start.wrapped.m,
                        iv: start.wrapped.iv,
                        ct: start.wrapped.ct,
                    },
                },
                code: KeyedCode {
                    at: code.at,
                    nonce: code.nonce,
                    mac: code.mac,
                },
                secret_version: version,
                start_token: crypto::start_token(&secret, &app_id)?,
                ..body.clone()
            };
            let options = if attempt == 0 {
                options.clone()
            } else {
                RequestOptions::default()
            };
            match self.resource.start(&sent, &options).await {
                Ok(session) => {
                    return Ok(StartedSession::new(
                        session,
                        link.key,
                        self.resource.clone(),
                    ))
                }
                Err(error) if attempt == 0 && secret_replaced(&error) => self.secrets.forget(),
                Err(error) => return Err(error),
            }
        }
        unreachable!("the second try returns")
    }
}
