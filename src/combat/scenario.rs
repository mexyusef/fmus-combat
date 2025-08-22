//! Scenario builder implementation for the FMUS-Combat library.
//!
//! This module provides capabilities for building and running combat scenarios.

use std::collections::HashMap;
use std::path::Path;
use serde::{Deserialize, Serialize};
use crate::core::types::{UnitId, FormationId, Side, Domain, StrategicObjective, EntityId};
use crate::core::geo::{Position, GeoArea};
use crate::core::config::CombatConfig;
use crate::core::errors::{CombatError, CombatResult};
use crate::forces::unit::Unit;
use crate::forces::formation::Formation;
use crate::combat::battle::{Battle, BattleParams, BattleCondition};
use crate::combat::mission::Mission;
use crate::core::types::{MissionType, Objective};
use crate::combat::simulation::{CombatSimulation, SimulationParams, MultiSimulationResult};

/// Environment condition options
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Weather {
    Clear,
    Cloudy,
    Rainy,
    Stormy,
    Foggy,
    Snowy,
}

impl Weather {
    /// Get the effectiveness multiplier for this weather
    pub fn multiplier(&self) -> f32 {
        match self {
            Weather::Clear => 1.0,
            Weather::Cloudy => 0.9,
            Weather::Rainy => 0.8,
            Weather::Stormy => 0.6,
            Weather::Foggy => 0.7,
            Weather::Snowy => 0.5,
        }
    }
}

/// Terrain type options
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Terrain {
    Plains,
    Forest,
    Hills,
    Mountains,
    Desert,
    Urban,
    Coastal,
    River,
    Jungle,
}

impl Terrain {
    /// Get the effectiveness multiplier for this terrain
    pub fn multiplier(&self) -> f32 {
        match self {
            Terrain::Plains => 1.0,
            Terrain::Forest => 0.8,
            Terrain::Hills => 0.85,
            Terrain::Mountains => 0.7,
            Terrain::Desert => 0.9,
            Terrain::Urban => 0.75,
            Terrain::Coastal => 0.95,
            Terrain::River => 0.8,
            Terrain::Jungle => 0.65,
        }
    }
    
    /// Get the movement multiplier for this terrain
    pub fn movement_multiplier(&self) -> f32 {
        match self {
            Terrain::Plains => 1.0,
            Terrain::Forest => 0.7,
            Terrain::Hills => 0.8,
            Terrain::Mountains => 0.5,
            Terrain::Desert => 0.9,
            Terrain::Urban => 0.6,
            Terrain::Coastal => 0.8,
            Terrain::River => 0.4,
            Terrain::Jungle => 0.5,
        }
    }
}

/// Time of day setting
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TimeOfDay {
    Dawn,
    Day,
    Dusk,
    Night,
}

impl TimeOfDay {
    /// Get the effectiveness multiplier for this time of day
    pub fn multiplier(&self) -> f32 {
        match self {
            TimeOfDay::Dawn => 0.9,
            TimeOfDay::Day => 1.0,
            TimeOfDay::Dusk => 0.9,
            TimeOfDay::Night => 0.7,
        }
    }
}

/// Scenario environment settings
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScenarioEnvironment {
    /// Weather conditions
    pub weather: Weather,
    
    /// Terrain type
    pub terrain: Terrain,
    
    /// Time of day
    pub time_of_day: TimeOfDay,
    
    /// Temperature in Celsius
    pub temperature: i8,
    
    /// Visibility in kilometers
    pub visibility: f32,
}

impl Default for ScenarioEnvironment {
    fn default() -> Self {
        Self {
            weather: Weather::Clear,
            terrain: Terrain::Plains,
            time_of_day: TimeOfDay::Day,
            temperature: 20,
            visibility: 10.0,
        }
    }
}

/// Victory conditions for a scenario
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VictoryConditions {
    /// Time limit in minutes
    pub time_limit: Option<u32>,
    
    /// Side A casualty threshold percentage
    pub side_a_casualty_threshold: Option<u8>,
    
    /// Side B casualty threshold percentage
    pub side_b_casualty_threshold: Option<u8>,
    
    /// Objectives that must be captured
    pub capture_objectives: Vec<String>,
    
    /// Objectives that must be held
    pub hold_objectives: Vec<String>,
    
    /// Strategic objective to achieve
    pub strategic_objective: Option<StrategicObjective>,
}

impl Default for VictoryConditions {
    fn default() -> Self {
        Self {
            time_limit: Some(60),
            side_a_casualty_threshold: Some(30),
            side_b_casualty_threshold: Some(30),
            capture_objectives: Vec::new(),
            hold_objectives: Vec::new(),
            strategic_objective: None,
        }
    }
}

