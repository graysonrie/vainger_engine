use crate::prelude::*;
pub mod debug;
pub mod ldtk;

pub use debug::*;
pub use ldtk::*;

/// Represents a theoretical hitbox
#[derive(Clone, Debug, Component, Default)]
#[require(Visibility)]
pub struct Hitbox {
    size: UVec2,
    anchor: Anchor,
}

impl Hitbox {
    pub fn size(&self) -> UVec2 {
        self.size
    }

    pub const fn new(width: u32, height: u32, anchor: Anchor) -> Self {
        Self {
            size: uvec2(width, height),
            anchor,
        }
    }

    /// gives you the y coordinate of the bottom of the hitbox in the world space
    pub fn top(&self, world_pos: Vec2) -> f32 {
        self.four_corners_in_world(world_pos)[3].y
    }

    /// Gives you the y coordinate of the bottom of the hitbox in the world space
    pub fn bottom(&self, world_pos: Vec2) -> f32 {
        self.four_corners_in_world(world_pos)[0].y
    }

    /// Gives you the x coordinate of the right of the hitbox in the world space
    pub fn right(&self, world_pos: Vec2) -> f32 {
        self.four_corners_in_world(world_pos)[1].x
    }

    /// Gives you the x coordinate of the left of the hitbox in the world space
    pub fn left(&self, world_pos: Vec2) -> f32 {
        self.four_corners_in_world(world_pos)[0].x
    }

    /// Returns the pixel positions that represent the four corners of this bounding box
    /// within the world. `world_pos` is the pixel position that the sprite's `anchor` is
    /// currently at
    ///
    /// The ordering is: BL, BR, TR, TL
    ///
    /// Visually, this looks like:
    /// ```ignore
    /// 4-----------3
    /// |           |
    /// |           |
    /// |           |
    /// 1-----------2
    /// ```
    pub fn four_corners_in_world(&self, world_pos: Vec2) -> [Vec2; 4] {
        let size = self.size_vec2();
        let anchor = self.anchor.as_vec();

        // Corners relative to the rectangle center:
        let corner_offsets = [
            Vec2::new(-0.5, -0.5), // bottom left
            Vec2::new(0.5, -0.5),  // bottom right
            Vec2::new(0.5, 0.5),   // top right
            Vec2::new(-0.5, 0.5),  // top left
        ];

        // So for each corner, find its offset (relative to anchor), multiply by size, and add to world_pos
        corner_offsets.map(|corner| {
            // Offset from anchor to corner
            let delta = (corner - anchor) * size;
            world_pos + delta
        })
    }

    /// Express the hitbox as a `Rect`, factoring in the world position (which will
    /// automatically take into account the anchor of this hitbox)
    // TODO: see if this can be made any more efficient
    pub fn world_rect(&self, world_pos: Vec2) -> Rect {
        let corners = self.four_corners_in_world(world_pos);
        let min = corners.into_iter().reduce(Vec2::min).unwrap();
        let max = corners.into_iter().reduce(Vec2::max).unwrap();
        Rect::from_corners(min, max)
    }

    #[inline]
    pub fn size_vec2_half(&self) -> Vec2 {
        self.size.as_vec2() / 2.
    }
    #[inline]
    pub fn size_vec2(&self) -> Vec2 {
        self.size.as_vec2()
    }
    /// Returns the pixel position that will horizontally center the hitbox on the `point`,
    /// and ensure that the bottom of the hitbox is sitting directly on top of the `point`
    pub fn above_point_centered(&self, point: Vec2) -> Vec2 {
        let size = self.size_vec2();
        let anchor = self.anchor.as_vec();
        // World = transform + (local - anchor) * size, local in [-0.5, 0.5].
        // Put the bottom-center local point on `point`.
        let local_bottom_center = Vec2::new(0.0, -0.5);
        point - (local_bottom_center - anchor) * size
    }

    pub fn bottom_center(&self) -> Vec2 {
        // The local-space bottom-center is at (0.0, -0.5).
        // To get this in the hitbox's local space, offset it by (-self.anchor) and scale by self.size.
        let size = self.size_vec2();
        let anchor = self.anchor.as_vec();
        // Local space point for bottom center
        let local_bottom_center = Vec2::new(0.0, -0.5);
        // Offset from anchor to desired point, scaled by size
        (local_bottom_center - anchor) * size
    }

    pub fn width_f32(&self) -> f32 {
        self.size.x as f32
    }

    pub fn height_f32(&self) -> f32 {
        self.size.y as f32
    }

    pub fn width(&self) -> u32 {
        self.size.x
    }

    pub fn height(&self) -> u32 {
        self.size.y
    }

    pub fn width_half(&self) -> u32 {
        self.size.x / 2
    }
}
