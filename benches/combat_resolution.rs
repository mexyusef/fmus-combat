use criterion::{black_box, criterion_group, criterion_main, Criterion};
use fmus_combat::prelude::*;
use fmus_combat::forces::unit::factories::*;

fn benchmark_combat_resolution(c: &mut Criterion) {
    let attacker = infantry_platoon("1st Platoon");
    let defender = infantry_platoon("2nd Platoon");
    
    c.bench_function("basic combat resolution", |b| {
        b.iter(|| {
            let effectiveness_a = black_box(attacker.combat_effectiveness());
            let effectiveness_d = black_box(defender.combat_effectiveness());
            black_box(effectiveness_a + effectiveness_d)
        })
    });
}

fn benchmark_force_generation(c: &mut Criterion) {
    c.bench_function("infantry platoon creation", |b| {
        b.iter(|| {
            black_box(infantry_platoon("Test Platoon"))
        })
    });
}

criterion_group!(benches, benchmark_combat_resolution, benchmark_force_generation);
criterion_main!(benches);
