//! Combat simulation implementation for the FMUS-Combat library.
//!
//! This module provides simulation capabilities for running combat scenarios.

use std::collections::HashMap;
use std::time::{Duration, Instant};
use serde::{Deserialize, Serialize};
use rand::{Rng, SeedableRng};
use rand::rngs::StdRng;
use crate::core::types::{UnitId, FormationId, Domain};
use crate::core::config::CombatConfig;
use crate::core::errors::{CombatError, CombatResult};
use crate::forces::unit::Unit;
use crate::forces::formation::Formation;
use crate::combat::battle::{Battle, BattleOutcome};
use crate::combat::resolution::{CombatResolution, ResolutionMethod};
use crate::combat::damage::DamageModel;

/// Simulation type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SimulationType {
    /// Run a single simulation
    Single,
    /// Run multiple simulations with the same parameters
    Monte,
    /// Run sensitivity analysis by varying parameters
    Sensitivity,
}

/// Simulation parameters
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimulationParams {
    /// Type of simulation to run
    pub sim_type: SimulationType,
    
    /// Number of iterations for Monte Carlo or sensitivity analysis
    pub iterations: u32,
    
    /// Random seed for reproducibility (None = random)
    pub random_seed: Option<u64>,
    
    /// Maximum steps per simulation
    pub max_steps: u32,
    
    /// Parameters to vary in sensitivity analysis
    pub sensitivity_params: HashMap<String, (f32, f32)>,
    
    /// Whether to save detailed results
    pub save_details: bool,
}

impl Default for SimulationParams {
    fn default() -> Self {
        Self {
            sim_type: SimulationType::Single,
            iterations: 100,
            random_seed: None,
            max_steps: 100,
            sensitivity_params: HashMap::new(),
            save_details: false,
        }
    }
}

/// Result of a single simulation run
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimulationResult {
    /// Battle outcome
    pub outcome: BattleOutcome,
    
    /// Remaining side A units
    pub side_a_remaining: u32,
    
    /// Remaining side B units
    pub side_b_remaining: u32,
    
    /// Side A casualties
    pub side_a_casualties: u32,
    
    /// Side B casualties
    pub side_b_casualties: u32,
    
    /// Side A remaining combat power
    pub side_a_power: f32,
    
    /// Side B remaining combat power
    pub side_b_power: f32,
    
    /// Number of steps taken
    pub steps_taken: u32,
    
    /// Time elapsed in milliseconds
    pub elapsed_ms: u64,
}

/// Result of a multi-run simulation
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MultiSimulationResult {
    /// Number of simulations run
    pub iterations: u32,
    
    /// Number of side A victories
    pub side_a_victories: u32,
    
    /// Number of side B victories
    pub side_b_victories: u32,
    
    /// Number of stalemates
    pub stalemates: u32,
    
    /// Average side A casualties
    pub avg_side_a_casualties: f32,
    
    /// Average side B casualties
    pub avg_side_b_casualties: f32,
    
    /// Average side A remaining combat power
    pub avg_side_a_power: f32,
    
    /// Average side B remaining combat power
    pub avg_side_b_power: f32,
    
    /// Average steps taken
    pub avg_steps: f32,
    
    /// Average time elapsed in milliseconds
    pub avg_elapsed_ms: f32,
    
    /// Individual simulation results (if save_details is true)
    pub results: Vec<SimulationResult>,
}

/// Combat simulation system
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CombatSimulation {
    /// Simulation parameters
    pub params: SimulationParams,
    
    /// Combat resolution system
    pub resolution: CombatResolution,
    
    /// Combat configuration
    pub config: CombatConfig,
}

impl Default for CombatSimulation {
    fn default() -> Self {
        Self {
            params: SimulationParams::default(),
            resolution: CombatResolution::default(),
            config: CombatConfig::default(),
        }
    }
}

impl CombatSimulation {
    /// Create a new combat simulation system
    pub fn new() -> Self {
        Self::default()
    }
    
