//! Acceptance test (c) from the architecture guide:
//!
//! > (c) a judgment logged by two judges on the same key surfaces as
//! > disagreement, not corruption
//!
//! The test asserts rather than merely runs: it checks that the second
//! judge produces a disagreement outcome, that the outcome is not flagged as
//! corruption, that both readings survive in the ledger, and that the one
//! thing that really is corruption - the same judge changing its value -
//! is refused with nothing written.

use seam_ledger::{BlobHash, Judgment, JudgmentLedger, LogOutcome, Noul};

fn subject() -> BlobHash {
    BlobHash::of(b"subject:the-patch-under-review")
}

fn question() -> BlobHash {
    BlobHash::of(b"question:does-it-apply-cleanly")
}

fn judge_a() -> BlobHash {
    BlobHash::of(b"judge:quilt-pincher")
}

fn judge_b() -> BlobHash {
    BlobHash::of(b"judge:security-auditor")
}

#[test]
fn acceptance_c_two_judges_on_one_key_are_a_disagreement_not_corruption() {
    let mut ledger = JudgmentLedger::new(0.01).expect("ledger");

    let first = ledger
        .log(Judgment::new(
            subject(),
            question(),
            judge_a(),
            Noul::new(0.91).expect("noul"),
        ))
        .expect("the first reading is logged");
    assert!(
        matches!(first, LogOutcome::Sole { .. }),
        "the first reading on a key is a sole reading"
    );

    let second = ledger
        .log(Judgment::new(
            subject(),
            question(),
            judge_b(),
            Noul::new(0.42).expect("noul"),
        ))
        .expect("a disagreement is not an error");

    assert!(
        second.is_disagreement(),
        "two judges who disagree on one key must surface as a disagreement"
    );
    assert!(
        !second.is_corruption(),
        "a disagreement must never be reported as corruption"
    );
    assert_eq!(
        second.key(),
        first.key(),
        "both readings are filed under one key"
    );

    // The disagreement is legible: it names both judges and both values.
    match &second {
        LogOutcome::Disagreement { values, .. } => {
            assert_eq!(values.len(), 2, "both readings must be named");
            assert_eq!(values[0].0, judge_a());
            assert_eq!(values[0].1.value(), 0.91);
            assert_eq!(values[1].0, judge_b());
            assert_eq!(values[1].1.value(), 0.42);
        }
        other => panic!("expected a disagreement, got {other:?}"),
    }

    // Nothing was thrown away and nothing was corrupted.
    assert_eq!(ledger.records().len(), 2, "both readings must be kept");
    assert_eq!(
        ledger.disagreement_count(),
        1,
        "the disagreement is counted"
    );
    assert_eq!(
        ledger.corruption_count(),
        0,
        "the ledger holds no corruption"
    );
}

#[test]
fn two_judges_who_agree_produce_an_agreement() {
    let mut ledger = JudgmentLedger::new(0.01).expect("ledger");
    ledger
        .log(Judgment::new(
            subject(),
            question(),
            judge_a(),
            Noul::new(0.91).expect("noul"),
        ))
        .expect("logged");
    let outcome = ledger
        .log(Judgment::new(
            subject(),
            question(),
            judge_b(),
            Noul::new(0.905).expect("noul"),
        ))
        .expect("logged");
    match &outcome {
        LogOutcome::Agreement { judges, value, .. } => {
            assert_eq!(judges.len(), 2);
            assert_eq!(value.value(), 0.91);
        }
        other => panic!("expected an agreement, got {other:?}"),
    }
    assert!(!outcome.is_disagreement());
    assert_eq!(ledger.disagreement_count(), 0);
}

#[test]
fn the_same_judge_changing_its_value_is_refused_and_writes_nothing() {
    let mut ledger = JudgmentLedger::new(0.01).expect("ledger");
    ledger
        .log(Judgment::new(
            subject(),
            question(),
            judge_a(),
            Noul::new(0.91).expect("noul"),
        ))
        .expect("logged");
    let refused = ledger.log(Judgment::new(
        subject(),
        question(),
        judge_a(),
        Noul::new(0.42).expect("noul"),
    ));
    assert!(
        refused.is_err(),
        "one judge cannot file two different values under one key"
    );
    assert_eq!(
        ledger.records().len(),
        1,
        "the refused write must not be stored"
    );
    assert_eq!(ledger.corruption_count(), 0);
}

#[test]
fn the_same_judge_filing_the_same_value_again_is_a_duplicate() {
    let mut ledger = JudgmentLedger::new(0.01).expect("ledger");
    ledger
        .log(Judgment::new(
            subject(),
            question(),
            judge_a(),
            Noul::new(0.91).expect("noul"),
        ))
        .expect("logged");
    let outcome = ledger
        .log(Judgment::new(
            subject(),
            question(),
            judge_a(),
            Noul::new(0.91).expect("noul"),
        ))
        .expect("logged");
    assert!(
        matches!(outcome, LogOutcome::Duplicate { .. }),
        "an identical re-log is a duplicate, not a disagreement"
    );
    assert_eq!(ledger.records().len(), 1, "a duplicate is not stored twice");
    assert_eq!(ledger.disagreement_count(), 0);
}
