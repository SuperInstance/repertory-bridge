//! Acceptance test (a) from the architecture guide:
//!
//! > (a) a scene's three temperatures are independently settable and logged
//!
//! The test asserts rather than merely runs: it checks that setting one
//! temperature leaves the other two untouched, that the effective product
//! follows, and that every accepted change produced exactly one log entry
//! in order.

use scene_thermo::{ResidencyHeat, SceneThermo, TemperatureComponent, ThermoError};

#[test]
fn acceptance_a_three_temperatures_are_independently_settable_and_logged() {
    let mut scene =
        SceneThermo::new("tape-commit-0001", 0.8, 0.5, ResidencyHeat::Warm).expect("scene opens");

    // Baseline: the product is exploration T x load T x residency heat.
    assert_eq!(scene.field().exploration(), 0.8);
    assert_eq!(scene.field().load(), 0.5);
    assert_eq!(scene.field().residency(), ResidencyHeat::Warm);
    assert_eq!(scene.effective(), 0.8 * 0.5 * 1.0);
    assert!(scene.events().is_empty(), "a fresh scene has an empty log");

    // 1. Setting the exploration temperature touches nothing else.
    let first = scene.set_exploration(0.25).expect("exploration accepted");
    assert_eq!(first.component(), TemperatureComponent::Exploration);
    assert_eq!(first.previous_value(), 0.8);
    assert_eq!(first.current_value(), 0.25);
    assert_eq!(first.effective_after(), 0.25 * 0.5 * 1.0);
    assert_eq!(scene.field().load(), 0.5, "load must not move");
    assert_eq!(
        scene.field().residency(),
        ResidencyHeat::Warm,
        "residency must not move"
    );
    assert_eq!(scene.effective(), 0.25 * 0.5 * 1.0);
    assert_eq!(scene.events().len(), 1, "exactly one log entry per change");

    // 2. Setting the load temperature touches nothing else.
    let second = scene.set_load(0.4).expect("load accepted");
    assert_eq!(second.component(), TemperatureComponent::Load);
    assert_eq!(second.previous_value(), 0.5);
    assert_eq!(second.current_value(), 0.4);
    assert_eq!(
        scene.field().exploration(),
        0.25,
        "exploration must not move"
    );
    assert_eq!(
        scene.field().residency(),
        ResidencyHeat::Warm,
        "residency must not move"
    );
    assert_eq!(scene.effective(), 0.25 * 0.4 * 1.0);
    assert_eq!(scene.events().len(), 2);

    // 3. Setting the residency heat touches nothing else.
    let third = scene.set_residency(ResidencyHeat::Cold);
    assert_eq!(third.component(), TemperatureComponent::Residency);
    assert_eq!(third.previous_residency(), Some(ResidencyHeat::Warm));
    assert_eq!(third.current_residency(), Some(ResidencyHeat::Cold));
    assert_eq!(
        scene.field().exploration(),
        0.25,
        "exploration must not move"
    );
    assert_eq!(scene.field().load(), 0.4, "load must not move");
    assert_eq!(scene.effective(), 0.25 * 0.4 * 0.25);
    assert_eq!(scene.events().len(), 3);

    // The log is append-only, ordered, and names the component of every change.
    let sequences: Vec<u64> = scene.events().iter().map(|e| e.sequence()).collect();
    assert_eq!(
        sequences,
        vec![1, 2, 3],
        "sequence numbers must be monotonic"
    );
    let components: Vec<TemperatureComponent> =
        scene.events().iter().map(|e| e.component()).collect();
    assert_eq!(
        components,
        vec![
            TemperatureComponent::Exploration,
            TemperatureComponent::Load,
            TemperatureComponent::Residency,
        ],
        "each change must be logged against the component it changed"
    );

    // The log is the history, not a snapshot: every entry records the
    // effective temperature at the moment of the change.
    assert_eq!(scene.events()[0].effective_after(), 0.25 * 0.5 * 1.0);
    assert_eq!(scene.events()[1].effective_after(), 0.25 * 0.4 * 1.0);
    assert_eq!(scene.events()[2].effective_after(), 0.25 * 0.4 * 0.25);
}

#[test]
fn a_refused_temperature_is_neither_applied_nor_logged() {
    let mut scene =
        SceneThermo::new("tape-commit-0002", 0.8, 0.5, ResidencyHeat::Warm).expect("scene opens");

    let refused = scene
        .set_exploration(-1.0)
        .expect_err("negative temperature refused");
    assert_eq!(
        refused,
        ThermoError::NegativeTemperature {
            component: TemperatureComponent::Exploration,
            value: -1.0
        }
    );
    let refused = scene
        .set_load(f64::NAN)
        .expect_err("non-finite temperature refused");
    match refused {
        ThermoError::NonFiniteTemperature { component, value } => {
            assert_eq!(component, TemperatureComponent::Load);
            assert!(value.is_nan());
        }
        other => panic!("expected a non-finite refusal, got {other:?}"),
    }

    assert_eq!(
        scene.field().exploration(),
        0.8,
        "the field must be untouched"
    );
    assert_eq!(scene.field().load(), 0.5, "the field must be untouched");
    assert!(
        scene.events().is_empty(),
        "a refused change must not be logged"
    );
}
