//! Geographic terrain modeling for the FMUS-Combat library.
//!
//! This module defines terrain features, elevation data, and geographic primitives.

use crate::core::geo::{Position, GeoArea};
use crate::core::types::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use rand::Rng;

/// Terrain representation with elevation and features
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Terrain {
    /// Terrain identifier
    pub id: EntityId,
    /// Terrain name
    pub name: String,
    /// Elevation map
    pub elevation: ElevationMap,
    /// Terrain features
    pub features: Vec<TerrainFeature>,
    /// Vegetation coverage
    pub vegetation: VegetationCover,
    /// Soil type
    pub soil_type: SoilType,
    /// Water features
    pub water_features: Vec<WaterFeature>,
    /// Road network
    pub roads: Vec<Road>,
}

/// Elevation map with height data
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ElevationMap {
    /// Geographic bounds
    pub bounds: GeoArea,
    /// Grid resolution in meters
    pub resolution: f32,
    /// Height data grid (in meters above sea level)
    pub heights: Vec<Vec<f32>>,
    /// Grid width
    pub width: usize,
    /// Grid height
    pub height: usize,
}

/// Types of terrain features
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TerrainFeature {
    /// Forest area
    Forest {
        /// Tree density (0.0 to 1.0)
        density: f32,
        /// Average tree height in meters
        tree_height: f32,
        /// Forest type
        forest_type: ForestType,
    },
    /// Hill or elevated area
    Hill {
        /// Peak elevation in meters
        peak_elevation: f32,
        /// Slope steepness (degrees)
        slope: f32,
    },
    /// Mountain area
    Mountain {
        /// Peak elevation in meters
        peak_elevation: f32,
        /// Mountain type
        mountain_type: MountainType,
    },
    /// Valley or depression
    Valley {
        /// Lowest elevation in meters
        floor_elevation: f32,
        /// Valley width in meters
        width: f32,
    },
    /// Desert area
    Desert {
        /// Sand dune presence
        has_dunes: bool,
        /// Vegetation sparseness (0.0 to 1.0)
        sparseness: f32,
    },
    /// Swamp or marsh
    Swamp {
        /// Water depth in meters
        water_depth: f32,
        /// Vegetation density
        vegetation_density: f32,
    },
    /// Rocky terrain
    Rocky {
        /// Rock type
        rock_type: RockType,
        /// Boulder density
        boulder_density: f32,
    },
}

/// Types of terrain for movement and combat calculations
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TerrainType {
    /// Open flat terrain
    Open,
    /// Forested terrain
    Forest,
    /// Hilly terrain
    Hills,
    /// Mountainous terrain
    Mountains,
    /// Urban terrain
    Urban,
    /// Desert terrain
    Desert,
    /// Swamp terrain
    Swamp,
    /// Rocky terrain
    Rocky,
    /// Water terrain
    Water,
}

/// Forest types
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum ForestType {
    /// Deciduous forest
    Deciduous,
    /// Coniferous forest
    Coniferous,
    /// Mixed forest
    Mixed,
    /// Tropical rainforest
    Tropical,
    /// Boreal forest
    Boreal,
}

/// Mountain types
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum MountainType {
    /// Alpine mountains
    Alpine,
    /// Volcanic mountains
    Volcanic,
    /// Plateau
    Plateau,
    /// Ridge
    Ridge,
}

/// Rock types
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum RockType {
    /// Granite
    Granite,
    /// Limestone
    Limestone,
    /// Sandstone
    Sandstone,
    /// Basalt
    Basalt,
    /// Shale
    Shale,
}

/// Vegetation coverage
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VegetationCover {
    /// Overall vegetation density (0.0 to 1.0)
    pub density: f32,
    /// Vegetation types present
    pub vegetation_types: Vec<VegetationType>,
    /// Seasonal variation factor
    pub seasonal_factor: f32,
}

/// Types of vegetation
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum VegetationType {
    /// Grass
    Grass,
    /// Shrubs
    Shrubs,
    /// Trees
    Trees,
    /// Crops
    Crops,
    /// Moss
    Moss,
}

/// Soil types affecting movement
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum SoilType {
    /// Sandy soil
    Sand,
    /// Clay soil
    Clay,
    /// Rocky soil
    Rock,
    /// Loam soil
    Loam,
    /// Peat soil
    Peat,
    /// Permafrost
    Permafrost,
}

/// Water features
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WaterFeature {
    /// Feature identifier
    pub id: EntityId,
    /// Water feature type
    pub feature_type: WaterFeatureType,
    /// Geographic area
    pub area: GeoArea,
    /// Water depth in meters
    pub depth: f32,
    /// Current speed (for rivers)
    pub current_speed: Option<f32>,
}

