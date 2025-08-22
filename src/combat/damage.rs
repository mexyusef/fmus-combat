//! Damage model implementation for the FMUS-Combat library.
//!
//! This module defines the damage types and calculation logic.

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use rand::Rng;
use crate::core::types::{UnitType, Equipment, UnitStrength};
use crate::core::errors::CombatResult;

/// Types of damage that can be inflicted
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DamageType {
    /// Direct fire damage from small arms, machine guns, etc.
    SmallArms,
    /// Direct fire damage from cannons, tank guns, etc.
    DirectFire,
    /// Indirect fire damage from artillery, mortars, etc.
    IndirectFire,
    /// Explosive damage from bombs, missiles, etc.
    Explosive,
    /// Chemical damage from chemical weapons
    Chemical,
    /// Biological damage from biological weapons
    Biological,
    /// Nuclear damage from nuclear weapons
    Nuclear,
    /// Electronic damage from electronic warfare
    Electronic,
    /// Cyber damage from cyber attacks
    Cyber,
    /// Psychological damage from propaganda, psyops, etc.
    Psychological,
}

impl DamageType {
    /// Get the base damage multiplier for this damage type
    pub fn base_multiplier(&self) -> f32 {
        match self {
            DamageType::SmallArms => 1.0,
            DamageType::DirectFire => 2.0,
            DamageType::IndirectFire => 1.5,
            DamageType::Explosive => 2.5,
            DamageType::Chemical => 1.8,
            DamageType::Biological => 1.5,
            DamageType::Nuclear => 10.0,
            DamageType::Electronic => 0.5,
            DamageType::Cyber => 0.5,
            DamageType::Psychological => 0.8,
        }
    }
    
