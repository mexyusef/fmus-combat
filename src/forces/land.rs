//! Land force units and capabilities for the FMUS-Combat library.
//!
//! This module defines land force specific units, vehicle types, and ground combat capabilities.

use crate::core::types::*;
use crate::forces::unit::Unit;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Land force specific unit types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum LandUnitType {
    /// Infantry units
    Infantry,
    /// Mechanized infantry
    MechanizedInfantry,
    /// Armored units
    Armor,
    /// Artillery units
    Artillery,
    /// Air defense units
    AirDefense,
    /// Engineer units
    Engineer,
    /// Reconnaissance units
    Reconnaissance,
    /// Logistics units
    Logistics,
    /// Command and control units
    Command,
    /// Special forces
    SpecialForces,
}

/// Vehicle characteristics for land units
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VehicleCharacteristics {
    /// Maximum speed in km/h
    pub max_speed: f32,
    /// Armor protection level (1-10)
    pub armor_protection: u8,
    /// Main gun caliber in mm
    pub main_gun_caliber: Option<f32>,
    /// Secondary weapons
    pub secondary_weapons: Vec<String>,
    /// Fuel capacity in liters
    pub fuel_capacity: f32,
    /// Operational range in km
    pub operational_range: f32,
    /// Crew size
    pub crew_size: u8,
    /// Passenger capacity
    pub passenger_capacity: u8,
}

/// Anti-tank capabilities
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AntiTankCapability {
    /// Maximum penetration in mm RHA
    pub max_penetration: f32,
    /// Effective range in meters
    pub effective_range: f32,
    /// Guided missile capability
    pub guided_missile: bool,
    /// Fire and forget capability
    pub fire_and_forget: bool,
}

/// Anti-air capabilities
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AntiAirCapability {
    /// Maximum engagement altitude in meters
    pub max_altitude: f32,
    /// Maximum engagement range in meters
    pub max_range: f32,
    /// Radar guided capability
    pub radar_guided: bool,
    /// Infrared guided capability
    pub infrared_guided: bool,
    /// Simultaneous target engagement
    pub simultaneous_targets: u8,
}

/// Land unit with specialized capabilities
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LandUnit {
    /// Base unit information
    pub base_unit: Unit,
    /// Land unit type
    pub land_unit_type: LandUnitType,
    /// Vehicle characteristics (if applicable)
    pub vehicle: Option<VehicleCharacteristics>,
    /// Anti-tank capabilities
    pub anti_tank: Option<AntiTankCapability>,
    /// Anti-air capabilities
    pub anti_air: Option<AntiAirCapability>,
    /// Current fuel level (0.0 to 1.0)
    pub fuel_level: f32,
    /// Current ammunition load
    pub ammunition: HashMap<String, u32>,
    /// Entrenchment level
    pub entrenchment: EntrenchmentLevel,
    /// Camouflage effectiveness
    pub camouflage: f32,
}

/// Level of entrenchment for defensive positions
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EntrenchmentLevel {
    /// No entrenchment
    None,
    /// Hasty defensive positions
    Hasty,
    /// Prepared defensive positions
    Prepared,
    /// Fortified positions
    Fortified,
    /// Heavily fortified bunkers
    Bunker,
}

impl LandUnit {
    /// Create a new land unit
    pub fn new(base_unit: Unit, land_unit_type: LandUnitType) -> Self {
        Self {
            base_unit,
            land_unit_type,
            vehicle: None,
            anti_tank: None,
            anti_air: None,
            fuel_level: 1.0,
            ammunition: HashMap::new(),
            entrenchment: EntrenchmentLevel::None,
            camouflage: 0.0,
        }
    }

    /// Add vehicle characteristics
    pub fn with_vehicle(mut self, vehicle: VehicleCharacteristics) -> Self {
        self.vehicle = Some(vehicle);
        self
    }

    /// Add anti-tank capability
    pub fn with_anti_tank(mut self, capability: AntiTankCapability) -> Self {
        self.anti_tank = Some(capability);
        self
    }

