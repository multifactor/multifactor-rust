//! The developer platform's cryptography, by hand: the
//! same steps as the shared module, which its shared cases pin and every SDK
//! runs unchanged. Symmetric only, from RustCrypto's pure-Rust
//! crates: AES-256-GCM (`aes-gcm`), HKDF (`hkdf`), HMAC (`hmac`), SHA-384 and
//! SHA-256 (`sha2`). No public-key code.

use aes_gcm::aead::rand_core::RngCore;
use aes_gcm::aead::{Aead, KeyInit, OsRng, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::Engine;
use hkdf::Hkdf;
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256, Sha384};

const PLATFORM_V1: &str = "multifactor.platform.v1";
const SESSION_CODE_V1: &str = "multifactor.session.v1";
const METHOD_AES256GCM: &str = "mf.v1.aes256gcm";
const SECRET_BYTES: usize = 32;
const CODE_KEY_BYTES: usize = 48;
const IV_BYTES: usize = 12;
const WEBHOOK_TOLERANCE: i64 = 5 * 60;
const PARALLAX_DOMAIN: &str = "parallax-session-sync/v1";
const BASE32_LOWER: &[u8; 32] = b"abcdefghijklmnopqrstuvwxyz234567";

fn label(name: &str) -> String {
    format!("{PLATFORM_V1} {name}")
}

/// Why a step refused: `code` is malformed, unknown_method, wrong_key,
/// key_sent_whole, mismatch, secret_replaced or too_old.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CryptoError {
    pub code: &'static str,
    pub message: String,
}

impl std::fmt::Display for CryptoError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for CryptoError {}

fn refuse(code: &'static str, message: impl Into<String>) -> CryptoError {
    CryptoError {
        code,
        message: message.into(),
    }
}

pub type CryptoResult<T> = Result<T, CryptoError>;

/// A locked value: the method, the IV, and the ciphertext followed by GCM's
/// 16-byte tag, each base64url.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Envelope {
    #[serde(default)]
    pub m: String,
    #[serde(default)]
    pub iv: String,
    #[serde(default)]
    pub ct: String,
}

// ---------------------------------------------------------------- encoding

pub fn to_base64url(data: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(data)
}

/// Strict: padding, `+`, `/`, white space, a length no encoding gives, or a
/// last character with unused bits set are refused, so each value has one
/// spelling.
pub fn from_base64url(text: &str) -> CryptoResult<Vec<u8>> {
    let alphabet = text
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    if !alphabet || text.len() % 4 == 1 {
        return Err(refuse("malformed", "Not base64url."));
    }
    match URL_SAFE_NO_PAD.decode(text) {
        Ok(data) if to_base64url(&data) == text => Ok(data),
        _ => Err(refuse("malformed", "Not base64url.")),
    }
}

pub fn to_hex(data: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    data.iter()
        .flat_map(|b| {
            [
                DIGITS[usize::from(b >> 4)] as char,
                DIGITS[usize::from(b & 15)] as char,
            ]
        })
        .collect()
}

/// Lower-case hex only, as Parallax writes its keys.
pub fn from_hex(text: &str) -> CryptoResult<Vec<u8>> {
    let digit = |b: u8| match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        _ => None,
    };
    if text.len() % 2 == 1 {
        return Err(refuse("malformed", "Not lower-case hex."));
    }
    text.as_bytes()
        .chunks(2)
        .map(|pair| match (digit(pair[0]), digit(pair[1])) {
            (Some(high), Some(low)) => Ok(high << 4 | low),
            _ => Err(refuse("malformed", "Not lower-case hex.")),
        })
        .collect()
}

fn decode_secret(text: &str, length: usize) -> CryptoResult<Vec<u8>> {
    let data = from_base64url(text)?;
    if data.len() != length {
        return Err(refuse(
            "malformed",
            format!("Expected {length} bytes, got {}.", data.len()),
        ));
    }
    Ok(data)
}

/// Equal in time that depends only on the lengths.
pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let difference = a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y));
    std::hint::black_box(difference) == 0
}

pub(crate) fn random_bytes(n: usize) -> Vec<u8> {
    let mut out = vec![0u8; n];
    OsRng.fill_bytes(&mut out);
    out
}

fn random_base32(n: usize) -> String {
    random_bytes(n)
        .iter()
        .map(|b| BASE32_LOWER[usize::from(b % 32)] as char)
        .collect()
}

// ---------------------------------------------------------------- primitives

