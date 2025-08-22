//! Battle implementation for the FMUS-Combat library.
//!
//! This module defines the battle system that manages multiple engagements.

use std::collections::{HashMap, HashSet};
use serde::{Deserialize, Serialize};
use rand::Rng;
use crate::core::types::{EntityId, UnitId, FormationId, MissionId, Domain};
use crate::core::geo::{Position, GeoArea};
use crate::core::errors::{CombatError, CombatResult};
use crate::core::config::CombatConfig;
use crate::forces::unit::Unit;
use crate::forces::formation::Formation;
use crate::combat::engagement::{Engagement, EngagementOutcome, EngagementStatus};
use crate::combat::damage::DamageModel;
use crate::combat::mission::Mission;

/// Battle status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BattleStatus {
    /// Battle is planned but not started
    Planning,
    /// Battle is in progress
    InProgress,
    /// Battle is complete
    Complete,
}

/// Battle parameters
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BattleParams {
    /// Maximum duration in time steps
    pub max_duration: u32,
    /// Victory conditions
    pub victory_conditions: Vec<String>,
    /// Environmental factors
    pub environmental_factors: HashMap<String, f32>,
}

impl Default for BattleParams {
    fn default() -> Self {
        Self {
            max_duration: 100,
            victory_conditions: vec!["Defeat enemy forces".to_string()],
            environmental_factors: HashMap::new(),
        }
    }
}

/// Battle conditions
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BattleCondition {
    /// Weather conditions
    pub weather: String,
    /// Visibility conditions
    pub visibility: f32,
    /// Terrain difficulty
    pub terrain_difficulty: f32,
}

impl Default for BattleCondition {
    fn default() -> Self {
        Self {
            weather: "Clear".to_string(),
            visibility: 1.0,
            terrain_difficulty: 1.0,
        }
    }
}

impl BattleCondition {
    /// Create a new battle condition
    pub fn new(weather: impl Into<String>, visibility: f32, terrain_difficulty: f32) -> Self {
        Self {
            weather: weather.into(),
            visibility,
            terrain_difficulty,
        }
    }
}

/// Battle outcome
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum BattleOutcome {
    /// Side A victory
    SideAVictory {
        /// Victory margin (0.0-1.0)
        margin: f32,
    },
    /// Side B victory
    SideBVictory {
        /// Victory margin (0.0-1.0)
        margin: f32,
    },
    /// Stalemate with no clear winner
    Stalemate,
    /// Battle is still in progress
    InProgress,
}

/// A battle that contains multiple engagements
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Battle {
    /// Unique identifier for this battle
    pub id: EntityId,
    
    /// Name or description of this battle
    pub name: String,
    
    /// Side A name
    pub side_a_name: String,
    
    /// Side B name
    pub side_b_name: String,
    
    /// Side A formation IDs
    pub side_a_formations: Vec<FormationId>,
    
    /// Side B formation IDs
    pub side_b_formations: Vec<FormationId>,
    
    /// Side A unit IDs (individual units not in formations)
    pub side_a_units: Vec<UnitId>,
    
    /// Side B unit IDs (individual units not in formations)
    pub side_b_units: Vec<UnitId>,
    
    /// Geographic area of the battle
    pub area: Option<GeoArea>,
    
    /// Current status
    pub status: BattleStatus,
    
    /// Outcome (if complete)
    pub outcome: Option<BattleOutcome>,
    
    /// Engagements in this battle
    pub engagements: HashMap<EntityId, Engagement>,
    
    /// Missions in this battle
    pub missions: HashMap<MissionId, Mission>,
    
    /// Current battle day
    pub current_day: u32,
    
    /// Maximum days before forced resolution
    pub max_days: u32,
    
    /// Current time step within the day
    pub current_time_step: u32,

    /// Battle parameters
    pub params: BattleParams,

    /// Battle conditions
    pub conditions: Vec<BattleCondition>,
    
    /// Time steps per day
    pub time_steps_per_day: u32,
    
    /// Environmental factors
    pub environment: HashMap<String, f32>,
    
    /// Default damage model for engagements
    pub default_damage_model: DamageModel,
}

