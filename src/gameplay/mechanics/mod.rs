pub mod damage; // 原有的 damage.rs
pub mod sociology;
pub mod thermodynamics;

use bevy::prelude::*;

pub struct MechanicsPlugin;

impl Plugin for MechanicsPlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<thermodynamics::HeatState>()
            .register_type::<thermodynamics::HeatSource>()
            .add_systems(Update, thermodynamics::heat_simulation_system);
    }
}
