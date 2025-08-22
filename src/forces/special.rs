//! Special operations forces for the FMUS-Combat library.
//!
//! This module defines special operations units and their unique capabilities.

use crate::core::types::*;
use crate::forces::unit::Unit;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Special operations unit types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SpecialUnitType {
    /// Special forces (Green Berets, SAS, etc.)
    SpecialForces,
    /// Rangers/Commandos
    Rangers,
    /// Navy SEALs/SBS
    NavalSpecialWarfare,
    /// Delta Force/SAS Counter-terrorism
    CounterTerrorism,
    /// Pararescue/Combat Search and Rescue
    Pararescue,
    /// Psychological operations
    PsychologicalOperations,
    /// Civil affairs
    CivilAffairs,
    /// Special reconnaissance
    SpecialReconnaissance,
}

/// Special operations capabilities
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpecialCapabilities {
    /// Infiltration capability
    pub infiltration: InfiltrationCapability,
    /// Direct action capability
    pub direct_action: DirectActionCapability,
    /// Unconventional warfare capability
    pub unconventional_warfare: UnconventionalWarfareCapability,
    /// Counter-terrorism capability
    pub counter_terrorism: Option<CounterTerrorismCapability>,
    /// Foreign internal defense capability
    pub foreign_internal_defense: bool,
    /// Information operations capability
    pub information_operations: bool,
}

/// Infiltration methods and capabilities
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InfiltrationCapability {
    /// HALO/HAHO parachute capability
    pub airborne_insertion: bool,
    /// Maritime insertion capability
    pub maritime_insertion: bool,
    /// Ground infiltration capability
    pub ground_infiltration: bool,
    /// Vehicle insertion capability
    pub vehicle_insertion: bool,
    /// Stealth rating (1-10)
    pub stealth_rating: u8,
    /// Detection avoidance (1-10)
    pub detection_avoidance: u8,
}

/// Direct action capabilities
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DirectActionCapability {
    /// Close quarters battle effectiveness
    pub cqb_effectiveness: f32,
    /// Precision marksmanship capability
    pub precision_marksmanship: bool,
    /// Demolitions capability
    pub demolitions: bool,
    /// Hostage rescue capability
    pub hostage_rescue: bool,
    /// High value target capture
    pub hvt_capture: bool,
}

/// Unconventional warfare capabilities
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UnconventionalWarfareCapability {
    /// Guerrilla warfare training
    pub guerrilla_warfare: bool,
    /// Foreign language proficiency
    pub language_skills: Vec<String>,
    /// Cultural training
    pub cultural_training: bool,
    /// Training indigenous forces
    pub train_indigenous: bool,
    /// Sabotage operations
    pub sabotage: bool,
}

/// Counter-terrorism specific capabilities
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CounterTerrorismCapability {
    /// Urban operations effectiveness
    pub urban_operations: f32,
    /// Hostage rescue effectiveness
    pub hostage_rescue_effectiveness: f32,
    /// Intelligence gathering capability
    pub intelligence_gathering: bool,
    /// Surveillance capability
    pub surveillance: bool,
    /// Rapid response capability
    pub rapid_response: bool,
}

/// Special operations unit
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpecialUnit {
    /// Base unit information
    pub base_unit: Unit,
    /// Special unit type
    pub special_unit_type: SpecialUnitType,
    /// Special capabilities
    pub capabilities: SpecialCapabilities,
    /// Current mission type
    pub current_mission: Option<SpecialMissionType>,
    /// Equipment specialization
    pub specialized_equipment: Vec<String>,
    /// Support assets available
    pub support_assets: Vec<String>,
    /// Operational security level
    pub opsec_level: OpsecLevel,
}

/// Types of special operations missions
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SpecialMissionType {
    /// Direct action mission
    DirectAction,
    /// Special reconnaissance
    SpecialReconnaissance,
    /// Counter-terrorism operation
    CounterTerrorism,
    /// Unconventional warfare
    UnconventionalWarfare,
    /// Foreign internal defense
    ForeignInternalDefense,
    /// Hostage rescue
    HostageRescue,
    /// High value target capture/kill
    HighValueTarget,
    /// Sabotage operation
    Sabotage,
}

/// Operational security levels
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum OpsecLevel {
    /// Standard operational security
    Standard,
    /// Enhanced operational security
    Enhanced,
    /// Compartmented operations
    Compartmented,
    /// Black operations
    Black,
}

