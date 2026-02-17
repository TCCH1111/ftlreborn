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
    // [Bevy 0.18] CursorOptions 是独立组件。使用 Single 获取并确保是可变的 (mut)
    // Option 用于防止没有窗口时崩溃
    mut cursor_query: Option<Single<&mut CursorOptions, With<PrimaryWindow>>>,
    mut query: Query<(
        &mut Velocity,
        &Transform,
        &Engine,
        &ActionState<PlayerAction>,
    )>,
) {
    let dt = time.delta_secs();

    // 1. 处理光标锁定逻辑 (Global/Window logic)
    // 我们只需要从第一个玩家那里获取输入来切换全局光标状态
    let mut is_cursor_locked = false;

    if let Some(mut cursor_opt) = cursor_query.as_deref_mut() {
        // 从任意一个玩家实体获取输入状态 (通常单人游戏只有一个)
        if let Some((_, _, _, action_state)) = query.iter().next() {
            if action_state.just_pressed(&PlayerAction::ToggleCursor) {
                // 切换状态
                let new_mode = match cursor_opt.grab_mode {
                    CursorGrabMode::None => CursorGrabMode::Locked,
                    _ => CursorGrabMode::None,
                };
                cursor_opt.grab_mode = new_mode;
                cursor_opt.visible = new_mode == CursorGrabMode::None;
            }
        }
        is_cursor_locked = cursor_opt.grab_mode == CursorGrabMode::Locked;
    }

    // 2. 遍历所有飞船处理物理移动
    for (mut velocity, transform, engine, action_state) in query.iter_mut() {
        // --- 旋转控制 (Pitch, Yaw, Roll) ---
        if is_cursor_locked {
            // 获取鼠标增量 (Look)
            // 注意：axis_pair 返回的类型取决于版本，如果是 DualAxisData 可用 .xy()
            let mouse_delta = action_state.axis_pair(&PlayerAction::Look);
            let roll_input = action_state.value(&PlayerAction::Roll); // 假设 Roll 是 float (-1.0 to 1.0)

            if mouse_delta != Vec2::ZERO || roll_input != 0.0 {
                // 定义旋转灵敏度
                let pitch_speed = 0.5 * engine.turn_speed; // 鼠标 Y -> 俯仰 (绕本地 X 轴)
                let yaw_speed = 0.5 * engine.turn_speed; // 鼠标 X -> 偏航 (绕本地 Y 轴)
                let roll_speed = 2.0 * engine.turn_speed; // 键盘 Q/E -> 滚转 (绕本地 Z 轴)

                // [关键物理计算]
                // 在 Avian 3D 中，velocity.angular 是世界坐标系的 Vec3。
                // 我们需要将 "绕飞船自身的轴旋转" 转换为 "世界坐标系的角速度"。

                // 1. 俯仰 (Pitch): 绕飞船的右向量 (Local X) 旋转 (注意鼠标Y通常反转)
                let pitch_torque = transform.right() * (-mouse_delta.y * pitch_speed);

                // 2. 偏航 (Yaw): 绕飞船的上向量 (Local Y) 旋转 (或 transform.down() 取决于习惯)
                let yaw_torque = transform.up() * (-mouse_delta.x * yaw_speed);

                // 3. 滚转 (Roll): 绕飞船的前向量 (Local Z) 旋转
                let roll_torque = transform.back() * (roll_input * roll_speed); // Bevy中 Forward是-Z, Back是+Z

                // 合并应用到角速度
                // 注意：这里是直接设置角速度(响应灵敏)还是施加扭矩(有惯性)，这里模拟直接设置以获得更好的响应
                velocity.angular = pitch_torque + yaw_torque + roll_torque;
            } else {
                // 如果没有输入，应用阻尼停止旋转
                velocity.angular = velocity.angular.lerp(Vec3::ZERO, dt * 10.0);
            }
        }

        // --- 移动推力 (Thrust) ---
        let input_vec = action_state.axis_pair(&PlayerAction::Move); // WASD

        if input_vec != Vec2::ZERO {
            // [Bevy 0.18] Dir3 转换
            let forward = transform.forward().as_vec3(); // -Z
            let right = transform.right().as_vec3(); // +X

            // 组合推力方向：
            // input_vec.y (W/S) -> 沿 Forward 移动
            // input_vec.x (A/D) -> 沿 Right 移动 (侧移 Strafe)
            let thrust_dir = (forward * input_vec.y + right * input_vec.x).normalize_or_zero();

            // 物理公式：F = m * a -> v += a * dt
            // 这里我们直接修改线性速度模拟推力
            let acceleration = thrust_dir * engine.thrust * dt;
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
