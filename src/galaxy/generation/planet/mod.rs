use crate::galaxy::floating_origin::UniversePosition;
use crate::galaxy::orbital::{Orbit, Planet};
use avian3d::prelude::{Collider, RigidBody};
use bevy::prelude::*;
use std::f32::consts::TAU; // 引入 TAU (2*PI)
// 确保子模块可见 (如果有 terrain.rs 等)
pub mod biomes;
pub mod climate;
pub mod geology;
pub mod terrain;

/// 生成一颗行星 (绑定轨道)
pub fn spawn_planet(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    parent_star: Entity,
    orbit_radius: f32,
    planet_radius: f32,
    speed: f32,
    color: Color,
    name: &str,
) -> Entity {
    // 1. 立即计算初始位置
    let start_angle = rand::random::<f32>() * TAU;

    // 计算相对偏移量 (X, 0, Z)
    // 假设恒星在 (0,0,0)，如果恒星位置是动态的，这里需要传入恒星的 pos
    let initial_offset = Vec3::new(
        start_angle.cos() * orbit_radius,
        0.0,
        start_angle.sin() * orbit_radius,
    );

    // 2. 创建资源
    let mesh = meshes.add(Sphere::new(planet_radius).mesh().ico(5).unwrap());
    let material = materials.add(StandardMaterial {
        base_color: color,
        perceptual_roughness: 0.8,
        reflectance: 0.2,
        ..default()
    });

    commands
        .spawn((
            // Bevy 0.18 渲染组件 [1][2]
            Mesh3d(mesh),
            MeshMaterial3d(material),
            // [修复关键点 1] 设置初始 Transform，防止第一帧在原点闪烁
            Transform::from_translation(initial_offset),
            // [修复关键点 2] 设置正确的逻辑位置
            UniversePosition {
                sector: IVec3::ZERO,
                local: initial_offset,
            },
            // 游戏逻辑组件
            Planet {
                radius: planet_radius,
            },
            Orbit {
                parent: parent_star,
                radius: orbit_radius,
                speed,
                angle: start_angle, // [修复关键点 3] 存储在这个角度，以便后续系统接手
            },
            Name::new(name.to_string()),
            // 如果使用 Avian 物理，记得加 Collider
            Collider::sphere(planet_radius as f64),
            RigidBody::Kinematic,
        ))
        .id()
}
