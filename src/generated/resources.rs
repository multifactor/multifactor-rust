// Generated from apps/api/public/openapi.json by sdks/generator. Do not edit.

#![allow(clippy::all)]
use super::models::{Account, ConfirmPortal, CreatePortal, CreateWebhookEndpoint, Deleted, Event, EventType, LogLine, Portal, SecretLocks, SendEvent, Service, Session, SessionsStatus, StartSession, UpdateAccount, UpdateWebhookEndpoint, Usage, ViewerEnded, ViewerToken, WebhookDelivery, WebhookEndpoint, WebhookEndpointSecret, WebhookEndpointWithSecret};
use crate::client::{add_query, segment, ApiClient, Page, RequestOptions, RequestSpec};
use crate::Error;

/// The query parameters of `services.list`.
#[derive(Debug, Clone, Default)]
pub struct ServicesListParams {
    /// Part of a name or a domain.
    pub q: Option<String>,
    /// How many to answer, 1 to 100.
    pub limit: Option<i64>,
    /// The `next_cursor` of the page before, to read the next one.
    pub cursor: Option<String>,
}

/// The calls of `services`.
#[derive(Debug, Clone)]
pub struct ServicesResource {
    pub(crate) api: ApiClient,
}

impl ServicesResource {
    pub(crate) fn new(api: ApiClient) -> Self {
        Self {
            api,
        }
    }

    /// List services
    ///
    /// The sites Multifactor lists, a page at a time, with the access levels each has. Search with `q`, by name or domain.
    pub async fn list(&self, params: &ServicesListParams) -> Result<Page<Service>, Error> {
        let mut query: Vec<(String, String)> = Vec::new();
        add_query(&mut query, "q", &params.q);
        add_query(&mut query, "limit", &params.limit);
        add_query(&mut query, "cursor", &params.cursor);
        self.api.list(RequestSpec { method: "GET", path: "/v1/services".to_string(), query, body: None, idempotent: false }, None).await
    }

    /// Get a service
    ///
    /// One service, with its access levels, sign-in methods, and, where it has Custom, its groups and actions.
    pub async fn get(&self, service_id: &str) -> Result<Service, Error> {
        let query: Vec<(String, String)> = Vec::new();
        self.api.request(RequestSpec { method: "GET", path: format!("/v1/services/{}", segment(service_id)), query, body: None, idempotent: false }, None).await
    }
}

/// The calls of `portals`.
#[derive(Debug, Clone)]
pub struct PortalsResource {
    pub(crate) api: ApiClient,
}

impl PortalsResource {
    pub(crate) fn new(api: ApiClient) -> Self {
        Self {
            api,
        }
    }

    /// Create a portal
    ///
    /// Ask one person to share an account with the app (`connect`), to repair one (`repair`), or to give one more access (`change`). It names no person: the window asks who they are. The SDK derives the portal's two halves from the app's secret and sends `n`, the API's half, and `secret_version`. A level a service does not have is refused, never turned into Full access. At the plan's number of connected accounts, a `connect` portal is refused before the window opens.
    pub async fn create(&self, body: &CreatePortal, options: &RequestOptions) -> Result<Portal, Error> {
        let query: Vec<(String, String)> = Vec::new();
        self.api.request(RequestSpec { method: "POST", path: "/v1/portals".to_string(), query, body: Some(serde_json::to_value(body)?), idempotent: true }, Some(options)).await
    }

    /// Get a portal
    ///
    /// A portal and where it is: open, completed with its new account, abandoned, cancelled, or ended.
    pub async fn get(&self, portal_id: &str) -> Result<Portal, Error> {
        let query: Vec<(String, String)> = Vec::new();
        self.api.request(RequestSpec { method: "GET", path: format!("/v1/portals/{}", segment(portal_id)), query, body: None, idempotent: false }, None).await
    }