impl Default for Battle {
    fn default() -> Self {
        Self::new("Default Battle", "Side A", "Side B")
    }
}

impl Battle {
    /// Create a new battle
    pub fn new(name: impl Into<String>, side_a: impl Into<String>, side_b: impl Into<String>) -> Self {
        let name = name.into();
        let id = EntityId::new(format!("battle-{}", rand::thread_rng().gen::<u32>()));
        
        Self {
            id,
            name,
            side_a_name: side_a.into(),
            side_b_name: side_b.into(),
            side_a_formations: Vec::new(),
            side_b_formations: Vec::new(),
            side_a_units: Vec::new(),
            side_b_units: Vec::new(),
            area: None,
            status: BattleStatus::Planning,
            outcome: None,
            engagements: HashMap::new(),
            missions: HashMap::new(),
            current_day: 1,
            max_days: 7,
            current_time_step: 0,
            time_steps_per_day: 4, // Dawn, Noon, Dusk, Night
            environment: HashMap::new(),
            default_damage_model: DamageModel::default(),
            params: BattleParams::default(),
            conditions: Vec::new(),
        }
    }
    
    /// Add a formation to side A
    pub fn add_side_a_formation(mut self, formation_id: FormationId) -> Self {
        self.side_a_formations.push(formation_id);
        self
    }
    
    /// Add a formation to side B
    pub fn add_side_b_formation(mut self, formation_id: FormationId) -> Self {
        self.side_b_formations.push(formation_id);
        self
    }
    
    /// Add a unit to side A
    pub fn add_side_a_unit(mut self, unit_id: UnitId) -> Self {
        self.side_a_units.push(unit_id);
        self
    }
    
    /// Add a unit to side B
    pub fn add_side_b_unit(mut self, unit_id: UnitId) -> Self {
        self.side_b_units.push(unit_id);
        self
    }
    
    /// Set the battle area
    pub fn with_area(mut self, area: GeoArea) -> Self {
        self.area = Some(area);
        self
    }
    
    /// Set the maximum days
    pub fn with_max_days(mut self, max_days: u32) -> Self {
        self.max_days = max_days;
        self
    }
    
    /// Set the time steps per day
    pub fn with_time_steps_per_day(mut self, time_steps: u32) -> Self {
        self.time_steps_per_day = time_steps;
        self
    }
    
    /// Set an environmental factor
    pub fn with_environment(mut self, factor: impl Into<String>, value: f32) -> Self {
        self.environment.insert(factor.into(), value);
        self
    }
    
    /// Set the default damage model
    pub fn with_default_damage_model(mut self, model: DamageModel) -> Self {
        self.default_damage_model = model;
        self
    }
    
    /// Add an engagement to the battle
    pub fn add_engagement(&mut self, engagement: Engagement) -> EntityId {
        let id = engagement.id.clone();
        self.engagements.insert(id.clone(), engagement);
        id
    }
    
    /// Add a mission to the battle
    pub fn add_mission(&mut self, mission: Mission) -> MissionId {
        let id = mission.id.clone();
        self.missions.insert(id.clone(), mission);
        id
    }
    
    /// Start the battle
    pub fn start(&mut self) {
        self.status = BattleStatus::InProgress;
        self.current_day = 1;
        self.current_time_step = 0;
    }
    
