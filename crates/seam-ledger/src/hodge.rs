//! The Hodge split of a scene's flows.
//!
//! # The mathematics
//!
//! A scene's net-flow matrix `F` is split into three orthogonal parts:
//!
//! ```text
//! S = (F + F^T)/2              symmetric      -> harmonic
//! A = (F - F^T)/2              antisymmetric -> exact + coexact
//! b_i = sum_j A[i][j]          net outflow of role i inside A
//! G[i][j] = (b_i - b_j)/n      gradient      (potential differences)
//! C = A - G                    curl          (zero row sums, orthogonal to G)
//! ````
//!
//! and `F = G + C + S` with the three parts pairwise orthogonal, so the
//! energies obey the Pythagorean identity
//!
//! ```text
//! ||F||_F^2 = ||G||_F^2 + ||C||_F^2 + ||S||_F^2
//! ````
//!
//! # What each part means
//!
//! * **Gradient** - conservative flow: one role's gain is another role's
//!   loss. A plain pairwise transfer lands here, and lands here *exactly*:
//!   its harmonic energy is zero, not nearly zero.
//! * **Curl** - cyclic flow: entropy circulates without any role's net
//!   changing. A three-role cycle lands here.
//! * **Harmonic** - the residual: entropy that was created or destroyed.
//!   A whisper leak lands here, and because the symmetric part carries the
//!   imbalance of exactly one seam, the leak is localised to that seam.
//!
//! # Prior art, and why this is not a call to it
//!
//! The fleet already has a Hodge implementation:
//! [SuperInstance/entropy-conservation-rs](https://github.com/SuperInstance/entropy-conservation-rs),
//! published as `entropy-conservation-rs` 0.1.0. It is cited here, and
//! it was measured before this code was written. Two findings drove the
//! decision to implement the split here instead:
//!
//! 1. That implementation applies the gradient projection to the whole
//!    matrix rather than to its antisymmetric part, so a perfectly balanced
//!    pairwise transfer leaves a residual and a non-zero harmonic energy.
//!    Measured on [[0, 3], [-3, 0]] it reports harmonic 4.2426 where this
//!    crate reports 0.0. Its README claims 0.0.
//! 2. Its harmonic mass does not localise: on a three-role scene whose leak
//!    was at cell [1][2], the largest harmonic cell was [2][0]. An auditor
//!    pointed at [2][0] would be pointed at the wrong seam.
//!
//! The other candidate, [SuperInstance/lau-sheaf-cohomology](https://github.com/SuperInstance/lau-sheaf-cohomology),
//! is excluded by the zero-dependency law: its published 0.1.1 artifact
//! depends on `serde` and `serde_json`.

use crate::flow::{FlowMatrix, RoleId};

/// The three energies of a Hodge split.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HodgeComponents {
    /// Conservative, potential-driven flow.
    pub gradient: f64,
    /// Cyclic flow that no role's net changes.
    pub curl: f64,
    /// Entropy created or destroyed.
    pub harmonic: f64,
}

impl HodgeComponents {
    /// The total energy of the scene.
    pub fn total(&self) -> f64 {
        (self.gradient.powi(2) + self.curl.powi(2) + self.harmonic.powi(2)).sqrt()
    }
}

/// The seam a leak was localised to.
#[derive(Debug, Clone, PartialEq)]
pub struct LeakSite {
    /// The role the entropy left.
    pub from: RoleId,
    /// The role the entropy reached.
    pub to: RoleId,
    /// The cell [i][j] of the harmonic component.
    pub cell: (usize, usize),
    /// The raw imbalance at that seam: sent minus received.
    pub imbalance: f64,
    /// The harmonic energy carried by that cell.
    pub harmonic_energy: f64,
}

/// The audit of one scene.
#[derive(Debug, Clone, PartialEq)]
pub struct SceneAudit {
    /// The three energies.
    pub components: HodgeComponents,
    /// The localised leak, if the scene has one.
    pub leak: Option<LeakSite>,
    /// The total energy of the flow matrix.
    pub frobenius_total: f64,
}

impl SceneAudit {
    /// Whether a leak was localised.
    pub fn has_leak(&self) -> bool {
        self.leak.is_some()
    }

    /// Whether the harmonic energy is above a threshold.
    ///
    /// The threshold is the caller's: the guide's rule is "harmonic != 0 ->
    /// W1 leak", and this crate does not know what counts as zero for a
    /// given scene's scale.
    pub fn flagged(&self, threshold: f64) -> bool {
        self.components.harmonic > threshold
    }
}

/// The three component matrices of a split.
#[derive(Debug, Clone, PartialEq)]
pub struct HodgeSplit {
    /// The gradient part.
    pub gradient: Vec<Vec<f64>>,
    /// The curl part.
    pub curl: Vec<Vec<f64>>,
    /// The harmonic part.
    pub harmonic: Vec<Vec<f64>>,
}

/// The Frobenius norm over the off-diagonal entries.
fn frobenius(matrix: &[Vec<f64>]) -> f64 {
    let mut sum = 0.0;
    for (i, row) in matrix.iter().enumerate() {
        for (j, value) in row.iter().enumerate() {
            if i != j {
                sum += value * value;
            }
        }
    }
    sum.sqrt()
}

/// Split a square net-flow matrix into its gradient, curl and harmonic parts.
pub fn split_hodge(flow: &[Vec<f64>]) -> HodgeSplit {
    let n = flow.len();
    if n == 0 {
        return HodgeSplit {
            gradient: Vec::new(),
            curl: Vec::new(),
            harmonic: Vec::new(),
        };
    }

    let mut symmetric = vec![vec![0.0; n]; n];
    let mut antisymmetric = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..n {
            symmetric[i][j] = 0.5 * (flow[i][j] + flow[j][i]);
            antisymmetric[i][j] = 0.5 * (flow[i][j] - flow[j][i]);
        }
    }

    let mut outflow = vec![0.0; n];
    for (i, row) in antisymmetric.iter().enumerate() {
        outflow[i] = row.iter().sum();
    }

    let mut gradient = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..n {
            gradient[i][j] = (outflow[i] - outflow[j]) / n as f64;
        }
    }

    let mut curl = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..n {
            curl[i][j] = antisymmetric[i][j] - gradient[i][j];
        }
    }

    HodgeSplit {
        gradient,
        curl,
        harmonic: symmetric,
    }
}

/// Audit a scene: split its flows and localise any leak.
pub fn decompose_scene(flows: &FlowMatrix) -> SceneAudit {
    let split = split_hodge(flows.matrix());
    let components = HodgeComponents {
        gradient: frobenius(&split.gradient),
        curl: frobenius(&split.curl),
        harmonic: frobenius(&split.harmonic),
    };

    let mut leak: Option<LeakSite> = None;
    for (i, row) in split.harmonic.iter().enumerate() {
        for (j, value) in row.iter().enumerate().skip(i + 1) {
            let energy = value.abs();
            let better = match &leak {
                None => true,
                Some(site) => energy > site.harmonic_energy,
            };
            if better && energy > 0.0 {
                let from = flows.roles()[i].clone();
                let to = flows.roles()[j].clone();
                let imbalance = flows.imbalance_between(&from, &to);
                leak = Some(LeakSite {
                    from,
                    to,
                    cell: (i, j),
                    imbalance,
                    harmonic_energy: energy,
                });
            }
        }
    }

    SceneAudit {
        components,
        leak,
        frobenius_total: frobenius(flows.matrix()),
    }
}
