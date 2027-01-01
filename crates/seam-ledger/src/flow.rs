//! Roles and the seam flows between them.
//!
//! The guide's record of a seam is
//!
//! ```text
//! pub struct SeamFlow {
//!     pub from: RoleId, pub to: RoleId,
//!     pub entropy_sent: f64, pub entropy_received: f64,
//! }
//! ````
//!
//! and both numbers matter: a seam where what was sent is not what was
//! received is a seam where entropy appeared or vanished. That difference is
//! the raw signal the Hodge split sharpens.

use std::fmt;

use crate::error::LedgerError;

/// The name of a role in the cast.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RoleId(String);

impl RoleId {
    /// A role name. Refused when empty, over-long, or carrying control
    /// characters.
    pub fn new(name: &str) -> Result<Self, LedgerError> {
        let trimmed = name.trim();
        let refused =
            trimmed.is_empty() || trimmed.len() > 64 || trimmed.chars().any(char::is_control);
        if refused {
            return Err(LedgerError::InvalidRoleId {
                name: name.to_string(),
            });
        }
        Ok(Self(trimmed.to_string()))
    }

    /// The role name.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for RoleId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// One seam of one scene: what passed from one role to another.
#[derive(Debug, Clone, PartialEq)]
pub struct SeamFlow {
    sender: RoleId,
    receiver: RoleId,
    entropy_sent: f64,
    entropy_received: f64,
}

impl SeamFlow {
    /// Record a seam. Refused when the two roles are the same, or when either
    /// entropy number is negative or not finite.
    pub fn new(
        sender: RoleId,
        receiver: RoleId,
        entropy_sent: f64,
        entropy_received: f64,
    ) -> Result<Self, LedgerError> {
        if sender == receiver {
            return Err(LedgerError::SelfFlow { role: sender });
        }
        let bad = |sent: f64, received: f64| {
            !sent.is_finite() || sent < 0.0 || !received.is_finite() || received < 0.0
        };
        if bad(entropy_sent, entropy_received) {
            return Err(LedgerError::InvalidEntropy {
                sent: entropy_sent,
                received: entropy_received,
            });
        }
        Ok(Self {
            sender,
            receiver,
            entropy_sent,
            entropy_received,
        })
    }

    /// The role that sent.
    pub fn sender(&self) -> &RoleId {
        &self.sender
    }

    /// The role that received.
    pub fn receiver(&self) -> &RoleId {
        &self.receiver
    }

    /// What the sender sent.
    pub fn entropy_sent(&self) -> f64 {
        self.entropy_sent
    }

    /// What the receiver received.
    pub fn entropy_received(&self) -> f64 {
        self.entropy_received
    }

    /// The unaccounted entropy at this seam: sent minus received.
    ///
    /// Zero on a balanced seam. Positive when entropy left and did not
    /// arrive; negative when entropy arrived from nowhere. A whisper leak is
    /// the negative case: content that reached a role that was never meant
    /// to hold it.
    pub fn imbalance(&self) -> f64 {
        self.entropy_sent - self.entropy_received
    }
}

/// The net-flow matrix of a scene, assembled from its seam records.
///
/// The convention is fixed here and matters: `F[i][j]` is what role i
/// sent toward role j, and `F[j][i]` is the negative of what role j
/// received from role i. A perfectly balanced scene therefore has an
/// antisymmetric matrix, and any departure from antisymmetry is entropy that
/// was created or destroyed.
#[derive(Debug, Clone, PartialEq)]
pub struct FlowMatrix {
    roles: Vec<RoleId>,
    matrix: Vec<Vec<f64>>,
    flows: Vec<SeamFlow>,
}

impl FlowMatrix {
    /// Assemble the matrix of a scene from its cast and its seam records.
    ///
    /// Refused when a role is listed twice, when a seam names a role that is
    /// not in the cast, or when two seams record the same ordered pair.
    pub fn build(roles: &[RoleId], flows: &[SeamFlow]) -> Result<Self, LedgerError> {
        for (i, role) in roles.iter().enumerate() {
            if roles.iter().skip(i + 1).any(|other| other == role) {
                return Err(LedgerError::DuplicateRole { role: role.clone() });
            }
        }

        let mut matrix = vec![vec![0.0; roles.len()]; roles.len()];
        let mut seen: Vec<(usize, usize)> = Vec::new();
        for flow in flows {
            let sender = roles
                .iter()
                .position(|role| role == flow.sender())
                .ok_or_else(|| LedgerError::UnknownRole {
                    role: flow.sender().clone(),
                })?;
            let receiver = roles
                .iter()
                .position(|role| role == flow.receiver())
                .ok_or_else(|| LedgerError::UnknownRole {
                    role: flow.receiver().clone(),
                })?;
            if seen.contains(&(sender, receiver)) {
                return Err(LedgerError::DuplicateFlow {
                    from: flow.sender().clone(),
                    to: flow.receiver().clone(),
                });
            }
            seen.push((sender, receiver));
            matrix[sender][receiver] += flow.entropy_sent();
            matrix[receiver][sender] -= flow.entropy_received();
        }

        Ok(Self {
            roles: roles.to_vec(),
            matrix,
            flows: flows.to_vec(),
        })
    }

    /// The cast, in matrix order.
    pub fn roles(&self) -> &[RoleId] {
        &self.roles
    }

    /// The net-flow matrix.
    pub fn matrix(&self) -> &[Vec<f64>] {
        &self.matrix
    }

    /// The seam records the matrix was built from.
    pub fn flows(&self) -> &[SeamFlow] {
        &self.flows
    }

    /// The index of a role in the matrix.
    pub fn index_of(&self, role: &RoleId) -> Option<usize> {
        self.roles.iter().position(|other| other == role)
    }

    /// The total unaccounted entropy on one ordered pair of roles.
    pub fn imbalance_between(&self, from: &RoleId, to: &RoleId) -> f64 {
        self.flows
            .iter()
            .filter(|flow| flow.sender() == from && flow.receiver() == to)
            .map(SeamFlow::imbalance)
            .sum()
    }
}
