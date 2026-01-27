// Module: machines
use bevy::prelude::*;
// 引入你在 components.rs 定义的 BlackHoleDrive
use crate::gameplay::constructs::components::BlackHoleDrive;
use crate::gameplay::mechanics::thermodynamics::HeatState;

pub fn black_hole_drive_system(
    time: Res<Time>,
    // 你的逻辑里可能需要同事操作引擎和热量
    mut query: Query<(&mut BlackHoleDrive, &mut HeatState)>,
) {
    let _dt = time.delta_secs();

    for (mut _drive, mut _heat) in query.iter_mut() {
        // --- 填入你原有的黑洞逻辑 ---
    }
}
