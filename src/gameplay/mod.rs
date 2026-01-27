pub mod combat;
pub mod constructs;
pub mod mechanics;
// 其他模块保留声明
pub mod ai;
pub mod blueprints;
pub mod crew;
pub mod economy;
pub mod faction;
pub mod history_sim;
pub mod inventory;
pub mod medical;
pub mod missions;
pub mod narrative;
pub mod objects;
pub mod realism;
pub mod research;
pub mod vfx;

use crate::interaction::camera::flight::CameraFollow;
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
// 引入 Leafwing
use crate::core::input::{InputPlugin, PlayerAction, default_input_map};
use crate::galaxy::generation::planet::spawn_planet;
use crate::galaxy::generation::stellar::spawn_star;
use leafwing_input_manager::prelude::*;
// 引入 Galaxy
use crate::galaxy::GalaxyPlugin;
use crate::galaxy::floating_origin::{
    UniversePosition, recenter_universe_system, sync_universe_transforms,
};
use crate::galaxy::orbital::{Orbit, Star, propagate_orbits};
use crate::galaxy::vfx::{StarField, draw_stars_system}; // 引入 StarField
// 引入 Constructs
use constructs::components::{
    ArmorType, BlackHoleDrive, Engine, HullBlock, PartType, Reactor, Ship, Velocity,
};
use constructs::systems::movement::{
    movement_input_system, physics_integration_system, warp_drive_system,
};

//相机

use crate::interaction::camera::flight::camera_follow_system;

pub struct GameplayPlugin;

impl Plugin for GameplayPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(Color::BLACK))
            .register_type::<UniversePosition>()
            .register_type::<Star>()
            .register_type::<Orbit>()
            .register_type::<BlackHoleDrive>()
            .add_plugins((
                constructs::ConstructsPlugin,
                combat::CombatPlugin,
                InputPlugin,
                GalaxyPlugin, // 2. 注册 Galaxy 插件
            ))
            .add_systems(
                Update,
                (
                    movement_input_system,
                    warp_drive_system,
                    propagate_orbits,
                    physics_integration_system.after(movement_input_system),
                    recenter_universe_system.after(physics_integration_system),
                    // [修复]：使用全路径并直接链式调用 .before()
                    // 这样既解决了"找不到名称"的问题，也应用了排序约束
                    camera_follow_system.before(sync_universe_transforms),
                ),
            )
            .init_resource::<StarField>()
            .add_systems(Update, draw_stars_system)
            .add_systems(Startup, setup_hardcore_space);
    }
}

fn setup_hardcore_space(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // 1. 玩家飞船
    // [修复] 将 spawn 的结果赋值给 ship_entity 并调用 .id()
    let ship_entity = commands
        .spawn((
            Mesh3d(meshes.add(Cuboid::new(1.0, 0.5, 2.0))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgb(0.8, 0.8, 0.9),
                metallic: 0.8,
                perceptual_roughness: 0.2,
                ..default()
            })),
            Transform::default(),
            // 初始位置：离恒星 2000 单位
            UniversePosition::new(IVec3::ZERO, Vec3::new(0.0, 0.0, 2000.0)),
            Ship,
            Velocity {
                damping: 0.5,
                ..default()
            },
            Engine {
                thrust: 100.0,
                turn_speed: 2.5,
            },
            BlackHoleDrive::default(),
            HullBlock {
                integrity: 100.0,
                max_integrity: 100.0,
                ..default()
            },
            Reactor::default(),
            crate::gameplay::combat::weapons::Weapon::default(),
            default_input_map(),
            ActionState::<PlayerAction>::default(),
        ))
        .with_children(|parent| {
            // 尾焰
            parent.spawn((
                Mesh3d(meshes.add(Sphere::new(0.2))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: Color::srgb(0.0, 0.5, 1.0),
                    emissive: LinearRgba::rgb(0.0, 10.0, 50.0),
                    ..default()
                })),
                Transform::from_xyz(0.0, 0.0, 1.2),
            ));
        })
        .id(); // [关键] 获取 Entity ID

    // 相机
    commands.spawn((
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            far: 1e12, // 视距 1万亿
            ..default()
        }),
        Transform::from_xyz(0.0, 5.0, 15.0).looking_at(Vec3::ZERO, Vec3::Y),
        // 相机必须有 UniversePosition 才能看到 VFX
        UniversePosition::new(IVec3::ZERO, Vec3::new(0.0, 10.0, 2015.0)),
        bevy::render::view::Hdr,
        // 添加 Bloom 组件来启用辉光
        Bloom::NATURAL,
        // [修复] 这里传入 ship_entity，而不是 ship_mat
        crate::interaction::camera::flight::CameraFollow {
            target: ship_entity,
            offset: Vec3::new(0.0, 8.0, 20.0), // 第三人称视角
            look_at: Vec3::new(0.0, 0.0, -20.0),
            smoothness: 0.1,
        },
    ));

    // 2. 恒星
    // 2. 恒星 (使用新函数)
    // --- 2. 恒星 (Sun) ---
    // 恒星位于 (0,0,0)
    let sun = spawn_star(
        &mut commands,
        &mut meshes,
        &mut materials,
        UniversePosition::new(IVec3::ZERO, Vec3::ZERO),
        500.0,
        Color::srgb(1.0, 0.6, 0.0),
        "Sol",
    );

    // --- 3. 行星 ---
    // 半径 8000.0，从原点看过去比较小，但应该能看到
    // 3. 行星 (使用新函数)
    spawn_planet(
        &mut commands,
        &mut meshes,    // [修复] 补上 meshes 参数
        &mut materials, // [修复] 补上 materials 参数
        sun,
        8000.0, // 轨道半径
        100.0,  // 行星半径
        0.05,   // 速度
        Color::srgb(0.1, 0.4, 0.8),
        "Earth-like",
    );

    // 再来一个远的
    spawn_planet(
        &mut commands,
        &mut meshes,    // [修复] 记得这里也要补
        &mut materials, // [修复] 记得这里也要补
        sun,
        15000.0,
        300.0,
        0.02,
        Color::srgb(0.8, 0.2, 0.2),
        "Mars-like",
    );
    // --- 4. 调整相机位置以便观察 ---
    // 目前飞船在 Z=2000，相机在 Z=2015。
    // 恒星在 Z=0。
    // 相机看向 -Z 方向，恒星在飞船前方 2000 单位处。
    //
    // 如果你想一眼看到全部，建议暂时把相机拉高、拉远进行调试：
    commands.spawn((
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            far: 1e12,
            ..default()
        }),
        // [调试建议]：把相机放在飞船上方更高的地方，俯视整个星系
        // 例如：位置 (0, 4000, 4000)，看向 (0,0,0)
        Transform::from_xyz(0.0, 4000.0, 4000.0).looking_at(Vec3::ZERO, Vec3::Y),
        UniversePosition::new(IVec3::ZERO, Vec3::new(0.0, 4000.0, 4000.0)),
        bevy::render::view::Hdr, // [Bevy 0.18] 正确
        Bloom::NATURAL,
        // [注意]：调试时可以先注释掉 CameraFollow，防止它强制把相机拉回飞船屁股后面
        // 确认星球生成没问题了，再把 Follow 加回来
        // crate::interaction::camera::flight::CameraFollow { ... },
    ));

    // --- 5. 环境光 ---
    // [Bevy 0.18] GlobalAmbientLight 是 Resource，用法正确 [1]
    commands.insert_resource(GlobalAmbientLight {
        color: Color::WHITE,
        // 建议稍微调亮一点，或者确保行星材质的 reflectance 足够高
        brightness: 500.0,
        ..default()
    });
}
