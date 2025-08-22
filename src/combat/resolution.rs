//! Combat resolution implementation for the FMUS-Combat library.
//!
//! This module defines the combat resolution system for calculating combat outcomes.

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use rand::Rng;
use crate::core::types::{UnitId, FormationId, Domain, UnitType};
use crate::core::config::CombatConfig;
use crate::core::errors::CombatResult;
use crate::forces::unit::Unit;
use crate::forces::formation::Formation;
use crate::combat::damage::{DamageModel, DamageType};

/// Combat resolution method
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResolutionMethod {
    /// Detailed resolution using the damage model
    Detailed,
    /// Simplified resolution using combat power ratios
    Simplified,
    /// Quick resolution using minimal calculation
    Quick,
}

/// Combat resolution parameters
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResolutionParams {
    /// Resolution method to use
    pub method: ResolutionMethod,
    /// Random variation factor (0.0-1.0)
    pub random_variation: f32,
    /// Whether to apply terrain effects
    pub apply_terrain: bool,
    /// Whether to apply weather effects
    pub apply_weather: bool,
    /// Whether to apply morale effects
    pub apply_morale: bool,
    /// Whether to apply command effects
    pub apply_command: bool,
    /// Custom modifiers
    pub custom_modifiers: HashMap<String, f32>,
}

impl Default for ResolutionParams {
    fn default() -> Self {
        Self {
            method: ResolutionMethod::Detailed,
            random_variation: 0.2,
            apply_terrain: true,
            apply_weather: true,
            apply_morale: true,
            apply_command: true,
            custom_modifiers: HashMap::new(),
        }
    }
}

/// Combat resolution outcome
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResolutionOutcome {
    /// Side that won the engagement
    pub winner: Option<String>,
    
    /// Victory margin (0.0-1.0)
    pub margin: f32,
    
    /// Side A losses
    pub side_a_losses: HashMap<UnitId, u32>,
    
    /// Side B losses
    pub side_b_losses: HashMap<UnitId, u32>,
    
    /// Side A equipment losses
    pub side_a_equipment_losses: HashMap<UnitId, HashMap<String, u32>>,
    
    /// Side B equipment losses
    pub side_b_equipment_losses: HashMap<UnitId, HashMap<String, u32>>,
    
    /// Combat factors that affected the outcome
    pub factors: HashMap<String, f32>,
    
    /// Duration of combat (time steps)
    pub duration: u32,
}

/// Combat resolution system
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CombatResolution {
    /// Resolution parameters
    pub params: ResolutionParams,
    
    /// Damage model to use
    pub damage_model: DamageModel,
    
    /// Environmental factors
    pub environment: HashMap<String, f32>,
}

impl Default for CombatResolution {
    fn default() -> Self {
        Self {
            params: ResolutionParams::default(),
            damage_model: DamageModel::default(),
            environment: HashMap::new(),
        }
    }
}

impl CombatResolution {
    /// Create a new combat resolution system
    pub fn new() -> Self {
        Self::default()
    }
    
    /// Set the resolution parameters
    pub fn with_params(mut self, params: ResolutionParams) -> Self {
        self.params = params;
        self
    }
    
    /// Set the damage model
    pub fn with_damage_model(mut self, damage_model: DamageModel) -> Self {
        self.damage_model = damage_model;
        self
    }
    
    /// Set an environmental factor
    pub fn with_environment(mut self, factor: impl Into<String>, value: f32) -> Self {
        self.environment.insert(factor.into(), value);
        self
    }
    
    /// Resolve combat between two units
    pub fn resolve_unit_combat(
        &self,
        attacker: &mut Unit,
        defender: &mut Unit,
        config: &CombatConfig,
    ) -> CombatResult<ResolutionOutcome> {
        let mut outcome = ResolutionOutcome {
            winner: None,
            margin: 0.0,
            side_a_losses: HashMap::new(),
            side_b_losses: HashMap::new(),
            side_a_equipment_losses: HashMap::new(),
            side_b_equipment_losses: HashMap::new(),
            factors: HashMap::new(),
            duration: 1,
        };
        
        match self.params.method {
            ResolutionMethod::Detailed => {
                self.resolve_detailed(
                    &mut [attacker],
                    &mut [defender],
                    &mut [],
                    &mut [],
                    &mut outcome, 
                    config
                )?;
            },
            ResolutionMethod::Simplified => {
                self.resolve_simplified(
                    &mut [attacker],
                    &mut [defender],
                    &mut [],
                    &mut [],
                    &mut outcome
                )?;
            },
            ResolutionMethod::Quick => {
                self.resolve_quick(
                    &mut [attacker],
                    &mut [defender],
                    &mut [],
                    &mut [],
                    &mut outcome
                )?;
            },
        }
        
        Ok(outcome)
    }
    
