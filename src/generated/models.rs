// Generated from apps/api/public/openapi.json by sdks/generator. Do not edit.

#![allow(clippy::all)]
use serde::{Deserialize, Serialize};

/// Every error code, each with its own entry at https://multifactor.com/docs/api/errors#<code>.
/// One of: `invalid_request`, `level_not_offered`, `unauthorized`, `key_sent_whole`, `key_revoked`, `secret_replaced`, `app_suspended`, `opener_not_allowed`, `app_cannot_connect`, `not_found`, `account_limit`, `bandwidth_limit`, `account_needs_repair`, `account_archived`, `account_ended`, `portal_ended`, `idempotency_conflict`, `webhook_endpoint_limit`, `no_live_view`, `replay_past_period`, `rate_limited`, `internal_error`.
pub type ErrorCode = String;

/// An access level: Read only, Read and write, Full access, or Custom (the actions in `custom`).
/// One of: `read_only`, `read_write`, `full`, `custom`.
pub type Access = String;

/// A kind of event an endpoint may choose.
/// One of: `account.connected`, `account.access_changed`, `account.needs_repair`, `account.repaired`, `account.disconnected`, `portal.completed`, `portal.abandoned`, `session.started`, `session.ended`, `app.suspended`, `app.unsuspended`.
pub type EventType = String;

/// One of: `disconnected_by_app`, `stopped_by_person`, `expired`, `disconnected_by_multifactor`, `app_deleted`, `account_deleted`, `unconfirmed`.
pub type WebhookAccountDisconnectedReason = String;

/// One of: `declined`, `cancelled`, `expired`, `account_limit`, `unconfirmed`.
pub type WebhookPortalAbandonedReason = String;

/// One of: `tab_closed`, `idle`, `ended_by_app`, `time_ran_out`, `unused`, `ended_by_person`, `share_stopped`, `share_expired`, `access_lowered`, `needs_repair`, `account_archived`, `account_deleted`, `app_deleted`, `key_revoked`, `app_suspended`, `bandwidth_used_up`.
pub type WebhookSessionEndedReason = String;

/// `full`: every level it lists works. `partial`: it works with Full access only, or with limits.
/// One of: `full`, `partial`.
pub type ServiceSupport = String;

/// `connect` a new account (the default), `repair` an account whose sign-in stopped working, or `change` an account to more access or a later end.
/// One of: `connect`, `repair`, `change`.
pub type PortalPurpose = String;

/// `popup` from a listed page (the default); `phone` for a phone app, opened in the phone's own browser sheet; `page` where no popup can open, as a whole page from a form a listed page posts.
/// One of: `popup`, `phone`, `page`.
pub type PortalForm = String;

/// Where the portal is.
/// One of: `open`, `completed`, `abandoned`, `cancelled`, `ended`.
pub type PortalStatus = String;

/// Why it did not complete; null otherwise.
/// One of: `declined`, `cancelled`, `expired`, `account_limit`, `unconfirmed`.
pub type PortalReason = String;

/// `connect` a new account (the default), `repair` an account whose sign-in stopped working, or `change` an account to more access or a later end.
/// One of: `connect`, `repair`, `change`.
pub type CreatePortalPurpose = String;

/// `popup` from a listed page (the default); `phone` for a phone app, opened in the phone's own browser sheet; `page` where no popup can open, as a whole page from a form a listed page posts.
/// One of: `popup`, `phone`, `page`.
pub type CreatePortalForm = String;

/// `working`; `needs_repair`, when its sign-in stopped working; `archived`, while the person keeps it archived; `ended`, at its end date; `stopped`, when sharing was stopped.
/// One of: `working`, `needs_repair`, `archived`, `ended`, `stopped`.
pub type AccountStatus = String;

/// Why it ended or was stopped; null otherwise.
/// One of: `disconnected_by_app`, `stopped_by_person`, `expired`, `disconnected_by_multifactor`, `app_deleted`, `account_deleted`, `unconfirmed`.
pub type AccountReason = String;

/// `waiting` to be claimed, `live`, or `ended`.
/// One of: `waiting`, `live`, `ended`.
pub type SessionStatus = String;

/// `browser` (the default): entered by a cookie or a typed key, with a live view and a replay. `header`: for a tool that keeps no cookies, entered by a request header, with no live view and no replay.
/// One of: `browser`, `header`.
pub type SessionMode = String;

