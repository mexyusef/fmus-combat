//! Formation implementation for the FMUS-Combat library.
//!
//! This module defines the Formation type for organizing units.

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use rand::Rng;
use crate::core::types::{FormationId, UnitId, Domain, Capability};
use crate::core::units::{UnitSize, CommandLevel};
use crate::core::geo::{Position, Route};
use crate::core::errors::{CombatError, CombatResult};
use crate::forces::unit::Unit;
use crate::forces::command::CommandStructure;

/// A military formation composed of units
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Formation {
    /// Unique identifier for the formation
    pub id: FormationId,
    
    /// Name of the formation
    pub name: String,
    
    /// Units directly in this formation
    pub units: Vec<Unit>,
    
    /// Sub-formations within this formation
    pub sub_formations: Vec<Formation>,
    
    /// Command structure for this formation
    pub command_structure: Option<CommandStructure>,
    
    /// Size classification of this formation
    pub size: UnitSize,
    
    /// Current position (center of mass)
    pub position: Option<Position>,
    
    /// Current route if moving
    pub route: Option<Route>,
    
    /// Side or faction
    pub side: String,
    
    /// Additional metadata
    pub metadata: HashMap<String, String>,
}

impl Formation {
    /// Create a new Formation with minimal parameters
    pub fn new(name: impl Into<String>, size: UnitSize) -> Self {
        let name = name.into();
        let id = FormationId::new(format!("{}-{}", name.replace(" ", "-").to_lowercase(), rand::thread_rng().gen::<u32>()));
        
        Self {
            id,
            name,
            units: Vec::new(),
            sub_formations: Vec::new(),
            command_structure: None,
            size,
            position: None,
            route: None,
            side: "Blue".to_string(),
            metadata: HashMap::new(),
        }
    }
    
    /// Add a unit to this formation
    pub fn add_unit(mut self, unit: Unit) -> Self {
        // Update the unit's parent ID to this formation
        let mut unit = unit;
        unit.parent_id = Some(self.id.clone());
        
        self.units.push(unit);
        self
    }
    
    /// Add a sub-formation to this formation
    pub fn add_sub_formation(mut self, formation: Formation) -> Self {
        self.sub_formations.push(formation);
        self
    }
    
    /// Set the command structure
    pub fn with_command_structure(mut self, command_structure: CommandStructure) -> Self {
        self.command_structure = Some(command_structure);
        self
    }
    
    /// Set the position
    pub fn with_position(mut self, position: Position) -> Self {
        self.position = Some(position);
        self
    }
    
    /// Set the route
    pub fn with_route(mut self, route: Route) -> Self {
        self.route = Some(route);
        self
    }
    
    /// Set the side
    pub fn with_side(mut self, side: impl Into<String>) -> Self {
        self.side = side.into();
        self
    }
    
    /// Add metadata
    pub fn with_metadata(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.metadata.insert(key.into(), value.into());
        self
    }
    
    /// Get all units in this formation and sub-formations
    pub fn all_units(&self) -> Vec<&Unit> {
        let mut result = Vec::new();
        
        // Add units from this formation
        for unit in &self.units {
            result.push(unit);
        }
        
        // Add units from sub-formations
        for sub_formation in &self.sub_formations {
            result.extend(sub_formation.all_units());
        }
        
        result
    }
    
    /// Get unit by ID
    pub fn get_unit(&self, unit_id: &UnitId) -> Option<&Unit> {
        // Check units in this formation
        for unit in &self.units {
            if unit.id == *unit_id {
                return Some(unit);
            }
        }
        
        // Check units in sub-formations
        for sub_formation in &self.sub_formations {
            if let Some(unit) = sub_formation.get_unit(unit_id) {
                return Some(unit);
            }
        }
        
        None
    }
    
