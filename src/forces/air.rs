//! Air force units and capabilities for the FMUS-Combat library.
//!
//! This module defines air force specific units, aircraft types, and air power capabilities.

use crate::core::types::*;
use crate::forces::unit::Unit;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Air force specific unit types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum AirUnitType {
    /// Fighter aircraft
    Fighter,
    /// Attack aircraft
    Attack,
    /// Bomber aircraft
    Bomber,
    /// Transport aircraft
    Transport,
    /// Reconnaissance aircraft
    Reconnaissance,
    /// Electronic warfare aircraft
    ElectronicWarfare,
    /// Tanker aircraft
    Tanker,
    /// Helicopter units
    Helicopter,
    /// Unmanned aerial vehicles
    UAV,
    /// Air defense units
    AirDefense,
    /// Ground support units
    GroundSupport,
}

/// Aircraft performance characteristics
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AircraftPerformance {
    /// Maximum speed in Mach
    pub max_speed: f32,
    /// Service ceiling in feet
    pub service_ceiling: f32,
    /// Combat radius in nautical miles
    pub combat_radius: f32,
    /// Maximum payload in pounds
    pub max_payload: f32,
    /// Fuel capacity in pounds
    pub fuel_capacity: f32,
    /// Maneuverability rating (1-10)
    pub maneuverability: u8,
    /// Stealth rating (1-10)
    pub stealth: u8,
}

/// Air-to-air capabilities
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AirToAirCapability {
    /// Beyond visual range capability
    pub bvr_capability: bool,
    /// Within visual range capability
    pub wvr_capability: bool,
    /// Maximum engagement range in nautical miles
    pub max_engagement_range: f32,
    /// Number of simultaneous targets
    pub simultaneous_targets: u8,
    /// Radar cross section in square meters
    pub radar_cross_section: f32,
}

/// Air-to-ground capabilities
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AirToGroundCapability {
    /// Precision strike capability
    pub precision_strike: bool,
    /// Close air support capability
    pub close_air_support: bool,
    /// Strategic bombing capability
    pub strategic_bombing: bool,
    /// Maximum bomb load in pounds
    pub max_bomb_load: f32,
    /// Targeting system accuracy
    pub targeting_accuracy: f32,
}

/// Air unit with specialized capabilities
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AirUnit {
    /// Base unit information
    pub base_unit: Unit,
    /// Air unit type
    pub air_unit_type: AirUnitType,
    /// Aircraft performance
    pub performance: AircraftPerformance,
    /// Air-to-air capabilities
    pub air_to_air: Option<AirToAirCapability>,
    /// Air-to-ground capabilities
    pub air_to_ground: Option<AirToGroundCapability>,
    /// Current fuel level (0.0 to 1.0)
    pub fuel_level: f32,
    /// Current ammunition load
    pub ammunition: HashMap<String, u32>,
    /// Maintenance status
    pub maintenance_status: MaintenanceStatus,
}

/// Maintenance status of aircraft
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MaintenanceStatus {
    /// Fully operational
    Operational,
    /// Minor maintenance required
    MinorMaintenance,
    /// Major maintenance required
    MajorMaintenance,
    /// Out of service
    OutOfService,
}

impl AirUnit {
    /// Create a new air unit
    pub fn new(base_unit: Unit, air_unit_type: AirUnitType, performance: AircraftPerformance) -> Self {
        Self {
            base_unit,
            air_unit_type,
            performance,
            air_to_air: None,
            air_to_ground: None,
            fuel_level: 1.0,
            ammunition: HashMap::new(),
            maintenance_status: MaintenanceStatus::Operational,
        }
    }

    /// Add air-to-air capability
    pub fn with_air_to_air(mut self, capability: AirToAirCapability) -> Self {
        self.air_to_air = Some(capability);
        self
    }

    /// Add air-to-ground capability
    pub fn with_air_to_ground(mut self, capability: AirToGroundCapability) -> Self {
        self.air_to_ground = Some(capability);
        self
    }

    /// Set fuel level
    pub fn with_fuel_level(mut self, fuel_level: f32) -> Self {
        self.fuel_level = fuel_level.clamp(0.0, 1.0);
        self
    }

    /// Add ammunition
    pub fn with_ammunition(mut self, ammo_type: String, quantity: u32) -> Self {
        self.ammunition.insert(ammo_type, quantity);
        self
    }

    /// Calculate combat effectiveness for air-to-air
    pub fn air_to_air_effectiveness(&self) -> f32 {
        let base_effectiveness = self.base_unit.combat_effectiveness();
        
        let air_to_air_factor = if let Some(aa) = &self.air_to_air {
            let mut factor = 1.0;
            
            // BVR capability bonus
            if aa.bvr_capability {
                factor += 0.3;
            }
            
            // WVR capability bonus
            if aa.wvr_capability {
                factor += 0.2;
            }
            
            // Range factor
            factor += (aa.max_engagement_range / 100.0).min(0.5);
            
            // Stealth factor
            factor += (10 - self.performance.stealth) as f32 * 0.05;
            
            factor
        } else {
            0.1 // Very low effectiveness without air-to-air capability
        };
        
        let fuel_factor = if self.fuel_level < 0.2 { 0.5 } else { 1.0 };
        let maintenance_factor = match self.maintenance_status {
            MaintenanceStatus::Operational => 1.0,
            MaintenanceStatus::MinorMaintenance => 0.8,
            MaintenanceStatus::MajorMaintenance => 0.4,
            MaintenanceStatus::OutOfService => 0.0,
        };
        
        base_effectiveness * air_to_air_factor * fuel_factor * maintenance_factor
    }