impl SpecialUnit {
    /// Create a new special operations unit
    pub fn new(base_unit: Unit, special_unit_type: SpecialUnitType, capabilities: SpecialCapabilities) -> Self {
        Self {
            base_unit,
            special_unit_type,
            capabilities,
            current_mission: None,
            specialized_equipment: Vec::new(),
            support_assets: Vec::new(),
            opsec_level: OpsecLevel::Standard,
        }
    }

    /// Set current mission
    pub fn with_mission(mut self, mission: SpecialMissionType) -> Self {
        self.current_mission = Some(mission);
        self
    }

    /// Add specialized equipment
    pub fn with_equipment(mut self, equipment: Vec<String>) -> Self {
        self.specialized_equipment = equipment;
        self
    }

    /// Add support assets
    pub fn with_support(mut self, assets: Vec<String>) -> Self {
        self.support_assets = assets;
        self
    }

    /// Set operational security level
    pub fn with_opsec(mut self, level: OpsecLevel) -> Self {
        self.opsec_level = level;
        self
    }

    /// Calculate effectiveness for direct action missions
    pub fn direct_action_effectiveness(&self) -> f32 {
        let base_effectiveness = self.base_unit.combat_effectiveness();
        let da_factor = self.capabilities.direct_action.cqb_effectiveness;
        
        let equipment_bonus = if self.specialized_equipment.len() > 3 { 0.2 } else { 0.0 };
        let support_bonus = self.support_assets.len() as f32 * 0.1;
        
        base_effectiveness * da_factor * (1.0 + equipment_bonus + support_bonus)
    }

    /// Calculate effectiveness for reconnaissance missions
    pub fn reconnaissance_effectiveness(&self) -> f32 {
        let base_effectiveness = self.base_unit.combat_effectiveness();
        let stealth_factor = self.capabilities.infiltration.stealth_rating as f32 / 10.0;
        let detection_factor = self.capabilities.infiltration.detection_avoidance as f32 / 10.0;
        
        let opsec_bonus = match self.opsec_level {
            OpsecLevel::Standard => 1.0,
            OpsecLevel::Enhanced => 1.2,
            OpsecLevel::Compartmented => 1.4,
            OpsecLevel::Black => 1.6,
        };
        
        base_effectiveness * stealth_factor * detection_factor * opsec_bonus
    }

    /// Calculate effectiveness for counter-terrorism operations
    pub fn counter_terrorism_effectiveness(&self) -> f32 {
        let base_effectiveness = self.base_unit.combat_effectiveness();
        
        let ct_factor = if let Some(ct) = &self.capabilities.counter_terrorism {
            ct.urban_operations * ct.hostage_rescue_effectiveness
        } else {
            0.5 // Reduced effectiveness without specialized CT training
        };
        
        let rapid_response_bonus = if self.capabilities.counter_terrorism
            .as_ref()
            .map_or(false, |ct| ct.rapid_response) { 0.3 } else { 0.0 };
        
        base_effectiveness * ct_factor * (1.0 + rapid_response_bonus)
    }

    /// Check if unit can perform specific mission type
    pub fn can_perform_mission(&self, mission: &SpecialMissionType) -> bool {
        match mission {
            SpecialMissionType::DirectAction => true, // All special units can do DA
            SpecialMissionType::SpecialReconnaissance => {
                self.capabilities.infiltration.stealth_rating >= 6
            },
            SpecialMissionType::CounterTerrorism => {
                self.capabilities.counter_terrorism.is_some()
            },
            SpecialMissionType::UnconventionalWarfare => {
                self.capabilities.unconventional_warfare.guerrilla_warfare
            },
            SpecialMissionType::ForeignInternalDefense => {
                self.capabilities.foreign_internal_defense
            },
            SpecialMissionType::HostageRescue => {
                self.capabilities.direct_action.hostage_rescue
            },
            SpecialMissionType::HighValueTarget => {
                self.capabilities.direct_action.hvt_capture
            },
            SpecialMissionType::Sabotage => {
                self.capabilities.unconventional_warfare.sabotage ||
                self.capabilities.direct_action.demolitions
            },
        }
    }

