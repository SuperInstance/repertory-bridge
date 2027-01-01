//! The three temperatures of a scene.
//!
//! The architecture guide writes the L2 bridge as
//! `T_field = exploration T x load T x residency heat` and insists that the
//! three components are "never conflated". This module is that field, and
//! the guarantee it makes is narrow and testable: each of the three is
//! settable on its own, and setting one never touches another.

use std::fmt;

use crate::error::ThermoError;

/// Which of the three temperatures a value belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TemperatureComponent {
    /// The Boltzmann casting temperature, `T_explore`.
    Exploration,
    /// The workload temperature of the scene.
    Load,
    /// The residency heat of the costume.
    Residency,
}

impl fmt::Display for TemperatureComponent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            TemperatureComponent::Exploration => "exploration",
            TemperatureComponent::Load => "load",
            TemperatureComponent::Residency => "residency",
        };
        f.write_str(name)
    }
}

/// Where a costume sits in the wardrobe.
///
/// The guide names this state "from OpenConstruct: Warm | Cooling | Cold"
/// and ties it to LRU eviction by heat rather than by age. It is a
/// categorical state, not a free number, so it is modelled as an enum; its
/// numeric temperature is derived by `ResidencyHeat::heat_level`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ResidencyHeat {
    /// Loaded and hot: most recently used, furthest from eviction.
    Warm,
    /// Loaded but decaying: eligible for eviction.
    Cooling,
    /// Not resident: evicted, and must be reloaded from the seed bank.
    Cold,
}

impl ResidencyHeat {
    /// The three states, hot to cold.
    pub const ALL: [ResidencyHeat; 3] = [
        ResidencyHeat::Warm,
        ResidencyHeat::Cooling,
        ResidencyHeat::Cold,
    ];

    /// The heat level as a dimensionless factor in `(0, 1]`.
    ///
    /// Warm is 1.0, Cooling is 0.5, Cold is 0.25. The floor is 0.25 and not
    /// 0.0 on purpose: a cold costume still costs a load, and a temperature
    /// field that could reach zero would silence a role forever. The guide
    /// does not fix these numbers - it only fixes the product - so the
    /// choice is recorded here and flagged as an open decision.
    pub fn heat_level(&self) -> f64 {
        match self {
            ResidencyHeat::Warm => 1.0,
            ResidencyHeat::Cooling => 0.5,
            ResidencyHeat::Cold => 0.25,
        }
    }

    /// The lowercase name used in logs and on disk.
    pub fn as_str(&self) -> &'static str {
        match self {
            ResidencyHeat::Warm => "warm",
            ResidencyHeat::Cooling => "cooling",
            ResidencyHeat::Cold => "cold",
        }
    }
}

impl fmt::Display for ResidencyHeat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The temperature field of one scene.
///
/// The members are private on purpose: the guide's sketch makes them public,
/// but a public member can be written without a log entry, and the log is
/// what acceptance test (a) is about. Mutate through
/// `SceneThermo`, which logs every change.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TemperatureField {
    exploration: f64,
    load: f64,
    residency: ResidencyHeat,
}

/// Refuse a temperature that is not a usable number.
fn validate(component: TemperatureComponent, value: f64) -> Result<(), ThermoError> {
    if !value.is_finite() {
        return Err(ThermoError::NonFiniteTemperature { component, value });
    }
    if value < 0.0 {
        return Err(ThermoError::NegativeTemperature { component, value });
    }
    Ok(())
}

impl TemperatureField {
    /// Build a field, refusing non-finite or negative temperatures.
    pub fn new(exploration: f64, load: f64, residency: ResidencyHeat) -> Result<Self, ThermoError> {
        validate(TemperatureComponent::Exploration, exploration)?;
        validate(TemperatureComponent::Load, load)?;
        Ok(Self {
            exploration,
            load,
            residency,
        })
    }

    /// The Boltzmann casting temperature.
    pub fn exploration(&self) -> f64 {
        self.exploration
    }

    /// The workload temperature.
    pub fn load(&self) -> f64 {
        self.load
    }

    /// The residency heat.
    pub fn residency(&self) -> ResidencyHeat {
        self.residency
    }

    /// The numeric temperature of one component.
    pub fn component(&self, component: TemperatureComponent) -> f64 {
        match component {
            TemperatureComponent::Exploration => self.exploration,
            TemperatureComponent::Load => self.load,
            TemperatureComponent::Residency => self.residency.heat_level(),
        }
    }

    /// The product: exploration T x load T x residency heat.
    pub fn effective(&self) -> f64 {
        self.exploration * self.load * self.residency.heat_level()
    }

    /// Set the exploration temperature. Validated before anything changes.
    pub(crate) fn set_exploration(&mut self, value: f64) -> Result<(), ThermoError> {
        validate(TemperatureComponent::Exploration, value)?;
        self.exploration = value;
        Ok(())
    }

    /// Set the load temperature. Validated before anything changes.
    pub(crate) fn set_load(&mut self, value: f64) -> Result<(), ThermoError> {
        validate(TemperatureComponent::Load, value)?;
        self.load = value;
        Ok(())
    }

    /// Set the residency heat.
    pub(crate) fn set_residency(&mut self, residency: ResidencyHeat) {
        self.residency = residency;
    }
}
