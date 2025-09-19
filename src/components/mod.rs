use super::systems::*;
use bevy::{
    ecs::{bundle::Bundle, component::Component, event::Event, resource::Resource},
    text::{TextColor, TextFont, TextLayout},
    ui::widget::Text,
};

#[derive(Component)]
pub struct Square;

#[derive(Component, Default)]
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
pub struct CellClicked {}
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
