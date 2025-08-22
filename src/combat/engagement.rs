//! Engagement implementation for the FMUS-Combat library.
//!
//! This module defines the combat engagement logic between units and formations.

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use rand::Rng;
use crate::core::types::{EntityId, UnitId, FormationId, Domain};
use crate::core::geo::Position;
use crate::core::errors::{CombatError, CombatResult};
use crate::core::config::CombatConfig;
use crate::forces::unit::Unit;
use crate::forces::formation::Formation;
use crate::combat::damage::{DamageModel, DamageType, DamageResult, DamageDistribution};

/// Engagement status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EngagementStatus {
    /// Engagement is planned but not started
    Planned,
    /// Engagement is in progress
    InProgress,
    /// Engagement is complete
    Complete,
    /// Engagement was canceled
    Canceled,
}

/// Combat engagement result
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EngagementOutcome {
    /// Attacker victory
    AttackerVictory {
        /// Victory margin (0.0-1.0)
        margin: f32,
    },
    /// Defender victory
    DefenderVictory {
        /// Victory margin (0.0-1.0)
        margin: f32,
    },
    /// Stalemate with no clear winner
    Stalemate,
    /// Engagement was not completed
    Incomplete,
}

/// Combat engagement between units or formations
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Engagement {
    /// Unique identifier for this engagement
    pub id: EntityId,
    
    /// Name or description of this engagement
    pub name: String,
    
    /// Attacker unit IDs
    pub attacker_unit_ids: Vec<UnitId>,
    
    /// Defender unit IDs
    pub defender_unit_ids: Vec<UnitId>,
    
    /// Attacker formation IDs
    pub attacker_formation_ids: Vec<FormationId>,
    
    /// Defender formation IDs
    pub defender_formation_ids: Vec<FormationId>,
    
    /// Location of the engagement
    pub location: Option<Position>,
    
    /// Current status
    pub status: EngagementStatus,

    /// Progress of the engagement (0.0 to 1.0)
    pub progress: f32,

    /// Outcome (if complete)
    pub outcome: Option<EngagementOutcome>,
    
    /// Combat domain (Land, Air, Sea, etc.)
    pub domain: Domain,
    
    /// Time steps of the engagement
    pub time_steps: u32,
    
    /// Maximum time steps before forced resolution
    pub max_time_steps: u32,
    
    /// Cumulative attacker losses
    pub attacker_losses: HashMap<UnitId, DamageResult>,
    
    /// Cumulative defender losses
    pub defender_losses: HashMap<UnitId, DamageResult>,
    
    /// Current turn
    pub current_turn: u32,
    
    /// Combat factors that affect the engagement
    pub combat_factors: HashMap<String, f32>,
    
    /// Damage model to use
    pub damage_model: DamageModel,
}

impl Engagement {
    /// Create a new engagement
    pub fn new(name: impl Into<String>, domain: Domain) -> Self {
        let name = name.into();
        let id = EntityId::new(format!("engagement-{}", rand::thread_rng().gen::<u32>()));
        
        Self {
            id,
            name,
            attacker_unit_ids: Vec::new(),
            defender_unit_ids: Vec::new(),
            attacker_formation_ids: Vec::new(),
            defender_formation_ids: Vec::new(),
            location: None,
            status: EngagementStatus::Planned,
            progress: 0.0,
            outcome: None,
            domain,
            time_steps: 0,
            max_time_steps: 10,
            attacker_losses: HashMap::new(),
            defender_losses: HashMap::new(),
            current_turn: 0,
            combat_factors: HashMap::new(),
            damage_model: DamageModel::default(),
        }
    }
    
    /// Add an attacker unit
    pub fn add_attacker_unit(mut self, unit_id: UnitId) -> Self {
        self.attacker_unit_ids.push(unit_id);
        self
    }
    
    /// Add a defender unit
    pub fn add_defender_unit(mut self, unit_id: UnitId) -> Self {
        self.defender_unit_ids.push(unit_id);
        self
    }
    
    /// Add an attacker formation
    pub fn add_attacker_formation(mut self, formation_id: FormationId) -> Self {
        self.attacker_formation_ids.push(formation_id);
        self
    }
    
    /// Add a defender formation
    pub fn add_defender_formation(mut self, formation_id: FormationId) -> Self {
        self.defender_formation_ids.push(formation_id);
        self
    }
    
    /// Set the engagement location
    pub fn with_location(mut self, location: Position) -> Self {
        self.location = Some(location);
        self
    }
    
    /// Set the maximum time steps
    pub fn with_max_time_steps(mut self, max_time_steps: u32) -> Self {
        self.max_time_steps = max_time_steps;
        self
    }
    
    /// Set the damage model
    pub fn with_damage_model(mut self, damage_model: DamageModel) -> Self {
        self.damage_model = damage_model;
        self
    }
    
