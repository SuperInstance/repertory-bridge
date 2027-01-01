//! `scene-thermo` - the L2 constitutive bridge's temperature field.
//!
//! The architecture guide puts the constitutive bridge at L2 and calls it
//! "the one missing build": a layer that declares shared units so that the
//! rest of the fleet stops being metaphors for each other. The first unit it
//! names is
//!
//! ```text
//! T_field = exploration T x load T x residency heat
//! ````
//!
//! and the acceptance test it attaches to that unit is
//!
//! > (a) a scene's three temperatures are independently settable and logged
//!
//! This crate is that unit, and nothing else.
//!
//! # What this crate guarantees
//!
//! * The three temperatures are **independent**. Setting the exploration
//!   temperature cannot change the load temperature or the residency heat,
//!   and the same holds for the other two. The field's members are private
//!   for exactly this reason: the guide's sketch makes them public, but a
//!   public member can be written without a log entry.
//! * Every accepted change is **logged**, exactly once, in order, with the
//!   effective temperature after the change.
//! * Every refused change is **not** logged and changes nothing. A negative
//!   or non-finite temperature is an error, not a silent coercion.
//!
//! # What this crate is NOT
//!
//! * It is not the wardrobe. It does not load, evict, or schedule LoRA
//!   adapters; it carries the residency heat that the wardrobe would use.
//! * It is not the caster. It carries the exploration temperature that a
//!   Boltzmann caster would use; it does not cast.
//! * It is not a measurement. No value here was measured on the Thor. The
//!   residency heat levels (1.0 / 0.5 / 0.25) are a documented choice, not
//!   a reading.
//!
//! # Example
//!
//! ```
//! use scene_thermo::{ResidencyHeat, SceneThermo};
//!
//! let mut scene = SceneThermo::new("tape-commit-abc123", 0.8, 0.5, ResidencyHeat::Warm)?;
//! assert_eq!(scene.effective(), 0.8 * 0.5 * 1.0);
//!
//! let event = scene.set_exploration(0.25)?;
//! assert_eq!(event.sequence(), 1);
//! assert_eq!(scene.field().load(), 0.5);       // untouched
//! assert_eq!(scene.field().residency(), ResidencyHeat::Warm); // untouched
//! assert_eq!(scene.events().len(), 1);
//! # Ok::<(), scene_thermo::ThermoError>(())
//! ````

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod error;
pub mod field;
pub mod log;
pub mod scene;

pub use error::ThermoError;
pub use field::{ResidencyHeat, TemperatureComponent, TemperatureField};
pub use log::{TemperatureEvent, TemperatureLog};
pub use scene::SceneThermo;
