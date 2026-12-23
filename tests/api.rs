//! The SDK against the real API, on the stack that
//! `sdks/test-stack.mjs` boots: `MULTIFACTOR_TEST_API_URL` and
//! `MULTIFACTOR_TEST_API_KEY`. No mocks: every request reaches the real API
//! Worker and a real Postgres. A test whose stack value is missing says so and
//! returns on a developer's machine, and fails in CI: there every test runs.

use multifactor::{
    ClientOptions, CreatePortal, CreateWebhookEndpoint, Error, Multifactor, RequestOptions,
    ServicesListParams, StartSession, CALLS,
};

const ERRORS_PAGE: &str = "https://multifactor.com/docs/api/errors";

/// The test stack's values (`npm run sdks:test-stack`), or None when one is
/// missing on a developer's machine; in CI a missing one fails the test.
fn need(names: &[&str]) -> Option<Vec<String>> {
    let values: Vec<String> = names
        .iter()
        .map(|name| std::env::var(name).unwrap_or_default())
        .collect();
    let missing: Vec<&str> = names
        .iter()
        .zip(&values)
        .filter(|(_, value)| value.is_empty())
        .map(|(name, _)| *name)
        .collect();
    if missing.is_empty() {
        return Some(values);
    }
    let message = format!(
        "needs {} from the test stack (npm run sdks:test-stack)",
        missing.join(", ")
    );
    let always = missing
        .iter()
        .any(|name| *name == "MULTIFACTOR_TEST_API_URL" || *name == "MULTIFACTOR_TEST_API_KEY");
    if always && set("CI") {
        panic!("{message}: the job starts the stack");
    }
    skip(&message);
    None
}

fn set(name: &str) -> bool {
    std::env::var(name).is_ok_and(|value| !value.is_empty())
}

/// A skip says why and returns; with MULTIFACTOR_TEST_NO_SKIPS set every
/// test must run, and a skip fails it.
fn skip(message: &str) {
    if set("MULTIFACTOR_TEST_NO_SKIPS") {
        panic!("{message}: MULTIFACTOR_TEST_NO_SKIPS is set, so every test runs");
    }
    eprintln!("skipped: {message}");
}

/// A call to a route this branch may not serve yet: `not_implemented` skips (None).
fn built<T>(route: &str, result: Result<T, Error>) -> Option<T> {
    match result {
        Err(Error::Api(error)) if error.code == "not_implemented" => {
            skip(&format!("{route} answers not_implemented on this branch"));
            None
        }
        other => Some(other.unwrap_or_else(|error| panic!("{route}: {error}"))),
    }
}

fn stack() -> Option<(String, String)> {
    let values = need(&["MULTIFACTOR_TEST_API_URL", "MULTIFACTOR_TEST_API_KEY"])?;
    Some((values[0].clone(), values[1].clone()))
}

fn client(url: &str, key: &str) -> Multifactor {
    client_retrying(url, key, 0)
}

fn client_retrying(url: &str, key: &str, max_retries: u32) -> Multifactor {
    Multifactor::with_options(ClientOptions {
        api_key: Some(key.to_string()),
        base_url: Some(url.to_string()),
        max_retries: Some(max_retries),
        ..Default::default()
    })
    .expect("a client")
}

fn example_id(name: &str) -> String {
    match name {
        "service_id" => format!("svc_{}", "0".repeat(32)),
        other => format!(
            "{}_000000000000",
            match other {
                "portal_id" => "prt",
                "account_id" => "acc",
                "session_id" => "ses",
                "endpoint_id" => "we",
                "event_id" => "evt",
                "delivery_id" => "wd",
                _ => "x",
            }
        ),
    }
}

#[tokio::test]
async fn every_call_reaches_its_route_and_every_refusal_has_the_one_error_shape() {
    let Some((url, key)) = stack() else { return };
    let sdk = client(&url, &key);
    for call in CALLS {
        match multifactor::generated::calls::call_by_id(&sdk, call.operation_id, &example_id).await
        {
            Ok(()) => {}
            Err(Error::Api(error)) => {
                assert_ne!(
                    error.message, "There is no such call.",
                    "{}",
                    call.operation_id
                );
                assert_eq!(
                    error.docs_url,
                    format!("{ERRORS_PAGE}#{}", error.code),
                    "{}",
                    call.operation_id
                );
            }
            Err(other) => panic!("{}: {other}", call.operation_id),
        }
    }
}

