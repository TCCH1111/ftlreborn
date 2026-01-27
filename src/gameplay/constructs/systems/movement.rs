// Module: movement
use crate::core::input::PlayerAction;
use crate::galaxy::floating_origin::UniversePosition;
use crate::gameplay::constructs::components::{BlackHoleDrive, Engine, Velocity};
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
use leafwing_input_manager::prelude::*;
// [Bevy 0.18] CursorOptions 独立于 Window 组件，需单独引入

// 系统：处理输入并施加力 (Acceleration)
pub fn movement_input_system(
    time: Res<Time>,
    // [Bevy 0.18] 使用 Option<Single<...>> 获取主窗口的光标选项
    cursor_options: Option<Single<&CursorOptions, With<PrimaryWindow>>>,
    mut query: Query<(
        &mut Velocity,
        &Transform,
        &Engine,
        &ActionState<PlayerAction>,
    )>,
) {
    let dt = time.delta_secs();

    // [Bevy 0.18] 安全检测光标锁定状态
    let is_cursor_locked = if let Some(options) = cursor_options {
        options.grab_mode != CursorGrabMode::None
    } else {
        false
    };

    for (mut velocity, transform, engine, action_state) in query.iter_mut() {
        // --- 1. 移动 (WASD) ---
        // [关键修复] axis_pair 直接返回 Vec2，不需要 unwrap
        let input_vec = action_state.axis_pair(&PlayerAction::Move);

        // --- 2. 转向 (鼠标) ---
        if is_cursor_locked {
            // [关键修复] 同上，直接获取 Vec2
            let mouse_delta = action_state.axis_pair(&PlayerAction::Look);

            if mouse_delta != Vec2::ZERO {
                // 注意：这里假设 mouse_delta.x 是水平移动，控制 Yaw
                velocity.angular = -mouse_delta.x * 0.1 * engine.turn_speed;
            } else {
                velocity.angular = 0.0;
            }
        }

        // --- 3. 推力 ---
        if input_vec.y != 0.0 {
            // [Bevy 0.18] transform.forward() 返回 Dir3
            // 使用 * 解引用将其转换为 Vec3
            let forward = *transform.forward();

            // 物理公式：a = F/m
            let acceleration = forward * (input_vec.y * engine.thrust * dt);
            velocity.linear += acceleration;
        }
    }
}
// 系统：应用物理 (Velocity -> Transform)
pub fn physics_integration_system(
    time: Res<Time>,
    // 注意：同时获取 UniversePosition 和 Velocity
    mut query: Query<(&mut UniversePosition, &mut Velocity, &mut Transform)>,
) {
    let dt = time.delta_secs();

    for (mut pos, mut velocity, mut transform) in query.iter_mut() {
        // 1. 更新旋转 (Transform 直接处理旋转)
        if velocity.angular != 0.0 {
            transform.rotate_y(velocity.angular * dt);
        }

        // 2. 更新位置 (积分)
        pos.local += velocity.linear * dt;

        // 3. 阻尼 (Damping)
        if velocity.damping > 0.0 {
            // [优化] 使用帧率无关的阻尼公式
            // 公式：new_vel = old_vel * (1 - damping_rate)^dt
            // clamp 确保底数在 0~1 之间，防止数值爆炸
            let damping_factor = (1.0 - velocity.damping).clamp(0.0001, 1.0).powf(dt);

            velocity.linear *= damping_factor;
            // 通常旋转也需要阻尼，防止无限旋转
            velocity.angular *= damping_factor;
        }
    }
}

pub fn warp_drive_system(
    time: Res<Time>,
    mut query: Query<(&mut BlackHoleDrive, &mut UniversePosition)>,
) {
    let dt = time.delta_secs();

    for (mut drive, mut pos) in query.iter_mut() {
        if drive.charging {
            drive.charge += dt;
            if drive.charge >= drive.max_charge {
                info!(">>> BLACK HOLE JUMP <<<");
                // 简单的扇区跳跃逻辑
                pos.sector.z -= 2;

                // 重置充能
                drive.charge = 0.0;
                drive.charging = false;
            }
        }
    }
}