    /// Get the effectiveness of this damage type against a unit type
    pub fn effectiveness_against(&self, unit_type: UnitType) -> f32 {
        match (self, unit_type) {
            // Small arms effectiveness
            (DamageType::SmallArms, UnitType::Infantry) => 1.5,
            (DamageType::SmallArms, UnitType::MechanizedInfantry) => 0.7,
            (DamageType::SmallArms, UnitType::Armor) => 0.2,
            (DamageType::SmallArms, UnitType::Artillery) => 1.0,
            (DamageType::SmallArms, UnitType::AirDefense) => 1.0,
            (DamageType::SmallArms, UnitType::Aviation) => 0.5,
            (DamageType::SmallArms, UnitType::Engineer) => 1.1,
            (DamageType::SmallArms, UnitType::Reconnaissance) => 1.2,
            (DamageType::SmallArms, UnitType::Support) => 1.5,
            (DamageType::SmallArms, UnitType::Command) => 1.5,
            (DamageType::SmallArms, UnitType::Medical) => 1.5,
            (DamageType::SmallArms, UnitType::SpecialForces) => 1.0,
            
            // Direct fire effectiveness
            (DamageType::DirectFire, UnitType::Infantry) => 2.0,
            (DamageType::DirectFire, UnitType::MechanizedInfantry) => 1.5,
            (DamageType::DirectFire, UnitType::Armor) => 1.0,
            (DamageType::DirectFire, UnitType::Artillery) => 1.5,
            (DamageType::DirectFire, UnitType::AirDefense) => 1.5,
            (DamageType::DirectFire, UnitType::Aviation) => 1.2,
            (DamageType::DirectFire, UnitType::Engineer) => 1.5,
            (DamageType::DirectFire, UnitType::Reconnaissance) => 1.5,
            (DamageType::DirectFire, UnitType::Support) => 2.0,
            (DamageType::DirectFire, UnitType::Command) => 2.0,
            (DamageType::DirectFire, UnitType::Medical) => 2.0,
            (DamageType::DirectFire, UnitType::SpecialForces) => 1.5,
            
            // Indirect fire effectiveness
            (DamageType::IndirectFire, UnitType::Infantry) => 1.8,
            (DamageType::IndirectFire, UnitType::MechanizedInfantry) => 1.3,
            (DamageType::IndirectFire, UnitType::Armor) => 0.8,
            (DamageType::IndirectFire, UnitType::Artillery) => 1.7,
            (DamageType::IndirectFire, UnitType::AirDefense) => 1.5,
            (DamageType::IndirectFire, UnitType::Aviation) => 1.0,
            (DamageType::IndirectFire, UnitType::Engineer) => 1.4,
            (DamageType::IndirectFire, UnitType::Reconnaissance) => 1.5,
            (DamageType::IndirectFire, UnitType::Support) => 1.8,
            (DamageType::IndirectFire, UnitType::Command) => 1.5,
            (DamageType::IndirectFire, UnitType::Medical) => 1.8,
            (DamageType::IndirectFire, UnitType::SpecialForces) => 1.4,
            
            // Explosive effectiveness
            (DamageType::Explosive, UnitType::Infantry) => 2.0,
            (DamageType::Explosive, UnitType::MechanizedInfantry) => 1.7,
            (DamageType::Explosive, UnitType::Armor) => 1.2,
            (DamageType::Explosive, UnitType::Artillery) => 1.8,
            (DamageType::Explosive, UnitType::AirDefense) => 1.8,
            (DamageType::Explosive, UnitType::Aviation) => 2.0,
            (DamageType::Explosive, UnitType::Engineer) => 1.7,
            (DamageType::Explosive, UnitType::Reconnaissance) => 1.8,
            (DamageType::Explosive, UnitType::Support) => 2.0,
            (DamageType::Explosive, UnitType::Command) => 2.0,
            (DamageType::Explosive, UnitType::Medical) => 2.0,
            (DamageType::Explosive, UnitType::SpecialForces) => 1.7,
            
            // Chemical effectiveness
            (DamageType::Chemical, UnitType::Infantry) => 2.0,
            (DamageType::Chemical, UnitType::MechanizedInfantry) => 1.2,
            (DamageType::Chemical, UnitType::Armor) => 0.5,
            (DamageType::Chemical, UnitType::Artillery) => 1.5,
            (DamageType::Chemical, UnitType::AirDefense) => 1.5,
            (DamageType::Chemical, UnitType::Aviation) => 0.8,
            (DamageType::Chemical, UnitType::Engineer) => 1.5,
            (DamageType::Chemical, UnitType::Reconnaissance) => 1.7,
            (DamageType::Chemical, UnitType::Support) => 2.0,
            (DamageType::Chemical, UnitType::Command) => 1.8,
            (DamageType::Chemical, UnitType::Medical) => 2.0,
            (DamageType::Chemical, UnitType::SpecialForces) => 1.0,
            
            // Nuclear effectiveness - devastating against all
            (DamageType::Nuclear, _) => 5.0,
            
            // Electronic effectiveness
            (DamageType::Electronic, UnitType::Infantry) => 0.3,
            (DamageType::Electronic, UnitType::MechanizedInfantry) => 0.7,
            (DamageType::Electronic, UnitType::Armor) => 0.8,
            (DamageType::Electronic, UnitType::Artillery) => 1.0,
            (DamageType::Electronic, UnitType::AirDefense) => 2.5,
            (DamageType::Electronic, UnitType::Aviation) => 2.0,
            (DamageType::Electronic, UnitType::Engineer) => 0.5,
            (DamageType::Electronic, UnitType::Reconnaissance) => 1.5,
            (DamageType::Electronic, UnitType::Support) => 0.7,
            (DamageType::Electronic, UnitType::Command) => 2.5,
            (DamageType::Electronic, UnitType::Medical) => 0.5,
            (DamageType::Electronic, UnitType::SpecialForces) => 1.0,
            
            // Cyber effectiveness
            (DamageType::Cyber, UnitType::Infantry) => 0.1,
            (DamageType::Cyber, UnitType::MechanizedInfantry) => 0.5,
            (DamageType::Cyber, UnitType::Armor) => 0.8,
            (DamageType::Cyber, UnitType::Artillery) => 0.7,
            (DamageType::Cyber, UnitType::AirDefense) => 2.0,
            (DamageType::Cyber, UnitType::Aviation) => 1.7,
            (DamageType::Cyber, UnitType::Engineer) => 0.4,
            (DamageType::Cyber, UnitType::Reconnaissance) => 1.0,
            (DamageType::Cyber, UnitType::Support) => 0.7,
            (DamageType::Cyber, UnitType::Command) => 3.0,
            (DamageType::Cyber, UnitType::Medical) => 0.5,
            (DamageType::Cyber, UnitType::SpecialForces) => 0.7,
            
            // Psychological effectiveness
            (DamageType::Psychological, UnitType::Infantry) => 1.5,
            (DamageType::Psychological, UnitType::MechanizedInfantry) => 1.2,
            (DamageType::Psychological, UnitType::Armor) => 0.8,
            (DamageType::Psychological, UnitType::Artillery) => 1.0,
            (DamageType::Psychological, UnitType::AirDefense) => 1.0,
            (DamageType::Psychological, UnitType::Aviation) => 1.0,
            (DamageType::Psychological, UnitType::Engineer) => 1.2,
            (DamageType::Psychological, UnitType::Reconnaissance) => 1.0,
            (DamageType::Psychological, UnitType::Support) => 1.5,
            (DamageType::Psychological, UnitType::Command) => 0.7,
            (DamageType::Psychological, UnitType::Medical) => 1.2,
            (DamageType::Psychological, UnitType::SpecialForces) => 0.5,
            
            // Fallback for any unspecified combinations
            _ => 1.0,
        }
    }
}

