//! Unit implementation for the FMUS-Combat library.
//!
//! This module defines the base Unit type for military units.

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use rand::Rng;
use crate::core::types::{UnitId, UnitType, UnitStrength, Readiness, Morale, TrainingLevel, Experience, Equipment, Capability};
use crate::core::units::{UnitSize, SymbolModifier, Rank};
use crate::core::geo::Position;
use crate::core::errors::{CombatError, CombatResult};

/// A military unit
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Unit {
    /// Unique identifier for the unit
    pub id: UnitId,
    
    /// Name of the unit
    pub name: String,
    
    /// Type of unit
    pub unit_type: UnitType,
    
    /// Size of the unit (platoon, company, etc.)
    pub size: UnitSize,
    
    /// Personnel strength
    pub strength: UnitStrength,
    
    /// Readiness level
    pub readiness: Readiness,
    
    /// Morale level
    pub morale: Morale,
    
    /// Equipment assigned to the unit
    pub equipment: Vec<Equipment>,
    
    /// Special capabilities of the unit
    pub capabilities: Vec<Capability>,
    
    /// Training level
    pub training: TrainingLevel,
    
    /// Combat experience
    pub experience: Experience,
    
    /// Current position
    pub position: Option<Position>,
    
    /// Symbol modifiers for map display
    pub modifiers: Vec<SymbolModifier>,
    
    /// Commanding officer rank
    pub commanding_officer: Option<Rank>,
    
    /// Additional attributes
    pub attributes: HashMap<String, String>,
    
    /// Parent unit ID
    pub parent_id: Option<UnitId>,
}

impl Unit {
    /// Create a new unit with minimal parameters
    pub fn new(name: impl Into<String>, unit_type: UnitType, size: UnitSize) -> Self {
        let name = name.into();
        let id = UnitId::new(format!("{}-{}", name.replace(" ", "-").to_lowercase(), rand::thread_rng().gen::<u32>()));
        
        Self {
            id,
            name,
            unit_type,
            size,
            strength: UnitStrength::new(size.typical_personnel()),
            readiness: Readiness::Medium,
            morale: Morale::Average,
            equipment: Vec::new(),
            capabilities: Vec::new(),
            training: TrainingLevel::Regular,
            experience: Experience::None,
            position: None,
            modifiers: Vec::new(),
            commanding_officer: None,
            attributes: HashMap::new(),
            parent_id: None,
        }
    }
    
    /// Create a fully configured unit
    pub fn new_full(
        name: impl Into<String>,
        unit_type: UnitType,
        size: UnitSize,
        strength: UnitStrength,
        readiness: Readiness,
        morale: Morale,
        equipment: Vec<Equipment>,
        capabilities: Vec<Capability>,
        training: TrainingLevel,
        experience: Experience,
        position: Option<Position>,
    ) -> Self {
        let name = name.into();
        let id = UnitId::new(format!("{}-{}", name.replace(" ", "-").to_lowercase(), rand::thread_rng().gen::<u32>()));
        
        Self {
            id,
            name,
            unit_type,
            size,
            strength,
            readiness,
            morale,
            equipment,
            capabilities,
            training,
            experience,
            position,
            modifiers: Vec::new(),
            commanding_officer: None,
            attributes: HashMap::new(),
            parent_id: None,
        }
    }
    
    /// Set the unit's strength
    pub fn with_strength(mut self, strength: UnitStrength) -> Self {
        self.strength = strength;
        self
    }
    
    /// Set the unit's readiness
    pub fn with_readiness(mut self, readiness: Readiness) -> Self {
        self.readiness = readiness;
        self
    }
    
    /// Set the unit's morale
    pub fn with_morale(mut self, morale: Morale) -> Self {
        self.morale = morale;
        self
    }
    
    /// Add equipment to the unit
    pub fn with_equipment(mut self, equipment: Vec<Equipment>) -> Self {
        self.equipment = equipment;
        self
    }
    
    /// Add a single piece of equipment
    pub fn add_equipment(mut self, equipment: Equipment) -> Self {
        self.equipment.push(equipment);
        self
    }
    
    /// Add capabilities to the unit
    pub fn with_capabilities(mut self, capabilities: Vec<Capability>) -> Self {
        self.capabilities = capabilities;
        self
    }
    
    /// Add a single capability
    pub fn add_capability(mut self, capability: Capability) -> Self {
        self.capabilities.push(capability);
        self
    }
    
    /// Set the unit's training level
    pub fn with_training(mut self, training: TrainingLevel) -> Self {
        self.training = training;
        self
    }
    
    /// Set the unit's experience level
    pub fn with_experience(mut self, experience: Experience) -> Self {
        self.experience = experience;
        self
    }
    
    /// Set the unit's position
    pub fn with_position(mut self, position: Position) -> Self {
        self.position = Some(position);
        self
    }
    
    /// Add a modifier to the unit
    pub fn add_modifier(mut self, modifier: SymbolModifier) -> Self {
        self.modifiers.push(modifier);
        self
    }
    
    /// Set the commanding officer rank
    pub fn with_commanding_officer(mut self, rank: Rank) -> Self {
        self.commanding_officer = Some(rank);
        self
    }
    