/// Why it ended; null until it ends.
/// One of: `tab_closed`, `idle`, `ended_by_app`, `time_ran_out`, `unused`, `ended_by_person`, `share_stopped`, `share_expired`, `access_lowered`, `needs_repair`, `account_archived`, `account_deleted`, `app_deleted`, `key_revoked`, `app_suspended`, `bandwidth_used_up`.
pub type SessionEndedReason = String;

/// `browser` (the default): entered by a cookie or a typed key, with a live view and a replay. `header`: for a tool that keeps no cookies, entered by a request header, with no live view and no replay.
/// One of: `browser`, `header`.
pub type StartSessionMode = String;

/// One of: `allowed`, `blocked`, `ended`.
pub type LogLineOutcome = String;

/// One of: `pending`, `delivered`, `failed`.
pub type WebhookDeliveryStatus = String;

/// One of: `account.connected`, `account.access_changed`, `account.needs_repair`, `account.repaired`, `account.disconnected`, `portal.completed`, `portal.abandoned`, `session.started`, `session.ended`, `app.suspended`, `app.unsuspended`, `test`.
pub type EventEvent = String;

/// The organization's developer plan.
/// One of: `free`, `starter`, `growth`, `scale`, `enterprise`.
pub type UsagePlan = String;

/// Which limit.
/// One of: `api_calls_per_minute`, `new_sessions_per_minute`, `account_sessions_per_minute`, `sessions_at_a_time`, `connected_accounts`, `bandwidth`.
pub type LimitErrorErrorLimit = String;

/// One of: `connected_accounts`, `bandwidth`.
pub type UsageStopLimit = String;