    /// Get unit by ID (mutable)
    pub fn get_unit_mut(&mut self, unit_id: &UnitId) -> Option<&mut Unit> {
        // Check units in this formation
        for unit in &mut self.units {
            if unit.id == *unit_id {
                return Some(unit);
            }
        }
        
        // Check units in sub-formations
        for sub_formation in &mut self.sub_formations {
            if let Some(unit) = sub_formation.get_unit_mut(unit_id) {
                return Some(unit);
            }
        }
        
        None
    }
    
    /// Get sub-formation by ID
    pub fn get_sub_formation(&self, formation_id: &FormationId) -> Option<&Formation> {
        // Check if the ID matches this formation
        if self.id == *formation_id {
            return Some(self);
        }
        
        // Check sub-formations
        for sub_formation in &self.sub_formations {
            if sub_formation.id == *formation_id {
                return Some(sub_formation);
            }
            
            // Recursively check deeper sub-formations
            if let Some(formation) = sub_formation.get_sub_formation(formation_id) {
                return Some(formation);
            }
        }
        
        None
    }
    
    /// Get sub-formation by ID (mutable)
    pub fn get_sub_formation_mut(&mut self, formation_id: &FormationId) -> Option<&mut Formation> {
        // Check if the ID matches this formation
        if self.id == *formation_id {
            return Some(self);
        }
        
        // Check sub-formations
        for sub_formation in &mut self.sub_formations {
            if sub_formation.id == *formation_id {
                return Some(sub_formation);
            }
            
            // Recursively check deeper sub-formations
            if let Some(formation) = sub_formation.get_sub_formation_mut(formation_id) {
                return Some(formation);
            }
        }
        
        None
    }
    
    /// Calculate the total number of personnel in this formation
    pub fn total_personnel(&self) -> u32 {
        let units_personnel: u32 = self.units.iter()
            .map(|u| u.strength.personnel)
            .sum();
        
        let sub_formations_personnel: u32 = self.sub_formations.iter()
            .map(|f| f.total_personnel())
            .sum();
        
        units_personnel + sub_formations_personnel
    }
    
    /// Calculate formation combat effectiveness as a weighted average
    pub fn combat_effectiveness(&self) -> f32 {
        let mut total_effectiveness = 0.0;
        let mut total_weight = 0.0;
        
        // Calculate weighted effectiveness of direct units
        for unit in &self.units {
            let unit_size_weight = unit.size.typical_personnel() as f32;
            let unit_effectiveness = unit.combat_effectiveness();
            
            total_effectiveness += unit_effectiveness * unit_size_weight;
            total_weight += unit_size_weight;
        }
        
        // Calculate weighted effectiveness of sub-formations
        for sub_formation in &self.sub_formations {
            let sub_formation_weight = sub_formation.total_personnel() as f32;
            let sub_formation_effectiveness = sub_formation.combat_effectiveness();
            
            total_effectiveness += sub_formation_effectiveness * sub_formation_weight;
            total_weight += sub_formation_weight;
        }
        
        // Calculate weighted average
        if total_weight > 0.0 {
            total_effectiveness / total_weight
        } else {
            0.0
        }
    }
    
    /// Calculate the combined capabilities of the formation
    pub fn capabilities(&self) -> HashMap<Domain, Vec<Capability>> {
        let mut result = HashMap::new();
        
        // Add capabilities from direct units
        for unit in &self.units {
            for capability in &unit.capabilities {
                result.entry(capability.domain)
                    .or_insert_with(Vec::new)
                    .push(capability.clone());
            }
        }
        
        // Add capabilities from sub-formations
        for sub_formation in &self.sub_formations {
            let sub_capabilities = sub_formation.capabilities();
            
            for (domain, capabilities) in sub_capabilities {
                result.entry(domain)
                    .or_insert_with(Vec::new)
                    .extend(capabilities);
            }
        }
        
        result
    }
    