/// Damage distribution across personnel and equipment
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DamageDistribution {
    /// Percentage of damage applied to personnel (0.0-1.0)
    pub personnel_ratio: f32,
    /// Percentage of damage applied to equipment (0.0-1.0)
    pub equipment_ratio: f32,
    /// Specific equipment damage distribution
    pub equipment_distribution: HashMap<String, f32>,
}

impl Default for DamageDistribution {
    fn default() -> Self {
        Self {
            personnel_ratio: 0.5,
            equipment_ratio: 0.5,
            equipment_distribution: HashMap::new(),
        }
    }
}

impl DamageDistribution {
    /// Create a new damage distribution with even ratios
    pub fn even() -> Self {
        Self::default()
    }
    
    /// Create a new damage distribution focused on personnel
    pub fn personnel_focused() -> Self {
        Self {
            personnel_ratio: 0.8,
            equipment_ratio: 0.2,
            equipment_distribution: HashMap::new(),
        }
    }
    
    /// Create a new damage distribution focused on equipment
    pub fn equipment_focused() -> Self {
        Self {
            personnel_ratio: 0.2,
            equipment_ratio: 0.8,
            equipment_distribution: HashMap::new(),
        }
    }
    
    /// Add specific equipment damage ratio
    pub fn with_equipment_ratio(mut self, equipment_type: impl Into<String>, ratio: f32) -> Self {
        self.equipment_distribution.insert(equipment_type.into(), ratio);
        self
    }
}

/// Result of a damage calculation
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DamageResult {
    /// Type of damage inflicted
    pub damage_type: DamageType,
    /// Total raw damage amount
    pub raw_damage: f32,
    /// Effective damage after modifiers
    pub effective_damage: f32,
    /// Personnel casualties
    pub personnel_casualties: u32,
    /// Equipment losses
    pub equipment_losses: HashMap<String, u32>,
    /// Additional effects
    pub effects: Vec<String>,
}

/// Damage model for combat simulations
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DamageModel {
    /// Base damage values by damage type
    pub base_damage: HashMap<DamageType, f32>,
    /// Damage scaling factors
    pub scaling_factors: HashMap<String, f32>,
    /// Default damage distribution
    pub default_distribution: DamageDistribution,
    /// Random variation factor (0.0-1.0)
    pub random_variation: f32,
}