fn hkdf_sha384(ikm: &[u8], salt: &[u8], info: &str, length: usize) -> Vec<u8> {
    // An empty salt is HashLen zero bytes, as RFC 5869 says.
    let mut out = vec![0u8; length];
    Hkdf::<Sha384>::new(Some(salt), ikm)
        .expand(info.as_bytes(), &mut out)
        .expect("an HKDF length");
    out
}

fn hkdf_sha256(ikm: &[u8], salt: &[u8], info: &str, length: usize) -> Vec<u8> {
    let mut out = vec![0u8; length];
    Hkdf::<Sha256>::new(Some(salt), ikm)
        .expand(info.as_bytes(), &mut out)
        .expect("an HKDF length");
    out
}

fn hmac_sha384(key: &[u8], message: &[u8]) -> Vec<u8> {
    let mut mac = <Hmac<Sha384> as Mac>::new_from_slice(key).expect("any key length");
    mac.update(message);
    mac.finalize().into_bytes().to_vec()
}

/// base64url of the SHA-384 of a 32-byte value's bytes.
pub fn fingerprint(value: &str) -> CryptoResult<String> {
    Ok(to_base64url(&Sha384::digest(decode_secret(
        value,
        SECRET_BYTES,
    )?)))
}

pub fn matches_fingerprint(value: &str, expected: &str) -> bool {
    fingerprint(value).is_ok_and(|actual| constant_time_eq(actual.as_bytes(), expected.as_bytes()))
}

// ---------------------------------------------------------------- envelopes

pub fn lock(key: &[u8], plaintext: &[u8], ad: &[u8], iv: Option<&[u8]>) -> CryptoResult<Envelope> {
    let iv = iv
        .map(<[u8]>::to_vec)
        .unwrap_or_else(|| random_bytes(IV_BYTES));
    if key.len() != SECRET_BYTES || iv.len() != IV_BYTES {
        return Err(refuse("malformed", "A 32-byte key, a 12-byte IV."));
    }
    let cipher = Aes256Gcm::new_from_slice(key).expect("a 32-byte key");
    let ct = cipher
        .encrypt(
            Nonce::from_slice(&iv),
            Payload {
                msg: plaintext,
                aad: ad,
            },
        )
        .expect("AES-GCM seals");
    Ok(Envelope {
        m: METHOD_AES256GCM.to_string(),
        iv: to_base64url(&iv),
        ct: to_base64url(&ct),
    })
}

/// Opens a locked value, refusing an unknown method before anything else.
pub fn unlock(key: &[u8], envelope: &Envelope, ad: &[u8]) -> CryptoResult<Vec<u8>> {
    if envelope.m != METHOD_AES256GCM {
        return Err(if envelope.m.is_empty() {
            refuse("malformed", "Not a locked value.")
        } else {
            refuse(
                "unknown_method",
                format!("Unknown method {:?}.", envelope.m),
            )
        });
    }
    let iv = from_base64url(&envelope.iv)?;
    let ct = from_base64url(&envelope.ct)?;
    if key.len() != SECRET_BYTES || iv.len() != IV_BYTES || ct.len() < 16 {
        return Err(refuse("malformed", "Not a locked value."));
    }
    let cipher = Aes256Gcm::new_from_slice(key).expect("a 32-byte key");
    cipher
        .decrypt(Nonce::from_slice(&iv), Payload { msg: &ct, aad: ad })
        .map_err(|_| refuse("wrong_key", "The locked value did not open."))
}

// ---------------------------------------------------------------- the API key

pub fn format_api_key(key_id: &str, sent: &str, kept: &str) -> CryptoResult<String> {
    let id_ok = key_id.len() == 12
        && key_id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || (b'2'..=b'7').contains(&b));
    let half_ok = |half: &str| half.len() == 43 && decode_secret(half, SECRET_BYTES).is_ok();
    if !id_ok || !half_ok(sent) || !half_ok(kept) {
        return Err(refuse("malformed", "Not an API key's parts."));
    }
    Ok(format!("mf_{key_id}.{sent}.{kept}"))
}

/// An `Authorization` header as our API reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Credential {
    /// A whole key was sent: refused with `key_sent_whole`; only its id read.
    Whole {
        key_id: String,
    },
    Sent {
        key_id: String,
        sent: String,
    },
}

