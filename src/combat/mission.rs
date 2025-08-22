//! Mission implementation for the FMUS-Combat library.
//!
//! This module defines mission types and execution logic.

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use rand::Rng;
use crate::core::types::{MissionId, UnitId, FormationId, Domain, MissionType, TargetType, Objective};
use crate::core::geo::{Position, Route, GeoArea};
use crate::core::errors::{CombatError, CombatResult};
use crate::core::config::CombatConfig;
use crate::forces::unit::Unit;
use crate::forces::formation::Formation;
use crate::combat::engagement::Engagement;
use crate::combat::damage::DamageModel;

/// Mission status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MissionStatus {
    /// Mission is planned but not started
    Planned,
    /// Mission is in progress
    InProgress,
    /// Mission is complete with success
    Complete,
    /// Mission failed to achieve objectives
    Failed,
    /// Mission was aborted before completion
    Aborted,
}

/// Mission completion criteria
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CompletionCriteria {
    /// Complete when reaching target area
    ReachTarget,
    /// Complete when target is eliminated
    EliminateTarget,
    /// Complete when specified time elapsed
    TimeElapsed(u32),
    /// Complete when objective secured
    SecureObjective,
    /// Complete when reaching casualty threshold
    CasualtyThreshold(f32),
    /// Multiple criteria (all must be met)
    All(Vec<CompletionCriteria>),
    /// Multiple criteria (any can be met)
    Any(Vec<CompletionCriteria>),
}

/// A military mission
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Mission {
    /// Unique identifier for this mission
    pub id: MissionId,
    
    /// Name or description of this mission
    pub name: String,
    
    /// Type of mission
    pub mission_type: MissionType,
    
    /// Primary objective
    pub objective: Objective,
    
    /// Target type
    pub target_type: TargetType,
    
    /// Target position or area
    pub target_location: Option<Position>,
    
    /// Target area
    pub target_area: Option<GeoArea>,
    
    /// Route to target
    pub route: Option<Route>,
    
    /// Status of the mission
    pub status: MissionStatus,
    
    /// Current progress (0.0-1.0)
    pub progress: f32,
    
    /// Completion criteria
    pub completion_criteria: CompletionCriteria,
    
    /// Units assigned to this mission
    pub assigned_units: Vec<UnitId>,
    
    /// Formations assigned to this mission
    pub assigned_formations: Vec<FormationId>,
    
    /// Time steps taken in mission
    pub time_steps: u32,
    
    /// Maximum time steps before mission timeout
    pub max_time_steps: u32,
    
    /// Mission-specific parameters
    pub parameters: HashMap<String, String>,
    
    /// Mission success probability (0.0-1.0)
    pub success_probability: f32,
    
    /// Primary mission domain
    pub domain: Domain,
}

impl Mission {
    /// Create a new mission
    pub fn new(name: impl Into<String>, mission_type: MissionType, objective: Objective) -> Self {
        let name = name.into();
        let id = MissionId::new(format!("mission-{}", rand::thread_rng().gen::<u32>()));
        
        Self {
            id,
            name,
            mission_type,
            objective,
            target_type: TargetType::Unknown,
            target_location: None,
            target_area: None,
            route: None,
            status: MissionStatus::Planned,
            progress: 0.0,
            completion_criteria: CompletionCriteria::ReachTarget,
            assigned_units: Vec::new(),
            assigned_formations: Vec::new(),
            time_steps: 0,
            max_time_steps: 20,
            parameters: HashMap::new(),
            success_probability: 0.5,
            domain: Domain::Land,
        }
    }
}

// Basic mission builder methods
impl Mission {
    /// Set the target type
    pub fn with_target_type(mut self, target_type: TargetType) -> Self {
        self.target_type = target_type;
        self
    }
    
    /// Set the target location
    pub fn with_target_location(mut self, location: Position) -> Self {
        self.target_location = Some(location);
        self
    }
    
    /// Set the target area
    pub fn with_target_area(mut self, area: GeoArea) -> Self {
        self.target_area = Some(area);
        self
    }
    
    /// Set the route to target
    pub fn with_route(mut self, route: Route) -> Self {
        self.route = Some(route);
        self
    }
    
    /// Set the completion criteria
    pub fn with_completion_criteria(mut self, criteria: CompletionCriteria) -> Self {
        self.completion_criteria = criteria;
        self
    }
    
