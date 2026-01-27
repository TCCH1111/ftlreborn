use bevy::prelude::*;
use ftl_reborn::GameRootPlugin; // 引入 StarField
fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "FTL: Reborn".into(),
                // 修复点：将 1280.0, 720.0 (浮点数) 改为 1280, 720 (整数)
                resolution: bevy::window::WindowResolution::new(1280, 720),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(GameRootPlugin)
        .run();
}
