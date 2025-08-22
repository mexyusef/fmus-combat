//! Terrain effects on military operations for the FMUS-Combat library.
//!
//! This module calculates how terrain affects movement, combat, and visibility.

use crate::core::types::*;
use crate::core::geo::Position;
use crate::terrain::geography::{Terrain, TerrainType, TerrainFeature};
use crate::terrain::weather::Weather;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Terrain effects on military operations
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TerrainEffects {
    /// Movement modifiers by unit type
    pub movement_modifiers: HashMap<UnitType, MovementModifier>,
    /// Cover values by terrain type
    pub cover_values: HashMap<TerrainType, CoverValue>,
    /// Concealment values by terrain type
    pub concealment_values: HashMap<TerrainType, ConcealmentValue>,
    /// Detection range modifiers
    pub detection_modifiers: HashMap<TerrainType, f32>,
    /// Combat effectiveness modifiers
    pub combat_modifiers: HashMap<TerrainType, f32>,
}

/// Movement modifiers for different terrain types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MovementModifier {
    /// Speed multiplier (1.0 = normal speed)
    pub speed_multiplier: f32,
    /// Energy cost multiplier (1.0 = normal cost)
    pub energy_multiplier: f32,
    /// Noise level multiplier (1.0 = normal noise)
    pub noise_multiplier: f32,
    /// Difficulty rating (1-10)
    pub difficulty: u8,
}

/// Cover value provided by terrain
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CoverValue {
    /// Protection against small arms (0.0 to 1.0)
    pub small_arms_protection: f32,
    /// Protection against artillery (0.0 to 1.0)
    pub artillery_protection: f32,
    /// Protection against air attack (0.0 to 1.0)
    pub air_attack_protection: f32,
    /// Overhead protection available
    pub overhead_protection: bool,
}

/// Concealment value provided by terrain
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConcealmentValue {
    /// Visual concealment (0.0 to 1.0)
    pub visual_concealment: f32,
    /// Infrared concealment (0.0 to 1.0)
    pub infrared_concealment: f32,
    /// Radar concealment (0.0 to 1.0)
    pub radar_concealment: f32,
    /// Acoustic concealment (0.0 to 1.0)
    pub acoustic_concealment: f32,
}

impl TerrainEffects {
    /// Create default terrain effects
    pub fn new() -> Self {
        let mut movement_modifiers = HashMap::new();
        let mut cover_values = HashMap::new();
        let mut concealment_values = HashMap::new();
        let mut detection_modifiers = HashMap::new();
        let mut combat_modifiers = HashMap::new();

        // Initialize default movement modifiers for infantry
        movement_modifiers.insert(UnitType::Infantry, MovementModifier {
            speed_multiplier: 1.0,
            energy_multiplier: 1.0,
            noise_multiplier: 1.0,
            difficulty: 1,
        });

        // Initialize terrain-specific values
        Self::initialize_terrain_values(
            &mut cover_values,
            &mut concealment_values,
            &mut detection_modifiers,
            &mut combat_modifiers,
        );

        Self {
            movement_modifiers,
            cover_values,
            concealment_values,
            detection_modifiers,
            combat_modifiers,
        }
    }

