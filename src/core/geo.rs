//! Geographic primitives for the FMUS-Combat library.
//!
//! This module defines the geographic primitives used throughout the library.

use geo::{Point, Coordinate, LineString, Polygon};
use serde::{Deserialize, Serialize};
use crate::core::errors::{CombatError, CombatResult};

/// A position in 3D space
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Position {
    /// Latitude in degrees
    pub lat: f64,
    /// Longitude in degrees
    pub lon: f64,
    /// Altitude in meters
    pub alt: f64,
}

impl Position {
    /// Create a new position
    pub fn new(lat: f64, lon: f64, alt: f64) -> Self {
        Self { lat, lon, alt }
    }
    
    /// Create a new position at sea level
    pub fn at_sea_level(lat: f64, lon: f64) -> Self {
        Self { lat, lon, alt: 0.0 }
    }
    
    /// Calculate distance to another position in meters
    pub fn distance_to(&self, other: &Position) -> f64 {
        // Earth radius in meters
        const EARTH_RADIUS: f64 = 6_371_000.0;
        
        // Convert to radians
        let lat1 = self.lat.to_radians();
        let lon1 = self.lon.to_radians();
        let lat2 = other.lat.to_radians();
        let lon2 = other.lon.to_radians();
        
        // Haversine formula
        let dlat = lat2 - lat1;
        let dlon = lon2 - lon1;
        let a = (dlat / 2.0).sin().powi(2) + lat1.cos() * lat2.cos() * (dlon / 2.0).sin().powi(2);
        let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());
        
        // 2D distance
        let distance_2d = EARTH_RADIUS * c;
        
        // 3D distance with altitude
        let dalt = other.alt - self.alt;
        (distance_2d.powi(2) + dalt.powi(2)).sqrt()
    }
    
    /// Calculate bearing to another position in degrees
    pub fn bearing_to(&self, other: &Position) -> f64 {
        // Convert to radians
        let lat1 = self.lat.to_radians();
        let lon1 = self.lon.to_radians();
        let lat2 = other.lat.to_radians();
        let lon2 = other.lon.to_radians();
        
        // Calculate bearing
        let dlon = lon2 - lon1;
        let y = dlon.sin() * lat2.cos();
        let x = lat1.cos() * lat2.sin() - lat1.sin() * lat2.cos() * dlon.cos();
        let bearing = y.atan2(x).to_degrees();
        
        // Normalize to 0-360 degrees
        (bearing + 360.0) % 360.0
    }
    
    /// Calculate a new position given distance and bearing
    pub fn destination(&self, distance: f64, bearing: f64) -> Position {
        // Earth radius in meters
        const EARTH_RADIUS: f64 = 6_371_000.0;
        
        // Convert to radians
        let lat1 = self.lat.to_radians();
        let lon1 = self.lon.to_radians();
        let bearing_rad = bearing.to_radians();
        
        // Angular distance
        let angular_distance = distance / EARTH_RADIUS;
        
        // Calculate new position
        let lat2 = (lat1.sin() * angular_distance.cos() + 
                   lat1.cos() * angular_distance.sin() * bearing_rad.cos()).asin();
        
        let lon2 = lon1 + (bearing_rad.sin() * angular_distance.sin() * lat1.cos())
                         .atan2(angular_distance.cos() - lat1.sin() * lat2.sin());
        
        // Return new position (same altitude)
        Position {
            lat: lat2.to_degrees(),
            lon: lon2.to_degrees(),
            alt: self.alt,
        }
    }
    
    /// Convert to a geo::Point
    pub fn to_point(&self) -> Point<f64> {
        Point::new(self.lon, self.lat)
    }
    
    /// Convert from a geo::Point
    pub fn from_point(point: Point<f64>, alt: f64) -> Self {
        Self {
            lat: point.y(),
            lon: point.x(),
            alt,
        }
    }
}

/// A rectangular geographic area
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GeoArea {
    /// Minimum latitude
    pub min_lat: f64,
    /// Minimum longitude
    pub min_lon: f64,
    /// Maximum latitude
    pub max_lat: f64,
    /// Maximum longitude
    pub max_lon: f64,
}

impl GeoArea {
    /// Create a new geographic area
    pub fn new(min_lat: f64, min_lon: f64, max_lat: f64, max_lon: f64) -> Self {
        Self {
            min_lat,
            min_lon,
            max_lat,
            max_lon,
        }
    }
    
