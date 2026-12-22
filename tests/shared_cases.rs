//! Every case of the shared file, read from that file (never copied),
//! through the SDK's own cryptography.

use multifactor::crypto::*;
use serde_json::{json, Value};

fn cases() -> serde_json::Map<String, Value> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../packages/shared/lib/crypto/platform/cases.json"
    );
    let file: Value =
        serde_json::from_str(&std::fs::read_to_string(path).expect("the shared cases"))
            .expect("JSON");
    file["cases"].as_object().expect("cases").clone()
}

fn outcome<T: serde::Serialize>(result: CryptoResult<T>) -> Value {
    match result {
        Ok(value) => json!({ "result": value }),
        Err(error) => json!({ "error": error.code }),
    }
}

fn expected(case: &Value) -> Value {
    match case.get("error") {
        Some(error) => json!({ "error": error }),
        None => json!({ "result": case["result"] }),
    }
}

fn s(value: &Value) -> &str {
    value.as_str().unwrap_or_default()
}

fn raw(value: &Value) -> Vec<u8> {
    from_base64url(s(value)).expect("base64url")
}

fn envelope(value: &Value) -> Envelope {
    serde_json::from_value(value.clone()).unwrap_or_default()
}

fn link(value: &Value) -> StartLink {
    serde_json::from_value(value.clone()).expect("a link")
}

