use bevy::ecs::component::Component;

#[derive(Component)]
pub struct Square;

#[derive(Component)]
pub struct Cell {
    pub is_bomb: bool,
}
