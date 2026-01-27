use crate::galaxy::floating_origin::{SECTOR_SIZE, UniversePosition};
use crate::galaxy::orbital::Orbit;
use bevy::prelude::*;
use rand::{Rng, SeedableRng};

// [重要] 别忘了在 main.rs 或插件中注册这个资源：
// app.init_resource::<StarField>();
#[derive(Resource)]
pub struct StarField {
    stars: Vec<(Vec3, f32)>,
}

impl FromWorld for StarField {
    fn from_world(_world: &mut World) -> Self {
        // 1. 初始化随机数生成器
        let mut rng = rand::rngs::StdRng::seed_from_u64(42);
        let mut stars = Vec::with_capacity(2000);

        for _ in 0..2000 {
            let dir = Vec3::new(
                // [修复] gen_range -> random_range
                rng.random_range(-1.0..1.0),
                rng.random_range(-1.0..1.0),
                rng.random_range(-1.0..1.0),
            )
            .normalize();

            // [修复] gen_range -> random_range
            let brightness = rng.random_range(0.2..0.8);

            stars.push((dir, brightness));
        }
        Self { stars }
    }
}
pub fn draw_orbits_system(
    mut gizmos: Gizmos,
    orbit_query: Query<&Orbit>,
    parent_query: Query<&UniversePosition>,
    // [Bevy 0.18] Single 是正确的。注意：如果场景中没有带 UniversePosition 的相机，这会 Panic。
    // 如果相机可能不存在，改用 Option<Single<...>>
    cam_pos: Single<&UniversePosition, With<Camera>>,
) {
    let cam_pos = *cam_pos;

    for orbit in orbit_query.iter() {
        if let Ok(parent_pos) = parent_query.get(orbit.parent) {
            // [修复逻辑]
            // 计算父天体在"当前渲染世界"中的绝对坐标。
            // 假设 UniversePosition.local 等同于 Transform.translation (在当前扇区内)
            let sector_diff = (parent_pos.sector - cam_pos.sector).as_vec3() * SECTOR_SIZE;

            // ❌ 之前错误的写法: parent_pos.local + sector_diff - cam_pos.local
            // ✅ 正确写法: 只要算出它在当前扇区的绝对位置即可
            // Gizmos 会基于相机的 Transform (View Matrix) 自动处理相对位置
            let center_render_pos = parent_pos.local + sector_diff;

            // 视距剔除 (这里需要计算相对于相机的距离来决定是否绘制)
            let distance_sq = center_render_pos.distance_squared(cam_pos.local);

            if distance_sq < (50000.0 * 50000.0) {
                gizmos
                    .circle(
                        Isometry3d::new(
                            center_render_pos,
                            Quat::from_rotation_x(std::f32::consts::PI / 2.0),
                        ),
                        orbit.radius,
                        Color::srgb(0.3, 0.5, 1.0).with_alpha(0.3),
                    )
                    .resolution(64);
            }
        }
    }
}

pub fn draw_stars_system(
    mut gizmos: Gizmos,
    // [修复] 确保 StarField 资源存在，避免 Panic
    star_field: Option<Res<StarField>>,
    cam_query: Single<&Transform, With<Camera>>,
) {
    // 如果资源还没初始化（比如第一帧），直接返回不画
    let Some(star_field) = star_field else {
        return;
    };

    let cam_translation = cam_query.translation;
    let dist = 5000.0;

    for (dir, brightness) in &star_field.stars {
        // ✅ 逻辑正确：跟随相机的 Skybox 效果
        let pos = cam_translation + (*dir * dist);
        gizmos.line(pos, pos + *dir * 10.0, Color::WHITE.with_alpha(*brightness));
    }
}
