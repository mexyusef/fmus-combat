//! Combat module for the FMUS-Combat library.
//!
//! This module defines the combat-related types and functionality.

// Export submodules
pub mod engagement;
pub mod damage;
pub mod battle;
pub mod mission;
pub mod resolution;
pub mod simulation;

// Re-export key types
pub use self::engagement::Engagement;
pub use self::damage::{DamageModel, DamageType, DamageResult};
pub use self::battle::Battle;
pub use self::mission::Mission;
pub use self::resolution::CombatResolution;
pub use self::simulation::CombatSimulation; 