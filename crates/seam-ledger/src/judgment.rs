//! Judgments, judgment keys, and the ledger that holds them.
//!
//! # The rule this module exists for
//!
//! Two judges looking at the same subject under the same question can
//! disagree. That is information, not damage. A ledger that collapses the
//! second judge into the first - by averaging, by keeping the last writer,
//! or by raising an error - throws away the disagreement and pretends the
//! measurement was never contested.
//!
//! So: the first judgment on a key is a sole reading; a second judgment
//! from a *different* judge is an agreement or a disagreement, both of which
//! are ordinary outcomes; and a second judgment from the *same* judge with
//! a different value is refused, because that is the one shape that really
//! is corruption of the record.

use std::fmt;

use crate::digest::BlobHash;
use crate::error::LedgerError;

/// A measurement, verified by tolerance.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Noul(f64);

impl Noul {
    /// A noul. Refused when it is not a finite number.
    pub fn new(value: f64) -> Result<Self, LedgerError> {
        if !value.is_finite() {
            return Err(LedgerError::InvalidNoul { value });
        }
        Ok(Self(value))
    }

    /// The measured value.
    pub fn value(&self) -> f64 {
        self.0
    }

    /// Whether this noul and another agree within a tolerance.
    pub fn agrees_with(&self, other: &Noul, tolerance: f64) -> bool {
        (self.0 - other.0).abs() <= tolerance
    }

    /// The distance between two nouls.
    pub fn distance(&self, other: &Noul) -> f64 {
        (self.0 - other.0).abs()
    }
}

impl fmt::Display for Noul {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// What was judged, under which question.
///
/// The judge is deliberately not part of the key: two judges reading the
/// same subject under the same question are reading the same thing, and
/// that is the situation the ledger has to be able to surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct JudgmentKey {
    subject: BlobHash,
    question: BlobHash,
}

impl JudgmentKey {
    /// The key of a judgment.
    pub fn new(subject: BlobHash, question: BlobHash) -> Self {
        Self { subject, question }
    }

    /// The blob that was judged.
    pub fn subject(&self) -> BlobHash {
        self.subject
    }

    /// The blob of the question file it was judged under.
    pub fn question(&self) -> BlobHash {
        self.question
    }
}

impl fmt::Display for JudgmentKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}@{}", self.subject.to_hex(), self.question.to_hex())
    }
}

/// One judge's measurement of one subject under one question.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Judgment {
    subject: BlobHash,
    question: BlobHash,
    judge: BlobHash,
    value: Noul,
}

impl Judgment {
    /// A judgment.
    pub fn new(subject: BlobHash, question: BlobHash, judge: BlobHash, value: Noul) -> Self {
        Self {
            subject,
            question,
            judge,
            value,
        }
    }

    /// The key this judgment is filed under.
    pub fn key(&self) -> JudgmentKey {
        JudgmentKey::new(self.subject, self.question)
    }

    /// The blob that was judged.
    pub fn subject(&self) -> BlobHash {
        self.subject
    }

    /// The blob of the question file.
    pub fn question(&self) -> BlobHash {
        self.question
    }

    /// The blob of the judge manifest.
    pub fn judge(&self) -> BlobHash {
        self.judge
    }

    /// The measured value.
    pub fn value(&self) -> Noul {
        self.value
    }
}

/// What happened when a judgment was logged.
#[derive(Debug, Clone, PartialEq)]
pub enum LogOutcome {
    /// The first reading on this key.
    Sole {
        /// The key.
        key: JudgmentKey,
        /// The judge that read.
        judge: BlobHash,
        /// The value read.
        value: Noul,
    },
    /// A second judge agreed, within tolerance.
    Agreement {
        /// The key.
        key: JudgmentKey,
        /// The agreed value.
        value: Noul,
        /// Every judge that read the key, in the order they were logged.
        judges: Vec<BlobHash>,
    },
    /// A second judge disagreed. This is a disagreement, not corruption.
    Disagreement {
        /// The key.
        key: JudgmentKey,
        /// Every judge's value, in the order they were logged.
        values: Vec<(BlobHash, Noul)>,
    },
    /// The same judge logged the same value again. Nothing changed.
    Duplicate {
        /// The key.
        key: JudgmentKey,
        /// The judge that re-logged.
        judge: BlobHash,
        /// The value re-logged.
        value: Noul,
    },
}

impl LogOutcome {
    /// The key this outcome is about.
    pub fn key(&self) -> JudgmentKey {
        match self {
            LogOutcome::Sole { key, .. }
            | LogOutcome::Agreement { key, .. }
            | LogOutcome::Disagreement { key, .. }
            | LogOutcome::Duplicate { key, .. } => *key,
        }
    }

