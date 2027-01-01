//! Acceptance test (b) from the architecture guide:
//!
//! > (b) harmonic energy of a whisper leak is reproduced by a fixture
//!
//! The test asserts rather than merely runs. It checks the seal first and
//! refuses to continue if the fixture's bytes moved, then checks the
//! energies bit-for-bit against the expectations the independent Python
//! oracle wrote, then checks that the leak is localised to the seam the
//! whisper actually crossed.

mod common;

use common::{load, verify_seal};
use seam_ledger::{decompose_scene, FlowMatrix, RoleId, SeamFlow};

const FIXTURE: &str = "tests/fixtures/whisper_leak.fx";
const REGISTRATION: &str = "tests/fixtures/whisper_leak.registration.json";

#[test]
fn acceptance_b_harmonic_energy_of_a_whisper_leak_is_reproduced_by_a_fixture() {
    // Fail closed: if the fixture's bytes moved, nothing below is measured.
    verify_seal(FIXTURE, REGISTRATION);

    let fixture = load(FIXTURE);
    assert_eq!(
        fixture.meta.get("crate").map(String::as_str),
        Some("seam-ledger")
    );
    assert_eq!(
        fixture.meta.get("scenario").map(String::as_str),
        Some("whisper_leak")
    );

    let roles: Vec<RoleId> = fixture
        .roles
        .iter()
        .map(|name| RoleId::new(name).expect("role id"))
        .collect();
    let flows: Vec<SeamFlow> = fixture
        .flows
        .iter()
        .map(|(sender, receiver, sent, received)| {
            SeamFlow::new(
                RoleId::new(sender).expect("role id"),
                RoleId::new(receiver).expect("role id"),
                *sent,
                *received,
            )
            .expect("seam flow")
        })
        .collect();
    let matrix = FlowMatrix::build(&roles, &flows).expect("flow matrix");

    let audit = decompose_scene(&matrix);

    // The energies the fixture sealed, bit-for-bit.
    assert_eq!(
        audit.components.gradient.to_bits(),
        fixture.expectations["gradient"].to_bits(),
        "gradient energy must match the sealed fixture exactly"
    );
    assert_eq!(
        audit.components.curl.to_bits(),
        fixture.expectations["curl"].to_bits(),
        "curl energy must match the sealed fixture exactly"
    );
    assert_eq!(
        audit.components.harmonic.to_bits(),
        fixture.expectations["harmonic"].to_bits(),
        "harmonic energy must match the sealed fixture exactly"
    );
    assert_eq!(
        audit.frobenius_total.to_bits(),
        fixture.expectations["frobenius_total"].to_bits(),
        "the total energy must match the sealed fixture exactly"
    );

    // The whisper leak is present: the harmonic energy is not zero.
    assert!(
        audit.components.harmonic > 0.0,
        "a whisper leak must leave harmonic energy, got {}",
        audit.components.harmonic
    );
    assert!(audit.has_leak(), "the leak must be localised");
    assert!(
        audit.flagged(0.0),
        "the guide's rule is harmonic != 0 -> leak"
    );

    // And it is localised to the seam the whisper actually crossed:
    // rust-surgeon -> security-auditor, the third role to the second.
    let leak = audit.leak.expect("a localised leak");
    assert_eq!(leak.cell.0, fixture.integers["leak_from"]);
    assert_eq!(leak.cell.1, fixture.integers["leak_to"]);
    assert_eq!(leak.cell, (1, 2));
    assert_eq!(leak.from.as_str(), "rust-surgeon");
    assert_eq!(leak.to.as_str(), "security-auditor");
    assert_eq!(
        leak.imbalance,
        2.0 * fixture.expectations["leak_energy"],
        "the raw imbalance must be twice the harmonic energy of the cell"
    );

    // The three components are orthogonal, so the energies are Pythagorean.
    let rebuilt = (audit.components.gradient.powi(2)
        + audit.components.curl.powi(2)
        + audit.components.harmonic.powi(2))
    .sqrt();
    assert!(
        (rebuilt - audit.frobenius_total).abs() < 1e-12,
        "the split must be Pythagorean: rebuilt {rebuilt} vs total {}",
        audit.frobenius_total
    );
}

#[test]
fn a_balanced_scene_has_no_harmonic_energy_at_all() {
    let roles = vec![
        RoleId::new("director").expect("role"),
        RoleId::new("rust-surgeon").expect("role"),
    ];
    let flows = vec![SeamFlow::new(roles[0].clone(), roles[1].clone(), 3.0, 3.0).expect("seam")];
    let matrix = FlowMatrix::build(&roles, &flows).expect("matrix");
    let audit = decompose_scene(&matrix);
    assert_eq!(
        audit.components.harmonic.to_bits(),
        0.0f64.to_bits(),
        "a perfectly balanced transfer creates nothing, so harmonic is exactly zero"
    );
    assert!(!audit.has_leak());
    assert!(
        audit.components.gradient > 0.0,
        "the transfer is conservative"
    );
}
