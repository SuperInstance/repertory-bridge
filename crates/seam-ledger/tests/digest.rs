//! The digest under the seal.
//!
//! The fixture seal is checked with this crate's own SHA-256, so the
//! implementation is pinned against the FIPS 180-4 vectors first. If the
//! digest drifts, the seal stops meaning anything, and the seal is the
//! thing the acceptance test leans on.

use seam_ledger::{sha256, BlobHash};

fn hex(data: &[u8]) -> String {
    seam_ledger::hex(&sha256(data))
}

#[test]
fn sha256_matches_the_fips_180_4_vectors() {
    assert_eq!(
        hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
    assert_eq!(
        hex(b"abcdefghbcdefghicdefghijdefghijkefghijklfghijklmghijklmnhijklmnoijklmnopjklmnopqklmnopqrlmnopqrsmnopqrstnopqrstu"),
        "cf5b16a778af8380036ce59e7b0492370b249b11e8f07a51afac45037afee9d1"
    );
    let million_a = vec![b'a'; 1_000_000];
    assert_eq!(
        hex(&million_a),
        "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
    );
}

#[test]
fn a_blob_hash_round_trips_through_hexadecimal() {
    let hash = BlobHash::of(b"the patch under review");
    let text = hash.to_hex();
    assert_eq!(text.len(), 64);
    assert_eq!(BlobHash::from_hex(&text).expect("round trip"), hash);
}

#[test]
fn a_malformed_blob_hash_is_refused() {
    assert!(BlobHash::from_hex("too short").is_err());
    assert!(BlobHash::from_hex(&"z".repeat(64)).is_err());
    assert!(BlobHash::from_hex(&"0".repeat(63)).is_err());
}