pub fn read_credential(header: &str) -> Option<Credential> {
    let rest = header.strip_prefix("Bearer mf_")?;
    if rest.chars().any(char::is_whitespace) {
        return None;
    }
    let parts: Vec<&str> = rest.split('.').collect();
    let key_id = parts[0];
    if !(key_id.len() == 12
        && key_id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || (b'2'..=b'7').contains(&b)))
    {
        return None;
    }
    if parts.len() >= 3 {
        return Some(Credential::Whole {
            key_id: key_id.to_string(),
        });
    }
    match parts.get(1) {
        Some(sent)
            if parts.len() == 2
                && sent.len() == 43
                && decode_secret(sent, SECRET_BYTES).is_ok() =>
        {
            Some(Credential::Sent {
                key_id: key_id.to_string(),
                sent: sent.to_string(),
            })
        }
        _ => None,
    }
}

// ---------------------------------------------------------------- the app's secret

pub fn app_secret_lock_key(kept: &str, key_id: &str) -> CryptoResult<Vec<u8>> {
    Ok(hkdf_sha384(
        &decode_secret(kept, SECRET_BYTES)?,
        key_id.as_bytes(),
        &label("app-secret"),
        SECRET_BYTES,
    ))
}

pub fn app_secret_ad(app_id: &str, key_id: &str) -> Vec<u8> {
    format!("{app_id}\n{key_id}").into_bytes()
}

pub fn lock_app_secret(
    app_id: &str,
    key_id: &str,
    kept: &str,
    secret: &[u8],
    iv: Option<&[u8]>,
) -> CryptoResult<Envelope> {
    if secret.len() != SECRET_BYTES {
        return Err(refuse("malformed", "An app's secret is 32 bytes."));
    }
    lock(
        &app_secret_lock_key(kept, key_id)?,
        secret,
        &app_secret_ad(app_id, key_id),
        iv,
    )
}

pub fn open_app_secret(
    app_id: &str,
    key_id: &str,
    kept: &str,
    locked: &Envelope,
) -> CryptoResult<Vec<u8>> {
    let secret = unlock(
        &app_secret_lock_key(kept, key_id)?,
        locked,
        &app_secret_ad(app_id, key_id),
    )?;
    if secret.len() != SECRET_BYTES {
        return Err(refuse("malformed", "An app's secret is 32 bytes."));
    }
    Ok(secret)
}

// ---------------------------------------------------------------- a portal's halves

/// A portal's two one-time halves, base64url.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Halves {
    /// Through the developer's page into the window.
    pub page_half: String,
    /// Through our API, which hands it once to the window.
    pub api_half: String,
}

pub fn new_portal_salt() -> String {
    to_base64url(&random_bytes(SECRET_BYTES))
}

pub fn portal_halves(secret: &[u8], n: &str) -> CryptoResult<Halves> {
    if secret.len() != SECRET_BYTES {
        return Err(refuse("malformed", "An app's secret is 32 bytes."));
    }
    let salt = decode_secret(n, SECRET_BYTES)?;
    Ok(Halves {
        page_half: to_base64url(&hkdf_sha384(
            secret,
            &salt,
            &label("page-half"),
            SECRET_BYTES,
        )),
        api_half: to_base64url(&hkdf_sha384(
            secret,
            &salt,
            &label("api-half"),
            SECRET_BYTES,
        )),
    })
}

fn joined(halves: &Halves) -> CryptoResult<Vec<u8>> {
    let mut out = decode_secret(&halves.page_half, SECRET_BYTES)?;
    out.extend(decode_secret(&halves.api_half, SECRET_BYTES)?);
    Ok(out)
}

pub fn share_lock_key(halves: &Halves) -> CryptoResult<Vec<u8>> {
    Ok(hkdf_sha384(
        &joined(halves)?,
        &[],
        &label("share-lock"),
        SECRET_BYTES,
    ))
}

pub fn lock_share_key(
    halves: &Halves,
    share_key: &[u8],
    iv: Option<&[u8]>,
) -> CryptoResult<Envelope> {
    if share_key.len() != SECRET_BYTES {
        return Err(refuse("malformed", "A share's key is 32 bytes."));
    }
    lock(&share_lock_key(halves)?, share_key, &[], iv)
}

pub fn open_share_key(halves: &Halves, locked: &Envelope) -> CryptoResult<Vec<u8>> {
    let share_key = unlock(&share_lock_key(halves)?, locked, &[])?;
    if share_key.len() != SECRET_BYTES {
        return Err(refuse("malformed", "A share's key is 32 bytes."));
    }
    Ok(share_key)
}

