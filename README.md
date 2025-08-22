# FMUS-Combat

A combat simulation library for modeling military unit interactions and battle outcomes.

## Overview

FMUS-Combat provides a framework for modeling, simulating, and analyzing military combat operations. It focuses on unit interactions, combat effectiveness, and battle outcomes with a flexible and modular design.

### Key Features

- **Unit Modeling**: Define military units with customizable attributes like strength, morale, training, and equipment
- **Formation Management**: Create and manage military formations at different echelon levels 
- **Combat Resolution**: Calculate battle outcomes using various resolution methods
- **Damage Modeling**: Realistic damage and attrition calculations
- **Mission Planning**: Define and execute military missions with objectives
- **Scenario Building**: Create and run complete combat scenarios
- **Simulation Analysis**: Run single simulations or Monte Carlo simulations for statistical analysis

## Installation

Add the following to your `Cargo.toml`:

```toml
[dependencies]
fmus-combat = "1.0.0"
```

## Usage Examples

### Basic Scenario

```rust
use fmus_combat::prelude::*;
use fmus_combat::forces::unit::factories as unit_factories;

fn main() -> CombatResult<()> {
    // Create positions
    let friendly_pos = Position::new(10.0, 10.0, 0.0);
    let enemy_pos = Position::new(10.5, 10.5, 0.0);
    
    // Create units
    let infantry_company = unit_factories::infantry_company(
        "Alpha Company",
        friendly_pos,
    );
    
    let enemy_tank_company = unit_factories::armor_company(
        "Enemy Tank Company",
        enemy_pos,
    );
    
    // Create and run battle
    // ... see examples folder for complete examples
    
    Ok(())
}
```

### Running Predefined Scenarios

```rust
use fmus_combat::prelude::*;
use fmus_combat::combat::scenario::factories as scenario_factories;
use fmus_combat::combat::simulation::factories as simulation_factories;

fn main() -> CombatResult<()> {
    // Load a predefined scenario
    let scenario = scenario_factories::meeting_engagement();
    
    // Create a simulation
    let simulation = simulation_factories::quick_simulation();
    
    // Run the simulation
    let result = simulation.run_simulation(
        &scenario.battle,
        &scenario.units,
        &scenario.formations,
    )?;
    
    // Process results
    println!("Side A victories: {}", result.side_a_victories);
    println!("Side B victories: {}", result.side_b_victories);
    
    Ok(())
}
```

## Architecture

FMUS-Combat is organized into several modules:

- **Core**: Fundamental types, errors, configuration, and utilities
- **Forces**: Units, formations, and force structure definitions
- **Combat**: Battle simulation, damage modeling, and resolution systems
- **Analysis**: Result analysis and reporting tools (future)

### Module Structure

```
fmus-combat/
├── core/
│   ├── types.rs          # Core enums and types
│   ├── errors.rs         # Error handling
│   ├── config.rs         # Configuration options
│   ├── geo.rs            # Geographic primitives
│   └── units.rs          # Unit constants and conversions
├── forces/
│   ├── unit.rs           # Military unit definition
│   ├── formation.rs      # Formation compositions
│   ├── command.rs        # Command structures
│   └── ...               # Domain-specific force types
├── combat/
│   ├── battle.rs         # Battle management
│   ├── damage.rs         # Damage modeling
│   ├── engagement.rs     # Combat engagements
│   ├── mission.rs        # Mission definitions
│   ├── resolution.rs     # Combat resolution
│   ├── simulation.rs     # Simulation system
│   └── scenario.rs       # Scenario management
└── analysis/             # To be implemented
```

## Performance

The library is designed with performance in mind, with optimizations for:

- Efficient combat resolution methods (detailed, simplified, quick)
- Optional parallel processing for Monte Carlo simulations
- Memory-efficient data structures for large-scale simulations

## Development Status

FMUS-Combat is currently in alpha (0.1.0). The core functionality is implemented, but some planned features are still under development.

### Roadmap

- [x] Core type system
- [x] Unit and formation modeling
- [x] Basic combat resolution
- [x] Mission and battle system
- [x] Simulation framework
- [x] Scenario builder
- [ ] Advanced AI for mission planning
- [ ] Comprehensive analysis tools
- [ ] Visualization components
- [ ] Network combat simulation

## License

FMUS-Combat is available under the MIT License.

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## Acknowledgments

FMUS-Combat builds on military modeling concepts and combat effectiveness calculations from various sources, adapted and implemented for simulation purposes. 