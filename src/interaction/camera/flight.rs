// Module: flight
use crate::galaxy::floating_origin::{SECTOR_SIZE, UniversePosition};
use bevy::prelude::*;

/// 标记相机应该跟随哪个实体
#[derive(Component, Reflect, Debug)]
#[reflect(Component)]
pub struct CameraFollow {
    pub target: Entity,
    pub offset: Vec3,    // 目标后上方的相对位置 (例如: 0.0, 10.0, 20.0)
    pub look_at: Vec3,   // 目标的观察点偏移 (例如: 0.0, 0.0, -20.0)
    pub smoothness: f32, // 0.0 = 瞬间跟随, 1.0 = 非常慢 (推荐 0.1~0.3)
}

impl Default for CameraFollow {
    fn default() -> Self {
        Self {
            target: Entity::PLACEHOLDER,
            offset: Vec3::new(0.0, 5.0, 15.0),
            look_at: Vec3::ZERO,
            smoothness: 0.1,
        }
    }
}

/// 相机跟随系统
/// 必须在 update_render_transform_system 之前运行
pub fn camera_follow_system(
    time: Res<Time>,
    // 查询相机：需要读写 UniversePosition 和 Transform
    mut camera_query: Query<
        (&mut UniversePosition, &mut Transform, &CameraFollow),
        Without<ChildOf>,
    >,
    // 查询目标：只需要读取
    target_query: Query<(&UniversePosition, &Transform), Without<CameraFollow>>,
) {
    let dt = time.delta_secs();

    for (mut cam_u_pos, mut cam_transform, follow) in camera_query.iter_mut() {
        if let Ok((target_u_pos, target_transform)) = target_query.get(follow.target) {
            // --- 1. 计算理想位置 (Target Space) ---
            // 根据飞船当前的旋转，计算偏移量在世界空间的方向
            let target_rot = target_transform.rotation;
            let offset_rotated = target_rot * follow.offset;

            // 理想的相机局部坐标（相对于飞船所在的扇区中心）
            let desired_local_in_target_sector = target_u_pos.local + offset_rotated;

            // --- 2. 统一参考系 (Sector Unification) ---
            // 计算相机当前相对于"飞船扇区"的位置。
            // 公式：(相机扇区 - 飞船扇区) * 扇区大小 + 相机局部
            let sector_diff = (cam_u_pos.sector - target_u_pos.sector).as_vec3() * SECTOR_SIZE;
            let current_local_in_target_sector = cam_u_pos.local + sector_diff;

            // --- 3. 平滑插值 (Lerp) ---
            // 混合当前位置与理想位置
            // 使用帧率无关的平滑公式: lerp(current, target, 1 - exp(-speed * dt))
            // 这里用简化的 lerp，效果也很好
            let t = 1.0 - follow.smoothness.powf(dt * 5.0);
            let new_local = current_local_in_target_sector.lerp(desired_local_in_target_sector, t);

            // --- 4. 应用坐标 ---
            // 直接将相机的扇区设置为飞船的扇区（避免扇区震荡），并应用新的局部坐标
            cam_u_pos.sector = target_u_pos.sector;
            cam_u_pos.local = new_local;

            // --- 5. 处理旋转 (LookAt) ---
            // 计算相机应该看向的点（同样需要旋转偏移）
            let look_target_offset = target_rot * follow.look_at;

            // 关键：look_at 的目标点必须是相对于相机的当前位置
            // 既然我们已经更新了 cam_u_pos，我们需要计算渲染时的相对位置
            // 在这一帧，因为我们刚刚重置了 sector，sector_diff 为 0，所以相对位置就是坐标差
            let look_target_pos = (target_u_pos.local + look_target_offset) - cam_u_pos.local;

            // 设置相机的 Transform 旋转
            // 注意：我们只更新旋转，位置由之后的 sync_universe_transforms 系统处理
            let mut temp_transform = Transform::from_translation(cam_transform.translation);
            temp_transform.look_at(cam_transform.translation + look_target_pos, Vec3::Y);
            cam_transform.rotation = temp_transform.rotation;
        }
    }
}