#[tokio::test]
async fn a_list_comes_a_page_at_a_time() {
    let Some((url, key)) = stack() else { return };
    let sdk = client(&url, &key);
    // The stack's own catalog of services, which every page of one list reads.
    let whole: Vec<String> = sdk
        .services
        .list(&ServicesListParams {
            limit: Some(100),
            ..Default::default()
        })
        .await
        .expect("one page")
        .data
        .into_iter()
        .map(|service| service.id)
        .collect();
    assert!(whole.len() >= 2, "the stack lists at least two services");
    let first = sdk
        .services
        .list(&ServicesListParams {
            limit: Some(1),
            ..Default::default()
        })
        .await
        .expect("a page");
    assert_eq!(first.data.len(), 1);
    assert!(first.has_next_page());
    let ids: Vec<String> = first
        .all()
        .await
        .expect("every page")
        .into_iter()
        .map(|service| service.id)
        .collect();
    assert_eq!(ids[..whole.len()], whole[..]);
    let mut unique = ids.clone();
    unique.dedup();
    assert_eq!(unique.len(), ids.len());
}

#[tokio::test]
async fn the_same_retry_key_gives_the_same_answer() {
    let Some((url, key)) = stack() else { return };
    let sdk = client(&url, &key);
    let retry = RequestOptions::idempotency_key(
        multifactor::crypto::to_hex(&[7; 16]) + &std::process::id().to_string(),
    );
    let body = CreateWebhookEndpoint {
        url: format!("https://retry-{}.example.com/hooks", std::process::id()),
        ..Default::default()
    };
    let Some(first) = built(
        "POST /v1/webhook_endpoints",
        sdk.webhook_endpoints.create(&body, &retry).await,
    ) else {
        return;
    };
    let again = sdk
        .webhook_endpoints
        .create(&body, &retry)
        .await
        .expect("made again");
    let other = sdk
        .webhook_endpoints
        .create(&body, &RequestOptions::default())
        .await
        .expect("another");
    assert_eq!(again.webhook_endpoint.id, first.webhook_endpoint.id);
    assert_ne!(other.webhook_endpoint.id, first.webhook_endpoint.id);
    sdk.webhook_endpoints
        .delete(&first.webhook_endpoint.id)
        .await
        .expect("removed");
    sdk.webhook_endpoints
        .delete(&other.webhook_endpoint.id)
        .await
        .expect("removed");
}

#[tokio::test]
async fn an_unknown_id_is_an_error_with_the_apis_code_sentence_and_docs_link() {
    let Some((url, key)) = stack() else { return };
    match client(&url, &key)
        .services
        .get(&example_id("service_id"))
        .await
    {
        Err(Error::Api(error)) => {
            assert_eq!((error.status, error.code.as_str()), (404, "not_found"));
            assert_eq!(error.docs_url, format!("{ERRORS_PAGE}#not_found"));
            assert!(error
                .to_string()
                .contains(&format!("(not_found: {ERRORS_PAGE}#not_found)")));
        }
        other => panic!("got {other:?}"),
    }
}

#[tokio::test]
async fn a_key_our_api_never_made_is_unauthorized() {
    let Some((url, _)) = stack() else { return };
    let half = || {
        multifactor::crypto::to_base64url(&multifactor::crypto::from_hex(&"ab".repeat(32)).unwrap())
    };
    let key = format!("mf_{}.{}.{}", "abcdefgh2345", half(), half());
    match client(&url, &key).services.list(&Default::default()).await {
        Err(Error::Api(error)) => {
            assert_eq!((error.status, error.code.as_str()), (401, "unauthorized"))
        }
        other => panic!("got {other:?}"),
    }
}

#[tokio::test]
async fn a_call_that_cloudflare_refuses_for_its_ip_address_is_rate_limited_too() {
    let Some((_, key)) = stack() else { return };
    let Some(limited) = need(&["MULTIFACTOR_TEST_LIMITED_URL"]) else {
        return;
    };
    match client(&limited[0], &key)
        .services
        .list(&Default::default())
        .await
    {
        Err(Error::Api(error)) => {
            assert_eq!((error.status, error.code.as_str()), (429, "rate_limited"));
            assert_eq!(error.docs_url, format!("{ERRORS_PAGE}#rate_limited"));
            assert_eq!(error.retry_after, Some(std::time::Duration::from_secs(60)));
        }
        other => panic!("got {other:?}"),
    }
}

