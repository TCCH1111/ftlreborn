// Module: ship_editor
use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};

// 确保你引入了正确的组件和控件
use crate::gameplay::constructs::components::{HullBlock, PartType, Reactor, SystemStatusFlags};
use crate::ui::widgets::sci_fi_module_button;

pub fn ship_editor_ui(
    // 1. 使用 EguiContexts 作为 SystemParam
    mut contexts: EguiContexts,
    // 查询飞船零件的数据
    query: Query<(
        Entity,
        &Name,
        &HullBlock,
        &SystemStatusFlags,
        Option<&Reactor>,
    )>,
    // 2. 如果你需要发送事件（如 TODO 中提到的），你需要 Commands
    // mut commands: Commands,
) {
    // 3. 关键修复：ctx_mut() 返回 Result，必须处理错误或解包
    // 如果找不到主窗口上下文（例如窗口未初始化），这里会返回 Err
    let ctx = match contexts.ctx_mut() {
        Ok(ctx) => ctx,
        Err(_) => return, // 如果没有上下文，直接跳过本帧渲染
    };

    egui::Window::new("Ship Systems Config")
        .vscroll(true)
        .show(ctx, |ui| {
            ui.heading("Core Modules");
            ui.separator();

            // 使用 Grid 布局我们的自定义按钮
            egui::Grid::new("ship_modules_grid")
                .spacing(egui::vec2(10.0, 10.0))
                .show(ui, |ui| {
                    let mut counter = 0;

                    for (entity, name, hull, flags, reactor) in query.iter() {
                        // 解析状态标志
                        // 注意：确保 SystemStatusFlags 实现了 has 方法，或者改用位运算
                        // 例如: (flags.0 & SystemStatusFlags::ONLINE.0) != 0
                        let is_online = flags.has(SystemStatusFlags::ONLINE);
                        let is_critical = flags.has(SystemStatusFlags::CRITICAL);

                        // 防止除以零（虽然 max_integrity 通常不为 0）
                        let integrity_pct = if hull.max_integrity > 0.0 {
                            hull.integrity / hull.max_integrity
                        } else {
                            0.0
                        };

                        // 决定显示文本
                        let label = if let Some(r) = reactor {
                            format!("Reactor\n{:.0}MW", r.max_output)
                        } else {
                            name.as_str().to_string()
                        };

                        // 调用自定义控件
                        let btn_size = egui::vec2(100.0, 80.0);
                        let response = sci_fi_module_button(
                            ui,
                            btn_size,
                            &label,
                            integrity_pct,
                            is_online && !is_critical,
                        );

                        if response.clicked() {
                            // 注意：flags 需要 #[derive(Debug)] 才能在这里打印
                            info!("Clicked module: {:?} Status: {:?}", name, flags);

                            // TODO: 发送 TogglePowerEvent
                            // commands.trigger(TogglePowerEvent { target: entity });
                        }

                        // Grid 换行逻辑
                        counter += 1;
                        if counter % 3 == 0 {
                            ui.end_row();
                        }
                    }
                });
        });
}
