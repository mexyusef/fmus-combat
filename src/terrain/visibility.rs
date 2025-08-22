//! Visibility and line of sight calculations for the FMUS-Combat library.
//!
//! This module handles visibility calculations considering terrain, weather, and other factors.

use crate::core::types::*;
use crate::core::geo::Position;
use crate::terrain::geography::{Terrain, TerrainType};
use crate::terrain::weather::Weather;
use crate::terrain::urban::UrbanTerrain;
use serde::{Deserialize, Serialize};

/// Visibility system for calculating line of sight and detection
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VisibilitySystem {
    /// Maximum visibility range in meters
    pub max_range: f32,
    /// Terrain effects on visibility
    pub terrain_effects: bool,
    /// Weather effects on visibility
    pub weather_effects: bool,
    /// Time of day effects
    pub time_effects: bool,
}

/// Line of sight calculation result
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LineOfSight {
    /// Whether line of sight exists
    pub has_los: bool,
    /// Effective visibility range
    pub effective_range: f32,
    /// Visibility quality (0.0 to 1.0)
    pub quality: f32,
    /// Factors affecting visibility
    pub factors: Vec<VisibilityFactor>,
}

/// Factors that affect visibility
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum VisibilityFactor {
    /// Terrain obstruction
    TerrainObstruction {
        /// Type of terrain causing obstruction
        terrain_type: TerrainType,
        /// Severity of obstruction (0.0 to 1.0)
        severity: f32,
    },
    /// Weather conditions
    WeatherCondition {
        /// Weather effect description
        condition: String,
        /// Visibility reduction factor
        reduction: f32,
    },
    /// Time of day effects
    TimeOfDay {
        /// Time period
        period: String,
        /// Light level (0.0 to 1.0)
        light_level: f32,
    },
    /// Distance effects
    Distance {
        /// Distance in meters
        distance: f32,
        /// Atmospheric effects
        atmospheric_effect: f32,
    },
    /// Urban obstruction
    UrbanObstruction {
        /// Building density factor
        density: f32,
        /// Height obstruction
        height_factor: f32,
    },
}

/// Visibility conditions
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum VisibilityCondition {
    /// Excellent visibility
    Excellent,
    /// Good visibility
    Good,
    /// Moderate visibility
    Moderate,
    /// Poor visibility
    Poor,
    /// Very poor visibility
    VeryPoor,
    /// No visibility
    NoVisibility,
}

impl VisibilitySystem {
    /// Create a new visibility system
    pub fn new(max_range: f32) -> Self {
        Self {
            max_range,
            terrain_effects: true,
            weather_effects: true,
            time_effects: true,
        }
    }

    /// Calculate line of sight between two positions
    pub fn calculate_los(
        &self,
        from: &Position,
        to: &Position,
        terrain: Option<&Terrain>,
        urban: Option<&UrbanTerrain>,
        weather: Option<&Weather>,
        time_of_day: Option<TimeOfDay>,
    ) -> LineOfSight {
        let distance = from.distance_to(to) as f32;
        let mut factors = Vec::new();
        let mut visibility_multiplier = 1.0f32;
        let mut has_los = true;

        // Distance effects
        if distance > self.max_range {
            has_los = false;
        }
        
        let atmospheric_effect = (distance / 10000.0).min(1.0);
        factors.push(VisibilityFactor::Distance {
            distance,
            atmospheric_effect,
        });
        visibility_multiplier *= 1.0 - atmospheric_effect * 0.3;

        // Terrain effects
        if self.terrain_effects && has_los {
            if let Some(terrain) = terrain {
                let terrain_result = self.check_terrain_obstruction(from, to, terrain);
                if !terrain_result.0 {
                    has_los = false;
                }
                visibility_multiplier *= terrain_result.1;
                factors.extend(terrain_result.2);
            }
        }

        // Urban effects
        if has_los {
            if let Some(urban) = urban {
                let urban_result = self.check_urban_obstruction(from, to, urban);
                if !urban_result.0 {
                    has_los = false;
                }
                visibility_multiplier *= urban_result.1;
                factors.extend(urban_result.2);
            }
        }

        // Weather effects
        if self.weather_effects && has_los {
            if let Some(weather) = weather {
                let weather_result = self.check_weather_effects(weather, distance);
                visibility_multiplier *= weather_result.0;
                factors.extend(weather_result.1);
                
                if visibility_multiplier < 0.1 {
                    has_los = false;
                }
            }
        }

        // Time of day effects
        if self.time_effects {
            if let Some(tod) = time_of_day {
                let time_result = self.check_time_effects(tod);
                visibility_multiplier *= time_result.0;
                factors.push(time_result.1);
            }
        }

        let effective_range = if has_los {
            distance * visibility_multiplier
        } else {
            0.0
        };

        let quality = if has_los {
            visibility_multiplier.clamp(0.0, 1.0)
        } else {
            0.0
        };

        LineOfSight {
            has_los,
            effective_range,
            quality,
            factors,
        }
    }