    /// Add a combat factor
    pub fn with_combat_factor(mut self, factor: impl Into<String>, value: f32) -> Self {
        self.combat_factors.insert(factor.into(), value);
        self
    }
    
    /// Start the engagement
    pub fn start(&mut self) {
        self.status = EngagementStatus::InProgress;
        self.current_turn = 1;
    }
    
    /// Complete the engagement
    pub fn complete(&mut self, outcome: EngagementOutcome) {
        self.status = EngagementStatus::Complete;
        self.outcome = Some(outcome);
    }
    
    /// Cancel the engagement
    pub fn cancel(&mut self) {
        self.status = EngagementStatus::Canceled;
        self.outcome = Some(EngagementOutcome::Incomplete);
    }
    
    /// Check if the engagement is active
    pub fn is_active(&self) -> bool {
        self.status == EngagementStatus::InProgress
    }
    
    /// Check if the engagement is complete
    pub fn is_complete(&self) -> bool {
        self.status == EngagementStatus::Complete
    }
    
    /// Calculate combat power for a unit
    fn calculate_unit_combat_power(&self, unit: &Unit) -> f32 {
        // Base power from unit effectiveness
        let base_power = unit.combat_effectiveness();
        
        // Adjust for domain suitability
        let domain_factor = if unit.capabilities.iter().any(|c| c.domain == self.domain) {
            1.2
        } else {
            0.8
        };
        
        // Adjust for morale and readiness
        let morale_factor = unit.morale.as_multiplier();
        let readiness_factor = unit.readiness.as_multiplier();
        
        // Combine factors
        base_power * domain_factor * morale_factor * readiness_factor
    }
    
    /// Calculate total combat power for a side 
    fn calculate_side_power(
        &self, 
        units: &[&Unit], 
        formations: &[&Formation]
    ) -> f32 {
        let unit_power: f32 = units.iter()
            .map(|u| self.calculate_unit_combat_power(u))
            .sum();
        
        let formation_power: f32 = formations.iter()
            .map(|f| f.combat_effectiveness() * f.total_personnel() as f32 / 100.0)
            .sum();
        
        unit_power + formation_power
    }
    
