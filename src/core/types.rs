//! Fundamental types for the FMUS-Combat library.
//!
//! This module defines the core types that are used throughout the library.

use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// A unique identifier for entities in the combat system
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EntityId(pub String);

impl EntityId {
    /// Create a new EntityId
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    /// Try to convert to UnitId
    pub fn as_unit_id(&self) -> Option<UnitId> {
        if self.0.starts_with("unit-") {
            Some(UnitId::new(self.0.clone()))
        } else {
            None
        }
    }

    /// Try to convert to FormationId
    pub fn as_formation_id(&self) -> Option<FormationId> {
        if self.0.starts_with("formation-") {
            Some(FormationId::new(self.0.clone()))
        } else {
            None
        }
    }
}

impl fmt::Display for EntityId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A type alias for UnitId
pub type UnitId = EntityId;

/// A type alias for FormationId
pub type FormationId = EntityId;

/// A type alias for MissionId
pub type MissionId = EntityId;

/// A type alias for CampaignId
pub type CampaignId = EntityId;

/// A type alias for DoctrineId
pub type DoctrineId = EntityId;

/// A type alias for TacticId
pub type TacticId = EntityId;

/// Represents the strength of a military unit
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UnitStrength {
    /// Number of personnel in the unit
    pub personnel: u32,
    /// Percentage of personnel that are combat effective (0.0-1.0)
    pub effectiveness: f32,
}

impl UnitStrength {
    /// Create a new UnitStrength with default effectiveness of 1.0
    pub fn new(personnel: u32) -> Self {
        Self {
            personnel,
            effectiveness: 1.0,
        }
    }

    /// Create a UnitStrength with specified personnel and effectiveness
    pub fn with_effectiveness(personnel: u32, effectiveness: f32) -> Self {
        let clamped_effectiveness = effectiveness.clamp(0.0, 1.0);
        Self {
            personnel,
            effectiveness: clamped_effectiveness,
        }
    }

    /// Get the effective combat strength
    pub fn effective_strength(&self) -> f32 {
        self.personnel as f32 * self.effectiveness
    }

    /// Check if unit is destroyed (very low strength)
    pub fn is_destroyed(&self) -> bool {
        self.personnel == 0 || self.effectiveness < 0.1
    }
}

/// Represents the readiness level of a military unit
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Readiness {
    /// Unit is in excellent condition
    Excellent,
    /// Unit is fully ready for operations
    High,
    /// Unit is moderately ready for operations
    Medium,
    /// Unit is minimally ready for operations
    Low,
    /// Unit is not ready for operations
    NotReady,
}

impl Readiness {
    /// Convert readiness to a numeric multiplier (0.0-1.0)
    pub fn as_multiplier(&self) -> f32 {
        match self {
            Readiness::Excellent => 1.2,
            Readiness::High => 1.0,
            Readiness::Medium => 0.75,
            Readiness::Low => 0.5,
            Readiness::NotReady => 0.2,
        }
    }
}

/// Represents the morale level of a military unit
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Morale {
    /// Unit has excellent morale
    Excellent,
    /// Unit has good morale
    Good,
    /// Unit has average morale
    Average,
    /// Unit has poor morale
    Poor,
    /// Unit has very low morale
    VeryLow,
    /// Unit is in a state of panic or routing
    Broken,
}

impl Morale {
    /// Convert morale to a numeric multiplier (0.0-1.3)
    pub fn as_multiplier(&self) -> f32 {
        match self {
            Morale::Excellent => 1.3,
            Morale::Good => 1.1,
            Morale::Average => 1.0,
            Morale::Poor => 0.8,
            Morale::VeryLow => 0.6,
            Morale::Broken => 0.3,
        }
    }
}

/// Represents the training level of a military unit
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum TrainingLevel {
    /// Elite units with exceptional training
    Elite,
    /// Veteran units with extensive experience
    Veteran,
    /// Regular units with standard training
    Regular,
    /// Green units with minimal training
    Green,
    /// Militia or conscript units with little formal training
    Militia,
}

