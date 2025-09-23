use bevy::prelude::*;
use bevy::winit::{UpdateMode, WinitSettings};
fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(minesweep::plugins::CorePlugin)
        .insert_resource(WinitSettings {
            focused_mode: UpdateMode::Continuous,
            unfocused_mode: UpdateMode::Continuous,
            ..default()
        })
        .run();
}
