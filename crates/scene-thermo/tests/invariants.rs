//! Invariants that hold beyond the acceptance test.

use scene_thermo::{ResidencyHeat, SceneThermo, TemperatureComponent, ThermoError};

#[test]
fn residency_heat_is_ordered_hot_to_cold() {
    assert!(ResidencyHeat::Warm.heat_level() > ResidencyHeat::Cooling.heat_level());
    assert!(ResidencyHeat::Cooling.heat_level() > ResidencyHeat::Cold.heat_level());
    assert!(
        ResidencyHeat::Cold.heat_level() > 0.0,
        "the product must never collapse to zero"
    );
}

#[test]
fn the_effective_temperature_is_the_documented_product() {
    let scene = SceneThermo::new("tape-commit-0003", 0.8, 0.25, ResidencyHeat::Cooling)
        .expect("scene opens");
    assert_eq!(
        scene.effective(),
        0.8 * 0.25 * ResidencyHeat::Cooling.heat_level()
    );
    assert_eq!(
        scene.field().component(TemperatureComponent::Residency),
        ResidencyHeat::Cooling.heat_level()
    );
}

#[test]
fn an_empty_scene_id_is_refused() {
    let refused = SceneThermo::new("   ", 0.5, 0.5, ResidencyHeat::Warm).expect_err("refused");
    assert_eq!(refused, ThermoError::EmptySceneId);
}

#[test]
fn the_same_operations_produce_the_same_log() {
    fn run() -> Vec<String> {
        let mut scene =
            SceneThermo::new("tape-commit-0004", 0.8, 0.5, ResidencyHeat::Warm).expect("opens");
        scene.set_exploration(0.3).expect("accepted");
        scene.set_load(0.7).expect("accepted");
        scene.set_residency(ResidencyHeat::Cooling);
        scene
            .events()
            .iter()
            .map(|e| e.to_string())
            .collect::<Vec<_>>()
    }
    assert_eq!(run(), run(), "the log must be deterministic");
}
