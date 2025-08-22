//! Command structure implementation for the FMUS-Combat library.
//!
//! This module defines the command and control relationships between units.

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use crate::core::units::{Rank, CommandLevel};
use crate::core::errors::CombatResult;

/// Command and control effectiveness levels
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum CommandEffectiveness {
    /// Excellent command and control
    Excellent,
    /// Good command and control
    Good,
    /// Average command and control
    Average,
    /// Poor command and control
    Poor,
    /// Degraded command and control
    Degraded,
    /// No effective command and control
    Broken,
}

impl CommandEffectiveness {
    /// Convert to a multiplier (0.2-1.5)
    pub fn as_multiplier(&self) -> f32 {
        match self {
            CommandEffectiveness::Excellent => 1.5,
            CommandEffectiveness::Good => 1.2,
            CommandEffectiveness::Average => 1.0,
            CommandEffectiveness::Poor => 0.7,
            CommandEffectiveness::Degraded => 0.4,
            CommandEffectiveness::Broken => 0.2,
        }
    }
}

/// Leadership style of a commander
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum LeadershipStyle {
    /// Directive leadership (direct control)
    Directive,
    /// Delegative leadership (mission command)
    Delegative,
    /// Participative leadership (collaborative)
    Participative,
    /// Adaptive leadership (situation dependent)
    Adaptive,
}

impl LeadershipStyle {
    /// Get initiative modifier based on leadership style
    pub fn initiative_modifier(&self) -> f32 {
        match self {
            LeadershipStyle::Directive => 0.7,  // Less initiative for subordinates
            LeadershipStyle::Delegative => 1.3, // More initiative for subordinates
            LeadershipStyle::Participative => 1.1, // Moderate initiative
            LeadershipStyle::Adaptive => 1.2,   // Situational initiative
        }
    }
    
    /// Get coordination modifier based on leadership style
    pub fn coordination_modifier(&self) -> f32 {
        match self {
            LeadershipStyle::Directive => 1.2,  // Better coordination through direct control
            LeadershipStyle::Delegative => 0.9, // Potentially less coordination
            LeadershipStyle::Participative => 1.3, // Best coordination through collaboration
            LeadershipStyle::Adaptive => 1.1,   // Good coordination adapting to situation
        }
    }
}

/// Command and control structure for a formation
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommandStructure {
    /// Name of this command structure
    pub name: String,
    
    /// Rank of the commanding officer
    pub commanding_officer_rank: Option<Rank>,
    
    /// Name of the commanding officer
    pub commanding_officer_name: Option<String>,
    
    /// Leadership style
    pub leadership_style: LeadershipStyle,
    
    /// Current command effectiveness
    pub effectiveness: CommandEffectiveness,
    
    /// Command level (tactical, operational, strategic)
    pub level: CommandLevel,
    
    /// Degradation factors affecting command effectiveness
    pub degradation_factors: Vec<String>,
    
    /// Enhancement factors improving command effectiveness
    pub enhancement_factors: Vec<String>,
    
    /// Command staff specialties and capabilities
    pub staff_capabilities: HashMap<String, f32>,
}

