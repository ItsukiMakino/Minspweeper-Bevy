use bevy::ecs::event::Event;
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