    /// Get the current time of day name
    pub fn current_time_of_day(&self) -> &'static str {
        match self.current_time_step % self.time_steps_per_day {
            0 => "Dawn",
            1 => "Noon",
            2 => "Dusk",
            3 => "Night",
            _ => "Unknown",
        }
    }
    
    /// Process the next time step of the battle
    pub fn process_time_step(
        &mut self,
        units: &mut HashMap<UnitId, Unit>,
        formations: &mut HashMap<FormationId, Formation>,
        config: &CombatConfig,
    ) -> CombatResult<BattleOutcome> {
        if self.status != BattleStatus::InProgress {
            return Err(CombatError::invalid_operation("Battle is not in progress"));
        }
        
        // Advance the time step
        self.current_time_step += 1;
        if self.current_time_step >= self.time_steps_per_day {
            self.current_time_step = 0;
            self.current_day += 1;
        }
        
        // Update time-dependent environmental factors
        self.update_environment();
        
        // Process active missions
        self.process_missions(units, formations, config)?;
        
        // Process active engagements
        self.process_engagements(units, formations, config)?;
        
        // Generate new engagements based on unit proximity
        self.generate_engagements(units, formations)?;
        
        // Check if battle days exceeded
        if self.current_day > self.max_days {
            let outcome = self.determine_battle_outcome(units, formations);
            self.status = BattleStatus::Complete;
            self.outcome = Some(outcome.clone());
            return Ok(outcome);
        }
        
        // Check if one side is defeated
        let side_a_defeated = self.is_side_defeated(&self.side_a_formations, &self.side_a_units, formations, units);
        let side_b_defeated = self.is_side_defeated(&self.side_b_formations, &self.side_b_units, formations, units);
        
        if side_a_defeated && !side_b_defeated {
            let outcome = BattleOutcome::SideBVictory { margin: 0.8 };
            self.status = BattleStatus::Complete;
            self.outcome = Some(outcome.clone());
            return Ok(outcome);
        }
        
        if side_b_defeated && !side_a_defeated {
            let outcome = BattleOutcome::SideAVictory { margin: 0.8 };
            self.status = BattleStatus::Complete;
            self.outcome = Some(outcome.clone());
            return Ok(outcome);
        }
        
        // Battle continues
        Ok(BattleOutcome::InProgress)
    }
    
    /// Update environmental factors based on time of day
    fn update_environment(&mut self) {
        let time_of_day = self.current_time_of_day();
        
        // Update visibility based on time of day
        match time_of_day {
            "Dawn" => {
                self.environment.insert("visibility".to_string(), 0.7);
                self.environment.insert("temperature".to_string(), 0.5);
            },
            "Noon" => {
                self.environment.insert("visibility".to_string(), 1.0);
                self.environment.insert("temperature".to_string(), 0.8);
            },
            "Dusk" => {
                self.environment.insert("visibility".to_string(), 0.6);
                self.environment.insert("temperature".to_string(), 0.6);
            },
            "Night" => {
                self.environment.insert("visibility".to_string(), 0.3);
                self.environment.insert("temperature".to_string(), 0.3);
            },
            _ => {},
        }
    }
    
    /// Process active missions
    fn process_missions(
        &mut self,
        units: &mut HashMap<UnitId, Unit>,
        formations: &mut HashMap<FormationId, Formation>,
        config: &CombatConfig,
    ) -> CombatResult<()> {
        let mission_ids: Vec<MissionId> = self.missions.keys().cloned().collect();
        
        for mission_id in mission_ids {
            if let Some(mission) = self.missions.get_mut(&mission_id) {
                if mission.status == crate::combat::mission::MissionStatus::InProgress {
                    // Process the mission with simplified logic
                    // In a real implementation, this would be more sophisticated
                    mission.progress += 0.1;
                    if mission.progress >= 1.0 {
                        mission.status = crate::combat::mission::MissionStatus::Complete;
                    }
                    
                    // Check if mission completed
                    if mission.status == crate::combat::mission::MissionStatus::Complete {
                        // Create any resulting engagements from completed missions
                        if let Some(engagement) = mission.generate_engagement(&self.default_damage_model) {
                            self.add_engagement(engagement);
                        }
                    }
                }
            }
        }
        
        Ok(())
    }
    
    /// Process active engagements
    fn process_engagements(
        &mut self,
        units: &mut HashMap<UnitId, Unit>,
        formations: &mut HashMap<FormationId, Formation>,
        config: &CombatConfig,
    ) -> CombatResult<()> {
        let engagement_ids: Vec<EntityId> = self.engagements.keys().cloned().collect();
        
        for engagement_id in engagement_ids {
            if let Some(engagement) = self.engagements.get_mut(&engagement_id) {
                if engagement.status == EngagementStatus::InProgress {
                    // Process engagement using IDs to avoid borrowing conflicts
                    let attacker_unit_ids = engagement.attacker_unit_ids.clone();
                    let defender_unit_ids = engagement.defender_unit_ids.clone();
                    let attacker_formation_ids = engagement.attacker_formation_ids.clone();
                    let defender_formation_ids = engagement.defender_formation_ids.clone();
                    
                    // Process the engagement with simplified logic
                    // In a real implementation, this would be more sophisticated
                    engagement.progress += 0.1;
                    if engagement.progress >= 1.0 {
                        engagement.status = EngagementStatus::Complete;
                    }
                }
            }
        }
        
        Ok(())
    }
    
    /// Generate new engagements based on unit proximity
    fn generate_engagements(
        &mut self,
        units: &mut HashMap<UnitId, Unit>,
        formations: &mut HashMap<FormationId, Formation>,
    ) -> CombatResult<()> {
        // This is a simplified engagement generation
        // In a real implementation, would use spatial algorithms to detect units in proximity
        
        // Get all units from both sides that have positions
        let side_a_positions: Vec<(EntityId, Position)> = self.get_side_positions(
            &self.side_a_units, &self.side_a_formations, units, formations
        );
        
        let side_b_positions: Vec<(EntityId, Position)> = self.get_side_positions(
            &self.side_b_units, &self.side_b_formations, units, formations
        );
        
        // Track units already in engagements
        let mut engaged_entities = HashSet::new();
        
        // Find units in proximity
        for (a_id, a_pos) in &side_a_positions {
            for (b_id, b_pos) in &side_b_positions {
                // Skip if either entity is already engaged
                if engaged_entities.contains(a_id) || engaged_entities.contains(b_id) {
                    continue;
                }
                
                // Check if units are within engagement range (approx 5km)
                let distance = a_pos.distance_to(b_pos);
                
                if distance < 5000.0 {
                    // Units are in proximity, create an engagement
                    let mut engagement = Engagement::new(
                        format!("Engagement at {:.1}°N, {:.1}°E", a_pos.lat, a_pos.lon),
                        Domain::Land,
                    ).with_location(*a_pos)
                     .with_damage_model(self.default_damage_model.clone());
                    
                    // Add units or formations to the engagement
                    if let Some(unit_id) = a_id.as_unit_id() {
                        engagement = engagement.add_attacker_unit(unit_id.clone());
                    } else if let Some(formation_id) = a_id.as_formation_id() {
                        engagement = engagement.add_attacker_formation(formation_id.clone());
                    }
                    
                    if let Some(unit_id) = b_id.as_unit_id() {
                        engagement = engagement.add_defender_unit(unit_id.clone());
                    } else if let Some(formation_id) = b_id.as_formation_id() {
                        engagement = engagement.add_defender_formation(formation_id.clone());
                    }
                    
                    // Start the engagement
                    engagement.start();
                    
                    // Add to battle
                    self.add_engagement(engagement);
                    
                    // Mark entities as engaged
                    engaged_entities.insert(a_id.clone());
                    engaged_entities.insert(b_id.clone());
                }
            }
        }
        
        Ok(())
    }
    
    /// Get positions of all entities for a side
    fn get_side_positions(
        &self,
        side_units: &[UnitId],
        side_formations: &[FormationId],
        units: &HashMap<UnitId, Unit>,
        formations: &HashMap<FormationId, Formation>,
    ) -> Vec<(EntityId, Position)> {
        let mut result = Vec::new();
        
        // Add unit positions
        for unit_id in side_units {
            if let Some(unit) = units.get(unit_id) {
                if let Some(position) = unit.position {
                    result.push((EntityId::from(unit_id.clone()), position));
                }
            }
        }
        
        // Add formation positions
        for formation_id in side_formations {
            if let Some(formation) = formations.get(formation_id) {
                if let Some(position) = formation.position {
                    result.push((EntityId::from(formation_id.clone()), position));
                }
            }
        }
        
        result
    }
    
    /// Check if a side is defeated
    fn is_side_defeated(
        &self,
        side_formations: &[FormationId],
        side_units: &[UnitId],
        formations: &HashMap<FormationId, Formation>,
        units: &HashMap<UnitId, Unit>,
    ) -> bool {
        // Count effective combat units
        let formation_count = side_formations.iter()
            .filter(|f_id| {
                if let Some(formation) = formations.get(f_id) {
                    formation.combat_effectiveness() > 0.2 && formation.total_personnel() > 0
                } else {
                    false
                }
            })
            .count();
            
        let unit_count = side_units.iter()
            .filter(|u_id| {
                if let Some(unit) = units.get(u_id) {
                    !unit.strength.is_destroyed() && unit.combat_effectiveness() > 0.2
                } else {
                    false
                }
            })
            .count();
            
        // Side is defeated if it has no effective combat units
        formation_count == 0 && unit_count == 0
    }
    
    /// Determine the final battle outcome
    fn determine_battle_outcome(
        &self,
        units: &HashMap<UnitId, Unit>,
        formations: &HashMap<FormationId, Formation>,
    ) -> BattleOutcome {
        // Calculate remaining combat power for each side
        let side_a_power = self.calculate_side_power(
            &self.side_a_formations, &self.side_a_units, formations, units
        );
        
        let side_b_power = self.calculate_side_power(
            &self.side_b_formations, &self.side_b_units, formations, units
        );
        
        // Check for complete defeat
        if side_a_power == 0.0 {
            return BattleOutcome::SideBVictory { margin: 1.0 };
        }
        
        if side_b_power == 0.0 {
            return BattleOutcome::SideAVictory { margin: 1.0 };
        }
        
        // Compare remaining power
        if side_a_power > side_b_power * 1.5 {
            let margin = (side_a_power - side_b_power) / (side_a_power + side_b_power);
            BattleOutcome::SideAVictory { margin }
        } else if side_b_power > side_a_power * 1.5 {
            let margin = (side_b_power - side_a_power) / (side_a_power + side_b_power);
            BattleOutcome::SideBVictory { margin }
        } else {
            // Close battle - look at territorial control, objectives achieved, etc.
            // For now, just call it a stalemate
            BattleOutcome::Stalemate
        }
    }
    
    /// Calculate total combat power for a side
    fn calculate_side_power(
        &self,
        side_formations: &[FormationId],
        side_units: &[UnitId],
        formations: &HashMap<FormationId, Formation>,
        units: &HashMap<UnitId, Unit>,
    ) -> f32 {
        let mut total_power = 0.0;
        
        // Add formation power
        for formation_id in side_formations {
            if let Some(formation) = formations.get(formation_id) {
                let formation_power = formation.combat_effectiveness() 
                    * formation.total_personnel() as f32 / 100.0;
                total_power += formation_power;
            }
        }
        
        // Add individual unit power
        for unit_id in side_units {
            if let Some(unit) = units.get(unit_id) {
                let unit_power = unit.combat_effectiveness() 
                    * unit.strength.effective_strength() 
                    * unit.size.typical_personnel() as f32 / 100.0;
                total_power += unit_power;
            }
        }
        
        total_power
    }
}

/// Factory methods for creating common battles
pub mod factories {
    use super::*;
    use crate::combat::damage::factories as damage_factories;
    
    /// Create a small skirmish battle
    pub fn skirmish(
        side_a: impl Into<String>,
        side_b: impl Into<String>,
        area: GeoArea,
    ) -> Battle {
        Battle::new("Skirmish", side_a, side_b)
            .with_area(area)
            .with_max_days(1)
            .with_time_steps_per_day(4)
            .with_default_damage_model(damage_factories::realistic())
            .with_environment("terrain", 1.0)
            .with_environment("weather", 1.0)
    }
    
    /// Create a full-scale battle with multiple days
    pub fn major_battle(
        name: impl Into<String>,
        side_a: impl Into<String>,
        side_b: impl Into<String>,
        area: GeoArea,
    ) -> Battle {
        Battle::new(name, side_a, side_b)
            .with_area(area)
            .with_max_days(5)
            .with_time_steps_per_day(4)
            .with_default_damage_model(damage_factories::realistic())
            .with_environment("terrain", 1.0)
            .with_environment("weather", 1.0)
    }
} 