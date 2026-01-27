// Module: floating_origin
use bevy::prelude::*;

/// 一个扇区的大小 (f32范围约为 2^23，为了安全我们限制在 10k 左右)
pub const SECTOR_SIZE: f32 = 20_000.0;

/// 真正的宇宙坐标 = (sector * SECTOR_SIZE) + local_position
#[derive(Component, Default, Reflect, Debug, Clone, Copy)]
#[reflect(Component)]
pub struct UniversePosition {
    pub sector: IVec3, // 扇区索引 (大坐标)
    pub local: Vec3,   // 扇区内偏移 (小坐标)
}

impl UniversePosition {
    pub fn new(sector: IVec3, local: Vec3) -> Self {
        Self { sector, local }
    }

    // 计算两个宇宙坐标之间的真实距离向量
    pub fn delta(&self, other: &UniversePosition) -> Vec3 {
        let sector_diff = (self.sector - other.sector).as_vec3() * SECTOR_SIZE;
        (self.local + sector_diff) - other.local
    }
}

/// 系统：浮动原点重置
/// 当相机飞得太远时，移动整个宇宙，让相机回到原点附近。
/// 这样可以永远保持浮点数精度。
pub fn recenter_universe_system(
    // [修复] Parent -> ChildOf
    mut camera_query: Query<
        (&mut Transform, &mut UniversePosition),
        (With<Camera>, Without<ChildOf>),
    >,
    mut entity_query: Query<
        (&mut Transform, &mut UniversePosition),
        (Without<Camera>, Without<ChildOf>),
    >,
) {
    for (mut cam_transform, mut cam_pos) in camera_query.iter_mut() {
        let distance = cam_transform.translation.abs();

        // 如果相机距离原点超过一半扇区大小，触发重置
        if distance.max_element() > SECTOR_SIZE / 2.0 {
            let offset_index = (cam_transform.translation / SECTOR_SIZE).round().as_ivec3();
            let offset_vec = offset_index.as_vec3() * SECTOR_SIZE;

            // 1. 更新相机的宇宙坐标
            cam_pos.sector += offset_index;
            cam_pos.local -= offset_vec;
            cam_transform.translation -= offset_vec;

            info!(
                ">>> Floating Origin Shift! Camera Sector: {:?}",
                cam_pos.sector
            );

            // 2. 移动世界中所有其他物体（只移动 Root 实体）
            for (mut t, mut p) in entity_query.iter_mut() {
                p.sector -= offset_index; // 注意：相对于相机，物体扇区减少
                // 视觉位置其实不需要变，因为是相对移动
                // 但我们需要同步 p.local 和 t.translation
                // 这里的逻辑是：Transform 始终是 "Relative to Camera Sector"

                // 重新计算物体在当前“相机扇区”中的渲染位置
                let sector_diff = p.sector.as_vec3() * SECTOR_SIZE;
                t.translation = p.local + sector_diff;
            }
        }
    }
}

/// 系统：同步物理模拟到渲染位置
/// 每一帧，根据物体真实的 UniversePosition 计算它相对于相机的位置
pub fn sync_universe_transforms(
    // 假设只有一个主相机
    camera_query: Query<&UniversePosition, With<Camera>>,
    mut entity_query: Query<(&mut Transform, &UniversePosition), Without<Camera>>,
) {
    // [修复] get_single() -> iter().next()
    if let Some(cam_pos) = camera_query.iter().next() {
        for (mut transform, entity_pos) in entity_query.iter_mut() {
            let sector_diff = (entity_pos.sector - cam_pos.sector).as_vec3() * SECTOR_SIZE;
            let relative_pos = entity_pos.local + sector_diff - cam_pos.local;
            transform.translation = relative_pos;
        }
    }
}