    /// Cancel a portal
    ///
    /// End an open portal. Nothing it would have shared is shared.
    pub async fn cancel(&self, portal_id: &str, options: &RequestOptions) -> Result<Portal, Error> {
        let query: Vec<(String, String)> = Vec::new();
        self.api.request(RequestSpec { method: "POST", path: format!("/v1/portals/{}/cancel", segment(portal_id)), query, body: None, idempotent: true }, Some(options)).await
    }

    /// Confirm a portal
    ///
    /// For a `phone` or `page` portal: the share takes effect only when the app's server confirms it, with the receipt the window added to the return link and, for `phone`, the one-time value the phone app kept. Both go in the body, never in an address. A share not confirmed within 10 minutes is undone.
    pub async fn confirm(&self, portal_id: &str, body: &ConfirmPortal, options: &RequestOptions) -> Result<Portal, Error> {
        let query: Vec<(String, String)> = Vec::new();
        self.api.request(RequestSpec { method: "POST", path: format!("/v1/portals/{}/confirm", segment(portal_id)), query, body: Some(serde_json::to_value(body)?), idempotent: true }, Some(options)).await
    }
}

/// The query parameters of `accounts.list`.
#[derive(Debug, Clone, Default)]
pub struct AccountsListParams {
    /// How many to answer, 1 to 100.
    pub limit: Option<i64>,
    /// The `next_cursor` of the page before, to read the next one.
    pub cursor: Option<String>,
}

/// The calls of `accounts`.
#[derive(Debug, Clone)]
pub struct AccountsResource {
    pub(crate) api: ApiClient,
}

impl AccountsResource {
    pub(crate) fn new(api: ApiClient) -> Self {
        Self {
            api,
        }
    }

    /// List accounts
    ///
    /// The app's connected accounts whose share has not ended, newest first. Keep each account's id beside your own user: it is the only way to know whose an account is.
    pub async fn list(&self, params: &AccountsListParams) -> Result<Page<Account>, Error> {
        let mut query: Vec<(String, String)> = Vec::new();
        add_query(&mut query, "limit", &params.limit);
        add_query(&mut query, "cursor", &params.cursor);
        self.api.list(RequestSpec { method: "GET", path: "/v1/accounts".to_string(), query, body: None, idempotent: false }, None).await
    }

    /// Get an account
    ///
    /// One account: its service, its masked sign-in name, its access, its end, and whether it is working, needs repair, is archived, has ended, or was stopped.
    pub async fn get(&self, account_id: &str) -> Result<Account, Error> {
        let query: Vec<(String, String)> = Vec::new();
        self.api.request(RequestSpec { method: "GET", path: format!("/v1/accounts/{}", segment(account_id)), query, body: None, idempotent: false }, None).await
    }

    /// Update an account
    ///
    /// Lower the app's access, or bring the share's end forward. Every running session above the new level, or past the new end, ends at once. More access is a `change` portal.
    pub async fn update(&self, account_id: &str, body: &UpdateAccount) -> Result<Account, Error> {
        let query: Vec<(String, String)> = Vec::new();
        self.api.request(RequestSpec { method: "PATCH", path: format!("/v1/accounts/{}", segment(account_id)), query, body: Some(serde_json::to_value(body)?), idempotent: false }, None).await
    }

    /// Disconnect an account
    ///
    /// Stop sharing: the app can no longer use the account, and its running sessions end.
    pub async fn disconnect(&self, account_id: &str, options: &RequestOptions) -> Result<Account, Error> {
        let query: Vec<(String, String)> = Vec::new();
        self.api.request(RequestSpec { method: "POST", path: format!("/v1/accounts/{}/disconnect", segment(account_id)), query, body: None, idempotent: true }, Some(options)).await
    }

