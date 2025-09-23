use bevy::prelude::*;
use minesweep::components::*;
use minesweep::systems::*;

#[test]
fn bundle_has_expected_components() {
    let mut world = World::new();
    let e = world.spawn(gen_cell_base((1, 2), 3)).id();
    let node = world.get::<Node>(e).unwrap();
    let cell = world.get::<Cell>(e).unwrap();
    let bg = world.get::<BackgroundColor>(e).unwrap();

    
    assert_eq!(node.align_items, AlignItems::Center);
    assert_eq!(cell.idx, (1, 2));
    assert_eq!(cell.cnt, 3);
    assert_eq!(bg.0, CELL_COVERED);
}
