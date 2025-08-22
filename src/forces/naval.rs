//! Naval force units and capabilities for the FMUS-Combat library.
//!
//! This module defines naval force specific units, ship types, and maritime combat capabilities.

use crate::core::types::*;
use crate::forces::unit::Unit;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Naval force specific unit types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum NavalUnitType {
    /// Aircraft carrier
    Carrier,
    /// Destroyer
    Destroyer,
    /// Cruiser
    Cruiser,
    /// Frigate
    Frigate,
    /// Submarine
    Submarine,
    /// Amphibious assault ship
    Amphibious,
    /// Support vessel
    Support,
    /// Fast attack craft
    FastAttack,
    /// Mine warfare vessel
    MineWarfare,
    /// Patrol vessel
    Patrol,
}

/// Ship characteristics
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShipCharacteristics {
    /// Displacement in tons
    pub displacement: f32,
    /// Maximum speed in knots
    pub max_speed: f32,
    /// Operational range in nautical miles
    pub operational_range: f32,
    /// Crew size
    pub crew_size: u32,
    /// Armor protection level (1-10)
    pub armor_protection: u8,
    /// Stealth rating (1-10)
    pub stealth_rating: u8,
    /// Electronic warfare capability
    pub electronic_warfare: bool,
}

/// Anti-ship capabilities
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AntiShipCapability {
    /// Maximum engagement range in nautical miles
    pub max_range: f32,
    /// Missile guidance type
    pub guidance_type: GuidanceType,
    /// Warhead weight in kg
    pub warhead_weight: f32,
    /// Number of missiles
    pub missile_count: u32,
    /// Supersonic capability
    pub supersonic: bool,
}

/// Anti-air capabilities for naval units
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NavalAntiAirCapability {
    /// Maximum engagement altitude in meters
    pub max_altitude: f32,
    /// Maximum engagement range in nautical miles
    pub max_range: f32,
    /// Area defense capability
    pub area_defense: bool,
    /// Point defense capability
    pub point_defense: bool,
    /// Simultaneous target engagement
    pub simultaneous_targets: u8,
    /// Radar system effectiveness
    pub radar_effectiveness: f32,
}

/// Anti-submarine capabilities
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AntiSubmarineCapability {
    /// Sonar detection range in nautical miles
    pub sonar_range: f32,
    /// Torpedo capability
    pub torpedo_capability: bool,
    /// Depth charge capability
    pub depth_charge_capability: bool,
    /// Helicopter ASW capability
    pub helicopter_asw: bool,
    /// Towed array sonar
    pub towed_array: bool,
}

/// Guidance types for missiles
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum GuidanceType {
    /// Radar guided
    Radar,
    /// Infrared guided
    Infrared,
    /// GPS guided
    GPS,
    /// Inertial guidance
    Inertial,
    /// Terminal guidance
    Terminal,
}

/// Naval unit with specialized capabilities
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NavalUnit {
    /// Base unit information
    pub base_unit: Unit,
    /// Naval unit type
    pub naval_unit_type: NavalUnitType,
    /// Ship characteristics
    pub ship: ShipCharacteristics,
    /// Anti-ship capabilities
    pub anti_ship: Option<AntiShipCapability>,
    /// Anti-air capabilities
    pub anti_air: Option<NavalAntiAirCapability>,
    /// Anti-submarine capabilities
    pub anti_submarine: Option<AntiSubmarineCapability>,
    /// Current fuel level (0.0 to 1.0)
    pub fuel_level: f32,
    /// Current ammunition load
    pub ammunition: HashMap<String, u32>,
    /// Damage control status
    pub damage_control: DamageControlStatus,
    /// Current sea state effect
    pub sea_state_effect: f32,
}

/// Damage control status
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DamageControlStatus {
    /// Fully operational
    Operational,
    /// Minor damage
    MinorDamage,
    /// Major damage
    MajorDamage,
    /// Critical damage
    CriticalDamage,
    /// Sinking
    Sinking,
}

impl NavalUnit {
    /// Create a new naval unit
    pub fn new(base_unit: Unit, naval_unit_type: NavalUnitType, ship: ShipCharacteristics) -> Self {
        Self {
            base_unit,
            naval_unit_type,
            ship,
            anti_ship: None,
            anti_air: None,
            anti_submarine: None,
            fuel_level: 1.0,
            ammunition: HashMap::new(),
            damage_control: DamageControlStatus::Operational,
            sea_state_effect: 1.0,
        }
    }

