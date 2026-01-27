// Module: projectiles

use super::events::{DamageType, ProjectileHitEvent};

use crate::gameplay::constructs::components::HullBlock;
use bevy::prelude::*;

// 修复 3: 为 DamageType 派生 Default
// 我们需要指定一个默认值，比如 Kinetic (动能)

#[derive(Component, Reflect, Default)]
#[reflect(Component)]
pub struct Projectile {
    pub damage: f32,
    pub speed: f32,
    // 2. 显式使用 bevy::time::Timer 避免与 core::time 冲突
    pub lifetime: bevy::time::Timer,
    pub damage_type: DamageType,
    pub shooter: Option<Entity>,
}
// 系统：让子弹飞
pub fn move_projectiles(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut Transform, &mut Projectile)>,
    // 假设你有某种空间查询或碰撞检测逻辑在这里
    // mut collision_events: EventWriter<ProjectileHitEvent>,
) {
    for (entity, mut transform, mut projectile) in query.iter_mut() {
        let forward = transform.forward();
        transform.translation += forward * projectile.speed * time.delta_secs();

        // 3. 更新计时器
        projectile.lifetime.tick(time.delta());

        // 4. 检查结束。使用 explicit method 确保正确
        // [修复] Tick 并使用 just_finished()
        projectile.lifetime.tick(time.delta());
        if projectile.lifetime.just_finished() {
            commands.entity(entity).despawn();
        }
    }
}

// 系统：简单的碰撞检测 (距离检测)
// 注意：在正式项目中通常使用 bevy_rapier 或 avian，这里为了展示核心逻辑使用简单的距离判断
pub fn projectile_collision_detect(
    mut commands: Commands,
    projectile_query: Query<(Entity, &GlobalTransform, &Projectile)>,
    // 查询所有有 HullBlock 的目标 (即飞船/方块)
    target_query: Query<(Entity, &GlobalTransform), With<HullBlock>>,
) {
    for (proj_entity, proj_transform, projectile) in projectile_query.iter() {
        let proj_pos = proj_transform.translation();

        for (target_entity, target_transform) in target_query.iter() {
            // 修复: 比较 Option<Entity> 和 Entity
            // projectile.shooter 是 Option<Entity>，target_entity 是 Entity
            // 我们将 target_entity 包装为 Some(target_entity) 进行比较
            if Some(target_entity) == projectile.shooter {
                continue;
            }

            let target_pos = target_transform.translation();
            // 假设碰撞半径是 1.0 (方块大小的一半左右)
            if proj_pos.distance(target_pos) < 1.0 {
                info!("COLLISION: Projectile hit {:?}", target_entity);

                // 1. 触发伤害事件 (这就是你之前修好的那个系统！)
                commands.trigger(ProjectileHitEvent {
                    hit_entity: target_entity,
                    damage: projectile.damage,
                    damage_type: projectile.damage_type,
                    hit_point: target_pos,
                    hit_normal: (proj_pos - target_pos).normalize_or_zero(), // 简化的法线
                    attacker: projectile.shooter,
                });

                // 2. 销毁子弹
                commands.entity(proj_entity).despawn();

                // 因为子弹没了，跳出内层循环，处理下一个子弹
                break;
            }
        }
    }
}