    /// Get the app's secret, locked to this key
    ///
    /// Every version of the app's secret, each locked to the calling key's kept half, and the current version. The SDK reads it to open accounts and to make portals and sessions; you never call it yourself.
    pub async fn secret_locks(&self) -> Result<SecretLocks, Error> {
        let query: Vec<(String, String)> = Vec::new();
        self.api.request(RequestSpec { method: "GET", path: "/v1/secret_locks".to_string(), query, body: None, idempotent: false }, None).await
    }
}

/// The calls of `sessions.viewerTokens`.
#[derive(Debug, Clone)]
pub struct SessionsViewerTokensResource {
    pub(crate) api: ApiClient,
}

impl SessionsViewerTokensResource {
    pub(crate) fn new(api: ApiClient) -> Self {
        Self {
            api,
        }
    }

    /// Create a viewer token
    ///
    /// A token for one view of this session: its live view while it runs, or its replay for 14 days after. Spent on its first use, within 5 minutes. Who may watch is your call.
    pub async fn create(&self, session_id: &str, options: &RequestOptions) -> Result<ViewerToken, Error> {
        let query: Vec<(String, String)> = Vec::new();
        self.api.request(RequestSpec { method: "POST", path: format!("/v1/sessions/{}/viewer_tokens", segment(session_id)), query, body: None, idempotent: true }, Some(options)).await
    }
}

/// The calls of `sessions.viewers`.
#[derive(Debug, Clone)]
pub struct SessionsViewersResource {
    pub(crate) api: ApiClient,
}

impl SessionsViewersResource {
    pub(crate) fn new(api: ApiClient) -> Self {
        Self {
            api,
        }
    }

    /// End every view of a session
    ///
    /// Every open view of the session ends within 15 minutes.
    pub async fn end(&self, session_id: &str, options: &RequestOptions) -> Result<ViewerEnded, Error> {
        let query: Vec<(String, String)> = Vec::new();
        self.api.request(RequestSpec { method: "POST", path: format!("/v1/sessions/{}/viewers/end", segment(session_id)), query, body: None, idempotent: true }, Some(options)).await
    }
}

/// The query parameters of `sessions.list`.
#[derive(Debug, Clone, Default)]
pub struct SessionsListParams {
    /// Only this account's sessions.
    pub account: Option<String>,
    /// `waiting` to be claimed, `live`, or `ended`.
    pub status: Option<SessionsStatus>,
    /// How many to answer, 1 to 100.
    pub limit: Option<i64>,
    /// The `next_cursor` of the page before, to read the next one.
    pub cursor: Option<String>,
}

/// The query parameters of `sessions.log`.
#[derive(Debug, Clone, Default)]
pub struct SessionsLogParams {
    /// Only lines after this line's number.
    pub after: Option<i64>,
    /// How many to answer, 1 to 100.
    pub limit: Option<i64>,
    /// The `next_cursor` of the page before, to read the next one.
    pub cursor: Option<String>,
}

/// The calls of `sessions`.
#[derive(Debug, Clone)]
pub struct SessionsResource {
    pub(crate) api: ApiClient,
    pub viewer_tokens: SessionsViewerTokensResource,
    pub viewers: SessionsViewersResource,
}

impl SessionsResource {
    pub(crate) fn new(api: ApiClient) -> Self {
        Self {
            viewer_tokens: SessionsViewerTokensResource::new(api.clone()),
            viewers: SessionsViewersResource::new(api.clone()),
            api,
        }
    }

    /// List sessions
    ///
    /// The app's sessions, newest first, kept for 30 days after they end. Narrow it to one account or one status.
    pub async fn list(&self, params: &SessionsListParams) -> Result<Page<Session>, Error> {
        let mut query: Vec<(String, String)> = Vec::new();
        add_query(&mut query, "account", &params.account);
        add_query(&mut query, "status", &params.status);
        add_query(&mut query, "limit", &params.limit);
        add_query(&mut query, "cursor", &params.cursor);
        self.api.list(RequestSpec { method: "GET", path: "/v1/sessions".to_string(), query, body: None, idempotent: false }, None).await
    }

