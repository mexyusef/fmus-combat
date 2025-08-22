//! Error types for the FMUS-Combat library.
//!
//! This module defines the error types and result type for the library.

use std::fmt;
use thiserror::Error;

/// Main error type for the FMUS-Combat library
#[derive(Error, Debug)]
pub enum CombatError {
    /// Error related to invalid unit construction or operation
    #[error("Invalid unit: {0}")]
    InvalidUnit(String),
    
    /// Error related to invalid formation construction or operation
    #[error("Invalid formation: {0}")]
    InvalidFormation(String),
    
    /// Error related to invalid mission construction or operation
    #[error("Invalid mission: {0}")]
    InvalidMission(String),
    
    /// Error related to simulation execution
    #[error("Simulation error: {0}")]
    SimulationError(String),
    
    /// Error related to library configuration
    #[error("Configuration error: {0}")]
    ConfigurationError(String),
    
    /// Error related to data handling
    #[error("Data error: {0}")]
    DataError(String),
    
    /// Error related to geography and terrain operations
    #[error("Geography error: {0}")]
    GeographyError(String),

    /// Invalid operation error
    #[error("Invalid operation: {0}")]
    InvalidOperation(String),

    /// IO error
    #[error("IO error: {0}")]
    IoError(String),
    
    /// Error related to serialization/deserialization 
    #[error("Serialization error: {0}")]
    SerializationError(String),
    
    /// Unknown or unexpected error
    #[error("Unknown error: {0}")]
    Unknown(String),
}

impl CombatError {
    /// Create a new InvalidUnit error
    pub fn invalid_unit(msg: impl Into<String>) -> Self {
        Self::InvalidUnit(msg.into())
    }
    
    /// Create a new InvalidFormation error
    pub fn invalid_formation(msg: impl Into<String>) -> Self {
        Self::InvalidFormation(msg.into())
    }
    
    /// Create a new InvalidMission error
    pub fn invalid_mission(msg: impl Into<String>) -> Self {
        Self::InvalidMission(msg.into())
    }
    
    /// Create a new SimulationError
    pub fn simulation_error(msg: impl Into<String>) -> Self {
        Self::SimulationError(msg.into())
    }
    
    /// Create a new ConfigurationError
    pub fn configuration_error(msg: impl Into<String>) -> Self {
        Self::ConfigurationError(msg.into())
    }
    
    /// Create a new DataError
    pub fn data_error(msg: impl Into<String>) -> Self {
        Self::DataError(msg.into())
    }

    pub fn invalid_operation(msg: impl Into<String>) -> Self {
        Self::InvalidOperation(msg.into())
    }

    pub fn io_error(msg: impl Into<String>) -> Self {
        Self::IoError(msg.into())
    }
    
    /// Create a new GeographyError
    pub fn geography_error(msg: impl Into<String>) -> Self {
        Self::GeographyError(msg.into())
    }
    
    /// Create a new SerializationError
    pub fn serialization_error(msg: impl Into<String>) -> Self {
        Self::SerializationError(msg.into())
    }
    
    /// Create a new Unknown error
    pub fn unknown(msg: impl Into<String>) -> Self {
        Self::Unknown(msg.into())
    }
}

/// Result type for FMUS-Combat operations
pub type CombatResult<T> = Result<T, CombatError>; 