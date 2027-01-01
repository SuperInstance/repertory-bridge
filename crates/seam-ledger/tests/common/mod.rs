//! The fixture reader and the seal check.
//!
//! The fixture format is the house one: line oriented, no JSON parser, and
//! floats carried as hex IEEE-754 bit patterns. The seal is the
//! jev-garden doctrine - a sha256 of the fixture, sealed before the
//! expectation was looked at - and the check is fail-closed: if the bytes
//! moved, the test refuses to run rather than reporting a green that
//! measures nothing.

#![allow(dead_code)]

use std::collections::BTreeMap;
use std::time::UNIX_EPOCH;

use seam_ledger::sha256;

/// One parsed fixture file.
pub struct Fixture {
    /// Provenance metadata.
    pub meta: BTreeMap<String, String>,
    /// The cast, in matrix order.
    pub roles: Vec<String>,
    /// The seam records: sender, receiver, sent, received.
    pub flows: Vec<(String, String, f64, f64)>,
    /// The expected values, by key.
    pub expectations: BTreeMap<String, f64>,
    /// The expected integers, by key.
    pub integers: BTreeMap<String, usize>,
}

/// Parse a hex word, with or without a `0x` prefix.
fn hex_u64(token: &str) -> u64 {
    u64::from_str_radix(token.trim_start_matches("0x"), 16).expect("hex uint64")
}

/// Parse one fixture file.
pub fn load(path: &str) -> Fixture {
    let text =
        std::fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read fixture {path}: {e}"));
    let mut meta = BTreeMap::new();
    let mut roles = Vec::new();
    let mut flows = Vec::new();
    let mut expectations = BTreeMap::new();
    let mut integers = BTreeMap::new();

    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.split_whitespace();
        let keyword = parts.next().unwrap_or("");
        match keyword {
            "meta" => {
                let key = parts.next().unwrap_or("").to_string();
                let value = parts.collect::<Vec<_>>().join(" ");
                meta.insert(key, value);
            }
            "case" => {}
            "roles" => {
                roles = parts.map(|s| s.to_string()).collect();
            }
            "flow" => {
                let sender = parts.next().expect("flow sender").to_string();
                let receiver = parts.next().expect("flow receiver").to_string();
                let sent = parts
                    .next()
                    .expect("flow sent")
                    .parse::<f64>()
                    .expect("sent");
                let received = parts
                    .next()
                    .expect("flow received")
                    .parse::<f64>()
                    .expect("received");
                flows.push((sender, receiver, sent, received));
            }
            "expect_f64" => {
                let key = parts.next().expect("expect_f64 key").to_string();
                let value = parts.next().expect("expect_f64 value");
                expectations.insert(key, f64::from_bits(hex_u64(value)));
            }
            "expect_usize" => {
                let key = parts.next().expect("expect_usize key").to_string();
                let value = parts.next().expect("expect_usize value");
                integers.insert(key, value.parse::<usize>().expect("usize"));
            }
            other => panic!("unknown fixture keyword: {other}"),
        }
    }

    Fixture {
        meta,
        roles,
        flows,
        expectations,
        integers,
    }
}

/// Pull a string value out of a small JSON document.
fn json_string(text: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let start = text.find(&needle)? + needle.len();
    let rest = &text[start..];
    let colon = rest.find(':')? + 1;
    let after = rest[colon..].trim_start();
    let open = after.find('"')? + 1;
    let close = after[open..].find('"')? + open;
    Some(after[open..close].to_string())
}

/// Pull a number out of a small JSON document.
fn json_number(text: &str, key: &str) -> Option<f64> {
    let needle = format!("\"{key}\"");
    let start = text.find(&needle)? + needle.len();
    let rest = &text[start..];
    let colon = rest.find(':')? + 1;
    let after = rest[colon..].trim_start();
    let end = after
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == '+'))
        .unwrap_or(after.len());
    after[..end].parse::<f64>().ok()
}

/// Verify the seal of a fixture against its registration.
///
/// Fails closed: a fixture whose bytes do not match the sealed sha256, or
/// whose length does not match, aborts the test run.
///
/// The registration also records the fixture's mtime. Git does not carry
/// mtimes, so that half of the seal cannot be checked after a clone; it is
/// asserted only when `REPERTORY_STRICT_SEAL=1` is set in the environment.
pub fn verify_seal(fixture_path: &str, registration_path: &str) {
    let bytes = std::fs::read(fixture_path)
        .unwrap_or_else(|e| panic!("cannot read fixture {fixture_path}: {e}"));
    let digest = sha256(&bytes);
    let registration = std::fs::read_to_string(registration_path)
        .unwrap_or_else(|e| panic!("cannot read registration {registration_path}: {e}"));

    let sealed = json_string(&registration, "sha256").expect("registration must carry a sha256");
    let actual = seam_ledger::hex(&digest);
    assert_eq!(
        actual, sealed,
        "SEAL BROKEN: {fixture_path} does not match the sealed sha256"
    );

    let sealed_bytes = json_number(&registration, "bytes").expect("registration must carry bytes");
    assert_eq!(
        bytes.len() as f64,
        sealed_bytes,
        "SEAL BROKEN: {fixture_path} is {} bytes, the seal says {sealed_bytes}",
        bytes.len()
    );

    let sealed_mtime = json_number(&registration, "sealed_mtime_epoch")
        .expect("registration must carry the sealed mtime");
    assert!(
        sealed_mtime > 0.0,
        "the sealed mtime must be a positive epoch second"
    );

    if std::env::var("REPERTORY_STRICT_SEAL").as_deref() == Ok("1") {
        let mtime = std::fs::metadata(fixture_path)
            .and_then(|meta| meta.modified())
            .expect("fixture mtime")
            .duration_since(UNIX_EPOCH)
            .expect("mtime after the epoch")
            .as_secs_f64();
        assert_eq!(
            mtime, sealed_mtime,
            "SEAL BROKEN: {fixture_path} mtime {mtime} does not match the sealed {sealed_mtime}"
        );
    }
}
