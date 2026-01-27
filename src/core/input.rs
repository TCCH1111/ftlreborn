// Module: input
use bevy::prelude::*;
use leafwing_input_manager::prelude::*;

// 1. 定义你的游戏动作
// Actionlike trait 让这个枚举变成一个能被 InputManager 识别的动作列表
#[derive(Actionlike, PartialEq, Eq, Clone, Copy, Hash, Debug, Reflect)]
pub enum PlayerAction {
    #[actionlike(DualAxis)] // 标记移动是双轴操作 (WASD / 摇杆)
    Move, // WASD 平移
    #[actionlike(DualAxis)]
    Look, // 鼠标 转向
    Fire,         // 左键
    ToggleCursor, // ESC 解锁鼠标
}
// 2. 创建一个默认的键位映射方案
pub fn default_input_map() -> InputMap<PlayerAction> {
    let mut map = InputMap::default();

    map.insert(PlayerAction::Fire, MouseButton::Left);
    map.insert(PlayerAction::ToggleCursor, KeyCode::Escape);

    // 移动
    map.insert_dual_axis(PlayerAction::Move, VirtualDPad::wasd());

    // 转向 (关键！)
    // 使用 MouseMotion 轴，灵敏度可能需要调整
    map.insert_dual_axis(PlayerAction::Look, MouseMove::default());

    map
}
// 3. 注册插件的辅助函数
pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        // 注册插件，指定我们要使用的 Action 类型
        app.add_plugins(InputManagerPlugin::<PlayerAction>::default());
    }
}
