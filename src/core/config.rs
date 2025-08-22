//! Configuration for the FMUS-Combat library.
//!
//! This module defines the configuration options for the library.

use serde::{Deserialize, Serialize};
use crate::core::types::{RealismLevel, DetailLevel, SimulationPrecision};

/// Configuration for the FMUS-Combat library
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CombatConfig {
    /// Random seed for reproducible simulations
    pub random_seed: Option<u64>,
    
    /// Realism level for simulations
    pub realism_level: RealismLevel,
    
    /// Detail level for simulations
    pub detail_level: DetailLevel,
    
    /// Precision level for simulations
    pub simulation_precision: SimulationPrecision,
    
    /// Whether to enable parallel processing
    pub parallel_processing: bool,
    
    /// Maximum number of threads to use for parallel processing
    pub max_threads: Option<usize>,
    
    /// Whether to enable logging
    pub enable_logging: bool,
    
    /// Log level (0-4: error, warn, info, debug, trace)
    pub log_level: u8,
}

impl Default for CombatConfig {
    fn default() -> Self {
        Self {
            random_seed: None,
            realism_level: RealismLevel::Standard,
            detail_level: DetailLevel::Medium,
            simulation_precision: SimulationPrecision::Medium,
            parallel_processing: true,
            max_threads: None,
            enable_logging: false,
            log_level: 2, // Info
        }
    }
}

impl CombatConfig {
    /// Create a new configuration with default values
    pub fn new() -> Self {
        Self::default()
    }
    
    /// Set the random seed
    pub fn with_random_seed(mut self, seed: u64) -> Self {
        self.random_seed = Some(seed);
        self
    }
    
    /// Set the realism level
    pub fn with_realism_level(mut self, level: RealismLevel) -> Self {
        self.realism_level = level;
        self
    }
    
    /// Set the detail level
    pub fn with_detail_level(mut self, level: DetailLevel) -> Self {
        self.detail_level = level;
        self
    }
    
    /// Set the simulation precision
    pub fn with_simulation_precision(mut self, precision: SimulationPrecision) -> Self {
        self.simulation_precision = precision;
        self
    }
    
    /// Enable or disable parallel processing
    pub fn with_parallel_processing(mut self, enable: bool) -> Self {
        self.parallel_processing = enable;
        self
    }
    
    /// Set the maximum number of threads
    pub fn with_max_threads(mut self, threads: usize) -> Self {
        self.max_threads = Some(threads);
        self
    }
    
    /// Enable or disable logging
    pub fn with_logging(mut self, enable: bool) -> Self {
        self.enable_logging = enable;
        self
    }
    
    /// Set the log level
    pub fn with_log_level(mut self, level: u8) -> Self {
        self.log_level = level.clamp(0, 4);
        self
    }
    
    /// Create a high-performance configuration
    pub fn high_performance() -> Self {
        Self {
            random_seed: None,
            realism_level: RealismLevel::Basic,
            detail_level: DetailLevel::Low,
            simulation_precision: SimulationPrecision::Low,
            parallel_processing: true,
            max_threads: None,
            enable_logging: false,
            log_level: 1, // Warn
        }
    }
    
    /// Create a high-accuracy configuration
    pub fn high_accuracy() -> Self {
        Self {
            random_seed: None,
            realism_level: RealismLevel::High,
            detail_level: DetailLevel::High,
            simulation_precision: SimulationPrecision::High,
            parallel_processing: true,
            max_threads: None,
            enable_logging: true,
            log_level: 2, // Info
        }
    }
    
    /// Create a reproducible configuration with a fixed seed
    pub fn reproducible(seed: u64) -> Self {
        Self {
            random_seed: Some(seed),
            realism_level: RealismLevel::Standard,
            detail_level: DetailLevel::Medium,
            simulation_precision: SimulationPrecision::Medium,
            parallel_processing: false, // Disable parallel processing for reproducibility
            max_threads: None,
            enable_logging: false,
            log_level: 2, // Info
        }
    }
} 