    /// Add anti-air capability
    pub fn with_anti_air(mut self, capability: AntiAirCapability) -> Self {
        self.anti_air = Some(capability);
        self
    }

    /// Set entrenchment level
    pub fn with_entrenchment(mut self, level: EntrenchmentLevel) -> Self {
        self.entrenchment = level;
        self
    }

    /// Set camouflage effectiveness
    pub fn with_camouflage(mut self, camouflage: f32) -> Self {
        self.camouflage = camouflage.clamp(0.0, 1.0);
        self
    }

    /// Calculate combat effectiveness against armor
    pub fn anti_armor_effectiveness(&self) -> f32 {
        let base_effectiveness = self.base_unit.combat_effectiveness();
        
        let anti_tank_factor = if let Some(at) = &self.anti_tank {
            let mut factor = 1.0;
            
            // Penetration factor
            factor += (at.max_penetration / 500.0).min(1.0);
            
            // Range factor
            factor += (at.effective_range / 3000.0).min(0.5);
            
            // Guided missile bonus
            if at.guided_missile {
                factor += 0.3;
            }
            
            // Fire and forget bonus
            if at.fire_and_forget {
                factor += 0.2;
            }
            
            factor
        } else {
            0.2 // Basic anti-tank capability
        };
        
        let entrenchment_factor = match self.entrenchment {
            EntrenchmentLevel::None => 1.0,
            EntrenchmentLevel::Hasty => 1.1,
            EntrenchmentLevel::Prepared => 1.2,
            EntrenchmentLevel::Fortified => 1.4,
            EntrenchmentLevel::Bunker => 1.6,
        };
        
        base_effectiveness * anti_tank_factor * entrenchment_factor
    }

    /// Calculate combat effectiveness against air targets
    pub fn anti_air_effectiveness(&self) -> f32 {
        let base_effectiveness = self.base_unit.combat_effectiveness();
        
        let anti_air_factor = if let Some(aa) = &self.anti_air {
            let mut factor = 1.0;
            
            // Altitude factor
            factor += (aa.max_altitude / 10000.0).min(0.5);
            
            // Range factor
            factor += (aa.max_range / 20000.0).min(0.5);
            
            // Guidance bonuses
            if aa.radar_guided {
                factor += 0.3;
            }
            if aa.infrared_guided {
                factor += 0.2;
            }
            
            // Multi-target bonus
            factor += (aa.simultaneous_targets as f32 * 0.1).min(0.5);
            
            factor
        } else {
            0.1 // Very limited anti-air capability
        };
        
        let entrenchment_factor = match self.entrenchment {
            EntrenchmentLevel::None => 1.0,
            EntrenchmentLevel::Hasty => 1.1,
            EntrenchmentLevel::Prepared => 1.2,
            EntrenchmentLevel::Fortified => 1.4,
            EntrenchmentLevel::Bunker => 1.6,
        };
        
        base_effectiveness * anti_air_factor * entrenchment_factor
    }

    /// Calculate defensive effectiveness
    pub fn defensive_effectiveness(&self) -> f32 {
        let base_effectiveness = self.base_unit.combat_effectiveness();
        
        let armor_factor = if let Some(vehicle) = &self.vehicle {
            1.0 + (vehicle.armor_protection as f32 * 0.1)
        } else {
            1.0
        };
        
        let entrenchment_factor = match self.entrenchment {
            EntrenchmentLevel::None => 1.0,
            EntrenchmentLevel::Hasty => 1.3,
            EntrenchmentLevel::Prepared => 1.6,
            EntrenchmentLevel::Fortified => 2.0,
            EntrenchmentLevel::Bunker => 2.5,
        };
        
        let camouflage_factor = 1.0 + self.camouflage * 0.3;
        
        base_effectiveness * armor_factor * entrenchment_factor * camouflage_factor
    }

