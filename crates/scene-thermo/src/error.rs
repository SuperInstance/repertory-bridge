//! Typed errors.
//!
//! The family ships with zero runtime dependencies, so there is no
//! `thiserror` and no `anyhow`. Every refusal is a variant of one enum, and
//! the enum carries the values that caused it.

use std::fmt;

use crate::field::TemperatureComponent;

/// Every way a temperature field can be refused.
#[derive(Debug, Clone, PartialEq)]
pub enum ThermoError {
    /// The scene id was empty.
    EmptySceneId,
    /// A temperature was not a finite number.
    NonFiniteTemperature {
        /// Which of the three temperatures was rejected.
        component: TemperatureComponent,
        /// The rejected value.
        value: f64,
    },
    /// A temperature was negative.
    NegativeTemperature {
        /// Which of the three temperatures was rejected.
        component: TemperatureComponent,
        /// The rejected value.
        value: f64,
    },
}

impl fmt::Display for ThermoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ThermoError::EmptySceneId => write!(f, "scene id must not be empty"),
            ThermoError::NonFiniteTemperature { component, value } => {
                write!(f, "{component} temperature must be finite, got {value}")
            }
            ThermoError::NegativeTemperature { component, value } => {
                write!(
                    f,
                    "{component} temperature must not be negative, got {value}"
                )
            }
        }
    }
}

impl std::error::Error for ThermoError {}