    /// Create a geographic area from a center point and radius
    pub fn from_center(center: &Position, radius_meters: f64) -> Self {
        // Approximate conversion from meters to degrees
        // This is a rough approximation and accuracy decreases at higher latitudes
        let lat_degrees = radius_meters / 111_000.0;
        let lon_degrees = radius_meters / (111_000.0 * center.lat.to_radians().cos());
        
        Self {
            min_lat: center.lat - lat_degrees,
            min_lon: center.lon - lon_degrees,
            max_lat: center.lat + lat_degrees,
            max_lon: center.lon + lon_degrees,
        }
    }
    
    /// Check if a position is within the area
    pub fn contains(&self, position: &Position) -> bool {
        position.lat >= self.min_lat &&
        position.lat <= self.max_lat &&
        position.lon >= self.min_lon &&
        position.lon <= self.max_lon
    }

    /// Alias for contains method
    pub fn contains_position(&self, position: &Position) -> bool {
        self.contains(position)
    }
    
    /// Calculate the center of the area
    pub fn center(&self) -> Position {
        Position {
            lat: (self.min_lat + self.max_lat) / 2.0,
            lon: (self.min_lon + self.max_lon) / 2.0,
            alt: 0.0,
        }
    }
    
    /// Calculate area in square kilometers
    pub fn area_sq_km(&self) -> f64 {
        // Earth radius in kilometers
        const EARTH_RADIUS: f64 = 6371.0;
        
        // Convert to radians
        let min_lat = self.min_lat.to_radians();
        let max_lat = self.max_lat.to_radians();
        let min_lon = self.min_lon.to_radians();
        let max_lon = self.max_lon.to_radians();
        
        // Calculate area using spherical geometry
        let area = EARTH_RADIUS.powi(2) * 
                  (max_lon - min_lon) * 
                  (max_lat.sin() - min_lat.sin());
        
        area.abs()
    }
    
    /// Convert to a geo::Polygon
    pub fn to_polygon(&self) -> Polygon<f64> {
        let exterior = LineString::from(vec![
            Coordinate { x: self.min_lon, y: self.min_lat },
            Coordinate { x: self.max_lon, y: self.min_lat },
            Coordinate { x: self.max_lon, y: self.max_lat },
            Coordinate { x: self.min_lon, y: self.max_lat },
            Coordinate { x: self.min_lon, y: self.min_lat },
        ]);
        
        Polygon::new(exterior, vec![])
    }
}

/// A circular area with a center and radius
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CircularArea {
    /// Center position
    pub center: Position,
    /// Radius in meters
    pub radius: f64,
}

impl CircularArea {
    /// Create a new circular area
    pub fn new(center: Position, radius: f64) -> Self {
        Self { center, radius }
    }
    
    /// Check if a position is within the area
    pub fn contains(&self, position: &Position) -> bool {
        self.center.distance_to(position) <= self.radius
    }
    
    /// Calculate area in square kilometers
    pub fn area_sq_km(&self) -> f64 {
        // Area of a circle: π * r²
        // Convert radius to kilometers
        let radius_km = self.radius / 1000.0;
        std::f64::consts::PI * radius_km.powi(2)
    }
    
    /// Convert to a GeoArea (bounding box)
    pub fn to_geo_area(&self) -> GeoArea {
        GeoArea::from_center(&self.center, self.radius)
    }
}

/// A geographic route defined as a series of waypoints
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Route {
    /// Waypoints on the route
    pub waypoints: Vec<Position>,
}

impl Route {
    /// Create a new route
    pub fn new() -> Self {
        Self {
            waypoints: Vec::new(),
        }
    }
    
    /// Create a route from a vector of waypoints
    pub fn from_waypoints(waypoints: Vec<Position>) -> Self {
        Self { waypoints }
    }
    
    /// Add a waypoint to the route
    pub fn add_waypoint(&mut self, waypoint: Position) {
        self.waypoints.push(waypoint);
    }
    
    /// Calculate the total length of the route in meters
    pub fn length(&self) -> f64 {
        if self.waypoints.len() < 2 {
            return 0.0;
        }
        
        let mut length = 0.0;
        for i in 0..self.waypoints.len() - 1 {
            length += self.waypoints[i].distance_to(&self.waypoints[i+1]);
        }
        
        length
    }
    
    /// Convert to a geo::LineString
    pub fn to_line_string(&self) -> LineString<f64> {
        let coordinates: Vec<Coordinate<f64>> = self.waypoints
            .iter()
            .map(|p| Coordinate { x: p.lon, y: p.lat })
            .collect();
        
        LineString::from(coordinates)
    }
} 