    /// Add a unit to the mission
    pub fn assign_unit(mut self, unit_id: UnitId) -> Self {
        self.assigned_units.push(unit_id);
        self
    }
    
    /// Add a formation to the mission
    pub fn assign_formation(mut self, formation_id: FormationId) -> Self {
        self.assigned_formations.push(formation_id);
        self
    }
    
    /// Set the maximum time steps
    pub fn with_max_time_steps(mut self, max_time_steps: u32) -> Self {
        self.max_time_steps = max_time_steps;
        self
    }
    
    /// Add a mission parameter
    pub fn with_parameter(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.parameters.insert(key.into(), value.into());
        self
    }
    
    /// Set the mission domain
    pub fn with_domain(mut self, domain: Domain) -> Self {
        self.domain = domain;
        self
    }
}

// Mission execution methods
impl Mission {
    /// Start the mission
    pub fn start(&mut self) -> CombatResult<()> {
        if self.status != MissionStatus::Planned {
            return Err(CombatError::invalid_operation("Mission is not in planned state"));
        }
        
        self.status = MissionStatus::InProgress;
        self.time_steps = 0;
        self.progress = 0.0;
        
        Ok(())
    }
    
    /// Abort the mission
    pub fn abort(&mut self) {
        self.status = MissionStatus::Aborted;
    }
    
    /// Complete the mission
    pub fn complete(&mut self) {
        self.status = MissionStatus::Complete;
        self.progress = 1.0;
    }
    
    /// Mark the mission as failed
    pub fn fail(&mut self) {
        self.status = MissionStatus::Failed;
    }
    
    /// Check if the mission is active
    pub fn is_active(&self) -> bool {
        self.status == MissionStatus::InProgress
    }
    
    /// Check if the mission is complete (success or failure)
    pub fn is_complete(&self) -> bool {
        matches!(self.status, MissionStatus::Complete | MissionStatus::Failed | MissionStatus::Aborted)
    }
    
    /// Execute a step of the mission
    pub fn execute_step(
        &mut self,
        units: &mut HashMap<UnitId, Unit>,
        formations: &mut HashMap<FormationId, Formation>,
        config: &CombatConfig,
    ) -> CombatResult<()> {
        if self.status != MissionStatus::InProgress {
            return Ok(());
        }

        // Increment time step
        self.time_steps += 1;

        // Check for timeout
        if self.time_steps >= self.max_time_steps {
            self.fail();
            return Ok(());
        }

        // Basic progress based on time
        self.progress = (self.time_steps as f32 / self.max_time_steps as f32).min(1.0);
        
        // Move units toward target if relevant
        if let Some(target_pos) = self.target_location {
            // Move units toward target
            for unit_id in &self.assigned_units {
                if let Some(unit) = units.get_mut(unit_id) {
                    let _ = unit.move_to(target_pos); // Ignore move errors
                }
            }
            
            // Move formations toward target
            for formation_id in &self.assigned_formations {
                if let Some(formation) = formations.get_mut(formation_id) {
                    let _ = formation.move_to(target_pos); // Ignore move errors
                }
            }
        }
        
        // Check if mission criteria are met (simplified)
        if self.progress >= 0.9 || self.time_steps >= self.max_time_steps / 2 {
            if let Some(target_location) = self.target_location {
                // Check if any unit is near the target
                for unit_id in &self.assigned_units {
                    if let Some(unit) = units.get(unit_id) {
                        if let Some(unit_pos) = unit.position {
                            if unit_pos.distance_to(&target_location) < 1000.0 { // Within 1km
                                self.complete();
                                return Ok(());
                            }
                        }
                    }
                }
            }
        }

        Ok(())
    }

    /// Check if mission completion criteria are met
    fn check_completion_criteria(
        &self,
        units: &HashMap<UnitId, Unit>,
        formations: &HashMap<FormationId, Formation>,
    ) -> bool {
        match &self.completion_criteria {
            CompletionCriteria::ReachTarget => self.check_reached_target(units, formations),
            CompletionCriteria::EliminateTarget => self.check_eliminated_target(units, formations),
            CompletionCriteria::TimeElapsed(time) => self.time_steps >= *time,
            CompletionCriteria::SecureObjective => self.check_secured_objective(units, formations),
            CompletionCriteria::CasualtyThreshold(threshold) => self.check_casualty_threshold(*threshold, units, formations),
            CompletionCriteria::All(criteria) => {
                criteria.iter().all(|c| self.check_single_criteria(c, units, formations))
            }
            CompletionCriteria::Any(criteria) => {
                criteria.iter().any(|c| self.check_single_criteria(c, units, formations))
            }
        }
    }

