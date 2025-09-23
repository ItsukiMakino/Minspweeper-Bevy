use bevy::{
    ecs::{entity::Entity, resource::Resource},
    platform::collections::HashMap,
    time::Timer,
};
#[derive(Resource)]
pub struct Grid {
    pub is_open: Vec<Vec<bool>>,
    pub is_marked: Vec<Vec<bool>>,
    pub is_bomb: Vec<Vec<bool>>,
}
impl Grid {
    pub fn new(n: usize) -> Self {
        Self {
            is_open: vec![vec![false; n]; n],
            is_marked: vec![vec![false; n]; n],
            is_bomb: vec![vec![false; n]; n],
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
