//! A scene's temperature field together with its history.

use crate::error::ThermoError;
use crate::field::{ResidencyHeat, TemperatureComponent, TemperatureField};
use crate::log::{TemperatureEvent, TemperatureLog};

/// A scene's temperature field and the append-only log of every change.
///
/// This is the only place the three temperatures can be written, and every
/// write produces exactly one log entry. A rejected write produces none and
/// leaves the field untouched.
#[derive(Debug, Clone, PartialEq)]
pub struct SceneThermo {
    scene_id: String,
    field: TemperatureField,
    log: TemperatureLog,
    next_sequence: u64,
}

impl SceneThermo {
    /// Open a scene with its three temperatures.
    pub fn new(
        scene_id: impl Into<String>,
        exploration: f64,
        load: f64,
        residency: ResidencyHeat,
    ) -> Result<Self, ThermoError> {
        let scene_id = scene_id.into();
        if scene_id.trim().is_empty() {
            return Err(ThermoError::EmptySceneId);
        }
        let field = TemperatureField::new(exploration, load, residency)?;
        Ok(Self {
            scene_id,
            field,
            log: TemperatureLog::new(),
            next_sequence: 1,
        })
    }

    /// The scene id - the tape commit hash, in the guide's terms.
    pub fn scene_id(&self) -> &str {
        &self.scene_id
    }

    /// The current field.
    pub fn field(&self) -> &TemperatureField {
        &self.field
    }

    /// The append-only log.
    pub fn log(&self) -> &TemperatureLog {
        &self.log
    }

    /// Every logged event, oldest first.
    pub fn events(&self) -> &[TemperatureEvent] {
        self.log.events()
    }

    /// The effective temperature: exploration T x load T x residency heat.
    pub fn effective(&self) -> f64 {
        self.field.effective()
    }

    /// Set the exploration temperature. The other two are untouched.
    pub fn set_exploration(&mut self, value: f64) -> Result<TemperatureEvent, ThermoError> {
        let previous = self.field.exploration();
        self.field.set_exploration(value)?;
        let event = TemperatureEvent::Scalar {
            sequence: self.take_sequence(),
            component: TemperatureComponent::Exploration,
            previous,
            current: value,
            effective_after: self.field.effective(),
        };
        self.log.push(event);
        Ok(event)
    }

    /// Set the load temperature. The other two are untouched.
    pub fn set_load(&mut self, value: f64) -> Result<TemperatureEvent, ThermoError> {
        let previous = self.field.load();
        self.field.set_load(value)?;
        let event = TemperatureEvent::Scalar {
            sequence: self.take_sequence(),
            component: TemperatureComponent::Load,
            previous,
            current: value,
            effective_after: self.field.effective(),
        };
        self.log.push(event);
        Ok(event)
    }

    /// Set the residency heat. The other two are untouched.
    pub fn set_residency(&mut self, residency: ResidencyHeat) -> TemperatureEvent {
        let previous = self.field.residency();
        self.field.set_residency(residency);
        let event = TemperatureEvent::Residency {
            sequence: self.take_sequence(),
            previous,
            current: residency,
            effective_after: self.field.effective(),
        };
        self.log.push(event);
        event
    }

    fn take_sequence(&mut self) -> u64 {
        let sequence = self.next_sequence;
        self.next_sequence += 1;
        sequence
    }
}
