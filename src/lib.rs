pub mod core;
pub mod data;
mod galaxy;
pub mod gameplay;
pub mod interaction;
pub mod ui;
pub mod world;

use crate::ui::panels::ship_editor::ship_editor_ui;
use bevy::prelude::*;
// 引入 EguiPrimaryContextPass
use bevy_egui::{EguiPlugin, EguiPrimaryContextPass};

pub struct GameRootPlugin;

impl Plugin for GameRootPlugin {
    fn build(&self, app: &mut App) {
        app
            // 1. 核心基础设施
            // [修复] 必须调用 ::default() 来实例化插件结构体
            .add_plugins(EguiPlugin::default())
            // [关键] UI 系统必须放在 EguiPrimaryContextPass 阶段
            // 这样能确保它在 Egui 内部上下文初始化之后、渲染之前运行
            .add_systems(EguiPrimaryContextPass, ship_editor_ui)
            // 3. 游戏业务逻辑
            .add_plugins(gameplay::GameplayPlugin)
            // 4. UI 逻辑插件 (如果 UiPlugin 里还有其他 setup 系统)
            .add_plugins(ui::UiPlugin);
    }
}
