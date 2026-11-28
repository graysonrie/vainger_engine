use super::*;

pub struct StaticTilePlugin;

impl Plugin for StaticTilePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (StaticTileGrid::on_add, StaticTileGrid::on_remove).in_set(SolidWorldSyncSet::Static),
        );
    }
}

/// A grid of non-moving tiles that entities can collide with in the world
#[derive(Component, Deref, DerefMut, Clone)]
pub struct StaticTileGrid(pub URect);

impl StaticTileGrid {
    pub fn new(x0: u32, y0: u32, x1: u32, y1: u32) -> Self {
        Self(URect::new(x0, y0, x1, y1))
    }

    pub fn on_add(
        added: Query<&StaticTileGrid, Added<StaticTileGrid>>,
        mut solid_world: ResMut<SolidWorld>,
    ) {
        for grid in added {
            for x in grid.min.x..grid.max.x {
                for y in grid.min.y..grid.max.y {
                    solid_world
                        .static_grid
                        .cells
                        .set(x as usize, y as usize, 1)
                        .warn_if_err();
                }
            }
        }
    }

    pub fn on_remove(
        mut removed: RemovedComponents<Self>,
        tile_grid: Query<&StaticTileGrid>,
        mut solid_world: ResMut<SolidWorld>,
    ) {
        for entity in removed.read() {
            let Ok(grid) = tile_grid.get(entity) else {
                return;
            };

            for x in grid.min.x..grid.max.x {
                for y in grid.min.y..grid.max.y {
                    solid_world
                        .static_grid
                        .cells
                        .set(x as usize, y as usize, 0)
                        .warn_if_err();
                }
            }
        }
    }
}