#[tokio::test]
async fn a_portal_is_made_with_its_halves_by_the_sdk_alone() {
    let Some((url, key)) = stack() else { return };
    let sdk = client(&url, &key);
    let body = CreatePortal {
        purpose: Some("connect".into()),
        access: Some("read_only".into()),
        ..Default::default()
    };
    let Some(portal) = built(
        "POST /v1/portals",
        sdk.portals.create(&body, &RequestOptions::default()).await,
    ) else {
        return;
    };
    assert!(portal.portal.id.starts_with("prt_"));
    assert_eq!(portal.page_half.as_deref().map(str::len), Some(43));
    sdk.portals
        .cancel(&portal.portal.id, &RequestOptions::default())
        .await
        .expect("cancelled");
}

#[tokio::test]
async fn a_session_starts_from_the_sdk_alone() {
    let Some((url, key)) = stack() else { return };
    let Some(account) = need(&["MULTIFACTOR_TEST_ACCOUNT"]).map(|values| values[0].clone()) else {
        return;
    };
    // The start waits out the API's limit on new sessions a minute (5 per
    // account), as the SDK does by default (Retry-After): the job runs this
    // suite more than once, back to back, on the stack's one account.
    let sdk = client_retrying(&url, &key, 2);
    let start = StartSession {
        account,
        ..Default::default()
    };
    let Some(session) = built(
        "POST /v1/sessions",
        sdk.sessions.start(&start, &RequestOptions::default()).await,
    ) else {
        return;
    };
    // Ended before any check (the key, cookie and header stay on the value): a
    // failing check never leaves a session running on the stack's one account.
    let ended = session.end().await;
    assert!(session.id.starts_with("ses_"));
    assert_eq!(session.key().len(), 64);
    let cookie = session.cookie();
    assert_eq!(
        (
            cookie.name,
            cookie.value.as_str(),
            cookie.path,
            cookie.secure,
            cookie.http_only
        ),
        (
            "__Host-plx-session-sync-key",
            session.key(),
            "/",
            true,
            true
        )
    );
    assert_eq!(
        session.header(),
        ("x-multifactor-session-key", session.key())
    );
    assert!(!serde_json::to_string(&session)
        .unwrap()
        .contains(session.key()));
    assert_eq!(ended.expect("ended").status, "ended");
}

#[tokio::test]
async fn a_webhook_from_the_real_sender_is_accepted_and_refused_once_more_than_five_minutes_old() {
    let Some((url, key)) = stack() else { return };
    let Some(values) = need(&[
        "MULTIFACTOR_TEST_WEBHOOK_URL",
        "MULTIFACTOR_TEST_WEBHOOK_INBOX",
    ]) else {
        return;
    };
    let (hook_url, inbox) = (values[0].clone(), values[1].clone());
    let sdk = client(&url, &key);
    let body = CreateWebhookEndpoint {
        url: hook_url,
        ..Default::default()
    };
    let Some(endpoint) = built(
        "POST /v1/webhook_endpoints",
        sdk.webhook_endpoints
            .create(&body, &RequestOptions::default())
            .await,
    ) else {
        return;
    };
    let id = endpoint.webhook_endpoint.id.clone();
    let delivery = sdk
        .webhook_endpoints
        .test(&id, &RequestOptions::default())
        .await
        .expect("a test delivery");
    let mut found: Option<serde_json::Value> = None;
    for _ in 0..60 {
        if let Ok(answer) = reqwest::get(&inbox).await {
            if let Ok(items) = answer.json::<Vec<serde_json::Value>>().await {
                found = items.into_iter().rfind(|item| {
                    item["body"]
                        .as_str()
                        .is_some_and(|body| body.contains(&delivery.event))
                });
            }
        }
        if found.is_some() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    }
    let found = found.expect("the stack's sender delivered nothing");
    let headers: Vec<(String, String)> = found["headers"]
        .as_object()
        .expect("headers")
        .iter()
        .map(|(name, value)| (name.clone(), value.as_str().unwrap_or_default().to_string()))
        .collect();
    let body = found["body"].as_str().expect("a body");
    let at: i64 = headers
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case("webhook-timestamp"))
        .expect("a timestamp")
        .1
        .parse()
        .expect("whole seconds");
    let pairs = || {
        headers
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_str()))
    };
    let secrets = [endpoint.secret.as_str()];
    let event = multifactor::verify_webhook_at(body, pairs(), &secrets, at + 1).expect("accepted");
    assert_eq!(event.id, delivery.event);
    let old = multifactor::verify_webhook_at(body, pairs(), &secrets, at + 301)
        .expect_err("refused once more than five minutes old");
    assert_eq!(old.code(), Some("too_old"));
    sdk.webhook_endpoints.delete(&id).await.expect("removed");
}