    /// Resolve combat between two formations
    pub fn resolve_formation_combat(
        &self,
        attacker_formation: &mut Formation,
        defender_formation: &mut Formation,
        config: &CombatConfig,
    ) -> CombatResult<ResolutionOutcome> {
        let mut outcome = ResolutionOutcome {
            winner: None,
            margin: 0.0,
            side_a_losses: HashMap::new(),
            side_b_losses: HashMap::new(),
            side_a_equipment_losses: HashMap::new(),
            side_b_equipment_losses: HashMap::new(),
            factors: HashMap::new(),
            duration: 1,
        };
        
        match self.params.method {
            ResolutionMethod::Detailed => {
                self.resolve_detailed(
                    &mut [],
                    &mut [],
                    &mut [attacker_formation],
                    &mut [defender_formation],
                    &mut outcome, 
                    config
                )?;
            },
            ResolutionMethod::Simplified => {
                self.resolve_simplified(
                    &mut [],
                    &mut [],
                    &mut [attacker_formation],
                    &mut [defender_formation],
                    &mut outcome
                )?;
            },
            ResolutionMethod::Quick => {
                self.resolve_quick(
                    &mut [],
                    &mut [],
                    &mut [attacker_formation],
                    &mut [defender_formation],
                    &mut outcome
                )?;
            },
        }
        
        Ok(outcome)
    }
    
    /// Resolve combat between mixed units and formations
    pub fn resolve_mixed_combat(
        &self,
        attacker_units: &mut [&mut Unit],
        defender_units: &mut [&mut Unit],
        attacker_formations: &mut [&mut Formation],
        defender_formations: &mut [&mut Formation],
        config: &CombatConfig,
    ) -> CombatResult<ResolutionOutcome> {
        let mut outcome = ResolutionOutcome {
            winner: None,
            margin: 0.0,
            side_a_losses: HashMap::new(),
            side_b_losses: HashMap::new(),
            side_a_equipment_losses: HashMap::new(),
            side_b_equipment_losses: HashMap::new(),
            factors: HashMap::new(),
            duration: 1,
        };
        
        match self.params.method {
            ResolutionMethod::Detailed => {
                self.resolve_detailed(
                    attacker_units, 
                    defender_units, 
                    attacker_formations, 
                    defender_formations, 
                    &mut outcome, 
                    config
                )?;
            },
            ResolutionMethod::Simplified => {
                self.resolve_simplified(
                    attacker_units, 
                    defender_units, 
                    attacker_formations, 
                    defender_formations, 
                    &mut outcome
                )?;
            },
            ResolutionMethod::Quick => {
                self.resolve_quick(
                    attacker_units, 
                    defender_units, 
                    attacker_formations, 
                    defender_formations, 
                    &mut outcome
                )?;
            },
        }
        
        Ok(outcome)
    }
    