    /// Set the simulation parameters
    pub fn with_params(mut self, params: SimulationParams) -> Self {
        self.params = params;
        self
    }
    
    /// Set the resolution system
    pub fn with_resolution(mut self, resolution: CombatResolution) -> Self {
        self.resolution = resolution;
        self
    }
    
    /// Set the combat configuration
    pub fn with_config(mut self, config: CombatConfig) -> Self {
        self.config = config;
        self
    }
    
    /// Run a simulation
    pub fn run_simulation(
        &self,
        battle: &Battle,
        units: &HashMap<UnitId, Unit>,
        formations: &HashMap<FormationId, Formation>,
    ) -> CombatResult<MultiSimulationResult> {
        match self.params.sim_type {
            SimulationType::Single => {
                let result = self.run_single_simulation(battle, units, formations)?;
                
                // Convert to a multi result for consistent API
                Ok(MultiSimulationResult {
                    iterations: 1,
                    side_a_victories: if matches!(result.outcome, BattleOutcome::SideAVictory { .. }) { 1 } else { 0 },
                    side_b_victories: if matches!(result.outcome, BattleOutcome::SideBVictory { .. }) { 1 } else { 0 },
                    stalemates: if matches!(result.outcome, BattleOutcome::Stalemate) { 1 } else { 0 },
                    avg_side_a_casualties: result.side_a_casualties as f32,
                    avg_side_b_casualties: result.side_b_casualties as f32,
                    avg_side_a_power: result.side_a_power,
                    avg_side_b_power: result.side_b_power,
                    avg_steps: result.steps_taken as f32,
                    avg_elapsed_ms: result.elapsed_ms as f32,
                    results: if self.params.save_details { vec![result] } else { Vec::new() },
                })
            },
            SimulationType::Monte => {
                self.run_monte_carlo_simulation(battle, units, formations)
            },
            SimulationType::Sensitivity => {
                self.run_sensitivity_analysis(battle, units, formations)
            },
        }
    }
    
    /// Run a single simulation
    fn run_single_simulation(
        &self,
        battle: &Battle,
        units: &HashMap<UnitId, Unit>,
        formations: &HashMap<FormationId, Formation>,
    ) -> CombatResult<SimulationResult> {
        let start_time = Instant::now();
        
        // Clone the battle and forces
        let mut sim_battle = battle.clone();
        let mut sim_units = units.clone();
        let mut sim_formations = formations.clone();
        
        // Get initial force counts and power
        let (initial_side_a_count, initial_side_b_count) = self.count_forces(&sim_battle, &sim_units, &sim_formations);
        let (initial_side_a_power, initial_side_b_power) = self.calculate_powers(&sim_battle, &sim_units, &sim_formations);
        
        // Start the battle if not already started
        if sim_battle.status != crate::combat::battle::BattleStatus::InProgress {
            sim_battle.start();
        }
        
        // Run the simulation
        let mut steps = 0;
        let mut outcome = BattleOutcome::InProgress;
        
        while steps < self.params.max_steps {
            outcome = sim_battle.process_time_step(&mut sim_units, &mut sim_formations, &self.config)?;
            steps += 1;
            
            // Stop if battle is complete
            if !matches!(outcome, BattleOutcome::InProgress) {
                break;
            }
        }
        
        // Calculate final forces
        let (final_side_a_count, final_side_b_count) = self.count_forces(&sim_battle, &sim_units, &sim_formations);
        let (final_side_a_power, final_side_b_power) = self.calculate_powers(&sim_battle, &sim_units, &sim_formations);
        
        // Calculate casualties
        let side_a_casualties = initial_side_a_count.saturating_sub(final_side_a_count);
        let side_b_casualties = initial_side_b_count.saturating_sub(final_side_b_count);
        
        // Create result
        let result = SimulationResult {
            outcome,
            side_a_remaining: final_side_a_count,
            side_b_remaining: final_side_b_count,
            side_a_casualties,
            side_b_casualties,
            side_a_power: final_side_a_power,
            side_b_power: final_side_b_power,
            steps_taken: steps,
            elapsed_ms: start_time.elapsed().as_millis() as u64,
        };
        
        Ok(result)
    }
    
