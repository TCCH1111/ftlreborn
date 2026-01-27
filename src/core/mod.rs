pub mod async_tasks;
pub mod audio;
pub mod audio_spatial;
pub mod bridge;
pub mod diagnostics;
pub mod events;
pub mod input;
pub mod localization;
pub mod logger;
pub mod math;
pub mod physics;
pub mod schedule;
pub mod signals;
pub mod state;
pub mod task_pool;
pub mod time;
pub struct CorePlugin;

impl Plugin for CorePlugin {
    fn build(&self, app: &mut App) {
        // 初始化游戏状态
        app.init_state::<AppState>();
    }
}

// src/core/state.rs
use bevy::prelude::*;

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AppState {
    #[default]
    Loading,
    MainMenu,
    InGame,
}