    /// Calculate combat effectiveness for air-to-ground
    pub fn air_to_ground_effectiveness(&self) -> f32 {
        let base_effectiveness = self.base_unit.combat_effectiveness();
        
        let air_to_ground_factor = if let Some(ag) = &self.air_to_ground {
            let mut factor = 1.0;
            
            // Precision strike bonus
            if ag.precision_strike {
                factor += 0.4;
            }
            
            // CAS capability bonus
            if ag.close_air_support {
                factor += 0.3;
            }
            
            // Strategic bombing bonus
            if ag.strategic_bombing {
                factor += 0.2;
            }
            
            // Payload factor
            factor += (ag.max_bomb_load / 10000.0).min(0.5);
            
            // Accuracy factor
            factor += ag.targeting_accuracy * 0.3;
            
            factor
        } else {
            0.1 // Very low effectiveness without air-to-ground capability
        };
        
        let fuel_factor = if self.fuel_level < 0.2 { 0.5 } else { 1.0 };
        let maintenance_factor = match self.maintenance_status {
            MaintenanceStatus::Operational => 1.0,
            MaintenanceStatus::MinorMaintenance => 0.8,
            MaintenanceStatus::MajorMaintenance => 0.4,
            MaintenanceStatus::OutOfService => 0.0,
        };
        
        base_effectiveness * air_to_ground_factor * fuel_factor * maintenance_factor
    }

    /// Check if unit can perform air-to-air missions
    pub fn can_perform_air_to_air(&self) -> bool {
        self.air_to_air.is_some() && 
        self.fuel_level > 0.1 && 
        self.maintenance_status != MaintenanceStatus::OutOfService
    }

    /// Check if unit can perform air-to-ground missions
    pub fn can_perform_air_to_ground(&self) -> bool {
        self.air_to_ground.is_some() &&
        self.fuel_level > 0.1 &&
        self.maintenance_status != MaintenanceStatus::OutOfService
    }
}

/// Factory functions for creating common air units
pub mod factories {
    use super::*;
    use crate::forces::unit::Unit;
    use crate::core::types::{UnitType, TrainingLevel};
    use crate::core::units::UnitSize;

    /// Create an F-35 Lightning II fighter
    pub fn f35_lightning() -> AirUnit {
        let base_unit = Unit::new("F-35A Lightning II", UnitType::Aircraft, UnitSize::Individual)
            .with_training(TrainingLevel::Veteran);

        let performance = AircraftPerformance {
            max_speed: 1.6, // Mach 1.6
            service_ceiling: 50000.0,
            combat_radius: 669.0,
            max_payload: 18000.0,
            fuel_capacity: 18500.0,
            maneuverability: 7,
            stealth: 9,
        };

        let air_to_air = AirToAirCapability {
            bvr_capability: true,
            wvr_capability: true,
            max_engagement_range: 100.0,
            simultaneous_targets: 4,
            radar_cross_section: 0.005,
        };

        let air_to_ground = AirToGroundCapability {
            precision_strike: true,
            close_air_support: true,
            strategic_bombing: false,
            max_bomb_load: 18000.0,
            targeting_accuracy: 0.95,
        };

        AirUnit::new(base_unit, AirUnitType::Fighter, performance)
            .with_air_to_air(air_to_air)
            .with_air_to_ground(air_to_ground)
            .with_ammunition("AIM-120".to_string(), 4)
            .with_ammunition("AIM-9".to_string(), 2)
    }

    /// Create an A-10 Thunderbolt II attack aircraft
    pub fn a10_thunderbolt() -> AirUnit {
        let base_unit = Unit::new("A-10C Thunderbolt II", UnitType::Aircraft, UnitSize::Individual)
            .with_training(TrainingLevel::Veteran);

        let performance = AircraftPerformance {
            max_speed: 0.56, // Mach 0.56
            service_ceiling: 45000.0,
            combat_radius: 250.0,
            max_payload: 16000.0,
            fuel_capacity: 11000.0,
            maneuverability: 5,
            stealth: 2,
        };

        let air_to_ground = AirToGroundCapability {
            precision_strike: true,
            close_air_support: true,
            strategic_bombing: false,
            max_bomb_load: 16000.0,
            targeting_accuracy: 0.9,
        };

        AirUnit::new(base_unit, AirUnitType::Attack, performance)
            .with_air_to_ground(air_to_ground)
            .with_ammunition("AGM-65".to_string(), 6)
            .with_ammunition("30mm".to_string(), 1150)
    }

    /// Create an Apache attack helicopter
    pub fn ah64_apache() -> AirUnit {
        let base_unit = Unit::new("AH-64D Apache", UnitType::Aircraft, UnitSize::Individual)
            .with_training(TrainingLevel::Veteran);

        let performance = AircraftPerformance {
            max_speed: 0.24, // Mach 0.24
            service_ceiling: 21000.0,
            combat_radius: 150.0,
            max_payload: 3000.0,
            fuel_capacity: 2500.0,
            maneuverability: 8,
            stealth: 3,
        };

        let air_to_ground = AirToGroundCapability {
            precision_strike: true,
            close_air_support: true,
            strategic_bombing: false,
            max_bomb_load: 3000.0,
            targeting_accuracy: 0.92,
        };

        AirUnit::new(base_unit, AirUnitType::Helicopter, performance)
            .with_air_to_ground(air_to_ground)
            .with_ammunition("Hellfire".to_string(), 16)
            .with_ammunition("30mm".to_string(), 1200)
    }
}
