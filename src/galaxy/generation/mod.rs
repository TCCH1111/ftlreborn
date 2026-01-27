// src/galaxy/generation/mod.rs
pub mod planet; // <--- 确保只有一行
pub mod stellar;

use bevy::prelude::*;

pub struct GalaxyGenPlugin;
impl Plugin for GalaxyGenPlugin {
    fn build(&self, _app: &mut App) {}
}