    /// Start a session
    ///
    /// Start one visit by the app's agent to one account. The SDK makes the session's address and key itself, proves the start with the share's keyed code, and sends the current secret's start token; our API never sees the session's key. One hour unless asked, 24 hours at most, and never past the share's end. An account can have several sessions at a time, and each counts by itself toward the plan. One at a time is best: they share one sign-in, and some sites sign out an account that two browsers use at once.
    pub async fn start(&self, body: &StartSession, options: &RequestOptions) -> Result<Session, Error> {
        let query: Vec<(String, String)> = Vec::new();
        self.api.request(RequestSpec { method: "POST", path: "/v1/sessions".to_string(), query, body: Some(serde_json::to_value(body)?), idempotent: true }, Some(options)).await
    }

    /// Get a session
    ///
    /// One session: its state, its times, its two counts, and why it ended.
    pub async fn get(&self, session_id: &str) -> Result<Session, Error> {
        let query: Vec<(String, String)> = Vec::new();
        self.api.request(RequestSpec { method: "GET", path: format!("/v1/sessions/{}", segment(session_id)), query, body: None, idempotent: false }, None).await
    }

    /// End a session
    ///
    /// End a session at once. Only this session ends: the account's others go on. Never refused by a limit, so an app at its cap can always free a place.
    pub async fn end(&self, session_id: &str, options: &RequestOptions) -> Result<Session, Error> {
        let query: Vec<(String, String)> = Vec::new();
        self.api.request(RequestSpec { method: "POST", path: format!("/v1/sessions/{}/end", segment(session_id)), query, body: None, idempotent: true }, Some(options)).await
    }

    /// Read a session's log
    ///
    /// One line for each thing the agent did, allowed or blocked and why, with the requests behind it. Read on from any line with `after`, while the session runs. Kept for 30 days.
    pub async fn log(&self, session_id: &str, params: &SessionsLogParams) -> Result<Page<LogLine>, Error> {
        let mut query: Vec<(String, String)> = Vec::new();
        add_query(&mut query, "after", &params.after);
        add_query(&mut query, "limit", &params.limit);
        add_query(&mut query, "cursor", &params.cursor);
        self.api.list(RequestSpec { method: "GET", path: format!("/v1/sessions/{}/log", segment(session_id)), query, body: None, idempotent: false }, None).await
    }
}

/// The query parameters of `webhookEndpoints.list`.
#[derive(Debug, Clone, Default)]
pub struct WebhookEndpointsListParams {
    /// How many to answer, 1 to 100.
    pub limit: Option<i64>,
    /// The `next_cursor` of the page before, to read the next one.
    pub cursor: Option<String>,
}

/// The calls of `webhookEndpoints`.
#[derive(Debug, Clone)]
pub struct WebhookEndpointsResource {
    pub(crate) api: ApiClient,
}

impl WebhookEndpointsResource {
    pub(crate) fn new(api: ApiClient) -> Self {
        Self {
            api,
        }
    }

    /// List webhook endpoints
    ///
    /// The app's endpoints, up to five.
    pub async fn list(&self, params: &WebhookEndpointsListParams) -> Result<Page<WebhookEndpoint>, Error> {
        let mut query: Vec<(String, String)> = Vec::new();
        add_query(&mut query, "limit", &params.limit);
        add_query(&mut query, "cursor", &params.cursor);
        self.api.list(RequestSpec { method: "GET", path: "/v1/webhook_endpoints".to_string(), query, body: None, idempotent: false }, None).await
    }

    /// Add a webhook endpoint
    ///
    /// Add an endpoint: an `https` address that is not a private network's, and its choice of events (all eleven by default). It answers the endpoint's new secret once.
    pub async fn create(&self, body: &CreateWebhookEndpoint, options: &RequestOptions) -> Result<WebhookEndpointWithSecret, Error> {
        let query: Vec<(String, String)> = Vec::new();
        self.api.request(RequestSpec { method: "POST", path: "/v1/webhook_endpoints".to_string(), query, body: Some(serde_json::to_value(body)?), idempotent: true }, Some(options)).await
    }