/// Scenario description and configuration
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Scenario {
    /// Scenario name
    pub name: String,
    
    /// Scenario description
    pub description: String,
    
    /// Geographic area for the scenario
    pub area: GeoArea,
    
    /// Environment settings
    pub environment: ScenarioEnvironment,
    
    /// Victory conditions
    pub victory_conditions: VictoryConditions,
    
    /// Units participating in the scenario
    pub units: HashMap<UnitId, Unit>,
    
    /// Formations participating in the scenario
    pub formations: HashMap<FormationId, Formation>,
    
    /// The main battle
    pub battle: Battle,
    
    /// Missions for the scenario
    pub missions: Vec<Mission>,
    
    /// Combat configuration
    pub config: CombatConfig,
}

impl Default for Scenario {
    fn default() -> Self {
        Self {
            name: "New Scenario".to_string(),
            description: "A combat scenario".to_string(),
            area: GeoArea::new(0.0, 0.0, 1.0, 1.0),
            environment: ScenarioEnvironment::default(),
            victory_conditions: VictoryConditions::default(),
            units: HashMap::new(),
            formations: HashMap::new(),
            battle: Battle::default(),
            missions: Vec::new(),
            config: CombatConfig::default(),
        }
    }
}

impl Scenario {
    /// Create a new empty scenario
    pub fn new(name: &str, description: &str) -> Self {
        Self {
            name: name.to_string(),
            description: description.to_string(),
            ..Default::default()
        }
    }
    
    /// Set the geographic area
    pub fn with_area(mut self, area: GeoArea) -> Self {
        self.area = area;
        self
    }
    
    /// Set the environment settings
    pub fn with_environment(mut self, environment: ScenarioEnvironment) -> Self {
        self.environment = environment;
        self
    }
    
    /// Set the victory conditions
    pub fn with_victory_conditions(mut self, victory_conditions: VictoryConditions) -> Self {
        self.victory_conditions = victory_conditions;
        self
    }
    
    /// Add a unit to the scenario
    pub fn add_unit(&mut self, unit: Unit) -> &mut Self {
        let id = unit.id.clone();
        self.units.insert(id, unit);
        self
    }
    
    /// Add a formation to the scenario
    pub fn add_formation(&mut self, formation: Formation) -> &mut Self {
        let id = formation.id.clone();
        self.formations.insert(id, formation);
        self
    }
    
    /// Set the battle parameters
    pub fn with_battle(mut self, battle: Battle) -> Self {
        self.battle = battle;
        self
    }
    
    /// Add a mission to the scenario
    pub fn add_mission(&mut self, mission: Mission) -> &mut Self {
        self.missions.push(mission);
        self
    }
    
    /// Set the combat configuration
    pub fn with_config(mut self, config: CombatConfig) -> Self {
        self.config = config;
        self
    }
    
    /// Save the scenario to a file
    pub fn save<P: AsRef<Path>>(&self, path: P) -> CombatResult<()> {
        let file = std::fs::File::create(path)
            .map_err(|e| CombatError::io_error(&format!("Failed to create scenario file: {}", e)))?;
        
        serde_json::to_writer_pretty(file, self)
            .map_err(|e| CombatError::serialization_error(&format!("Failed to serialize scenario: {}", e)))?;
        
        Ok(())
    }
    
    /// Load a scenario from a file
    pub fn load<P: AsRef<Path>>(path: P) -> CombatResult<Self> {
        let file = std::fs::File::open(path)
            .map_err(|e| CombatError::io_error(&format!("Failed to open scenario file: {}", e)))?;
        
        let scenario = serde_json::from_reader(file)
            .map_err(|e| CombatError::serialization_error(&format!("Failed to deserialize scenario: {}", e)))?;
        
        Ok(scenario)
    }
    
    /// Run this scenario
    pub fn run(&self) -> CombatResult<MultiSimulationResult> {
        let simulation = CombatSimulation::new()
            .with_config(self.config.clone());
        
        simulation.run_simulation(&self.battle, &self.units, &self.formations)
    }
}

/// Builder for creating simple scenarios
pub struct ScenarioBuilder {
    /// The scenario being built
    scenario: Scenario,
    
    /// Next unit ID
    next_unit_id: u32,
    
    /// Next formation ID
    next_formation_id: u32,
    
    /// Next mission ID
    next_mission_id: u32,
}

impl ScenarioBuilder {
    /// Create a new scenario builder
    pub fn new(name: &str, description: &str) -> Self {
        Self {
            scenario: Scenario::new(name, description),
            next_unit_id: 1,
            next_formation_id: 1,
            next_mission_id: 1,
        }
    }
    
