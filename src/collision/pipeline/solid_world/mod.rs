use crate::{
    collision::pipeline::{LdtkSolidWorldPlugin, solid_world::static_tile::StaticTilePlugin},
    prelude::*,
};
pub mod static_tile;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct FullSolidWorldSyncSet;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum SolidWorldSyncSet {
    MainWorld,
    Static,
}

#[derive(Default, Clone, PartialEq, Copy)]
pub enum SolidWorldType {
    Ldtk,
    #[default]
    /// You must manually sync to the solid world
    Custom,
}

pub struct SolidWorldPlugin(pub SolidWorldType);

impl Plugin for SolidWorldPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SolidWorld>()
            .add_plugins(StaticTilePlugin)
            .configure_sets(
                Update,
                (SolidWorldSyncSet::MainWorld, SolidWorldSyncSet::Static)
                    .chain()
                    .in_set(FullSolidWorldSyncSet),
            );
        if self.0 == SolidWorldType::Ldtk {
            app.add_plugins(LdtkSolidWorldPlugin);
        }
    }
}

/// Shared solid collision grid used by the 2D collision pipeline.
///
/// Map backends (LDtk, Tiled, …) write into this resource; movement systems
/// only ever query it via [`SolidWorld::is_colliding`].
#[derive(Resource, Default)]
pub struct SolidWorld {
    /// The main grid that LDtk or Tiled would write to
    world_grid: SolidGrid,

    /// For arbitrary tiles you place down
    pub static_grid: SolidGrid,
}

impl SolidWorld {
    /// Whether a collision grid has been loaded.
    #[must_use]
    pub fn is_loaded(&self) -> bool {
        self.world_grid.is_loaded()
    }

    /// True if `hitbox` at `pos` overlaps any solid cell.
    #[must_use]
    pub fn is_colliding(&self, pos: Vec2, hitbox: &Hitbox) -> bool {
        self.world_grid.is_colliding(pos, hitbox) || self.static_grid.is_colliding(pos, hitbox)
    }

    /// Replaces the main solid grid with the given cell data.
    pub fn load_grid(&mut self, width: i32, height: i32, cell_size: i32, cells: Array2D<u8>) {
        self.world_grid.load_grid(width, height, cell_size, cells);
    }
}

pub struct SolidGrid {
    width: i32,
    height: i32,
    cell_size: i32,
    cells: Array2D<u8>,
}

impl Default for SolidGrid {
    fn default() -> Self {
        Self {
            width: 0,
            height: 0,
            cell_size: 0,
            cells: Array2D::filled_by_column_major(|| 0, 0, 0),
        }
    }
}

impl SolidGrid {
    /// Whether a collision grid has been loaded.
    #[must_use]
    pub fn is_loaded(&self) -> bool {
        self.cell_size > 0 && self.cells.column_len() > 0
    }

    /// True if `hitbox` at `pos` overlaps any solid cell.
    #[must_use]
    pub fn is_colliding(&self, pos: Vec2, hitbox: &Hitbox) -> bool {
        if self.cell_size <= 0 {
            return false;
        }

        let Rect { min, max } = hitbox.world_rect(pos).shrink_by_val(Vec2::splat(0.001));

        let cell = self.cell_size as f32;
        let x0 = (min.x / cell).floor() as i32;
        let x1 = (max.x / cell).floor() as i32;
        let y0 = (min.y / cell).floor() as i32;
        let y1 = (max.y / cell).floor() as i32;

        for y in y0..=y1 {
            for x in x0..=x1 {
                if (0..self.width).contains(&x)
                    && (0..self.height).contains(&y)
                    && self.cells[(y as usize, x as usize)] != 0
                {
                    return true;
                }
            }
        }
        false
    }

    /// Replaces the solid grid with the given cell data.
    pub fn load_grid(&mut self, width: i32, height: i32, cell_size: i32, cells: Array2D<u8>) {
        self.width = width;
        self.height = height;
        self.cell_size = cell_size;
        self.cells = cells;
    }

    /// Clears solid data (e.g. on level unload).
    pub fn clear(&mut self) {
        *self = Self::default();
    }
}
