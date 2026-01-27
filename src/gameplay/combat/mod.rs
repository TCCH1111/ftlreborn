pub mod damage_system;
pub mod events; // <--- 必须有这就话
pub mod projectiles;
pub mod weapons;

use bevy::prelude::*;

use events::ProjectileHitEvent;

use projectiles::{Projectile, move_projectiles};
use weapons::{Weapon, handle_fire_input, update_weapon_cooldowns, weapon_fire_system};

use crate::gameplay::combat::projectiles::projectile_collision_detect;

pub struct CombatPlugin;
impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        // [调试] 如果控制台没打印这行字，说明 CombatPlugin 根本没加载！
        println!(">>> CombatPlugin Loaded! Observer registered.");
        app.register_type::<events::ProjectileHitEvent>()
            .add_observer(damage_system::on_projectile_hit)
            // 确保事件被注册
            .register_type::<Projectile>()
            .register_type::<Weapon>()
            // 注册系统
            .add_observer(damage_system::on_projectile_hit)
            .add_systems(
                Update,
                (
                    update_weapon_cooldowns,     // 1. 让武器冷却计时器走动
                    handle_fire_input,           // 2. 监听按键生成子弹
                    move_projectiles,            // 3. 让子弹飞
                    projectile_collision_detect, // 4. 检测碰撞并发送伤害事件
                    weapon_fire_system,
                    move_projectiles,
                    // 这里可以利用 System Set 进行排序，稍后会讲
                ),
            );
    }
}
