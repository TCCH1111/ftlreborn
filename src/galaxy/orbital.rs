// Module: orbital
use super::floating_origin::UniversePosition;
use bevy::prelude::*;

#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct Star {
    pub mass: f32,
    pub radius: f32,
    pub color: Color,
}

#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct Planet {
    pub radius: f32,
}

#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct Orbit {
    pub parent: Entity, // 绕谁转
    pub radius: f32,    // 轨道半径 (AU)
    pub speed: f32,     // 轨道速度
    pub angle: f32,     // 当前角度 (弧度)
}

// 系统：更新轨道位置
pub fn propagate_orbits(
    time: Res<Time>,
    mut planet_query: Query<(&mut UniversePosition, &mut Orbit)>,
    // 我们需要知道父天体的位置
    parent_query: Query<&UniversePosition, Without<Orbit>>,
) {
    let dt = time.delta_secs();

    for (mut pos, mut orbit) in planet_query.iter_mut() {
        if let Ok(parent_pos) = parent_query.get(orbit.parent) {
            // 1. 更新角度
            orbit.angle += orbit.speed * dt;

            // 2. 计算相对位置 (简单的圆轨道，硬核一点可以做椭圆)
            let offset = Vec3::new(
                orbit.angle.cos() * orbit.radius,
                0.0,
                orbit.angle.sin() * orbit.radius,
            );

            // 3. 更新绝对位置
            // 这里为了简化，假设父天体不动或者父天体的移动由父级轨道决定
            // 实际操作中，我们需要处理 Sector 边界。
            // 简单处理：将父天体的 Sector + Local 加上 Offset

            let total_local = parent_pos.local + offset;

            // 处理跨扇区逻辑 (Normalize)
            // 如果 total_local 超出 sector 范围，进位到 sector
            // (此处代码略，为了保持简洁，假设轨道都在一个大范围内)
            pos.sector = parent_pos.sector;
            pos.local = total_local;
        }
    }
}
