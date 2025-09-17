use bevy::ecs::component::Component;

#[derive(Component)]
pub struct Square;

#[derive(Component, Default)]
pub struct Cell {
    pub is_bomb: bool,
    pub cnt: i32,
    pub marked: bool,
}