// ---------------------------------------------------------------- Parallax's link format

/// Parallax's `deriveLinkKeys`: HKDF-SHA-256 into a wrap key and an auth key.
pub fn parallax_link_keys(key: &[u8], link_id: &str) -> CryptoResult<(Vec<u8>, Vec<u8>)> {
    if key.len() != SECRET_BYTES {
        return Err(refuse("malformed", "A link's key is 32 bytes."));
    }
    let salt = format!("{PARALLAX_DOMAIN}:link-salt:{link_id}");
    Ok((
        hkdf_sha256(
            key,
            salt.as_bytes(),
            &format!("{PARALLAX_DOMAIN}:link-wrap"),
            SECRET_BYTES,
        ),
        hkdf_sha256(
            key,
            salt.as_bytes(),
            &format!("{PARALLAX_DOMAIN}:link-auth"),
            SECRET_BYTES,
        ),
    ))
}

pub fn parallax_verifier(key: &[u8], link_id: &str) -> CryptoResult<String> {
    Ok(to_hex(&Sha256::digest(parallax_link_keys(key, link_id)?.1)))
}

pub fn grant_wrap_key(grant_key_hex: &str, grant_link_id: &str) -> CryptoResult<Vec<u8>> {
    let key = from_hex(grant_key_hex)?;
    if key.len() != SECRET_BYTES {
        return Err(refuse("malformed", "A link's key is 64 hex."));
    }
    Ok(parallax_link_keys(&key, grant_link_id)?.0)
}

pub fn session_wrap_ad(link_id: &str) -> Vec<u8> {
    format!("{PARALLAX_DOMAIN}:wrapped-grant:{link_id}").into_bytes()
}

/// A session's link: its id (the host label of its address), its key (64
/// hex, never sent to our API), Parallax's verifier, and the share's key
/// wrapped with the link's wrap key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionLink {
    pub id: String,
    pub key: String,
    pub verifier: String,
    pub wrapped: Envelope,
}

pub fn new_session_link(
    share_key: &[u8],
    given: Option<(&str, &[u8], &[u8])>,
) -> CryptoResult<SessionLink> {
    if share_key.len() != SECRET_BYTES {
        return Err(refuse("malformed", "A share's key is 32 bytes."));
    }
    let (id, key, iv) = match given {
        Some((id, key, iv)) => (id.to_string(), key.to_vec(), Some(iv)),
        None => (random_base32(16), random_bytes(SECRET_BYTES), None),
    };
    if !(id.len() == 16
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || (b'2'..=b'7').contains(&b)))
    {
        return Err(refuse("malformed", "Not a link id."));
    }
    let (wrap, _) = parallax_link_keys(&key, &id)?;
    let wrapped = lock(&wrap, share_key, &session_wrap_ad(&id), iv)?;
    let verifier = parallax_verifier(&key, &id)?;
    Ok(SessionLink {
        key: to_hex(&key),
        verifier,
        wrapped,
        id,
    })
}

pub fn open_session_link(
    link_id: &str,
    key_hex: &str,
    wrapped: &Envelope,
) -> CryptoResult<Vec<u8>> {
    let (wrap, _) = parallax_link_keys(&from_hex(key_hex)?, link_id)?;
    unlock(&wrap, wrapped, &session_wrap_ad(link_id))
}

// ---------------------------------------------------------------- the keyed code

pub fn session_code_key(halves: &Halves) -> CryptoResult<Vec<u8>> {
    Ok(hkdf_sha384(
        &joined(halves)?,
        &[],
        &label("session-code"),
        CODE_KEY_BYTES,
    ))
}

/// The link as a start sends it: everything but its key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StartLink {
    pub id: String,
    pub verifier: String,
    pub wrapped: Envelope,
}

pub fn start_body_text(link: &StartLink, mode: &str) -> String {
    [
        link.id.as_str(),
        &link.verifier,
        &link.wrapped.m,
        &link.wrapped.iv,
        &link.wrapped.ct,
        mode,
    ]
    .join("\n")
}

pub fn start_body_hash(link: &StartLink, mode: &str) -> String {
    to_base64url(&Sha384::digest(start_body_text(link, mode).as_bytes()))
}

pub fn session_code_message(
    account: &str,
    link: &StartLink,
    mode: &str,
    at: i64,
    nonce: &str,
) -> CryptoResult<String> {
    if at < 0 {
        return Err(refuse("malformed", "A time in whole seconds."));
    }
    Ok([
        SESSION_CODE_V1,
        account,
        &link.id,
        &start_body_hash(link, mode),
        &at.to_string(),
        nonce,
    ]
    .join("\n"))
}