    /// Get a webhook endpoint
    ///
    /// One endpoint, and whether it is failing.
    pub async fn get(&self, endpoint_id: &str) -> Result<WebhookEndpoint, Error> {
        let query: Vec<(String, String)> = Vec::new();
        self.api.request(RequestSpec { method: "GET", path: format!("/v1/webhook_endpoints/{}", segment(endpoint_id)), query, body: None, idempotent: false }, None).await
    }

    /// Update a webhook endpoint
    ///
    /// Change its address or its events, or turn a switched-off endpoint on again. A change takes effect at once.
    pub async fn update(&self, endpoint_id: &str, body: &UpdateWebhookEndpoint) -> Result<WebhookEndpoint, Error> {
        let query: Vec<(String, String)> = Vec::new();
        self.api.request(RequestSpec { method: "PATCH", path: format!("/v1/webhook_endpoints/{}", segment(endpoint_id)), query, body: Some(serde_json::to_value(body)?), idempotent: false }, None).await
    }

    /// Remove a webhook endpoint
    ///
    /// Nothing more is sent to it.
    pub async fn delete(&self, endpoint_id: &str) -> Result<Deleted, Error> {
        let query: Vec<(String, String)> = Vec::new();
        self.api.request(RequestSpec { method: "DELETE", path: format!("/v1/webhook_endpoints/{}", segment(endpoint_id)), query, body: None, idempotent: false }, None).await
    }

    /// Roll a webhook endpoint's secret
    ///
    /// Make a new secret, answered once. The old one keeps working for 24 hours: until then each delivery carries two signatures, the new one first.
    pub async fn roll_secret(&self, endpoint_id: &str, options: &RequestOptions) -> Result<WebhookEndpointWithSecret, Error> {
        let query: Vec<(String, String)> = Vec::new();
        self.api.request(RequestSpec { method: "POST", path: format!("/v1/webhook_endpoints/{}/roll_secret", segment(endpoint_id)), query, body: None, idempotent: true }, Some(options)).await
    }

    /// Get a webhook endpoint's secret
    ///
    /// The endpoint's current secret, to check each delivery's signature.
    pub async fn get_secret(&self, endpoint_id: &str) -> Result<WebhookEndpointSecret, Error> {
        let query: Vec<(String, String)> = Vec::new();
        self.api.request(RequestSpec { method: "GET", path: format!("/v1/webhook_endpoints/{}/secret", segment(endpoint_id)), query, body: None, idempotent: false }, None).await
    }

    /// Send a test event
    ///
    /// Send a `test` event to this endpoint only, whatever events it chose.
    pub async fn test(&self, endpoint_id: &str, options: &RequestOptions) -> Result<WebhookDelivery, Error> {
        let query: Vec<(String, String)> = Vec::new();
        self.api.request(RequestSpec { method: "POST", path: format!("/v1/webhook_endpoints/{}/test", segment(endpoint_id)), query, body: None, idempotent: true }, Some(options)).await
    }
}

/// The query parameters of `webhookDeliveries.list`.
#[derive(Debug, Clone, Default)]
pub struct WebhookDeliveriesListParams {
    /// Only this endpoint's deliveries.
    pub endpoint: Option<String>,
    /// Only this event's deliveries.
    pub event: Option<String>,
    /// How many to answer, 1 to 100.
    pub limit: Option<i64>,
    /// The `next_cursor` of the page before, to read the next one.
    pub cursor: Option<String>,
}

/// The calls of `webhookDeliveries`.
#[derive(Debug, Clone)]
pub struct WebhookDeliveriesResource {
    pub(crate) api: ApiClient,
}

impl WebhookDeliveriesResource {
    pub(crate) fn new(api: ApiClient) -> Self {
        Self {
            api,
        }
    }