impl TrainingLevel {
    /// Convert training level to a numeric multiplier (0.6-1.4)
    pub fn as_multiplier(&self) -> f32 {
        match self {
            TrainingLevel::Elite => 1.4,
            TrainingLevel::Veteran => 1.2,
            TrainingLevel::Regular => 1.0,
            TrainingLevel::Green => 0.8,
            TrainingLevel::Militia => 0.6,
        }
    }
}

/// Represents the experience level of a military unit
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Experience {
    /// Unit has extensive combat experience
    Combat,
    /// Unit has some combat experience
    Limited,
    /// Unit has no combat experience
    None,
}

impl Experience {
    /// Convert experience to a numeric multiplier (0.7-1.3)
    pub fn as_multiplier(&self) -> f32 {
        match self {
            Experience::Combat => 1.3,
            Experience::Limited => 1.0,
            Experience::None => 0.7,
        }
    }
}

/// Represents a basic equipment type
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EquipmentType {
    /// Small arms (rifles, pistols, etc.)
    Rifle,
    /// Machine guns
    MachineGun,
    /// Grenade launchers
    GrenadeLauncher,
    /// Anti-tank weapons
    AntiTank,
    /// Mortars
    Mortar,
    /// Vehicles
    Vehicle(String),
    /// Aircraft
    Aircraft(String),
    /// Naval vessels
    Naval(String),
    /// Artillery pieces
    Artillery(String),
    /// Generic weapon with a name
    Weapon(String),
    /// Generic equipment with a name
    Other(String),
}

/// Represents a piece of military equipment
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Equipment {
    /// Type of equipment
    pub equipment_type: EquipmentType,
    /// Quantity of this equipment
    pub quantity: u32,
    /// Operational effectiveness (0.0-1.0)
    pub operational: f32,
}

impl Equipment {
    /// Create a new Equipment instance
    pub fn new(equipment_type: EquipmentType, quantity: u32) -> Self {
        Self {
            equipment_type,
            quantity,
            operational: 1.0,
        }
    }

    /// Create equipment with specific operational effectiveness
    pub fn with_operational(equipment_type: EquipmentType, quantity: u32, operational: f32) -> Self {
        let operational = operational.clamp(0.0, 1.0);
        Self {
            equipment_type,
            quantity,
            operational,
        }
    }

    /// Create rifle equipment
    pub fn rifle(quantity: u32) -> Self {
        Self::new(EquipmentType::Rifle, quantity)
    }

    /// Create machine gun equipment
    pub fn machine_gun(quantity: u32) -> Self {
        Self::new(EquipmentType::MachineGun, quantity)
    }

    /// Create grenade launcher equipment
    pub fn grenade_launcher(quantity: u32) -> Self {
        Self::new(EquipmentType::GrenadeLauncher, quantity)
    }

    /// Get the effective quantity considering operational status
    pub fn effective_quantity(&self) -> f32 {
        self.quantity as f32 * self.operational
    }
}

/// Represents a military unit type
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum UnitType {
    // Land forces
    /// Infantry units
    Infantry,
    /// Mechanized infantry units
    MechanizedInfantry,
    /// Armor/tank units
    Armor,
    /// Artillery units
    Artillery,
    /// Air defense units
    AirDefense,
    /// Engineer units
    Engineer,
    /// Reconnaissance units
    Reconnaissance,
    
    // Air forces
    /// Fighter aircraft
    Fighter,
    /// Bomber aircraft
    Bomber,
    /// Transport aircraft
    Transport,
    /// Helicopter units
    Helicopter,
    /// Unmanned aerial vehicles
    UAV,
    /// Generic aircraft
    Aircraft,
    /// Aviation units (general)
    Aviation,

    // Naval forces
    /// Carrier vessels
    Carrier,
    /// Cruiser vessels
    Cruiser,
    /// Destroyer vessels
    Destroyer,
    /// Frigate vessels
    Frigate,
    /// Submarine vessels
    Submarine,
    /// Amphibious vessels
    Amphibious,
    /// Generic naval unit
    Naval,

    // Special forces
    /// Special operations forces
    SpecialForces,
    /// Support units
    Support,
    
    // Support
    /// Logistics and support units
    Logistics,
    /// Command and control units
    Command,
    /// Medical units
    Medical,
    
    /// Generic unit type with a name
    Other(String),
}

