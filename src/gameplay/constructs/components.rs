// Module: components
use bevy::prelude::*;
// 引入热力学组件（如果还没有，先定义个空的占位）
use crate::gameplay::mechanics::thermodynamics::{HeatSource, HeatState};

// 定义零件类型
#[derive(Component, Reflect, Clone, Copy, PartialEq, Debug)]
#[reflect(Component)]
pub enum PartType {
    Hull,
    Armor,
    Thruster,
    Reactor,
    Weapon,
    Structure,
}

#[derive(Reflect, Debug, Clone, Copy, PartialEq, Default)]
pub enum ArmorType {
    #[default]
    Steel,
    Composite,
    Reactive,
}

// ----------------------------------------------------------------------------
// [模板应用: Part 3 - Bitflags Wrapped Style]
// 使用透明结构体包装 u32，用于极高性能的状态管理
// ----------------------------------------------------------------------------
#[repr(transparent)]
#[derive(Component, Reflect, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
#[reflect(Component)]
pub struct SystemStatusFlags(pub u32);

impl SystemStatusFlags {
    // 正常运行
    pub const ONLINE: u32 = 0b0000_0001;
    // 离线/关闭
    pub const OFFLINE: u32 = 0b0000_0010;
    // 受到离子干扰 (EMP)
    pub const IONIZED: u32 = 0b0000_0100;
    // 过热
    pub const OVERHEATED: u32 = 0b0000_1000;
    // 物理损坏
    pub const DAMAGED: u32 = 0b0001_0000;
    // 致命故障 (不可修复)
    pub const CRITICAL: u32 = 0b0010_0000;
    // 真空暴露 (气密性丧失)
    pub const VACUUM: u32 = 0b0100_0000;

    /// 检查是否包含某个标志位
    #[inline]
    pub fn has(&self, flag: u32) -> bool {
        (self.0 & flag) == flag
    }

    /// 设置标志位
    #[inline]
    pub fn set(&mut self, flag: u32) {
        self.0 |= flag;
    }

    /// 清除标志位
    #[inline]
    pub fn unset(&mut self, flag: u32) {
        self.0 &= !flag;
    }

    /// 切换标志位
    #[inline]
    pub fn toggle(&mut self, flag: u32) {
        self.0 ^= flag;
    }
}

#[derive(Component, Reflect, Default)]
#[reflect(Component)]
#[require(Transform, Visibility, HeatState)] // <--- 自动拥有坐标、可见性和热量状态
pub struct HullPart {
    pub max_integrity: f32,
    pub integrity: f32,
}

// ----------------------------------------------------------------------------
// 核心组件定义
// ----------------------------------------------------------------------------

#[derive(Component, Reflect, Default)]
#[reflect(Component)]
#[require(Transform, Visibility, SystemStatusFlags)] // 自动添加状态标志
pub struct HullBlock {
    pub integrity: f32,
    pub max_integrity: f32,
    pub armor_type: ArmorType,
}

#[derive(Component, Reflect)]
#[reflect(Component)]
#[require(HullBlock, HeatSource)]
pub struct Reactor {
    pub max_output: f32,
    pub fuel_efficiency: f32,
}

impl Default for Reactor {
    fn default() -> Self {
        Self {
            max_output: 1000.0,
            fuel_efficiency: 1.0,
        }
    }
}

#[derive(Component, Default, Reflect)]
#[reflect(Component)]
pub struct Ship;

// 2. 自定义物理组件 (牛顿动力学基础)
#[derive(Component, Default, Reflect, Debug)]
#[reflect(Component)]
pub struct Velocity {
    pub linear: Vec3,  // 线性速度 (漂移用)
    pub angular: Vec3, // 角速度 (旋转用)
    pub damping: f32,  // 阻尼 (太空阻力，设为 0.0 就是无摩擦，0.5 就是稍微有点阻力)
}

// 3. 引擎属性
#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct Engine {
    pub thrust: f32,     // 推力大小
    pub turn_speed: f32, // 转向速度
}

impl Default for Engine {
    fn default() -> Self {
        Self {
            thrust: 25.0,
            turn_speed: 3.0,
        }
    }
}

#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct BlackHoleDrive {
    pub charge: f32,
    pub max_charge: f32,
    pub charging: bool,
    pub jump_distance: f32, // 跳跃距离
}

impl Default for BlackHoleDrive {
    fn default() -> Self {
        Self {
            charge: 0.0,
            max_charge: 5.0, // 需要充能5秒
            charging: false,
            jump_distance: 50_000.0, // 一次跳跃 5万单位 (约2.5个扇区)
        }
    }
}

// 自动导航标记
#[derive(Component, Reflect, Default)]
#[reflect(Component)]
pub struct NavTarget {
    pub target_pos: Vec3, // 暂时用 Vec3, 理想情况应该是 UniversePosition
    pub active: bool,
}