    /// Perform detailed combat resolution using the damage model
    fn resolve_detailed(
        &self,
        attacker_units: &mut [&mut Unit],
        defender_units: &mut [&mut Unit],
        attacker_formations: &mut [&mut Formation],
        defender_formations: &mut [&mut Formation],
        outcome: &mut ResolutionOutcome,
        config: &CombatConfig,
    ) -> CombatResult<()> {
        let mut rng = rand::thread_rng();
        
        // Calculate initial combat power
        let initial_attacker_power = self.calculate_side_power(attacker_units, attacker_formations);
        let initial_defender_power = self.calculate_side_power(defender_units, defender_formations);
        
        // Process combat resolution
        let duration = rng.gen_range(2..6); // Random combat duration
        outcome.duration = duration;
        
        // Process each attacker unit
        for attacker in &mut *attacker_units {
            if attacker.strength.is_destroyed() {
                continue;
            }
            
            // Determine primary damage type
            let damage_type = self.determine_unit_damage_type(attacker);
            
            // Build modifiers
            let mut modifiers = HashMap::new();
            modifiers.insert("training".to_string(), attacker.training.as_multiplier());
            modifiers.insert("morale".to_string(), attacker.morale.as_multiplier());
            modifiers.insert("experience".to_string(), attacker.experience.as_multiplier());
            
            // Add environmental modifiers
            for (name, value) in &self.environment {
                modifiers.insert(name.clone(), *value);
            }
            
            // Calculate attack strength
            let attack_strength = attacker.combat_effectiveness() * attacker.strength.effective_strength();
            
            // Apply damage to each defender
            for defender in &mut *defender_units {
                if defender.strength.is_destroyed() {
                    continue;
                }
                
                // Calculate damage
                let damage_result = self.damage_model.calculate_damage(
                    damage_type,
                    attack_strength,
                    defender.unit_type.clone(),
                    &modifiers,
                    None,
                )?;
                
                // Apply damage
                let new_strength = self.damage_model.apply_damage_to_strength(
                    &defender.strength,
                    &damage_result,
                );
                
                // Record losses
                let casualties = defender.strength.personnel - new_strength.personnel;
                outcome.side_b_losses.insert(defender.id.clone(), casualties);
                outcome.side_b_equipment_losses.insert(defender.id.clone(), damage_result.equipment_losses.clone());
                
                // Apply new strength
                defender.strength = new_strength;
            }
        }
        
        // Process each defender unit (counter-attack)
        for defender in &mut *defender_units {
            if defender.strength.is_destroyed() {
                continue;
            }
            
            // Determine primary damage type
            let damage_type = self.determine_unit_damage_type(defender);
            
            // Build modifiers
            let mut modifiers = HashMap::new();
            modifiers.insert("training".to_string(), defender.training.as_multiplier());
            modifiers.insert("morale".to_string(), defender.morale.as_multiplier());
            modifiers.insert("experience".to_string(), defender.experience.as_multiplier());
            modifiers.insert("defensive_position".to_string(), 1.2); // Defenders get bonus
            
            // Add environmental modifiers
            for (name, value) in &self.environment {
                modifiers.insert(name.clone(), *value);
            }
            
            // Calculate attack strength (reduced for counter-attack)
            let attack_strength = defender.combat_effectiveness() * defender.strength.effective_strength() * 0.7;
            
            // Apply damage to each attacker
            for attacker in &mut *attacker_units {
                if attacker.strength.is_destroyed() {
                    continue;
                }
                
                // Calculate damage
                let damage_result = self.damage_model.calculate_damage(
                    damage_type,
                    attack_strength,
                    attacker.unit_type.clone(),
                    &modifiers,
                    None,
                )?;
                
                // Apply damage
                let new_strength = self.damage_model.apply_damage_to_strength(
                    &attacker.strength,
                    &damage_result,
                );
                
                // Record losses
                let casualties = attacker.strength.personnel - new_strength.personnel;
                outcome.side_a_losses.insert(attacker.id.clone(), casualties);
                outcome.side_a_equipment_losses.insert(attacker.id.clone(), damage_result.equipment_losses.clone());
                
                // Apply new strength
                attacker.strength = new_strength;
            }
        }
        
        // For formations, we would apply similar logic to their units
        // But that's omitted for brevity
        
        // Determine winner based on remaining combat power
        let final_attacker_power = self.calculate_side_power(attacker_units, attacker_formations);
        let final_defender_power = self.calculate_side_power(defender_units, defender_formations);
        
        // Factor in initial power
        let attacker_power_ratio = if initial_attacker_power > 0.0 {
            final_attacker_power / initial_attacker_power
        } else {
            0.0
        };
        
        let defender_power_ratio = if initial_defender_power > 0.0 {
            final_defender_power / initial_defender_power
        } else {
            0.0
        };
        
        // Record factors that influenced the outcome
        outcome.factors.insert("initial_attacker_power".to_string(), initial_attacker_power);
        outcome.factors.insert("initial_defender_power".to_string(), initial_defender_power);
        outcome.factors.insert("final_attacker_power".to_string(), final_attacker_power);
        outcome.factors.insert("final_defender_power".to_string(), final_defender_power);
        
        // Determine winner and margin
        if attacker_power_ratio > defender_power_ratio * 1.2 {
            outcome.winner = Some("attacker".to_string());
            outcome.margin = (attacker_power_ratio - defender_power_ratio).min(1.0);
        } else if defender_power_ratio > attacker_power_ratio * 1.2 {
            outcome.winner = Some("defender".to_string());
            outcome.margin = (defender_power_ratio - attacker_power_ratio).min(1.0);
        } else {
            // No clear winner
            outcome.winner = None;
            outcome.margin = 0.0;
        }
        
        Ok(())
    }
    