impl CommandStructure {
    /// Create a new command structure with default values
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            commanding_officer_rank: None,
            commanding_officer_name: None,
            leadership_style: LeadershipStyle::Adaptive,
            effectiveness: CommandEffectiveness::Average,
            level: CommandLevel::Tactical,
            degradation_factors: Vec::new(),
            enhancement_factors: Vec::new(),
            staff_capabilities: HashMap::new(),
        }
    }
    
    /// Set the commanding officer rank
    pub fn with_commanding_officer_rank(mut self, rank: Rank) -> Self {
        self.commanding_officer_rank = Some(rank);
        self
    }
    
    /// Set the commanding officer name
    pub fn with_commanding_officer_name(mut self, name: impl Into<String>) -> Self {
        self.commanding_officer_name = Some(name.into());
        self
    }
    
    /// Set the leadership style
    pub fn with_leadership_style(mut self, style: LeadershipStyle) -> Self {
        self.leadership_style = style;
        self
    }
    
    /// Set the command effectiveness
    pub fn with_effectiveness(mut self, effectiveness: CommandEffectiveness) -> Self {
        self.effectiveness = effectiveness;
        self
    }
    
    /// Set the command level
    pub fn with_level(mut self, level: CommandLevel) -> Self {
        self.level = level;
        self
    }
    
    /// Add a degradation factor
    pub fn add_degradation_factor(mut self, factor: impl Into<String>) -> Self {
        self.degradation_factors.push(factor.into());
        self
    }
    
    /// Add an enhancement factor
    pub fn add_enhancement_factor(mut self, factor: impl Into<String>) -> Self {
        self.enhancement_factors.push(factor.into());
        self
    }
    
    /// Add a staff capability
    pub fn add_staff_capability(mut self, capability: impl Into<String>, effectiveness: f32) -> Self {
        self.staff_capabilities.insert(capability.into(), effectiveness);
        self
    }
    
    /// Calculate the overall command modifier
    pub fn command_modifier(&self) -> f32 {
        let base_effectiveness = self.effectiveness.as_multiplier();
        let leadership_initiative = self.leadership_style.initiative_modifier();
        let leadership_coordination = self.leadership_style.coordination_modifier();
        
        // Calculate degradation effect
        let degradation_factor = 1.0 - (self.degradation_factors.len() as f32 * 0.1).min(0.5);
        
        // Calculate enhancement effect
        let enhancement_factor = 1.0 + (self.enhancement_factors.len() as f32 * 0.1).min(0.5);
        
        // Calculate staff capability effect
        let staff_effect = if self.staff_capabilities.is_empty() {
            1.0
        } else {
            let total: f32 = self.staff_capabilities.values().sum();
            let average = total / self.staff_capabilities.len() as f32;
            
            // Scale between 0.8 and 1.2
            0.8 + (average * 0.4)
        };
        
        // Calculate final modifier, clamped to reasonable range
        (base_effectiveness * leadership_initiative * leadership_coordination * 
         degradation_factor * enhancement_factor * staff_effect).clamp(0.2, 2.0)
    }
    
    /// Apply communications degradation
    pub fn degrade_communications(&mut self, reason: impl Into<String>) -> CombatResult<()> {
        self.degradation_factors.push(reason.into());
        
        // Reduce effectiveness based on number of degradation factors
        self.effectiveness = match self.degradation_factors.len() {
            0 => self.effectiveness, // No change
            1 => match self.effectiveness {
                CommandEffectiveness::Excellent => CommandEffectiveness::Good,
                CommandEffectiveness::Good => CommandEffectiveness::Average,
                CommandEffectiveness::Average => CommandEffectiveness::Poor,
                CommandEffectiveness::Poor => CommandEffectiveness::Degraded,
                CommandEffectiveness::Degraded | CommandEffectiveness::Broken => CommandEffectiveness::Broken,
            },
            2..=3 => match self.effectiveness {
                CommandEffectiveness::Excellent | CommandEffectiveness::Good => CommandEffectiveness::Poor,
                CommandEffectiveness::Average | CommandEffectiveness::Poor => CommandEffectiveness::Degraded,
                CommandEffectiveness::Degraded | CommandEffectiveness::Broken => CommandEffectiveness::Broken,
            },
            _ => CommandEffectiveness::Broken, // Many degradation factors
        };
        
        Ok(())
    }
    
    /// Improve command effectiveness
    pub fn improve_communications(&mut self, reason: impl Into<String>) -> CombatResult<()> {
        self.enhancement_factors.push(reason.into());
        
        // Improve effectiveness based on number of enhancement factors vs degradation factors
        let net_factors = self.enhancement_factors.len() as isize - self.degradation_factors.len() as isize;
        
        self.effectiveness = match net_factors {
            n if n <= -3 => CommandEffectiveness::Broken,
            -2 => CommandEffectiveness::Degraded,
            -1 => CommandEffectiveness::Poor,
            0 => CommandEffectiveness::Average,
            1 => CommandEffectiveness::Good,
            _ => CommandEffectiveness::Excellent,
        };
        
        Ok(())
    }
    
    /// Clear all degradation factors
    pub fn reset_degradation_factors(&mut self) {
        self.degradation_factors.clear();
        
        // Recalculate effectiveness based on enhancement factors
        self.effectiveness = match self.enhancement_factors.len() {
            0 => CommandEffectiveness::Average,
            1 => CommandEffectiveness::Good,
            _ => CommandEffectiveness::Excellent,
        };
    }
}

