//! Weather conditions and atmospheric modeling for the FMUS-Combat library.
//!
//! This module defines weather conditions and their effects on military operations.

use crate::core::types::*;
use serde::{Deserialize, Serialize};

/// Weather conditions affecting military operations
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Weather {
    /// Current weather condition
    pub condition: WeatherCondition,
    /// Temperature
    pub temperature: Temperature,
    /// Precipitation
    pub precipitation: Precipitation,
    /// Wind conditions
    pub wind: Wind,
    /// Atmospheric visibility
    pub visibility: Visibility,
    /// Cloud cover (0.0 to 1.0)
    pub cloud_cover: f32,
    /// Humidity (0.0 to 1.0)
    pub humidity: f32,
    /// Atmospheric pressure in hPa
    pub pressure: f32,
}

/// General weather conditions
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum WeatherCondition {
    /// Clear skies
    Clear,
    /// Partly cloudy
    PartlyCloudy,
    /// Overcast
    Overcast,
    /// Fog
    Fog,
    /// Rain
    Rain,
    /// Snow
    Snow,
    /// Thunderstorm
    Thunderstorm,
    /// Sandstorm
    Sandstorm,
    /// Blizzard
    Blizzard,
}

/// Temperature conditions
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Temperature {
    /// Temperature in Celsius
    pub celsius: f32,
    /// Heat index effect
    pub heat_index: f32,
    /// Wind chill effect
    pub wind_chill: f32,
}

/// Precipitation types and intensity
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Precipitation {
    /// No precipitation
    None,
    /// Light rain
    LightRain {
        /// Intensity in mm/hour
        intensity: f32,
    },
    /// Moderate rain
    ModerateRain {
        /// Intensity in mm/hour
        intensity: f32,
    },
    /// Heavy rain
    HeavyRain {
        /// Intensity in mm/hour
        intensity: f32,
    },
    /// Light snow
    LightSnow {
        /// Intensity in cm/hour
        intensity: f32,
    },
    /// Moderate snow
    ModerateSnow {
        /// Intensity in cm/hour
        intensity: f32,
    },
    /// Heavy snow
    HeavySnow {
        /// Intensity in cm/hour
        intensity: f32,
    },
    /// Sleet
    Sleet {
        /// Intensity in mm/hour
        intensity: f32,
    },
    /// Hail
    Hail {
        /// Hail size in mm
        size: f32,
        /// Intensity
        intensity: f32,
    },
}

/// Wind conditions
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Wind {
    /// Wind speed in km/h
    pub speed: f32,
    /// Wind direction in degrees (0-360)
    pub direction: f32,
    /// Gust speed in km/h
    pub gust_speed: f32,
    /// Wind consistency (0.0 to 1.0)
    pub consistency: f32,
}

/// Atmospheric visibility
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Visibility {
    /// Excellent visibility
    Excellent {
        /// Range in meters
        range: f32,
    },
    /// Good visibility
    Good {
        /// Range in meters
        range: f32,
    },
    /// Moderate visibility
    Moderate {
        /// Range in meters
        range: f32,
    },
    /// Poor visibility
    Poor {
        /// Range in meters
        range: f32,
    },
    /// Very poor visibility
    VeryPoor {
        /// Range in meters
        range: f32,
    },
}

impl Weather {
    /// Create new weather conditions
    pub fn new() -> Self {
        Self {
            condition: WeatherCondition::Clear,
            temperature: Temperature {
                celsius: 20.0,
                heat_index: 20.0,
                wind_chill: 20.0,
            },
            precipitation: Precipitation::None,
            wind: Wind {
                speed: 0.0,
                direction: 0.0,
                gust_speed: 0.0,
                consistency: 1.0,
            },
            visibility: Visibility::Excellent { range: 10000.0 },
            cloud_cover: 0.0,
            humidity: 0.5,
            pressure: 1013.25,
        }
    }

    /// Set weather condition
    pub fn with_condition(mut self, condition: WeatherCondition) -> Self {
        self.condition = condition;
        self
    }

    /// Set temperature
    pub fn with_temperature(mut self, temperature: Temperature) -> Self {
        self.temperature = temperature;
        self
    }

    /// Set precipitation
    pub fn with_precipitation(mut self, precipitation: Precipitation) -> Self {
        self.precipitation = precipitation;
        self
    }

    /// Set wind conditions
    pub fn with_wind(mut self, wind: Wind) -> Self {
        self.wind = wind;
        self
    }

    /// Set visibility
    pub fn with_visibility(mut self, visibility: Visibility) -> Self {
        self.visibility = visibility;
        self
    }

    /// Set cloud cover
    pub fn with_cloud_cover(mut self, cloud_cover: f32) -> Self {
        self.cloud_cover = cloud_cover.clamp(0.0f32, 1.0f32);
        self
    }

    /// Get visibility range in meters
    pub fn visibility_range(&self) -> f32 {
        match &self.visibility {
            Visibility::Excellent { range } => *range,
            Visibility::Good { range } => *range,
            Visibility::Moderate { range } => *range,
            Visibility::Poor { range } => *range,
            Visibility::VeryPoor { range } => *range,
        }
    }

