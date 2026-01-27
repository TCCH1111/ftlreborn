use crate::galaxy::floating_origin::UniversePosition;
use crate::galaxy::orbital::{Orbit, Planet};
use avian3d::prelude::{Collider, RigidBody};
use bevy::prelude::*;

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
    orbit_radius: f32,  // 保持 f32，方便和 Bevy API 交互
    planet_radius: f32, // 保持 f32
    speed: f32,
    color: Color,
    name: &str,
) -> Entity {
    // 1. 渲染资源 (Bevy Mesh 需要 f32)
    let mesh = meshes.add(Sphere::new(planet_radius).mesh().ico(5).unwrap());

    let material = materials.add(StandardMaterial {
        base_color: color,
        perceptual_roughness: 0.8,
        reflectance: 0.1,
        ..default()
    });

    // [关键修复]：在生成前计算初始坐标
    // 随机一个起始角度
    let start_angle = rand::random::<f32>() * std::f32::consts::TAU;

    // 计算在轨道上的初始偏移量 (x = r * cos, z = r * sin)
    let initial_offset = Vec3::new(
        start_angle.cos() * orbit_radius,
        0.0,
        start_angle.sin() * orbit_radius,
    );
    commands
        .spawn((
            // [渲染组件] Bevy 0.18 写法
            Mesh3d(mesh),
            MeshMaterial3d(material),
            // 初始 Transform 设为相对位置，防止第一帧渲染闪烁
            Transform::from_translation(initial_offset),
            // [逻辑位置] 关键：初始化 UniversePosition
            // 假设恒星在 (0,0,0) 扇区。如果恒星在其他扇区，这里需要获取恒星的 UniversePosition 来相加
            UniversePosition {
                sector: IVec3::ZERO,
                local: initial_offset,
            },
            // [游戏逻辑组件]
            Planet {
                radius: planet_radius,
            },
            Orbit {
                parent: parent_star,
                radius: orbit_radius,
                speed,
                angle: start_angle, // 记录初始角度
            },
            // [物理组件] 修复类型错误
            // Avian f64 模式下，RigidBody 内部处理双精度，但枚举通常通用
            RigidBody::Kinematic,
            // 🔴 关键修复：将 f32 转换为 f64 传给 Collider
            Collider::sphere(planet_radius as f64),
            // [调试]
            Name::new(name.to_string()),
        ))
        .id()
}
