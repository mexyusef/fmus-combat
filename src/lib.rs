//! # FMUS-Combat Library
//! 
//! FMUS-Combat is a combat simulation library for modeling 
//! military unit interactions and battle outcomes.
//! 
//! This library provides tools for:
//! 
//! - Defining military units, formations, and force structures
//! - Calculating combat effectiveness and outcomes
//! - Modeling damage and attrition
//! - Running simulations of combat scenarios
//! - Analyzing battle results

/// Core types and utilities module
pub mod core {
    pub mod types;
    pub mod errors;
    pub mod config;
    pub mod geo;
    pub mod units;
}

/// Military forces and unit definitions
pub mod forces {
    pub mod unit;
    pub mod formation;
    pub mod command;
    pub mod air;
    pub mod land;
    pub mod naval;
    pub mod special;
    pub mod joint;
}

/// Combat mechanics and simulation
pub mod combat {
    pub mod battle;
    pub mod damage;
    pub mod engagement;
    pub mod mission;
    pub mod resolution;
    pub mod simulation;
    pub mod scenario;
}

/// Terrain and environment modeling
pub mod terrain {
    pub mod geography;
    pub mod weather;
    pub mod effects;
    pub mod urban;
    pub mod visibility;
}

/// Analysis and reporting
pub mod analysis {
    // To be implemented later
}

/// Re-export commonly used items
pub use crate::core::types::{UnitId, FormationId, Side, Domain};
pub use crate::forces::unit::Unit;
pub use crate::forces::formation::Formation;
pub use crate::combat::battle::Battle;
pub use crate::combat::mission::Mission;
pub use crate::combat::simulation::CombatSimulation;
pub use crate::combat::scenario::Scenario;

/// Prelude module containing the most commonly used imports
pub mod prelude {
    pub use crate::core::types::*;
    pub use crate::core::errors::{CombatError, CombatResult};
    pub use crate::core::config::CombatConfig;
    pub use crate::core::geo::{Position, GeoArea};
    pub use crate::forces::unit::Unit;
    pub use crate::forces::formation::Formation;
    pub use crate::combat::battle::{Battle, BattleOutcome, BattleStatus};
    pub use crate::combat::mission::Mission;
    pub use crate::core::types::{MissionType, Objective};
    pub use crate::combat::scenario::{Scenario, ScenarioBuilder};
    pub use crate::combat::simulation::{CombatSimulation, SimulationType};
}

/// Create a version string for the library
pub fn version() -> &'static str {
    "0.1.0"
}

/// Information about the library
pub fn about() -> &'static str {
    "FMUS-Combat: Military Unit Simulation Library v0.1.0\n\
    A comprehensive combat simulation framework for modeling military unit interactions"
}

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