impl Default for DamageModel {
    fn default() -> Self {
        let mut base_damage = HashMap::new();
        base_damage.insert(DamageType::SmallArms, 10.0);
        base_damage.insert(DamageType::DirectFire, 25.0);
        base_damage.insert(DamageType::IndirectFire, 20.0);
        base_damage.insert(DamageType::Explosive, 30.0);
        base_damage.insert(DamageType::Chemical, 15.0);
        base_damage.insert(DamageType::Biological, 12.0);
        base_damage.insert(DamageType::Nuclear, 100.0);
        base_damage.insert(DamageType::Electronic, 5.0);
        base_damage.insert(DamageType::Cyber, 5.0);
        base_damage.insert(DamageType::Psychological, 8.0);
        
        let mut scaling_factors = HashMap::new();
        scaling_factors.insert("range".to_string(), 0.8);
        scaling_factors.insert("cover".to_string(), 0.6);
        scaling_factors.insert("training".to_string(), 1.2);
        scaling_factors.insert("morale".to_string(), 1.1);
        
        Self {
            base_damage,
            scaling_factors,
            default_distribution: DamageDistribution::default(),
            random_variation: 0.3,
        }
    }
}

impl DamageModel {
    /// Create a new damage model with default values
    pub fn new() -> Self {
        Self::default()
    }
    
    /// Set the base damage for a damage type
    pub fn with_base_damage(mut self, damage_type: DamageType, value: f32) -> Self {
        self.base_damage.insert(damage_type, value);
        self
    }
    
    /// Set a scaling factor
    pub fn with_scaling_factor(mut self, factor_name: impl Into<String>, value: f32) -> Self {
        self.scaling_factors.insert(factor_name.into(), value);
        self
    }
    
    /// Set the default damage distribution
    pub fn with_default_distribution(mut self, distribution: DamageDistribution) -> Self {
        self.default_distribution = distribution;
        self
    }
    
    /// Set the random variation factor
    pub fn with_random_variation(mut self, variation: f32) -> Self {
        self.random_variation = variation.clamp(0.0, 1.0);
        self
    }
    
    /// Calculate damage from one unit to another
    pub fn calculate_damage(
        &self,
        damage_type: DamageType,
        attack_strength: f32,
        target_type: UnitType,
        modifiers: &HashMap<String, f32>,
        distribution: Option<&DamageDistribution>,
    ) -> CombatResult<DamageResult> {
        let mut rng = rand::thread_rng();
        
        // Get base damage
        let base = self.base_damage.get(&damage_type).cloned().unwrap_or(10.0);
        
        // Calculate raw damage
        let raw_damage = base * attack_strength * damage_type.base_multiplier();
        
        // Apply target type effectiveness
        let type_multiplier = damage_type.effectiveness_against(target_type);
        
        // Apply modifiers
        let mut total_modifier = 1.0;
        for (modifier_name, modifier_value) in modifiers {
            if let Some(scaling) = self.scaling_factors.get(modifier_name) {
                let scaled_modifier = 1.0 + (modifier_value - 1.0) * scaling;
                total_modifier *= scaled_modifier;
            }
        }
        
        // Apply random variation
        let variation = 1.0 + (rng.gen::<f32>() * 2.0 - 1.0) * self.random_variation;
        
        // Calculate effective damage
        let effective_damage = raw_damage * type_multiplier * total_modifier * variation;
        
        // Use provided distribution or default
        let distribution = distribution.unwrap_or(&self.default_distribution);
        
        // Calculate personnel casualties (simplified)
        let personnel_damage = effective_damage * distribution.personnel_ratio;
        let personnel_casualties = (personnel_damage / 10.0).round() as u32; // Simplified conversion
        
        // Calculate equipment losses (simplified)
        let mut equipment_losses = HashMap::new();
        let equipment_damage = effective_damage * distribution.equipment_ratio;
        
        // Apply equipment-specific damage based on distribution
        if !distribution.equipment_distribution.is_empty() {
            for (equip_type, ratio) in &distribution.equipment_distribution {
                let equip_damage = equipment_damage * ratio;
                let equip_losses = (equip_damage / 50.0).round() as u32; // Simplified conversion
                if equip_losses > 0 {
                    equipment_losses.insert(equip_type.clone(), equip_losses);
                }
            }
        } else {
            // Default to generic "equipment" if no specific distribution
            let generic_losses = (equipment_damage / 50.0).round() as u32;
            if generic_losses > 0 {
                equipment_losses.insert("generic".to_string(), generic_losses);
            }
        }
        
        // Determine additional effects
        let mut effects = Vec::new();
        
        // Add suppression effect if damage is significant
        if effective_damage > 30.0 {
            effects.push("Suppression".to_string());
        }
        
        // Add morale effect if damage is very significant
        if effective_damage > 50.0 {
            effects.push("Morale Degradation".to_string());
        }
        
        // Add special effects based on damage type
        match damage_type {
            DamageType::Chemical => effects.push("Contamination".to_string()),
            DamageType::Biological => effects.push("Infection".to_string()),
            DamageType::Nuclear => {
                effects.push("Radiation".to_string());
                effects.push("Extreme Morale Degradation".to_string());
                effects.push("Area Denial".to_string());
            },
            DamageType::Electronic => effects.push("Communications Disruption".to_string()),
            DamageType::Cyber => effects.push("Systems Disruption".to_string()),
            DamageType::Psychological => effects.push("Confusion".to_string()),
            _ => {}
        }
        
        Ok(DamageResult {
            damage_type,
            raw_damage,
            effective_damage,
            personnel_casualties,
            equipment_losses,
            effects,
        })
    }
    
