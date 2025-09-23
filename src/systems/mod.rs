use std::collections::VecDeque;

use super::resources::*;
use crate::components::events::*;
use crate::components::*;
use bevy::{
    color::{Color, palettes},
    ecs::system::Commands,
    input::{
        keyboard::{Key, KeyboardInput},
        *,
    },
    prelude::*,
    ui::RelativeCursorPosition,
    window::WindowResized,
};
use rand::{rng, seq::SliceRandom};

pub const BACKGROUND: Color = Color::WHITE;
pub const CELL_OPEND: Color = Color::Srgba(palettes::basic::GRAY);
pub const CELL_COVERED: Color = Color::Srgba(palettes::basic::WHITE);
pub const CELL_EXPLODE: Color = Color::Srgba(palettes::basic::RED);
pub const GRID: Color = Color::Srgba(palettes::basic::BLACK);
pub const TEXT: Color = Color::Srgba(palettes::basic::BLACK);
pub const fn get_cell_text_color(cnt: i32) -> Color {
    match cnt {
        1 => Color::Srgba(palettes::basic::AQUA),
        2 => Color::Srgba(palettes::css::GREEN_YELLOW),
        3 => Color::Srgba(palettes::basic::RED),
        4 => Color::Srgba(palettes::basic::PURPLE),
        5 => Color::Srgba(palettes::css::ORANGE),
        6 => Color::Srgba(palettes::basic::BLUE),
        7 => Color::Srgba(palettes::basic::YELLOW),
        8 => Color::Srgba(palettes::css::PINK),
        _ => CELL_OPEND,
    }
}
pub const GRID_SIZE: usize = 16;
const SQURE_RATIO: f32 = 0.90;
const BOMB_COUNT: usize = 40;
const TOTAL_CELL_COUNT: usize = GRID_SIZE * GRID_SIZE - BOMB_COUNT;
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
pub fn init(mut commands: Commands, asset: Res<AssetServer>) {
    commands.spawn(Camera2d);
    commands.spawn(gen_bg_1()).with_children(|parent| {
        parent.spawn(gen_bg_2());
    });
    commands.add_observer(set_up_grid);
    commands.add_observer(set_up_system);
    commands.add_observer(game_over);
    commands.add_observer(game_clear);
    commands.add_observer(game_reset);
    commands.trigger(Generate {});
    commands.spawn((
        Text::new(""),
        TextColor(TEXT),
        TextFont {
            font: asset.load("fonts/NotoSansCJKjp-Bold.otf"),
            font_size: 50.0,
            ..default()
        },
        TimerText,
    ));
}
pub fn set_up_grid(
    _trigger: Trigger<Generate>,
    mut commands: Commands,
    q: Query<Entity, With<Square>>,
    asset: Res<AssetServer>,
    mut grid: ResMut<Grid>,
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
            for entity in q.iter() {
                commands.entity(entity).with_children(|parent| {
                    parent
                        .spawn(gen_cell_base((i, j), cnt))
                        .with_children(|parent| {
                            parent
                                .spawn(gen_cell_text((i, j), cnt, &asset))
                                .with_children(|parent| {
                                    parent.spawn(gen_cell_mark_text((i, j), cnt, &asset));
                                });
                        });
                });
            }
        }
    }
    commands.trigger(EventSetup {});
}
//各エンティティにイベントを紐づける
pub fn set_up_system(
    _trigger: Trigger<EventSetup>,
    click_event_q: Query<(Entity, &Cell), With<ParentNode>>,
    text_event_q: Query<(Entity, &Cell), With<TextTag>>,
    mark_event_q: Query<(Entity, &Cell), With<MarkText>>,
    mut id: ResMut<Id>,
    mut commands: Commands,
) {
    //エンティティにイベントを登録
    let mut on_click = Observer::new(on_click);
    let mut bfs = Observer::new(bfs);
    let mut open_cell = Observer::new(open_cell);
    let mut on_mark = Observer::new(on_mark);
    for (entity, cell) in click_event_q.iter() {
        let (i, j) = cell.idx;
        id.parents.insert((i, j), entity);
        on_click.watch_entity(entity);
        bfs.watch_entity(entity);
        open_cell.watch_entity(entity);
    }
    for (entity, cell) in text_event_q.iter() {
        let (i, j) = cell.idx;
        id.children.insert((i, j), entity);
    }
    for (entity, cell) in mark_event_q.iter() {
        let (i, j) = cell.idx;
        id.marktexts.insert((i, j), entity);
        on_mark.watch_entity(entity);
    }
    commands.spawn(on_click);
    commands.spawn(bfs);
    commands.spawn(open_cell);
    commands.spawn(on_mark);
}
// 左クリックの処理
pub fn on_click(trigger: Trigger<CellClick>, mut grid: ResMut<Grid>, mut commands: Commands) {
    let entity = trigger.target();
    let event = trigger.event();
    let (i, j, cnt) = (event.0, event.1, event.2);
    if grid.is_marked[i][j] {
        return;
    }
    if grid.is_bomb[i][j] {
        commands.trigger(GameOver);
    } else if grid.is_open[i][j] {
        if cnt == 0 {
            return;
        }
        // 周辺８マスのマークされているセルを数える
        let mut neghibor = 0;
        for (di, dj) in DIR_8 {
            let ni = i as i32 + di;
            let nj = j as i32 + dj;
            if ni >= GRID_SIZE as i32 || ni < 0 || nj >= GRID_SIZE as i32 || nj < 0 {
                continue;
            }
            let ni = ni as usize;
            let nj = nj as usize;
            if grid.is_marked[ni][nj] {
                neghibor += 1;
            }
        }
        //セルに書かれている数とマークされている数が同じ場合の処理
        if neghibor == cnt {
            commands.trigger_targets(Bfs(i, j), entity);
        }
    } else {
        //　セルがまだ開いていない場合の処理
        if cnt == 0 {
            commands.trigger_targets(Bfs(i, j), entity);
        } else {
            grid.is_open[i][j] = true;
            commands.trigger_targets(OpenCell(i, j), entity);
        }
    }
}
// 幅優先探索
pub fn bfs(
    trigger: Trigger<Bfs>,
    mut grid: ResMut<Grid>,
    id: Res<Id>,
    parent_q: Query<&Cell, With<ParentNode>>,
    mut commands: Commands,
) {
    let entity = trigger.target();
    let event = trigger.event();
    let (i, j) = (event.0, event.1);
    //cellを開ける
    grid.is_open[i][j] = true;
    commands.trigger_targets(OpenCell(i, j), entity);
    let mut que = VecDeque::new();
    que.push_back((i, j));
    while let Some((i, j)) = que.pop_front() {
        let mut es = vec![];
        let mut is_game_over = false;
        for (di, dj) in DIR_8 {
            let ni = i as i32 + di;
            let nj = j as i32 + dj;
            if ni >= GRID_SIZE as i32 || ni < 0 || nj >= GRID_SIZE as i32 || nj < 0 {
                continue;
            }
            let ni = ni as usize;
            let nj = nj as usize;
            if grid.is_marked[ni][nj] {
                continue;
            }
            if grid.is_bomb[ni][nj] {
                es.push(id.parents[&(ni, nj)]);
                is_game_over = true;
                continue;
            }
            if grid.is_open[ni][nj] {
                continue;
            }

            let entity = id.parents[&(ni, nj)];
            grid.is_open[ni][nj] = true;
            commands.trigger_targets(OpenCell(ni, nj), entity);
            let Ok(&cell) = parent_q.get(entity) else {
                continue;
            };
            if cell.cnt == 0 {
                que.push_back((ni, nj));
            }
        }
        if is_game_over {
            commands.trigger(GameOver);
            return;
        }
    }
    //開いているセルの数を数える
    let opend = grid.is_open.iter().flatten().filter(|x| **x).count();
    if opend == TOTAL_CELL_COUNT {
        commands.trigger(GameClear);
    }
}
fn open_cell(
    trigger: Trigger<OpenCell>,
    id: Res<Id>,
    mut parent_q: Query<(&mut BackgroundColor, &Cell, &Children), With<ParentNode>>,
    mut child_q: Query<(&mut Text, &mut TextColor), With<TextTag>>,
) {
    let entity = trigger.target();
    let event = trigger.event();
    let (i, j) = (event.0, event.1);
    let c = id.children[&(i, j)];

    let Ok((mut bg, cell, _children)) = parent_q.get_mut(entity) else {
        return;
    };
    if let Ok((mut text, mut text_color)) = child_q.get_mut(c) {
        *text = Text(cell.cnt.to_string());
        *text_color = TextColor(get_cell_text_color(cell.cnt));
    }
    *bg = BackgroundColor(CELL_OPEND);
}

