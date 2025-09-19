use super::components::*;
use super::systems::*;
use bevy::app::{Plugin, Startup, Update};

pub struct CorePlugin;
impl Plugin for CorePlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.insert_resource(Grid::default());
        app.add_systems(Startup, init);
        app.add_systems(Update, resize_window);
        app.add_systems(Update, resize_text_system);
        app.add_systems(Update, on_space);
        app.add_systems(Update, handle_click);
    }
}