    /// Check terrain obstruction
    fn check_terrain_obstruction(
        &self,
        from: &Position,
        to: &Position,
        terrain: &Terrain,
    ) -> (bool, f32, Vec<VisibilityFactor>) {
        let mut factors = Vec::new();
        let mut visibility_multiplier = 1.0;
        let mut has_los = true;

        // Sample points along the line of sight
        let distance = from.distance_to(to) as f32;
        let num_samples = (distance / 100.0) as usize + 1; // Sample every 100m
        
        for i in 0..num_samples {
            let t = i as f32 / num_samples as f32;
            let sample_pos = Position::new(
                from.lat + (to.lat - from.lat) * t as f64,
                from.lon + (to.lon - from.lon) * t as f64,
                from.alt + (to.alt - from.alt) * t as f64,
            );

            let terrain_type = terrain.terrain_type_at(&sample_pos);
            let obstruction = self.terrain_obstruction_factor(terrain_type);

            if obstruction.1 > 0.8 { // Severe obstruction
                has_los = false;
                factors.push(VisibilityFactor::TerrainObstruction {
                    terrain_type,
                    severity: obstruction.1,
                });
                break;
            } else if obstruction.1 > 0.0 {
                visibility_multiplier *= 1.0 - obstruction.1;
                factors.push(VisibilityFactor::TerrainObstruction {
                    terrain_type,
                    severity: obstruction.1,
                });
            }
        }

        (has_los, visibility_multiplier, factors)
    }

    /// Get terrain obstruction factor
    fn terrain_obstruction_factor(&self, terrain_type: TerrainType) -> (bool, f32) {
        match terrain_type {
            TerrainType::Open => (false, 0.0),
            TerrainType::Forest => (false, 0.6),
            TerrainType::Hills => (false, 0.3),
            TerrainType::Mountains => (true, 0.9),
            TerrainType::Urban => (false, 0.7),
            TerrainType::Desert => (false, 0.1),
            TerrainType::Swamp => (false, 0.4),
            TerrainType::Rocky => (false, 0.2),
            TerrainType::Water => (false, 0.0),
        }
    }

    /// Check urban obstruction
    fn check_urban_obstruction(
        &self,
        from: &Position,
        to: &Position,
        urban: &UrbanTerrain,
    ) -> (bool, f32, Vec<VisibilityFactor>) {
        let mut factors = Vec::new();
        let mut visibility_multiplier = 1.0;
        let has_los = true; // Urban areas rarely completely block LOS

        // Calculate urban density effects
        let density_factor = match urban.density {
            crate::terrain::urban::UrbanDensity::Rural => 0.1,
            crate::terrain::urban::UrbanDensity::Suburban => 0.3,
            crate::terrain::urban::UrbanDensity::Urban => 0.5,
            crate::terrain::urban::UrbanDensity::DenseUrban => 0.7,
            crate::terrain::urban::UrbanDensity::Metropolitan => 0.8,
        };

        // Check for building obstructions
        let mut max_height_factor: f32 = 0.0;
        for buildings in urban.buildings.values() {
            for building in buildings {
                let distance_to_building = from.distance_to(&building.position);
                if distance_to_building < 200.0 { // Buildings within 200m affect visibility
                    let height_factor = (building.height / 100.0).min(1.0);
                    max_height_factor = max_height_factor.max(height_factor);
                }
            }
        }

        visibility_multiplier *= 1.0 - density_factor * 0.5;
        visibility_multiplier *= 1.0 - max_height_factor * 0.3;

        factors.push(VisibilityFactor::UrbanObstruction {
            density: density_factor,
            height_factor: max_height_factor,
        });

        (has_los, visibility_multiplier, factors)
    }