    /// Add anti-ship capability
    pub fn with_anti_ship(mut self, capability: AntiShipCapability) -> Self {
        self.anti_ship = Some(capability);
        self
    }

    /// Add anti-air capability
    pub fn with_anti_air(mut self, capability: NavalAntiAirCapability) -> Self {
        self.anti_air = Some(capability);
        self
    }

    /// Add anti-submarine capability
    pub fn with_anti_submarine(mut self, capability: AntiSubmarineCapability) -> Self {
        self.anti_submarine = Some(capability);
        self
    }

    /// Set damage control status
    pub fn with_damage_control(mut self, status: DamageControlStatus) -> Self {
        self.damage_control = status;
        self
    }

    /// Calculate anti-ship effectiveness
    pub fn anti_ship_effectiveness(&self) -> f32 {
        let base_effectiveness = self.base_unit.combat_effectiveness();
        
        let anti_ship_factor = if let Some(as_cap) = &self.anti_ship {
            let mut factor = 1.0;
            
            // Range factor
            factor += (as_cap.max_range / 200.0).min(1.0);
            
            // Warhead factor
            factor += (as_cap.warhead_weight / 500.0).min(0.8);
            
            // Missile count factor
            factor += (as_cap.missile_count as f32 * 0.1).min(1.0);
            
            // Supersonic bonus
            if as_cap.supersonic {
                factor += 0.3;
            }
            
            factor
        } else {
            0.2 // Basic gun capability
        };
        
        let damage_factor = match self.damage_control {
            DamageControlStatus::Operational => 1.0,
            DamageControlStatus::MinorDamage => 0.8,
            DamageControlStatus::MajorDamage => 0.5,
            DamageControlStatus::CriticalDamage => 0.2,
            DamageControlStatus::Sinking => 0.0,
        };
        
        base_effectiveness * anti_ship_factor * damage_factor * self.sea_state_effect
    }

    /// Calculate anti-air effectiveness
    pub fn anti_air_effectiveness(&self) -> f32 {
        let base_effectiveness = self.base_unit.combat_effectiveness();
        
        let anti_air_factor = if let Some(aa) = &self.anti_air {
            let mut factor = 1.0;
            
            // Range and altitude factors
            factor += (aa.max_range / 100.0).min(0.5);
            factor += (aa.max_altitude / 20000.0).min(0.5);
            
            // Area defense bonus
            if aa.area_defense {
                factor += 0.4;
            }
            
            // Point defense bonus
            if aa.point_defense {
                factor += 0.2;
            }
            
            // Multi-target bonus
            factor += (aa.simultaneous_targets as f32 * 0.1).min(0.8);
            
            // Radar effectiveness
            factor += aa.radar_effectiveness * 0.3;
            
            factor
        } else {
            0.1 // Very limited anti-air capability
        };
        
        let damage_factor = match self.damage_control {
            DamageControlStatus::Operational => 1.0,
            DamageControlStatus::MinorDamage => 0.8,
            DamageControlStatus::MajorDamage => 0.5,
            DamageControlStatus::CriticalDamage => 0.2,
            DamageControlStatus::Sinking => 0.0,
        };
        
        base_effectiveness * anti_air_factor * damage_factor * self.sea_state_effect
    }

    /// Calculate anti-submarine effectiveness
    pub fn anti_submarine_effectiveness(&self) -> f32 {
        let base_effectiveness = self.base_unit.combat_effectiveness();
        
        let anti_sub_factor = if let Some(asw) = &self.anti_submarine {
            let mut factor = 1.0;
            
            // Sonar range factor
            factor += (asw.sonar_range / 50.0).min(0.8);
            
            // Capability bonuses
            if asw.torpedo_capability {
                factor += 0.3;
            }
            if asw.depth_charge_capability {
                factor += 0.2;
            }
            if asw.helicopter_asw {
                factor += 0.4;
            }
            if asw.towed_array {
                factor += 0.3;
            }
            
            factor
        } else {
            0.1 // Very limited ASW capability
        };
        
        let damage_factor = match self.damage_control {
            DamageControlStatus::Operational => 1.0,
            DamageControlStatus::MinorDamage => 0.8,
            DamageControlStatus::MajorDamage => 0.5,
            DamageControlStatus::CriticalDamage => 0.2,
            DamageControlStatus::Sinking => 0.0,
        };
        
        base_effectiveness * anti_sub_factor * damage_factor * self.sea_state_effect
    }

