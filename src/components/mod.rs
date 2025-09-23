use bevy::{
    ecs::{bundle::Bundle, component::Component},
    state::state::States,
    text::{TextColor, TextFont, TextLayout},
    ui::widget::Text,
};
pub mod events;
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

#[derive(States, Debug, Clone, Eq, PartialEq, Hash, Default)]
pub enum GameState {
    #[default]
    InGame,
    Pause,
    GameOver,
}
