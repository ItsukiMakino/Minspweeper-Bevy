use super::components::*;
use bevy::{asset::AssetServer, prelude::*};
pub fn init(mut commands: Commands, assets: Res<AssetServer>) {
    commands.spawn(Camera2d);
    commands.spawn(gen_bg());
    commands.spawn(button(&assets));
}
const BACKGROUND: Color = Color::WHITE;
const CELL: Color = Color::BLACK;
const NORMAL_BUTTON: Color = Color::BLACK;

fn button(asset_server: &AssetServer) -> impl Bundle + use<> {
    (
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![(
            Node {
                width: Val::Px(150.0),
                height: Val::Px(65.0),
                border: UiRect::all(Val::Px(5.0)),
                // horizontally center child text
                justify_content: JustifyContent::Center,
                // vertically center child text
                align_items: AlignItems::Center,
                ..default()
            },
            BorderColor(Color::BLACK),
            BorderRadius::MAX,
            BackgroundColor(NORMAL_BUTTON),
            children![(
                Text::new("Button"),
                TextFont {
                    font: asset_server.load("fonts/NotoSansCJKjp-Bold.otf"),
                    font_size: 33.0,
                    ..default()
                },
                TextColor(Color::srgb(0.9, 0.9, 0.9)),
                TextShadow::default(),
            )]
        )],
    )
}
fn gen_bg() -> impl Bundle + use<> {
    (
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(CELL),
        children![(
            Node {
                width: Val::Percent(70.0),
                height: Val::Percent(70.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(BACKGROUND),
            Square,
        )],
    )
}
pub fn update_square_size(windows: Single<&mut Window>, mut query: Query<&mut Node, With<Square>>) {
    let size = windows.resolution.width().min(windows.resolution.height()); // 短い方のサイズを採用
    query.iter_mut().for_each(|mut x| {
        x.width = Val::Px(size * 0.85);
        x.height = Val::Px(size * 0.85);
    })
}
