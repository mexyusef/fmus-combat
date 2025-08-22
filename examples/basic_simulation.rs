use fmus_combat::prelude::*;
use fmus_combat::forces::unit::factories as unit_factories;
use fmus_combat::forces::formation::factories as formation_factories;
use fmus_combat::combat::scenario::factories as scenario_factories;
use fmus_combat::combat::simulation::factories as simulation_factories;

fn main() -> CombatResult<()> {
    println!("{}\n", fmus_combat::about());
    
    // Run a predefined scenario
    run_predefined_scenario()?;
    
    // Create and run a custom scenario
    run_custom_scenario()?;
    
    Ok(())
}

/// Run a predefined scenario from the factories
fn run_predefined_scenario() -> CombatResult<()> {
    println!("Running predefined scenario: Meeting Engagement");
    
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
    
    // Print results
    print_simulation_results(&result);
    
    Ok(())
}

/// Create and run a custom scenario
fn run_custom_scenario() -> CombatResult<()> {
    println!("\nRunning custom scenario: Infantry vs. Armor");
    
    // Create positions
    let friendly_pos = Position::new(10.0, 10.0, 0.0);
    let enemy_pos = Position::new(10.5, 10.5, 0.0);
    let objective_pos = Position::new(10.3, 10.3, 0.0);
    
    // Create units
    let infantry_company = unit_factories::infantry_company(
        "Alpha Company",
        friendly_pos,
    );
    
    let artillery_battery = unit_factories::artillery_battery(
        "Bravo Battery",
        Position::new(9.9, 9.9, 0.0),
    );
    
    let enemy_armor_company = unit_factories::armor_company(
        "Enemy Armor Company",
        enemy_pos,
    );
    
    // Create formations
    let mechanized_battalion = formation_factories::mechanized_battalion(
        "1st Mechanized Battalion",
        enemy_pos,
    );
    
    // Create a battle
    let mut battle = Battle::new(
        "Infantry vs. Armor",
        GeoArea::new(
            Position::new(9.0, 9.0, 0.0),
            Position::new(11.0, 11.0, 0.0),
        ),
    );
    
    // Add units to sides
    battle.side_a_units.push(infantry_company.id);
    battle.side_a_units.push(artillery_battery.id);
    battle.side_b_units.push(enemy_armor_company.id);
    battle.side_b_formations.push(mechanized_battalion.id);
    
    // Create mission objectives
    let capture_objective = Objective::new(
        "Capture Hill 203",
        ObjectiveType::Capture,
        objective_pos,
    );
    
    let defend_objective = Objective::new(
        "Defend Hill 203",
        ObjectiveType::Hold,
        objective_pos,
    );
    
    // Create missions
    let attack_mission = Mission::attack_mission(
        "Attack Mission",
        "Capture the enemy position",
        capture_objective,
        vec![infantry_company.id, artillery_battery.id],
        vec![],
    );
    
    let defend_mission = Mission::defend_mission(
        "Defend Mission",
        "Hold current position against enemy attack",
        defend_objective,
        vec![enemy_armor_company.id],
        vec![mechanized_battalion.id],
    );
    
    // Store units and missions
    let mut units = std::collections::HashMap::new();
    units.insert(infantry_company.id, infantry_company);
    units.insert(artillery_battery.id, artillery_battery);
    units.insert(enemy_armor_company.id, enemy_armor_company);
    
    let mut formations = std::collections::HashMap::new();
    formations.insert(mechanized_battalion.id, mechanized_battalion);
    
    let missions = vec![attack_mission, defend_mission];
    
    // Create a scenario
    let mut scenario = Scenario::new(
        "Infantry vs. Armor", 
        "A small infantry force against armored units"
    );
    
    scenario.battle = battle;
    scenario.units = units;
    scenario.formations = formations;
    scenario.missions = missions;
    
    // Create monte carlo simulation
    let simulation = simulation_factories::monte_carlo_simulation(10);
    
    // Run the simulation
    let result = simulation.run_simulation(
        &scenario.battle,
        &scenario.units,
        &scenario.formations,
    )?;
    
    // Print results
    print_simulation_results(&result);
    
    Ok(())
}

/// Print simulation results
fn print_simulation_results(result: &MultiSimulationResult) {
    println!("Simulation completed with {} iterations", result.iterations);
    println!("Side A victories: {} ({}%)", 
        result.side_a_victories, 
        (result.side_a_victories as f32 / result.iterations as f32) * 100.0
    );
    println!("Side B victories: {} ({}%)", 
        result.side_b_victories, 
        (result.side_b_victories as f32 / result.iterations as f32) * 100.0
    );
    println!("Stalemates: {} ({}%)", 
        result.stalemates, 
        (result.stalemates as f32 / result.iterations as f32) * 100.0
    );
    println!("Average casualties - Side A: {:.1}, Side B: {:.1}", 
        result.avg_side_a_casualties, 
        result.avg_side_b_casualties
    );
    println!("Average steps: {:.1}", result.avg_steps);
    
    // If we have detailed results, print the first one
    if !result.results.is_empty() {
        let first = &result.results[0];
        println!("\nFirst simulation outcome: {:?}", first.outcome);
        println!("Steps taken: {}", first.steps_taken);
        println!("Remaining forces - Side A: {}, Side B: {}", 
            first.side_a_remaining, 
            first.side_b_remaining
        );
    }
} 