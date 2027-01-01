//! Why this crate implements the split instead of calling the
//! fleet's existing Hodge crate.
//!
//! The fleet already publishes `entropy-conservation-rs` 0.1.0, and the
//! architecture guide points at that family of laws. It was measured before
//! this code was written, and two of its numbers do not survive the
//! measurement:
//!
//! 1. It applies the gradient projection to the whole matrix rather than to
//!    its antisymmetric part, so a perfectly balanced pairwise transfer
//!    leaves a residual and a non-zero harmonic energy. A leak detector
//!    built on it fires on every ordinary transfer.
//! 2. Its harmonic mass does not localise: on the whisper-leak scene the
//!    largest harmonic cell is not the seam the whisper crossed.
//!
//! The other candidate, `lau-sheaf-cohomology` 0.1.1, is excluded by the
//! zero-dependency law: its published artifact depends on `serde` and
//! `serde_json`.
//!
//! The comparison below runs against the real published crate, as a
//! dev-dependency. A dev-dependency does not reach the published artifact's
//! dependency graph, so the runtime-dependency law still holds.

use entropy_conservation_rs::hodge_decomposition::decompose;
use seam_ledger::{decompose_scene, FlowMatrix, RoleId, SeamFlow};

fn cast() -> Vec<RoleId> {
    vec![
        RoleId::new("director").expect("role"),
        RoleId::new("rust-surgeon").expect("role"),
        RoleId::new("security-auditor").expect("role"),
    ]
}

/// The whisper-leak scene: two balanced seams and one that is not.
fn leak_scene() -> FlowMatrix {
    let roles = cast();
    let flows = vec![
        SeamFlow::new(roles[0].clone(), roles[1].clone(), 2.0, 2.0).expect("seam"),
        SeamFlow::new(roles[0].clone(), roles[2].clone(), 1.5, 1.5).expect("seam"),
        SeamFlow::new(roles[1].clone(), roles[2].clone(), 0.75, 0.0).expect("seam"),
    ];
    FlowMatrix::build(&roles, &flows).expect("matrix")
}

/// The largest absolute harmonic cell, by the prior art's own matrices.
fn prior_art_peak(matrix: &[Vec<f64>]) -> ((usize, usize), f64) {
    let components = decompose(matrix);
    let mut best = ((0usize, 0usize), 0.0f64);
    for (i, row) in components.harmonic.iter().enumerate() {
        for (j, cell) in row.iter().enumerate() {
            if i == j {
                continue;
            }
            let value = cell.abs();
            if value > best.1 {
                best = ((i, j), value);
            }
        }
    }
    best
}

#[test]
fn the_prior_art_flags_a_perfectly_balanced_transfer() {
    let roles = vec![
        RoleId::new("director").expect("role"),
        RoleId::new("rust-surgeon").expect("role"),
    ];
    let flows = vec![SeamFlow::new(roles[0].clone(), roles[1].clone(), 3.0, 3.0).expect("seam")];
    let matrix = FlowMatrix::build(&roles, &flows).expect("matrix");

    // This crate: the transfer is exact, so the harmonic energy is zero.
    let audit = decompose_scene(&matrix);
    assert_eq!(audit.components.harmonic.to_bits(), 0.0f64.to_bits());

    // The prior art: the same transfer leaves harmonic energy behind.
    let prior = decompose(matrix.matrix());
    assert!(
        prior.harmonic_energy() > 4.2,
        "the prior art reports {} for a balanced transfer, where this crate reports 0",
        prior.harmonic_energy()
    );
    assert!(
        (prior.harmonic_energy() - 4.242_640_687_119_285).abs() < 1e-12,
        "the prior art's harmonic energy for a balanced transfer is 4.242640687119285, got {}",
        prior.harmonic_energy()
    );
}

#[test]
fn the_prior_art_does_not_localise_the_leak_to_the_leaking_seam() {
    let matrix = leak_scene();

    // This crate localises the leak to rust-surgeon -> security-auditor.
    let audit = decompose_scene(&matrix);
    let leak = audit.leak.expect("a localised leak");
    assert_eq!(leak.cell, (1, 2));

    // The prior art's largest harmonic cell is somewhere else.
    let (cell, _) = prior_art_peak(matrix.matrix());
    assert_ne!(
        cell,
        (1, 2),
        "the prior art's peak cell {cell:?} is not the seam the whisper crossed"
    );
}