    /// Calculate mobility factor
    pub fn mobility(&self) -> f32 {
        if let Some(vehicle) = &self.vehicle {
            let speed_factor = (vehicle.max_speed / 60.0).min(2.0);
            let fuel_factor = if self.fuel_level < 0.2 { 0.3 } else { 1.0 };
            speed_factor * fuel_factor
        } else {
            // Infantry mobility
            match self.land_unit_type {
                LandUnitType::Infantry => 0.5,
                LandUnitType::SpecialForces => 0.7,
                _ => 0.3,
            }
        }
    }

    /// Check if unit is mechanized
    pub fn is_mechanized(&self) -> bool {
        self.vehicle.is_some()
    }

    /// Check if unit can engage armor effectively
    pub fn can_engage_armor(&self) -> bool {
        self.anti_tank.is_some()
    }

    /// Check if unit can engage air targets
    pub fn can_engage_air(&self) -> bool {
        self.anti_air.is_some()
    }
}

/// Factory functions for creating common land units
pub mod factories {
    use super::*;
    use crate::forces::unit::Unit;
    use crate::core::types::{UnitType, TrainingLevel};
    use crate::core::units::UnitSize;

    /// Create an M1A2 Abrams main battle tank
    pub fn m1a2_abrams() -> LandUnit {
        let base_unit = Unit::new("M1A2 Abrams", UnitType::Armor, UnitSize::Individual)
            .with_training(TrainingLevel::Veteran);

        let vehicle = VehicleCharacteristics {
            max_speed: 67.0,
            armor_protection: 9,
            main_gun_caliber: Some(120.0),
            secondary_weapons: vec!["M240".to_string(), "M2HB".to_string()],
            fuel_capacity: 1900.0,
            operational_range: 426.0,
            crew_size: 4,
            passenger_capacity: 0,
        };

        let anti_tank = AntiTankCapability {
            max_penetration: 700.0,
            effective_range: 4000.0,
            guided_missile: false,
            fire_and_forget: false,
        };

        LandUnit::new(base_unit, LandUnitType::Armor)
            .with_vehicle(vehicle)
            .with_anti_tank(anti_tank)
    }

    /// Create a Bradley fighting vehicle
    pub fn m2_bradley() -> LandUnit {
        let base_unit = Unit::new("M2A3 Bradley", UnitType::MechanizedInfantry, UnitSize::Squad)
            .with_training(TrainingLevel::Regular);

        let vehicle = VehicleCharacteristics {
            max_speed: 66.0,
            armor_protection: 6,
            main_gun_caliber: Some(25.0),
            secondary_weapons: vec!["M240C".to_string()],
            fuel_capacity: 662.0,
            operational_range: 483.0,
            crew_size: 3,
            passenger_capacity: 6,
        };

        let anti_tank = AntiTankCapability {
            max_penetration: 430.0,
            effective_range: 4750.0,
            guided_missile: true,
            fire_and_forget: true,
        };

        LandUnit::new(base_unit, LandUnitType::MechanizedInfantry)
            .with_vehicle(vehicle)
            .with_anti_tank(anti_tank)
    }

    /// Create a Patriot air defense system
    pub fn patriot_sam() -> LandUnit {
        let base_unit = Unit::new("MIM-104 Patriot", UnitType::AirDefense, UnitSize::Section)
            .with_training(TrainingLevel::Veteran);

        let anti_air = AntiAirCapability {
            max_altitude: 24000.0,
            max_range: 160000.0,
            radar_guided: true,
            infrared_guided: false,
            simultaneous_targets: 8,
        };

        LandUnit::new(base_unit, LandUnitType::AirDefense)
            .with_anti_air(anti_air)
            .with_entrenchment(EntrenchmentLevel::Prepared)
    }

    /// Create an infantry squad
    pub fn infantry_squad() -> LandUnit {
        let base_unit = Unit::new("Infantry Squad", UnitType::Infantry, UnitSize::Squad)
            .with_training(TrainingLevel::Regular);

        let anti_tank = AntiTankCapability {
            max_penetration: 300.0,
            effective_range: 2000.0,
            guided_missile: true,
            fire_and_forget: false,
        };

        LandUnit::new(base_unit, LandUnitType::Infantry)
            .with_anti_tank(anti_tank)
    }
}
