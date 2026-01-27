use bevy::prelude::*;

pub fn setup_hud(mut commands: Commands) {
    commands
        .spawn((
            // [修复1] NodeBundle 被弃用/移除。
            // 现在直接使用 Node 组件来定义布局 (原 Style 的字段都移到了这里)
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            // [注意] 根节点通常不需要背景色，所以这里只放 Node
        ))
        .with_children(|parent| {
            // 十字准星
            parent.spawn((
                // [修复2] 这里的 Node 包含了原来的 Style 属性
                Node {
                    width: Val::Px(10.0),
                    height: Val::Px(10.0),
                    // [修复3] border 宽度定义在 Node 中
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                // [修复4] 背景颜色是独立的组件
                BackgroundColor(Color::WHITE),
                // [修复5] BorderColor 现在包含四个边，必须使用 .all() 或指定边
                BorderColor::all(Color::BLACK),
                // [可选] 如果你想让它显示在最上层，Bevy 0.18 修复了 Z-Index
                // GlobalZIndex(1),
            ));
        });
}