    /// Set the geographic area
    pub fn with_area(mut self, area: GeoArea) -> Self {
        self.scenario = self.scenario.with_area(area);
        self
    }
    
    /// Set the environment settings
    pub fn with_environment(mut self, environment: ScenarioEnvironment) -> Self {
        self.scenario = self.scenario.with_environment(environment);
        self
    }
    
    /// Set specific weather
    pub fn with_weather(mut self, weather: Weather) -> Self {
        self.scenario.environment.weather = weather;
        self
    }
    
    /// Set specific terrain
    pub fn with_terrain(mut self, terrain: Terrain) -> Self {
        self.scenario.environment.terrain = terrain;
        self
    }
    
    /// Set specific time of day
    pub fn with_time_of_day(mut self, time_of_day: TimeOfDay) -> Self {
        self.scenario.environment.time_of_day = time_of_day;
        self
    }
    
    /// Set the victory conditions
    pub fn with_victory_conditions(mut self, victory_conditions: VictoryConditions) -> Self {
        self.scenario = self.scenario.with_victory_conditions(victory_conditions);
        self
    }
    
    /// Add a unit to the scenario
    pub fn add_unit(mut self, mut unit: Unit, side: Side) -> Self {
        // Assign an ID if none exists
        if unit.id.0 == "0" {
            unit.id = EntityId::new(format!("unit-{}", self.next_unit_id));
            self.next_unit_id += 1;
        }
        
        // Add to the correct side in the battle
        match side {
            Side::SideA => self.scenario.battle.side_a_units.push(unit.id.clone()),
            Side::SideB => self.scenario.battle.side_b_units.push(unit.id.clone()),
            Side::Blue => self.scenario.battle.side_a_units.push(unit.id.clone()),
            Side::Red => self.scenario.battle.side_b_units.push(unit.id.clone()),
            Side::Green => self.scenario.battle.side_a_units.push(unit.id.clone()),
            Side::White => self.scenario.battle.side_a_units.push(unit.id.clone()),
        }
        
        self.scenario.add_unit(unit);
        self
    }
    
    /// Add a formation to the scenario
    pub fn add_formation(mut self, mut formation: Formation, side: Side) -> Self {
        // Assign an ID if none exists
        if formation.id.0 == "0" {
            formation.id = EntityId::new(format!("formation-{}", self.next_formation_id));
            self.next_formation_id += 1;
        }
        
        // Add to the correct side in the battle
        match side {
            Side::SideA => self.scenario.battle.side_a_formations.push(formation.id.clone()),
            Side::SideB => self.scenario.battle.side_b_formations.push(formation.id.clone()),
            Side::Blue => self.scenario.battle.side_a_formations.push(formation.id.clone()),
            Side::Red => self.scenario.battle.side_b_formations.push(formation.id.clone()),
            Side::Green => self.scenario.battle.side_a_formations.push(formation.id.clone()),
            Side::White => self.scenario.battle.side_a_formations.push(formation.id.clone()),
        }
        
        self.scenario.add_formation(formation);
        self
    }
    
    /// Add a mission to the scenario
    pub fn add_mission(mut self, mut mission: Mission) -> Self {
        // Assign an ID if none exists
        if mission.id.0 == "0" {
            mission.id = EntityId::new(format!("mission-{}", self.next_mission_id));
            self.next_mission_id += 1;
        }
        
        self.scenario.add_mission(mission);
        self
    }
    
    /// Set the combat configuration
    pub fn with_config(mut self, config: CombatConfig) -> Self {
        self.scenario = self.scenario.with_config(config);
        self
    }
    
    /// Set battle parameters
    pub fn with_battle_params(mut self, params: BattleParams) -> Self {
        self.scenario.battle.params = params;
        self
    }
    
    /// Add environmental effect to battle
    pub fn add_battle_condition(mut self, condition: BattleCondition) -> Self {
        self.scenario.battle.conditions.push(condition);
        self
    }
    
    /// Build the final scenario
    pub fn build(self) -> Scenario {
        self.scenario
    }
}

/// Factory methods for creating common scenarios
pub mod factories {
    use super::*;
    use crate::core::types::{UnitId, FormationId, Side, StrategicObjective, MissionType, Objective, ObjectiveType};
    use crate::core::types::TimeOfDay as CoreTimeOfDay;
    use crate::forces::unit::factories as unit_factories;
    use crate::forces::formation::factories as formation_factories;
    use crate::combat::mission::factories as mission_factories;