    /// Add an attribute to the unit
    pub fn with_attribute(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.attributes.insert(key.into(), value.into());
        self
    }
    
    /// Set the parent unit ID
    pub fn with_parent(mut self, parent_id: UnitId) -> Self {
        self.parent_id = Some(parent_id);
        self
    }
    
    /// Calculate the unit's combat effectiveness as a multiplier
    pub fn combat_effectiveness(&self) -> f32 {
        let strength_factor = self.strength.effective_strength() / self.size.typical_personnel() as f32;
        let readiness_factor = self.readiness.as_multiplier();
        let morale_factor = self.morale.as_multiplier();
        let training_factor = self.training.as_multiplier();
        let experience_factor = self.experience.as_multiplier();
        
        // Calculate equipment effectiveness
        let equipment_factor = if self.equipment.is_empty() {
            0.5 // Penalize units with no equipment
        } else {
            let total_effectiveness: f32 = self.equipment.iter()
                .map(|e| e.effective_quantity())
                .sum();
            
            // Normalize based on expected equipment for unit size
            let expected_equipment = self.size.typical_personnel() as f32 * 0.5;
            (total_effectiveness / expected_equipment).min(1.5)
        };
        
        // Calculate final effectiveness, clamped to reasonable range
        (strength_factor * readiness_factor * morale_factor * training_factor * 
         experience_factor * equipment_factor).clamp(0.1, 2.0)
    }
    
    /// Take damage and reduce strength
    pub fn take_damage(&mut self, casualties: u32, equipment_loss: f32) -> CombatResult<()> {
        // Ensure casualties don't exceed current strength
        let actual_casualties = casualties.min(self.strength.personnel);
        
        // Update strength
        self.strength.personnel -= actual_casualties;
        
        // If casualties exceed 20% of original strength, reduce morale
        let casualty_percentage = actual_casualties as f32 / self.size.typical_personnel() as f32;
        if casualty_percentage > 0.2 {
            self.morale = match self.morale {
                Morale::Excellent => Morale::Good,
                Morale::Good => Morale::Average,
                Morale::Average => Morale::Poor,
                Morale::Poor => Morale::VeryLow,
                Morale::VeryLow | Morale::Broken => Morale::Broken,
            };
        }
        
        // If casualties exceed 50% of original strength, add Reduced modifier
        if casualty_percentage > 0.5 && !self.modifiers.contains(&SymbolModifier::Reduced) {
            self.modifiers.push(SymbolModifier::Reduced);
        }
        
        // If casualties exceed 80% of original strength, add Destroyed modifier
        if casualty_percentage > 0.8 && !self.modifiers.contains(&SymbolModifier::Destroyed) {
            self.modifiers.push(SymbolModifier::Destroyed);
        }
        
        // Apply equipment losses
        for equipment in &mut self.equipment {
            equipment.operational = (equipment.operational - equipment_loss).max(0.0);
        }
        
        Ok(())
    }
    
    /// Recover strength and readiness over time
    pub fn recover(&mut self, personnel_replacements: u32, equipment_replacements: f32) -> CombatResult<()> {
        // Add replacement personnel, up to original size
        let max_personnel = self.size.typical_personnel();
        self.strength.personnel = (self.strength.personnel + personnel_replacements).min(max_personnel);
        
        // If strength recovers above 50%, remove Reduced modifier
        if self.strength.personnel as f32 / max_personnel as f32 > 0.5 {
            self.modifiers.retain(|&m| m != SymbolModifier::Reduced);
        }
        
        // If strength recovers above 20%, remove Destroyed modifier
        if self.strength.personnel as f32 / max_personnel as f32 > 0.2 {
            self.modifiers.retain(|&m| m != SymbolModifier::Destroyed);
        }
        
        // Repair equipment
        for equipment in &mut self.equipment {
            equipment.operational = (equipment.operational + equipment_replacements).min(1.0);
        }
        
        Ok(())
    }
    
    /// Move the unit to a new position
    pub fn move_to(&mut self, new_position: Position) -> CombatResult<()> {
        self.position = Some(new_position);
        Ok(())
    }
    
    /// Get the distance to another unit in meters
    pub fn distance_to(&self, other: &Unit) -> CombatResult<Option<f64>> {
        match (self.position, other.position) {
            (Some(pos1), Some(pos2)) => Ok(Some(pos1.distance_to(&pos2))),
            _ => Ok(None),
        }
    }

    /// Improve unit morale
    pub fn improve_morale(&mut self) -> CombatResult<()> {
        self.morale = match self.morale {
            Morale::Broken => Morale::VeryLow,
            Morale::VeryLow => Morale::Poor,
            Morale::Poor => Morale::Average,
            Morale::Average => Morale::Good,
            Morale::Good => Morale::Excellent,
            Morale::Excellent => Morale::Excellent, // Already at max
        };
        Ok(())
    }