    /// Initialize terrain-specific values
    fn initialize_terrain_values(
        cover_values: &mut HashMap<TerrainType, CoverValue>,
        concealment_values: &mut HashMap<TerrainType, ConcealmentValue>,
        detection_modifiers: &mut HashMap<TerrainType, f32>,
        combat_modifiers: &mut HashMap<TerrainType, f32>,
    ) {
        // Open terrain
        cover_values.insert(TerrainType::Open, CoverValue {
            small_arms_protection: 0.0,
            artillery_protection: 0.0,
            air_attack_protection: 0.0,
            overhead_protection: false,
        });
        concealment_values.insert(TerrainType::Open, ConcealmentValue {
            visual_concealment: 0.0,
            infrared_concealment: 0.0,
            radar_concealment: 0.0,
            acoustic_concealment: 0.0,
        });
        detection_modifiers.insert(TerrainType::Open, 1.0);
        combat_modifiers.insert(TerrainType::Open, 1.0);

        // Forest terrain
        cover_values.insert(TerrainType::Forest, CoverValue {
            small_arms_protection: 0.3,
            artillery_protection: 0.2,
            air_attack_protection: 0.4,
            overhead_protection: true,
        });
        concealment_values.insert(TerrainType::Forest, ConcealmentValue {
            visual_concealment: 0.7,
            infrared_concealment: 0.5,
            radar_concealment: 0.3,
            acoustic_concealment: 0.4,
        });
        detection_modifiers.insert(TerrainType::Forest, 0.6);
        combat_modifiers.insert(TerrainType::Forest, 0.8);

        // Hills terrain
        cover_values.insert(TerrainType::Hills, CoverValue {
            small_arms_protection: 0.4,
            artillery_protection: 0.3,
            air_attack_protection: 0.2,
            overhead_protection: false,
        });
        concealment_values.insert(TerrainType::Hills, ConcealmentValue {
            visual_concealment: 0.5,
            infrared_concealment: 0.3,
            radar_concealment: 0.2,
            acoustic_concealment: 0.3,
        });
        detection_modifiers.insert(TerrainType::Hills, 0.8);
        combat_modifiers.insert(TerrainType::Hills, 1.2);

        // Urban terrain
        cover_values.insert(TerrainType::Urban, CoverValue {
            small_arms_protection: 0.6,
            artillery_protection: 0.4,
            air_attack_protection: 0.7,
            overhead_protection: true,
        });
        concealment_values.insert(TerrainType::Urban, ConcealmentValue {
            visual_concealment: 0.8,
            infrared_concealment: 0.6,
            radar_concealment: 0.4,
            acoustic_concealment: 0.7,
        });
        detection_modifiers.insert(TerrainType::Urban, 0.5);
        combat_modifiers.insert(TerrainType::Urban, 0.7);

        // Mountains terrain
        cover_values.insert(TerrainType::Mountains, CoverValue {
            small_arms_protection: 0.7,
            artillery_protection: 0.5,
            air_attack_protection: 0.3,
            overhead_protection: false,
        });
        concealment_values.insert(TerrainType::Mountains, ConcealmentValue {
            visual_concealment: 0.6,
            infrared_concealment: 0.4,
            radar_concealment: 0.3,
            acoustic_concealment: 0.5,
        });
        detection_modifiers.insert(TerrainType::Mountains, 0.7);
        combat_modifiers.insert(TerrainType::Mountains, 0.9);

        // Desert terrain
        cover_values.insert(TerrainType::Desert, CoverValue {
            small_arms_protection: 0.1,
            artillery_protection: 0.0,
            air_attack_protection: 0.0,
            overhead_protection: false,
        });
        concealment_values.insert(TerrainType::Desert, ConcealmentValue {
            visual_concealment: 0.2,
            infrared_concealment: 0.1,
            radar_concealment: 0.0,
            acoustic_concealment: 0.1,
        });
        detection_modifiers.insert(TerrainType::Desert, 1.2);
        combat_modifiers.insert(TerrainType::Desert, 1.1);

        // Swamp terrain
        cover_values.insert(TerrainType::Swamp, CoverValue {
            small_arms_protection: 0.2,
            artillery_protection: 0.1,
            air_attack_protection: 0.3,
            overhead_protection: false,
        });
        concealment_values.insert(TerrainType::Swamp, ConcealmentValue {
            visual_concealment: 0.6,
            infrared_concealment: 0.7,
            radar_concealment: 0.2,
            acoustic_concealment: 0.5,
        });
        detection_modifiers.insert(TerrainType::Swamp, 0.6);
        combat_modifiers.insert(TerrainType::Swamp, 0.6);

        // Water terrain
        cover_values.insert(TerrainType::Water, CoverValue {
            small_arms_protection: 0.0,
            artillery_protection: 0.0,
            air_attack_protection: 0.0,
            overhead_protection: false,
        });
        concealment_values.insert(TerrainType::Water, ConcealmentValue {
            visual_concealment: 0.0,
            infrared_concealment: 0.3,
            radar_concealment: 0.1,
            acoustic_concealment: 0.2,
        });
        detection_modifiers.insert(TerrainType::Water, 1.0);
        combat_modifiers.insert(TerrainType::Water, 0.5);
    }

    /// Calculate movement cost for a unit type moving through terrain
    pub fn movement_cost(&self, unit_type: UnitType, terrain_type: TerrainType, weather: &Weather) -> f32 {
        let base_modifier = self.movement_modifiers.get(&unit_type)
            .map(|m| m.speed_multiplier)
            .unwrap_or(1.0);

        let terrain_modifier = match terrain_type {
            TerrainType::Open => 1.0,
            TerrainType::Forest => 0.7,
            TerrainType::Hills => 0.8,
            TerrainType::Mountains => 0.5,
            TerrainType::Urban => 0.6,
            TerrainType::Desert => 0.9,
            TerrainType::Swamp => 0.4,
            TerrainType::Rocky => 0.6,
            TerrainType::Water => match unit_type {
                UnitType::Amphibious | UnitType::Carrier | UnitType::Destroyer | 
                UnitType::Cruiser | UnitType::Frigate | UnitType::Submarine => 1.0,
                _ => 0.1, // Most units can't move through water
            },
        };

        let weather_modifier = weather.movement_modifier();

        1.0 / (base_modifier * terrain_modifier * weather_modifier)
    }

