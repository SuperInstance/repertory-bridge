//! `seam-ledger` - the L2 constitutive bridge's seam ledger.
//!
//! The architecture guide puts the constitutive bridge at L2 and calls it
//! "the one missing build". This crate is the seam half of it: what passed
//! between roles in a scene, whether the entropy was conserved, and where a
//! whisper leaked.
//!
//! It carries the guide's own sketch:
//!
//! ```text
//! pub struct SeamFlow {
//!     pub from: RoleId, pub to: RoleId,
//!     pub entropy_sent: f64, pub entropy_received: f64,
//! }
//! // after the scene: HodgeComponents { gradient, curl, harmonic }
//! // harmonic != 0 -> W1 leak -> scene flagged, auditor localized to [i][j]
//!
//! pub struct Judgment {
//!     pub subject: BlobHash,   // what's being judged
//!     pub question: BlobHash,  // under which question-file
//!     pub judge: BlobHash,     // which judge manifest
//!     pub value: Noul,         // measurement, verified by tolerance
//! }
//! ````
//!
//! # The three things it does
//!
//! 1. **Split a scene's flows** into gradient, curl and harmonic, with the
//!    three parts orthogonal, so the energies satisfy a Pythagorean
//!    identity. A whisper leak is not "some harmonic energy"; it is
//!    localised to one seam.
//! 2. **Surface disagreement** between two judges reading the same subject
//!    under the same question, as a disagreement and not as corruption.
//! 3. **Refuse corruption**: the same judge filing two different values
//!    under one key is an error, and nothing is written.
//!
//! # What this crate is NOT
//!
//! * It is not the seam projection itself. It does not admit, refuse, or
//!   abstain; it audits what already passed.
//! * It is not a secrecy mechanism. It cannot tell you a whisper *should*
//!   have been private; it can tell you that entropy crossed a seam that
//!   did not balance.
//! * It is not a substitute for the judge manifests. Blob hashes are
//!   opaque here: this crate never opens a subject, a question, or a judge.
//!
//! # Example
//!
//! ```
//! use seam_ledger::{BlobHash, FlowMatrix, Judgment, JudgmentLedger, Noul, RoleId, SeamFlow};
//!
//! let a = RoleId::new("director")?;
//! let b = RoleId::new("rust-surgeon")?;
//! let flow = SeamFlow::new(a.clone(), b.clone(), 2.0, 2.0)?;
//! let matrix = FlowMatrix::build(&[a.clone(), b], &[flow])?;
//!
//! let audit = seam_ledger::decompose_scene(&matrix);
//! assert_eq!(audit.components.harmonic, 0.0);   // a balanced seam is exact
//! assert!(!audit.has_leak());
//!
//! let subject = BlobHash::of(b"patch");
//! let question = BlobHash::of(b"does it apply cleanly");
//! let mut ledger = JudgmentLedger::new(0.01)?;
//! ledger.log(Judgment::new(subject, question, BlobHash::of(b"judge-a"), Noul::new(0.91)?))?;
//! let outcome = ledger.log(Judgment::new(subject, question, BlobHash::of(b"judge-b"), Noul::new(0.42)?))?;
//! assert!(outcome.is_disagreement());
//! assert!(!outcome.is_corruption());
//! # Ok::<(), seam_ledger::LedgerError>(())
//! ````

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod digest;
pub mod error;
pub mod flow;
pub mod hodge;
pub mod judgment;

pub use digest::{hex, sha256, BlobHash};
pub use error::LedgerError;
pub use flow::{FlowMatrix, RoleId, SeamFlow};
pub use hodge::{decompose_scene, split_hodge, HodgeComponents, HodgeSplit, LeakSite, SceneAudit};
pub use judgment::{Judgment, JudgmentKey, JudgmentLedger, LogOutcome, Noul};