impl fmt::Display for UnitType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UnitType::Infantry => write!(f, "Infantry"),
            UnitType::MechanizedInfantry => write!(f, "Mechanized Infantry"),
            UnitType::Armor => write!(f, "Armor"),
            UnitType::Artillery => write!(f, "Artillery"),
            UnitType::AirDefense => write!(f, "Air Defense"),
            UnitType::Engineer => write!(f, "Engineer"),
            UnitType::Reconnaissance => write!(f, "Reconnaissance"),
            UnitType::Fighter => write!(f, "Fighter"),
            UnitType::Bomber => write!(f, "Bomber"),
            UnitType::Transport => write!(f, "Transport"),
            UnitType::Helicopter => write!(f, "Helicopter"),
            UnitType::UAV => write!(f, "UAV"),
            UnitType::Aircraft => write!(f, "Aircraft"),
            UnitType::Aviation => write!(f, "Aviation"),
            UnitType::Carrier => write!(f, "Carrier"),
            UnitType::Cruiser => write!(f, "Cruiser"),
            UnitType::Destroyer => write!(f, "Destroyer"),
            UnitType::Frigate => write!(f, "Frigate"),
            UnitType::Submarine => write!(f, "Submarine"),
            UnitType::Amphibious => write!(f, "Amphibious"),
            UnitType::Naval => write!(f, "Naval"),
            UnitType::SpecialForces => write!(f, "Special Forces"),
            UnitType::Support => write!(f, "Support"),
            UnitType::Logistics => write!(f, "Logistics"),
            UnitType::Command => write!(f, "Command"),
            UnitType::Medical => write!(f, "Medical"),
            UnitType::Other(name) => write!(f, "{}", name),
        }
    }
}

/// Domain of military operations
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Domain {
    /// Land warfare
    Land,
    /// Air warfare
    Air,
    /// Naval warfare
    Naval,
    /// Space operations
    Space,
    /// Cyber warfare
    Cyber,
    /// Electronic warfare
    Electronic,
    /// Special operations
    Special,
}

impl fmt::Display for Domain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Domain::Land => write!(f, "Land"),
            Domain::Air => write!(f, "Air"),
            Domain::Naval => write!(f, "Naval"),
            Domain::Space => write!(f, "Space"),
            Domain::Cyber => write!(f, "Cyber"),
            Domain::Electronic => write!(f, "Electronic"),
            Domain::Special => write!(f, "Special"),
        }
    }
}

impl FromStr for Domain {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "land" => Ok(Domain::Land),
            "air" => Ok(Domain::Air),
            "naval" | "sea" | "maritime" => Ok(Domain::Naval),
            "space" => Ok(Domain::Space),
            "cyber" => Ok(Domain::Cyber),
            "electronic" | "ew" => Ok(Domain::Electronic),
            "special" | "sof" => Ok(Domain::Special),
            _ => Err(format!("Unknown domain: {}", s)),
        }
    }
}

/// Basic capability of a military unit
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Capability {
    /// Name of the capability
    pub name: String,
    /// Effectiveness of the capability (0.0-1.0)
    pub effectiveness: f32,
    /// Domain this capability operates in
    pub domain: Domain,
}

impl Capability {
    /// Create a new capability
    pub fn new(name: impl Into<String>, domain: Domain) -> Self {
        Self {
            name: name.into(),
            effectiveness: 1.0,
            domain,
        }
    }

    /// Create a capability with specific effectiveness
    pub fn with_effectiveness(name: impl Into<String>, domain: Domain, effectiveness: f32) -> Self {
        let effectiveness = effectiveness.clamp(0.0, 1.0);
        Self {
            name: name.into(),
            effectiveness,
            domain,
        }
    }
}

/// Mission type enum
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MissionType {
    /// Offensive operations
    Offensive,
    /// Defensive operations
    Defensive,
    /// Stability operations
    Stability,
    /// Reconnaissance operations
    Reconnaissance,
    /// Strike operations
    Strike,
    /// Attack operations
    Attack,
    /// Defend operations
    Defend,
    /// Ambush operations
    Ambush,
    /// Patrol operations
    Patrol,
    /// Support operations
    Support,
}

