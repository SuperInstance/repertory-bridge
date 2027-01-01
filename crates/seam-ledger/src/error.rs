//! Typed errors.
//!
//! Zero runtime dependencies means no `thiserror`. Every refusal is a
//! variant of one enum, and each variant carries what caused it.

use std::fmt;

use crate::digest::BlobHash;
use crate::flow::RoleId;
use crate::judgment::JudgmentKey;

/// Every way the ledger can refuse a record.
#[derive(Debug, Clone, PartialEq)]
pub enum LedgerError {
    /// A role name was empty, over-long, or carried control characters.
    InvalidRoleId {
        /// The rejected name.
        name: String,
    },
    /// A blob hash was not 64 hexadecimal characters.
    InvalidHash {
        /// The rejected text.
        hex: String,
    },
    /// A noul was not a finite number.
    InvalidNoul {
        /// The rejected value.
        value: f64,
    },
    /// A seam carried a negative or non-finite entropy number.
    InvalidEntropy {
        /// The rejected sent amount.
        sent: f64,
        /// The rejected received amount.
        received: f64,
    },
    /// A seam ran from a role back to itself.
    SelfFlow {
        /// The role in question.
        role: RoleId,
    },
    /// A seam named a role that is not in the cast.
    UnknownRole {
        /// The role that was not found.
        role: RoleId,
    },
    /// A role was listed twice in the cast.
    DuplicateRole {
        /// The repeated role.
        role: RoleId,
    },
    /// Two seams recorded the same ordered pair of roles.
    DuplicateFlow {
        /// The sending role.
        from: RoleId,
        /// The receiving role.
        to: RoleId,
    },
    /// The same judge logged two different values under one key.
    ///
    /// This is the one thing the ledger treats as corruption. Two
    /// *different* judges disagreeing under one key is not an error; it is
    /// a disagreement, and it is reported as one.
    JudgeValueConflict {
        /// The key both judgments were filed under.
        key: JudgmentKey,
        /// The judge that changed its mind.
        judge: BlobHash,
    },
    /// The agreement tolerance was negative or not finite.
    ToleranceNotPositive {
        /// The rejected tolerance.
        tolerance: f64,
    },
}

impl fmt::Display for LedgerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LedgerError::InvalidRoleId { name } => write!(f, "invalid role id: {name:?}"),
            LedgerError::InvalidHash { hex } => write!(f, "invalid blob hash: {hex:?}"),
            LedgerError::InvalidNoul { value } => write!(f, "noul must be finite, got {value}"),
            LedgerError::InvalidEntropy { sent, received } => {
                write!(
                    f,
                    "entropy must be finite and non-negative, got {sent}/{received}"
                )
            }
            LedgerError::SelfFlow { role } => write!(f, "a seam may not run from {role} to itself"),
            LedgerError::UnknownRole { role } => write!(f, "role {role} is not in the cast"),
            LedgerError::DuplicateRole { role } => write!(f, "role {role} is listed twice"),
            LedgerError::DuplicateFlow { from, to } => {
                write!(f, "two seams recorded {from} -> {to}")
            }
            LedgerError::JudgeValueConflict { key, judge } => write!(
                f,
                "judge {judge} logged two different values under key {key}"
            ),
            LedgerError::ToleranceNotPositive { tolerance } => {
                write!(
                    f,
                    "tolerance must be finite and non-negative, got {tolerance}"
                )
            }
        }
    }
}

impl std::error::Error for LedgerError {}