    /// Move the formation to a new position
    pub fn move_to(&mut self, new_position: Position) -> CombatResult<()> {
        // Update formation position
        self.position = Some(new_position);
        
        // Calculate relative positions for units and sub-formations
        // In a real implementation, this would use tactical positioning
        // algorithms to determine proper unit placement
        
        // For now, just place units near the new position with small offsets
        let mut rng = rand::thread_rng();
        
        // Move direct units
        for unit in &mut self.units {
            let offset_lat = (rng.gen::<f64>() - 0.5) * 0.01; // About 1km offset
            let offset_lon = (rng.gen::<f64>() - 0.5) * 0.01;
            
            let unit_position = Position::new(
                new_position.lat + offset_lat,
                new_position.lon + offset_lon,
                new_position.alt,
            );
            
            unit.move_to(unit_position)?;
        }
        
        // Move sub-formations
        for sub_formation in &mut self.sub_formations {
            let offset_lat = (rng.gen::<f64>() - 0.5) * 0.02; // About 2km offset
            let offset_lon = (rng.gen::<f64>() - 0.5) * 0.02;
            
            let sub_formation_position = Position::new(
                new_position.lat + offset_lat,
                new_position.lon + offset_lon,
                new_position.alt,
            );
            
            sub_formation.move_to(sub_formation_position)?;
        }
        
        Ok(())
    }
    
    /// Set a route for the formation
    pub fn set_route(&mut self, route: Route) -> CombatResult<()> {
        self.route = Some(route);
        
        // If we have a position, move to the first waypoint
        if let Some(waypoint) = self.route.as_ref().and_then(|r| r.waypoints.first()) {
            self.move_to(*waypoint)?;
        }
        
        Ok(())
    }
    
    /// Clear the current route
    pub fn clear_route(&mut self) {
        self.route = None;
    }
    
    /// Move along route to the next waypoint
    pub fn advance_to_next_waypoint(&mut self) -> CombatResult<bool> {
        if let Some(route) = &self.route {
            if route.waypoints.len() <= 1 {
                return Ok(false); // No more waypoints
            }
            
            // Get current position index
            let current_position = self.position.ok_or_else(|| {
                CombatError::invalid_formation("Formation has no current position")
            })?;
            
            let mut current_index = 0;
            for (i, waypoint) in route.waypoints.iter().enumerate() {
                if waypoint.distance_to(&current_position) < 100.0 {
                    current_index = i;
                    break;
                }
            }
            
            // If we're at the last waypoint, we're done
            if current_index >= route.waypoints.len() - 1 {
                return Ok(false);
            }
            
            // Move to the next waypoint
            let next_waypoint = route.waypoints[current_index + 1];
            self.move_to(next_waypoint)?;
            
            Ok(true)
        } else {
            Ok(false) // No route set
        }
    }
    
    /// Calculate the command level of this formation
    pub fn command_level(&self) -> CommandLevel {
        CommandLevel::from_unit_size(self.size)
    }
}

/// Factory methods for creating common formations
pub mod factories {
    use super::*;
    use crate::forces::unit::factories as unit_factories;
    use crate::forces::command::CommandStructure;
    
    /// Create a standard infantry battalion
    pub fn infantry_battalion(name: impl Into<String>) -> Formation {
        let name = name.into();
        let mut formation = Formation::new(name, UnitSize::Battalion);
        
        // Add three infantry companies
        formation = formation
            .add_sub_formation(infantry_company("Alpha Company"))
            .add_sub_formation(infantry_company("Bravo Company"))
            .add_sub_formation(infantry_company("Charlie Company"));
        
        // Add headquarters unit
        let hq_unit = Unit::new("Battalion HQ", crate::core::types::UnitType::Command, UnitSize::Platoon)
            .with_strength(crate::core::types::UnitStrength::new(40))
            .with_training(crate::core::types::TrainingLevel::Veteran)
            .with_commanding_officer(crate::core::units::Rank::LieutenantColonel);
        
        formation = formation.add_unit(hq_unit);
        
        // Add command structure
        let command = CommandStructure::new("Battalion Command")
            .with_commanding_officer_rank(crate::core::units::Rank::LieutenantColonel);
        
        formation.with_command_structure(command)
    }
    