    /// List deliveries
    ///
    /// Where events went, what came back, and their tries, newest first.
    pub async fn list(&self, params: &WebhookDeliveriesListParams) -> Result<Page<WebhookDelivery>, Error> {
        let mut query: Vec<(String, String)> = Vec::new();
        add_query(&mut query, "endpoint", &params.endpoint);
        add_query(&mut query, "event", &params.event);
        add_query(&mut query, "limit", &params.limit);
        add_query(&mut query, "cursor", &params.cursor);
        self.api.list(RequestSpec { method: "GET", path: "/v1/webhook_deliveries".to_string(), query, body: None, idempotent: false }, None).await
    }

    /// Get a delivery
    ///
    /// One delivery: where it went, what we sent, what came back, and its tries.
    pub async fn get(&self, delivery_id: &str) -> Result<WebhookDelivery, Error> {
        let query: Vec<(String, String)> = Vec::new();
        self.api.request(RequestSpec { method: "GET", path: format!("/v1/webhook_deliveries/{}", segment(delivery_id)), query, body: None, idempotent: false }, None).await
    }
}

/// The query parameters of `events.list`.
#[derive(Debug, Clone, Default)]
pub struct EventsListParams {
    /// Only events of this kind.
    pub r#type: Option<EventType>,
    /// How many to answer, 1 to 100.
    pub limit: Option<i64>,
    /// The `next_cursor` of the page before, to read the next one.
    pub cursor: Option<String>,
}

/// The calls of `events`.
#[derive(Debug, Clone)]
pub struct EventsResource {
    pub(crate) api: ApiClient,
}

impl EventsResource {
    pub(crate) fn new(api: ApiClient) -> Self {
        Self {
            api,
        }
    }

    /// List events
    ///
    /// The app's events of the last 30 days, newest first.
    pub async fn list(&self, params: &EventsListParams) -> Result<Page<Event>, Error> {
        let mut query: Vec<(String, String)> = Vec::new();
        add_query(&mut query, "type", &params.r#type);
        add_query(&mut query, "limit", &params.limit);
        add_query(&mut query, "cursor", &params.cursor);
        self.api.list(RequestSpec { method: "GET", path: "/v1/events".to_string(), query, body: None, idempotent: false }, None).await
    }

    /// Get an event
    ///
    /// One event of the last 30 days.
    pub async fn get(&self, event_id: &str) -> Result<Event, Error> {
        let query: Vec<(String, String)> = Vec::new();
        self.api.request(RequestSpec { method: "GET", path: format!("/v1/events/{}", segment(event_id)), query, body: None, idempotent: false }, None).await
    }

    /// Send an event again
    ///
    /// Send an event of the last 30 days to one endpoint again. It keeps its id.
    pub async fn send(&self, event_id: &str, body: &SendEvent, options: &RequestOptions) -> Result<WebhookDelivery, Error> {
        let query: Vec<(String, String)> = Vec::new();
        self.api.request(RequestSpec { method: "POST", path: format!("/v1/events/{}/send", segment(event_id)), query, body: Some(serde_json::to_value(body)?), idempotent: true }, Some(options)).await
    }
}

/// The calls of `usage`.
#[derive(Debug, Clone)]
pub struct UsageResource {
    pub(crate) api: ApiClient,
}

impl UsageResource {
    pub(crate) fn new(api: ApiClient) -> Self {
        Self {
            api,
        }
    }

    /// Get usage
    ///
    /// The organization's developer plan, and its three counts against it, counted across all of its apps: connected accounts, bandwidth this month, and sessions at a time, each with this app's part. And the stop in force, if any.
    pub async fn get(&self) -> Result<Usage, Error> {
        let query: Vec<(String, String)> = Vec::new();
        self.api.request(RequestSpec { method: "GET", path: "/v1/usage".to_string(), query, body: None, idempotent: false }, None).await
    }
}

