use crate::galaxy::floating_origin::UniversePosition;
use crate::galaxy::orbital::Star;
use avian3d::prelude::*; // 引入物理引擎
use bevy::prelude::*;

pub fn spawn_star(
    commands: &mut Commands,
    // 建议传入缓存的 Handle，或者使用 Resource 获取，避免重复创建
    // 这里为了演示仍保留参数，但建议架构上改为 Resource
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    pos: UniversePosition,
    radius: f32,
    color: Color,
    name: &str,
) -> Entity {
    // 1. 资源管理优化建议：
    // 理想情况下，应使用 meshes.add(Sphere::default()) 创建一个单位球
    // 然后通过 Transform::from_scale(Vec3::splat(radius)) 来缩放
    // 这里保留原逻辑，但请注意这点。
    let mesh = meshes.add(Sphere::new(radius).mesh().ico(5).unwrap());

    // 2. 材质
    let material = materials.add(StandardMaterial {
        base_color: color,
        // HDR 强度，配合 Bloom 使用
        emissive: LinearRgba::from(color) * 100.0,
        unlit: true,
        ..default()
    });

    commands
        .spawn((
            // [Bevy 0.18] 渲染组件
            Mesh3d(mesh),
            MeshMaterial3d(material),
            // [浮动原点]
            Transform::default(),
            pos,
            // [游戏逻辑]
            Star {
                mass: 1.0e10 * radius,
                radius,
                color,
            },
            Name::new(name.to_string()),
            // [物理 - Avian f64] 关键补充
            // 恒星是静态的，撞上去飞船会毁，但恒星不动
            RigidBody::Static,
            // 必须转为 f64，且 Avian 0.4+ 的 Collider 默认不跟随 Transform 的 scale
            // 所以如果用 Transform 缩放网格，这里也要手动设置大小
            Collider::sphere(radius as f64),
            // 设置碰撞层级：恒星属于 Environment 或 Star 层
            // CollisionLayers::new(GameLayer::Star, GameLayer::Player),

            // [光源]
            PointLight {
                intensity: 100_000_000.0,
                range: 10_000_000.0,    // 增大范围以覆盖更远的轨道
                shadows_enabled: false, // 建议关闭，超大范围点光源阴影开销极大且效果差
                // 如果必须开启阴影，需要极大的 bias
                // shadow_depth_bias: 0.5,
                ..default()
            },
        ))
        .id()
}