    /// Run a Monte Carlo simulation
    fn run_monte_carlo_simulation(
        &self,
        battle: &Battle,
        units: &HashMap<UnitId, Unit>,
        formations: &HashMap<FormationId, Formation>,
    ) -> CombatResult<MultiSimulationResult> {
        // Use the provided random seed or generate a new one
        let seed = self.params.random_seed.unwrap_or_else(|| {
            rand::thread_rng().gen()
        });
        
        let mut rng = StdRng::seed_from_u64(seed);
        let mut results = Vec::new();
        
        let mut side_a_victories = 0;
        let mut side_b_victories = 0;
        let mut stalemates = 0;
        
        let mut total_side_a_casualties = 0;
        let mut total_side_b_casualties = 0;
        let mut total_side_a_power = 0.0;
        let mut total_side_b_power = 0.0;
        let mut total_steps = 0;
        let mut total_elapsed_ms = 0;
        
        // Run multiple simulations
        for _ in 0..self.params.iterations {
            // Create a new config with a different seed for each iteration
            let mut iteration_config = self.config.clone();
            iteration_config.random_seed = Some(rng.gen());
            
            // Create a simulation with the new config
            let simulation = CombatSimulation {
                params: SimulationParams {
                    sim_type: SimulationType::Single,
                    ..self.params.clone()
                },
                resolution: self.resolution.clone(),
                config: iteration_config,
            };
            
            // Run a single simulation
            let result = simulation.run_single_simulation(battle, units, formations)?;
            
            // Update counters
            match result.outcome {
                BattleOutcome::SideAVictory { .. } => side_a_victories += 1,
                BattleOutcome::SideBVictory { .. } => side_b_victories += 1,
                BattleOutcome::Stalemate => stalemates += 1,
                BattleOutcome::InProgress => {}, // Should not happen
            }
            
            total_side_a_casualties += result.side_a_casualties;
            total_side_b_casualties += result.side_b_casualties;
            total_side_a_power += result.side_a_power;
            total_side_b_power += result.side_b_power;
            total_steps += result.steps_taken;
            total_elapsed_ms += result.elapsed_ms;
            
            // Save detailed results if requested
            if self.params.save_details {
                results.push(result);
            }
        }
        
        // Calculate averages
        let iterations = self.params.iterations;
        let iterations_f32 = iterations as f32;
        
        let multi_result = MultiSimulationResult {
            iterations,
            side_a_victories,
            side_b_victories,
            stalemates,
            avg_side_a_casualties: total_side_a_casualties as f32 / iterations_f32,
            avg_side_b_casualties: total_side_b_casualties as f32 / iterations_f32,
            avg_side_a_power: total_side_a_power / iterations_f32,
            avg_side_b_power: total_side_b_power / iterations_f32,
            avg_steps: total_steps as f32 / iterations_f32,
            avg_elapsed_ms: total_elapsed_ms as f32 / iterations_f32,
            results,
        };
        
        Ok(multi_result)
    }
    
