//! Joint force operations for the FMUS-Combat library.
//!
//! This module defines joint force structures and multi-domain operations.

use crate::core::types::*;
use crate::forces::{unit::Unit, air::AirUnit, land::LandUnit, naval::NavalUnit, special::SpecialUnit};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use rand::Rng;

/// Joint force composition
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JointForce {
    /// Force identifier
    pub id: EntityId,
    /// Force name
    pub name: String,
    /// Air component
    pub air_component: Vec<AirUnit>,
    /// Land component
    pub land_component: Vec<LandUnit>,
    /// Naval component
    pub naval_component: Vec<NavalUnit>,
    /// Special operations component
    pub special_component: Vec<SpecialUnit>,
    /// Command structure
    pub command_structure: JointCommandStructure,
    /// Current operation
    pub current_operation: Option<JointOperation>,
    /// Interoperability level
    pub interoperability: InteroperabilityLevel,
}

/// Joint command structure
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JointCommandStructure {
    /// Joint force commander
    pub joint_commander: String,
    /// Air component commander
    pub air_commander: Option<String>,
    /// Land component commander
    pub land_commander: Option<String>,
    /// Naval component commander
    pub naval_commander: Option<String>,
    /// Special operations commander
    pub special_commander: Option<String>,
    /// Command and control effectiveness
    pub c2_effectiveness: f32,
}

/// Types of joint operations
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum JointOperationType {
    /// Amphibious assault
    AmphibiousAssault,
    /// Air-land battle
    AirLandBattle,
    /// Combined arms operation
    CombinedArms,
    /// Multi-domain operation
    MultiDomain,
    /// Expeditionary operation
    Expeditionary,
    /// Humanitarian intervention
    HumanitarianIntervention,
    /// Peacekeeping operation
    Peacekeeping,
    /// Counter-insurgency
    CounterInsurgency,
}

/// Joint operation definition
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JointOperation {
    /// Operation identifier
    pub id: EntityId,
    /// Operation name
    pub name: String,
    /// Operation type
    pub operation_type: JointOperationType,
    /// Participating domains
    pub domains: Vec<Domain>,
    /// Objectives
    pub objectives: Vec<JointObjective>,
    /// Phases
    pub phases: Vec<OperationPhase>,
    /// Current phase
    pub current_phase: usize,
    /// Synchronization matrix
    pub synchronization: SynchronizationMatrix,
}

/// Joint operation objectives
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JointObjective {
    /// Objective identifier
    pub id: EntityId,
    /// Objective description
    pub description: String,
    /// Primary domain
    pub primary_domain: Domain,
    /// Supporting domains
    pub supporting_domains: Vec<Domain>,
    /// Success criteria
    pub success_criteria: Vec<String>,
    /// Priority level
    pub priority: Priority,
}

/// Operation phases
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OperationPhase {
    /// Phase name
    pub name: String,
    /// Phase objectives
    pub objectives: Vec<EntityId>,
    /// Duration estimate
    pub duration: TimeFrame,
    /// Required capabilities
    pub required_capabilities: Vec<String>,
    /// Success conditions
    pub success_conditions: Vec<String>,
}

/// Synchronization matrix for joint operations
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SynchronizationMatrix {
    /// Time-phased force deployment
    pub force_deployment: HashMap<String, TimeFrame>,
    /// Fires coordination
    pub fires_coordination: FiresCoordination,
    /// Intelligence sharing
    pub intelligence_sharing: IntelligenceSharing,
    /// Logistics coordination
    pub logistics_coordination: LogisticsCoordination,
}

/// Fires coordination between domains
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FiresCoordination {
    /// Close air support coordination
    pub cas_coordination: f32,
    /// Naval gunfire support coordination
    pub ngfs_coordination: f32,
    /// Artillery coordination
    pub artillery_coordination: f32,
    /// Deconfliction effectiveness
    pub deconfliction: f32,
}

/// Intelligence sharing between components
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IntelligenceSharing {
    /// Real-time intelligence sharing
    pub real_time_sharing: bool,
    /// Intelligence fusion capability
    pub fusion_capability: f32,
    /// Common operating picture
    pub common_operating_picture: f32,
    /// Information security level
    pub infosec_level: f32,
}

/// Logistics coordination
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LogisticsCoordination {
    /// Supply chain integration
    pub supply_integration: f32,
    /// Transportation coordination
    pub transport_coordination: f32,
    /// Maintenance coordination
    pub maintenance_coordination: f32,
    /// Medical support coordination
    pub medical_coordination: f32,
}

/// Interoperability levels between forces
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum InteroperabilityLevel {
    /// Basic interoperability
    Basic,
    /// Standard interoperability
    Standard,
    /// Enhanced interoperability
    Enhanced,
    /// Seamless interoperability
    Seamless,
}