impl fmt::Display for MissionType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MissionType::Offensive => write!(f, "Offensive"),
            MissionType::Defensive => write!(f, "Defensive"),
            MissionType::Stability => write!(f, "Stability"),
            MissionType::Reconnaissance => write!(f, "Reconnaissance"),
            MissionType::Strike => write!(f, "Strike"),
            MissionType::Support => write!(f, "Support"),
            MissionType::Attack => write!(f, "Attack"),
            MissionType::Defend => write!(f, "Defend"),
            MissionType::Ambush => write!(f, "Ambush"),
            MissionType::Patrol => write!(f, "Patrol"),
        }
    }
}

/// Target type for objectives
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TargetType {
    /// Command and control centers
    CommandCenter,
    /// Airfields and air bases
    Airfield,
    /// Naval bases
    NavalBase,
    /// Supply depots
    SupplyDepot,
    /// Bridges
    Bridge,
    /// Roads
    Road,
    /// Power plants
    PowerPlant,
    /// Enemy forces
    EnemyForce(UnitType),
    /// Specific enemy unit
    EnemyUnit(UnitId),
    /// Artillery units
    EnemyArtillery,
    /// Air defense units
    EnemyAirDefense,
    /// Unknown target type
    Unknown,
    /// Generic target with a name
    Other(String),
}

/// Types of objectives
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum ObjectiveType {
    /// Hold/defend an area
    Hold,
    /// Capture an area or target
    Capture,
    /// Reconnaissance mission
    Recon,
    /// Destroy a target
    Destroy,
    /// Delay enemy forces
    Delay,
    /// Disrupt enemy operations
    Disrupt,
}

/// Objective for missions
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Objective {
    /// Capture a geographic area
    Capture(String),
    /// Secure a geographic area
    Secure(String),
    /// Destroy a target
    Destroy(TargetType),
    /// Defend a geographic area
    Defend(String),
    /// Delay enemy forces
    Delay(String),
    /// Disrupt enemy operations
    Disrupt(String),
    /// Gather intelligence
    GatherIntel(String),
    /// Capture a position
    CapturePosition,
    /// Hold a position
    HoldPosition,
    /// Secure an area
    SecureArea,
    /// Destroy a target
    DestroyTarget,
    /// Support friendly forces
    Support(String),
    /// Generic objective with a description
    Other(String),
}

impl Objective {
    /// Create a new objective
    pub fn new(objective_type: ObjectiveType, description: String, position: crate::core::geo::Position) -> Self {
        match objective_type {
            ObjectiveType::Hold => Objective::Defend(description),
            ObjectiveType::Capture => Objective::Capture(description),
            ObjectiveType::Recon => Objective::GatherIntel(description),
            ObjectiveType::Destroy => Objective::Destroy(TargetType::Other(description)),
            ObjectiveType::Delay => Objective::Delay(description),
            ObjectiveType::Disrupt => Objective::Disrupt(description),
        }
    }
}

impl fmt::Display for Objective {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Objective::Capture(area) => write!(f, "Capture {}", area),
            Objective::Secure(area) => write!(f, "Secure {}", area),
            Objective::Destroy(target) => write!(f, "Destroy {:?}", target),
            Objective::Defend(area) => write!(f, "Defend {}", area),
            Objective::Delay(description) => write!(f, "Delay {}", description),
            Objective::Disrupt(description) => write!(f, "Disrupt {}", description),
            Objective::GatherIntel(description) => write!(f, "Gather intel on {}", description),
            Objective::Support(description) => write!(f, "Support {}", description),
            Objective::Other(description) => write!(f, "{}", description),
            Objective::CapturePosition => write!(f, "Capture Position"),
            Objective::HoldPosition => write!(f, "Hold Position"),
            Objective::SecureArea => write!(f, "Secure Area"),
            Objective::DestroyTarget => write!(f, "Destroy Target"),
        }
    }
}

/// Time frame for operations
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TimeFrame {
    /// Start time in hours from H-Hour
    pub start: f32,
    /// End time in hours from H-Hour
    pub end: Option<f32>,
}