    /// Run a sensitivity analysis
    fn run_sensitivity_analysis(
        &self,
        battle: &Battle,
        units: &HashMap<UnitId, Unit>,
        formations: &HashMap<FormationId, Formation>,
    ) -> CombatResult<MultiSimulationResult> {
        if self.params.sensitivity_params.is_empty() {
            return Err(CombatError::invalid_operation("No sensitivity parameters specified"));
        }
        
        // Use the provided random seed or generate a new one
        let seed = self.params.random_seed.unwrap_or_else(|| {
            rand::thread_rng().gen()
        });
        
        let mut rng = StdRng::seed_from_u64(seed);
        let mut results = Vec::new();
        
        let mut side_a_victories = 0;
        let mut side_b_victories = 0;
        let mut stalemates = 0;
        
        let mut total_side_a_casualties = 0;
        let mut total_side_b_casualties = 0;
        let mut total_side_a_power = 0.0;
        let mut total_side_b_power = 0.0;
        let mut total_steps = 0;
        let mut total_elapsed_ms = 0;
        
        // Run simulations with varied parameters
        for _ in 0..self.params.iterations {
            // Create a new config with varied parameters
            let mut iteration_config = self.config.clone();
            iteration_config.random_seed = Some(rng.gen());
            
            // Create a new resolution with varied parameters
            let mut resolution = self.resolution.clone();
            
            // Vary the parameters based on sensitivity params
            for (param_name, (min_value, max_value)) in &self.params.sensitivity_params {
                let value = min_value + (max_value - min_value) * rng.gen::<f32>();
                
                match param_name.as_str() {
                    "random_variation" => {
                        resolution.params.random_variation = value.clamp(0.0, 1.0);
                    },
                    "terrain_effect" => {
                        resolution.environment.insert("terrain".to_string(), value);
                    },
                    "weather_effect" => {
                        resolution.environment.insert("weather".to_string(), value);
                    },
                    "resolution_method" => {
                        // Value between 0 and 2 determines method
                        let method_value = (value * 3.0).floor() as u8;
                        resolution.params.method = match method_value {
                            0 => ResolutionMethod::Detailed,
                            1 => ResolutionMethod::Simplified,
                            _ => ResolutionMethod::Quick,
                        };
                    },
                    _ => {}, // Ignore unknown parameters
                }
            }
            
            // Create a simulation with the new config and resolution
            let simulation = CombatSimulation {
                params: SimulationParams {
                    sim_type: SimulationType::Single,
                    ..self.params.clone()
                },
                resolution,
                config: iteration_config,
            };
            
            // Run a single simulation
            let result = simulation.run_single_simulation(battle, units, formations)?;
            
            // Update counters
            match result.outcome {
                BattleOutcome::SideAVictory { .. } => side_a_victories += 1,
                BattleOutcome::SideBVictory { .. } => side_b_victories += 1,
                BattleOutcome::Stalemate => stalemates += 1,
                BattleOutcome::InProgress => {}, // Should not happen
            }
            
            total_side_a_casualties += result.side_a_casualties;
            total_side_b_casualties += result.side_b_casualties;
            total_side_a_power += result.side_a_power;
            total_side_b_power += result.side_b_power;
            total_steps += result.steps_taken;
            total_elapsed_ms += result.elapsed_ms;
            
            // Save detailed results if requested
            if self.params.save_details {
                results.push(result);
            }
        }
        
        // Calculate averages
        let iterations = self.params.iterations;
        let iterations_f32 = iterations as f32;
        
        let multi_result = MultiSimulationResult {
            iterations,
            side_a_victories,
            side_b_victories,
            stalemates,
            avg_side_a_casualties: total_side_a_casualties as f32 / iterations_f32,
            avg_side_b_casualties: total_side_b_casualties as f32 / iterations_f32,
            avg_side_a_power: total_side_a_power / iterations_f32,
            avg_side_b_power: total_side_b_power / iterations_f32,
            avg_steps: total_steps as f32 / iterations_f32,
            avg_elapsed_ms: total_elapsed_ms as f32 / iterations_f32,
            results,
        };
        
        Ok(multi_result)
    }
    
    /// Count forces in a battle
    fn count_forces(
        &self,
        battle: &Battle,
        units: &HashMap<UnitId, Unit>,
        formations: &HashMap<FormationId, Formation>,
    ) -> (u32, u32) {
        let mut side_a_count = 0;
        let mut side_b_count = 0;
        
        // Count side A units
        for unit_id in &battle.side_a_units {
            if let Some(unit) = units.get(unit_id) {
                side_a_count += unit.strength.personnel;
            }
        }
        
        // Count side A formations
        for formation_id in &battle.side_a_formations {
            if let Some(formation) = formations.get(formation_id) {
                side_a_count += formation.total_personnel();
            }
        }
        
        // Count side B units
        for unit_id in &battle.side_b_units {
            if let Some(unit) = units.get(unit_id) {
                side_b_count += unit.strength.personnel;
            }
        }
        
        // Count side B formations
        for formation_id in &battle.side_b_formations {
            if let Some(formation) = formations.get(formation_id) {
                side_b_count += formation.total_personnel();
            }
        }
        
        (side_a_count, side_b_count)
    }
    