    /// Get mission suitability score (0.0 to 1.0)
    pub fn mission_suitability(&self, mission: &SpecialMissionType) -> f32 {
        if !self.can_perform_mission(mission) {
            return 0.0;
        }

        match mission {
            SpecialMissionType::DirectAction => self.direct_action_effectiveness() / 2.0,
            SpecialMissionType::SpecialReconnaissance => self.reconnaissance_effectiveness() / 2.0,
            SpecialMissionType::CounterTerrorism => self.counter_terrorism_effectiveness() / 2.0,
            _ => 0.7, // Default suitability for other missions
        }
    }
}

/// Factory functions for creating common special operations units
pub mod factories {
    use super::*;
    use crate::forces::unit::Unit;
    use crate::core::types::{UnitType, TrainingLevel};
    use crate::core::units::UnitSize;

    /// Create a Navy SEAL team
    pub fn navy_seal_team() -> SpecialUnit {
        let base_unit = Unit::new("SEAL Team", UnitType::SpecialForces, UnitSize::Squad)
            .with_training(TrainingLevel::Elite);

        let infiltration = InfiltrationCapability {
            airborne_insertion: true,
            maritime_insertion: true,
            ground_infiltration: true,
            vehicle_insertion: true,
            stealth_rating: 9,
            detection_avoidance: 8,
        };

        let direct_action = DirectActionCapability {
            cqb_effectiveness: 0.95,
            precision_marksmanship: true,
            demolitions: true,
            hostage_rescue: true,
            hvt_capture: true,
        };

        let unconventional_warfare = UnconventionalWarfareCapability {
            guerrilla_warfare: true,
            language_skills: vec!["Arabic".to_string(), "Spanish".to_string()],
            cultural_training: true,
            train_indigenous: true,
            sabotage: true,
        };

        let counter_terrorism = CounterTerrorismCapability {
            urban_operations: 0.9,
            hostage_rescue_effectiveness: 0.95,
            intelligence_gathering: true,
            surveillance: true,
            rapid_response: true,
        };

        let capabilities = SpecialCapabilities {
            infiltration,
            direct_action,
            unconventional_warfare,
            counter_terrorism: Some(counter_terrorism),
            foreign_internal_defense: true,
            information_operations: false,
        };

        SpecialUnit::new(base_unit, SpecialUnitType::NavalSpecialWarfare, capabilities)
            .with_equipment(vec![
                "Night vision".to_string(),
                "Underwater breathing apparatus".to_string(),
                "Specialized weapons".to_string(),
                "Communications equipment".to_string(),
            ])
            .with_support(vec![
                "Air support".to_string(),
                "Naval support".to_string(),
            ])
            .with_opsec(OpsecLevel::Compartmented)
    }

    /// Create a Delta Force unit
    pub fn delta_force() -> SpecialUnit {
        let base_unit = Unit::new("Delta Force", UnitType::SpecialForces, UnitSize::Squad)
            .with_training(TrainingLevel::Elite);

        let infiltration = InfiltrationCapability {
            airborne_insertion: true,
            maritime_insertion: false,
            ground_infiltration: true,
            vehicle_insertion: true,
            stealth_rating: 8,
            detection_avoidance: 9,
        };

        let direct_action = DirectActionCapability {
            cqb_effectiveness: 0.98,
            precision_marksmanship: true,
            demolitions: true,
            hostage_rescue: true,
            hvt_capture: true,
        };

        let unconventional_warfare = UnconventionalWarfareCapability {
            guerrilla_warfare: true,
            language_skills: vec!["Arabic".to_string(), "Russian".to_string(), "Chinese".to_string()],
            cultural_training: true,
            train_indigenous: false,
            sabotage: true,
        };

        let counter_terrorism = CounterTerrorismCapability {
            urban_operations: 0.98,
            hostage_rescue_effectiveness: 0.98,
            intelligence_gathering: true,
            surveillance: true,
            rapid_response: true,
        };

        let capabilities = SpecialCapabilities {
            infiltration,
            direct_action,
            unconventional_warfare,
            counter_terrorism: Some(counter_terrorism),
            foreign_internal_defense: false,
            information_operations: true,
        };

        SpecialUnit::new(base_unit, SpecialUnitType::CounterTerrorism, capabilities)
            .with_equipment(vec![
                "Advanced night vision".to_string(),
                "Specialized weapons".to_string(),
                "Breaching equipment".to_string(),
                "Advanced communications".to_string(),
            ])
            .with_support(vec![
                "Air support".to_string(),
                "Intelligence support".to_string(),
            ])
            .with_opsec(OpsecLevel::Black)
    }
}
