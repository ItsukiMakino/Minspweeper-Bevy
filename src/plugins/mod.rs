use super::components::*;
use super::resources::*;
use super::systems::*;
use bevy::app::{Plugin, Startup, Update};
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::state::app::AppExtStates;
use bevy::state::condition::in_state;
use bevy::time::Timer;
use bevy::time::TimerMode;

pub struct CorePlugin;
impl Plugin for CorePlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.insert_resource(Grid::new(GRID_SIZE));
        app.insert_resource(Id::default());
        app.insert_resource(ElapsedTimer(Timer::from_seconds(
            9999.0,
            TimerMode::Repeating,
        )));
        app.init_state::<GameState>();
        app.add_systems(Update, handle_click.run_if(in_state(GameState::InGame)));
        app.add_systems(Update, update_timer.run_if(in_state(GameState::InGame)));
        app.add_systems(Startup, init);
        app.add_systems(Update, resize_window);
        app.add_systems(Update, resize_text_system);
        app.add_systems(Update, on_space_key);
    }
}