    /// Check if unit can engage surface targets
    pub fn can_engage_surface(&self) -> bool {
        self.anti_ship.is_some() && 
        self.damage_control != DamageControlStatus::Sinking
    }

    /// Check if unit can engage air targets
    pub fn can_engage_air(&self) -> bool {
        self.anti_air.is_some() && 
        self.damage_control != DamageControlStatus::Sinking
    }

    /// Check if unit can engage submarines
    pub fn can_engage_submarines(&self) -> bool {
        self.anti_submarine.is_some() &&
        self.damage_control != DamageControlStatus::Sinking
    }
}

/// Factory functions for creating common naval units
pub mod factories {
    use super::*;
    use crate::forces::unit::Unit;
    use crate::core::types::{UnitType, TrainingLevel};
    use crate::core::units::UnitSize;

    /// Create an Arleigh Burke-class destroyer
    pub fn arleigh_burke_destroyer() -> NavalUnit {
        let base_unit = Unit::new("DDG Arleigh Burke", UnitType::Naval, UnitSize::Individual)
            .with_training(TrainingLevel::Veteran);

        let ship = ShipCharacteristics {
            displacement: 9200.0,
            max_speed: 30.0,
            operational_range: 4400.0,
            crew_size: 323,
            armor_protection: 5,
            stealth_rating: 6,
            electronic_warfare: true,
        };

        let anti_ship = AntiShipCapability {
            max_range: 150.0,
            guidance_type: GuidanceType::Radar,
            warhead_weight: 488.0,
            missile_count: 8,
            supersonic: false,
        };

        let anti_air = NavalAntiAirCapability {
            max_altitude: 24000.0,
            max_range: 90.0,
            area_defense: true,
            point_defense: true,
            simultaneous_targets: 12,
            radar_effectiveness: 0.9,
        };

        let anti_submarine = AntiSubmarineCapability {
            sonar_range: 25.0,
            torpedo_capability: true,
            depth_charge_capability: false,
            helicopter_asw: true,
            towed_array: true,
        };

        NavalUnit::new(base_unit, NavalUnitType::Destroyer, ship)
            .with_anti_ship(anti_ship)
            .with_anti_air(anti_air)
            .with_anti_submarine(anti_submarine)
    }

    /// Create a Virginia-class submarine
    pub fn virginia_submarine() -> NavalUnit {
        let base_unit = Unit::new("SSN Virginia", UnitType::Naval, UnitSize::Individual)
            .with_training(TrainingLevel::Elite);

        let ship = ShipCharacteristics {
            displacement: 7800.0,
            max_speed: 25.0,
            operational_range: 8000.0,
            crew_size: 134,
            armor_protection: 3,
            stealth_rating: 9,
            electronic_warfare: true,
        };

        let anti_ship = AntiShipCapability {
            max_range: 200.0,
            guidance_type: GuidanceType::Terminal,
            warhead_weight: 650.0,
            missile_count: 12,
            supersonic: true,
        };

        NavalUnit::new(base_unit, NavalUnitType::Submarine, ship)
            .with_anti_ship(anti_ship)
    }

    /// Create a Nimitz-class aircraft carrier
    pub fn nimitz_carrier() -> NavalUnit {
        let base_unit = Unit::new("CVN Nimitz", UnitType::Naval, UnitSize::Individual)
            .with_training(TrainingLevel::Veteran);

        let ship = ShipCharacteristics {
            displacement: 100000.0,
            max_speed: 30.0,
            operational_range: 8000.0,
            crew_size: 5680,
            armor_protection: 7,
            stealth_rating: 2,
            electronic_warfare: true,
        };

        let anti_air = NavalAntiAirCapability {
            max_altitude: 15000.0,
            max_range: 25.0,
            area_defense: false,
            point_defense: true,
            simultaneous_targets: 4,
            radar_effectiveness: 0.8,
        };

        NavalUnit::new(base_unit, NavalUnitType::Carrier, ship)
            .with_anti_air(anti_air)
    }
}
