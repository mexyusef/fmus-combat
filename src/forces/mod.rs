//! Force structure and composition for the FMUS-Combat library.
//!
//! This module defines the unit, formation, and command structure types.

pub mod unit;
pub mod formation;
pub mod command;
pub mod air;
pub mod land;
pub mod naval;
pub mod special;
pub mod joint;

// Re-export key components
pub use self::unit::Unit;
pub use self::formation::Formation;
pub use self::command::CommandStructure;
pub use self::air::{AirUnit, AirUnitType, AircraftPerformance};
pub use self::land::{LandUnit, LandUnitType, VehicleCharacteristics};
pub use self::naval::{NavalUnit, NavalUnitType, ShipCharacteristics};
pub use self::special::{SpecialUnit, SpecialUnitType, SpecialCapabilities};
pub use self::joint::{JointForce, JointOperation, JointOperationType};