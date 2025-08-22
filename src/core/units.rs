//! Military unit constants and conversions for the FMUS-Combat library.
//!
//! This module defines military unit constants and unit size conversions.

use std::fmt;
use serde::{Deserialize, Serialize};

/// Standard NATO unit sizes
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum UnitSize {
    /// Individual unit (1 person/vehicle)
    Individual,
    /// Fire Team (4-5 soldiers)
    FireTeam,
    /// Section (6-8 soldiers)
    Section,
    /// Squad (8-12 soldiers)
    Squad,
    /// Platoon (16-50 soldiers)
    Platoon,
    /// Company (80-250 soldiers)
    Company,
    /// Battalion (300-1000 soldiers)
    Battalion,
    /// Regiment (1000-3000 soldiers)
    Regiment,
    /// Brigade (3000-5000 soldiers)
    Brigade,
    /// Division (10000-20000 soldiers)
    Division,
    /// Corps (20000-45000 soldiers)
    Corps,
    /// Army (50000+ soldiers)
    Army,
    /// Army Group (multiple armies)
    ArmyGroup,
}

impl UnitSize {
    /// Get the typical personnel count for this unit size
    pub fn typical_personnel(&self) -> u32 {
        match self {
            UnitSize::Individual => 1,
            UnitSize::FireTeam => 4,
            UnitSize::Section => 8,
            UnitSize::Squad => 10,
            UnitSize::Platoon => 30,
            UnitSize::Company => 150,
            UnitSize::Battalion => 600,
            UnitSize::Regiment => 2000,
            UnitSize::Brigade => 4000,
            UnitSize::Division => 15000,
            UnitSize::Corps => 30000,
            UnitSize::Army => 100000,
            UnitSize::ArmyGroup => 300000,
        }
    }
    
    /// Get the typical number of subunits for this unit size
    pub fn typical_subunits(&self) -> u32 {
        match self {
            UnitSize::Individual => 1,
            UnitSize::FireTeam => 1,
            UnitSize::Section => 1,
            UnitSize::Squad => 3,       // 3 fire teams per squad
            UnitSize::Platoon => 3,     // 3 squads per platoon
            UnitSize::Company => 3,     // 3-4 platoons per company
            UnitSize::Battalion => 3,   // 3-5 companies per battalion
            UnitSize::Regiment => 3,    // 3 battalions per regiment
            UnitSize::Brigade => 3,     // 3-5 battalions/regiments per brigade
            UnitSize::Division => 3,    // 3 brigades per division
            UnitSize::Corps => 3,       // 2-5 divisions per corps
            UnitSize::Army => 3,        // 2-5 corps per army
            UnitSize::ArmyGroup => 3,   // 2+ armies per army group
        }
    }
    
    /// Get the next larger unit size
    pub fn next_larger(&self) -> Option<UnitSize> {
        match self {
            UnitSize::Individual => Some(UnitSize::FireTeam),
            UnitSize::FireTeam => Some(UnitSize::Squad),
            UnitSize::Section => Some(UnitSize::Squad),
            UnitSize::Squad => Some(UnitSize::Platoon),
            UnitSize::Platoon => Some(UnitSize::Company),
            UnitSize::Company => Some(UnitSize::Battalion),
            UnitSize::Battalion => Some(UnitSize::Regiment),
            UnitSize::Regiment => Some(UnitSize::Brigade),
            UnitSize::Brigade => Some(UnitSize::Division),
            UnitSize::Division => Some(UnitSize::Corps),
            UnitSize::Corps => Some(UnitSize::Army),
            UnitSize::Army => Some(UnitSize::ArmyGroup),
            UnitSize::ArmyGroup => None,
        }
    }
    
    /// Get the next smaller unit size
    pub fn next_smaller(&self) -> Option<UnitSize> {
        match self {
            UnitSize::Individual => None,
            UnitSize::FireTeam => Some(UnitSize::Individual),
            UnitSize::Section => Some(UnitSize::Individual),
            UnitSize::Squad => Some(UnitSize::FireTeam),
            UnitSize::Platoon => Some(UnitSize::Squad),
            UnitSize::Company => Some(UnitSize::Platoon),
            UnitSize::Battalion => Some(UnitSize::Company),
            UnitSize::Regiment => Some(UnitSize::Battalion),
            UnitSize::Brigade => Some(UnitSize::Regiment),
            UnitSize::Division => Some(UnitSize::Brigade),
            UnitSize::Corps => Some(UnitSize::Division),
            UnitSize::Army => Some(UnitSize::Corps),
            UnitSize::ArmyGroup => Some(UnitSize::Army),
        }
    }
}