    /// Perform simplified combat resolution using power ratios
    fn resolve_simplified(
        &self,
        attacker_units: &mut [&mut Unit],
        defender_units: &mut [&mut Unit],
        attacker_formations: &mut [&mut Formation],
        defender_formations: &mut [&mut Formation],
        outcome: &mut ResolutionOutcome,
    ) -> CombatResult<()> {
        let mut rng = rand::thread_rng();
        
        // Calculate combat power for each side
        let attacker_power = self.calculate_side_power(attacker_units, attacker_formations);
        let defender_power = self.calculate_side_power(defender_units, defender_formations);
        
        // Record as factors
        outcome.factors.insert("attacker_power".to_string(), attacker_power);
        outcome.factors.insert("defender_power".to_string(), defender_power);
        
        // Apply random variation
        let variation = 1.0 + (rng.gen::<f32>() * 2.0 - 1.0) * self.params.random_variation;
        
        // Calculate power ratio with variation
        let power_ratio = (attacker_power / defender_power.max(0.1)) * variation;
        
        // Determine winner based on power ratio
        if power_ratio > 1.5 {
            // Attacker wins
            outcome.winner = Some("attacker".to_string());
            outcome.margin = ((power_ratio - 1.0) / 2.0).min(1.0);
            
            // Apply losses (higher to defender)
            self.apply_simplified_losses(
                defender_units, 
                defender_formations, 
                0.3 + outcome.margin * 0.4, // 30-70% losses for defender
                outcome,
                false
            );
            
            self.apply_simplified_losses(
                attacker_units, 
                attacker_formations, 
                0.1 + (1.0 - outcome.margin) * 0.2, // 10-30% losses for attacker
                outcome,
                true
            );
        } else if power_ratio < 0.67 { // 1.0 / 1.5
            // Defender wins
            outcome.winner = Some("defender".to_string());
            outcome.margin = ((1.0 / power_ratio - 1.0) / 2.0).min(1.0);
            
            // Apply losses (higher to attacker)
            self.apply_simplified_losses(
                attacker_units, 
                attacker_formations, 
                0.3 + outcome.margin * 0.4, // 30-70% losses for attacker
                outcome,
                true
            );
            
            self.apply_simplified_losses(
                defender_units, 
                defender_formations, 
                0.1 + (1.0 - outcome.margin) * 0.2, // 10-30% losses for defender
                outcome,
                false
            );
        } else {
            // Draw
            outcome.winner = None;
            outcome.margin = 0.0;
            
            // Apply moderate losses to both sides
            self.apply_simplified_losses(
                attacker_units, 
                attacker_formations, 
                0.2 + rng.gen::<f32>() * 0.1, // 20-30% losses
                outcome,
                true
            );
            
            self.apply_simplified_losses(
                defender_units, 
                defender_formations, 
                0.2 + rng.gen::<f32>() * 0.1, // 20-30% losses
                outcome,
                false
            );
        }
        
        // Set duration
        outcome.duration = 3; // Fixed duration for simplified resolution
        
        Ok(())
    }
    
    /// Apply simplified losses based on loss percentage
    fn apply_simplified_losses(
        &self,
        units: &mut [&mut Unit],
        formations: &mut [&mut Formation],
        loss_percentage: f32,
        outcome: &mut ResolutionOutcome,
        is_attacker: bool,
    ) {
        let mut rng = rand::thread_rng();
        
        // Apply losses to units
        for unit in units.iter_mut() {
            // Calculate casualties
            let casualty_percentage = loss_percentage * (0.8 + rng.gen::<f32>() * 0.4); // Vary by ±20%
            let personnel = unit.strength.personnel;
            let casualties = (personnel as f32 * casualty_percentage).round() as u32;
            
            // Apply casualties
            unit.strength.personnel = personnel.saturating_sub(casualties);
            
            // Record losses
            if is_attacker {
                outcome.side_a_losses.insert(unit.id.clone(), casualties);
            } else {
                outcome.side_b_losses.insert(unit.id.clone(), casualties);
            }
            
            // Apply equipment losses (simplified)
            let mut equipment_losses = HashMap::new();
            // Equipment losses would be handled separately in the Unit's equipment field
            // For now, just record generic equipment losses
            if casualty_percentage > 0.0 {
                equipment_losses.insert("generic".to_string(), (casualty_percentage * 10.0) as u32);
            }
            
            // Record equipment losses
            if is_attacker {
                outcome.side_a_equipment_losses.insert(unit.id.clone(), equipment_losses);
            } else {
                outcome.side_b_equipment_losses.insert(unit.id.clone(), equipment_losses);
            }
        }
        
        // Process formations (apply to direct units)
        for formation in formations.iter_mut() {
            for unit in &mut formation.units {
                // Same process as above but shorter
                let personnel = unit.strength.personnel;
                let casualty_percentage = loss_percentage * (0.8 + rng.gen::<f32>() * 0.4);
                let casualties = (personnel as f32 * casualty_percentage).round() as u32;
                
                unit.strength.personnel = personnel.saturating_sub(casualties);
                
                // We'd record formation unit losses here in a real implementation
            }
        }
    }
    