    /// Check a single completion criterion
    fn check_single_criteria(
        &self,
        criterion: &CompletionCriteria,
        units: &HashMap<UnitId, Unit>,
        formations: &HashMap<FormationId, Formation>,
    ) -> bool {
        match criterion {
            CompletionCriteria::ReachTarget => self.check_reached_target(units, formations),
            CompletionCriteria::EliminateTarget => self.check_eliminated_target(units, formations),
            CompletionCriteria::TimeElapsed(time) => self.time_steps >= *time,
            CompletionCriteria::SecureObjective => self.check_secured_objective(units, formations),
            CompletionCriteria::CasualtyThreshold(threshold) => self.check_casualty_threshold(*threshold, units, formations),
            CompletionCriteria::All(criteria) => {
                criteria.iter().all(|c| self.check_single_criteria(c, units, formations))
            }
            CompletionCriteria::Any(criteria) => {
                criteria.iter().any(|c| self.check_single_criteria(c, units, formations))
            }
        }
    }

    /// Check if units have reached the target
    fn check_reached_target(
        &self,
        units: &HashMap<UnitId, Unit>,
        formations: &HashMap<FormationId, Formation>,
    ) -> bool {
        if let Some(target_location) = self.target_location {
            // Check if any unit is near the target
            for unit_id in &self.assigned_units {
                if let Some(unit) = units.get(unit_id) {
                    if let Some(unit_pos) = unit.position {
                        if unit_pos.distance_to(&target_location) < 1000.0 { // Within 1km
                            return true;
                        }
                    }
                }
            }

            // Check if any formation is near the target
            for formation_id in &self.assigned_formations {
                if let Some(formation) = formations.get(formation_id) {
                    if let Some(formation_pos) = formation.position {
                        if formation_pos.distance_to(&target_location) < 1000.0 { // Within 1km
                            return true;
                        }
                    }
                }
            }
        } else if let Some(target_area) = &self.target_area {
            // Check if any unit is in the target area
            for unit_id in &self.assigned_units {
                if let Some(unit) = units.get(unit_id) {
                    if let Some(unit_pos) = unit.position {
                        if target_area.contains(&unit_pos) {
                            return true;
                        }
                    }
                }
            }

            // Check if any formation is in the target area
            for formation_id in &self.assigned_formations {
                if let Some(formation) = formations.get(formation_id) {
                    if let Some(formation_pos) = formation.position {
                        if target_area.contains(&formation_pos) {
                            return true;
                        }
                    }
                }
            }
        }

        false
    }

    /// Check if target has been eliminated (simplified)
    fn check_eliminated_target(
        &self,
        _units: &HashMap<UnitId, Unit>,
        _formations: &HashMap<FormationId, Formation>,
    ) -> bool {
        // In a real implementation, this would check if target units or formations
        // have been destroyed. For now, just check progress.
        self.progress >= 0.9
    }

    /// Check if objective has been secured (simplified)
    fn check_secured_objective(
        &self,
        units: &HashMap<UnitId, Unit>,
        formations: &HashMap<FormationId, Formation>,
    ) -> bool {
        // For now, just check if we have units at the target and progress is high
        self.check_reached_target(units, formations) && self.progress >= 0.8
    }

    /// Check if casualty threshold has been exceeded
    fn check_casualty_threshold(
        &self,
        threshold: f32,
        units: &HashMap<UnitId, Unit>,
        formations: &HashMap<FormationId, Formation>,
    ) -> bool {
        let mut total_starting = 0;
        let mut total_current = 0;

        // Count unit casualties
        for unit_id in &self.assigned_units {
            if let Some(unit) = units.get(unit_id) {
                // Assume starting strength was 100%
                let starting = unit.size.typical_personnel();
                total_starting += starting;
                total_current += unit.strength.personnel;
            }
        }

        // Count formation casualties
        for formation_id in &self.assigned_formations {
            if let Some(formation) = formations.get(formation_id) {
                // Estimate starting strength based on formation size
                let starting = formation.size.typical_personnel() * formation.sub_formations.len() as u32;
                total_starting += starting;
                total_current += formation.total_personnel();
            }
        }

        if total_starting == 0 {
            return false; // No units assigned
        }

        let casualty_rate = 1.0 - (total_current as f32 / total_starting as f32);
        casualty_rate >= threshold
    }

