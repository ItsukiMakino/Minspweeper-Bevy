use super::components::*;
use bevy::{
    color::{Color, palettes},
    ecs::{relationship::RelatedSpawnerCommands, system::Commands},
    input::{
        keyboard::{Key, KeyboardInput},
        *,
    },
    prelude::*,
    ui::RelativeCursorPosition,
    window::WindowResized,
};
use rand::{rng, seq::SliceRandom};

const BACKGROUND: Color = Color::WHITE;
const CELL: Color = Color::Srgba(palettes::basic::AQUA);
const CELL_BG: Color = Color::Srgba(palettes::basic::GRAY);
const GRID_SIZE: usize = 16;
const SQURE_RATIO: f32 = 0.87;
const BOMB_COUNT: usize = 40;

pub fn init(mut commands: Commands) {
    commands.spawn(Camera2d);
    commands.spawn(gen_bg_1()).with_children(|parent| {
        parent
            .spawn(gen_bg_2())
            .with_children(|mut parent| gen_grid(&mut parent));
    });
}
fn gen_grid(command: &mut RelatedSpawnerCommands<'_, ChildOf>) {
    // 0..256 の番号リストをシャッフル
    let mut indices: Vec<usize> = (0..GRID_SIZE * GRID_SIZE).collect();
    indices.shuffle(&mut rng());
    // 先頭 40 個を爆弾に
    let bomb_set: std::collections::HashSet<usize> = indices.into_iter().take(BOMB_COUNT).collect();

    for idx in 0..(GRID_SIZE * GRID_SIZE) {
        let is_bomb = bomb_set.contains(&idx);
        command.spawn(gen_cell(is_bomb));
    }
}
pub fn resize_window(
    mut resize: EventReader<WindowResized>,
    mut params: ParamSet<(Query<&mut Node, With<Square>>, Query<&mut Node, With<Cell>>)>,
) {
    for e in resize.read() {
        // Square ノードを解像度に合わせて正方形になるように描画する
        let square_size = e.width.min(e.height) * SQURE_RATIO;
        for mut square in params.p0().iter_mut() {
            square.width = Val::Px(square_size);
            square.height = Val::Px(square_size);
        }
        // cell は親に合わせて等間隔で並べる
        for mut cell in params.p1().iter_mut() {
            cell.width = Val::Percent(100.0 / GRID_SIZE as f32);
            cell.height = Val::Percent(100.0 / GRID_SIZE as f32);
        }
    }
}
pub fn on_space(
    mut commands: Commands,
    mut params: ParamSet<(Query<Entity, With<Button>>, Query<Entity, With<Square>>)>,
    mut e: EventReader<KeyboardInput>,
) {
    if let Some(ev) = e.read().next() {
        if ev.logical_key == Key::Space && ev.state == ButtonState::Pressed {
            //cell をすべて削除
            for entity in params.p0().iter_mut() {
                commands.entity(entity).despawn();
            }
            //新しいcellを生成
            for parent_entity in params.p1().iter_mut() {
                commands.entity(parent_entity).with_children(|mut parent| {
                    gen_grid(&mut parent);
                });
            }
        }
    }
}
fn gen_cell(is_bomb: bool) -> impl Bundle {
    (
        Button,
        Node {
            width: Val::Percent(100.0 / GRID_SIZE as f32),
            height: Val::Percent(100.0 / GRID_SIZE as f32),
            border: UiRect::all(Val::Px(2.0)),
            // align_items: AlignItems::Center,
            // justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(CELL),
        RelativeCursorPosition::default(),
        Cell { is_bomb },
    )
}
fn gen_bg_1() -> impl Bundle {
    (
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(BACKGROUND),
    )
}
fn gen_bg_2() -> impl Bundle {
    (
        Node {
            padding: UiRect::all(Val::Px(1.0)),
            // row_gap: Val::Px(4.0),
            // column_gap: Val::Px(4.0),
            display: Display::Flex,    // フレックスレイアウト
            flex_wrap: FlexWrap::Wrap, // 行が足りなくなったら折り返す
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::FlexStart, // 横方向のそろえ方
            align_items: AlignItems::FlexStart,
            ..default()
        },
        BackgroundColor(CELL_BG),
        Square,
    )
}