    /// Degrade unit morale
    pub fn degrade_morale(&mut self) -> CombatResult<()> {
        self.morale = match self.morale {
            Morale::Excellent => Morale::Good,
            Morale::Good => Morale::Average,
            Morale::Average => Morale::Poor,
            Morale::Poor => Morale::VeryLow,
            Morale::VeryLow => Morale::Broken,
            Morale::Broken => Morale::Broken, // Already at min
        };
        Ok(())
    }
}

/// Factory methods for creating common unit types
pub mod factories {
    use super::*;
    use crate::core::types::{Domain, EquipmentType};
    
    /// Create a standard infantry platoon
    pub fn infantry_platoon(name: impl Into<String>) -> Unit {
        let name = name.into();
        Unit::new(name, UnitType::Infantry, UnitSize::Platoon)
            .with_equipment(vec![
                Equipment::rifle(30),
                Equipment::new(EquipmentType::MachineGun, 2),
                Equipment::new(EquipmentType::GrenadeLauncher, 2),
                Equipment::new(EquipmentType::AntiTank, 2),
            ])
            .add_capability(Capability::new("Close Combat", Domain::Land))
            .with_training(TrainingLevel::Regular)
            .with_commanding_officer(Rank::FirstLieutenant)
    }
    
    /// Create a standard armor company
    pub fn armor_company(name: impl Into<String>) -> Unit {
        let name = name.into();
        Unit::new(name, UnitType::Armor, UnitSize::Company)
            .with_equipment(vec![
                Equipment::new(EquipmentType::Vehicle("Main Battle Tank".into()), 14),
                Equipment::rifle(70),
            ])
            .add_capability(Capability::new("Armored Assault", Domain::Land))
            .add_capability(Capability::new("Direct Fire", Domain::Land))
            .with_training(TrainingLevel::Regular)
            .with_commanding_officer(Rank::Captain)
    }
    
    /// Create a standard artillery battery
    pub fn artillery_battery(name: impl Into<String>) -> Unit {
        let name = name.into();
        Unit::new(name, UnitType::Artillery, UnitSize::Company)
            .with_equipment(vec![
                Equipment::new(EquipmentType::Artillery("Howitzer 155mm".into()), 6),
                Equipment::rifle(80),
                Equipment::new(EquipmentType::Vehicle("Artillery Support Vehicle".into()), 12),
            ])
            .add_capability(Capability::new("Indirect Fire", Domain::Land))
            .with_training(TrainingLevel::Regular)
            .with_commanding_officer(Rank::Captain)
    }
    
    /// Create a standard fighter squadron
    pub fn fighter_squadron(name: impl Into<String>) -> Unit {
        let name = name.into();
        Unit::new(name, UnitType::Fighter, UnitSize::Company)
            .with_equipment(vec![
                Equipment::new(EquipmentType::Aircraft("Fighter Jet".into()), 12),
                Equipment::rifle(24),
            ])
            .add_capability(Capability::new("Air Combat", Domain::Air))
            .add_capability(Capability::new("Air Superiority", Domain::Air))
            .with_training(TrainingLevel::Veteran)
            .with_commanding_officer(Rank::Major)
    }
    
    /// Create a standard destroyer
    pub fn destroyer(name: impl Into<String>) -> Unit {
        let name = name.into();
        Unit::new(name, UnitType::Destroyer, UnitSize::Company)
            .with_equipment(vec![
                Equipment::new(EquipmentType::Naval("Destroyer".into()), 1),
                Equipment::rifle(300),
            ])
            .add_capability(Capability::new("Anti-Surface Warfare", Domain::Naval))
            .add_capability(Capability::new("Anti-Submarine Warfare", Domain::Naval))
            .add_capability(Capability::new("Anti-Air Warfare", Domain::Naval))
            .with_training(TrainingLevel::Veteran)
            .with_commanding_officer(Rank::Captain)
    }
    
    /// Create a standard special forces team
    pub fn special_forces_team(name: impl Into<String>) -> Unit {
        let name = name.into();
        Unit::new(name, UnitType::SpecialForces, UnitSize::Squad)
            .with_equipment(vec![
                Equipment::rifle(12),
                Equipment::new(EquipmentType::MachineGun, 2),
                Equipment::new(EquipmentType::GrenadeLauncher, 2),
                Equipment::new(EquipmentType::AntiTank, 1),
            ])
            .add_capability(Capability::new("Special Reconnaissance", Domain::Special))
            .add_capability(Capability::new("Direct Action", Domain::Special))
            .with_training(TrainingLevel::Elite)
            .with_experience(Experience::Combat)
            .with_commanding_officer(Rank::Captain)
    }

    /// Create a standard infantry company
    pub fn infantry_company(name: impl Into<String>) -> Unit {
        let name = name.into();
        Unit::new(name, UnitType::Infantry, UnitSize::Company)
            .with_equipment(vec![
                Equipment::rifle(120),
                Equipment::new(EquipmentType::Weapon("Machine Gun".into()), 6),
                Equipment::new(EquipmentType::Weapon("Grenade Launcher".into()), 12),
            ])
            .with_strength(UnitStrength::new(120))
            .with_training(TrainingLevel::Regular)
            .with_commanding_officer(Rank::Captain)
    }
}