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
const CELL_OPEND: Color = Color::Srgba(palettes::basic::GRAY);
const CELL_COVERED: Color = Color::Srgba(palettes::basic::WHITE);
const GRID: Color = Color::Srgba(palettes::basic::BLACK);
const TEXT: Color = Color::Srgba(palettes::basic::GREEN);
pub const GRID_SIZE: usize = 16;
const SQURE_RATIO: f32 = 0.90;
const BOMB_COUNT: usize = 40;
const DIR_8: [(i32, i32); 8] = [
    (-1, -1),
    (-1, 0),
    (-1, 1),
    (0, -1),
    (0, 1),
    (1, -1),
    (1, 0),
    (1, 1),
];
pub fn init(mut commands: Commands, asset: Res<AssetServer>, mut grid: ResMut<Grid>) {
    commands.spawn(Camera2d);
    commands.spawn(gen_bg_1()).with_children(|parent| {
        parent
            .spawn(gen_bg_2())
            .with_children(|mut parent| gen_grid(&mut parent, &asset, &mut grid));
    });
}
fn gen_grid(
    command: &mut RelatedSpawnerCommands<'_, ChildOf>,
    asset: &Res<AssetServer>,
    grid: &mut ResMut<Grid>,
) {
    // 0..256 の番号リストをシャッフル
    let mut indices: Vec<usize> = (0..GRID_SIZE * GRID_SIZE).collect();
    indices.shuffle(&mut rng());
    // 先頭 40 個を爆弾に
    let bomb_set: std::collections::HashSet<usize> = indices.into_iter().take(BOMB_COUNT).collect();

    // 各セルが爆弾であるかを調べる
    for i in 0..GRID_SIZE {
        for j in 0..GRID_SIZE {
            let idx = i * GRID_SIZE + j;
            grid.is_bomb[i][j] = bomb_set.contains(&idx);
        }
    }
    let mut observer = Observer::new(open);
    //各セルを生成
    for i in 0..GRID_SIZE {
        for j in 0..GRID_SIZE {
            //周辺8マスの爆弾の数を数える
            let mut cnt = 0;
            if !grid.is_bomb[i][j] {
                for (di, dj) in DIR_8 {
                    let ni = i as i32 + di;
                    let nj = j as i32 + dj;
                    if ni >= GRID_SIZE as i32 || ni < 0 || nj >= GRID_SIZE as i32 || nj < 0 {
                        continue;
                    }
                    let ni = ni as usize;
                    let nj = nj as usize;
                    if grid.is_bomb[ni][nj] {
                        cnt += 1;
                    }
                }
            }
            let entity = command.spawn(gen_cell((i, j), cnt, &asset)).id();
            observer.watch_entity(entity);
        }
    }
    command.spawn(observer);
}
pub fn open(
    trigger: Trigger<CellClicked>,
    mut grid: ResMut<Grid>,
    mut parent_q: Query<(&Cell, &mut BackgroundColor, &Children)>,
    mut child_q: Query<&mut Visibility, With<ResizableText>>,
    mut commands: Commands,
) {
    let entity = trigger.target();
    let (cell, mut bg, children) = parent_q.get_mut(entity).unwrap();
    let (i, j) = cell.idx;
    if grid.is_bomb[i][j] {
        println!("Game over");
    } else if grid.is_open[i][j] {
        if cell.cnt == 0 {
            return;
        }
        // 周辺８マスのマークされているセルを数える
        let mut cnt = 0;
        for (di, dj) in DIR_8 {
            let ni = i as i32 + di;
            let nj = j as i32 + dj;
            if ni >= GRID_SIZE as i32 || ni < 0 || nj >= GRID_SIZE as i32 || nj < 0 {
                continue;
            }
            let ni = ni as usize;
            let nj = nj as usize;
            if grid.is_marked[ni][nj] {
                cnt += 1;
            }
        }
        //セルに書かれている数とマークされている数が同じ場合の処理
        if cnt == cell.cnt {}
    } else {
        //　セルがまだ開いていない場合の処理
        *bg = BackgroundColor(CELL_OPEND);
        grid.is_open[i][j] = true;
        for child in children.iter() {
            if let Ok(mut visibility) = child_q.get_mut(child) {
                *visibility = Visibility::Visible;
            }
        }
        if cell.cnt == 0 {}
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
    asset: Res<AssetServer>,
    mut grid: ResMut<Grid>,
    mut params: ParamSet<(Query<Entity, With<ParentNode>>, Query<Entity, With<Square>>)>,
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
                commands
                    .entity(parent_entity)
                    .with_children(|mut parent| gen_grid(&mut parent, &asset, &mut grid));
            }
        }
    }
}
pub fn handle_click(
    button: Res<ButtonInput<MouseButton>>,
    parent_q: Query<(&RelativeCursorPosition, Entity)>,
    // child_q: Query<&mut Visibility, With<ResizableText>>,
    mut commands: Commands,
) {
    for (pos, entity) in parent_q.iter() {
        if button.just_released(MouseButton::Left) && pos.mouse_over() {
            commands.trigger_targets(CellClicked {}, entity);
        }
        if button.just_released(MouseButton::Right) && pos.mouse_over() {
            // on_left_click(entity.is_bomb);
        }
    }
}
pub fn resize_text_system(
    parents: Query<(&ComputedNode, &Children), With<ParentNode>>, // 親ノード
    mut texts: Query<&mut TextFont, With<ResizableText>>,         // 子テキスト
) {
    for (node, children) in &parents {
        // 親の実際の描画サイズ
        let parent_width = node.size.x;
        let parent_height = node.size.y;

        // 短い方の65%の大きさにする
        let new_size = parent_width.min(parent_height) * 0.65;

        for &child in children {
            if let Ok(mut font) = texts.get_mut(child) {
                font.font_size = new_size;
            }
        }
    }
}
fn gen_cell(idx: (usize, usize), cnt: i32, asset: &Res<AssetServer>) -> impl Bundle {
    (
        Node {
            width: Val::Percent(100.0 / GRID_SIZE as f32),
            height: Val::Percent(100.0 / GRID_SIZE as f32),
            border: UiRect::all(Val::Px(2.0)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        ParentNode,
        BackgroundColor(CELL_COVERED),
        RelativeCursorPosition::default(),
        Cell {
            idx,
            cnt,
            ..default()
        },
        children![(
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                // border: UiRect::all(Val::Px(2.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            Visibility::Inherited,
            create_celltext_bundle(
                if cnt != 0 {
                    cnt.to_string()
                } else {
                    "".to_string()
                },
                asset
            ),
            TextTag,
            ResizableText,
            children![(
                Visibility::Inherited,
                create_celltext_bundle("X".to_string(), asset),
                ResizableText,
                MarkText,
            )]
        )],
    )
}
fn create_celltext_bundle(text: String, asset: &Res<AssetServer>) -> impl Bundle {
        CellText {
        text: Text::new(text),
            layout: TextLayout::new_with_justify(JustifyText::Center),
            font: TextFont {
                font: asset.load("fonts/NotoSansCJKjp-Bold.otf"),
                font_size: 30.0,
                ..default()
            },
        color: TextColor(Color::NONE),
    }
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
            padding: UiRect::all(Val::Px(2.0)),
            // row_gap: Val::Px(4.0),
            // column_gap: Val::Px(4.0),
            display: Display::Flex,    // フレックスレイアウト
            flex_wrap: FlexWrap::Wrap, // 行が足りなくなったら折り返す
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::FlexStart, // 横方向のそろえ方
            align_items: AlignItems::FlexStart,
            ..default()
        },
        BackgroundColor(GRID),
        Square,
    )
}
