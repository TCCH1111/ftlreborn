// Module: widgets
use bevy::prelude::*;
use bevy_egui::egui::{self, Response, Ui, Rect, Sense, Vec2, WidgetInfo, WidgetType, Color32, Stroke, Pos2};

/// ----------------------------------------------------------------------------
/// [模板应用: Part 4 - Custom Egui Widget Painting]
/// 绘制一个科幻风格的飞船模块槽位按钮
/// ----------------------------------------------------------------------------
/// 
/// # Parameters
/// - `ui`: Egui 上下文
/// - `size`: 按钮大小
/// - `integrity_pct`: 结构完整度 (0.0 - 1.0)
/// - `is_powered`: 是否通电
pub fn sci_fi_module_button(
    ui: &mut Ui, 
    size: Vec2, 
    label: &str, 
    integrity_pct: f32,
    is_powered: bool
) -> Response {
    // 1. 分配空间和 ID
    // 类似于文档中的 ui.auto_id_with("window_close_button")
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());

    // 2. 交互反馈 (Hover/Click 状态)
    if ui.is_rect_visible(rect) {
        let visuals = ui.style().interact(&response);
        let painter = ui.painter();

        // --- A. 绘制背景 (带切角的科幻矩形) ---
        // 我们不画圆角矩形，画硬朗的切角
        let color = if is_powered { 
            Color32::from_rgb(20, 40, 50) // 深蓝背景
        } else {
            Color32::from_rgb(30, 20, 20) // 暗红背景 (断电)
        };
        
        // 简单的矩形填充
        painter.rect_filled(rect, 2.0, color);
        
        // --- B. 绘制边框 (高亮) ---
        let stroke_color = if response.hovered() || response.clicked() {
            Color32::WHITE
        } else {
            Color32::from_rgb(100, 100, 120)
        };
        
        // 绘制四个角的装饰线 (Sci-Fi Look)
        let corner_len = size.x * 0.2;
        let stroke = Stroke::new(1.5, stroke_color);

        // 左上角
        painter.line_segment([rect.min, rect.min + Vec2::new(corner_len, 0.0)], stroke);
        painter.line_segment([rect.min, rect.min + Vec2::new(0.0, corner_len)], stroke);
        
        // 右下角
        painter.line_segment([rect.max, rect.max - Vec2::new(corner_len, 0.0)], stroke);
        painter.line_segment([rect.max, rect.max - Vec2::new(0.0, corner_len)], stroke);

        // --- C. 绘制血条 (完整度) ---
        let bar_height = 4.0;
        let bar_rect = Rect::from_min_size(
            Pos2::new(rect.min.x + 4.0, rect.max.y - bar_height - 4.0),
            Vec2::new((rect.width() - 8.0) * integrity_pct, bar_height)
        );
        
        let bar_color = if integrity_pct > 0.6 {
            Color32::GREEN
        } else if integrity_pct > 0.3 {
            Color32::YELLOW
        } else {
            Color32::RED
        };
        
        painter.rect_filled(bar_rect, 1.0, bar_color);

        // --- D. 绘制文字 ---
        painter.text(
            rect.center() - Vec2::new(0.0, bar_height),
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::proportional(14.0),
            stroke_color,
        );
    }

    // 3. 添加无障碍信息 (Accessibility)
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), label));

    response
}