    /// Calculate combat power for forces in a battle
    fn calculate_powers(
        &self,
        battle: &Battle,
        units: &HashMap<UnitId, Unit>,
        formations: &HashMap<FormationId, Formation>,
    ) -> (f32, f32) {
        let mut side_a_power = 0.0;
        let mut side_b_power = 0.0;
        
        // Calculate side A unit power
        for unit_id in &battle.side_a_units {
            if let Some(unit) = units.get(unit_id) {
                side_a_power += unit.combat_effectiveness() * unit.strength.effective_strength();
            }
        }
        
        // Calculate side A formation power
        for formation_id in &battle.side_a_formations {
            if let Some(formation) = formations.get(formation_id) {
                side_a_power += formation.combat_effectiveness() * formation.total_personnel() as f32 / 100.0;
            }
        }
        
        // Calculate side B unit power
        for unit_id in &battle.side_b_units {
            if let Some(unit) = units.get(unit_id) {
                side_b_power += unit.combat_effectiveness() * unit.strength.effective_strength();
            }
        }
        
        // Calculate side B formation power
        for formation_id in &battle.side_b_formations {
            if let Some(formation) = formations.get(formation_id) {
                side_b_power += formation.combat_effectiveness() * formation.total_personnel() as f32 / 100.0;
            }
        }
        
        (side_a_power, side_b_power)
    }
}

/// Factory methods for creating common simulation configurations
pub mod factories {
    use super::*;
    use crate::combat::resolution::factories as resolution_factories;
    
    /// Create a quick simulation for fast results
    pub fn quick_simulation() -> CombatSimulation {
        let params = SimulationParams {
            sim_type: SimulationType::Single,
            iterations: 1,
            random_seed: None,
            max_steps: 20,
            sensitivity_params: HashMap::new(),
            save_details: true,
        };
        
        CombatSimulation::new()
            .with_params(params)
            .with_resolution(resolution_factories::fast())
            .with_config(CombatConfig::default())
    }
    
    /// Create a monte carlo simulation for statistical analysis
    pub fn monte_carlo_simulation(iterations: u32) -> CombatSimulation {
        let params = SimulationParams {
            sim_type: SimulationType::Monte,
            iterations,
            random_seed: None,
            max_steps: 50,
            sensitivity_params: HashMap::new(),
            save_details: false,
        };
        
        CombatSimulation::new()
            .with_params(params)
            .with_resolution(resolution_factories::balanced())
            .with_config(CombatConfig::default())
    }
    
    /// Create a sensitivity analysis simulation
    pub fn sensitivity_simulation(iterations: u32) -> CombatSimulation {
        let mut sensitivity_params = HashMap::new();
        sensitivity_params.insert("random_variation".to_string(), (0.1, 0.4));
        sensitivity_params.insert("terrain_effect".to_string(), (0.5, 1.5));
        sensitivity_params.insert("weather_effect".to_string(), (0.5, 1.5));
        
        let params = SimulationParams {
            sim_type: SimulationType::Sensitivity,
            iterations,
            random_seed: None,
            max_steps: 50,
            sensitivity_params,
            save_details: false,
        };
        
        CombatSimulation::new()
            .with_params(params)
            .with_resolution(resolution_factories::high_detail())
            .with_config(CombatConfig::default())
    }
    
    /// Create a detailed simulation for accurate results
    pub fn detailed_simulation() -> CombatSimulation {
        let params = SimulationParams {
            sim_type: SimulationType::Single,
            iterations: 1,
            random_seed: None,
            max_steps: 100,
            sensitivity_params: HashMap::new(),
            save_details: true,
        };
        
        CombatSimulation::new()
            .with_params(params)
            .with_resolution(resolution_factories::high_detail())
            .with_config(CombatConfig::default())
    }
} 