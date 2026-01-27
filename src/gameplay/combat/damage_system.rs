use bevy::prelude::*;
// 假设 DamageType 定义在其他地方
use super::events::DamageType;
use crate::gameplay::{
    combat::events::ProjectileHitEvent,
    constructs::components::{ArmorType, HullBlock},
};

// ------------------------------------------------------------------
// 1. 修正事件定义
// ------------------------------------------------------------------

// ------------------------------------------------------------------
// 2. 修正观察者系统
// ------------------------------------------------------------------
pub fn on_projectile_hit(
    // 使用 On<T>
    hit: On<ProjectileHitEvent>,
    mut commands: Commands,
    mut targets: Query<(&mut HullBlock, Option<&Name>)>,
) {
    let target_entity = hit.hit_entity;

    // 获取伤害数值
    let damage = hit.damage;
    let damage_type = hit.damage_type;
    info!("DEBUG: Observer triggered on entity {:?}", target_entity); // <--- 加这行！
    if let Ok((mut hull, name)) = targets.get_mut(target_entity) {
        let mut final_damage = damage;

        match hull.armor_type {
            ArmorType::Steel => {
                if damage_type == DamageType::Kinetic {
                    final_damage *= 0.8;
                }
            }
            _ => {}
        }

        // 2. 扣血
        hull.integrity -= final_damage;
        // 3. 日志 (强制打印当前血量)
        let name_str = name.map(|n| n.as_str()).unwrap_or("Entity");
        info!(
            "HIT: [{}] took {:.1} dmg. Current HP: {:.1}/{:.1}",
            name_str, final_damage, hull.integrity, hull.max_integrity
        );
        if hull.integrity <= 0.0 {
            // Bevy 0.18 中使用 despawn()，默认支持递归删除

            info!("!!! HEALTH DEPLETED -> DESPAWNING {:?} !!!", target_entity); // 醒目的日志
            commands.entity(target_entity).despawn();
        }
    }
}

// ------------------------------------------------------------------
// 3. 触发方式
// ------------------------------------------------------------------
// commands.trigger(ProjectileHitEvent {
//     entity: some_entity,
//     damage: 10.0,
//     damage_type: DamageType::Kinetic
// });