fn check(group: &str, case: &Value, index: usize) -> Vec<String> {
    let i = &case["input"];
    let st = &case["steps"];
    let r = &case["result"];
    let mut problems = Vec::new();
    let mut same = |what: &str, got: Value, want: Value| {
        if got != want {
            problems.push(format!("{what}: got {got}, want {want}"));
        }
    };
    match group {
        "api_key" => {
            let key = format_api_key(s(&i["key_id"]), s(&i["sent_half"]), s(&i["kept_half"]))
                .expect("a key");
            let parsed = multifactor::ApiKey::parse(&key).expect("parses");
            same("key", json!(key), st["key"].clone());
            same("length", json!(key.len()), st["length"].clone());
            same("sent part", json!(parsed.sent), st["sent_part"].clone());
            same(
                "authorization",
                json!(format!("Bearer {}", parsed.sent)),
                st["authorization"].clone(),
            );
            same(
                "fingerprint",
                outcome(fingerprint(s(&i["sent_half"]))),
                json!({ "result": r["sent_half_fingerprint"] }),
            );
        }
        "authorization" => {
            let got = match read_credential(s(&i["header"])) {
                None => json!({ "error": "unauthorized" }),
                Some(Credential::Whole { key_id }) => {
                    json!({ "error": "key_sent_whole", "result": { "key_id": key_id } })
                }
                Some(Credential::Sent { key_id, sent }) => {
                    json!({ "result": { "key_id": key_id, "sent_half": sent } })
                }
            };
            let mut want = expected(case);
            if case.get("error").is_some() && !r.is_null() {
                want["result"] = r.clone();
            }
            same("credential", got, want);
        }
        "app_secret" if index == 0 => {
            let locked = lock_app_secret(
                s(&i["app_id"]),
                s(&i["key_id"]),
                s(&i["kept_half"]),
                &raw(&i["secret"]),
                Some(&raw(&i["iv"])),
            );
            same("lock", outcome(locked), json!({ "result": r["lock"] }));
            same(
                "lock key",
                json!(to_base64url(
                    &app_secret_lock_key(s(&i["kept_half"]), s(&i["key_id"])).unwrap()
                )),
                st["lock_key"].clone(),
            );
            same(
                "associated data",
                json!(String::from_utf8(app_secret_ad(s(&i["app_id"]), s(&i["key_id"]))).unwrap()),
                st["associated_data"].clone(),
            );
            let opened = open_app_secret(
                s(&i["app_id"]),
                s(&i["key_id"]),
                s(&i["kept_half"]),
                &envelope(&r["lock"]),
            )
            .map(|v| to_base64url(&v));
            same("opened", outcome(opened), json!({ "result": r["opened"] }));
        }
        "app_secret" | "envelope" => {
            let opened = open_app_secret(
                s(&i["app_id"]),
                s(&i["key_id"]),
                s(&i["kept_half"]),
                &envelope(&i["lock"]),
            )
            .map(|v| to_base64url(&v));
            same("open", outcome(opened), expected(case));
        }
        "portal" if index == 0 => {
            let halves = portal_halves(&raw(&i["secret"]), s(&i["n"])).unwrap();
            same(
                "halves",
                json!([halves.page_half, halves.api_half]),
                json!([st["page_half"], st["api_half"]]),
            );
            let share_key = grant_wrap_key(s(&i["grant_key"]), s(&i["grant_link_id"])).unwrap();
            same(
                "share key",
                json!(to_base64url(&share_key)),
                st["share_key"].clone(),
            );
            same(
                "share lock key",
                json!(to_base64url(&share_lock_key(&halves).unwrap())),
                st["share_lock_key"].clone(),
            );
            same(
                "session code key",
                json!(to_base64url(&session_code_key(&halves).unwrap())),
                st["session_code_key"].clone(),
            );
            same(
                "share lock",
                outcome(lock_share_key(&halves, &share_key, Some(&raw(&i["iv"])))),
                json!({ "result": r["share_lock"] }),
            );
            let opened =
                open_share_key(&halves, &envelope(&r["share_lock"])).map(|v| to_base64url(&v));
            same("opened", outcome(opened), json!({ "result": r["opened"] }));
        }
        "portal" => {
            let halves = if i.get("secret").is_some() {
                portal_halves(&raw(&i["secret"]), s(&i["n"])).unwrap()
            } else {
                Halves {
                    page_half: s(&i["page_half"]).to_string(),
                    api_half: s(&i["api_half"]).to_string(),
                }
            };
            let opened =
                open_share_key(&halves, &envelope(&i["share_lock"])).map(|v| to_base64url(&v));
            same("open", outcome(opened), expected(case));
        }
        "parallax_link" => {
            let key = from_hex(s(&i["key"])).unwrap();
            let (wrap, auth) = parallax_link_keys(&key, s(&i["link_id"])).unwrap();
            same(
                "salt",
                st["salt"].clone(),
                json!(format!(
                    "parallax-session-sync/v1:link-salt:{}",
                    s(&i["link_id"])
                )),
            );
            same("wrap", json!(to_base64url(&wrap)), st["wrap"].clone());
            same("auth", json!(to_base64url(&auth)), st["auth"].clone());
            same(
                "verifier",
                outcome(parallax_verifier(&key, s(&i["link_id"]))),
                json!({ "result": r["verifier"] }),
            );
        }
        "session_link" if index == 0 => {
            let key = from_hex(s(&i["key"])).unwrap();
            let made = new_session_link(
                &raw(&i["share_key"]),
                Some((s(&i["link_id"]), &key, &raw(&i["iv"]))),
            )
            .unwrap();
            same(
                "link",
                json!({ "id": made.id, "key": made.key, "verifier": made.verifier, "wrapped": made.wrapped }),
                r.clone(),
            );
            let (wrap, auth) = parallax_link_keys(&key, s(&i["link_id"])).unwrap();
            same(
                "link wrap",
                json!(to_base64url(&wrap)),
                st["link_wrap"].clone(),
            );
            same(
                "link auth",
                json!(to_base64url(&auth)),
                st["link_auth"].clone(),
            );
            same(
                "associated data",
                json!(String::from_utf8(session_wrap_ad(s(&i["link_id"]))).unwrap()),
                st["associated_data"].clone(),
            );
            let opened =
                open_session_link(&made.id, &made.key, &made.wrapped).map(|v| to_base64url(&v));
            same(
                "opened",
                outcome(opened),
                json!({ "result": i["share_key"] }),
            );
        }
        "session_link" => {
            let opened =
                open_session_link(s(&i["link_id"]), s(&i["key"]), &envelope(&i["wrapped"]))
                    .map(|v| to_base64url(&v));
            same("open", outcome(opened), expected(case));
        }
        "session_code" => {
            let code_key = raw(&i["code_key"]);
            let start = link(&i["link"]);
            let (mode, account, at, nonce) = (
                s(&i["mode"]),
                s(&i["account"]),
                i["at"].as_i64().unwrap(),
                s(&i["nonce"]),
            );
            if index == 0 {
                same(
                    "body text",
                    json!(start_body_text(&start, mode)),
                    st["body_text"].clone(),
                );
                same(
                    "body hash",
                    json!(start_body_hash(&start, mode)),
                    st["body_hash"].clone(),
                );
                same(
                    "message",
                    outcome(session_code_message(account, &start, mode, at, nonce)),
                    json!({ "result": st["message"] }),
                );
                let code =
                    session_code(&code_key, account, &start, mode, Some(at), Some(nonce)).unwrap();
                same("code", json!(code), r.clone());
                same(
                    "checks",
                    json!(check_session_code(&code_key, account, &start, mode, &code)),
                    json!(true),
                );
            } else {
                let code = KeyedCode {
                    at,
                    nonce: nonce.to_string(),
                    mac: s(&i["mac"]).to_string(),
                };
                let passes = check_session_code(&code_key, account, &start, mode, &code);
                same(
                    "check",
                    if passes {
                        json!({ "result": true })
                    } else {
                        json!({ "error": "mismatch" })
                    },
                    json!({ "error": case["error"] }),
                );
            }
        }
        "start_token" => {
            if i.get("current_version").is_none() && case.get("error").is_none() {
                let token = start_token(&raw(&i["secret"]), s(&i["app_id"])).unwrap();
                same("token", json!(token), r["start_token"].clone());
                same(
                    "fingerprint",
                    outcome(fingerprint(&token)),
                    json!({ "result": r["fingerprint"] }),
                );
            } else {
                let token = match i.get("start_token") {
                    Some(token) => s(token).to_string(),
                    None => start_token(&raw(&i["secret"]), s(&i["app_id"])).unwrap(),
                };
                let checked = check_start_token(
                    i["current_version"].as_i64().unwrap_or(2),
                    s(&i["current_fingerprint"]),
                    i["secret_version"].as_i64().unwrap_or(2),
                    &token,
                )
                .map(|_| json!({ "accepted": true }));
                same("check", outcome(checked), expected(case));
            }
        }
        "confirm" => {
            let value = i
                .get("app_value")
                .or(i.get("receipt"))
                .map(s)
                .unwrap_or_default();
            match i
                .get("app_value_fingerprint")
                .or(i.get("receipt_fingerprint"))
            {
                Some(print) => {
                    let got = if matches_fingerprint(value, s(print)) {
                        json!({ "result": { "confirmed": true } })
                    } else {
                        json!({ "error": "mismatch" })
                    };
                    same("confirm", got, expected(case));
                }
                None if case.get("error").is_some() => {
                    same("fingerprint", outcome(fingerprint(value)), expected(case))
                }
                None => {
                    let want = r
                        .get("app_value_fingerprint")
                        .or(r.get("receipt_fingerprint"))
                        .cloned()
                        .unwrap_or_default();
                    same(
                        "fingerprint",
                        outcome(fingerprint(value)),
                        json!({ "result": want }),
                    );
                }
            }
        }
        "webhook" => {
            let timestamp = match &i["timestamp"] {
                Value::String(text) => text.clone(),
                other => other.to_string(),
            };
            if let Some(secret) = i.get("secret") {
                same(
                    "signed",
                    st["signed"].clone(),
                    json!(format!("{}.{}.{}", s(&i["id"]), timestamp, s(&i["body"]))),
                );
                same(
                    "signature",
                    outcome(sign_webhook(
                        s(secret),
                        s(&i["id"]),
                        &timestamp,
                        s(&i["body"]),
                    )),
                    json!({ "result": r["signature"] }),
                );
            } else {
                let secrets: Vec<&str> = i["secrets"].as_array().unwrap().iter().map(s).collect();
                let verified = verify_webhook_parts(
                    &secrets,
                    s(&i["id"]),
                    &timestamp,
                    s(&i["signature"]),
                    s(&i["body"]),
                    i["now"].as_i64().unwrap(),
                )
                .map(|_| json!({ "verified": true }));
                same("verify", outcome(verified), expected(case));
            }
        }
        "encoding" => same(
            "decode",
            outcome(from_base64url(s(&i["text"])).map(|v| to_hex(&v))),
            expected(case),
        ),
        _ => problems.push(format!("the SDK has no check for the group {group}")),
    }
    problems
}

#[test]
fn every_shared_case_passes() {
    let mut ran = 0;
    let mut failed = Vec::new();
    for (group, list) in cases() {
        for (index, case) in list.as_array().expect("a list").iter().enumerate() {
            ran += 1;
            for problem in check(&group, case, index) {
                failed.push(format!("{group}: {}: {problem}", s(&case["name"])));
            }
        }
    }
    assert!(ran >= 60, "ran {ran} cases");
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}
