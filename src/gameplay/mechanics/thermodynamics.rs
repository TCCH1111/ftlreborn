// Module: thermodynamics
use bevy::prelude::*;

// 1. 定义 HeatState
#[derive(Component, Reflect, Default, Debug)]
#[reflect(Component)]
pub struct HeatState {
    pub current_heat: f32,  // Joules
    pub temperature: f32,   // Kelvin
    pub heat_capacity: f32, // J/K
    pub surface_area: f32,  // m^2
}

// 2. 定义 HeatSource
#[derive(Component, Reflect, Default, Debug)]
#[reflect(Component)]
#[require(HeatState)] // 自动依赖 HeatState
pub struct HeatSource {
    pub generation_rate: f32, // Watts
}

// 3. 定义 Radiator
#[derive(Component, Reflect, Debug)]
#[reflect(Component)]
#[require(HeatState)]
pub struct Radiator {
    pub efficiency: f32,
    pub is_deployed: bool,
}

// 系统实现
pub fn heat_simulation_system(
    time: Res<Time>,
    mut query: Query<(&mut HeatState, Option<&HeatSource>, Option<&Radiator>)>,
) {
    let dt = time.delta_secs();

    for (mut state, source, radiator) in query.iter_mut() {
        // 1. 产热
        if let Some(src) = source {
            state.current_heat += src.generation_rate * dt;
        }

        // 2. 散热 (简化版)
        let dissipation = if radiator.is_some() { 50.0 } else { 2.0 };
        state.current_heat = (state.current_heat - dissipation * dt).max(0.0);

        // 3. 计算温度 (假设热容默认 100)
        let capacity = if state.heat_capacity > 0.0 {
            state.heat_capacity
        } else {
            100.0
        };
        state.temperature = state.current_heat / capacity;
    }
}