impl TimeFrame {
    /// Create a new time frame with a start time
    pub fn new(start: f32) -> Self {
        Self {
            start,
            end: None,
        }
    }

    /// Create a time frame with start and end times
    pub fn with_end(start: f32, end: f32) -> Self {
        Self {
            start,
            end: Some(end),
        }
    }

    /// Check if a given time is within this time frame
    pub fn contains(&self, time: f32) -> bool {
        if time < self.start {
            return false;
        }
        
        match self.end {
            Some(end) => time <= end,
            None => true,
        }
    }

    /// Get the duration of the time frame
    pub fn duration(&self) -> Option<f32> {
        self.end.map(|end| end - self.start)
    }
}

/// Strategic objective
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum StrategicObjective {
    /// Defeat enemy forces
    Defeat(String),
    /// Deter enemy action
    Deter(String),
    /// Liberate a geographic area
    Liberate(String),
    /// Control territory
    TerritoryControl,
    /// Secure a geographic area
    Secure(String),
    /// Stabilize a region
    Stabilize(String),
    /// Defend a position
    DefendPosition,
    /// Capture an objective
    CaptureObjective,
    /// Generic strategic objective with a description
    Other(String),
}

impl fmt::Display for StrategicObjective {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StrategicObjective::Defeat(description) => write!(f, "Defeat {}", description),
            StrategicObjective::Deter(description) => write!(f, "Deter {}", description),
            StrategicObjective::Liberate(area) => write!(f, "Liberate {}", area),
            StrategicObjective::Secure(area) => write!(f, "Secure {}", area),
            StrategicObjective::Stabilize(region) => write!(f, "Stabilize {}", region),
            StrategicObjective::DefendPosition => write!(f, "Defend Position"),
            StrategicObjective::CaptureObjective => write!(f, "Capture Objective"),
            StrategicObjective::Other(description) => write!(f, "{}", description),
            StrategicObjective::TerritoryControl => write!(f, "Territory Control"),
        }
    }
}

/// Campaign phase
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CampaignPhase {
    /// Name of the phase
    pub name: String,
    /// Objectives for this phase
    pub objectives: Vec<Objective>,
    /// Time frame for this phase
    pub time_frame: Option<TimeFrame>,
}

impl CampaignPhase {
    /// Create a new campaign phase
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            objectives: Vec::new(),
            time_frame: None,
        }
    }

    /// Add an objective to this phase
    pub fn add_objective(&mut self, objective: Objective) {
        self.objectives.push(objective);
    }

    /// Set the time frame for this phase
    pub fn set_time_frame(&mut self, time_frame: TimeFrame) {
        self.time_frame = Some(time_frame);
    }
}

/// Principle of doctrine
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Principle {
    /// Objective - Direct every military operation toward a clearly defined, decisive, and attainable objective
    Objective,
    /// Offensive - Seize, retain, and exploit the initiative
    Offensive,
    /// Mass - Concentrate combat power at the decisive place and time
    Mass,
    /// Economy of Force - Employ all combat power available in the most effective way possible
    EconomyOfForce,
    /// Maneuver - Place the enemy in a position of disadvantage through the flexible application of combat power
    Maneuver,
    /// Unity of Command - For every objective, ensure unity of effort under one responsible commander
    UnityOfCommand,
    /// Security - Never permit the enemy to acquire an unexpected advantage
    Security,
    /// Surprise - Strike the enemy at a time, at a place, or in a manner for which he is unprepared
    Surprise,
    /// Simplicity - Prepare clear, uncomplicated plans and clear, concise orders to ensure thorough understanding
    Simplicity,
    /// Initiative - Set or change the terms of battle by action
    Initiative,
    /// Depth - Extend operations in space, time, and resources to affect the adversary's cohesion
    Depth,
    /// Synchronization - Arrange activities in time, space, and purpose to mass maximum relative combat power
    Synchronization,
    /// Versatility - Units trained for warfighting adapt quickly to mission changes
    Versatility,
}