    /// Calculate movement speed modifier due to weather
    pub fn movement_modifier(&self) -> f32 {
        let mut modifier: f32 = 1.0;

        // Temperature effects
        if self.temperature.celsius < -10.0 {
            modifier *= 0.8; // Cold weather slows movement
        } else if self.temperature.celsius > 35.0 {
            modifier *= 0.9; // Hot weather slows movement
        }

        // Precipitation effects
        match &self.precipitation {
            Precipitation::None => {},
            Precipitation::LightRain { .. } => modifier *= 0.95,
            Precipitation::ModerateRain { .. } => modifier *= 0.85,
            Precipitation::HeavyRain { .. } => modifier *= 0.7,
            Precipitation::LightSnow { .. } => modifier *= 0.9,
            Precipitation::ModerateSnow { .. } => modifier *= 0.75,
            Precipitation::HeavySnow { .. } => modifier *= 0.6,
            Precipitation::Sleet { .. } => modifier *= 0.8,
            Precipitation::Hail { .. } => modifier *= 0.5,
        }

        // Wind effects
        if self.wind.speed > 50.0 {
            modifier *= 0.9; // Strong winds slow movement
        }

        // Visibility effects
        if self.visibility_range() < 1000.0 {
            modifier *= 0.8; // Poor visibility slows movement
        }

        modifier.clamp(0.1, 1.0)
    }

    /// Calculate combat effectiveness modifier due to weather
    pub fn combat_modifier(&self) -> f32 {
        let mut modifier: f32 = 1.0;

        // Visibility effects on combat
        let vis_range = self.visibility_range();
        if vis_range < 500.0 {
            modifier *= 0.6; // Very poor visibility
        } else if vis_range < 1000.0 {
            modifier *= 0.8; // Poor visibility
        } else if vis_range < 2000.0 {
            modifier *= 0.9; // Moderate visibility
        }

        // Precipitation effects on combat
        match &self.precipitation {
            Precipitation::None => {},
            Precipitation::LightRain { .. } => modifier *= 0.95,
            Precipitation::ModerateRain { .. } => modifier *= 0.9,
            Precipitation::HeavyRain { .. } => modifier *= 0.8,
            Precipitation::LightSnow { .. } => modifier *= 0.9,
            Precipitation::ModerateSnow { .. } => modifier *= 0.8,
            Precipitation::HeavySnow { .. } => modifier *= 0.7,
            Precipitation::Sleet { .. } => modifier *= 0.85,
            Precipitation::Hail { .. } => modifier *= 0.6,
        }

        // Wind effects on ranged combat
        if self.wind.speed > 30.0 {
            modifier *= 0.9; // Strong winds affect accuracy
        }

        // Extreme weather conditions
        match self.condition {
            WeatherCondition::Thunderstorm => modifier *= 0.7,
            WeatherCondition::Sandstorm => modifier *= 0.5,
            WeatherCondition::Blizzard => modifier *= 0.4,
            WeatherCondition::Fog => modifier *= 0.6,
            _ => {},
        }

        modifier.clamp(0.1f32, 1.0f32)
    }

    /// Check if weather conditions allow air operations
    pub fn allows_air_operations(&self) -> bool {
        // Check visibility
        if self.visibility_range() < 1000.0 {
            return false;
        }

        // Check wind conditions
        if self.wind.speed > 60.0 {
            return false;
        }

        // Check severe weather
        match self.condition {
            WeatherCondition::Thunderstorm => false,
            WeatherCondition::Sandstorm => false,
            WeatherCondition::Blizzard => false,
            _ => true,
        }
    }

    /// Check if weather conditions allow naval operations
    pub fn allows_naval_operations(&self) -> bool {
        // Check wind conditions (sea state)
        if self.wind.speed > 80.0 {
            return false;
        }

        // Check severe weather
        match self.condition {
            WeatherCondition::Thunderstorm => false,
            WeatherCondition::Blizzard => false,
            _ => true,
        }
    }
}

impl Default for Weather {
    fn default() -> Self {
        Self::new()
    }
}

impl Temperature {
    /// Create new temperature
    pub fn new(celsius: f32) -> Self {
        Self {
            celsius,
            heat_index: celsius,
            wind_chill: celsius,
        }
    }

    /// Calculate heat index
    pub fn calculate_heat_index(&mut self, humidity: f32) {
        if self.celsius >= 27.0 {
            let t = self.celsius;
            let h = humidity * 100.0;
            
            self.heat_index = -8.78469475556 
                + 1.61139411 * t 
                + 2.33854883889 * h 
                + -0.14611605 * t * h 
                + -0.012308094 * t * t 
                + -0.0164248277778 * h * h 
                + 0.002211732 * t * t * h 
                + 0.00072546 * t * h * h 
                + -0.000003582 * t * t * h * h;
        } else {
            self.heat_index = self.celsius;
        }
    }

    /// Calculate wind chill
    pub fn calculate_wind_chill(&mut self, wind_speed_kmh: f32) {
        if self.celsius <= 10.0 && wind_speed_kmh > 4.8 {
            let t = self.celsius;
            let v = wind_speed_kmh;
            
            self.wind_chill = 13.12 + 0.6215 * t - 11.37 * v.powf(0.16) + 0.3965 * t * v.powf(0.16);
        } else {
            self.wind_chill = self.celsius;
        }
    }
}

impl Wind {
    /// Create new wind conditions
    pub fn new(speed: f32, direction: f32) -> Self {
        Self {
            speed,
            direction: direction % 360.0,
            gust_speed: speed * 1.2,
            consistency: 0.8,
        }
    }

    /// Get wind speed category
    pub fn speed_category(&self) -> &'static str {
        match self.speed {
            s if s < 1.0 => "Calm",
            s if s < 6.0 => "Light air",
            s if s < 12.0 => "Light breeze",
            s if s < 20.0 => "Gentle breeze",
            s if s < 29.0 => "Moderate breeze",
            s if s < 39.0 => "Fresh breeze",
            s if s < 50.0 => "Strong breeze",
            s if s < 62.0 => "Near gale",
            s if s < 75.0 => "Gale",
            s if s < 89.0 => "Strong gale",
            s if s < 103.0 => "Storm",
            s if s < 118.0 => "Violent storm",
            _ => "Hurricane",
        }
    }
}