    /// Process one turn of the engagement
    pub fn process_turn<'a>(
        &mut self,
        attacker_units: &mut [&mut Unit],
        defender_units: &mut [&mut Unit],
        attacker_formations: &mut [&'a mut Formation],
        defender_formations: &mut [&'a mut Formation],
        config: &CombatConfig,
    ) -> CombatResult<EngagementOutcome> {
        if !self.is_active() {
            return Err(CombatError::invalid_operation("Engagement is not active"));
        }
        
        // Increment time step
        self.time_steps += 1;
        
        // Skip if we've reached max time steps
        if self.time_steps > self.max_time_steps {
            let outcome = self.determine_outcome(
                attacker_units, defender_units, 
                attacker_formations, defender_formations
            )?;
            self.complete(outcome.clone());
            return Ok(outcome);
        }
        
        // Process unit-to-unit damage
        self.process_unit_combat(attacker_units, defender_units)?;
        
        // Process formation-level effects
        self.process_formation_effects(attacker_formations, defender_formations)?;
        
        // Check for force destruction
        let all_attackers_destroyed = attacker_units.iter().all(|u| u.strength.is_destroyed())
            && attacker_formations.iter().all(|f| f.total_personnel() == 0);
            
        let all_defenders_destroyed = defender_units.iter().all(|u| u.strength.is_destroyed())
            && defender_formations.iter().all(|f| f.total_personnel() == 0);
        
        if all_attackers_destroyed {
            let outcome = EngagementOutcome::DefenderVictory { margin: 1.0 };
            self.complete(outcome.clone());
            return Ok(outcome);
        }
        
        if all_defenders_destroyed {
            let outcome = EngagementOutcome::AttackerVictory { margin: 1.0 };
            self.complete(outcome.clone());
            return Ok(outcome);
        }
        
        // Check for morale break
        let attacker_morale_broken = self.check_morale_break(attacker_units, attacker_formations);
        let defender_morale_broken = self.check_morale_break(defender_units, defender_formations);
        
        if attacker_morale_broken && !defender_morale_broken {
            let outcome = EngagementOutcome::DefenderVictory { margin: 0.7 };
            self.complete(outcome.clone());
            return Ok(outcome);
        }
        
        if defender_morale_broken && !attacker_morale_broken {
            let outcome = EngagementOutcome::AttackerVictory { margin: 0.7 };
            self.complete(outcome.clone());
            return Ok(outcome);
        }
        
        if self.time_steps >= self.max_time_steps {
            // Determine final outcome based on remaining combat power
            let outcome = self.determine_outcome(
                attacker_units, defender_units, 
                attacker_formations, defender_formations
            )?;
            self.complete(outcome.clone());
            return Ok(outcome);
        }
        
        // Continue the engagement
        self.current_turn += 1;
        Ok(EngagementOutcome::Incomplete)
    }
    
    /// Process combat between individual units
    fn process_unit_combat(
        &mut self,
        attacker_units: &mut [&mut Unit],
        defender_units: &mut [&mut Unit],
    ) -> CombatResult<()> {
        let mut rng = rand::thread_rng();
        
        // Process each attacker unit
        for attacker in &mut *attacker_units {
            if attacker.strength.is_destroyed() {
                continue; // Skip destroyed units
            }
            
            // Find valid defender targets
            let mut valid_defenders: Vec<_> = defender_units.iter_mut()
                .filter(|d| !d.strength.is_destroyed())
                .collect();
            
            if valid_defenders.is_empty() {
                break; // No valid targets
            }
            
            // Each unit attacks a random defender
            let defender_idx = rng.gen_range(0..valid_defenders.len());
            let defender = &mut *valid_defenders[defender_idx];
            
            // Determine primary damage type based on unit type
            let damage_type = match attacker.unit_type.clone() {
                crate::core::types::UnitType::Infantry => DamageType::SmallArms,
                crate::core::types::UnitType::MechanizedInfantry => DamageType::DirectFire,
                crate::core::types::UnitType::Armor => DamageType::DirectFire,
                crate::core::types::UnitType::Artillery => DamageType::IndirectFire,
                crate::core::types::UnitType::Aviation => DamageType::Explosive,
                _ => DamageType::SmallArms,
            };
            
            // Calculate combat modifiers
            let mut modifiers = HashMap::new();
            modifiers.insert("training".to_string(), attacker.training.as_multiplier());
            modifiers.insert("morale".to_string(), attacker.morale.as_multiplier());
            modifiers.insert("experience".to_string(), attacker.experience.as_multiplier());
            
            // Calculate damage
            let attack_strength = attacker.combat_effectiveness() * attacker.strength.effective_strength();
            let damage_result = self.damage_model.calculate_damage(
                damage_type,
                attack_strength,
                defender.unit_type.clone(),
                &modifiers,
                None,
            )?;
            
            // Apply damage to defender
            let new_strength = self.damage_model.apply_damage_to_strength(
                &defender.strength,
                &damage_result,
            );
            defender.strength = new_strength;
            
            // Record losses
            self.defender_losses.insert(defender.id.clone(), damage_result);
        }
        
        // Process each defender unit (counter-attack)
        for defender in defender_units {
            if defender.strength.is_destroyed() {
                continue; // Skip destroyed units
            }
            
            // Find valid attacker targets
            let mut valid_attackers: Vec<_> = attacker_units.iter_mut()
                .filter(|a| !a.strength.is_destroyed())
                .collect();
            
            if valid_attackers.is_empty() {
                break; // No valid targets
            }
            
            // Each unit counter-attacks a random attacker
            let attacker_idx = rng.gen_range(0..valid_attackers.len());
            let attacker = &mut *valid_attackers[attacker_idx];
            
            // Determine primary damage type based on unit type
            let damage_type = match defender.unit_type.clone() {
                crate::core::types::UnitType::Infantry => DamageType::SmallArms,
                crate::core::types::UnitType::MechanizedInfantry => DamageType::DirectFire,
                crate::core::types::UnitType::Armor => DamageType::DirectFire,
                crate::core::types::UnitType::Artillery => DamageType::IndirectFire,
                crate::core::types::UnitType::Aviation => DamageType::Explosive,
                _ => DamageType::SmallArms,
            };
            
            // Calculate combat modifiers
            let mut modifiers = HashMap::new();
            modifiers.insert("training".to_string(), defender.training.as_multiplier());
            modifiers.insert("morale".to_string(), defender.morale.as_multiplier());
            modifiers.insert("experience".to_string(), defender.experience.as_multiplier());
            
            // Defenders get defensive bonus
            modifiers.insert("defensive_position".to_string(), 1.2);
            
            // Calculate damage (reduced for counter-attack)
            let attack_strength = defender.combat_effectiveness() * defender.strength.effective_strength() * 0.7;
            let damage_result = self.damage_model.calculate_damage(
                damage_type,
                attack_strength,
                attacker.unit_type.clone(),
                &modifiers,
                None,
            )?;
            
            // Apply damage to attacker
            let new_strength = self.damage_model.apply_damage_to_strength(
                &attacker.strength,
                &damage_result,
            );
            attacker.strength = new_strength;
            
            // Record losses
            self.attacker_losses.insert(attacker.id.clone(), damage_result);
        }
        
        Ok(())
    }
    
    /// Process formation-level effects
    fn process_formation_effects<'a>(
        &mut self,
        attacker_formations: &mut [&'a mut Formation],
        defender_formations: &mut [&'a mut Formation],
    ) -> CombatResult<()> {
        // Apply command effects
        for formation in attacker_formations.iter_mut().chain(defender_formations.iter_mut()) {
            if let Some(command) = &formation.command_structure {
                // Command effectiveness affects all units in formation
                let command_modifier = command.command_modifier();
                
                // Apply to direct units
                for unit in &mut formation.units {
                    // Adjust unit morale based on command effectiveness
                    if command_modifier > 1.2 {
                        unit.improve_morale()?;
                    } else if command_modifier < 0.7 {
                        unit.degrade_morale()?;
                    }
                }
            }
        }
        
        Ok(())
    }
    
    /// Check if a side's morale is broken
    fn check_morale_break(
        &self,
        units: &[&mut Unit],
        formations: &[&mut Formation],
    ) -> bool {
        // Calculate total starting strength vs current strength
        let current_strength: u32 = units.iter()
            .map(|u| u.strength.personnel)
            .sum::<u32>() +
            formations.iter()
            .map(|f| f.total_personnel())
            .sum::<u32>();
        
        // Get casualties from losses maps
        let casualties: u32 = if units.first().map(|u| self.attacker_unit_ids.contains(&u.id)).unwrap_or(false) {
            self.attacker_losses.values()
                .map(|l| l.personnel_casualties)
                .sum()
        } else {
            self.defender_losses.values()
                .map(|l| l.personnel_casualties)
                .sum()
        };
        
        // Estimate original strength
        let original_strength = current_strength + casualties;
        
        // Check if casualties exceed 30% of original strength
        let casualty_ratio = casualties as f32 / original_strength as f32;
        
        // Check if active units have low morale
        let low_morale_count = units.iter()
            .filter(|u| !u.strength.is_destroyed())
            .filter(|u| matches!(u.morale, crate::core::types::Morale::Broken | crate::core::types::Morale::Poor))
            .count();
        
        let active_unit_count = units.iter()
            .filter(|u| !u.strength.is_destroyed())
            .count();
        
        casualty_ratio > 0.3 || (active_unit_count > 0 && (low_morale_count as f32 / active_unit_count as f32) > 0.5)
    }
    
    /// Determine the final outcome of the engagement
    fn determine_outcome(
        &self,
        attacker_units: &[&mut Unit],
        defender_units: &[&mut Unit],
        attacker_formations: &[&mut Formation],
        defender_formations: &[&mut Formation],
    ) -> CombatResult<EngagementOutcome> {
        // Convert to references for power calculation
        // Simplified engagement processing - in a real implementation this would be more complex
        let attacker_power = attacker_units.len() as f32 + attacker_formations.len() as f32;
        let defender_power = defender_units.len() as f32 + defender_formations.len() as f32;
        
        // Calculate power ratio for outcome determination
        
        // Determine outcome based on power ratio
        if attacker_power > defender_power * 1.2 {
            let margin = (attacker_power - defender_power) / attacker_power;
            Ok(EngagementOutcome::AttackerVictory { margin })
        } else if defender_power > attacker_power * 1.2 {
            let margin = (defender_power - attacker_power) / defender_power;
            Ok(EngagementOutcome::DefenderVictory { margin })
        } else {
            Ok(EngagementOutcome::Stalemate)
        }
    }
}

/// Factory methods for creating common engagements
pub mod factories {
    use super::*;
    use crate::combat::damage::factories as damage_factories;
    
    /// Create a standard engagement between two units
    pub fn unit_skirmish(attacker: UnitId, defender: UnitId) -> Engagement {
        Engagement::new("Unit Skirmish", Domain::Land)
            .add_attacker_unit(attacker)
            .add_defender_unit(defender)
            .with_max_time_steps(5)
            .with_damage_model(damage_factories::realistic())
    }
    
    /// Create a battalion vs battalion engagement
    pub fn battalion_battle(attacker: FormationId, defender: FormationId) -> Engagement {
        Engagement::new("Battalion Battle", Domain::Land)
            .add_attacker_formation(attacker)
            .add_defender_formation(defender)
            .with_max_time_steps(10)
            .with_damage_model(damage_factories::realistic())
            .with_combat_factor("terrain", 1.0)
            .with_combat_factor("weather", 1.0)
    }
    
    /// Create an ambush engagement (advantage to attacker)
    pub fn ambush(attacker: FormationId, defender: FormationId) -> Engagement {
        Engagement::new("Ambush", Domain::Land)
            .add_attacker_formation(attacker)
            .add_defender_formation(defender)
            .with_max_time_steps(3)
            .with_damage_model(damage_factories::high_lethality())
            .with_combat_factor("surprise", 2.0)
            .with_combat_factor("attacker_advantage", 1.5)
    }
} 