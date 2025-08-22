//! Urban terrain modeling for the FMUS-Combat library.
//!
//! This module defines urban environments and their effects on military operations.

use crate::core::types::*;
use crate::core::geo::{Position, GeoArea};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use rand::Rng;

/// Urban terrain representation
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UrbanTerrain {
    /// Urban area identifier
    pub id: EntityId,
    /// Urban area name
    pub name: String,
    /// Geographic bounds
    pub bounds: GeoArea,
    /// Urban density
    pub density: UrbanDensity,
    /// Urban features
    pub features: Vec<UrbanFeature>,
    /// Building distribution
    pub buildings: HashMap<BuildingType, Vec<Building>>,
    /// Infrastructure elements
    pub infrastructure: Vec<Infrastructure>,
    /// Population density (people per km²)
    pub population_density: f32,
}

/// Urban density classifications
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum UrbanDensity {
    /// Rural/sparse development
    Rural,
    /// Suburban development
    Suburban,
    /// Urban development
    Urban,
    /// Dense urban development
    DenseUrban,
    /// Metropolitan/megacity
    Metropolitan,
}

/// Urban features affecting military operations
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum UrbanFeature {
    /// City center/downtown
    CityCenter {
        /// Building height average
        avg_building_height: f32,
        /// Street width average
        avg_street_width: f32,
    },
    /// Industrial area
    Industrial {
        /// Factory density
        factory_density: f32,
        /// Hazardous materials present
        hazmat_present: bool,
    },
    /// Residential area
    Residential {
        /// Housing type
        housing_type: HousingType,
        /// Population density
        population_density: f32,
    },
    /// Commercial district
    Commercial {
        /// Building density
        building_density: f32,
        /// Traffic density
        traffic_density: f32,
    },
    /// Transportation hub
    TransportHub {
        /// Hub type
        hub_type: TransportHubType,
        /// Capacity
        capacity: u32,
    },
    /// Park or green space
    GreenSpace {
        /// Area in square meters
        area: f32,
        /// Vegetation density
        vegetation_density: f32,
    },
}

/// Types of buildings in urban areas
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BuildingType {
    /// Residential buildings
    Residential,
    /// Commercial buildings
    Commercial,
    /// Industrial buildings
    Industrial,
    /// Government buildings
    Government,
    /// Military facilities
    Military,
    /// Educational institutions
    Educational,
    /// Medical facilities
    Medical,
    /// Religious buildings
    Religious,
    /// High-rise buildings
    HighRise,
    /// Warehouses
    Warehouse,
}

/// Individual building representation
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Building {
    /// Building identifier
    pub id: EntityId,
    /// Building type
    pub building_type: BuildingType,
    /// Position
    pub position: Position,
    /// Building footprint area
    pub footprint: GeoArea,
    /// Number of floors
    pub floors: u8,
    /// Height in meters
    pub height: f32,
    /// Construction material
    pub material: ConstructionMaterial,
    /// Structural integrity (0.0 to 1.0)
    pub structural_integrity: f32,
    /// Occupancy status
    pub occupied: bool,
    /// Estimated occupants
    pub occupants: u32,
}

/// Construction materials affecting protection
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum ConstructionMaterial {
    /// Wood frame construction
    Wood,
    /// Brick construction
    Brick,
    /// Concrete block
    ConcreteBlock,
    /// Reinforced concrete
    ReinforcedConcrete,
    /// Steel frame
    Steel,
    /// Mixed materials
    Mixed,
}

/// Housing types in residential areas
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum HousingType {
    /// Single family homes
    SingleFamily,
    /// Townhouses
    Townhouse,
    /// Low-rise apartments
    LowRiseApartment,
    /// High-rise apartments
    HighRiseApartment,
    /// Slums/informal settlements
    Slum,
}

/// Transportation hub types
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum TransportHubType {
    /// Airport
    Airport,
    /// Train station
    TrainStation,
    /// Bus terminal
    BusTerminal,
    /// Subway station
    SubwayStation,
    /// Port/harbor
    Port,
    /// Highway interchange
    HighwayInterchange,
}

