use super::projectiles::Projectile;
use bevy::prelude::*;
// 1. 引入正确的 DamageType
use super::events::DamageType;
use crate::core::input::PlayerAction;
use leafwing_input_manager::prelude::ActionState;
#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct Weapon {
    pub cooldown_timer: bevy::time::Timer,
    pub damage: f32,
    pub projectile_speed: f32,
    pub projectile_lifetime: f32,
}

impl Default for Weapon {
    fn default() -> Self {
        Self {
            // 关键：TimerMode::Once
            // 计时器跑完一次后会停在 100% 进度，等待玩家操作。
            // 这样无论玩家什么时候按下按键，都能立即响应（只要冷却好了）。
            cooldown_timer: bevy::time::Timer::from_seconds(0.15, TimerMode::Once),
            damage: 10.0,
            projectile_speed: 40.0,
            projectile_lifetime: 5.0,
        }
    }
}
// 系统：处理武器冷却
pub fn update_weapon_cooldowns(time: Res<Time>, mut query: Query<&mut Weapon>) {
    for mut weapon in query.iter_mut() {
        weapon.cooldown_timer.tick(time.delta());
    }
}

pub fn weapon_fire_system(
    mut commands: Commands,
    time: Res<Time>,
    // 获取 Entity ID 作为 shooter
    mut query: Query<(Entity, &mut Weapon, &GlobalTransform)>,
) {
    for (shooter_entity, mut weapon, transform) in query.iter_mut() {
        weapon.cooldown_timer.tick(time.delta());

        // 修复: Timer 方法调用
        // [修复] 使用 just_finished()
        if weapon.cooldown_timer.just_finished() {
            let spawn_transform = Transform::from_translation(transform.translation())
                .with_rotation(transform.rotation());

            commands.spawn((
                spawn_transform,
                Visibility::default(),
                Projectile {
                    damage: weapon.damage,
                    // 修复: Weapon 结构体没有 speed 字段，应该用 projectile_speed
                    speed: weapon.projectile_speed,
                    lifetime: bevy::time::Timer::from_seconds(5.0, bevy::time::TimerMode::Once),
                    damage_type: DamageType::Kinetic,
                    // 修复: 将 Entity 包装为 Option
                    shooter: Some(shooter_entity),
                },
            ));
        }
    }
}
// 系统：使用 ActionState 处理开火
pub fn handle_fire_input(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    // [关键修改] 查询 ActionState<PlayerAction>
    // 这代表了“玩家当前的意图”，而不是“键盘的物理状态”
    // 查询 ActionState，这里不需要 Entity ID 除非你要用它
    mut query: Query<(
        Entity,
        &GlobalTransform,
        &mut Weapon,
        &ActionState<PlayerAction>,
    )>,
) {
    for (shooter_entity, transform, mut weapon, action_state) in query.iter_mut() {
        // 1. 修复：传入引用 &PlayerAction::Fire
        let is_firing = action_state.pressed(&PlayerAction::Fire);

        // 2. 修复：使用 fraction() >= 1.0 判断是否冷却完毕
        // 这样可以规避 finished() 方法可能存在的版本/私有字段冲突
        let is_ready = weapon.cooldown_timer.fraction() >= 1.0;

        if is_firing && is_ready {
            // info!(">>> PEW! (Smooth Input)");

            let forward = transform.forward();
            let spawn_pos = transform.translation() + forward * 1.5;

            commands.spawn((
                Mesh3d(meshes.add(Sphere::new(0.2))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: Color::srgb(1.0, 1.0, 0.0),
                    emissive: LinearRgba::rgb(5.0, 5.0, 0.0), // 更亮的发光
                    ..default()
                })),
                Transform::from_translation(spawn_pos),
                Projectile {
                    speed: weapon.projectile_speed,
                    damage: weapon.damage,
                    damage_type: DamageType::Kinetic,
                    lifetime: bevy::time::Timer::from_seconds(
                        weapon.projectile_lifetime,
                        TimerMode::Once,
                    ),
                    shooter: Some(shooter_entity),
                },
                Name::new("Bullet"),
            ));

            // 3. 关键：开火后手动重置计时器
            // 这会让 fraction 回到 0.0，开始新一轮冷却
            weapon.cooldown_timer.reset();
        }
    }
}
