// Module: grid_graph
use bevy::prelude::*;
use std::collections::HashMap;

// 1. 搬运你的 GridPosition (或者直接使用 IVec3，建议用 IVec3 方便物理计算)
pub type GridPosition = IVec3;

// 2. 搬运 Layer 枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Reflect)]
pub enum Layer {
    Base,   // 地板、装甲
    Object, // 机器、墙壁
    Roof,   // 管线
}

// 3. 搬运 TileData
#[derive(Debug, Default, Clone, Reflect)]
pub struct TileData {
    pub base: Option<Entity>,
    pub object: Option<Entity>,
    pub roof: Option<Entity>,
}

// 4. 核心组件
#[derive(Component, Default, Reflect)]
#[reflect(Component)] // 必须注册反射，方便编辑器调试
pub struct ShipGrid {
    pub map: HashMap<GridPosition, TileData>,
}

impl ShipGrid {
    // 这里直接粘贴你原有的 set_part, get_part, take_part 方法
    // 逻辑完全不需要变，它们是纯数据操作
    pub fn set_part(&mut self, pos: GridPosition, layer: Layer, entity: Entity) {
        let tile = self.map.entry(pos).or_default();
        match layer {
            Layer::Base => tile.base = Some(entity),
            Layer::Object => tile.object = Some(entity),
            Layer::Roof => tile.roof = Some(entity),
        }
    }

    /// 获取物体
    pub fn get_part(&self, pos: &GridPosition, layer: Layer) -> Option<Entity> {
        self.map.get(pos).and_then(|tile| match layer {
            Layer::Base => tile.base,
            Layer::Object => tile.object,
            Layer::Roof => tile.roof,
        })
    }

    /// 拿走物体 (用于删除)
    pub fn take_part(&mut self, pos: &GridPosition, layer: Layer) -> Option<Entity> {
        if let Some(tile) = self.map.get_mut(pos) {
            match layer {
                Layer::Base => tile.base.take(),
                Layer::Object => tile.object.take(),
                Layer::Roof => tile.roof.take(),
            }
        } else {
            None
        }
    }
}