    /// Create a simple meeting engagement scenario
    pub fn meeting_engagement() -> Scenario {
        let area = GeoArea::new(30.0, 30.0, 31.0, 31.0);
        
        let mut builder = ScenarioBuilder::new(
            "Meeting Engagement",
            "Two forces encounter each other in open terrain",
        ).with_area(area)
         .with_weather(Weather::Clear)
         .with_terrain(Terrain::Plains)
         .with_time_of_day(TimeOfDay::Day);
        
        // Add side A units
        let infantry_battalion = formation_factories::infantry_battalion("1st Infantry Battalion");
        
        let armor_company = formation_factories::armor_company("1st Armor Company");
        
        // Add side B units
        let enemy_infantry_battalion = formation_factories::infantry_battalion("Enemy 1st Infantry Battalion");
        
        let enemy_armor_company = formation_factories::armor_company("Enemy 1st Armor Company");
        
        // Add units to the scenario
        builder = builder.add_formation(infantry_battalion, Side::SideA)
                         .add_formation(armor_company, Side::SideA)
                         .add_formation(enemy_infantry_battalion, Side::SideB)
                         .add_formation(enemy_armor_company, Side::SideB);
        
        // Create attack mission
        let objective = Objective::new(
            ObjectiveType::Capture,
            "Capture Crossroads".to_string(),
            Position::new(30.5, 30.5, 0.0),
        );

        let target_area = GeoArea::new(30.4, 30.4, 30.6, 30.6);
        let attack_mission = mission_factories::attack_mission(
            "Attack Mission",
            Position::new(30.5, 30.5, 0.0),
            target_area,
        );
        
        // Create defend mission
        let defend_objective = Objective::new(
            ObjectiveType::Hold,
            "Defend Crossroads".to_string(),
            Position::new(30.5, 30.5, 0.0),
        );

        let defend_area = GeoArea::new(30.4, 30.4, 30.6, 30.6);
        let defend_mission = mission_factories::defend_mission(
            "Defend Mission",
            defend_area,
        );
        
        // Add missions
        builder = builder.add_mission(attack_mission)
                         .add_mission(defend_mission);
        
        // Set victory conditions
        let victory_conditions = VictoryConditions {
            time_limit: Some(120),
            side_a_casualty_threshold: Some(50),
            side_b_casualty_threshold: Some(50),
            capture_objectives: vec!["Capture Crossroads".to_string()],
            hold_objectives: vec![],
            strategic_objective: Some(StrategicObjective::TerritoryControl),
        };
        
        builder = builder.with_victory_conditions(victory_conditions);
        
        // Build and return the scenario
        builder.build()
    }
    
    /// Create a defensive scenario
    pub fn defensive_scenario() -> Scenario {
        let area = GeoArea::new(35.0, 35.0, 36.0, 36.0);
        
        let mut builder = ScenarioBuilder::new(
            "Defensive Battle",
            "Defenders must hold against a superior attacking force",
        ).with_area(area)
         .with_weather(Weather::Rainy)
         .with_terrain(Terrain::Hills)
         .with_time_of_day(TimeOfDay::Dusk);
        
        // Add defending forces (side A)
        let infantry_battalion = formation_factories::infantry_battalion("1st Infantry Battalion");
        
        let artillery_battery = unit_factories::artillery_battery("1st Artillery Battery");
        
        // Add attacking forces (side B)
        let enemy_infantry_battalion1 = formation_factories::infantry_battalion("Enemy 1st Infantry Battalion");
        
        let enemy_infantry_battalion2 = formation_factories::infantry_battalion("Enemy 2nd Infantry Battalion");
        
        let enemy_armor_battalion = formation_factories::armor_battalion("Enemy 1st Armor Battalion");
        
        // Add units to the scenario
        builder = builder.add_formation(infantry_battalion, Side::SideA)
                         .add_unit(artillery_battery, Side::SideA)
                         .add_formation(enemy_infantry_battalion1, Side::SideB)
                         .add_formation(enemy_infantry_battalion2, Side::SideB)
                         .add_formation(enemy_armor_battalion, Side::SideB);
        
        // Create defend mission
        let defend_objective = Objective::new(
            ObjectiveType::Hold,
            "Defend Hill 101".to_string(),
            Position::new(35.5, 35.5, 0.0),
        );

        let area = GeoArea::new(35.4, 35.4, 35.6, 35.6);
        let defend_mission = mission_factories::defend_mission(
            "Defend Hill 101",
            area,
        );
        
        // Create attack mission
        let attack_objective = Objective::new(
            ObjectiveType::Capture,
            "Capture Hill 101".to_string(),
            Position::new(35.5, 35.5, 0.0),
        );

        let target_area = GeoArea::new(35.4, 35.4, 35.6, 35.6);
        let attack_mission = mission_factories::attack_mission(
            "Attack Hill 101",
            Position::new(35.5, 35.5, 0.0),
            target_area,
        );
        
        // Add missions
        builder = builder.add_mission(defend_mission)
                         .add_mission(attack_mission);
        
        // Set victory conditions
        let victory_conditions = VictoryConditions {
            time_limit: Some(180),
            side_a_casualty_threshold: Some(70),
            side_b_casualty_threshold: Some(30),
            capture_objectives: vec![],
            hold_objectives: vec!["Defend Hill 101".to_string()],
            strategic_objective: Some(StrategicObjective::DefendPosition),
        };
        
        builder = builder.with_victory_conditions(victory_conditions);
        
        // Add environmental conditions
        builder = builder.add_battle_condition(BattleCondition::new(
            "Muddy Ground",
            0.7, // Visibility
            1.3, // Terrain difficulty
        ));
        
        // Build and return the scenario
        builder.build()
    }
    