/// Factory methods for creating common command structures
pub mod factories {
    use super::*;
    
    /// Create a platoon command structure
    pub fn platoon_command(name: impl Into<String>) -> CommandStructure {
        let name = name.into();
        CommandStructure::new(name)
            .with_commanding_officer_rank(Rank::FirstLieutenant)
            .with_level(CommandLevel::Tactical)
            .add_staff_capability("Small Unit Tactics", 0.9)
            .add_enhancement_factor("Direct Line of Sight")
    }
    
    /// Create a company command structure
    pub fn company_command(name: impl Into<String>) -> CommandStructure {
        let name = name.into();
        CommandStructure::new(name)
            .with_commanding_officer_rank(Rank::Captain)
            .with_level(CommandLevel::Tactical)
            .add_staff_capability("Company Tactics", 0.9)
            .add_staff_capability("Communications", 0.8)
            .add_enhancement_factor("Company Radio Net")
    }
    
    /// Create a battalion command structure
    pub fn battalion_command(name: impl Into<String>) -> CommandStructure {
        let name = name.into();
        CommandStructure::new(name)
            .with_commanding_officer_rank(Rank::LieutenantColonel)
            .with_level(CommandLevel::Tactical)
            .add_staff_capability("Battalion Operations", 0.9)
            .add_staff_capability("Intelligence", 0.8)
            .add_staff_capability("Logistics", 0.8)
            .add_staff_capability("Fire Support", 0.7)
            .add_enhancement_factor("Battalion Command Post")
            .add_enhancement_factor("Tactical Operations Center")
    }
    
    /// Create a brigade command structure
    pub fn brigade_command(name: impl Into<String>) -> CommandStructure {
        let name = name.into();
        CommandStructure::new(name)
            .with_commanding_officer_rank(Rank::Colonel)
            .with_level(CommandLevel::Operational)
            .add_staff_capability("Brigade Operations", 0.9)
            .add_staff_capability("Intelligence", 0.8)
            .add_staff_capability("Logistics", 0.8)
            .add_staff_capability("Planning", 0.9)
            .add_staff_capability("Air Support", 0.7)
            .add_enhancement_factor("Brigade Headquarters")
            .add_enhancement_factor("Command and Control Systems")
            .add_enhancement_factor("Staff Officers")
    }
    
    /// Create a division command structure
    pub fn division_command(name: impl Into<String>) -> CommandStructure {
        let name = name.into();
        CommandStructure::new(name)
            .with_commanding_officer_rank(Rank::MajorGeneral)
            .with_level(CommandLevel::Operational)
            .add_staff_capability("Division Operations", 0.9)
            .add_staff_capability("Intelligence", 0.9)
            .add_staff_capability("Logistics", 0.9)
            .add_staff_capability("Planning", 0.9)
            .add_staff_capability("Air Support", 0.8)
            .add_staff_capability("Special Operations", 0.7)
            .add_enhancement_factor("Division Headquarters")
            .add_enhancement_factor("Advanced C2 Systems")
            .add_enhancement_factor("Full Staff Complement")
            .add_enhancement_factor("Satellite Communications")
    }
} 