/// The code that proves a start: when, a nonce, and the HMAC-SHA-384 of the message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyedCode {
    pub at: i64,
    pub nonce: String,
    pub mac: String,
}

pub fn session_code(
    code_key: &[u8],
    account: &str,
    link: &StartLink,
    mode: &str,
    at: Option<i64>,
    nonce: Option<&str>,
) -> CryptoResult<KeyedCode> {
    let at = at.unwrap_or_else(|| {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs() as i64)
    });
    let nonce = nonce
        .map(str::to_string)
        .unwrap_or_else(|| to_base64url(&random_bytes(16)));
    let message = session_code_message(account, link, mode, at, &nonce)?;
    Ok(KeyedCode {
        at,
        mac: to_base64url(&hmac_sha384(code_key, message.as_bytes())),
        nonce,
    })
}

pub fn check_session_code(
    code_key: &[u8],
    account: &str,
    link: &StartLink,
    mode: &str,
    code: &KeyedCode,
) -> bool {
    session_code(
        code_key,
        account,
        link,
        mode,
        Some(code.at),
        Some(&code.nonce),
    )
    .is_ok_and(|expected| constant_time_eq(expected.mac.as_bytes(), code.mac.as_bytes()))
}

// ---------------------------------------------------------------- the start token

pub fn start_token(secret: &[u8], app_id: &str) -> CryptoResult<String> {
    if secret.len() != SECRET_BYTES {
        return Err(refuse("malformed", "An app's secret is 32 bytes."));
    }
    Ok(to_base64url(&hkdf_sha384(
        secret,
        app_id.as_bytes(),
        &label("start-token"),
        SECRET_BYTES,
    )))
}

pub fn check_start_token(
    current_version: i64,
    current_fingerprint: &str,
    secret_version: i64,
    token: &str,
) -> CryptoResult<()> {
    if secret_version != current_version {
        return Err(refuse(
            "secret_replaced",
            "This app's secret was replaced. Start sessions with the current secret.",
        ));
    }
    if !matches_fingerprint(token, current_fingerprint) {
        return Err(refuse("mismatch", "The start token does not match."));
    }
    Ok(())
}

// ---------------------------------------------------------------- Standard Webhooks

fn webhook_key(secret: &str) -> CryptoResult<Vec<u8>> {
    let encoded = secret
        .strip_prefix("whsec_")
        .ok_or_else(|| refuse("malformed", "A webhook secret starts whsec_."))?;
    let key = STANDARD
        .decode(encoded)
        .map_err(|_| refuse("malformed", "Not base64."))?;
    if !(24..=64).contains(&key.len()) {
        return Err(refuse("malformed", "A webhook secret is 24 to 64 bytes."));
    }
    Ok(key)
}

pub fn sign_webhook(secret: &str, id: &str, timestamp: &str, body: &str) -> CryptoResult<String> {
    let mut mac =
        <Hmac<Sha256> as Mac>::new_from_slice(&webhook_key(secret)?).expect("any key length");
    mac.update(format!("{id}.{timestamp}.{body}").as_bytes());
    Ok(format!(
        "v1,{}",
        STANDARD.encode(mac.finalize().into_bytes())
    ))
}

pub fn verify_webhook_parts(
    secrets: &[&str],
    id: &str,
    timestamp: &str,
    signature: &str,
    body: &str,
    now: i64,
) -> CryptoResult<()> {
    let at = (!timestamp.is_empty() && timestamp.bytes().all(|b| b.is_ascii_digit()))
        .then(|| timestamp.parse::<i64>().ok())
        .flatten();
    match at {
        Some(at) if (now - at).abs() <= WEBHOOK_TOLERANCE => {}
        _ => {
            return Err(refuse(
                "too_old",
                "The webhook's timestamp is too old or too new.",
            ))
        }
    }
    let offered: Vec<&str> = signature
        .split(' ')
        .filter(|part| !part.is_empty())
        .collect();
    for secret in secrets {
        let expected = sign_webhook(secret, id, timestamp, body)?;
        if offered
            .iter()
            .any(|candidate| constant_time_eq(candidate.as_bytes(), expected.as_bytes()))
        {
            return Ok(());
        }
    }
    Err(refuse("mismatch", "No webhook signature matched."))
}
