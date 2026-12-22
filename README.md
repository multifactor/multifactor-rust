cargo add multifactor

# Multifactor for Rust

People share their online accounts with your app through Multifactor, and your AI agent uses them in short sessions, without ever seeing a password. This crate is the SDK for Rust, `multifactor`.

It supports Rust's current stable release. Its cryptography is RustCrypto's pure-Rust crates, so nothing needs a C compiler.

## Your key

The SDK reads your app's API key from `MULTIFACTOR_API_KEY`, or takes it in `ClientOptions`. It sends only the key's first half; the second half stays on your server.

## Ask someone to share an account

```rust
use multifactor::{CreatePortal, Multifactor, RequestOptions};

let multifactor = Multifactor::new()?;

// On your server: a portal for one person, and the half your page hands the window.
let portal = multifactor
    .portals
    .create(
        &CreatePortal { services: Some(vec!["amazon.com".into()]), access: Some("full".into()), ..Default::default() },
        &RequestOptions::default(),
    )
    .await?;
```

## Start a session

```rust
use multifactor::StartSession;

let session = multifactor
    .sessions
    .start(&StartSession { account: "acc_Q3mZ8vT1sB6n".into(), ..Default::default() }, &Default::default())
    .await?;

// A browser tool sets the session's cookie on its host, then opens its address.
let cookie = session.cookie(); // __Host-plx-session-sync-key, for cookie.host
// When the agent is done:
session.end().await?;
```

A tool that keeps no cookies sends `session.header()` with every request; a tool that can only open an address and type opens `session.address` and types `session.key()`. A session is one visit, by one browser: if the address refuses your browser, `session.end_if_claimed()` ends it and gives `Error::SessionClaimed` with the IP address and the browser of whoever opened it first. It lasts an hour unless you ask for longer, and 24 hours at most.

## Every call

Every call of the API is an async method, by resource: `services`, `portals`, `accounts`, `sessions`, `webhook_endpoints`, `webhook_deliveries`, `events`, and `usage`. Long lists come a page at a time; `all()` reads them all:

```rust
let accounts = multifactor.accounts.list(&Default::default()).await?.all().await?;
```

Every call that makes something carries a retry key; pass `RequestOptions::idempotency_key(...)` to choose it. Every error the API answers is `Error::Api` with its `code`, its sentence, and its `docs_url`.

## Check a webhook

```rust
let event = multifactor::verify_webhook(&body, headers, &["whsec_..."])?;
```

It refuses a delivery whose signature does not match, or that is more than five minutes old.

## More

The docs: https://multifactor.com/docs. The API's address is `https://api.multifactor.com/v1`; set `MULTIFACTOR_API_URL` to call another.

MIT licence.