impl JointForce {
    /// Create a new joint force
    pub fn new(name: String, joint_commander: String) -> Self {
        let id = EntityId::new(format!("joint-{}", rand::thread_rng().gen::<u32>()));
        
        let command_structure = JointCommandStructure {
            joint_commander,
            air_commander: None,
            land_commander: None,
            naval_commander: None,
            special_commander: None,
            c2_effectiveness: 0.8,
        };

        Self {
            id,
            name,
            air_component: Vec::new(),
            land_component: Vec::new(),
            naval_component: Vec::new(),
            special_component: Vec::new(),
            command_structure,
            current_operation: None,
            interoperability: InteroperabilityLevel::Standard,
        }
    }

    /// Add air units to the joint force
    pub fn add_air_units(mut self, units: Vec<AirUnit>) -> Self {
        self.air_component.extend(units);
        self
    }

    /// Add land units to the joint force
    pub fn add_land_units(mut self, units: Vec<LandUnit>) -> Self {
        self.land_component.extend(units);
        self
    }

    /// Add naval units to the joint force
    pub fn add_naval_units(mut self, units: Vec<NavalUnit>) -> Self {
        self.naval_component.extend(units);
        self
    }

    /// Add special operations units
    pub fn add_special_units(mut self, units: Vec<SpecialUnit>) -> Self {
        self.special_component.extend(units);
        self
    }

    /// Set interoperability level
    pub fn with_interoperability(mut self, level: InteroperabilityLevel) -> Self {
        self.interoperability = level;
        self
    }

    /// Calculate overall joint force effectiveness
    pub fn joint_effectiveness(&self) -> f32 {
        let air_effectiveness = if self.air_component.is_empty() {
            0.0
        } else {
            self.air_component.iter()
                .map(|u| u.base_unit.combat_effectiveness())
                .sum::<f32>() / self.air_component.len() as f32
        };

        let land_effectiveness = if self.land_component.is_empty() {
            0.0
        } else {
            self.land_component.iter()
                .map(|u| u.base_unit.combat_effectiveness())
                .sum::<f32>() / self.land_component.len() as f32
        };

        let naval_effectiveness = if self.naval_component.is_empty() {
            0.0
        } else {
            self.naval_component.iter()
                .map(|u| u.base_unit.combat_effectiveness())
                .sum::<f32>() / self.naval_component.len() as f32
        };

        let special_effectiveness = if self.special_component.is_empty() {
            0.0
        } else {
            self.special_component.iter()
                .map(|u| u.base_unit.combat_effectiveness())
                .sum::<f32>() / self.special_component.len() as f32
        };

        // Calculate synergy bonus based on interoperability
        let synergy_bonus = match self.interoperability {
            InteroperabilityLevel::Basic => 1.0,
            InteroperabilityLevel::Standard => 1.1,
            InteroperabilityLevel::Enhanced => 1.2,
            InteroperabilityLevel::Seamless => 1.3,
        };

        // Calculate domain diversity bonus
        let mut active_domains = 0;
        if !self.air_component.is_empty() { active_domains += 1; }
        if !self.land_component.is_empty() { active_domains += 1; }
        if !self.naval_component.is_empty() { active_domains += 1; }
        if !self.special_component.is_empty() { active_domains += 1; }

        let diversity_bonus = 1.0 + (active_domains as f32 - 1.0) * 0.1;

        let average_effectiveness = (air_effectiveness + land_effectiveness + 
                                   naval_effectiveness + special_effectiveness) / 4.0;

        average_effectiveness * synergy_bonus * diversity_bonus * self.command_structure.c2_effectiveness
    }

    /// Check if force can conduct specific operation type
    pub fn can_conduct_operation(&self, operation_type: &JointOperationType) -> bool {
        match operation_type {
            JointOperationType::AmphibiousAssault => {
                !self.naval_component.is_empty() && !self.land_component.is_empty()
            },
            JointOperationType::AirLandBattle => {
                !self.air_component.is_empty() && !self.land_component.is_empty()
            },
            JointOperationType::CombinedArms => {
                !self.land_component.is_empty()
            },
            JointOperationType::MultiDomain => {
                let mut domains = 0;
                if !self.air_component.is_empty() { domains += 1; }
                if !self.land_component.is_empty() { domains += 1; }
                if !self.naval_component.is_empty() { domains += 1; }
                domains >= 2
            },
            JointOperationType::Expeditionary => {
                !self.air_component.is_empty() || !self.naval_component.is_empty()
            },
            _ => true, // Other operations can be conducted with any force composition
        }
    }

    /// Get total force size
    pub fn total_force_size(&self) -> usize {
        self.air_component.len() + self.land_component.len() + 
        self.naval_component.len() + self.special_component.len()
    }
}
