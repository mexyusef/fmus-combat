//! Core types and abstractions for the FMUS-Combat library.
//!
//! This module contains the fundamental types, error handling, and configurations
//! for the entire FMUS-Combat system.

pub mod types;
pub mod units;
pub mod geo;
pub mod config;
pub mod errors;

// Re-export key components
pub use self::types::*;
pub use self::errors::{CombatError, CombatResult};
pub use self::config::CombatConfig; 