/// Types of water features
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum WaterFeatureType {
    /// River
    River,
    /// Lake
    Lake,
    /// Stream
    Stream,
    /// Pond
    Pond,
    /// Canal
    Canal,
    /// Coastline
    Coastline,
}

/// Road network
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Road {
    /// Road identifier
    pub id: EntityId,
    /// Road type
    pub road_type: RoadType,
    /// Road waypoints
    pub waypoints: Vec<Position>,
    /// Road width in meters
    pub width: f32,
    /// Surface condition
    pub condition: RoadCondition,
}

/// Types of roads
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum RoadType {
    /// Highway
    Highway,
    /// Primary road
    Primary,
    /// Secondary road
    Secondary,
    /// Dirt road
    Dirt,
    /// Trail
    Trail,
    /// Railroad
    Railroad,
}

/// Road surface conditions
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum RoadCondition {
    /// Excellent condition
    Excellent,
    /// Good condition
    Good,
    /// Fair condition
    Fair,
    /// Poor condition
    Poor,
    /// Impassable
    Impassable,
}

impl Terrain {
    /// Create a new terrain
    pub fn new(name: String, elevation: ElevationMap) -> Self {
        let id = EntityId::new(format!("terrain-{}", rand::thread_rng().gen::<u32>()));
        
        Self {
            id,
            name,
            elevation,
            features: Vec::new(),
            vegetation: VegetationCover {
                density: 0.0,
                vegetation_types: Vec::new(),
                seasonal_factor: 1.0,
            },
            soil_type: SoilType::Loam,
            water_features: Vec::new(),
            roads: Vec::new(),
        }
    }

    /// Add a terrain feature
    pub fn add_feature(mut self, feature: TerrainFeature) -> Self {
        self.features.push(feature);
        self
    }

    /// Set vegetation cover
    pub fn with_vegetation(mut self, vegetation: VegetationCover) -> Self {
        self.vegetation = vegetation;
        self
    }

    /// Set soil type
    pub fn with_soil_type(mut self, soil_type: SoilType) -> Self {
        self.soil_type = soil_type;
        self
    }

    /// Add water feature
    pub fn add_water_feature(mut self, water_feature: WaterFeature) -> Self {
        self.water_features.push(water_feature);
        self
    }

    /// Add road
    pub fn add_road(mut self, road: Road) -> Self {
        self.roads.push(road);
        self
    }

    /// Get elevation at a specific position
    pub fn elevation_at(&self, position: &Position) -> Option<f32> {
        self.elevation.elevation_at(position)
    }

    /// Get terrain type at a specific position
    pub fn terrain_type_at(&self, position: &Position) -> TerrainType {
        // Check for water features first
        for water in &self.water_features {
            if water.area.contains_position(position) {
                return TerrainType::Water;
            }
        }

        // Check terrain features
        for feature in &self.features {
            match feature {
                TerrainFeature::Forest { .. } => return TerrainType::Forest,
                TerrainFeature::Hill { .. } => return TerrainType::Hills,
                TerrainFeature::Mountain { .. } => return TerrainType::Mountains,
                TerrainFeature::Desert { .. } => return TerrainType::Desert,
                TerrainFeature::Swamp { .. } => return TerrainType::Swamp,
                TerrainFeature::Rocky { .. } => return TerrainType::Rocky,
                _ => continue,
            }
        }

        // Default to open terrain
        TerrainType::Open
    }
}

impl ElevationMap {
    /// Create a new elevation map
    pub fn new(bounds: GeoArea, resolution: f32) -> Self {
        let width = ((bounds.max_lon - bounds.min_lon) * 111320.0 / resolution as f64) as usize;
        let height = ((bounds.max_lat - bounds.min_lat) * 111320.0 / resolution as f64) as usize;
        
        let heights = vec![vec![0.0; width]; height];
        
        Self {
            bounds,
            resolution,
            heights,
            width,
            height,
        }
    }

    /// Get elevation at a specific position
    pub fn elevation_at(&self, position: &Position) -> Option<f32> {
        if !self.bounds.contains_position(position) {
            return None;
        }

        let x = ((position.lon - self.bounds.min_lon) * 111320.0 / self.resolution as f64) as usize;
        let y = ((position.lat - self.bounds.min_lat) * 111320.0 / self.resolution as f64) as usize;

        if x < self.width && y < self.height {
            Some(self.heights[y][x])
        } else {
            None
        }
    }

    /// Set elevation at a specific grid position
    pub fn set_elevation(&mut self, x: usize, y: usize, elevation: f32) {
        if x < self.width && y < self.height {
            self.heights[y][x] = elevation;
        }
    }
}