    /// Create a standard infantry company
    pub fn infantry_company(name: impl Into<String>) -> Formation {
        let name = name.into();
        let mut formation = Formation::new(name, UnitSize::Company);
        
        // Add three infantry platoons
        formation = formation
            .add_unit(unit_factories::infantry_platoon("1st Platoon"))
            .add_unit(unit_factories::infantry_platoon("2nd Platoon"))
            .add_unit(unit_factories::infantry_platoon("3rd Platoon"));
        
        // Add company HQ
        let hq_unit = Unit::new("Company HQ", crate::core::types::UnitType::Command, UnitSize::Squad)
            .with_strength(crate::core::types::UnitStrength::new(15))
            .with_training(crate::core::types::TrainingLevel::Veteran)
            .with_commanding_officer(crate::core::units::Rank::Captain);
        
        formation = formation.add_unit(hq_unit);
        
        // Add command structure
        let command = CommandStructure::new("Company Command")
            .with_commanding_officer_rank(crate::core::units::Rank::Captain);
        
        formation.with_command_structure(command)
    }
    
    /// Create a standard armor battalion
    pub fn armor_battalion(name: impl Into<String>) -> Formation {
        let name = name.into();
        let mut formation = Formation::new(name, UnitSize::Battalion);
        
        // Add two tank companies and one mechanized infantry company
        formation = formation
            .add_unit(unit_factories::armor_company("Alpha Company"))
            .add_unit(unit_factories::armor_company("Bravo Company"));
        
        // Add headquarters unit
        let hq_unit = Unit::new("Battalion HQ", crate::core::types::UnitType::Command, UnitSize::Platoon)
            .with_strength(crate::core::types::UnitStrength::new(35))
            .with_training(crate::core::types::TrainingLevel::Veteran)
            .with_commanding_officer(crate::core::units::Rank::LieutenantColonel);
        
        formation = formation.add_unit(hq_unit);
        
        // Add command structure
        let command = CommandStructure::new("Armor Battalion Command")
            .with_commanding_officer_rank(crate::core::units::Rank::LieutenantColonel);
        
        formation.with_command_structure(command)
    }
    
    /// Create a standard brigade
    pub fn brigade(name: impl Into<String>) -> Formation {
        let name = name.into();
        let mut formation = Formation::new(name, UnitSize::Brigade);
        
        // Add two infantry battalions, one armor battalion, and one artillery battalion
        formation = formation
            .add_sub_formation(infantry_battalion("1st Infantry Battalion"))
            .add_sub_formation(infantry_battalion("2nd Infantry Battalion"))
            .add_sub_formation(armor_battalion("1st Armor Battalion"));
        
        // Add artillery battery
        formation = formation.add_unit(unit_factories::artillery_battery("Brigade Artillery"));
        
        // Add headquarters unit
        let hq_unit = Unit::new("Brigade HQ", crate::core::types::UnitType::Command, UnitSize::Company)
            .with_strength(crate::core::types::UnitStrength::new(100))
            .with_training(crate::core::types::TrainingLevel::Veteran)
            .with_commanding_officer(crate::core::units::Rank::Colonel);
        
        formation = formation.add_unit(hq_unit);
        
        // Add command structure
        let command = CommandStructure::new("Brigade Command")
            .with_commanding_officer_rank(crate::core::units::Rank::Colonel);
        
        formation.with_command_structure(command)
    }

    /// Create a standard armor company formation
    pub fn armor_company(name: impl Into<String>) -> Formation {
        let name = name.into();
        let mut formation = Formation::new(name, UnitSize::Company);

        // Add armor units
        formation = formation
            .add_unit(unit_factories::armor_company("Alpha Company"))
            .add_unit(unit_factories::armor_company("Bravo Company"));

        formation
    }
}