impl fmt::Display for UnitSize {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UnitSize::Individual => write!(f, "Individual"),
            UnitSize::FireTeam => write!(f, "Fire Team"),
            UnitSize::Section => write!(f, "Section"),
            UnitSize::Squad => write!(f, "Squad"),
            UnitSize::Platoon => write!(f, "Platoon"),
            UnitSize::Company => write!(f, "Company"),
            UnitSize::Battalion => write!(f, "Battalion"),
            UnitSize::Regiment => write!(f, "Regiment"),
            UnitSize::Brigade => write!(f, "Brigade"),
            UnitSize::Division => write!(f, "Division"),
            UnitSize::Corps => write!(f, "Corps"),
            UnitSize::Army => write!(f, "Army"),
            UnitSize::ArmyGroup => write!(f, "Army Group"),
        }
    }
}

/// Standard NATO Symbol Code modifiers
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SymbolModifier {
    /// Headquarters
    Headquarters,
    /// Task Force
    TaskForce,
    /// Reserve
    Reserve,
    /// Damaged
    Damaged,
    /// Destroyed
    Destroyed,
    /// Reinforced
    Reinforced,
    /// Reduced
    Reduced,
}

impl fmt::Display for SymbolModifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SymbolModifier::Headquarters => write!(f, "Headquarters"),
            SymbolModifier::TaskForce => write!(f, "Task Force"),
            SymbolModifier::Reserve => write!(f, "Reserve"),
            SymbolModifier::Damaged => write!(f, "Damaged"),
            SymbolModifier::Destroyed => write!(f, "Destroyed"),
            SymbolModifier::Reinforced => write!(f, "Reinforced"),
            SymbolModifier::Reduced => write!(f, "Reduced"),
        }
    }
}

/// Representation of a position on the command hierarchy
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum CommandLevel {
    /// Tactical level (battalion and below)
    Tactical,
    /// Operational level (brigade to corps)
    Operational,
    /// Strategic level (army and above)
    Strategic,
}

impl CommandLevel {
    /// Determine the command level for a given unit size
    pub fn from_unit_size(size: UnitSize) -> Self {
        match size {
            UnitSize::Individual | UnitSize::FireTeam | UnitSize::Section | UnitSize::Squad | UnitSize::Platoon |
            UnitSize::Company | UnitSize::Battalion => CommandLevel::Tactical,
            
            UnitSize::Regiment | UnitSize::Brigade | UnitSize::Division | 
            UnitSize::Corps => CommandLevel::Operational,
            
            UnitSize::Army | UnitSize::ArmyGroup => CommandLevel::Strategic,
        }
    }
}

impl fmt::Display for CommandLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CommandLevel::Tactical => write!(f, "Tactical"),
            CommandLevel::Operational => write!(f, "Operational"),
            CommandLevel::Strategic => write!(f, "Strategic"),
        }
    }
}

/// Common military ranks
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Rank {
    // Enlisted
    /// Private
    Private,
    /// Corporal
    Corporal,
    /// Sergeant
    Sergeant,
    
    // Non-commissioned officers
    /// Staff Sergeant
    StaffSergeant,
    /// Sergeant First Class / Master Sergeant
    SergeantFirstClass,
    /// First Sergeant / Sergeant Major
    FirstSergeant,
    /// Command Sergeant Major
    CommandSergeantMajor,
    
    // Warrant Officers
    /// Warrant Officer
    WarrantOfficer,
    /// Chief Warrant Officer
    ChiefWarrantOfficer,
    
    // Commissioned Officers
    /// Second Lieutenant
    SecondLieutenant,
    /// First Lieutenant
    FirstLieutenant,
    /// Captain
    Captain,
    /// Major
    Major,
    /// Lieutenant Colonel
    LieutenantColonel,
    /// Colonel
    Colonel,
    
    // General Officers
    /// Brigadier General
    BrigadierGeneral,
    /// Major General
    MajorGeneral,
    /// Lieutenant General
    LieutenantGeneral,
    /// General
    General,
}