/// Infrastructure elements
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Infrastructure {
    /// Infrastructure identifier
    pub id: EntityId,
    /// Infrastructure type
    pub infrastructure_type: InfrastructureType,
    /// Position
    pub position: Position,
    /// Operational status
    pub operational: bool,
    /// Strategic importance (1-10)
    pub strategic_importance: u8,
}

/// Types of infrastructure
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum InfrastructureType {
    /// Power plant
    PowerPlant,
    /// Water treatment facility
    WaterTreatment,
    /// Hospital
    Hospital,
    /// Police station
    PoliceStation,
    /// Fire station
    FireStation,
    /// Communication tower
    CommunicationTower,
    /// Bridge
    Bridge,
    /// Tunnel
    Tunnel,
    /// Fuel depot
    FuelDepot,
    /// Data center
    DataCenter,
}

impl UrbanTerrain {
    /// Create a new urban terrain
    pub fn new(name: String, bounds: GeoArea, density: UrbanDensity) -> Self {
        let id = EntityId::new(format!("urban-{}", rand::thread_rng().gen::<u32>()));
        
        Self {
            id,
            name,
            bounds,
            density,
            features: Vec::new(),
            buildings: HashMap::new(),
            infrastructure: Vec::new(),
            population_density: Self::default_population_density(density),
        }
    }

    /// Get default population density for urban density type
    fn default_population_density(density: UrbanDensity) -> f32 {
        match density {
            UrbanDensity::Rural => 50.0,
            UrbanDensity::Suburban => 500.0,
            UrbanDensity::Urban => 2000.0,
            UrbanDensity::DenseUrban => 8000.0,
            UrbanDensity::Metropolitan => 15000.0,
        }
    }

    /// Add an urban feature
    pub fn add_feature(mut self, feature: UrbanFeature) -> Self {
        self.features.push(feature);
        self
    }

    /// Add a building
    pub fn add_building(mut self, building: Building) -> Self {
        self.buildings.entry(building.building_type)
            .or_insert_with(Vec::new)
            .push(building);
        self
    }

    /// Add infrastructure
    pub fn add_infrastructure(mut self, infrastructure: Infrastructure) -> Self {
        self.infrastructure.push(infrastructure);
        self
    }

    /// Calculate movement difficulty in urban terrain
    pub fn movement_difficulty(&self, unit_type: UnitType) -> f32 {
        let base_difficulty = match self.density {
            UrbanDensity::Rural => 1.1,
            UrbanDensity::Suburban => 1.3,
            UrbanDensity::Urban => 1.6,
            UrbanDensity::DenseUrban => 2.0,
            UrbanDensity::Metropolitan => 2.5,
        };

        // Adjust for unit type
        let unit_modifier = match unit_type {
            UnitType::Infantry | UnitType::SpecialForces => 1.0,
            UnitType::MechanizedInfantry => 1.2,
            UnitType::Armor => 1.8,
            UnitType::Artillery => 2.0,
            _ => 1.5,
        };

        base_difficulty * unit_modifier
    }

    /// Calculate cover value in urban terrain
    pub fn cover_value(&self, position: &Position) -> f32 {
        let mut cover: f32 = 0.0;

        // Check nearby buildings
        for buildings in self.buildings.values() {
            for building in buildings {
                let distance = position.distance_to(&building.position);
                if distance < 100.0 { // Within 100m of building
                    let building_cover = match building.material {
                        ConstructionMaterial::Wood => 0.2,
                        ConstructionMaterial::Brick => 0.4,
                        ConstructionMaterial::ConcreteBlock => 0.6,
                        ConstructionMaterial::ReinforcedConcrete => 0.8,
                        ConstructionMaterial::Steel => 0.7,
                        ConstructionMaterial::Mixed => 0.5,
                    };
                    
                    // Closer buildings provide more cover
                    let distance_factor = (100.0 - distance as f64) / 100.0;
                    cover = cover.max(building_cover * distance_factor as f32);
                }
            }
        }

        // Urban density provides baseline cover
        let density_cover = match self.density {
            UrbanDensity::Rural => 0.1,
            UrbanDensity::Suburban => 0.3,
            UrbanDensity::Urban => 0.5,
            UrbanDensity::DenseUrban => 0.7,
            UrbanDensity::Metropolitan => 0.8,
        };

        cover.max(density_cover)
    }