    /// Execute a step for attack missions
    fn execute_attack_step(
        &mut self,
        units: &mut HashMap<UnitId, Unit>,
        formations: &mut HashMap<FormationId, Formation>,
    ) -> CombatResult<()> {
        // Move units toward target
        self.move_toward_target(units, formations)?;

        // Update progress based on proximity to target
        self.update_progress_by_proximity(units, formations);

        Ok(())
    }

    /// Execute a step for defend missions
    fn execute_defend_step(
        &mut self,
        _units: &mut HashMap<UnitId, Unit>,
        _formations: &mut HashMap<FormationId, Formation>,
    ) -> CombatResult<()> {
        // For defense, progress increases with time
        self.progress = (self.time_steps as f32 / self.max_time_steps as f32).min(1.0);

        Ok(())
    }

    /// Execute a step for reconnaissance missions
    fn execute_recon_step(
        &mut self,
        units: &mut HashMap<UnitId, Unit>,
        formations: &mut HashMap<FormationId, Formation>,
    ) -> CombatResult<()> {
        // Move units toward target
        self.move_toward_target(units, formations)?;

        // Update progress based on time spent in target area
        if self.check_reached_target(units, formations) {
            // Progress increases faster when in target area
            self.progress += 0.1;
            self.progress = self.progress.min(1.0);
        } else {
            // Slower progress when moving to target
            self.progress = (self.time_steps as f32 / self.max_time_steps as f32 * 0.5).min(0.5);
        }

        Ok(())
    }

    /// Execute a step for patrol missions
    fn execute_patrol_step(
        &mut self,
        units: &mut HashMap<UnitId, Unit>,
        formations: &mut HashMap<FormationId, Formation>,
    ) -> CombatResult<()> {
        // Move along patrol route
        if let Some(route) = &self.route {
            let waypoint_index = (self.time_steps as usize % route.waypoints.len()).min(route.waypoints.len() - 1);
            let current_waypoint = route.waypoints[waypoint_index];

            // Move toward current waypoint
            for unit_id in &self.assigned_units {
                if let Some(unit) = units.get_mut(unit_id) {
                    if let Some(unit_pos) = unit.position {
                        if unit_pos.distance_to(&current_waypoint) > 500.0 {
                            let _ = unit.move_to(current_waypoint); // Ignore errors
                        }
                    } else {
                        let _ = unit.move_to(current_waypoint); // Ignore errors
                    }
                }
            }

            for formation_id in &self.assigned_formations {
                if let Some(formation) = formations.get_mut(formation_id) {
                    if let Some(formation_pos) = formation.position {
                        if formation_pos.distance_to(&current_waypoint) > 500.0 {
                            let _ = formation.move_to(current_waypoint); // Ignore errors
                        }
                    } else {
                        let _ = formation.move_to(current_waypoint); // Ignore errors
                    }
                }
            }
        }

        // Progress based on time
        self.progress = (self.time_steps as f32 / self.max_time_steps as f32).min(1.0);

        Ok(())
    }

    /// Execute a step for transport missions
    fn execute_transport_step(
        &mut self,
        units: &mut HashMap<UnitId, Unit>,
        formations: &mut HashMap<FormationId, Formation>,
    ) -> CombatResult<()> {
        // Similar to attack, but with focus on movement
        self.move_toward_target(units, formations)?;

        // Update progress based on proximity to target
        self.update_progress_by_proximity(units, formations);

        Ok(())
    }

    /// Execute a step for supply missions
    fn execute_supply_step(
        &mut self,
        units: &mut HashMap<UnitId, Unit>,
        formations: &mut HashMap<FormationId, Formation>,
    ) -> CombatResult<()> {
        // Similar to transport
        self.execute_transport_step(units, formations)
    }

