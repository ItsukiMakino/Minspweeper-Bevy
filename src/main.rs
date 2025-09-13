use bevy::prelude::*;
use bevy::winit::WinitSettings;
fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(minesweep::plugins::CorePlugin)
        .insert_resource(WinitSettings::desktop_app())
        // .init_resource::<Configuration>() // `ResourceInspectorPlugin` won't initialize the resource
        // .register_type::<Configuration>() // you need to register your type to display it
        // .add_plugins(ResourceInspectorPlugin::<Configuration>::default())
        // .add_plugins(ResourceInspectorPlugin::<Time>::default())
        .run();
}
