use bevy::{
    ecs::{bundle::Bundle, component::Component},
    text::{TextColor, TextFont, TextLayout},
    ui::widget::Text,
};

#[derive(Component)]
pub struct Square;

#[derive(Component, Default)]
pub struct Cell {
    pub is_bomb: bool,
    pub cnt: i32,
    pub marked: bool,
}
#[derive(Component)]
pub struct ResizableText;
#[derive(Component, Default)]
pub struct CellCover;
#[derive(Bundle, Default)]
pub struct CellText {
    pub text: Text,
    pub layout: TextLayout,
    pub font: TextFont,
    pub color: TextColor,
}
