use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use minesweep::components::events::Bfs;
use minesweep::components::*;
use minesweep::resources::*;
use minesweep::systems::*;
fn setup_ids(world: &mut World, size: usize) -> Id {
    let mut parents = HashMap::new();
    for i in 0..size {
        for j in 0..size {
            let entity = world
                .spawn((
                    ParentNode,
                    Cell {
                        idx: (i, j),
                        cnt: 0,
                    },
                ))
                .id();
            parents.insert((i, j), entity);
        }
    }
    Id {
        parents,
        ..default()
    }
}
fn fire_bfs(mut commands: Commands, id: Res<Id>) {
    let e = id.parents[&(0, 0)]; // 最初に開きたいセル
    commands.trigger_targets(Bfs(0, 0), e);
}
#[test]
fn bfs_opens_all_zero_cells() {
    let mut app = App::new();

    let grid = Grid::new(GRID_SIZE);
    let id = setup_ids(app.world_mut(), GRID_SIZE);

    app.insert_resource(grid);
    app.insert_resource(id);
    app.add_observer(bfs);
    app.add_systems(Startup, fire_bfs);
    app.update();

    let grid = app.world().resource::<Grid>();
    let opened = grid.is_open.iter().flatten().filter(|&&b| b).count();
    assert_eq!(opened, GRID_SIZE * GRID_SIZE);
}