    /// Check weather effects on visibility
    fn check_weather_effects(&self, weather: &Weather, distance: f32) -> (f32, Vec<VisibilityFactor>) {
        let mut factors = Vec::new();
        let mut visibility_multiplier = 1.0;

        // Weather condition effects
        let condition_effect = match weather.condition {
            crate::terrain::weather::WeatherCondition::Clear => 1.0,
            crate::terrain::weather::WeatherCondition::PartlyCloudy => 0.95,
            crate::terrain::weather::WeatherCondition::Overcast => 0.9,
            crate::terrain::weather::WeatherCondition::Fog => 0.2,
            crate::terrain::weather::WeatherCondition::Rain => 0.7,
            crate::terrain::weather::WeatherCondition::Snow => 0.6,
            crate::terrain::weather::WeatherCondition::Thunderstorm => 0.5,
            crate::terrain::weather::WeatherCondition::Sandstorm => 0.1,
            crate::terrain::weather::WeatherCondition::Blizzard => 0.2,
        };

        visibility_multiplier *= condition_effect;

        if condition_effect < 1.0 {
            factors.push(VisibilityFactor::WeatherCondition {
                condition: format!("{:?}", weather.condition),
                reduction: 1.0 - condition_effect,
            });
        }

        // Precipitation effects
        match &weather.precipitation {
            crate::terrain::weather::Precipitation::None => {},
            crate::terrain::weather::Precipitation::LightRain { intensity } => {
                let reduction = (intensity / 10.0).min(0.2);
                visibility_multiplier *= 1.0 - reduction;
            },
            crate::terrain::weather::Precipitation::ModerateRain { intensity } => {
                let reduction = (intensity / 10.0).min(0.4);
                visibility_multiplier *= 1.0 - reduction;
            },
            crate::terrain::weather::Precipitation::HeavyRain { intensity } => {
                let reduction = (intensity / 10.0).min(0.6);
                visibility_multiplier *= 1.0 - reduction;
            },
            _ => {
                visibility_multiplier *= 0.8; // General precipitation effect
            },
        }

        // Atmospheric visibility
        let weather_range = weather.visibility_range();
        if distance > weather_range {
            visibility_multiplier *= weather_range / distance;
        }

        (visibility_multiplier, factors)
    }

    /// Check time of day effects
    fn check_time_effects(&self, time_of_day: TimeOfDay) -> (f32, VisibilityFactor) {
        let (light_level, period) = match time_of_day {
            TimeOfDay::Dawn => (0.6, "Dawn"),
            TimeOfDay::Day => (1.0, "Day"),
            TimeOfDay::Dusk => (0.4, "Dusk"),
            TimeOfDay::Night => (0.1, "Night"),
        };

        let visibility_multiplier = if light_level < 0.5 {
            0.3 + light_level * 0.7 // Reduced visibility at night
        } else {
            light_level
        };

        let factor = VisibilityFactor::TimeOfDay {
            period: period.to_string(),
            light_level,
        };

        (visibility_multiplier, factor)
    }

    /// Get visibility condition based on effective range
    pub fn visibility_condition(&self, effective_range: f32, max_range: f32) -> VisibilityCondition {
        let ratio = effective_range / max_range;
        
        match ratio {
            r if r >= 0.9 => VisibilityCondition::Excellent,
            r if r >= 0.7 => VisibilityCondition::Good,
            r if r >= 0.5 => VisibilityCondition::Moderate,
            r if r >= 0.3 => VisibilityCondition::Poor,
            r if r > 0.0 => VisibilityCondition::VeryPoor,
            _ => VisibilityCondition::NoVisibility,
        }
    }

    /// Calculate detection probability
    pub fn detection_probability(
        &self,
        observer: &Position,
        target: &Position,
        target_concealment: f32,
        los: &LineOfSight,
    ) -> f32 {
        if !los.has_los {
            return 0.0;
        }

        let mut probability = los.quality;
        
        // Target concealment reduces detection
        probability *= 1.0 - target_concealment;
        
        // Distance effects
        let distance = observer.distance_to(target) as f32;
        let distance_factor = (1.0 - (distance / self.max_range)).max(0.0);
        probability *= distance_factor;
        
        probability.clamp(0.0, 1.0)
    }
}

impl Default for VisibilitySystem {
    fn default() -> Self {
        Self::new(10000.0) // 10km default max range
    }
}