    /// Execute a step for ambush missions
    fn execute_ambush_step(
        &mut self,
        units: &mut HashMap<UnitId, Unit>,
        _formations: &mut HashMap<FormationId, Formation>,
    ) -> CombatResult<()> {
        // For ambush, units should stay in place
        // Progress increases slowly until target arrives (simulated by time)
        self.progress = (self.time_steps as f32 / self.max_time_steps as f32 * 0.9).min(0.9);

        // Once progress is high enough, the ambush is ready
        if self.progress > 0.8 {
            // In a real implementation, this would trigger when enemy units are detected
            // For now, just mark as successful after waiting
            for unit_id in &self.assigned_units {
                if let Some(unit) = units.get_mut(unit_id) {
                    // Improve unit's combat effectiveness for the ambush
                    unit.readiness = crate::core::types::Readiness::Excellent;
                }
            }
        }

        Ok(())
    }

    /// Execute a generic mission step
    fn execute_generic_step(
        &mut self,
        _units: &mut HashMap<UnitId, Unit>,
        _formations: &mut HashMap<FormationId, Formation>,
    ) -> CombatResult<()> {
        // Simple progress based on time
        self.progress = (self.time_steps as f32 / self.max_time_steps as f32).min(1.0);
        Ok(())
    }

    /// Move units toward target location or area
    fn move_toward_target(
        &mut self,
        units: &mut HashMap<UnitId, Unit>,
        formations: &mut HashMap<FormationId, Formation>,
    ) -> CombatResult<()> {
        let target_pos = if let Some(pos) = self.target_location {
            pos
        } else if let Some(area) = &self.target_area {
            area.center()
        } else {
            return Ok(());
        };

        // Move units toward target
        for unit_id in &self.assigned_units {
            if let Some(unit) = units.get_mut(unit_id) {
                let _ = unit.move_to(target_pos); // Ignore errors
            }
        }

        // Move formations toward target
        for formation_id in &self.assigned_formations {
            if let Some(formation) = formations.get_mut(formation_id) {
                let _ = formation.move_to(target_pos); // Ignore errors
            }
        }

        Ok(())
    }

    /// Update mission progress based on proximity to target
    fn update_progress_by_proximity(
        &mut self,
        units: &HashMap<UnitId, Unit>,
        formations: &HashMap<FormationId, Formation>,
    ) {
        let target_pos = if let Some(pos) = self.target_location {
            pos
        } else if let Some(area) = &self.target_area {
            area.center()
        } else {
            return;
        };

        // Find closest unit or formation to target
        let mut min_distance = f64::MAX;

        for unit_id in &self.assigned_units {
            if let Some(unit) = units.get(unit_id) {
                if let Some(unit_pos) = unit.position {
                    let distance = unit_pos.distance_to(&target_pos);
                    min_distance = min_distance.min(distance);
                }
            }
        }

        for formation_id in &self.assigned_formations {
            if let Some(formation) = formations.get(formation_id) {
                if let Some(formation_pos) = formation.position {
                    let distance = formation_pos.distance_to(&target_pos);
                    min_distance = min_distance.min(distance);
                }
            }
        }

        // Update progress based on distance (closer = more progress)
        if min_distance < 10000.0 { // 10km
            let distance_progress = 1.0 - (min_distance / 10000.0).min(1.0);
            self.progress = (0.8 * distance_progress as f64).max(self.progress as f64) as f32;

            // If very close, progress is almost complete
            if min_distance < 500.0 { // 500m
                self.progress = 0.9_f32.max(self.progress);
            }
        }
    }

    /// Generate an engagement from this mission
    pub fn generate_engagement(&self, damage_model: &DamageModel) -> Option<Engagement> {
        // Only generate engagements for combat missions
        if !matches!(self.mission_type, 
            MissionType::Attack | MissionType::Defend | 
            MissionType::Ambush | MissionType::Patrol) {
            return None;
        }

        // Need target location and assigned units/formations
        if (self.target_location.is_none() && self.target_area.is_none()) || 
           (self.assigned_units.is_empty() && self.assigned_formations.is_empty()) {
            return None;
        }

        // Create a new engagement
        let mut engagement = Engagement::new(
            format!("Engagement from {}", self.name),
            self.domain,
        ).with_damage_model(damage_model.clone());

        // Add units and formations
        for unit_id in &self.assigned_units {
            engagement = engagement.add_attacker_unit(unit_id.clone());
        }

        for formation_id in &self.assigned_formations {
            engagement = engagement.add_attacker_formation(formation_id.clone());
        }

        // Set location
        if let Some(pos) = self.target_location {
            engagement = engagement.with_location(pos);
        } else if let Some(area) = &self.target_area {
            engagement = engagement.with_location(area.center());
        }

        // Start the engagement
        engagement.start();

        Some(engagement)
    }
    
