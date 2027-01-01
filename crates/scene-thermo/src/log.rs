//! The append-only history of a scene's temperature field.

use std::fmt;

use crate::field::{ResidencyHeat, TemperatureComponent};

/// One recorded change to a scene's temperature field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TemperatureEvent {
    /// A numeric temperature changed.
    Scalar {
        /// Monotonic sequence number, starting at 1.
        sequence: u64,
        /// Which temperature changed.
        component: TemperatureComponent,
        /// The value before the change.
        previous: f64,
        /// The value after the change.
        current: f64,
        /// The effective temperature after the change.
        effective_after: f64,
    },
    /// The residency heat changed.
    Residency {
        /// Monotonic sequence number, starting at 1.
        sequence: u64,
        /// The state before the change.
        previous: ResidencyHeat,
        /// The state after the change.
        current: ResidencyHeat,
        /// The effective temperature after the change.
        effective_after: f64,
    },
}

impl TemperatureEvent {
    /// The monotonic sequence number of this event.
    pub fn sequence(&self) -> u64 {
        match self {
            TemperatureEvent::Scalar { sequence, .. }
            | TemperatureEvent::Residency { sequence, .. } => *sequence,
        }
    }

    /// Which of the three temperatures this event touched.
    pub fn component(&self) -> TemperatureComponent {
        match self {
            TemperatureEvent::Scalar { component, .. } => *component,
            TemperatureEvent::Residency { .. } => TemperatureComponent::Residency,
        }
    }

    /// The numeric value before the change.
    pub fn previous_value(&self) -> f64 {
        match self {
            TemperatureEvent::Scalar { previous, .. } => *previous,
            TemperatureEvent::Residency { previous, .. } => previous.heat_level(),
        }
    }

    /// The numeric value after the change.
    pub fn current_value(&self) -> f64 {
        match self {
            TemperatureEvent::Scalar { current, .. } => *current,
            TemperatureEvent::Residency { current, .. } => current.heat_level(),
        }
    }

    /// The residency state before the change, if this event changed residency.
    pub fn previous_residency(&self) -> Option<ResidencyHeat> {
        match self {
            TemperatureEvent::Scalar { .. } => None,
            TemperatureEvent::Residency { previous, .. } => Some(*previous),
        }
    }

    /// The residency state after the change, if this event changed residency.
    pub fn current_residency(&self) -> Option<ResidencyHeat> {
        match self {
            TemperatureEvent::Scalar { .. } => None,
            TemperatureEvent::Residency { current, .. } => Some(*current),
        }
    }

    /// The effective temperature after the change.
    pub fn effective_after(&self) -> f64 {
        match self {
            TemperatureEvent::Scalar {
                effective_after, ..
            }
            | TemperatureEvent::Residency {
                effective_after, ..
            } => *effective_after,
        }
    }
}

impl fmt::Display for TemperatureEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "#{} {} {} -> {} (effective {:.6})",
            self.sequence(),
            self.component(),
            self.previous_value(),
            self.current_value(),
            self.effective_after()
        )
    }
}

/// The append-only log of a scene's temperature history.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TemperatureLog {
    events: Vec<TemperatureEvent>,
}

impl TemperatureLog {
    /// An empty log.
    pub fn new() -> Self {
        Self { events: Vec::new() }
    }

    /// Append one event.
    pub fn push(&mut self, event: TemperatureEvent) {
        self.events.push(event);
    }

    /// Every event, oldest first.
    pub fn events(&self) -> &[TemperatureEvent] {
        &self.events
    }

    /// How many events the log holds.
    pub fn len(&self) -> usize {
        self.events.len()
    }

    /// Whether the log is empty.
    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    /// The most recent event, if any.
    pub fn last(&self) -> Option<&TemperatureEvent> {
        self.events.last()
    }
}