/// `waiting` to be claimed, `live`, or `ended`.
/// One of: `waiting`, `live`, `ended`.
pub type SessionsStatus = String;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WebhookAccountConnected {
    /// The event's id.
    pub id: String,
    pub event: String,
    /// When it happened, in UTC.
    pub at: String,
    /// The account's id.
    pub account: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WebhookAccountAccessChanged {
    /// The event's id.
    pub id: String,
    pub event: String,
    /// When it happened, in UTC.
    pub at: String,
    /// The account's id.
    pub account: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WebhookAccountNeedsRepair {
    /// The event's id.
    pub id: String,
    pub event: String,
    /// When it happened, in UTC.
    pub at: String,
    /// The account's id.
    pub account: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WebhookAccountRepaired {
    /// The event's id.
    pub id: String,
    pub event: String,
    /// When it happened, in UTC.
    pub at: String,
    /// The account's id.
    pub account: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WebhookAccountDisconnected {
    /// The event's id.
    pub id: String,
    pub event: String,
    /// When it happened, in UTC.
    pub at: String,
    /// The account's id.
    pub account: String,
    pub reason: WebhookAccountDisconnectedReason,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WebhookPortalCompleted {
    /// The event's id.
    pub id: String,
    pub event: String,
    /// When it happened, in UTC.
    pub at: String,
    /// The portal's id.
    pub portal: String,
    /// The account's id.
    pub account: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WebhookPortalAbandoned {
    /// The event's id.
    pub id: String,
    pub event: String,
    /// When it happened, in UTC.
    pub at: String,
    /// The portal's id.
    pub portal: String,
    pub reason: WebhookPortalAbandonedReason,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WebhookSessionStarted {
    /// The event's id.
    pub id: String,
    pub event: String,
    /// When it happened, in UTC.
    pub at: String,
    /// The session's id.
    pub session: String,
    /// The account's id.
    pub account: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WebhookSessionEnded {
    /// The event's id.
    pub id: String,
    pub event: String,
    /// When it happened, in UTC.
    pub at: String,
    /// The session's id.
    pub session: String,
    /// The account's id.
    pub account: String,
    pub reason: WebhookSessionEndedReason,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WebhookAppSuspended {
    /// The event's id.
    pub id: String,
    pub event: String,
    /// When it happened, in UTC.
    pub at: String,
    /// The app's id.
    pub app: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WebhookAppUnsuspended {
    /// The event's id.
    pub id: String,
    pub event: String,
    /// When it happened, in UTC.
    pub at: String,
    /// The app's id.
    pub app: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WebhookTest {
    /// The event's id.
    pub id: String,
    pub event: String,
    /// When it happened, in UTC.
    pub at: String,
    /// The app's id.
    pub app: String,
}

/// A site Multifactor lists.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Service {
    /// The service's id.
    pub id: String,
    pub name: String,
    /// Its domains; the first is the one people know it by.
    pub domains: Vec<String>,
    pub logo_url: String,
    /// `full`: every level it lists works. `partial`: it works with Full access only, or with limits.
    pub support: ServiceSupport,
    /// The access levels it has. A portal may ask only for one of these.
    pub access: Vec<Access>,
    /// How a person signs in to it.
    pub sign_in_methods: Vec<String>,
    /// Where it has Custom: its groups and actions, by their lasting ids. Null where it has no Custom.
    #[serde(default)]
    pub custom: Option<ServiceCustom>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ServiceList {
    pub data: Vec<Service>,
    /// Pass it as `cursor` for the next page; null on the last.
    #[serde(default)]
    pub next_cursor: Option<String>,
}

/// The one error shape.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ErrorObject {
    pub error: ErrorError,
}

/// The error of a 402 or a 429: the one shape, with which limit was reached, the count now, the number allowed, and when it starts again.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct LimitError {
    pub error: LimitErrorError,
}

/// What Custom access allows: groups and actions by their lasting ids, as the service lists them.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Custom {
    /// The ids of the service's groups of actions.
    pub groups: Vec<String>,
    /// The ids of single actions, beside the groups.
    pub actions: Vec<String>,
}

/// A request for one person to share one account with the app, repair it, or give it more access. It names no person.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Portal {
    /// The portal's id.
    pub id: String,
    /// `connect` a new account (the default), `repair` an account whose sign-in stopped working, or `change` an account to more access or a later end.
    pub purpose: PortalPurpose,
    /// The services it allows; null for any service.
    #[serde(default)]
    pub services: Option<Vec<String>>,
    pub access: Access,
    #[serde(default)]
    pub custom: Option<Custom>,
    /// When the share it makes ends; null for none.
    #[serde(default)]
    pub expires_at: Option<String>,
    /// `popup` from a listed page (the default); `phone` for a phone app, opened in the phone's own browser sheet; `page` where no popup can open, as a whole page from a form a listed page posts.
    pub form: PortalForm,
    /// For `phone` and `page`: the address to open. Null for `popup`, which the SDK opens.
    #[serde(default)]
    pub url: Option<String>,
    /// Where the portal is.
    pub status: PortalStatus,
    /// Why it did not complete; null otherwise.
    #[serde(default)]
    pub reason: Option<PortalReason>,
    /// The account it made, repairs, or changes, once known; null until then.
    #[serde(default)]
    pub account: Option<String>,
    /// When an open portal ends by itself: an hour after it was made.
    pub open_until: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CreatePortal {
    /// `connect` a new account (the default), `repair` an account whose sign-in stopped working, or `change` an account to more access or a later end.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub purpose: Option<CreatePortalPurpose>,
    /// For `connect`: the services the person may pick from, each a service's id or one of its domains. Leave it out for any service.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub services: Option<Vec<String>>,
    /// The access to ask for, a level every named service has. For `connect` and `change`.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub access: Option<Access>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub custom: Option<CreatePortalCustom>,
    /// When the share ends. Leave it out for a share that lasts until it is stopped.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub expires_at: Option<String>,
    /// For `repair` and `change`: the account.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub account: Option<String>,
    /// `popup` from a listed page (the default); `phone` for a phone app, opened in the phone's own browser sheet; `page` where no popup can open, as a whole page from a form a listed page posts.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub form: Option<CreatePortalForm>,
    /// For `phone` and `page`: one of the app's return links, exactly, where the window sends the person back.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub return_url: Option<String>,
    /// The portal's random 32 bytes, base64url, from which the SDK derived the halves. Not a secret.
    pub n: String,
    /// The half that goes through our API, base64url. The SDK makes it.
    pub api_half: String,
    /// For `phone` only: the page's half too, since a phone app has no page.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub page_half: Option<String>,
    /// For `phone` only: the SHA-384 of the one-time value the phone app made and keeps, base64url.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub app_value_fingerprint: Option<String>,
    /// The version of the app's secret the halves came from: the current one.
    pub secret_version: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ConfirmPortal {
    /// The receipt the window added to the return link, base64url. Always in the body, never in an address.
    pub receipt: String,
    /// For `phone`: the one-time value the phone app made and kept, base64url.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub app_value: Option<String>,
}

/// The share's key, locked with the portal's two halves. Only the SDK, with the app's secret, opens it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Locked {
    /// The method. Today always `mf.v1.aes256gcm`.
    pub m: String,
    /// The IV, base64url.
    pub iv: String,
    /// The ciphertext and its tag, base64url.
    pub ct: String,
}

/// One person's account on one service, shared with the app. Nothing else about the person.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Account {
    /// The account's id.
    pub id: String,
    pub service: AccountService,
    /// The masked sign-in name.
    pub identifier: String,
    /// The access the app may use now: the person's, or a lower one the app set.
    pub access: Access,
    #[serde(default)]
    pub custom: Option<Custom>,
    /// When the share ends: the earlier of the person's end and the app's, or null for none.
    #[serde(default)]
    pub expires_at: Option<String>,
    /// `working`; `needs_repair`, when its sign-in stopped working; `archived`, while the person keeps it archived; `ended`, at its end date; `stopped`, when sharing was stopped.
    pub status: AccountStatus,
    /// Why it ended or was stopped; null otherwise.
    #[serde(default)]
    pub reason: Option<AccountReason>,
    /// The portal that connected it.
    pub portal: String,
    pub connected_at: String,
    /// The connecting portal's random value, from which the SDK derives the halves again.
    pub n: String,
    pub share_key: Locked,
    /// The version of the app's secret the halves came from.
    pub secret_version: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AccountList {
    pub data: Vec<Account>,
    /// Pass it as `cursor` for the next page; null on the last.
    #[serde(default)]
    pub next_cursor: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct UpdateAccount {
    /// A lower level the service has. More access is a `change` portal.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub access: Option<Access>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub custom: Option<UpdateAccountCustom>,
    /// An earlier end. A later one is a `change` portal.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub expires_at: Option<String>,
}

/// The app's secret, every version, each locked to the calling key's kept half. The SDK reads it and opens the versions it needs; our API cannot open them.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SecretLocks {
    /// The app's id.
    pub app: String,
    /// The calling key's id, safe to show.
    pub key: String,
    /// The current version of the app's secret.
    pub secret_version: i64,
    pub locks: Vec<SecretLocksLock>,
}

/// One run of the app's agent on one account, one visit long.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Session {
    /// The session's id.
    pub id: String,
    /// The account's id.
    pub account: String,
    /// `waiting` to be claimed, `live`, or `ended`.
    pub status: SessionStatus,
    /// The session's own address. It opens once, for one browser, with its key.
    pub address: String,
    /// `browser` (the default): entered by a cookie or a typed key, with a live view and a replay. `header`: for a tool that keeps no cookies, entered by a request header, with no live view and no replay.
    pub mode: SessionMode,
    pub created_at: String,
    /// When it was claimed and went live.
    #[serde(default)]
    pub started_at: Option<String>,
    #[serde(default)]
    pub ended_at: Option<String>,
    /// Why it ended; null until it ends.
    #[serde(default)]
    pub ended_reason: Option<SessionEndedReason>,
    /// When it ends if nothing ends it first.
    pub expires_at: String,
    /// Actions the agent took.
    pub actions: i64,
    /// Actions that were blocked.
    pub blocked: i64,
    /// Who claimed it: their network address and browser.
    #[serde(default)]
    pub claimed_by: Option<SessionClaimedBy>,
}

/// Proves that the start comes from the app: made by the SDK with the share's code key. Our API passes it on; it cannot make one.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct KeyedCode {
    /// When the code was made, in whole seconds since 1970 (UTC).
    pub at: i64,
    /// 16 random bytes, base64url.
    pub nonce: String,
    /// HMAC-SHA-384 of the code's lines with the share's code key, base64url.
    pub mac: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct StartSession {
    /// The account to use.
    pub account: String,
    /// Less access than the account allows, for this session only.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub access: Option<Access>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub custom: Option<StartSessionCustom>,
    /// How long it may last, such as `30m` or `2h`: one hour if left out, 24 hours at most, and never past the share's end.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub expires_in: Option<String>,
    /// `browser` (the default): entered by a cookie or a typed key, with a live view and a replay. `header`: for a tool that keeps no cookies, entered by a request header, with no live view and no replay.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub mode: Option<StartSessionMode>,
    /// The session link, made by the SDK. Our API never receives the session's key.
    pub link: StartSessionLink,
    pub code: KeyedCode,
    /// The current version of the app's secret.
    pub secret_version: i64,
    /// The current secret's start token, base64url.
    pub start_token: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SessionList {
    pub data: Vec<Session>,
    /// Pass it as `cursor` for the next page; null on the last.
    #[serde(default)]
    pub next_cursor: Option<String>,
}

/// One thing the agent did.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct LogLine {
    /// Its number, from 1.
    pub line: i64,
    pub at: String,
    /// What happened, as a sentence.
    pub text: String,
    pub outcome: LogLineOutcome,
    /// Why it was blocked, or why the session ended.
    #[serde(default)]
    pub reason: Option<String>,
    pub level: Access,
    /// The requests behind it. Never a cookie, a header, or a query.
    pub requests: Vec<LogLineRequest>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct LogLineList {
    pub data: Vec<LogLine>,
    /// Pass it as `cursor` for the next page; null on the last.
    #[serde(default)]
    pub next_cursor: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ViewerToken {
    /// For one view of this session: spent on its first use, within 5 minutes.
    pub token: String,
    pub expires_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ViewerEnded {
    /// The session's id.
    pub session: String,
    pub views_ended_at: String,
}

/// Where the app's events are sent. Up to five; `https` only. Its secret is never in this answer.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WebhookEndpoint {
    /// The webhook endpoint's id.
    pub id: String,
    pub url: String,
    /// `all` (the default), or a list of kinds.
    pub events: serde_json::Value,
    /// False once switched off after five days of only failures.
    pub enabled: bool,
    #[serde(default)]
    pub failing_since: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WebhookEndpointList {
    pub data: Vec<WebhookEndpoint>,
    /// Pass it as `cursor` for the next page; null on the last.
    #[serde(default)]
    pub next_cursor: Option<String>,
}

/// Where the app's events are sent. Up to five; `https` only. Its secret is never in this answer.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WebhookEndpointWithSecret {
    #[serde(flatten)]
    pub webhook_endpoint: WebhookEndpoint,
    /// The endpoint's new secret, `whsec_…`. Answered once.
    pub secret: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CreateWebhookEndpoint {
    pub url: String,
    /// `all` (the default), or a list of kinds.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub events: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct UpdateWebhookEndpoint {
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub url: Option<String>,
    /// `all` (the default), or a list of kinds.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub events: Option<serde_json::Value>,
    /// `true` turns a switched-off endpoint on again.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub enabled: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Deleted {
    pub id: String,
    pub deleted: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WebhookEndpointSecret {
    pub secret: String,
}

/// One event sent to one endpoint.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WebhookDelivery {
    /// The delivery's id.
    pub id: String,
    /// The event's id.
    pub event: String,
    /// The webhook endpoint's id.
    pub endpoint: String,
    /// Where it went.
    pub url: String,
    /// What we sent.
    pub request_body: String,
    pub status: WebhookDeliveryStatus,
    /// Its tries so far, up to ten.
    pub attempts: i64,
    /// The last try's answer code; null when none came.
    #[serde(default)]
    pub response_status: Option<i64>,
    /// The first 1,024 bytes of the last try's answer.
    #[serde(default)]
    pub response_body: Option<String>,
    #[serde(default)]
    pub last_attempt_at: Option<String>,
    #[serde(default)]
    pub next_attempt_at: Option<String>,
    #[serde(default)]
    pub delivered_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WebhookDeliveryList {
    pub data: Vec<WebhookDelivery>,
    /// Pass it as `cursor` for the next page; null on the last.
    #[serde(default)]
    pub next_cursor: Option<String>,
}

/// A thin event: its id, its kind, when, and the id of what it is about. Ask the API for the thing as it is now.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Event {
    /// The event's id.
    pub id: String,
    pub event: EventEvent,
    /// When it happened, in UTC.
    pub at: String,
    /// The account's id.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub account: Option<String>,
    /// The portal's id.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub portal: Option<String>,
    /// The session's id.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub session: Option<String>,
    /// The app's id.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub app: Option<String>,
    /// Why, on the events that end something: `account.disconnected`, `session.ended`, and `portal.abandoned`.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EventList {
    pub data: Vec<Event>,
    /// Pass it as `cursor` for the next page; null on the last.
    #[serde(default)]
    pub next_cursor: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SendEvent {
    /// Where to send it.
    pub endpoint: String,
}

/// The organization's plan and its three counts against it, counted across all of its apps, with this app's part.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Usage {
    /// The organization's developer plan.
    pub plan: UsagePlan,
    pub accounts: UsageAccount,
    pub bandwidth: UsageBandwidth,
    pub sessions: UsageSession,
    /// The stop in force, if any.
    #[serde(default)]
    pub stop: Option<UsageStop>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct UsageAccount {
    /// Connected accounts, across the organization's apps.
    pub used: i64,
    /// What the plan allows, or `null` when it has no limit.
    #[serde(default)]
    pub allowed: Option<i64>,
    /// This app's part.
    pub app: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct UsageBandwidth {
    /// Bytes this month, across the organization's apps.
    pub used: i64,
    /// What the plan allows, or `null` when it has no limit.
    #[serde(default)]
    pub allowed: Option<i64>,
    /// This app's part.
    pub app: i64,
    /// When the month turns, in UTC.
    pub resets_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct UsageSession {
    /// Sessions running now, across the organization's apps.
    pub used: i64,
    /// What the plan allows, or `null` when it has no limit.
    #[serde(default)]
    pub allowed: Option<i64>,
    /// This app's part.
    pub app: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct LogLineRequest {
    pub method: String,
    /// Without its query.
    pub url: String,
    #[serde(default)]
    pub status: Option<i64>,
}

/// The session link, made by the SDK. Our API never receives the session's key.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct StartSessionLink {
    /// The session link's id, the label of its address.
    pub id: String,
    /// The session key's verifier, in Parallax's link format.
    pub verifier: String,
    /// The share's key, locked with the session's key.
    pub wrapped: Locked,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SecretLocksLock {
    pub version: i64,
    /// That version of the app's secret, locked to this key's kept half.
    pub lock: Locked,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AccountService {
    /// The service's id.
    pub id: String,
    pub domain: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct LimitErrorError {
    /// What went wrong, for code to act on: one of `ErrorCode`.
    pub code: String,
    /// A sentence a person can read.
    pub message: String,
    /// The code's entry on the errors page.
    pub docs_url: String,
    /// Which limit.
    pub limit: LimitErrorErrorLimit,
    /// The count now.
    pub used: i64,
    /// The number allowed.
    pub allowed: i64,
    /// When it starts again; null when only an upgrade or a disconnected account frees it.
    #[serde(default)]
    pub resets_at: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ErrorError {
    /// What went wrong, for code to act on: one of `ErrorCode`.
    pub code: String,
    /// A sentence a person can read.
    pub message: String,
    /// The code's entry on the errors page.
    pub docs_url: String,
    /// For `internal_error`: the request's id, for support.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub request_id: Option<String>,
}

/// Where it has Custom: its groups and actions, by their lasting ids. Null where it has no Custom.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ServiceCustom {
    pub groups: Vec<ServiceCustomGroup>,
    pub actions: Vec<ServiceCustomAction>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ServiceCustomGroup {
    pub id: String,
    pub name: String,
    /// The ids of the actions in the group.
    pub actions: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ServiceCustomAction {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CreatePortalCustom {
    #[serde(flatten)]
    pub custom: Custom,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct UpdateAccountCustom {
    #[serde(flatten)]
    pub custom: Custom,
}

/// Who claimed it: their network address and browser.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SessionClaimedBy {
    pub ip: String,
    pub browser: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct StartSessionCustom {
    #[serde(flatten)]
    pub custom: Custom,
}

/// The stop in force, if any.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct UsageStop {
    pub limit: UsageStopLimit,
    pub since: String,
    #[serde(default)]
    pub resets_at: Option<String>,
}

/// An event a webhook endpoint receives (account.connected, account.access_changed, account.needs_repair, account.repaired, account.disconnected, portal.completed, portal.abandoned, session.started, session.ended, app.suspended, app.unsuspended, test).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WebhookEvent {
    pub id: String,
    pub event: String,
    pub at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub portal: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app: Option<String>,
}
