pub mod components;
pub mod definition;
pub mod events;
pub mod frames;
pub mod graph_algorithms;
pub mod grid_graph;
pub mod grid_logic;
pub mod installation;
pub mod parts;
pub mod synchronizer;
pub mod systems;
pub mod vehicle_sim;

use crate::gameplay::mechanics::thermodynamics::HeatSource;
use bevy::prelude::*;

pub struct ConstructsPlugin;

impl Plugin for ConstructsPlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<components::HullBlock>()
            .register_type::<components::PartType>()
            .register_type::<components::Reactor>()
            .register_type::<components::BlackHoleDrive>()
            .add_systems(Update, systems::machines::black_hole_drive_system);

        // --- 注册 Component Hooks (修复版) ---
        app.world_mut()
            .register_component_hooks::<components::Reactor>()
            // 修复：参数变成了 (world, context)
            .on_add(|mut world, context| {
                let entity = context.entity; // 从 context 中获取 entity
                if let Some(mut heat) = world.get_mut::<HeatSource>(entity) {
                    heat.generation_rate = 500.0;
                }
            });
    }
}