    /// Create an urban combat scenario
    pub fn urban_combat() -> Scenario {
        let area = GeoArea::new(40.0, 40.0, 40.5, 40.5);
        
        let mut builder = ScenarioBuilder::new(
            "Urban Combat",
            "Combat in a built-up urban area",
        ).with_area(area)
         .with_weather(Weather::Clear)
         .with_terrain(Terrain::Urban)
         .with_time_of_day(TimeOfDay::Day);
        
        // Add side A units (attacking)
        let infantry_battalion = formation_factories::infantry_battalion("1st Infantry Battalion");
        
        let special_forces = unit_factories::special_forces_team("Special Forces Team Alpha");
        
        // Add side B units (defending)
        let enemy_infantry_company1 = unit_factories::infantry_company("Enemy 1st Infantry Company");
        
        let enemy_infantry_company2 = unit_factories::infantry_company("Enemy 2nd Infantry Company");
        
        let enemy_infantry_company3 = unit_factories::infantry_company("Enemy 3rd Infantry Company");
        
        // Add units to the scenario
        builder = builder.add_formation(infantry_battalion, Side::SideA)
                         .add_unit(special_forces, Side::SideA)
                         .add_unit(enemy_infantry_company1, Side::SideB)
                         .add_unit(enemy_infantry_company2, Side::SideB)
                         .add_unit(enemy_infantry_company3, Side::SideB);
        
        // Create recon mission
        let recon_objective = Objective::new(
            ObjectiveType::Recon,
            "Recon City Center".to_string(),
            Position::new(40.25, 40.25, 0.0),
        );

        let recon_area = GeoArea::new(40.2, 40.2, 40.3, 40.3);
        let recon_mission = mission_factories::recon_mission(
            "Recon Mission",
            recon_area,
        );
        
        // Create attack mission
        let attack_objective = Objective::new(
            ObjectiveType::Capture,
            "Secure City Center".to_string(),
            Position::new(40.3, 40.3, 0.0),
        );

        let attack_area = GeoArea::new(40.25, 40.25, 40.35, 40.35);
        let attack_mission = mission_factories::attack_mission(
            "Attack City Center",
            Position::new(40.3, 40.3, 0.0),
            attack_area,
        );
        
        // Create defend mission
        let defend_objective = Objective::new(
            ObjectiveType::Hold,
            "Defend City Center".to_string(),
            Position::new(40.3, 40.3, 0.0),
        );

        let defend_area = GeoArea::new(40.25, 40.25, 40.35, 40.35);
        let defend_mission = mission_factories::defend_mission(
            "Defend City Center",
            defend_area,
        );
        
        // Add missions
        builder = builder.add_mission(recon_mission)
                         .add_mission(attack_mission)
                         .add_mission(defend_mission);
        
        // Set victory conditions
        let victory_conditions = VictoryConditions {
            time_limit: Some(240),
            side_a_casualty_threshold: Some(40),
            side_b_casualty_threshold: Some(60),
            capture_objectives: vec!["Secure City Center".to_string()],
            hold_objectives: vec![],
            strategic_objective: Some(StrategicObjective::CaptureObjective),
        };
        
        builder = builder.with_victory_conditions(victory_conditions);
        
        // Add environmental conditions
        builder = builder.add_battle_condition(BattleCondition::new(
            "Urban Concealment",
            0.8, // Multiplier (reduced visibility)
            1.0, // Terrain difficulty
        ));
        
        builder = builder.add_battle_condition(BattleCondition::new(
            "Civilian Presence",
            0.7, // Multiplier
            1.2, // Terrain difficulty
        ));
        
        // Build and return the scenario
        builder.build()
    }
} 