impl Rank {
    /// Get the typical unit size commanded by this rank
    pub fn typical_command(&self) -> Option<UnitSize> {
        match self {
            Rank::Private | Rank::Corporal => None,
            Rank::Sergeant => Some(UnitSize::FireTeam),
            Rank::StaffSergeant => Some(UnitSize::Squad),
            Rank::SergeantFirstClass | Rank::FirstSergeant => None,
            Rank::CommandSergeantMajor => None,
            Rank::WarrantOfficer | Rank::ChiefWarrantOfficer => None,
            Rank::SecondLieutenant | Rank::FirstLieutenant => Some(UnitSize::Platoon),
            Rank::Captain => Some(UnitSize::Company),
            Rank::Major | Rank::LieutenantColonel => Some(UnitSize::Battalion),
            Rank::Colonel => Some(UnitSize::Regiment),
            Rank::BrigadierGeneral => Some(UnitSize::Brigade),
            Rank::MajorGeneral => Some(UnitSize::Division),
            Rank::LieutenantGeneral => Some(UnitSize::Corps),
            Rank::General => Some(UnitSize::Army),
        }
    }
}

impl fmt::Display for Rank {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Rank::Private => write!(f, "Private"),
            Rank::Corporal => write!(f, "Corporal"),
            Rank::Sergeant => write!(f, "Sergeant"),
            Rank::StaffSergeant => write!(f, "Staff Sergeant"),
            Rank::SergeantFirstClass => write!(f, "Sergeant First Class"),
            Rank::FirstSergeant => write!(f, "First Sergeant"),
            Rank::CommandSergeantMajor => write!(f, "Command Sergeant Major"),
            Rank::WarrantOfficer => write!(f, "Warrant Officer"),
            Rank::ChiefWarrantOfficer => write!(f, "Chief Warrant Officer"),
            Rank::SecondLieutenant => write!(f, "Second Lieutenant"),
            Rank::FirstLieutenant => write!(f, "First Lieutenant"),
            Rank::Captain => write!(f, "Captain"),
            Rank::Major => write!(f, "Major"),
            Rank::LieutenantColonel => write!(f, "Lieutenant Colonel"),
            Rank::Colonel => write!(f, "Colonel"),
            Rank::BrigadierGeneral => write!(f, "Brigadier General"),
            Rank::MajorGeneral => write!(f, "Major General"),
            Rank::LieutenantGeneral => write!(f, "Lieutenant General"),
            Rank::General => write!(f, "General"),
        }
    }
}

/// Typical combat organization structure
pub const STANDARD_COMBAT_STRUCTURE: &[UnitSize] = &[
    UnitSize::FireTeam,
    UnitSize::Squad,
    UnitSize::Platoon,
    UnitSize::Company,
    UnitSize::Battalion,
    UnitSize::Brigade,
    UnitSize::Division,
    UnitSize::Corps,
    UnitSize::Army,
];

/// Convert between different unit measurement systems
pub mod conversions {
    /// Convert meters to feet
    pub fn meters_to_feet(meters: f64) -> f64 {
        meters * 3.28084
    }
    
    /// Convert feet to meters
    pub fn feet_to_meters(feet: f64) -> f64 {
        feet * 0.3048
    }
    
    /// Convert kilometers to miles
    pub fn km_to_miles(km: f64) -> f64 {
        km * 0.621371
    }
    
    /// Convert miles to kilometers
    pub fn miles_to_km(miles: f64) -> f64 {
        miles * 1.60934
    }
    
    /// Convert kilograms to pounds
    pub fn kg_to_lbs(kg: f64) -> f64 {
        kg * 2.20462
    }
    
    /// Convert pounds to kilograms
    pub fn lbs_to_kg(lbs: f64) -> f64 {
        lbs * 0.453592
    }
    
    /// Convert Celsius to Fahrenheit
    pub fn celsius_to_fahrenheit(celsius: f64) -> f64 {
        (celsius * 9.0 / 5.0) + 32.0
    }
    
    /// Convert Fahrenheit to Celsius
    pub fn fahrenheit_to_celsius(fahrenheit: f64) -> f64 {
        (fahrenheit - 32.0) * 5.0 / 9.0
    }
    
    /// Convert knots to kilometers per hour
    pub fn knots_to_kph(knots: f64) -> f64 {
        knots * 1.852
    }
    
    /// Convert kilometers per hour to knots
    pub fn kph_to_knots(kph: f64) -> f64 {
        kph / 1.852
    }
    
    /// Convert kilometers per hour to meters per second
    pub fn kph_to_mps(kph: f64) -> f64 {
        kph / 3.6
    }
    
    /// Convert meters per second to kilometers per hour
    pub fn mps_to_kph(mps: f64) -> f64 {
        mps * 3.6
    }
} 