    /// Perform quick combat resolution (very simplified)
    fn resolve_quick(
        &self,
        attacker_units: &mut [&mut Unit],
        defender_units: &mut [&mut Unit],
        attacker_formations: &mut [&mut Formation],
        defender_formations: &mut [&mut Formation],
        outcome: &mut ResolutionOutcome,
    ) -> CombatResult<()> {
        let mut rng = rand::thread_rng();
        
        // Calculate raw total strength for each side
        let attacker_strength: u32 = attacker_units.iter()
            .map(|u| u.strength.personnel)
            .sum::<u32>() +
            attacker_formations.iter()
            .map(|f| f.total_personnel())
            .sum::<u32>();
            
        let defender_strength: u32 = defender_units.iter()
            .map(|u| u.strength.personnel)
            .sum::<u32>() +
            defender_formations.iter()
            .map(|f| f.total_personnel())
            .sum::<u32>();
        
        // Apply random factor
        let random_factor = 0.75 + rng.gen::<f32>() * 0.5; // 0.75-1.25
        
        // Calculate strength ratio
        let strength_ratio = (attacker_strength as f32 / defender_strength.max(1) as f32) * random_factor;
        
        // Determine winner based on strength ratio
        if strength_ratio > 1.3 {
            // Attacker wins
            outcome.winner = Some("attacker".to_string());
            outcome.margin = ((strength_ratio - 1.0) / 2.0).min(1.0);
            
            // Fixed losses
            let attacker_loss_rate = 0.1; // 10%
            let defender_loss_rate = 0.3; // 30%
            
            self.apply_quick_losses(attacker_units, attacker_formations, attacker_loss_rate, outcome, true);
            self.apply_quick_losses(defender_units, defender_formations, defender_loss_rate, outcome, false);
        } else if strength_ratio < 0.77 { // 1.0 / 1.3
            // Defender wins
            outcome.winner = Some("defender".to_string());
            outcome.margin = ((1.0 / strength_ratio - 1.0) / 2.0).min(1.0);
            
            // Fixed losses
            let attacker_loss_rate = 0.3; // 30%
            let defender_loss_rate = 0.1; // 10%
            
            self.apply_quick_losses(attacker_units, attacker_formations, attacker_loss_rate, outcome, true);
            self.apply_quick_losses(defender_units, defender_formations, defender_loss_rate, outcome, false);
        } else {
            // Draw
            outcome.winner = None;
            outcome.margin = 0.0;
            
            // Equal losses
            let loss_rate = 0.2; // 20%
            
            self.apply_quick_losses(attacker_units, attacker_formations, loss_rate, outcome, true);
            self.apply_quick_losses(defender_units, defender_formations, loss_rate, outcome, false);
        }
        
        // Set duration
        outcome.duration = 1; // Minimal duration for quick resolution
        
        Ok(())
    }
    
    /// Apply quick losses based on loss percentage (very simplified)
    fn apply_quick_losses(
        &self,
        units: &mut [&mut Unit],
        formations: &mut [&mut Formation],
        loss_percentage: f32,
        outcome: &mut ResolutionOutcome,
        is_attacker: bool,
    ) {
        // Apply uniform losses to all units
        for unit in units {
            let personnel = unit.strength.personnel;
            let casualties = (personnel as f32 * loss_percentage).round() as u32;
            
            unit.strength.personnel = personnel.saturating_sub(casualties);
            
            if is_attacker {
                outcome.side_a_losses.insert(unit.id.clone(), casualties);
            } else {
                outcome.side_b_losses.insert(unit.id.clone(), casualties);
            }
        }
        
        // Process formations (simply reduce total personnel)
        for formation in formations {
            for unit in &mut formation.units {
                let personnel = unit.strength.personnel;
                let casualties = (personnel as f32 * loss_percentage).round() as u32;
                
                unit.strength.personnel = personnel.saturating_sub(casualties);
            }
        }
    }
    