    /// Get cover value for terrain type
    pub fn cover_value(&self, terrain_type: TerrainType) -> CoverValue {
        self.cover_values.get(&terrain_type)
            .cloned()
            .unwrap_or(CoverValue {
                small_arms_protection: 0.0,
                artillery_protection: 0.0,
                air_attack_protection: 0.0,
                overhead_protection: false,
            })
    }

    /// Get concealment value for terrain type
    pub fn concealment_value(&self, terrain_type: TerrainType) -> ConcealmentValue {
        self.concealment_values.get(&terrain_type)
            .cloned()
            .unwrap_or(ConcealmentValue {
                visual_concealment: 0.0,
                infrared_concealment: 0.0,
                radar_concealment: 0.0,
                acoustic_concealment: 0.0,
            })
    }

    /// Calculate detection range modifier
    pub fn detection_range_modifier(&self, terrain_type: TerrainType, weather: &Weather) -> f32 {
        let terrain_modifier = self.detection_modifiers.get(&terrain_type)
            .copied()
            .unwrap_or(1.0);

        let weather_modifier = weather.visibility_range() / 10000.0; // Normalize to 10km baseline

        terrain_modifier * weather_modifier
    }

    /// Calculate combat effectiveness modifier
    pub fn combat_effectiveness_modifier(&self, terrain_type: TerrainType, weather: &Weather) -> f32 {
        let terrain_modifier = self.combat_modifiers.get(&terrain_type)
            .copied()
            .unwrap_or(1.0);

        let weather_modifier = weather.combat_modifier();

        terrain_modifier * weather_modifier
    }

    /// Check if terrain provides line of sight between two positions
    pub fn line_of_sight(&self, terrain: &Terrain, from: &Position, to: &Position) -> bool {
        // Simple implementation - check if there are major obstacles
        let distance = from.distance_to(to);
        
        // For now, assume line of sight is blocked by mountains and dense urban areas
        let terrain_type = terrain.terrain_type_at(from);
        match terrain_type {
            TerrainType::Mountains => distance < 2000.0, // Limited LOS in mountains
            TerrainType::Urban => distance < 1000.0,     // Limited LOS in urban areas
            TerrainType::Forest => distance < 500.0,     // Very limited LOS in forests
            _ => distance < 10000.0,                     // Good LOS in open terrain
        }
    }

    /// Calculate optimal firing positions in terrain
    pub fn optimal_firing_positions(&self, terrain: &Terrain, area: &crate::core::geo::GeoArea) -> Vec<Position> {
        let mut positions = Vec::new();
        
        // Sample positions within the area
        let lat_step = (area.max_lat - area.min_lat) / 10.0;
        let lon_step = (area.max_lon - area.min_lon) / 10.0;
        
        for i in 0..10 {
            for j in 0..10 {
                let lat = area.min_lat + lat_step * i as f64;
                let lon = area.min_lon + lon_step * j as f64;
                let pos = Position::new(lat, lon, 0.0);
                
                // Check if position provides good cover and concealment
                let terrain_type = terrain.terrain_type_at(&pos);
                let cover = self.cover_value(terrain_type);
                let concealment = self.concealment_value(terrain_type);
                
                if cover.small_arms_protection > 0.3 || concealment.visual_concealment > 0.5 {
                    positions.push(pos);
                }
            }
        }
        
        positions
    }
}

impl Default for TerrainEffects {
    fn default() -> Self {
        Self::new()
    }
}

impl MovementModifier {
    /// Create a new movement modifier
    pub fn new(speed_multiplier: f32, energy_multiplier: f32) -> Self {
        Self {
            speed_multiplier,
            energy_multiplier,
            noise_multiplier: 1.0,
            difficulty: 1,
        }
    }
}

impl CoverValue {
    /// Calculate overall protection value
    pub fn overall_protection(&self) -> f32 {
        (self.small_arms_protection + self.artillery_protection + self.air_attack_protection) / 3.0
    }
}

impl ConcealmentValue {
    /// Calculate overall concealment value
    pub fn overall_concealment(&self) -> f32 {
        (self.visual_concealment + self.infrared_concealment + 
         self.radar_concealment + self.acoustic_concealment) / 4.0
    }
}