    /// Calculate the success probability of the mission
    pub fn calculate_success_probability(
        &self,
        units: &HashMap<UnitId, Unit>,
        formations: &HashMap<FormationId, Formation>,
    ) -> f32 {
        // Base probability
        let mut probability = 0.5;

        // Adjust based on mission progress
        probability += self.progress * 0.3;

        // Adjust based on unit strength and effectiveness
        let mut total_effectiveness = 0.0;
        let mut unit_count = 0;

        for unit_id in &self.assigned_units {
            if let Some(unit) = units.get(unit_id) {
                total_effectiveness += unit.combat_effectiveness();
                unit_count += 1;
            }
        }

        for formation_id in &self.assigned_formations {
            if let Some(formation) = formations.get(formation_id) {
                total_effectiveness += formation.combat_effectiveness();
                unit_count += 1;
            }
        }

        if unit_count > 0 {
            let avg_effectiveness = total_effectiveness / unit_count as f32;
            probability += (avg_effectiveness - 0.5) * 0.4;
        }

        // Mission-specific adjustments
        match self.mission_type {
            MissionType::Reconnaissance => {
                // Recon missions are generally easier
                probability += 0.1;
            }
            MissionType::Attack => {
                // Attack missions are harder
                probability -= 0.1;
            }
            MissionType::Ambush => {
                if self.progress > 0.8 {
                    // Ambushes are very effective when prepared
                    probability += 0.2;
                }
            }
            _ => {}
        }

        // Clamp to valid range
        probability.clamp(0.0, 1.0)
    }
}

/// Factory methods for creating common missions
pub mod factories {
    use super::*;
    
    /// Create an attack mission
    pub fn attack_mission(
        name: impl Into<String>,
        target_location: Position,
        target_area: GeoArea,
    ) -> Mission {
        Mission::new(name, MissionType::Attack, Objective::CapturePosition)
            .with_target_location(target_location)
            .with_target_area(target_area)
            .with_completion_criteria(CompletionCriteria::SecureObjective)
            .with_max_time_steps(15)
            .with_domain(Domain::Land)
    }
    
    /// Create a defend mission
    pub fn defend_mission(
        name: impl Into<String>,
        area: GeoArea,
    ) -> Mission {
        Mission::new(name, MissionType::Defend, Objective::HoldPosition)
            .with_target_area(area)
            .with_completion_criteria(CompletionCriteria::TimeElapsed(20))
            .with_max_time_steps(20)
            .with_domain(Domain::Land)
    }
    
    /// Create a reconnaissance mission
    pub fn recon_mission(
        name: impl Into<String>,
        target_area: GeoArea,
    ) -> Mission {
        Mission::new(name, MissionType::Reconnaissance, Objective::GatherIntel("Reconnaissance".to_string()))
            .with_target_area(target_area)
            .with_completion_criteria(CompletionCriteria::All(vec![
                CompletionCriteria::ReachTarget,
                CompletionCriteria::TimeElapsed(5)
            ]))
            .with_max_time_steps(12)
            .with_domain(Domain::Land)
    }

    /// Create a patrol mission
    pub fn patrol_mission(
        name: impl Into<String>,
        route: Route,
    ) -> Mission {
        Mission::new(name, MissionType::Patrol, Objective::SecureArea)
            .with_route(route)
            .with_completion_criteria(CompletionCriteria::TimeElapsed(24))
            .with_max_time_steps(24)
            .with_domain(Domain::Land)
    }

    /// Create an ambush mission
    pub fn ambush_mission(
        name: impl Into<String>,
        location: Position,
        area: GeoArea,
    ) -> Mission {
        Mission::new(name, MissionType::Ambush, Objective::DestroyTarget)
            .with_target_location(location)
            .with_target_area(area)
            .with_completion_criteria(CompletionCriteria::All(vec![
                CompletionCriteria::TimeElapsed(10),
                CompletionCriteria::EliminateTarget
            ]))
            .with_max_time_steps(20)
            .with_domain(Domain::Land)
    }


}