    /// Apply damage to a unit strength
    pub fn apply_damage_to_strength(
        &self,
        strength: &UnitStrength,
        damage_result: &DamageResult,
    ) -> UnitStrength {
        let mut new_strength = strength.clone();
        
        // Apply personnel casualties
        new_strength.personnel = new_strength.personnel.saturating_sub(damage_result.personnel_casualties);
        
        // Equipment losses are handled separately in the Unit struct
        // This method only handles personnel strength changes
        
        new_strength
    }
    
    /// Apply damage to specific equipment
    pub fn apply_damage_to_equipment(
        &self,
        equipment: &Equipment,
        damage: f32,
    ) -> Equipment {
        let mut new_equipment = equipment.clone();
        
        // Calculate damage proportional to equipment quantity
        let damage_ratio = damage / 100.0; // Scale damage to percentage
        let loss_amount = (equipment.quantity as f32 * damage_ratio).round() as u32;
        
        // Apply losses
        new_equipment.quantity = equipment.quantity.saturating_sub(loss_amount);
        
        new_equipment
    }
}

/// Factory methods for creating common damage models
pub mod factories {
    use super::*;
    
    /// Create a high-lethality damage model
    pub fn high_lethality() -> DamageModel {
        DamageModel::new()
            .with_base_damage(DamageType::SmallArms, 15.0)
            .with_base_damage(DamageType::DirectFire, 35.0)
            .with_base_damage(DamageType::IndirectFire, 30.0)
            .with_base_damage(DamageType::Explosive, 40.0)
            .with_random_variation(0.2)
    }
    
    /// Create a low-lethality damage model
    pub fn low_lethality() -> DamageModel {
        DamageModel::new()
            .with_base_damage(DamageType::SmallArms, 5.0)
            .with_base_damage(DamageType::DirectFire, 15.0)
            .with_base_damage(DamageType::IndirectFire, 10.0)
            .with_base_damage(DamageType::Explosive, 20.0)
            .with_random_variation(0.4)
    }
    
    /// Create a realistic damage model
    pub fn realistic() -> DamageModel {
        DamageModel::new()
            .with_scaling_factor("range", 0.9)
            .with_scaling_factor("cover", 0.7)
            .with_scaling_factor("training", 1.3)
            .with_scaling_factor("morale", 1.2)
            .with_scaling_factor("terrain", 0.8)
            .with_scaling_factor("weather", 0.8)
            .with_scaling_factor("time_of_day", 0.9)
            .with_random_variation(0.25)
    }
} 