    /// Calculate combat power for a side
    fn calculate_side_power(
        &self,
        units: &[&mut Unit],
        formations: &[&mut Formation],
    ) -> f32 {
        let mut total_power = 0.0;
        
        // Calculate unit power
        for unit in units {
            let unit_power = unit.combat_effectiveness() * unit.strength.effective_strength();
            total_power += unit_power;
        }
        
        // Calculate formation power
        for formation in formations {
            let formation_power = formation.combat_effectiveness() * formation.total_personnel() as f32 / 100.0;
            total_power += formation_power;
        }
        
        total_power
    }
    
    /// Determine the primary damage type for a unit
    fn determine_unit_damage_type(&self, unit: &Unit) -> DamageType {
        match unit.unit_type {
            UnitType::Infantry => DamageType::SmallArms,
            UnitType::MechanizedInfantry => DamageType::DirectFire,
            UnitType::Armor => DamageType::DirectFire,
            UnitType::Artillery => DamageType::IndirectFire,
            UnitType::Aviation => DamageType::Explosive,
            UnitType::AirDefense => DamageType::DirectFire,
            UnitType::Engineer => DamageType::SmallArms,
            UnitType::Reconnaissance => DamageType::SmallArms,
            UnitType::Naval => DamageType::DirectFire,
            UnitType::Command => DamageType::SmallArms,
            UnitType::Support => DamageType::SmallArms,
            UnitType::Medical => DamageType::SmallArms,
            UnitType::SpecialForces => DamageType::SmallArms,
            UnitType::Fighter => DamageType::Explosive,
            UnitType::Bomber => DamageType::Explosive,
            UnitType::Transport => DamageType::SmallArms,
            UnitType::Helicopter => DamageType::Explosive,
            UnitType::UAV => DamageType::Explosive,
            UnitType::Aircraft => DamageType::Explosive,
            UnitType::Carrier => DamageType::DirectFire,
            UnitType::Destroyer => DamageType::DirectFire,
            UnitType::Frigate => DamageType::DirectFire,
            UnitType::Submarine => DamageType::DirectFire,
            UnitType::Amphibious => DamageType::DirectFire,
            UnitType::Cruiser => DamageType::DirectFire,
            UnitType::Logistics => DamageType::SmallArms,
            UnitType::Other(_) => DamageType::SmallArms,
        }
    }
}

/// Factory methods for creating common resolution systems
pub mod factories {
    use super::*;
    
    /// Create a high-detail resolution system
    pub fn high_detail() -> CombatResolution {
        let params = ResolutionParams {
            method: ResolutionMethod::Detailed,
            random_variation: 0.15,
            apply_terrain: true,
            apply_weather: true,
            apply_morale: true,
            apply_command: true,
            custom_modifiers: HashMap::new(),
        };
        
        CombatResolution::new()
            .with_params(params)
            .with_damage_model(crate::combat::damage::factories::realistic())
    }
    
    /// Create a balanced resolution system
    pub fn balanced() -> CombatResolution {
        let params = ResolutionParams {
            method: ResolutionMethod::Simplified,
            random_variation: 0.2,
            apply_terrain: true,
            apply_weather: true,
            apply_morale: true,
            apply_command: true,
            custom_modifiers: HashMap::new(),
        };
        
        CombatResolution::new()
            .with_params(params)
            .with_damage_model(crate::combat::damage::factories::realistic())
    }
    
    /// Create a fast resolution system
    pub fn fast() -> CombatResolution {
        let params = ResolutionParams {
            method: ResolutionMethod::Quick,
            random_variation: 0.3,
            apply_terrain: false,
            apply_weather: false,
            apply_morale: true,
            apply_command: false,
            custom_modifiers: HashMap::new(),
        };
        
        CombatResolution::new()
            .with_params(params)
            .with_damage_model(crate::combat::damage::factories::low_lethality())
    }
} 