pub fn game_over(
    _trigger: Trigger<GameOver>,
    mut next_state: ResMut<NextState<GameState>>,
    grid: Res<Grid>,
    id: Res<Id>,
    mut node_q: Query<&mut BackgroundColor, With<ParentNode>>,
    mut text_q: Query<(&mut Text, &mut TextColor), (With<MarkText>,)>,
) {
    println!("Game over! Press space to restart.");
    for (&(i, j), &entity) in &id.parents {
        if grid.is_open[i][j] {
            continue;
        }
        if !grid.is_bomb[i][j] && grid.is_marked[i][j] {
            if let Ok(mut bg) = node_q.get_mut(entity) {
                *bg = BackgroundColor(CELL_EXPLODE);
            }
        } else if grid.is_bomb[i][j] {
            let text_entity = id.marktexts[&(i, j)];
            if let Ok((mut text, mut color)) = text_q.get_mut(text_entity) {
                *text = Text::new("X".to_string());
                *color = TextColor(TEXT);
            };
        }
    }
    next_state.set(GameState::GameOver);
}
fn game_clear(
    _trigger: Trigger<GameClear>,
    mut next_state: ResMut<NextState<GameState>>,
    grid: Res<Grid>,
    id: Res<Id>,
    mut text_q: Query<(&mut Text, &mut TextColor), (With<MarkText>,)>,
) {
    for (&(i, j), &entity) in &id.marktexts {
        if grid.is_open[i][j] {
            continue;
        }
        if grid.is_marked[i][j] {
            continue;
        }
        let Ok((mut text, mut color)) = text_q.get_mut(entity) else {
            return;
        };
        if grid.is_bomb[i][j] {
            *text = Text::new("X".to_string());
            *color = TextColor(TEXT);
        }
    }
    next_state.set(GameState::Pause);
}
//右クリックの処理
pub fn on_mark(
    trigger: Trigger<CellMark>,
    mut grid: ResMut<Grid>,
    mut text_q: Query<(&mut Text, &mut TextColor), (With<MarkText>,)>,
) {
    let entity = trigger.target();
    let event = trigger.event();
    let (i, j) = (event.0, event.1);
    if grid.is_open[i][j] {
        return;
    }
    let Ok((mut text, mut color)) = text_q.get_mut(entity) else {
        return;
    };
    if grid.is_marked[i][j] {
        *text = Text::new("".to_string());
        *color = TextColor(Color::NONE);
        grid.is_marked[i][j] = false;
    } else {
        *text = Text::new("X".to_string());
        *color = TextColor(TEXT);
        grid.is_marked[i][j] = true;
    }
}
pub fn resize_window(
    mut resize: EventReader<WindowResized>,
    mut params: ParamSet<(
        Query<&mut Node, With<Square>>,
        Query<&mut Node, With<ParentNode>>,
    )>,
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
//リセット処理
pub fn on_space_key(mut commands: Commands, mut e: EventReader<KeyboardInput>) {
    if let Some(ev) = e.read().next() {
        if ev.logical_key == Key::Space && ev.state == ButtonState::Pressed {
            commands.trigger(GameReset);
        }
    }
}
fn game_reset(
    _: Trigger<GameReset>,
    mut commands: Commands,
    q: Query<Entity, With<ParentNode>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    //リソースの初期化
    commands.insert_resource(Grid::new(GRID_SIZE));
    commands.insert_resource(Id::default());
    commands.insert_resource(ElapsedTimer(Timer::from_seconds(
        9999.0,
        TimerMode::Repeating,
    )));
    //cell をすべて削除
    for entity in q.iter() {
        commands.entity(entity).despawn();
    }
    //新しいcellを生成
    commands.trigger(Generate {});
    //ステートを更新
    next_state.set(GameState::InGame);
}
pub fn handle_click(
    button: Res<ButtonInput<MouseButton>>,
    parent_q: Query<(&RelativeCursorPosition, &Children, &Cell, Entity)>,
    child_q: Query<&Children, With<TextTag>>,
    grand_child_q: Query<(Entity,), With<MarkText>>,
    mut commands: Commands,
) {
    for (pos, children, cell, entity) in parent_q.iter() {
        if button.just_released(MouseButton::Left) && pos.mouse_over() {
            commands.trigger_targets(CellClick(cell.idx.0, cell.idx.1, cell.cnt), entity);
        }
        for child in children.iter() {
            let Ok(children2) = child_q.get(child) else {
                return;
            };
            for child in children2.iter() {
                let Ok(entity) = grand_child_q.get(child) else {
                    return;
                };
                if button.just_released(MouseButton::Right) && pos.mouse_over() {
                    commands.trigger_targets(CellMark(cell.idx.0, cell.idx.1), entity);
                    return;
                }
            }
        }
    }
}
pub fn update_timer(
    time: Res<Time>,
    mut timer: ResMut<ElapsedTimer>,
    mut query: Query<&mut Text, With<TimerText>>,
) {
    // delta 秒だけ進める
    timer.0.tick(time.delta());
    let elapsed = timer.0.elapsed_secs();
    for mut text in &mut query {
        *text = Text(format!("Elapsed: {:.2} s", elapsed));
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
pub fn gen_cell_base(idx: (usize, usize), cnt: i32) -> impl Bundle {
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
    )
}
pub fn gen_cell_text(idx: (usize, usize), cnt: i32, asset: &Res<AssetServer>) -> impl Bundle {
    (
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
            asset,
        ),
        Cell {
            idx,
            cnt,
            ..default()
        },
        TextTag,
        ResizableText,
    )
}
pub fn gen_cell_mark_text(idx: (usize, usize), cnt: i32, asset: &Res<AssetServer>) -> impl Bundle {
    (
        Visibility::Inherited,
        create_celltext_bundle("X".to_string(), asset),
        ResizableText,
        MarkText,
        Cell {
            idx,
            cnt,
            ..default()
        },
    )
}
pub fn create_celltext_bundle(text: String, asset: &Res<AssetServer>) -> impl Bundle {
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
pub fn gen_bg_1() -> impl Bundle {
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
pub fn gen_bg_2() -> impl Bundle {
    (
        Node {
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
