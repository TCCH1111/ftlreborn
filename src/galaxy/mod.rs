pub mod astrogation;
pub mod background_sim;
pub mod floating_origin;
pub mod generation; // 必须公开
pub mod orbital;
pub mod sectors;
pub mod simulation_lod;
pub mod vfx; // 必须公开

use bevy::prelude::*;

pub struct GalaxyPlugin;

impl Plugin for GalaxyPlugin {
    fn build(&self, app: &mut App) {
        // [注意] 如果你这里注册了 draw_orbits_system，
        // 那么 gameplay/mod.rs 里就不要再注册了！
        app.add_systems(Update, (vfx::draw_orbits_system, vfx::draw_stars_system));
    }
}
