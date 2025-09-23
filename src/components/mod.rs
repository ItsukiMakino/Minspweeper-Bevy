use super::systems::*;
use bevy::{
    ecs::{bundle::Bundle, component::Component, entity::Entity, event::Event, resource::Resource},
    platform::collections::HashMap,
    state::state::States,
    text::{TextColor, TextFont, TextLayout},
    time::Timer,
    ui::widget::Text,
};

#[derive(Component)]
pub struct TimerText;
#[derive(Component)]
pub struct Square;

#[derive(Component, Default, Clone, Copy)]
pub struct Cell {
    pub idx: (usize, usize),
    pub cnt: i32,
}
#[derive(Component)]
pub struct ParentNode;
#[derive(Component)]
pub struct TextTag;
#[derive(Component)]
pub struct ResizableText;
#[derive(Component)]
pub struct MarkText;
#[derive(Component, Default)]
pub struct CellCover;
#[derive(Bundle, Default)]
pub struct CellText {
    pub text: Text,
    pub layout: TextLayout,
    pub font: TextFont,
    pub color: TextColor,
}
#[derive(Event)]
pub struct Generate;
#[derive(Event)]
pub struct EventSetup;

#[derive(Event)]
pub struct CellClick(pub usize, pub usize, pub i32);
#[derive(Event)]
pub struct OpenCell(pub usize, pub usize);
#[derive(Event)]
pub struct Bfs(pub usize, pub usize);

#[derive(Event)]
pub struct GameOver;
#[derive(Event)]
pub struct GameClear;
#[derive(Event)]
pub struct GameReset;
#[derive(Event)]
pub struct CellMark(pub usize, pub usize);
#[derive(Resource)]
pub struct Grid {
    pub is_open: [[bool; GRID_SIZE]; GRID_SIZE],
    pub is_marked: [[bool; GRID_SIZE]; GRID_SIZE],
    pub is_bomb: [[bool; GRID_SIZE]; GRID_SIZE],
}
impl Default for Grid {
    fn default() -> Self {
        Self {
            is_open: [[false; GRID_SIZE]; GRID_SIZE],
            is_marked: [[false; GRID_SIZE]; GRID_SIZE],
            is_bomb: [[false; GRID_SIZE]; GRID_SIZE],
        }
    }
}
#[derive(Resource, Default)]
pub struct Id {
    pub parents: HashMap<(usize, usize), Entity>,
    pub children: HashMap<(usize, usize), Entity>,
    pub marktexts: HashMap<(usize, usize), Entity>,
}
#[derive(Resource)]
pub struct ElapsedTimer(pub Timer);

#[derive(States, Debug, Clone, Eq, PartialEq, Hash, Default)]
pub enum GameState {
    #[default]
    InGame,
    Pause,
    GameOver,
}
