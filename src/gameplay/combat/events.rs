use bevy::prelude::*;

#[derive(Reflect, Debug, Clone, Copy, PartialEq, Default)]
pub enum DamageType {
    #[default]
    Kinetic,
    Thermal,
    Energy,
    Explosive,
}

#[derive(Event, Debug, Clone, Reflect)]
pub struct ProjectileHitEvent {
    pub damage: f32,
    pub hit_point: Vec3,
    pub hit_normal: Vec3,
    pub damage_type: DamageType,
    pub attacker: Option<Entity>,
    pub(crate) hit_entity: Entity,
}