impl fmt::Display for Principle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Principle::Objective => write!(f, "Objective"),
            Principle::Offensive => write!(f, "Offensive"),
            Principle::Mass => write!(f, "Mass"),
            Principle::EconomyOfForce => write!(f, "Economy of Force"),
            Principle::Maneuver => write!(f, "Maneuver"),
            Principle::UnityOfCommand => write!(f, "Unity of Command"),
            Principle::Security => write!(f, "Security"),
            Principle::Surprise => write!(f, "Surprise"),
            Principle::Simplicity => write!(f, "Simplicity"),
            Principle::Initiative => write!(f, "Initiative"),
            Principle::Depth => write!(f, "Depth"),
            Principle::Synchronization => write!(f, "Synchronization"),
            Principle::Versatility => write!(f, "Versatility"),
        }
    }
}

/// Side in a combat operation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Side {
    /// Blue forces (friendly)
    Blue,
    /// Red forces (enemy)
    Red,
    /// Green forces (neutral)
    Green,
    /// White forces (civilian)
    White,
    /// Side A (generic)
    SideA,
    /// Side B (generic)
    SideB,
}

impl fmt::Display for Side {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Side::Blue => write!(f, "Blue"),
            Side::Red => write!(f, "Red"),
            Side::Green => write!(f, "Green"),
            Side::White => write!(f, "White"),
            Side::SideA => write!(f, "Side A"),
            Side::SideB => write!(f, "Side B"),
        }
    }
}

/// Type of tactic execution
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TacticExecution {
    /// Simple tactic that applies a modifier
    Simple {
        /// Combat effectiveness modifier
        combat_modifier: f32,
        /// Movement speed modifier
        speed_modifier: f32,
        /// Detection chance modifier
        detection_modifier: f32,
    },
    /// Complex tactic that uses a callback function
    Complex {
        /// Description of the complex tactic
        description: String,
    },
}

/// Realism level of simulation
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum RealismLevel {
    /// Basic realism for simple simulations
    Basic,
    /// Standard realism for most use cases
    Standard,
    /// High realism for detailed simulations
    High,
    /// Ultra-realistic simulation
    Ultra,
}

/// Priority levels for objectives and tasks
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Priority {
    /// Low priority
    Low,
    /// Medium priority
    Medium,
    /// High priority
    High,
    /// Critical priority
    Critical,
}

/// Detail level of simulation
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum DetailLevel {
    /// Low detail for fast simulations
    Low,
    /// Medium detail for balanced simulations
    Medium,
    /// High detail for comprehensive simulations
    High,
}

/// Simulation precision level
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum SimulationPrecision {
    /// Low precision for fast simulations
    Low,
    /// Medium precision for balanced simulations
    Medium,
    /// High precision for accurate simulations
    High,
}

/// Time of day for operations
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum TimeOfDay {
    /// Dawn hours
    Dawn,
    /// Day hours
    Day,
    /// Dusk hours
    Dusk,
    /// Night hours
    Night,
}

impl TimeOfDay {
    /// Get visibility modifier based on time of day
    pub fn visibility_modifier(&self) -> f32 {
        match self {
            TimeOfDay::Dawn => 0.7,
            TimeOfDay::Day => 1.0,
            TimeOfDay::Dusk => 0.7,
            TimeOfDay::Night => 0.3,
        }
    }
}

/// Comparison metric for force analysis
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ComparisonMetric {
    /// Overall combat power
    CombatPower,
    /// Mobility and maneuverability
    Mobility,
    /// Firepower
    Firepower,
    /// Protection and survivability
    Protection,
    /// Command, control, communications
    C3,
    /// Intelligence, surveillance, reconnaissance
    ISR,
    /// Logistics and sustainability
    Logistics,
    /// Training and readiness
    Training,
}

impl fmt::Display for ComparisonMetric {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ComparisonMetric::CombatPower => write!(f, "Combat Power"),
            ComparisonMetric::Mobility => write!(f, "Mobility"),
            ComparisonMetric::Firepower => write!(f, "Firepower"),
            ComparisonMetric::Protection => write!(f, "Protection"),
            ComparisonMetric::C3 => write!(f, "C3"),
            ComparisonMetric::ISR => write!(f, "ISR"),
            ComparisonMetric::Logistics => write!(f, "Logistics"),
            ComparisonMetric::Training => write!(f, "Training"),
        }
    }
} 