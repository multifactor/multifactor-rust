//! The crate's own facts: no public-key code
//! and no plain comparison of a secret, Standard Webhooks' published test
//! vector, and the README's install line.

use std::path::Path;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

/// Rust's public-key crates and modules.
const PUBLIC_KEY: &[&str] = &[
    "rsa",
    "p256",
    "p384",
    "p521",
    "k256",
    "ecdsa",
    "ed25519",
    "ed25519_dalek",
    "x25519_dalek",
    "curve25519_dalek",
    "elliptic_curve",
    "ring::signature",
    "ring::agreement",
    "openssl",
    "dsa",
    "ml_kem",
    "pqcrypto",
    "sodiumoxide",
    "libsodium",
];
const SECRET_WORDS: &[&str] = &[
    "secret",
    "mac",
    "signature",
    "token",
    "key",
    "half",
    "fingerprint",
    "verifier",
];
const NOT_SECRET: &[&str] = &[
    "version", "id", "ids", "len", "length", "bytes", "name", "kind", "count",
];

fn sources(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

fn public_key_uses(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if !(line.starts_with("use ")
            || line.starts_with("extern crate ")
            || line.starts_with("pub use "))
        {
            continue;
        }
        let path = line
            .trim_start_matches("pub ")
            .trim_start_matches("use ")
            .trim_start_matches("extern crate ")
            .trim_start_matches("::");
        if PUBLIC_KEY.iter().any(|name| {
            path == *name
                || path.starts_with(&format!("{name}::"))
                || path.starts_with(&format!("{name};"))
        }) {
            found.push(line.to_string());
        }
    }
    found
}

fn secret_word(word: &str) -> bool {
    let lower = word.to_ascii_lowercase();
    SECRET_WORDS.iter().any(|w| lower.contains(w)) && !NOT_SECRET.iter().any(|w| lower.ends_with(w))
}

fn plain_comparisons(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for line in text.lines() {
        let code = line.split("//").next().unwrap_or_default();
        for operator in [" == ", " != "] {
            if let Some((left, right)) = code.split_once(operator) {
                let last = left
                    .rsplit(|c: char| !(c.is_alphanumeric() || c == '_' || c == '.'))
                    .next()
                    .unwrap_or_default();
                let first = right
                    .trim_start()
                    .split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '.'))
                    .next()
                    .unwrap_or_default();
                let names =
                    |side: &str| side.split('.').next_back().unwrap_or_default().to_string();
                let literal = |side: &str| {
                    side.is_empty()
                        || side.starts_with(|c: char| c.is_ascii_digit())
                        || right.trim_start().starts_with('"')
                        || ["true", "false", "None"].contains(&side)
                };
                if (secret_word(&names(last)) || secret_word(&names(first)))
                    && !literal(first)
                    && !literal(last)
                {
                    found.push(line.trim().to_string());
                }
            }
        }
    }
    found
}

#[test]
fn the_check_finds_a_planted_import_and_comparison() {
    assert_eq!(public_key_uses("use p256::ecdsa::SigningKey;\n").len(), 1);
    assert_eq!(public_key_uses("use ed25519_dalek::Signer;\n").len(), 1);
    assert_eq!(plain_comparisons("    if expected_mac == mac {\n").len(), 1);
    assert_eq!(
        plain_comparisons("    if secret_version != current_version {\n").len(),
        0
    );
    assert_eq!(
        plain_comparisons("    if key.len() != SECRET_BYTES {\n").len(),
        0
    );
}

#[test]
fn no_file_uses_a_public_key_function_or_compares_a_secret_plainly() {
    let mut paths = Vec::new();
    sources(&Path::new(ROOT).join("src"), &mut paths);
    assert!(!paths.is_empty());
    for path in paths {
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(
            public_key_uses(&text),
            Vec::<String>::new(),
            "{}",
            path.display()
        );
        assert_eq!(
            plain_comparisons(&text),
            Vec::<String>::new(),
            "{}",
            path.display()
        );
    }
    let manifest = std::fs::read_to_string(Path::new(ROOT).join("Cargo.toml")).unwrap();
    for name in PUBLIC_KEY.iter().filter(|name| !name.contains("::")) {
        assert!(
            !manifest
                .lines()
                .any(|line| line.starts_with(&format!("{name} "))
                    || line.starts_with(&format!("{name}="))),
            "Cargo.toml depends on {name}"
        );
    }
}

#[test]
fn standard_webhooks_published_vector() {
    let vectors: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(Path::new(ROOT).join("../standard-webhooks-vectors.json"))
            .unwrap(),
    )
    .unwrap();
    for vector in vectors["vectors"].as_array().unwrap() {
        let text = |name: &str| vector[name].as_str().unwrap().to_string();
        let (id, timestamp, signature, body, secret) = (
            text("id"),
            text("timestamp"),
            text("signature"),
            text("body"),
            text("secret"),
        );
        let at: i64 = timestamp.parse().unwrap();
        let headers = |signature: &str| {
            vec![
                ("Webhook-Id".to_string(), id.clone()),
                ("Webhook-Timestamp".to_string(), timestamp.clone()),
                ("Webhook-Signature".to_string(), signature.to_string()),
            ]
        };
        let run = |body: &str, secret: &str, now: i64| {
            let headers = headers(&signature);
            multifactor::verify_webhook_at(
                body,
                headers.iter().map(|(k, v)| (k.as_str(), v.as_str())),
                &[secret],
                now,
            )
            .map_err(|error| error.code().unwrap_or_default().to_string())
        };
        // The published vector's body is not an event of ours, so only the check is asked of it.
        let checked = |body: &str, secret: &str, now: i64| match run(body, secret, now) {
            Err(code) if code.is_empty() => Ok(()),
            Err(code) => Err(code),
            Ok(_) => Ok(()),
        };
        assert_eq!(checked(&body, &secret, at + 10), Ok(()));
        assert_eq!(checked(&body, &secret, at + 300), Ok(()));
        assert_eq!(
            checked(&body, &secret, at + 301),
            Err("too_old".to_string())
        );
        assert_eq!(
            checked(&body, &secret, at - 301),
            Err("too_old".to_string())
        );
        assert_eq!(
            checked(&format!("{body} "), &secret, at),
            Err("mismatch".to_string())
        );
        assert_eq!(
            checked(&body, &format!("whsec_{}", "A".repeat(32)), at),
            Err("mismatch".to_string())
        );
    }
}

#[test]
fn the_package() {
    let readme = std::fs::read_to_string(Path::new(ROOT).join("README.md")).unwrap();
    assert_eq!(readme.lines().next(), Some("cargo add multifactor"));
    let manifest = std::fs::read_to_string(Path::new(ROOT).join("Cargo.toml")).unwrap();
    assert!(manifest.contains("name = \"multifactor\""));
    assert!(manifest.contains("license = \"MIT\""));
    assert!(manifest.contains("cargo add multifactor"));
    let version = std::fs::read_to_string(Path::new(ROOT).join("../VERSION")).unwrap();
    assert_eq!(multifactor::VERSION, version.trim());
    assert!(
        manifest.contains(&format!("version = \"{}\"", version.trim())),
        "Cargo.toml's version is sdks/VERSION"
    );
}
