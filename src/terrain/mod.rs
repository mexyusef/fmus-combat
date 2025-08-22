//! Terrain and environment modeling for the FMUS-Combat library.
//!
//! This module provides comprehensive terrain modeling including geography,
//! weather conditions, environmental effects, and visibility calculations.

pub mod geography;
pub mod weather;
pub mod effects;
pub mod urban;
pub mod visibility;

// Re-export key components
pub use self::geography::{Terrain, TerrainFeature, TerrainType, ElevationMap};
pub use self::weather::{Weather, WeatherCondition, Precipitation, Wind, Temperature, Visibility as WeatherVisibility};
pub use self::effects::{TerrainEffects, MovementModifier, CoverValue, ConcealmentValue};
pub use self::urban::{UrbanTerrain, UrbanFeature, BuildingType, UrbanDensity};
pub use self::visibility::{VisibilitySystem, LineOfSight, VisibilityCondition};
