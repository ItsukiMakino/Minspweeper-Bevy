use super::systems::*;
use bevy::app::{Plugin, Startup, Update};

pub struct CorePlugin;
impl Plugin for CorePlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(Startup, init);
        app.add_systems(Update, update_square_size);
    }
}