    /// Calculate concealment value in urban terrain
    pub fn concealment_value(&self, position: &Position) -> f32 {
        // Urban areas generally provide good concealment
        match self.density {
            UrbanDensity::Rural => 0.2,
            UrbanDensity::Suburban => 0.4,
            UrbanDensity::Urban => 0.6,
            UrbanDensity::DenseUrban => 0.8,
            UrbanDensity::Metropolitan => 0.9,
        }
    }

    /// Find strategic buildings in the area
    pub fn strategic_buildings(&self) -> Vec<&Building> {
        let mut strategic = Vec::new();
        
        for buildings in self.buildings.values() {
            for building in buildings {
                match building.building_type {
                    BuildingType::Government | BuildingType::Military | 
                    BuildingType::Medical | BuildingType::HighRise => {
                        strategic.push(building);
                    },
                    _ => {},
                }
            }
        }
        
        strategic
    }

    /// Find critical infrastructure
    pub fn critical_infrastructure(&self) -> Vec<&Infrastructure> {
        self.infrastructure.iter()
            .filter(|infra| infra.strategic_importance >= 7)
            .collect()
    }

    /// Calculate civilian casualty risk
    pub fn civilian_casualty_risk(&self, position: &Position, weapon_type: &str) -> f32 {
        let mut risk = 0.0;
        
        // Base risk from population density
        risk += self.population_density / 10000.0; // Normalize
        
        // Check for nearby residential buildings
        if let Some(residential_buildings) = self.buildings.get(&BuildingType::Residential) {
            for building in residential_buildings {
                let distance = position.distance_to(&building.position);
                if distance < 500.0 && building.occupied {
                    let proximity_factor = (500.0 - distance as f64) / 500.0;
                    risk += (proximity_factor * (building.occupants as f64 / 100.0)) as f32;
                }
            }
        }
        
        // Weapon type affects risk
        let weapon_modifier = match weapon_type {
            "precision" => 0.5,
            "artillery" => 2.0,
            "air_strike" => 1.5,
            _ => 1.0,
        };
        
        (risk * weapon_modifier).min(1.0)
    }
}

impl Building {
    /// Create a new building
    pub fn new(building_type: BuildingType, position: Position, floors: u8) -> Self {
        let id = EntityId::new(format!("building-{}", rand::thread_rng().gen::<u32>()));
        let height = floors as f32 * 3.0; // Assume 3m per floor
        
        // Create a small footprint around the position
        let footprint = GeoArea::new(
            position.lat - 0.0001,
            position.lon - 0.0001,
            position.lat + 0.0001,
            position.lon + 0.0001,
        );
        
        Self {
            id,
            building_type,
            position,
            footprint,
            floors,
            height,
            material: ConstructionMaterial::Mixed,
            structural_integrity: 1.0,
            occupied: true,
            occupants: Self::estimate_occupants(building_type, floors),
        }
    }

    /// Estimate occupants based on building type and size
    fn estimate_occupants(building_type: BuildingType, floors: u8) -> u32 {
        let base_occupants = match building_type {
            BuildingType::Residential => floors as u32 * 4,
            BuildingType::Commercial => floors as u32 * 20,
            BuildingType::Industrial => floors as u32 * 10,
            BuildingType::Government => floors as u32 * 15,
            BuildingType::Educational => floors as u32 * 30,
            BuildingType::Medical => floors as u32 * 25,
            BuildingType::HighRise => floors as u32 * 50,
            _ => floors as u32 * 5,
        };
        
        base_occupants
    }

    /// Set construction material
    pub fn with_material(mut self, material: ConstructionMaterial) -> Self {
        self.material = material;
        self
    }

    /// Set occupancy
    pub fn with_occupancy(mut self, occupied: bool, occupants: u32) -> Self {
        self.occupied = occupied;
        self.occupants = occupants;
        self
    }
}