    /// Whether this outcome is a disagreement.
    pub fn is_disagreement(&self) -> bool {
        matches!(self, LogOutcome::Disagreement { .. })
    }

    /// Whether this outcome is corruption of the record.
    ///
    /// Always false. Corruption is not an outcome: it is an error, and the
    /// ledger refuses the write instead of storing it. A disagreement is
    /// information the fleet needs, so it is never reported as corruption.
    pub fn is_corruption(&self) -> bool {
        false
    }
}

/// The append-only ledger of judgments.
#[derive(Debug, Clone)]
pub struct JudgmentLedger {
    records: Vec<Judgment>,
    tolerance: f64,
}

impl JudgmentLedger {
    /// A ledger whose judges must agree within `tolerance`.
    pub fn new(tolerance: f64) -> Result<Self, LedgerError> {
        if !tolerance.is_finite() || tolerance < 0.0 {
            return Err(LedgerError::ToleranceNotPositive { tolerance });
        }
        Ok(Self {
            records: Vec::new(),
            tolerance,
        })
    }

    /// A ledger that demands exact agreement.
    pub fn exact() -> Self {
        Self {
            records: Vec::new(),
            tolerance: 0.0,
        }
    }

    /// The agreement tolerance.
    pub fn tolerance(&self) -> f64 {
        self.tolerance
    }

    /// Every judgment logged so far, in order.
    pub fn records(&self) -> &[Judgment] {
        &self.records
    }

    /// Every judgment filed under one key, in order.
    pub fn judgments_for(&self, key: &JudgmentKey) -> Vec<&Judgment> {
        self.records.iter().filter(|r| r.key() == *key).collect()
    }

    /// How many keys have been read by more than one judge and disagreed.
    pub fn disagreement_count(&self) -> usize {
        self.disagreements().len()
    }

    /// Every disagreement the ledger has seen.
    pub fn disagreements(&self) -> Vec<(JudgmentKey, Vec<(BlobHash, Noul)>)> {
        let mut out: Vec<(JudgmentKey, Vec<(BlobHash, Noul)>)> = Vec::new();
        for record in &self.records {
            let key = record.key();
            if out.iter().any(|(seen, _)| *seen == key) {
                continue;
            }
            let values: Vec<(BlobHash, Noul)> = self
                .records
                .iter()
                .filter(|r| r.key() == key)
                .map(|r| (r.judge(), r.value()))
                .collect();
            if values.len() < 2 {
                continue;
            }
            let first = values[0].1;
            if values
                .iter()
                .all(|(_, value)| value.agrees_with(&first, self.tolerance))
            {
                continue;
            }
            out.push((key, values));
        }
        out
    }

    /// How many corruptions the ledger holds.
    ///
    /// Always zero: a conflicting write is refused, not stored.
    pub fn corruption_count(&self) -> usize {
        0
    }

    /// Log a judgment.
    ///
    /// Returns the outcome. Two judges disagreeing under one key is an
    /// ordinary outcome, not an error. The same judge changing its value
    /// under one key is refused with
    /// [LedgerError::JudgeValueConflict](crate::LedgerError::JudgeValueConflict)
    /// and nothing is written.
    pub fn log(&mut self, judgment: Judgment) -> Result<LogOutcome, LedgerError> {
        let key = judgment.key();
        let existing: Vec<Judgment> = self
            .records
            .iter()
            .filter(|record| record.key() == key)
            .copied()
            .collect();

        if existing.is_empty() {
            self.records.push(judgment);
            return Ok(LogOutcome::Sole {
                key,
                judge: judgment.judge(),
                value: judgment.value(),
            });
        }

        if let Some(prior) = existing
            .iter()
            .find(|record| record.judge() == judgment.judge())
        {
            if prior.value().agrees_with(&judgment.value(), self.tolerance) {
                return Ok(LogOutcome::Duplicate {
                    key,
                    judge: judgment.judge(),
                    value: judgment.value(),
                });
            }
            return Err(LedgerError::JudgeValueConflict {
                key,
                judge: judgment.judge(),
            });
        }

        self.records.push(judgment);
        let mut values: Vec<(BlobHash, Noul)> = existing
            .iter()
            .map(|record| (record.judge(), record.value()))
            .collect();
        values.push((judgment.judge(), judgment.value()));

        let first = values[0].1;
        if values
            .iter()
            .all(|(_, value)| value.agrees_with(&first, self.tolerance))
        {
            let judges = values.iter().map(|(judge, _)| *judge).collect();
            Ok(LogOutcome::Agreement {
                key,
                value: first,
                judges,
            })
        } else {
            Ok(LogOutcome::Disagreement { key, values })
        }
    }
}
