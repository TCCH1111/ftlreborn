pub mod binding;
pub mod context_menu; // 文件夹
pub mod gizmos; // 文件夹
pub mod hud;
pub mod input_context; // 文件夹
pub mod panels;
pub mod theme;
pub mod widgets; // 文件夹

use bevy::prelude::*;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        // 注册飞船编辑器 UI
        app.add_systems(Startup, hud::setup_hud);
    }
}
